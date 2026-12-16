//! Direct Darwin `svc #0x80` encoding and load-time rewrite,
//! shared by the loader (which rewrites) and the executor
//! (which traps). Adapted from tiann/iDroid (GPL-3.0): ikernel
//! traps guest `svc` by instruction address; we rewrite the
//! instruction to a trap `brk` at materialize time so it can
//! never reach the host Linux kernel as a Linux syscall.

/// Darwin syscall instruction: `svc #0x80`.
pub const SVC_INSN: u32 = 0xD400_1001;
/// Immediate of the `brk` a rewritten `svc` becomes.
pub const SVC_BRK_IMM: u32 = 0x51C;
/// `brk #SVC_BRK_IMM` encoding.
pub const SVC_BRK_INSN: u32 = 0xD420_0000 | (SVC_BRK_IMM << 5);

/// Rewrite every aligned `svc #0x80` in `bytes` to the trap
/// `brk`. Returns how many instructions were rewritten. Only
/// executable segments are passed in; an aligned data word
/// equal to the encoding is rewritten too, harmless unless
/// guest code reads its own text as data.
pub fn rewrite_svc_instructions(bytes: &mut [u8]) -> usize {
    let mut count = 0;
    for word in bytes.chunks_exact_mut(4) {
        if u32::from_le_bytes(word.try_into().unwrap()) == SVC_INSN {
            word.copy_from_slice(&SVC_BRK_INSN.to_le_bytes());
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_counts_and_replaces_only_svc() {
        let mut bytes = Vec::new();
        for word in [SVC_INSN, 0xD65F_03C0, SVC_INSN, 0xD400_0001] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.push(0xFF);
        assert_eq!(rewrite_svc_instructions(&mut bytes), 2);
        let words: Vec<u32> = bytes[..16]
            .chunks_exact(4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
            .collect();
        assert_eq!(words, [SVC_BRK_INSN, 0xD65F_03C0, SVC_BRK_INSN, 0xD400_0001]);
    }
}
