//! Slide-info version gate and authenticated-pointer records.
//!
//! Slide info versions 1 to 5 are accepted; anything outside
//! that range is refused with a typed error naming the version.
//! Nothing is guessed from an unknown version. Accepting a
//! version here is the gate only: page-chain application for
//! v1/v2/v4 bodies is follow-up work behind it (v2/v3 chains
//! live in `round3`, v3-style chains with extras in `round11`,
//! and the v5 chain walker with per-step page bounds in
//! `slide_chain`).
//!
//! An authenticated arm64e pointer is rewritten to its plain
//! target, and the signing is kept on the record: key
//! (IA/IB/DA/DB), 16-bit diversity, and whether the pointer's
//! own address is blended in (`addr_div`). The two forms mirror
//! the `DSC_AUTH_REBASE_*` / `DSC_AUTH_BIND_*` relocation shape:
//! a rebase names a target inside the cache, a bind names an
//! import ordinal whose resolved address the caller supplies.
//! The record re-encodes to the original fixup word, so a
//! stripped pointer can be re-signed or audited later.
//!
//! A pointer whose plain target lands outside every cache
//! mapping is kept as it is and counted, not silently fixed
//! or dropped.

use crate::CacheMapping;
use dyld_compat::arm64e::{
    decode_arm64e, encode_auth_bind, encode_auth_rebase, Arm64eFixup, PtrauthInfo,
};
use std::fmt;

/// Lowest slide info version read.
pub const SLIDE_INFO_VERSION_MIN: u32 = 1;
/// Highest slide info version read.
pub const SLIDE_INFO_VERSION_MAX: u32 = 5;

/// A slide info version inside the read range (1 to 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlideInfoVersion(u32);

impl SlideInfoVersion {
    /// Gate a raw version word: 1 to 5 pass, anything else is
    /// refused typed, naming the version.
    pub fn from_raw(version: u32) -> Result<Self, SlideInfoError> {
        if (SLIDE_INFO_VERSION_MIN..=SLIDE_INFO_VERSION_MAX).contains(&version) {
            Ok(Self(version))
        } else {
            Err(SlideInfoError::UnsupportedVersion(version))
        }
    }

    pub fn raw(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlideInfoError {
    /// Slide info version outside 1 to 5. Carries the version
    /// as read; nothing about the body is guessed.
    UnsupportedVersion(u32),
    /// The version word itself is not in the supplied bytes.
    Truncated { offset: usize },
    /// A record was requested from a fixup word that is not
    /// authenticated, or not of the requested form.
    NotAuthenticated { raw: u64 },
    /// Plain target computation overflowed.
    TargetOverflow { slot: u64 },
}

impl fmt::Display for SlideInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion(version) => write!(
                f,
                "unsupported version {version} of the slide info \
                 (versions {SLIDE_INFO_VERSION_MIN} to {SLIDE_INFO_VERSION_MAX} are read)"
            ),
            Self::Truncated { offset } => {
                write!(f, "slide info version is truncated at offset {offset}")
            }
            Self::NotAuthenticated { raw } => {
                write!(f, "fixup word {raw:#x} is not an authenticated pointer")
            }
            Self::TargetOverflow { slot } => {
                write!(f, "authenticated pointer at {slot:#x} overflows its target")
            }
        }
    }
}

impl std::error::Error for SlideInfoError {}

/// Read and gate the slide info version word at `offset` in
/// the cache bytes. The version is the first little-endian
/// u32 of the slide info block.
pub fn slide_info_version_at(
    bytes: &[u8],
    offset: usize,
) -> Result<SlideInfoVersion, SlideInfoError> {
    let raw = bytes
        .get(offset..offset + 4)
        .ok_or(SlideInfoError::Truncated { offset })?;
    SlideInfoVersion::from_raw(u32::from_le_bytes(raw.try_into().unwrap()))
}

/// Which authenticated form a record came from, mirroring the
/// `DSC_AUTH_REBASE_*` / `DSC_AUTH_BIND_*` relocation kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthPointerKind {
    /// Target inside the cache (`DSC_AUTH_REBASE_*`).
    Rebase,
    /// Import ordinal resolved by the caller (`DSC_AUTH_BIND_*`).
    Bind,
}

impl AuthPointerKind {
    pub fn relocation_name(self) -> &'static str {
        match self {
            Self::Rebase => "DSC_AUTH_REBASE",
            Self::Bind => "DSC_AUTH_BIND",
        }
    }
}

/// One authenticated arm64e pointer rewritten to its plain
/// target, with the signing preserved alongside: key,
/// 16-bit diversity, and the address-blend flag live in
/// `auth`. `original` is the raw fixup word as read, and
/// `encode` reproduces it exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthPointerRecord {
    /// Address of the pointer slot itself.
    pub slot: u64,
    /// The raw authenticated fixup word as read.
    pub original: u64,
    /// The plain (unsigned) target the pointer rewrites to.
    pub plain_target: u64,
    pub kind: AuthPointerKind,
    /// Import ordinal for a bind; `None` for a rebase.
    pub ordinal: Option<u16>,
    /// Key, diversity, and address-blend flag.
    pub auth: PtrauthInfo,
    /// Chain delta field from the original word, kept so the
    /// record round-trips.
    pub next: u64,
}

impl AuthPointerRecord {
    /// Record an authenticated rebase word. The entry's target
    /// is a runtime offset from `image_base`; the plain target
    /// is `image_base + offset`.
    pub fn from_auth_rebase(slot: u64, raw: u64, image_base: u64) -> Result<Self, SlideInfoError> {
        match decode_arm64e(raw) {
            Arm64eFixup::AuthRebase { target, auth, next } => Ok(Self {
                slot,
                original: raw,
                plain_target: image_base
                    .checked_add(target)
                    .ok_or(SlideInfoError::TargetOverflow { slot })?,
                kind: AuthPointerKind::Rebase,
                ordinal: None,
                auth,
                next,
            }),
            _ => Err(SlideInfoError::NotAuthenticated { raw }),
        }
    }

    /// Record an authenticated bind word. The entry names an
    /// import ordinal; `resolved_target` is the plain address
    /// the caller resolved it to.
    pub fn from_auth_bind(
        slot: u64,
        raw: u64,
        resolved_target: u64,
    ) -> Result<Self, SlideInfoError> {
        match decode_arm64e(raw) {
            Arm64eFixup::AuthBind {
                ordinal,
                auth,
                next,
            } => Ok(Self {
                slot,
                original: raw,
                plain_target: resolved_target,
                kind: AuthPointerKind::Bind,
                ordinal: Some(ordinal),
                auth,
                next,
            }),
            _ => Err(SlideInfoError::NotAuthenticated { raw }),
        }
    }

    /// Whether the pointer's own address is blended into the
    /// signing diversifier.
    pub fn address_blend(&self) -> bool {
        self.auth.addr_div
    }

    /// Re-encode the original authenticated fixup word from
    /// the preserved signing. For a rebase the target offset
    /// is recovered against `image_base`, the same base the
    /// record was built with.
    pub fn encode(&self, image_base: u64) -> u64 {
        match self.kind {
            AuthPointerKind::Rebase => encode_auth_rebase(
                self.plain_target.wrapping_sub(image_base) as u32,
                self.auth.key,
                self.auth.diversity,
                self.auth.addr_div,
                self.next,
            ),
            AuthPointerKind::Bind => encode_auth_bind(
                self.ordinal.unwrap_or(0),
                self.auth.key,
                self.auth.diversity,
                self.auth.addr_div,
                self.next,
            ),
        }
    }
}

/// Whether `pointer` lands inside any cache mapping.
/// Mapping ranges are half-open: the start is inside, the
/// end is not.
pub fn pointer_in_mappings(pointer: u64, mappings: &[CacheMapping]) -> bool {
    mappings.iter().any(|mapping| {
        pointer >= mapping.address
            && match mapping.address.checked_add(mapping.size) {
                Some(end) => pointer < end,
                None => true,
            }
    })
}

/// Count pointers landing outside every mapping.
pub fn count_outside_mappings(pointers: &[u64], mappings: &[CacheMapping]) -> usize {
    pointers
        .iter()
        .filter(|&&pointer| !pointer_in_mappings(pointer, mappings))
        .count()
}

/// The outcome of rewriting one authenticated pointer against
/// the cache mappings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthRewriteOutcome {
    pub record: AuthPointerRecord,
    /// The plain target lands outside every mapping: the
    /// pointer is kept as it is instead of rewritten.
    pub kept_as_is: bool,
}

impl AuthRewriteOutcome {
    /// The value the slot holds after the rewrite: the plain
    /// target, or the original word when kept as is.
    pub fn effective_value(&self) -> u64 {
        if self.kept_as_is {
            self.record.original
        } else {
            self.record.plain_target
        }
    }
}

/// Rewrite authenticated pointers to their plain targets.
/// A pointer whose plain target lands outside every mapping
/// is kept as it is and counted in `outside_mapping_count`;
/// it is neither fixed up nor dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthRewriteReport {
    pub outcomes: Vec<AuthRewriteOutcome>,
    pub rewritten_count: usize,
    pub outside_mapping_count: usize,
}

pub fn rewrite_auth_pointers(
    records: impl IntoIterator<Item = AuthPointerRecord>,
    mappings: &[CacheMapping],
) -> AuthRewriteReport {
    let mut report = AuthRewriteReport::default();
    for record in records {
        let kept_as_is = !pointer_in_mappings(record.plain_target, mappings);
        if kept_as_is {
            report.outside_mapping_count += 1;
        } else {
            report.rewritten_count += 1;
        }
        report
            .outcomes
            .push(AuthRewriteOutcome { record, kept_as_is });
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use dyld_compat::arm64e::{encode_rebase, PtrauthKey};

    fn mapping(address: u64, size: u64) -> CacheMapping {
        CacheMapping {
            address,
            size,
            file_offset: 0,
            max_prot: 7,
            init_prot: 5,
        }
    }

    #[test]
    fn versions_1_to_5_accepted() {
        for version in 1..=5u32 {
            assert_eq!(SlideInfoVersion::from_raw(version).unwrap().raw(), version);
            let bytes = version.to_le_bytes();
            assert_eq!(slide_info_version_at(&bytes, 0).unwrap().raw(), version);
        }
    }

    #[test]
    fn versions_outside_1_to_5_refused_typed_naming_version() {
        for version in [0u32, 6, 99, u32::MAX] {
            assert_eq!(
                SlideInfoVersion::from_raw(version),
                Err(SlideInfoError::UnsupportedVersion(version))
            );
            let message = SlideInfoError::UnsupportedVersion(version).to_string();
            assert!(
                message.contains(&format!("unsupported version {version}")),
                "{message}"
            );
            assert!(message.contains("versions 1 to 5"), "{message}");
            let bytes = version.to_le_bytes();
            assert_eq!(
                slide_info_version_at(&bytes, 0),
                Err(SlideInfoError::UnsupportedVersion(version))
            );
        }
        // The version word itself missing is a truncation, not
        // a guessed version.
        assert_eq!(
            slide_info_version_at(&[1, 0], 0),
            Err(SlideInfoError::Truncated { offset: 0 })
        );
        assert_eq!(
            slide_info_version_at(&[0u8; 8], 6),
            Err(SlideInfoError::Truncated { offset: 6 })
        );
    }

    #[test]
    fn auth_rebase_record_preserves_signing_and_plain_target() {
        let image_base = 0x1_8000_0000u64;
        for (key, diversity, blend) in [
            (PtrauthKey::Ia, 0x0000u16, false),
            (PtrauthKey::Ib, 0x1234, true),
            (PtrauthKey::Da, 0xbeef, true),
            (PtrauthKey::Db, 0xffff, false),
        ] {
            let raw = encode_auth_rebase(0x2_4000, key, diversity, blend, 3);
            let record =
                AuthPointerRecord::from_auth_rebase(0x1_8000_1000, raw, image_base).unwrap();
            assert_eq!(record.kind, AuthPointerKind::Rebase);
            assert_eq!(record.kind.relocation_name(), "DSC_AUTH_REBASE");
            assert_eq!(record.plain_target, image_base + 0x2_4000);
            assert_eq!(record.ordinal, None);
            assert_eq!(record.auth.key, key);
            assert_eq!(record.auth.diversity, diversity);
            assert_eq!(record.address_blend(), blend);
            // The preserved signing re-encodes the original word.
            assert_eq!(record.encode(image_base), raw);
        }
    }

    #[test]
    fn auth_bind_record_preserves_signing_and_plain_target() {
        for (key, diversity, blend) in [
            (PtrauthKey::Ia, 0x00ffu16, true),
            (PtrauthKey::Ib, 0x8000, false),
            (PtrauthKey::Da, 0x0001, false),
            (PtrauthKey::Db, 0x5a5a, true),
        ] {
            let raw = encode_auth_bind(7, key, diversity, blend, 1);
            let resolved = 0x1_9000_2000u64;
            let record = AuthPointerRecord::from_auth_bind(0x1_8000_1000, raw, resolved).unwrap();
            assert_eq!(record.kind, AuthPointerKind::Bind);
            assert_eq!(record.kind.relocation_name(), "DSC_AUTH_BIND");
            assert_eq!(record.plain_target, resolved);
            assert_eq!(record.ordinal, Some(7));
            assert_eq!(record.auth.key, key);
            assert_eq!(record.auth.diversity, diversity);
            assert_eq!(record.address_blend(), blend);
            assert_eq!(record.encode(0), raw);
        }
    }

    #[test]
    fn unauthenticated_words_refused_typed() {
        let plain = encode_rebase(0x1000_0200, 0);
        assert_eq!(
            AuthPointerRecord::from_auth_rebase(0x1000, plain, 0),
            Err(SlideInfoError::NotAuthenticated { raw: plain })
        );
        assert_eq!(
            AuthPointerRecord::from_auth_bind(0x1000, plain, 0x2000),
            Err(SlideInfoError::NotAuthenticated { raw: plain })
        );
        // The wrong authenticated form is refused too: a bind
        // word is not a rebase record and vice versa.
        let bind = encode_auth_bind(1, PtrauthKey::Ia, 0, false, 0);
        assert!(matches!(
            AuthPointerRecord::from_auth_rebase(0x1000, bind, 0),
            Err(SlideInfoError::NotAuthenticated { .. })
        ));
        let rebase = encode_auth_rebase(0x100, PtrauthKey::Ia, 0, false, 0);
        assert!(matches!(
            AuthPointerRecord::from_auth_bind(0x1000, rebase, 0x2000),
            Err(SlideInfoError::NotAuthenticated { .. })
        ));
    }

    #[test]
    fn outside_mapping_pointer_kept_as_is_and_counted() {
        let mappings = [
            mapping(0x1_8000_0000, 0x10_0000),
            mapping(0x1_9000_0000, 0x8000),
        ];
        // Half-open ranges: starts inside, ends outside.
        assert!(pointer_in_mappings(0x1_8000_0000, &mappings));
        assert!(pointer_in_mappings(0x1_800f_ffff, &mappings));
        assert!(!pointer_in_mappings(0x1_8010_0000, &mappings));
        assert!(!pointer_in_mappings(0x1_7fff_ffff, &mappings));
        assert_eq!(
            count_outside_mappings(
                &[0x1_8000_1000, 0xdead_0000, 0x1_9000_0000, 0x1_9000_8000],
                &mappings
            ),
            2
        );

        let inside_raw = encode_auth_rebase(0x1000, PtrauthKey::Ia, 0x1111, true, 0);
        let inside =
            AuthPointerRecord::from_auth_rebase(0x1_8000_2000, inside_raw, 0x1_8000_0000).unwrap();
        let outside_raw = encode_auth_bind(3, PtrauthKey::Db, 0x2222, false, 0);
        let outside =
            AuthPointerRecord::from_auth_bind(0x1_8000_2008, outside_raw, 0xdead_0000).unwrap();

        let report = rewrite_auth_pointers([inside, outside], &mappings);
        assert_eq!(report.rewritten_count, 1);
        assert_eq!(report.outside_mapping_count, 1);
        assert_eq!(report.outcomes.len(), 2);
        // Inside: rewritten to the plain target.
        assert!(!report.outcomes[0].kept_as_is);
        assert_eq!(report.outcomes[0].effective_value(), 0x1_8000_1000);
        // Outside: kept exactly as read, signing still recorded.
        assert!(report.outcomes[1].kept_as_is);
        assert_eq!(report.outcomes[1].effective_value(), outside_raw);
        assert_eq!(report.outcomes[1].record.auth.key, PtrauthKey::Db);
        assert_eq!(report.outcomes[1].record.auth.diversity, 0x2222);
    }
}
