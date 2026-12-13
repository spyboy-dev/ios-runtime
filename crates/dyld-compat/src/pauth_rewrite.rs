//! Trap-time PAuth/RCpc rewrite for private RX images
//! outside the dyld cache.
//!
//! `nopauth` rewrites PAC instructions at load time in the
//! staging copy of an image. That misses code that only
//! becomes executable after load: a private RX mapping
//! outside the dyld cache (a dlopen'ed dylib staged by the
//! guest, a JIT-adjacent RX remap) whose `paciasp`/`autia`
//! or RCpc loads (`ldapr`, `ldapur`) trap SIGILL on a host
//! without FEAT_PAuth/FEAT_LRCPC. The shape adopted here
//! (iDroid 9ca05a1, GPL-3.0, oracle only; notes in
//! `docs/reference/idroid.md` round 73) is: on the first
//! eligible trap, rewrite the trapping word in place to its
//! plain equivalent, complete instruction words only, and
//! fall back to emulation for forms with no plain
//! equivalent. Tracked instruction ranges are forgotten on
//! unmap, replacement, protection change and exec, so a
//! stale range never rewrites unrelated bytes that later
//! land at the same address.
//!
//! This module is the probe-gated core: the decoder, the
//! range tracker with its invalidation rules, and the
//! word/buffer rewrite entry points a trap handler calls.
//! It does not install a signal handler; wiring it into a
//! host SIGILL handler (read the word at the fault PC,
//! `rewrite_at`, make the page writable, store, restore RX,
//! flush icache, resume) is the caller's job and is not
//! done here.
//!
//! Plain equivalents:
//!
//! * HINT-space PAC (`paciasp`, `autiasp`, `pacibsp`,
//!   `autibsp`, the `*z` and `*1716` forms, `xpaclri`)
//!   becomes `nop`. Architecturally these already execute
//!   as NOP without FEAT_PAuth, so they should never trap;
//!   rewriting them anyway is harmless and keeps one code
//!   path for every PAC form a trap handler can see.
//! * Register PAC (`pacia`/`pacib`/`pacda`/`pacdb`,
//!   `autia`/`autib`/`autda`/`autdb`, `xpaci`/`xpacd`)
//!   becomes `nop`: every pointer on this host is plain, so
//!   signing, authenticating and stripping are the identity
//!   (same argument as `nopauth`).
//! * Authenticated branches/returns and `ldraa`/`ldrab`
//!   reuse the `nopauth` decoder (`br`/`blr`/`ret`, plain
//!   load when the offset fits one).
//! * `ldapr`/`ldaprb`/`ldaprh` (RCpc acquire, no offset)
//!   becomes `ldar`/`ldarb`/`ldarh`: same size and
//!   registers, and the RCsc acquire is a stronger ordering
//!   than RCpc, so the rewrite never weakens the program.
//! * `ldapur` family (RCpc acquire with a signed unscaled
//!   offset, FEAT_LRCPC3) becomes the matching `ldur`
//!   family word: same size, sign extension, offset and
//!   registers. There is no acquire-with-offset plain form,
//!   so this one drops the acquire ordering; it is the
//!   value-preserving plain form, and callers that cannot
//!   accept the weaker ordering must emulate instead.
//!
//! No plain equivalent, refused typed for emulation
//! fallback: `pacga` (the result is a PAC value guest code
//! may compare), `ldraa`/`ldrab` whose offset fits no
//! single plain load, and `stlur` (store-release with an
//! offset; `stur` drops the release and `stlr` has no
//! offset).

use crate::nopauth::{plain_equivalent, Counter, NOP};

/// Which family an unsupported instruction belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstrKind {
    /// HINT-space PAC (`paciasp` and friends), by HINT
    /// number.
    HintPac(u8),
    /// `pacia`/`pacib`/`pacda`/`pacdb`.
    PacSign,
    /// `autia`/`autib`/`autda`/`autdb`.
    PacAuth,
    /// `xpaci`/`xpacd`.
    Xpac,
    /// `braa`/`blraa` and the zero-diversifier forms.
    BranchAuth,
    /// `retaa`/`retab`.
    RetAuth,
    /// `ldraa`/`ldrab`.
    Ldraa,
    /// `ldapr`/`ldaprb`/`ldaprh`.
    RcpcAcquire,
    /// `ldapur` family.
    RcpcAcquireOffset,
}

/// Result of decoding one instruction word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decode {
    /// Unsupported here, with a plain equivalent word.
    Plain {
        kind: InstrKind,
        name: &'static str,
        replacement: u32,
    },
    /// Unsupported here and no single plain word preserves
    /// it; the caller emulates this site.
    NoPlainEquivalent { name: &'static str },
    /// Not a PAuth/RCpc instruction this module handles
    /// (plain code, data, or an unallocated encoding).
    NotUnsupported,
}

/// HINT numbers of the HINT-space PAC instructions:
/// xpaclri 7, pacia1716 8, pacib1716 10, autia1716 12,
/// autib1716 14, paciaz 24, paciasp 25, pacibz 26,
/// pacibsp 27, autiaz 28, autiasp 29, autibz 30,
/// autibsp 31.
fn hint_pac_name(hint: u8) -> Option<&'static str> {
    Some(match hint {
        7 => "xpaclri",
        8 => "pacia1716",
        10 => "pacib1716",
        12 => "autia1716",
        14 => "autib1716",
        24 => "paciaz",
        25 => "paciasp",
        26 => "pacibz",
        27 => "pacibsp",
        28 => "autiaz",
        29 => "autiasp",
        30 => "autibz",
        31 => "autibsp",
        _ => return None,
    })
}

/// Decode one instruction word. Pure: no range checks, no
/// writes. Range eligibility is the tracker's job.
pub fn decode(word: u32) -> Decode {
    // HINT space: 0xd503201f with the HINT number in
    // bits 11:5.
    if word & 0xffff_f01f == 0xd503_201f {
        let hint = ((word >> 5) & 0x7f) as u8;
        if let Some(name) = hint_pac_name(hint) {
            return Decode::Plain {
                kind: InstrKind::HintPac(hint),
                name,
                replacement: NOP,
            };
        }
        return Decode::NotUnsupported;
    }
    // ldapr/ldaprb/ldaprh Rt, [Rn]: size in bits 31:30,
    // fixed 0x38bfc000 in bits 29:10 (the unscaled-load
    // class with opc 101 and the offset field all ones),
    // Rn in bits 9:5, Rt in bits 4:0. Becomes ldar with
    // the same size and registers: 0x08dffc00 in
    // bits 29:10.
    if word & 0x3fff_fc00 == 0x38bf_c000 {
        let name = match word >> 30 {
            0 => "ldaprb",
            1 => "ldaprh",
            _ => "ldapr",
        };
        return Decode::Plain {
            kind: InstrKind::RcpcAcquire,
            name,
            replacement: (word & 0xc000_0000) | 0x08df_fc00 | (word & 0x3ff),
        };
    }
    // LDAPUR/STLUR class (FEAT_LRCPC3): bits 29:24 are
    // 011001, opc in bits 23:21, imm9 in bits 20:12,
    // bits 11:10 zero, Rn/Rt as usual. opc 010 is the
    // unsigned ldapur, 100/110 the sign-extending forms,
    // 000 is stlur. The plain ldur family is the same
    // word with bits 29:24 = 111000.
    if (word >> 24) & 0x3f == 0x19 && (word >> 10) & 0x3 == 0 {
        let size = word >> 30;
        let opc = (word >> 21) & 0x7;
        match (opc, size) {
            (0, _) => return Decode::NoPlainEquivalent { name: "stlur" },
            (2, _) | (4, 0..=2) | (6, 0..=1) => {
                let name = match (opc, size) {
                    (2, 0) => "ldapurb",
                    (2, 1) => "ldapurh",
                    (2, _) => "ldapur",
                    (4, 0) => "ldapursb",
                    (4, 1) => "ldapursh",
                    (4, _) => "ldapursw",
                    (6, 0) => "ldapursb",
                    _ => "ldapursh",
                };
                return Decode::Plain {
                    kind: InstrKind::RcpcAcquireOffset,
                    name,
                    replacement: (word & 0xc0ff_ffff) | 0x3800_0000,
                };
            }
            // Unallocated size/opc combinations in this
            // class are not instructions we can name.
            _ => return Decode::NotUnsupported,
        }
    }
    // Everything else PAuth (register sign/auth, xpac,
    // authenticated branch/ret, ldraa, pacga) shares the
    // load-time decoder so the two paths cannot drift.
    match plain_equivalent(word) {
        Some(Ok((replacement, counter))) => {
            let (kind, name) = match counter {
                Counter::Xpaci => (InstrKind::Xpac, "xpaci"),
                Counter::Xpacd => (InstrKind::Xpac, "xpacd"),
                Counter::Sign => (InstrKind::PacSign, pac_reg_name(word, true)),
                Counter::Auth => (InstrKind::PacAuth, pac_reg_name(word, false)),
                Counter::Branch => (InstrKind::BranchAuth, "braa/blraa"),
                Counter::Ret => (InstrKind::RetAuth, "retaa/retab"),
                Counter::Ldraa => (InstrKind::Ldraa, "ldraa/ldrab"),
            };
            Decode::Plain {
                kind,
                name,
                replacement,
            }
        }
        Some(Err(name)) => Decode::NoPlainEquivalent { name },
        None => Decode::NotUnsupported,
    }
}

/// `pacia` family name from the key bits 11:10.
fn pac_reg_name(word: u32, sign: bool) -> &'static str {
    match (sign, (word >> 10) & 0x3) {
        (true, 0) => "pacia",
        (true, 1) => "pacib",
        (true, 2) => "pacda",
        (true, _) => "pacdb",
        (false, 0) => "autia",
        (false, 1) => "autib",
        (false, 2) => "autda",
        (false, _) => "autdb",
    }
}

/// Mapping attributes a tracked range must have. Only
/// private RX ranges outside the dyld cache are eligible:
/// shared mappings would rewrite another process's bytes,
/// non-executable ranges are data, and cache code is the
/// load-time `nopauth` pass's job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeAttrs {
    pub readable: bool,
    pub executable: bool,
    pub private: bool,
    pub in_dyld_cache: bool,
}

impl RangeAttrs {
    pub const PRIVATE_RX: RangeAttrs = RangeAttrs {
        readable: true,
        executable: true,
        private: true,
        in_dyld_cache: false,
    };

    fn eligible(self) -> bool {
        self.readable && self.executable && self.private && !self.in_dyld_cache
    }
}

/// Why a range was not tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackError {
    /// Zero length, or start + len overflows.
    BadRange,
    /// Not private RX outside the dyld cache.
    Ineligible(RangeAttrs),
    /// The range holds no complete aligned instruction
    /// word, so nothing in it could ever be rewritten.
    NoCompleteWord,
}

/// Why a word was not rewritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Address is not 4-byte aligned; AArch64 instructions
    /// are complete aligned words only.
    UnalignedAddress(u64),
    /// Address is outside every tracked range (never
    /// tracked, a data gap between sections, or forgotten
    /// by unmap/replacement/protect/exec).
    OutOfRange(u64),
    /// Address is inside a tracked range but the word
    /// straddles its end, so it is not a complete word
    /// inside the range.
    IncompleteWord(u64),
    /// The word is not a PAuth/RCpc instruction.
    NotUnsupported(u32),
    /// The word is unsupported here and has no plain
    /// equivalent; emulate this site.
    NoPlainEquivalent { name: &'static str, word: u32 },
}

/// One rewritten word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rewrite {
    pub addr: u64,
    pub kind: InstrKind,
    pub name: &'static str,
    pub original: u32,
    pub replacement: u32,
}

/// Counts from one `rewrite_buffer` pass.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BufferReport {
    pub rewritten: Vec<Rewrite>,
    /// Complete aligned words inside tracked ranges that
    /// are unsupported with no plain equivalent, left in
    /// place for emulation: (address, name).
    pub no_plain_equivalent: Vec<(u64, &'static str)>,
    /// Complete aligned words skipped because they sit
    /// outside every tracked range (data gaps included).
    pub skipped_out_of_range: usize,
}

/// Tracked private-RX instruction ranges, kept sorted and
/// merged (overlapping or adjacent ranges coalesce; a data
/// gap between sections is never swallowed).
#[derive(Debug, Clone, Default)]
pub struct RangeTracker {
    ranges: Vec<(u64, u64)>, // [start, end)
}

impl RangeTracker {
    pub fn new() -> RangeTracker {
        RangeTracker { ranges: Vec::new() }
    }

    pub fn ranges(&self) -> &[(u64, u64)] {
        &self.ranges
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Track one instruction section / RX remap range.
    pub fn track(&mut self, start: u64, len: u64, attrs: RangeAttrs) -> Result<(), TrackError> {
        if !attrs.eligible() {
            return Err(TrackError::Ineligible(attrs));
        }
        let end = checked_end(start, len)?;
        // At least one complete aligned word must fit.
        let first = align_up(start);
        if first.checked_add(4).map_or(true, |w| w > end) {
            return Err(TrackError::NoCompleteWord);
        }
        self.insert(start, end);
        Ok(())
    }

    /// A tracked range was remapped: the tracked bytes in
    /// `[old_start, old_start + len)` now live at
    /// `new_start`. Whatever was tracked at the destination
    /// is replaced (forgotten) first. `new_start` may be
    /// unaligned; eligibility then covers only the complete
    /// aligned words inside the shifted range, and a word
    /// straddling either edge is refused, never partially
    /// rewritten.
    pub fn note_remap(&mut self, old_start: u64, len: u64, new_start: u64) {
        let (Some(old_end), Some(new_end)) =
            (old_start.checked_add(len), new_start.checked_add(len))
        else {
            // An overflowing remap cannot be modeled;
            // forget everything it might touch rather than
            // keep a range that could rewrite wrong bytes.
            self.forget_range(old_start, u64::MAX);
            self.forget_range(new_start, u64::MAX);
            return;
        };
        // Collect the tracked pieces being moved, forget
        // the source and the destination, then insert the
        // pieces at their shifted addresses.
        let mut moved: Vec<(u64, u64)> = Vec::new();
        for &(s, e) in &self.ranges {
            let (s, e) = (s.max(old_start), e.min(old_end));
            if s < e {
                moved.push((new_start + (s - old_start), new_start + (e - old_start)));
            }
        }
        self.forget_range(old_start, old_end);
        self.forget_range(new_start, new_end);
        for (s, e) in moved {
            self.insert(s, e);
        }
    }

    /// The range was unmapped: forget the overlap. A
    /// partial unmap trims or splits tracked ranges; the
    /// remainder stays tracked.
    pub fn forget_unmap(&mut self, start: u64, len: u64) {
        self.forget_span(start, len);
    }

    /// The range was replaced by a new mapping at the same
    /// address: forget the overlap. The replacement must be
    /// re-tracked explicitly if it is eligible.
    pub fn forget_replacement(&mut self, start: u64, len: u64) {
        self.forget_span(start, len);
    }

    /// A protection change touched the range: forget the
    /// overlap even if the new protection is still RX. The
    /// bytes may have been writable in between, so the
    /// section identity the range stood for is gone; the
    /// caller re-tracks after re-establishing RX.
    pub fn forget_protect(&mut self, start: u64, len: u64) {
        self.forget_span(start, len);
    }

    /// Exec: the whole address space is replaced.
    pub fn forget_exec(&mut self) {
        self.ranges.clear();
    }

    /// Whether the complete aligned word at `addr` lies
    /// inside a tracked range.
    pub fn contains_word(&self, addr: u64) -> bool {
        addr % 4 == 0
            && addr
                .checked_add(4)
                .map_or(false, |end| self.range_covering(addr, end))
    }

    /// Rewrite decision for one trapping word: the trap
    /// handler reads `word` at the fault PC `addr`, and on
    /// `Ok` stores `replacement` back. Refusals are typed
    /// so the handler can tell emulation fallback
    /// (`NoPlainEquivalent`) from a word it must not touch
    /// (everything else).
    pub fn rewrite_at(&self, addr: u64, word: u32) -> Result<Rewrite, Refusal> {
        if addr % 4 != 0 {
            return Err(Refusal::UnalignedAddress(addr));
        }
        let Some(end) = addr.checked_add(4) else {
            return Err(Refusal::OutOfRange(addr));
        };
        if !self.range_covering(addr, end) {
            // Inside a range but straddling its end is a
            // different fault than wholly outside.
            if self.ranges.iter().any(|&(s, e)| s <= addr && addr < e) {
                return Err(Refusal::IncompleteWord(addr));
            }
            return Err(Refusal::OutOfRange(addr));
        }
        match decode(word) {
            Decode::Plain {
                kind,
                name,
                replacement,
            } => Ok(Rewrite {
                addr,
                kind,
                name,
                original: word,
                replacement,
            }),
            Decode::NoPlainEquivalent { name } => Err(Refusal::NoPlainEquivalent { name, word }),
            Decode::NotUnsupported => Err(Refusal::NotUnsupported(word)),
        }
    }

    /// Rewrite every eligible word in a buffer mapped at
    /// `base`. Only complete aligned words fully inside a
    /// tracked range are touched; words in data gaps,
    /// trailing partial bytes, and plain code are left
    /// alone. `base` may be unaligned: scanning starts at
    /// the first aligned address inside the buffer.
    pub fn rewrite_buffer(&self, base: u64, bytes: &mut [u8]) -> BufferReport {
        let mut report = BufferReport::default();
        // Byte offset of the first 4-aligned address.
        let mut offset = ((4 - (base % 4)) % 4) as usize;
        while offset + 4 <= bytes.len() {
            let addr = base + offset as u64;
            let word = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            match self.rewrite_at(addr, word) {
                Ok(rewrite) => {
                    bytes[offset..offset + 4].copy_from_slice(&rewrite.replacement.to_le_bytes());
                    report.rewritten.push(rewrite);
                }
                Err(Refusal::NoPlainEquivalent { name, .. }) => {
                    report.no_plain_equivalent.push((addr, name));
                }
                Err(Refusal::OutOfRange(_)) | Err(Refusal::IncompleteWord(_)) => {
                    report.skipped_out_of_range += 1;
                }
                Err(Refusal::NotUnsupported(_)) | Err(Refusal::UnalignedAddress(_)) => {}
            }
            offset += 4;
        }
        report
    }

    fn range_covering(&self, start: u64, end: u64) -> bool {
        self.ranges.iter().any(|&(s, e)| s <= start && end <= e)
    }

    fn insert(&mut self, start: u64, end: u64) {
        if start >= end {
            return;
        }
        let mut merged = (start, end);
        let mut kept: Vec<(u64, u64)> = Vec::with_capacity(self.ranges.len() + 1);
        for &(s, e) in &self.ranges {
            if e < merged.0 || s > merged.1 {
                kept.push((s, e));
            } else {
                // Overlap or adjacency (e == merged.0 or
                // s == merged.1): coalesce. A real gap
                // (e < merged.0) is kept separate above.
                merged.0 = merged.0.min(s);
                merged.1 = merged.1.max(e);
            }
        }
        kept.push(merged);
        kept.sort_unstable();
        self.ranges = kept;
    }

    fn forget_span(&mut self, start: u64, len: u64) {
        // An overflowing span forgets to the top of the
        // address space rather than wrapping.
        let end = start.checked_add(len).unwrap_or(u64::MAX);
        if len > 0 {
            self.forget_range(start, end);
        }
    }

    fn forget_range(&mut self, start: u64, end: u64) {
        if start >= end {
            return;
        }
        let mut kept: Vec<(u64, u64)> = Vec::with_capacity(self.ranges.len());
        for &(s, e) in &self.ranges {
            if e <= start || s >= end {
                kept.push((s, e));
                continue;
            }
            if s < start {
                kept.push((s, start));
            }
            if e > end {
                kept.push((end, e));
            }
        }
        self.ranges = kept;
    }
}

fn checked_end(start: u64, len: u64) -> Result<u64, TrackError> {
    if len == 0 {
        return Err(TrackError::BadRange);
    }
    start.checked_add(len).ok_or(TrackError::BadRange)
}

fn align_up(addr: u64) -> u64 {
    addr.saturating_add(3) & !3
}

#[cfg(test)]
mod tests {
    use super::*;

    // Encodings verified against clang
    // (-march=armv9.4-a+pauth) output.
    const PACIASP: u32 = 0xd503_233f;
    const AUTIASP: u32 = 0xd503_23bf;
    const PACIBSP: u32 = 0xd503_237f;
    const AUTIBSP: u32 = 0xd503_23ff;
    const XPACLRI: u32 = 0xd503_20ff;
    const PACIA1716: u32 = 0xd503_211f;
    const PACIB1716: u32 = 0xd503_215f;
    const AUTIA1716: u32 = 0xd503_219f;
    const AUTIB1716: u32 = 0xd503_21df;
    const PACIAZ: u32 = 0xd503_231f;
    const PACIBZ: u32 = 0xd503_235f;
    const AUTIAZ: u32 = 0xd503_239f;
    const AUTIBZ: u32 = 0xd503_23df;
    const PACIA_X0_X1: u32 = 0xdac1_0020;
    const PACIB_X2_X3: u32 = 0xdac1_0462;
    const PACDA_X4_X5: u32 = 0xdac1_08a4;
    const PACDB_X6_X7: u32 = 0xdac1_0ce6;
    const AUTIA_X0_X1: u32 = 0xdac1_1020;
    const AUTIB_X2_X3: u32 = 0xdac1_1462;
    const AUTDA_X4_X5: u32 = 0xdac1_18a4;
    const AUTDB_X6_X7: u32 = 0xdac1_1ce6;
    const XPACI_X5: u32 = 0xdac1_43e5;
    const XPACD_X6: u32 = 0xdac1_47e6;
    const PACGA_X0_X1_X2: u32 = 0x9ac2_3020;
    const BRAA_X16_X17: u32 = 0xd71f_0a11;
    const BR_X16: u32 = 0xd61f_0200;
    const LDAPR_X0_X1: u32 = 0xf8bf_c020;
    const LDAPR_W0_X1: u32 = 0xb8bf_c020;
    const LDAPRB_W0_X1: u32 = 0x38bf_c020;
    const LDAPRH_W0_X1: u32 = 0x78bf_c020;
    const LDAR_X0_X1: u32 = 0xc8df_fc20;
    const LDAR_W0_X1: u32 = 0x88df_fc20;
    const LDARB_W0_X1: u32 = 0x08df_fc20;
    const LDARH_W0_X1: u32 = 0x48df_fc20;
    const LDAPUR_X0_X1_8: u32 = 0xd940_8020;
    const LDAPUR_W0_X1_NEG4: u32 = 0x995f_c020;
    const LDAPURB_W0_X1_3: u32 = 0x1940_3020;
    const LDAPURH_W0_X1_6: u32 = 0x5940_6020;
    const LDAPURSB_X0_X1_1: u32 = 0x1980_1020;
    const LDAPURSH_X0_X1_2: u32 = 0x5980_2020;
    const LDAPURSW_X0_X1_4: u32 = 0x9980_4020;
    const LDAPURSB_W0_X1_1: u32 = 0x19c0_1020;
    const LDAPURSH_W0_X1_2: u32 = 0x59c0_2020;
    const LDUR_X0_X1_8: u32 = 0xf840_8020;
    const LDUR_W0_X1_NEG4: u32 = 0xb85f_c020;
    const LDURB_W0_X1_3: u32 = 0x3840_3020;
    const LDURH_W0_X1_6: u32 = 0x7840_6020;
    const LDURSB_X0_X1_1: u32 = 0x3880_1020;
    const LDURSH_X0_X1_2: u32 = 0x7880_2020;
    const LDURSW_X0_X1_4: u32 = 0xb880_4020;
    const LDURSB_W0_X1_1: u32 = 0x38c0_1020;
    const LDURSH_W0_X1_2: u32 = 0x78c0_2020;
    const STLUR_X0_X1_8: u32 = 0xd900_8020;
    const ADD_X0_X0_1: u32 = 0x9100_0400;
    const YIELD: u32 = 0xd503_203f;

    fn plain(word: u32) -> (InstrKind, &'static str, u32) {
        match decode(word) {
            Decode::Plain {
                kind,
                name,
                replacement,
            } => (kind, name, replacement),
            other => panic!("{word:#010x} should decode plain, got {other:?}"),
        }
    }

    #[test]
    fn probe_hint_pac_rewrites_to_nop() {
        for (word, name) in [
            (PACIASP, "paciasp"),
            (AUTIASP, "autiasp"),
            (PACIBSP, "pacibsp"),
            (AUTIBSP, "autibsp"),
            (XPACLRI, "xpaclri"),
            (PACIA1716, "pacia1716"),
            (PACIB1716, "pacib1716"),
            (AUTIA1716, "autia1716"),
            (AUTIB1716, "autib1716"),
            (PACIAZ, "paciaz"),
            (PACIBZ, "pacibz"),
            (AUTIAZ, "autiaz"),
            (AUTIBZ, "autibz"),
        ] {
            let (kind, got, replacement) = plain(word);
            assert!(matches!(kind, InstrKind::HintPac(_)), "{name}");
            assert_eq!(got, name);
            assert_eq!(replacement, NOP, "{name}");
        }
        // Other HINTs are plain code, not ours.
        assert_eq!(decode(YIELD), Decode::NotUnsupported);
        assert_eq!(decode(NOP), Decode::NotUnsupported);
    }

    #[test]
    fn probe_register_pac_rewrites_to_nop() {
        for (word, name) in [
            (PACIA_X0_X1, "pacia"),
            (PACIB_X2_X3, "pacib"),
            (PACDA_X4_X5, "pacda"),
            (PACDB_X6_X7, "pacdb"),
            (AUTIA_X0_X1, "autia"),
            (AUTIB_X2_X3, "autib"),
            (AUTDA_X4_X5, "autda"),
            (AUTDB_X6_X7, "autdb"),
            (XPACI_X5, "xpaci"),
            (XPACD_X6, "xpacd"),
        ] {
            let (_, got, replacement) = plain(word);
            assert_eq!(got, name);
            assert_eq!(replacement, NOP, "{name}");
        }
        let (kind, _, replacement) = plain(BRAA_X16_X17);
        assert_eq!(kind, InstrKind::BranchAuth);
        assert_eq!(replacement, BR_X16);
    }

    #[test]
    fn probe_rcpc_rewrites_to_plain_loads() {
        for (word, name, want) in [
            (LDAPR_X0_X1, "ldapr", LDAR_X0_X1),
            (LDAPR_W0_X1, "ldapr", LDAR_W0_X1),
            (LDAPRB_W0_X1, "ldaprb", LDARB_W0_X1),
            (LDAPRH_W0_X1, "ldaprh", LDARH_W0_X1),
        ] {
            let (kind, got, replacement) = plain(word);
            assert_eq!(kind, InstrKind::RcpcAcquire);
            assert_eq!(got, name);
            assert_eq!(replacement, want, "{name}");
        }
        for (word, name, want) in [
            (LDAPUR_X0_X1_8, "ldapur", LDUR_X0_X1_8),
            (LDAPUR_W0_X1_NEG4, "ldapur", LDUR_W0_X1_NEG4),
            (LDAPURB_W0_X1_3, "ldapurb", LDURB_W0_X1_3),
            (LDAPURH_W0_X1_6, "ldapurh", LDURH_W0_X1_6),
            (LDAPURSB_X0_X1_1, "ldapursb", LDURSB_X0_X1_1),
            (LDAPURSH_X0_X1_2, "ldapursh", LDURSH_X0_X1_2),
            (LDAPURSW_X0_X1_4, "ldapursw", LDURSW_X0_X1_4),
            (LDAPURSB_W0_X1_1, "ldapursb", LDURSB_W0_X1_1),
            (LDAPURSH_W0_X1_2, "ldapursh", LDURSH_W0_X1_2),
        ] {
            let (kind, got, replacement) = plain(word);
            assert_eq!(kind, InstrKind::RcpcAcquireOffset);
            assert_eq!(got, name);
            assert_eq!(replacement, want, "{name}");
        }
        // The plain forms themselves are not unsupported.
        for word in [LDAR_X0_X1, LDUR_X0_X1_8, ADD_X0_X0_1] {
            assert_eq!(decode(word), Decode::NotUnsupported, "{word:#010x}");
        }
    }

    #[test]
    fn probe_no_plain_equivalent_refused_typed() {
        assert_eq!(
            decode(PACGA_X0_X1_X2),
            Decode::NoPlainEquivalent { name: "pacga" }
        );
        assert_eq!(
            decode(STLUR_X0_X1_8),
            Decode::NoPlainEquivalent { name: "stlur" }
        );
        // Unallocated size/opc in the LDAPUR class (opc 110
        // at size 11) is not named as an instruction.
        let bogus = 0xd9c0_0020;
        assert_eq!(decode(bogus), Decode::NotUnsupported);
    }

    fn tracker_with(sections: &[(u64, u64)]) -> RangeTracker {
        let mut tracker = RangeTracker::new();
        for &(start, len) in sections {
            tracker.track(start, len, RangeAttrs::PRIVATE_RX).unwrap();
        }
        tracker
    }

    #[test]
    fn probe_track_rejects_ineligible_and_wordless_ranges() {
        let mut tracker = RangeTracker::new();
        for attrs in [
            RangeAttrs {
                private: false,
                ..RangeAttrs::PRIVATE_RX
            },
            RangeAttrs {
                executable: false,
                ..RangeAttrs::PRIVATE_RX
            },
            RangeAttrs {
                readable: false,
                ..RangeAttrs::PRIVATE_RX
            },
            RangeAttrs {
                in_dyld_cache: true,
                ..RangeAttrs::PRIVATE_RX
            },
        ] {
            assert_eq!(
                tracker.track(0x1000, 0x100, attrs),
                Err(TrackError::Ineligible(attrs))
            );
        }
        assert_eq!(
            tracker.track(0x1000, 0, RangeAttrs::PRIVATE_RX),
            Err(TrackError::BadRange)
        );
        assert_eq!(
            tracker.track(u64::MAX - 3, 8, RangeAttrs::PRIVATE_RX),
            Err(TrackError::BadRange)
        );
        // 3 bytes at an aligned start, and 5 bytes starting
        // 2 into a word: no complete aligned word either way.
        assert_eq!(
            tracker.track(0x1000, 3, RangeAttrs::PRIVATE_RX),
            Err(TrackError::NoCompleteWord)
        );
        assert_eq!(
            tracker.track(0x1002, 5, RangeAttrs::PRIVATE_RX),
            Err(TrackError::NoCompleteWord)
        );
        assert!(tracker.is_empty());
    }

    #[test]
    fn probe_rewrite_at_range_and_gap_rules() {
        // Two sections with a data gap between them.
        let tracker = tracker_with(&[(0x1000, 0x10), (0x2000, 0x10)]);
        let ok = tracker.rewrite_at(0x1000, PACIASP).unwrap();
        assert_eq!(ok.replacement, NOP);
        assert_eq!(ok.name, "paciasp");
        // Data gap and wholly outside: refused, word intact
        // by construction (rewrite_at never writes).
        assert_eq!(
            tracker.rewrite_at(0x1010, PACIASP),
            Err(Refusal::OutOfRange(0x1010))
        );
        assert_eq!(
            tracker.rewrite_at(0x3000, LDAPR_X0_X1),
            Err(Refusal::OutOfRange(0x3000))
        );
        // Unaligned PC: refused before any range check.
        assert_eq!(
            tracker.rewrite_at(0x1002, PACIASP),
            Err(Refusal::UnalignedAddress(0x1002))
        );
        // Plain code inside a range is not rewritten.
        assert_eq!(
            tracker.rewrite_at(0x1004, ADD_X0_X0_1),
            Err(Refusal::NotUnsupported(ADD_X0_X0_1))
        );
        // No-plain-equivalent inside a range: typed, for
        // emulation fallback.
        assert_eq!(
            tracker.rewrite_at(0x2000, PACGA_X0_X1_X2),
            Err(Refusal::NoPlainEquivalent {
                name: "pacga",
                word: PACGA_X0_X1_X2
            })
        );
    }

    #[test]
    fn probe_incomplete_word_at_range_end_refused() {
        // Range ends mid-word: [0x1000, 0x1006).
        let tracker = tracker_with(&[(0x1000, 6)]);
        assert!(tracker.contains_word(0x1000));
        assert!(!tracker.contains_word(0x1004));
        assert_eq!(
            tracker.rewrite_at(0x1004, PACIASP),
            Err(Refusal::IncompleteWord(0x1004))
        );
    }

    #[test]
    fn probe_invalidation_drops_ranges() {
        // Unmap: partial overlap trims, remainder stays.
        let mut tracker = tracker_with(&[(0x1000, 0x40)]);
        tracker.forget_unmap(0x1000, 0x10);
        assert_eq!(tracker.ranges(), &[(0x1010, 0x1040)]);
        assert_eq!(
            tracker.rewrite_at(0x1000, PACIASP),
            Err(Refusal::OutOfRange(0x1000))
        );
        assert!(tracker.rewrite_at(0x1010, PACIASP).is_ok());
        // Unmap through the middle splits the range; the
        // hole is a data gap now.
        tracker.forget_unmap(0x1020, 0x10);
        assert_eq!(tracker.ranges(), &[(0x1010, 0x1020), (0x1030, 0x1040)]);
        assert_eq!(
            tracker.rewrite_at(0x1020, PACIASP),
            Err(Refusal::OutOfRange(0x1020))
        );

        // Replacement and protection change forget too,
        // even though bytes may sit at the same address.
        let mut tracker = tracker_with(&[(0x1000, 0x40)]);
        tracker.forget_replacement(0x1000, 0x40);
        assert!(tracker.is_empty());
        let mut tracker = tracker_with(&[(0x1000, 0x40)]);
        tracker.forget_protect(0x1010, 0x10);
        assert_eq!(tracker.ranges(), &[(0x1000, 0x1010), (0x1020, 0x1040)]);

        // Exec forgets everything.
        let mut tracker = tracker_with(&[(0x1000, 0x40), (0x2000, 0x40)]);
        tracker.forget_exec();
        assert!(tracker.is_empty());
        assert_eq!(
            tracker.rewrite_at(0x1000, PACIASP),
            Err(Refusal::OutOfRange(0x1000))
        );
    }

    #[test]
    fn probe_unaligned_remap_handled() {
        let mut tracker = tracker_with(&[(0x1000, 0x10)]);
        // Remap the section 2 bytes off alignment.
        tracker.note_remap(0x1000, 0x10, 0x2002);
        assert_eq!(tracker.ranges(), &[(0x2002, 0x2012)]);
        // Source is forgotten.
        assert_eq!(
            tracker.rewrite_at(0x1000, PACIASP),
            Err(Refusal::OutOfRange(0x1000))
        );
        // The shifted first word straddles the range start:
        // its aligned address is outside, refused.
        assert_eq!(
            tracker.rewrite_at(0x2000, PACIASP),
            Err(Refusal::OutOfRange(0x2000))
        );
        // Complete aligned words inside the shifted range
        // are eligible; the tail word straddling the end
        // is not.
        assert!(tracker.rewrite_at(0x2004, PACIASP).is_ok());
        assert!(tracker.rewrite_at(0x2008, LDAPR_X0_X1).is_ok());
        assert_eq!(
            tracker.rewrite_at(0x2010, PACIASP),
            Err(Refusal::IncompleteWord(0x2010))
        );
    }

    #[test]
    fn probe_remap_replaces_destination_and_keeps_remainder() {
        // Section A at 0x1000 (0x20), section B at 0x2000.
        // Remapping half of A onto B forgets B's overlap and
        // leaves A's unmoved half tracked.
        let mut tracker = tracker_with(&[(0x1000, 0x20), (0x2000, 0x20)]);
        tracker.note_remap(0x1000, 0x10, 0x2000);
        assert_eq!(tracker.ranges(), &[(0x1010, 0x1020), (0x2000, 0x2020)]);
        // The destination range is the moved piece plus
        // B's surviving tail, merged adjacently.
        assert!(tracker.rewrite_at(0x2000, PACIASP).is_ok());
        assert!(tracker.rewrite_at(0x1010, PACIASP).is_ok());
    }

    #[test]
    fn probe_rewrite_buffer_complete_words_only() {
        // Buffer at 0x1000, tracked [0x1000,0x1008) and
        // [0x1010,0x1018); gap words encode PAC but must
        // not be touched. Trailing 2 bytes are a partial
        // word.
        let tracker = tracker_with(&[(0x1000, 8), (0x1010, 8)]);
        let mut bytes: Vec<u8> = [
            PACIASP,
            LDAPR_X0_X1,
            PACIASP,
            ADD_X0_X0_1,
            PACGA_X0_X1_X2,
            AUTIASP,
        ]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
        bytes.extend_from_slice(&[0x3f, 0x23]);
        let report = tracker.rewrite_buffer(0x1000, &mut bytes);
        let word = |i: usize| u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(word(0), NOP);
        assert_eq!(word(1), LDAR_X0_X1);
        assert_eq!(word(2), PACIASP, "data-gap word untouched");
        assert_eq!(word(3), ADD_X0_X0_1);
        assert_eq!(
            word(4),
            PACGA_X0_X1_X2,
            "no plain equivalent, left for emulation"
        );
        assert_eq!(word(5), NOP);
        assert_eq!(&bytes[24..], &[0x3f, 0x23], "partial tail untouched");
        assert_eq!(report.rewritten.len(), 3);
        assert_eq!(report.no_plain_equivalent, vec![(0x1010, "pacga")]);
        assert_eq!(report.skipped_out_of_range, 2);
    }

    #[test]
    fn probe_rewrite_buffer_unaligned_base() {
        // Buffer mapped 2 bytes off alignment; the tracked
        // range covers it. Scanning starts at the first
        // aligned address, so the word split across the
        // buffer head is never rewritten.
        let tracker = tracker_with(&[(0x1000, 0x20)]);
        let mut bytes = vec![0u8; 2];
        bytes.extend(PACIASP.to_le_bytes());
        bytes.extend(LDAPUR_X0_X1_8.to_le_bytes());
        let report = tracker.rewrite_buffer(0x1002, &mut bytes);
        // Aligned addresses inside the buffer: 0x1004
        // (bytes 2..6, paciasp) and 0x1008 (bytes 6..10,
        // ldapur). Both are complete aligned words inside
        // the tracked range and rewrite; the 2 head bytes
        // before 0x1004 are never part of a word.
        assert_eq!(report.rewritten.len(), 2);
        assert_eq!(report.rewritten[0].addr, 0x1004);
        assert_eq!(report.rewritten[1].addr, 0x1008);
        assert_eq!(&bytes[2..6], &NOP.to_le_bytes());
        assert_eq!(&bytes[6..10], &LDUR_X0_X1_8.to_le_bytes());
        assert_eq!(&bytes[0..2], &[0, 0]);
    }
}
