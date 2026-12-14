//! Slide info v5 page-chain walker with per-step page bounds.
//!
//! Defensive rule (round 83 oracle, `docs/reference/reflet-dsc.md`):
//! the first hop (`page_starts[i]`, a raw `u16`) and every stride
//! decoded from a chain word are cache-controlled, so before any
//! read or write the walker checks that `location + 8` stays
//! inside the page contents and refuses typed, naming the offset,
//! otherwise. The chain is planned in full before anything is
//! written (the plan-then-write shape of `round11`, and the
//! validate-then-write shape of `round3`/`round6`), so a refused
//! chain leaves the page byte-for-byte untouched: no partial
//! write, and never a write past the page end.
//!
//! Word layout walked here:
//!
//! * bits 0..34: runtime offset of the target
//! * bits 34..42: `high8`, the target's top byte
//! * bit 42: auth
//! * bits 43..45: signing key (IA/IB/DA/DB)
//! * bit 45: address-blend flag (`addr_div`)
//! * bits 46..52: diversity (zero-extended into
//!   [`PtrauthInfo::diversity`])
//! * bits 52..64: next stride in 8-byte units; 0 ends the chain
//!
//! The rebased value is
//! `(high8 << 56) | (runtime_offset + value_add + slide)`,
//! refusing typed if the sum overflows or reaches into the top
//! byte `high8` owns. An authenticated word rebases to its plain
//! target and the signing is preserved on the record
//! ([`PtrauthInfo`], the type `slide_info` records carry) for the
//! caller to re-sign; this walker does not sign.
//!
//! Shape: [`plan_slide_chain5`] walks a borrowed page and returns
//! one record per chain word without writing;
//! [`apply_slide_chain5`] plans, then writes the rebased words
//! into the caller's page slice in place. The page length is
//! whatever slice the caller passes (16384 for a v5 page, or an
//! injected size in tests); bounds are checked against it, never
//! assumed. `page_start` is a byte offset into the page, or
//! [`SLIDE_PAGE_NO_REBASE5`] for a page with no chain.

use dyld_compat::arm64e::{PtrauthInfo, PtrauthKey};
use std::fmt;

/// Page-start marker: the page has no rebases.
pub const SLIDE_PAGE_NO_REBASE5: u16 = 0xFFFF;

/// Runtime offset field width (bits 0..34).
pub const SLIDE5_RUNTIME_OFFSET_BITS: u32 = 34;
/// Next-stride field shift (bits 52..64, 8-byte units).
pub const SLIDE5_NEXT_SHIFT: u32 = 52;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlideChainError5 {
    /// A chain location (first hop or a stride step) does not
    /// hold a full 8-byte word inside the page:
    /// `offset + 8 > page_len`. Nothing was read or written at
    /// or past that offset.
    ChainOutOfBounds { offset: usize, page_len: usize },
    /// `runtime_offset + value_add + slide` overflowed, or
    /// reached into the top byte owned by `high8`.
    TargetOverflow { offset: usize },
    /// The chain took more steps than a page of this size can
    /// hold distinct 8-byte slots. Unreachable while strides
    /// strictly advance and every step is bounds-checked; kept
    /// as a typed stop instead of trusting that argument.
    ChainTooLong { offset: usize },
}

impl fmt::Display for SlideChainError5 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChainOutOfBounds { offset, page_len } => write!(
                f,
                "slide v5 chain location {offset} does not fit an 8-byte \
                 word in a {page_len}-byte page"
            ),
            Self::TargetOverflow { offset } => write!(
                f,
                "slide v5 target at page offset {offset} overflows under \
                 value_add and slide"
            ),
            Self::ChainTooLong { offset } => {
                write!(f, "slide v5 chain does not terminate by offset {offset}")
            }
        }
    }
}

impl std::error::Error for SlideChainError5 {}

/// One walked chain word: where it sits, what it held, what it
/// rebases to, and the decoded fields. `auth` is `Some` exactly
/// when the word's auth bit was set, carrying the key, diversity,
/// and address-blend flag for re-signing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlideChainWord5 {
    /// Byte offset of the slot within the page.
    pub offset: usize,
    /// The raw chain word as read.
    pub original: u64,
    /// The rebased plain target written back by apply.
    pub rebased: u64,
    /// Bits 0..34 of the original word.
    pub runtime_offset: u64,
    /// Bits 34..42 of the original word.
    pub high8: u8,
    /// Next stride in bytes (bits 52..64 times 8); 0 ends the
    /// chain.
    pub next_stride: usize,
    /// Signing preserved from an authenticated word.
    pub auth: Option<PtrauthInfo>,
}

impl SlideChainWord5 {
    pub fn is_auth(&self) -> bool {
        self.auth.is_some()
    }
}

/// Pack a v5 chain word. Fixture/test counterpart of the decode
/// in [`plan_slide_chain5`]; fields are masked to their widths.
pub fn slide_word5(
    runtime_offset: u64,
    high8: u8,
    auth: Option<PtrauthInfo>,
    next_units: u64,
) -> u64 {
    let mut word = runtime_offset & ((1u64 << SLIDE5_RUNTIME_OFFSET_BITS) - 1);
    word |= (high8 as u64) << 34;
    if let Some(info) = auth {
        word |= 1 << 42;
        word |= info.key.bits() << 43;
        word |= (info.addr_div as u64) << 45;
        word |= ((info.diversity as u64) & 0x3f) << 46;
    }
    word |= (next_units & 0xfff) << SLIDE5_NEXT_SHIFT;
    word
}

fn decode_word5(
    offset: usize,
    raw: u64,
    value_add: u64,
    slide: u64,
) -> Result<SlideChainWord5, SlideChainError5> {
    let runtime_offset = raw & ((1u64 << SLIDE5_RUNTIME_OFFSET_BITS) - 1);
    let high8 = ((raw >> 34) & 0xff) as u8;
    let auth = if raw & (1 << 42) != 0 {
        Some(PtrauthInfo {
            key: PtrauthKey::from_bits((raw >> 43) & 0x3),
            diversity: ((raw >> 46) & 0x3f) as u16,
            addr_div: raw & (1 << 45) != 0,
        })
    } else {
        None
    };
    let next_stride = ((raw >> SLIDE5_NEXT_SHIFT) & 0xfff) as usize * 8;
    let base = runtime_offset
        .checked_add(value_add)
        .and_then(|v| v.checked_add(slide))
        .filter(|v| *v < (1u64 << 56))
        .ok_or(SlideChainError5::TargetOverflow { offset })?;
    Ok(SlideChainWord5 {
        offset,
        original: raw,
        rebased: ((high8 as u64) << 56) | base,
        runtime_offset,
        high8,
        next_stride,
        auth,
    })
}

/// Walk one v5 page chain without writing. `page_start` is the
/// raw `page_starts[i]` byte offset (or [`SLIDE_PAGE_NO_REBASE5`]
/// for no chain, which plans empty). Every location, first hop
/// included, is checked `location + 8 <= page.len()` before the
/// word there is read; a violation refuses typed naming the
/// offset, and no record past it is produced.
pub fn plan_slide_chain5(
    page: &[u8],
    page_start: u16,
    value_add: u64,
    slide: u64,
) -> Result<Vec<SlideChainWord5>, SlideChainError5> {
    if page_start == SLIDE_PAGE_NO_REBASE5 {
        return Ok(Vec::new());
    }
    let mut plan = Vec::new();
    let mut location = page_start as usize;
    let max_steps = page.len() / 8 + 1;
    loop {
        // The per-step bound: checked before the read, on the
        // first hop and on every stride step alike.
        if location.checked_add(8).is_none_or(|end| end > page.len()) {
            return Err(SlideChainError5::ChainOutOfBounds {
                offset: location,
                page_len: page.len(),
            });
        }
        if plan.len() >= max_steps {
            return Err(SlideChainError5::ChainTooLong { offset: location });
        }
        let raw = u64::from_le_bytes(page[location..location + 8].try_into().unwrap());
        let word = decode_word5(location, raw, value_add, slide)?;
        let stride = word.next_stride;
        plan.push(word);
        if stride == 0 {
            return Ok(plan);
        }
        location += stride;
    }
}

/// Outcome of applying one v5 page chain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlideChainReport5 {
    /// Records for every word walked, in chain order.
    pub words: Vec<SlideChainWord5>,
    /// Words whose auth bit was set (rebased plain, signing on
    /// the record for the caller to re-sign).
    pub auth_count: usize,
}

impl SlideChainReport5 {
    pub fn rebased_count(&self) -> usize {
        self.words.len()
    }
}

/// Apply one v5 page chain in place: plan the whole chain
/// first, then write each rebased word. A refused chain (out of
/// bounds, overflow, too long) writes nothing at all, so the
/// page keeps its bytes and nothing is written past its end.
pub fn apply_slide_chain5(
    page: &mut [u8],
    page_start: u16,
    value_add: u64,
    slide: u64,
) -> Result<SlideChainReport5, SlideChainError5> {
    let words = plan_slide_chain5(page, page_start, value_add, slide)?;
    let auth_count = words.iter().filter(|w| w.is_auth()).count();
    for word in &words {
        // The plan already proved offset + 8 <= page.len() for
        // every record; the write stays inside that proof.
        page[word.offset..word.offset + 8].copy_from_slice(&word.rebased.to_le_bytes());
    }
    Ok(SlideChainReport5 { words, auth_count })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: usize = 16384;
    const VALUE_ADD: u64 = 0x1_8000_0000;
    const SLIDE: u64 = 0x4000;

    fn put(page: &mut [u8], offset: usize, raw: u64) {
        page[offset..offset + 8].copy_from_slice(&raw.to_le_bytes());
    }

    fn get(page: &[u8], offset: usize) -> u64 {
        u64::from_le_bytes(page[offset..offset + 8].try_into().unwrap())
    }

    #[test]
    fn normal_chain_rebases_each_word() {
        let mut page = vec![0u8; PAGE];
        // 0x10 -> 0x30 (stride 4 units) -> 0x38 (stride 1) -> end.
        put(&mut page, 0x10, slide_word5(0x1000, 0, None, 4));
        put(&mut page, 0x30, slide_word5(0x2000, 0xab, None, 1));
        put(&mut page, 0x38, slide_word5(0x3000, 0, None, 0));

        let report = apply_slide_chain5(&mut page, 0x10, VALUE_ADD, SLIDE).unwrap();
        assert_eq!(report.rebased_count(), 3);
        assert_eq!(report.auth_count, 0);
        assert_eq!(get(&page, 0x10), VALUE_ADD + SLIDE + 0x1000);
        // high8 lands in the top byte.
        assert_eq!(
            get(&page, 0x30),
            (0xabu64 << 56) | (VALUE_ADD + SLIDE + 0x2000)
        );
        assert_eq!(get(&page, 0x38), VALUE_ADD + SLIDE + 0x3000);
        // Records carry the decoded fields in chain order.
        let offsets: Vec<usize> = report.words.iter().map(|w| w.offset).collect();
        assert_eq!(offsets, vec![0x10, 0x30, 0x38]);
        assert_eq!(report.words[0].next_stride, 32);
        assert_eq!(report.words[1].high8, 0xab);
        assert_eq!(report.words[1].runtime_offset, 0x2000);
        assert_eq!(report.words[2].next_stride, 0);
        // Untouched bytes stay untouched.
        assert_eq!(get(&page, 0x18), 0);
    }

    #[test]
    fn first_hop_out_of_bounds_refused_typed() {
        // First hop past the page, first hop leaving less than a
        // full word, and a first hop into an injected small page.
        for (page_len, start) in [(PAGE, PAGE as u16), (PAGE, (PAGE - 4) as u16), (64, 64)] {
            let mut page = vec![0xaau8; page_len];
            let before = page.clone();
            assert_eq!(
                apply_slide_chain5(&mut page, start, VALUE_ADD, SLIDE),
                Err(SlideChainError5::ChainOutOfBounds {
                    offset: start as usize,
                    page_len,
                })
            );
            assert_eq!(page, before, "refused chain wrote bytes");
        }
        let message = SlideChainError5::ChainOutOfBounds {
            offset: PAGE,
            page_len: PAGE,
        }
        .to_string();
        assert!(message.contains(&PAGE.to_string()), "{message}");
        // The last full word of the page is in bounds.
        let mut page = vec![0u8; PAGE];
        put(&mut page, PAGE - 8, slide_word5(0x10, 0, None, 0));
        let report = apply_slide_chain5(&mut page, (PAGE - 8) as u16, VALUE_ADD, SLIDE).unwrap();
        assert_eq!(report.rebased_count(), 1);
        assert_eq!(get(&page, PAGE - 8), VALUE_ADD + SLIDE + 0x10);
    }

    #[test]
    fn stride_past_end_refused_with_no_partial_write() {
        let mut page = vec![0u8; PAGE];
        // First word valid, its stride steps past the page end:
        // 0x10 + 0xfff units * 8 lands far beyond 16384.
        put(&mut page, 0x10, slide_word5(0x1000, 0, None, 0xfff));
        let before = page.clone();
        assert_eq!(
            apply_slide_chain5(&mut page, 0x10, VALUE_ADD, SLIDE),
            Err(SlideChainError5::ChainOutOfBounds {
                offset: 0x10 + 0xfff * 8,
                page_len: PAGE,
            })
        );
        // Not even the valid first word was rewritten.
        assert_eq!(page, before);

        // A stride landing with only part of a word left in the
        // page is refused the same way.
        let mut page = vec![0u8; 64];
        put(&mut page, 0, slide_word5(0x1000, 0, None, 8)); // -> 64
        put(&mut page, 56, slide_word5(0x2000, 0, None, 1)); // not on chain
        let before = page.clone();
        assert_eq!(
            apply_slide_chain5(&mut page, 0, VALUE_ADD, SLIDE),
            Err(SlideChainError5::ChainOutOfBounds {
                offset: 64,
                page_len: 64,
            })
        );
        assert_eq!(page, before);
    }

    #[test]
    fn zero_stride_ends_chain() {
        let mut page = vec![0u8; PAGE];
        // One word, zero stride: the word after it is not walked
        // even though it looks like a chain word.
        put(&mut page, 0x20, slide_word5(0x1000, 0, None, 0));
        put(&mut page, 0x28, slide_word5(0x9999, 0, None, 0));
        let report = apply_slide_chain5(&mut page, 0x20, VALUE_ADD, SLIDE).unwrap();
        assert_eq!(report.rebased_count(), 1);
        assert_eq!(get(&page, 0x20), VALUE_ADD + SLIDE + 0x1000);
        assert_eq!(get(&page, 0x28), slide_word5(0x9999, 0, None, 0));

        // No-rebase marker plans and applies empty.
        let mut page = vec![0xaau8; PAGE];
        let report =
            apply_slide_chain5(&mut page, SLIDE_PAGE_NO_REBASE5, VALUE_ADD, SLIDE).unwrap();
        assert_eq!(report.rebased_count(), 0);
        assert!(page.iter().all(|&b| b == 0xaa));
    }

    #[test]
    fn auth_word_record_preserves_signing() {
        let mut page = vec![0u8; PAGE];
        let info = PtrauthInfo {
            key: PtrauthKey::Db,
            diversity: 0x2a,
            addr_div: true,
        };
        // Auth word first, plain word after it.
        put(&mut page, 0x10, slide_word5(0x1000, 0, Some(info), 2));
        put(&mut page, 0x20, slide_word5(0x2000, 0, None, 0));

        let report = apply_slide_chain5(&mut page, 0x10, VALUE_ADD, SLIDE).unwrap();
        assert_eq!(report.rebased_count(), 2);
        assert_eq!(report.auth_count, 1);
        let auth_word = report.words[0];
        assert!(auth_word.is_auth());
        assert_eq!(auth_word.auth, Some(info));
        assert_eq!(auth_word.original, slide_word5(0x1000, 0, Some(info), 2));
        // Written back as the plain target; signing lives on the
        // record for the caller to re-sign.
        assert_eq!(get(&page, 0x10), VALUE_ADD + SLIDE + 0x1000);
        assert!(!report.words[1].is_auth());
        assert_eq!(report.words[1].auth, None);
    }

    #[test]
    fn target_overflow_refused_before_any_write() {
        let mut page = vec![0u8; PAGE];
        put(&mut page, 0x10, slide_word5(0x1000, 0, None, 1));
        put(&mut page, 0x18, slide_word5(0x3_ffff_ffff, 0, None, 0));
        let before = page.clone();
        // value_add pushes the second target into the top byte.
        assert_eq!(
            apply_slide_chain5(&mut page, 0x10, (1u64 << 56) - 0x2000, 0),
            Err(SlideChainError5::TargetOverflow { offset: 0x18 })
        );
        assert_eq!(page, before);
    }
}
