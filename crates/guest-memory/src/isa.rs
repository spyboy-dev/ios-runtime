//! arm64e ISA rewriting for hosts without FEAT_PAuth /
//! FEAT_LRCPC (Snapdragon 720G class: Cortex-A76/A55, no
//! PAuth, LRCPC absent on the little cores).
//!
//! Adapted from tiann/iDroid (GPL-3.0) ikernel practice:
//! guest instructions the host CPU cannot execute are
//! rewritten at load/materialize time to plain equivalents
//! instead of trapping per execution (iDroid PR #98 put
//! `braa`/`xpaci` trap cost at 28.9%/7.3% of boot CPU).
//! This module is the shared decoder + word scanner; the
//! section-aware image pass lives in `dyld-compat::nopauth`
//! and the trap-time core in `dyld-compat::pauth_rewrite`,
//! both delegating here so the paths cannot drift.
//!
//! Plain equivalents (every pointer is plain when PAC
//! instructions are rewritten, fixups stored unsigned):
//! signing/authenticating/stripping (`pacia` family,
//! `autia` family, `xpaci`/`xpacd`) become NOP, `braa`/
//! `blraa` (+zero-diversifier forms) become `br`/`blr`,
//! `retaa`/`retab` become `ret`, `ldraa`/`ldrab` become a
//! plain load when the offset fits one. RCpc acquire
//! `ldapr` family becomes `ldar` family (RCsc, stronger
//! ordering, never weaker); `ldapur` family becomes the
//! matching `ldur` family (value/offset preserved, acquire
//! dropped: no acquire-with-offset plain form exists).
//! No plain equivalent, reported not rewritten: `pacga`,
//! out-of-range `ldraa`, `stlur`.

/// `nop`.
pub const NOP: u32 = 0xd503_201f;

/// Which instruction families to rewrite. PAC rewriting is
/// only sound when fixups are stored unsigned (no-PAuth
/// host); RCpc rewriting is independent and must also run
/// on a PAuth host that lacks FEAT_LRCPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsaRewriteOptions {
    pub pac: bool,
    pub rcpc: bool,
}

impl IsaRewriteOptions {
    pub const ALL: Self = Self { pac: true, rcpc: true };
    pub const NONE: Self = Self { pac: false, rcpc: false };

    /// Options for this host: rewrite exactly the families
    /// the silicon cannot execute.
    pub fn for_host() -> Self {
        Self {
            pac: !crate::pac::host_has_pauth(),
            rcpc: !crate::pac::host_has_lrcpc(),
        }
    }

    pub fn any(self) -> bool {
        self.pac || self.rcpc
    }
}

/// Which report counter a rewrite belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsaCounter {
    Xpaci,
    Xpacd,
    Sign,
    Auth,
    Branch,
    Ret,
    Ldraa,
    Rcpc,
}

/// The plain equivalent of one instruction word, when one
/// exists under `options`. `Some(Err(kind))` names an
/// instruction with no single-instruction plain equivalent;
/// `None` is not a PAC/RCpc instruction (or its family is
/// disabled in `options`).
pub fn plain_equivalent(
    word: u32,
    options: IsaRewriteOptions,
) -> Option<Result<(u32, IsaCounter), &'static str>> {
    use IsaCounter::*;
    let rn = (word >> 5) & 0x1f;
    let rd = word & 0x1f;
    if options.rcpc {
        // ldapr/ldaprb/ldaprh Rt, [Rn]: size bits 31:30,
        // fixed 0x38bfc000 bits 29:10, Rn 9:5, Rt 4:0.
        // Becomes ldar family: 0x08dffc00 bits 29:10.
        if word & 0x3fff_fc00 == 0x38bf_c000 {
            return Some(Ok((
                (word & 0xc000_0000) | 0x08df_fc00 | (word & 0x3ff),
                Rcpc,
            )));
        }
        // LDAPUR/STLUR class (FEAT_LRCPC3): bits 29:24 =
        // 011001, opc 23:21, imm9 20:12, bits 11:10 zero.
        // opc 010 unsigned ldapur, 100/110 sign-extending,
        // 000 stlur. Plain ldur family: bits 29:24=111000.
        if (word >> 24) & 0x3f == 0x19 && (word >> 10) & 0x3 == 0 {
            let size = word >> 30;
            let opc = (word >> 21) & 0x7;
            match (opc, size) {
                (0, _) => return Some(Err("stlur")),
                (2, _) | (4, 0..=2) | (6, 0..=1) => {
                    return Some(Ok(((word & 0xc0ff_ffff) | 0x3800_0000, Rcpc)));
                }
                _ => return None,
            }
        }
    }
    if !options.pac {
        return None;
    }
    // xpaci/xpacd Xd.
    if word & 0xffff_ffe0 == 0xdac1_43e0 {
        return Some(Ok((NOP, Xpaci)));
    }
    if word & 0xffff_ffe0 == 0xdac1_47e0 {
        return Some(Ok((NOP, Xpacd)));
    }
    // pacia/pacib/pacda/pacdb Xd, Xn.
    if word & 0xffff_f000 == 0xdac1_0000 {
        return Some(Ok((NOP, Sign)));
    }
    // autia/autib/autda/autdb Xd, Xn.
    if word & 0xffff_f000 == 0xdac1_1000 {
        return Some(Ok((NOP, Auth)));
    }
    // braa/brab Xn, Xm -> br Xn.
    if word & 0xffff_f800 == 0xd71f_0800 {
        return Some(Ok((0xd61f_0000 | (rn << 5), Branch)));
    }
    // blraa/blrab Xn, Xm -> blr Xn.
    if word & 0xffff_f800 == 0xd73f_0800 {
        return Some(Ok((0xd63f_0000 | (rn << 5), Branch)));
    }
    // braaz/brabz Xn -> br Xn.
    if word & 0xffff_f81f == 0xd61f_081f {
        return Some(Ok((0xd61f_0000 | (rn << 5), Branch)));
    }
    // blraaz/blrabz Xn -> blr Xn.
    if word & 0xffff_f81f == 0xd63f_081f {
        return Some(Ok((0xd63f_0000 | (rn << 5), Branch)));
    }
    // retaa/retab -> ret.
    if word & 0xffff_fbff == 0xd65f_0bff {
        return Some(Ok((0xd65f_03c0, Ret)));
    }
    // ldraa/ldrab Xt, [Xn, #offset]: offset is the
    // sign-extended 10-bit (S:imm9) scaled by 8.
    if word & 0xff20_0400 == 0xf820_0400 {
        let imm10 = (((word >> 22) & 1) << 9) | ((word >> 12) & 0x1ff);
        let offset = ((imm10 << 22) as i32 >> 22) * 8;
        let writeback = word & 0x800 != 0;
        let plain = if writeback {
            (-256..=255)
                .contains(&offset)
                .then(|| 0xf840_0c00 | (((offset as u32) & 0x1ff) << 12) | (rn << 5) | rd)
        } else if offset >= 0 {
            Some(0xf940_0000 | (((offset / 8) as u32) << 10) | (rn << 5) | rd)
        } else if offset >= -256 {
            Some(0xf840_0000 | (((offset as u32) & 0x1ff) << 12) | (rn << 5) | rd)
        } else {
            None
        };
        return Some(match plain {
            Some(w) => Ok((w, Ldraa)),
            None => Err("ldraa"),
        });
    }
    // pacga Xd, Xn, Xm: no plain equivalent.
    if word & 0xffe0_fc00 == 0x9ac0_3000 {
        return Some(Err("pacga"));
    }
    None
}

/// Rewrite every aligned PAC/RCpc word in `bytes` under
/// `options`. Returns (rewritten, unrewritten sites).
/// Only executable segments are passed in; an aligned data
/// word matching an encoding is rewritten too (same
/// accepted risk as the `svc` scan, and only on hosts that
/// cannot execute the family at all).
pub fn rewrite_isa_instructions(
    bytes: &mut [u8],
    options: IsaRewriteOptions,
) -> (usize, usize) {
    if !options.any() {
        return (0, 0);
    }
    let (mut rewritten, mut unrewritten) = (0usize, 0usize);
    for chunk in bytes.chunks_exact_mut(4) {
        let word = u32::from_le_bytes(chunk.try_into().unwrap());
        match plain_equivalent(word, options) {
            Some(Ok((replacement, _))) => {
                chunk.copy_from_slice(&replacement.to_le_bytes());
                rewritten += 1;
            }
            Some(Err(_)) => unrewritten += 1,
            None => {}
        }
    }
    (rewritten, unrewritten)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ldapr_becomes_ldar_all_sizes() {
        // ldapr x0,[x1] / ldaprb w2,[x3] / ldaprh w4,[x5]
        for (word, expect) in [
            (0xf8bf_c020u32, 0xc8df_fc20u32),
            (0x38bf_c062, 0x08df_fc62),
            (0x78bf_c0a4, 0x48df_fca4),
        ] {
            assert_eq!(
                plain_equivalent(word, IsaRewriteOptions::ALL),
                Some(Ok((expect, IsaCounter::Rcpc)))
            );
        }
    }

    #[test]
    fn ldapur_becomes_ldur_stlur_refused() {
        // ldapur x0,[x1,#8]: size11 opc010 imm9=8
        let word = 0xd940_8020u32;
        assert_eq!(
            plain_equivalent(word, IsaRewriteOptions::ALL),
            Some(Ok((0xf840_8020, IsaCounter::Rcpc)))
        );
        // stlur x0,[x1,#8]: opc000
        assert_eq!(
            plain_equivalent(0xd900_8020, IsaRewriteOptions::ALL),
            Some(Err("stlur"))
        );
    }

    #[test]
    fn options_gate_families_independently() {
        let pac_only = IsaRewriteOptions { pac: true, rcpc: false };
        let rcpc_only = IsaRewriteOptions { pac: false, rcpc: true };
        // autia x0,x1 and ldapr x0,[x1]
        assert!(plain_equivalent(0xdac1_1020, pac_only).is_some());
        assert!(plain_equivalent(0xf8bf_c020, pac_only).is_none());
        assert!(plain_equivalent(0xdac1_1020, rcpc_only).is_none());
        assert!(plain_equivalent(0xf8bf_c020, rcpc_only).is_some());
        assert!(plain_equivalent(0xdac1_1020, IsaRewriteOptions::NONE).is_none());
    }

    #[test]
    fn scan_rewrites_and_counts() {
        let mut bytes = Vec::new();
        // paciasp (hint, untouched), autia x0,x1, braa x16,x17,
        // ldapr x0,[x1], ret
        for w in [0xd503_233fu32, 0xdac1_1020, 0xd71f_0a11, 0xf8bf_c020, 0xd65f_03c0] {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        assert_eq!(rewrite_isa_instructions(&mut bytes, IsaRewriteOptions::ALL), (3, 0));
        let words: Vec<u32> = bytes
            .chunks_exact(4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
            .collect();
        assert_eq!(words, [0xd503_233f, NOP, 0xd61f_0200, 0xc8df_fc20, 0xd65f_03c0]);
    }
}
