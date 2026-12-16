//! P2 integration proof: the Swift fixture app runs end to
//! end through the real loader against the merged guest
//! system image (P2 Swift/Foundation components + P3 survey
//! stubs + guest libSystem) and prints its computed result.
//!
//! The P2 components image is a CI artifact, never
//! committed: download the `guest-components` artifact from
//! the Build guest components workflow and unpack
//! `guest-image.tar.gz` at `~/workspace/guest-components-image/`
//! (or point `GUEST_COMPONENTS_DIR` at the unpacked root).
//! The P3 stub image comes from
//! `tools/guest-dylib/build-all-stubs.sh`. The probe merges
//! both trees with symlinks into a temp root, so the 109 MB
//! components image is never duplicated. Without either
//! input the probe skips, matching `guest_erofs_probe`.
//!
//! Host asserts cover discovery and binding; execution
//! asserts run under qemu-aarch64.

use std::path::{Path, PathBuf};

static BRK_ORIG: [std::sync::atomic::AtomicU64; 32] = [const { std::sync::atomic::AtomicU64::new(0) }; 32];
static BRK_ADDR: [std::sync::atomic::AtomicU64; 32] = [const { std::sync::atomic::AtomicU64::new(0) }; 32];
static VWT_WATCH_PAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static VWT_WATCH_ADDR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BITMAP_WATCH_ADDR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BITMAP_WATCH_PAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BRK_COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Diagnostic only: report the faulting guest PC/LR and the
/// frame chain on SIGSEGV so a guest crash names its site
/// instead of dying inside qemu with no context.
fn install_segv_reporter() {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        extern "C" fn handler(_sig: i32, info: *mut u8, ctx: *mut u8) {
            unsafe {
                // Allocation-free hex printing: format! can
                // die on a corrupted heap and lose the report.
                fn put_hex(buf: &mut [u8], n: &mut usize, v: u64) {
                    buf[*n] = b'0';
                    buf[*n + 1] = b'x';
                    *n += 2;
                    let mut started = false;
                    for i in (0..16).rev() {
                        let d = ((v >> (i * 4)) & 0xf) as u8;
                        if d != 0 || started || i == 0 {
                            started = true;
                            buf[*n] = if d < 10 { b'0' + d } else { b'a' + d - 10 };
                            *n += 1;
                        }
                    }
                }
                fn put_str(buf: &mut [u8], n: &mut usize, s: &[u8]) {
                    for b in s {
                        buf[*n] = *b;
                        *n += 1;
                    }
                }
                // siginfo_t: si_addr at offset 16 on aarch64.
                let addr = *(info.add(16) as *const u64);
                // ucontext: uc_mcontext at 168; mcontext is
                // fault_address, regs x0..x30, sp, pc, pstate.
                let mctx = ctx.add(168 + 8);
                let reg = |i: usize| *(mctx.add(i * 8) as *const u64);
                // Layout: fault, x0..x30, sp, pc, pstate.
                let pc = reg(33);
                let sp = reg(32);
                let xreg = |i: usize| -> u64 {
                    if i == 31 {
                        sp
                    } else {
                        reg(i + 1)
                    }
                };
                let vreg = |i: usize| -> u64 {
                    if i == 31 {
                        0
                    } else {
                        reg(i + 1)
                    }
                };
                if _sig == 5 && BRK_ADDR.iter().any(|a| a.load(std::sync::atomic::Ordering::Relaxed) == pc) {
                    let mut buf = [0u8; 32768];
                    let mut n = 0usize;
                    let brk_n = BRK_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    put_str(&mut buf, &mut n, b"BRKTRACE n=");
                    put_hex(&mut buf, &mut n, brk_n);
                    put_str(&mut buf, &mut n, b" pc=");
                    put_hex(&mut buf, &mut n, pc);
                    put_str(&mut buf, &mut n, b" lr=");
                    put_hex(&mut buf, &mut n, xreg(30).wrapping_sub(0x6a0000000));
                    for i in [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28] {
                        put_str(&mut buf, &mut n, b" x");
                        if i >= 10 { buf[n] = b'0' + (i / 10) as u8; n += 1; }
                        buf[n] = b'0' + (i % 10) as u8;
                        n += 1;
                        put_str(&mut buf, &mut n, b"=");
                        put_hex(&mut buf, &mut n, xreg(i));
                    }
                    let selfp = xreg(20);
                    if (0xf00000000..0xf20000000).contains(&selfp) {
                        put_str(&mut buf, &mut n, b" selfwords");
                        for k in 0..32u64 {
                            put_str(&mut buf, &mut n, b" ");
                            put_hex(&mut buf, &mut n, *((selfp + k * 8) as *const u64));
                        }
                    }
                    let x19p = xreg(19);
                    if (0xf00000000..0xf20000000).contains(&x19p) {
                        put_str(&mut buf, &mut n, b" x19words");
                        for k in 0..16u64 {
                            put_str(&mut buf, &mut n, b" ");
                            put_hex(&mut buf, &mut n, *((x19p + k * 8) as *const u64));
                        }
                    }
                    if xreg(20) == 0x800010970 {
                        put_str(&mut buf, &mut n, b" cgwords");
                        for k in 0..16u64 {
                            put_str(&mut buf, &mut n, b" ");
                            put_hex(&mut buf, &mut n, *((0x800010970u64 + k * 8) as *const u64));
                        }
                    }
                    let x0p = xreg(0);
                    if (0xf00000000..0xf20000000).contains(&x0p) || x0p == 0x800010970 {
                        put_str(&mut buf, &mut n, b" x0words");
                        for k in 0..16u64 {
                            put_str(&mut buf, &mut n, b" ");
                            put_hex(&mut buf, &mut n, *((x0p + k * 8) as *const u64));
                        }
                    }
                    if pc == 0x6a0303784 {
                        // Enum ctor: x1 metadata, desc at +8, VWT at -8.
                        let meta = xreg(1);
                        if meta > 0x100000000 {
                            for (tag, ptr) in [(b" metawords".as_slice(), meta), (b" descwords".as_slice(), *((meta + 8) as *const u64)), (b" vwtwords".as_slice(), *((meta - 8) as *const u64))] {
                                if ptr > 0x100000000 {
                                    put_str(&mut buf, &mut n, tag);
                                    for k in 0..12u64 {
                                        put_str(&mut buf, &mut n, b" ");
                                        put_hex(&mut buf, &mut n, *((ptr + k * 8) as *const u64));
                                    }
                                }
                            }
                        }
                    }
                    if pc == 0x6a0304814 || pc == 0x6a0304a44 || pc == 0x6a0304ec4 || pc == 0x6a03045b8 || pc == 0x6a03060c0 {
                        let meta = if pc == 0x6a0304a44 || pc == 0x6a03060c0 { xreg(1) } else { xreg(0) };
                        if meta > 0x100000000 {
                            for (tag, ptr) in [(b" metawords".as_slice(), meta), (b" descwords".as_slice(), *((meta + 8) as *const u64)), (b" vwtwords".as_slice(), *((meta - 8) as *const u64))] {
                                if (0x600000000..0xf20000000).contains(&ptr) {
                                    put_str(&mut buf, &mut n, tag);
                                    for k in 0..16u64 {
                                        put_str(&mut buf, &mut n, b" ");
                                        put_hex(&mut buf, &mut n, *((ptr + k * 8) as *const u64));
                                    }
                                }
                            }
                        }
                    }
                    if pc == 0x6a0303784 && xreg(1) > 0x100000000 && *((xreg(1) + 8) as *const u64) == 0x6a09c3268 {
                        for (tag, ptr) in [(b" base5".as_slice(), xreg(5)), (b" base6".as_slice(), xreg(6)), (b" base7".as_slice(), xreg(7)), (b" base8".as_slice(), xreg(8)), (b" frame26".as_slice(), xreg(26)), (b" frame22".as_slice(), xreg(22))] {
                            if ptr > 0x100000000 {
                                put_str(&mut buf, &mut n, tag);
                                for k in 0..16u64 {
                                    put_str(&mut buf, &mut n, b" ");
                                    put_hex(&mut buf, &mut n, *((ptr - 0x20 + k * 8) as *const u64));
                                }
                            }
                        }
                    }
                    if pc == 0x6a0303ef0 || pc == 0x6a03039ec {
                        put_str(&mut buf, &mut n, b" locals");
                        for k in 0..24u64 {
                            put_str(&mut buf, &mut n, b" ");
                            put_hex(&mut buf, &mut n, *((xreg(29) - 0xb0 + k * 8) as *const u64));
                        }
                    }
                    if pc == 0x6a030fae4 {
                        let meta = *((xreg(2) + 8) as *const u64);
                        for (tag, ptr) in [(b" metawords".as_slice(), meta), (b" descwords".as_slice(), *((meta + 8) as *const u64)), (b" vwtwords".as_slice(), *((meta - 8) as *const u64))] {
                            put_str(&mut buf, &mut n, tag);
                            for k in 0..16u64 {
                                put_str(&mut buf, &mut n, b" ");
                                put_hex(&mut buf, &mut n, *((ptr + k * 8) as *const u64));
                            }
                        }
                    }
                    for (tag, ptr) in [(b" x1words".as_slice(), xreg(1)), (b" x2words".as_slice(), xreg(2)), (b" x5words".as_slice(), xreg(5)), (b" x6words".as_slice(), xreg(6)), (b" x7words".as_slice(), xreg(7)), (b" x3words".as_slice(), xreg(3))] {
                        if (0xf00000000..0xf20000000).contains(&ptr) {
                            put_str(&mut buf, &mut n, tag);
                            for k in 0..16u64 {
                                put_str(&mut buf, &mut n, b" ");
                                put_hex(&mut buf, &mut n, *((ptr + k * 8) as *const u64));
                            }
                        }
                    }
                    if pc == 0x6a03060c0 && xreg(0) > 0x100000000 {
                        let meta = xreg(0);
                        let vwt = *((meta - 8) as *const u64);
                        put_str(&mut buf, &mut n, b" visitmeta vwt=");
                        put_hex(&mut buf, &mut n, vwt);
                        if vwt > 0x100000000 {
                            put_str(&mut buf, &mut n, b" size=");
                            put_hex(&mut buf, &mut n, *((vwt + 0x40) as *const u64));
                            put_str(&mut buf, &mut n, b" stride=");
                            put_hex(&mut buf, &mut n, *((vwt + 0x48) as *const u64));
                            put_str(&mut buf, &mut n, b" flags=");
                            put_hex(&mut buf, &mut n, *((vwt + 0x50) as *const u64));
                        }
                        let desc = *((meta + 8) as *const u64);
                        put_str(&mut buf, &mut n, b" desc=");
                        put_hex(&mut buf, &mut n, desc);
                        if desc > 0x100000000 {
                            let rel = *((desc + 8) as *const u32) as i32 as i64;
                            let name = (desc + 8).wrapping_add(rel as u64);
                            put_str(&mut buf, &mut n, b" name=");
                            for k in 0..40u64 {
                                let c = *((name + k) as *const u8);
                                if c == 0 { break; }
                                if (0x20..0x7f).contains(&c) { buf[n] = c; n += 1; }
                            }
                            put_str(&mut buf, &mut n, b" descwords");
                            for k in 0..8u64 {
                                put_str(&mut buf, &mut n, b" ");
                                put_hex(&mut buf, &mut n, *((desc + k * 8) as *const u64));
                            }
                        }
                    }
                    if pc == 0x6a030546c || pc == 0x6a03054b0 || pc == 0x6a030fae4 {
                        // compare_partial(desc,a,b,offset,size,flags)
                        for (tag, ptr) in [(b" cmpA".as_slice(), xreg(1)), (b" cmpB".as_slice(), xreg(2))] {
                            if ptr > 0x100000000 {
                                put_str(&mut buf, &mut n, tag);
                                for k in 0..14u64 {
                                    put_str(&mut buf, &mut n, b" ");
                                    put_hex(&mut buf, &mut n, *((ptr - 16 + k * 8) as *const u64));
                                }
                            }
                        }
                        if xreg(0) > 0x100000000 {
                            put_str(&mut buf, &mut n, b" descbytes");
                            for k in 0..256u64 {
                                put_str(&mut buf, &mut n, b" ");
                                put_hex(&mut buf, &mut n, *((xreg(0) + k) as *const u8) as u64);
                            }
                        }
                        if pc == 0x6a030546c && xreg(4) == 0x3c && xreg(0) > 0x100000000 {
                            // Chain desc->A->B; B: 87 09 <meta ptr>
                            let a_desc = *((xreg(0) + 1) as *const u64);
                            if (0xf00000000..0xf20000000).contains(&a_desc) {
                                let b_desc = *((a_desc + 1) as *const u64);
                                if (0xf00000000..0xf20000000).contains(&b_desc) {
                                    let meta = *((b_desc + 2) as *const u64);
                                    put_str(&mut buf, &mut n, b" spacingmeta=");
                                    put_hex(&mut buf, &mut n, meta);
                                    if meta > 0x100000000 {
                                        let vwt = *((meta - 8) as *const u64);
                                        put_str(&mut buf, &mut n, b" vwt=");
                                        put_hex(&mut buf, &mut n, vwt);
                                        if vwt > 0x100000000 {
                                            put_str(&mut buf, &mut n, b" size=");
                                            put_hex(&mut buf, &mut n, *((vwt + 0x40) as *const u64));
                                            put_str(&mut buf, &mut n, b" stride=");
                                            put_hex(&mut buf, &mut n, *((vwt + 0x48) as *const u64));
                                            put_str(&mut buf, &mut n, b" flags=");
                                            put_hex(&mut buf, &mut n, *((vwt + 0x50) as *const u64));
                                        }
                                        let desc = *((meta + 8) as *const u64);
                                        put_str(&mut buf, &mut n, b" desc=");
                                        put_hex(&mut buf, &mut n, desc);
                                        if desc > 0x100000000 {
                                            let rel = *((desc + 8) as *const u32) as i32 as i64;
                                            let name = (desc + 8).wrapping_add(rel as u64);
                                            put_str(&mut buf, &mut n, b" name=");
                                            for k in 0..40u64 {
                                                let c = *((name + k) as *const u8);
                                                if c == 0 { break; }
                                                if (0x20..0x7f).contains(&c) { buf[n] = c; n += 1; }
                                            }
                                        }
                                        put_str(&mut buf, &mut n, b" metawords");
                                        for k in 0..6u64 {
                                            put_str(&mut buf, &mut n, b" ");
                                            put_hex(&mut buf, &mut n, *((meta + k * 8) as *const u64));
                                        }
                                    }
                                }
                            }
                            for off in [1u64, 13, 25, 37, 49] {
                                let mut ptr = *((xreg(0) + if off >= 37 { 1 } else { off }) as *const u64);
                                if off == 37 && (0xf00000000..0xf20000000).contains(&ptr) {
                                    ptr = *((ptr + 1) as *const u64);
                                }
                                if off == 49 && (0xf00000000..0xf20000000).contains(&ptr) {
                                    ptr = *((ptr + 1) as *const u64);
                                    if (0xf00000000..0xf20000000).contains(&ptr) {
                                        ptr = *((ptr + 1) as *const u64);
                                    }
                                }
                                if (0xf00000000..0xf20000000).contains(&ptr) {
                                    put_str(&mut buf, &mut n, b" ptrbytes");
                                    put_hex(&mut buf, &mut n, off);
                                    for k in 0..96u64 {
                                        put_str(&mut buf, &mut n, b" ");
                                        put_hex(&mut buf, &mut n, *((ptr + k) as *const u8) as u64);
                                    }
                                }
                            }
                        }
                    }
                    buf[n] = b'\n';
                    n += 1;
                    if brk_n < 400000 && !(((pc == 0x6a0305700) || (pc == 0x6a0305678)) || ((pc == 0x6a03039ec) && xreg(4) != 0x18) || ((pc == 0x6a030546c) && xreg(4) != 0x3c) || ((pc == 0x6a03060c0) && !(xreg(2) == 8 && (xreg(3) == 9 || xreg(3) == 1 || xreg(3) == 17))) || ((pc == 0x6a03054b0) && xreg(20) != 0x3c) || ((pc == 0x6a045fd0c || pc == 0x6a045fda8) && *((xreg(1)) as *const u64) != 0x10000 && *((xreg(2)) as *const u64) != 0x10000) || (pc == 0x7c032c240 && xreg(1) != 0x6a09c2b28) || (pc == 0x7c032cbf4 && xreg(0) != 0x2100085) || (pc == 0x7c02d94f0 && xreg(0) != 0x800010970) || ((0x7c032d700..0x7c032d760).contains(&pc) && xreg(20) != 0x800010970) || ((0x7c02d94f0..0x7c02d9580).contains(&pc) && xreg(19) != 0x800010970 && xreg(0) != 0x800010970)) {
                        write(2, buf.as_ptr(), n);
                    }
                    if pc == 0x6a0506a28 && (0xf00000000..0xf20000000).contains(&selfp) {
                        // Walk responder tree: MultiViewResponder
                        // _children array storage at +0x28.
                        let mut stack = [(0u64, 0u32); 128];
                        let mut sp = 0usize;
                        stack[sp] = (selfp, 0);
                        sp += 1;
                        let mut seen = [0u64; 128];
                        let mut seen_n = 0usize;
                        while sp > 0 {
                            sp -= 1;
                            let (node, depth) = stack[sp];
                            if seen[..seen_n].contains(&node) || seen_n >= 128 { continue; }
                            seen[seen_n] = node;
                            seen_n += 1;
                            let isa = *(node as *const u64);
                            let parent = *((node + 0x18) as *const u64);
                            let storage = *((node + 0x28) as *const u64);
                            let mut count = 0u64;
                            if (0xf00000000..0xf20000000).contains(&storage) {
                                count = *((storage + 16) as *const u64);
                                if count > 32 { count = 0; }
                            }
                            let mut b2 = [0u8; 256];
                            let mut m = 0usize;
                            put_str(&mut b2, &mut m, b"TREE d=");
                            put_hex(&mut b2, &mut m, depth as u64);
                            put_str(&mut b2, &mut m, b" node=");
                            put_hex(&mut b2, &mut m, node);
                            put_str(&mut b2, &mut m, b" isa=");
                            put_hex(&mut b2, &mut m, isa.wrapping_sub(0x6a0000000));
                            put_str(&mut b2, &mut m, b" parentw=");
                            put_hex(&mut b2, &mut m, parent);
                            put_str(&mut b2, &mut m, b" children=");
                            put_hex(&mut b2, &mut m, count);
                            b2[m] = b'\n';
                            m += 1;
                            write(2, b2.as_ptr(), m);
                            if depth < 10 && count > 0 {
                                for k in (0..count).rev() {
                                    let child = *((storage + 32 + k * 8) as *const u64);
                                    let mut b3 = [0u8; 256];
                                    let mut m3 = 0usize;
                                    put_str(&mut b3, &mut m3, b"TREECHILD node=");
                                    put_hex(&mut b3, &mut m3, node);
                                    put_str(&mut b3, &mut m3, b" idx=");
                                    put_hex(&mut b3, &mut m3, k);
                                    put_str(&mut b3, &mut m3, b" child=");
                                    put_hex(&mut b3, &mut m3, child);
                                    if (0xf00000000..0xf20000000).contains(&child) {
                                        put_str(&mut b3, &mut m3, b" cisa=");
                                        put_hex(&mut b3, &mut m3, (*(child as *const u64)).wrapping_sub(0x6a0000000));
                                        put_str(&mut b3, &mut m3, b" w2=");
                                        put_hex(&mut b3, &mut m3, *((child + 16) as *const u64));
                                        put_str(&mut b3, &mut m3, b" w5=");
                                        put_hex(&mut b3, &mut m3, *((child + 40) as *const u64));
                                    }
                                    b3[m3] = b'\n';
                                    m3 += 1;
                                    write(2, b3.as_ptr(), m3);
                                    if (0xf00000000..0xf20000000).contains(&child) && sp < 128 {
                                        stack[sp] = (child, depth + 1);
                                        sp += 1;
                                    }
                                }
                            }
                        }
                    }
                    if pc == 0x6a0491de0 {
                        // State setter: dump storage + location.
                        let st = xreg(20);
                        let mut b4 = [0u8; 512];
                        let mut m4 = 0usize;
                        put_str(&mut b4, &mut m4, b"STATESET storage");
                        for k in 0..6u64 {
                            put_str(&mut b4, &mut m4, b" ");
                            put_hex(&mut b4, &mut m4, *((st + k * 8) as *const u64));
                        }
                        let loc = *((st + 8) as *const u64);
                        if (0xf00000000..0xf20000000).contains(&loc) {
                            put_str(&mut b4, &mut m4, b" locwords");
                            for k in 0..12u64 {
                                put_str(&mut b4, &mut m4, b" ");
                                put_hex(&mut b4, &mut m4, *((loc + k * 8) as *const u64));
                            }
                        }
                        b4[m4] = b'\n';
                        m4 += 1;
                        write(2, b4.as_ptr(), m4);
                    }
                    if pc == 0x6a0305678 && xreg(21) == xreg(20) && *((xreg(22)) as *const u8) == 6 {
                        // find_partial equality at struct entry:
                        // parse it instead of returning prefix.
                        *(mctx.add(33 * 8) as *mut u64) = 0x6a030563c;
                        return;
                    }
                    if pc == 0x6a0305700 && xreg(26) > 0x100000000 && *((xreg(22)) as *const u8) != 0x16 {
                        // find_partial tag9 exit: advance offset
                        // by VWT size (hypothesis test).
                        let vwt = *((xreg(26) - 8) as *const u64);
                        if vwt > 0x100000000 {
                            let size = *((vwt + 0x40) as *const u64);
                            *(mctx.add(22 * 8) as *mut u64) = xreg(21) + size;
                        }
                    }
                    for (bi, slot) in BRK_ORIG.iter().enumerate() {
                        let v = slot.load(std::sync::atomic::Ordering::Relaxed);
                        if BRK_ADDR[bi].load(std::sync::atomic::Ordering::Relaxed) == pc {
                            let insn = v as u32;
                            // Emulate stp Xt1,Xt2,[sp,#imm]! and
                            // keep the breakpoint armed for
                            // counting; restore anything else.
                            if insn & 0xff00_03ff == 0xd100_03ff {
                                // sub sp, sp, #imm12
                                let imm = ((insn >> 10) & 0xfff) as u64;
                                *(mctx.add(32 * 8) as *mut u64) = sp - imm;
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0xffc0_0000 == 0xa980_0000 && insn & 0x3e0 == 0x3e0 {
                                let imm = (((insn >> 15) & 0x7f) as i32) << 25 >> 25;
                                let rt = (insn & 0x1f) as usize;
                                let rt2 = ((insn >> 10) & 0x1f) as usize;
                                let newsp = (sp as i64 + imm as i64 * 8) as u64;
                                *(newsp as *mut u64) = xreg(rt);
                                *((newsp + 8) as *mut u64) = xreg(rt2);
                                *(mctx.add(32 * 8) as *mut u64) = newsp;
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0xffe0_03e0 == 0xaa00_03e0 {
                                // mov Xd, Xm (orr Xd, xzr, Xm)
                                let rd = (insn & 0x1f) as usize;
                                let rm = ((insn >> 16) & 0x1f) as usize;
                                *(mctx.add((rd + 1) * 8) as *mut u64) = xreg(rm);
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0xff80_0000 == 0x5280_0000 {
                                // mov Wd, #imm16
                                let rd = (insn & 0x1f) as usize;
                                *(mctx.add((rd + 1) * 8) as *mut u64) = ((insn >> 5) & 0xffff) as u64;
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0x7f00_0000 == 0x3400_0000 {
                                // cbz Xt/Wt, label
                                let rt = (insn & 0x1f) as usize;
                                let imm = (((insn >> 5) & 0x7ffff) as i32) << 13 >> 13;
                                let v = if insn & 0x8000_0000 != 0 { xreg(rt) } else { xreg(rt) & 0xffff_ffff };
                                *(mctx.add(33 * 8) as *mut u64) = if v == 0 { (pc as i64 + imm as i64 * 4) as u64 } else { pc + 4 };
                            } else if insn & 0x7f00_0000 == 0x3600_0000 {
                                // tbz/tbnz Rt, #bit, label
                                let rt = (insn & 0x1f) as usize;
                                let bit = (((insn >> 31) & 1) << 5) | ((insn >> 19) & 0x1f);
                                let imm = (((insn >> 5) & 0x3fff) as i32) << 18 >> 18;
                                let taken = ((xreg(rt) >> bit) & 1) == ((insn >> 24) & 1) as u64;
                                *(mctx.add(33 * 8) as *mut u64) = if taken { (pc as i64 + imm as i64 * 4) as u64 } else { pc + 4 };
                            } else if insn & 0x7f80_0000 == 0x7100_0000 {
                                // subs Rd, Rn, #imm12 (cmp when Rd=31)
                                let sf = insn >> 31;
                                let imm = ((insn >> 10) & 0xfff) as u64;
                                let rn = ((insn >> 5) & 0x1f) as usize;
                                let rd = (insn & 0x1f) as usize;
                                let a = if sf == 1 { xreg(rn) } else { xreg(rn) & 0xffff_ffff };
                                let r = a.wrapping_sub(imm);
                                if rd != 31 {
                                    *(mctx.add((rd + 1) * 8) as *mut u64) = r;
                                }
                                let mask = if sf == 1 { u64::MAX } else { 0xffff_ffff };
                                let n = (r >> (if sf == 1 { 63 } else { 31 })) & 1;
                                let z = u64::from(r & mask == 0);
                                let c = u64::from(a >= imm);
                                let v = u64::from(((a ^ imm) & (a ^ r)) >> (if sf == 1 { 63 } else { 31 }) & 1 == 1);
                                let pstate = *(mctx.add(34 * 8) as *const u64);
                                *(mctx.add(34 * 8) as *mut u64) = (pstate & !0xf000_0000) | (n << 31) | (z << 30) | (c << 29) | (v << 28);
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0xffc0_0000 == 0xf940_0000 {
                                let rt = (insn & 0x1f) as usize;
                                let rn = ((insn >> 5) & 0x1f) as usize;
                                let imm = ((insn >> 10) & 0xfff) as u64 * 8;
                                *(mctx.add((rt + 1) * 8) as *mut u64) = *((xreg(rn) + imm) as *const u64);
                                *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                            } else if insn & 0xfc00_0000 == 0x1400_0000 {
                                // b label
                                let imm = ((insn & 0x3ff_ffff) as i32) << 6 >> 6;
                                *(mctx.add(33 * 8) as *mut u64) = (pc as i64 + imm as i64 * 4) as u64;
                            } else {
                                *(pc as *mut u32) = insn;
                            }
                            break;
                        }
                    }
                    return;
                }
                // Write watch on the IAG node page: the page
                // is mprotected read-only after launch; a
                // store faulting here is performed by hand
                // and execution resumes, except a store to
                // node 0xa40's header, which names its writer.
                let vwt_page = VWT_WATCH_PAGE.load(std::sync::atomic::Ordering::Relaxed);
                let bitmap_page = BITMAP_WATCH_PAGE.load(std::sync::atomic::Ordering::Relaxed);
                if (0xf04000480..0xf040004c0).contains(&addr) {
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"RECOGWATCH addr=");
                    put_hex(&mut buf, &mut n, addr);
                    put_str(&mut buf, &mut n, b" pc=");
                    put_hex(&mut buf, &mut n, pc);
                    put_str(&mut buf, &mut n, b" insn=");
                    put_hex(&mut buf, &mut n, *(pc as *const u32) as u64);
                    put_str(&mut buf, &mut n, b" lr=");
                    put_hex(&mut buf, &mut n, xreg(30));
                    buf[n] = b'\n';
                    n += 1;
                    write(2, buf.as_ptr(), n);
                }
                if (0xf04000000..0xf04001000).contains(&addr) || (0xf10000000..0xf10001000).contains(&addr) || (0xf10100000..0xf10101000).contains(&addr) || (0xf10102000..0xf10103000).contains(&addr) || (0xf10108000..0xf10109000).contains(&addr) || (vwt_page != 0 && (vwt_page..vwt_page + 0x1000).contains(&addr)) || (bitmap_page != 0 && (bitmap_page..bitmap_page + 0x1000).contains(&addr)) {
                    if (0xf10100000..0xf10101000).contains(&addr) || (0xf10102000..0xf10103000).contains(&addr) || (0xf10108000..0xf10109000).contains(&addr) {
                        static INVFAULTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                        let c = INVFAULTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let _ = c;
                        if (0xf10102f00..0xf10103000).contains(&addr) || (0xf10100c00..0xf10100e00).contains(&addr) || (0xf10108e00..0xf10108f80).contains(&addr) {
                            let mut buf = [0u8; 2048];
                            let mut n = 0usize;
                            put_str(&mut buf, &mut n, b"INVFAULT addr=");
                            put_hex(&mut buf, &mut n, addr);
                            put_str(&mut buf, &mut n, b" pc=");
                            put_hex(&mut buf, &mut n, pc);
                            put_str(&mut buf, &mut n, b" insn=");
                            put_hex(&mut buf, &mut n, *(pc as *const u32) as u64);
                            put_str(&mut buf, &mut n, b" x0=");
                            put_hex(&mut buf, &mut n, xreg(0));
                            put_str(&mut buf, &mut n, b" x1=");
                            put_hex(&mut buf, &mut n, xreg(1));
                            put_str(&mut buf, &mut n, b" bmp0=");
                            put_hex(&mut buf, &mut n, *(0xf10102f60u64 as *const u64));
                            put_str(&mut buf, &mut n, b" frames=");
                            let mut fp = xreg(29);
                            for _ in 0..8 {
                                if !(0xf00000000..0xf20000000).contains(&fp) && !(0x7000000000..0x8000000000).contains(&fp) {
                                    break;
                                }
                                let ret = unsafe { *((fp + 8) as *const u64) };
                                put_hex(&mut buf, &mut n, ret);
                                put_str(&mut buf, &mut n, b",");
                                fp = unsafe { *(fp as *const u64) };
                            }
                            buf[n] = b'\n';
                            n += 1;
                            write(2, buf.as_ptr(), n);
                        }
                    }
                    unsafe fn mprotect(addr: u64, len: u64, prot: u64) {
                        core::arch::asm!(
                            "svc #0",
                            in("x8") 226u64,
                            in("x0") addr,
                            in("x1") len,
                            in("x2") prot,
                            lateout("x0") _,
                        );
                    }
                    let insn0 = *(pc as *const u32);
                    let store_size: u64 = if insn0 & 0xffc00000 == 0xf9000000 || insn0 & 0xffe00000 == 0xf8000000 || insn0 & 0xffe00c00 == 0xf8200800 || insn0 & 0xffc00000 == 0xfd000000 || insn0 & 0xff600c00 == 0xf8200000 || insn0 & 0xff207c00 == 0xc8207c00 || insn0 & 0xff800000 == 0xc8000000 {
                        8
                    } else if insn0 & 0xff800000 == 0xa9000000 || insn0 & 0xff800000 == 0xa9800000 || insn0 & 0xff800000 == 0xa8800000 || insn0 & 0xffc00000 == 0x3d800000 || insn0 & 0xff800000 == 0x6d000000 {
                        16
                    } else if insn0 & 0xff800000 == 0xad000000 || insn0 & 0xff800000 == 0xad800000 || insn0 & 0xff800000 == 0xac800000 {
                        32
                    } else if insn0 & 0xffc00000 == 0xb9000000 || insn0 & 0xff800000 == 0x29000000 {
                        4
                    } else {
                        1
                    };
                    let rt0 = (insn0 & 0x1f) as usize;
                    let wval = vreg(rt0);
                    if (0xf10000800..0xf100008c0).contains(&addr) {
                        static RANGE_LOG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                        if RANGE_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 300 {
                            let mut buf = [0u8; 2048];
                            let mut n = 0usize;
                            put_str(&mut buf, &mut n, b"RANGEWRITE addr=");
                            put_hex(&mut buf, &mut n, addr);
                            put_str(&mut buf, &mut n, b" pc=");
                            put_hex(&mut buf, &mut n, pc);
                            put_str(&mut buf, &mut n, b" lr=");
                            put_hex(&mut buf, &mut n, xreg(30));
                            put_str(&mut buf, &mut n, b" val=");
                            put_hex(&mut buf, &mut n, wval);
                            put_str(&mut buf, &mut n, b" size=");
                            put_hex(&mut buf, &mut n, store_size);
                            put_str(&mut buf, &mut n, b" x0=");
                            put_hex(&mut buf, &mut n, xreg(0));
                            put_str(&mut buf, &mut n, b" x1=");
                            put_hex(&mut buf, &mut n, xreg(1));
                            put_str(&mut buf, &mut n, b" x24=");
                            put_hex(&mut buf, &mut n, xreg(24));
                            put_str(&mut buf, &mut n, b" x25=");
                            put_hex(&mut buf, &mut n, xreg(25));
                            put_str(&mut buf, &mut n, b" bmp0=");
                            put_hex(&mut buf, &mut n, *(0xf10102f60u64 as *const u64));
                            put_str(&mut buf, &mut n, b" frames=");
                            let mut fp = xreg(29);
                            for _ in 0..10 {
                                if !(0xf00000000..0xf20000000).contains(&fp) && !(0x7000000000..0x8000000000).contains(&fp) {
                                    break;
                                }
                                let ret = unsafe { *((fp + 8) as *const u64) };
                                put_hex(&mut buf, &mut n, ret);
                                put_str(&mut buf, &mut n, b",");
                                fp = unsafe { *(fp as *const u64) };
                            }
                            buf[n] = b'\n';
                            n += 1;
                            write(2, buf.as_ptr(), n);
                        }
                    }
                    let bitmap_addr = BITMAP_WATCH_ADDR.load(std::sync::atomic::Ordering::Relaxed);
                    if bitmap_addr != 0 && addr >= bitmap_addr && addr < bitmap_addr + 0x40 {
                        let mut buf = [0u8; 2048];
                        let mut n = 0usize;
                        put_str(&mut buf, &mut n, b"BITMAPWRITE addr=");
                        put_hex(&mut buf, &mut n, addr);
                        put_str(&mut buf, &mut n, b" pc=");
                        put_hex(&mut buf, &mut n, pc);
                        put_str(&mut buf, &mut n, b" val=");
                        put_hex(&mut buf, &mut n, wval);
                        put_str(&mut buf, &mut n, b" x0=");
                        put_hex(&mut buf, &mut n, xreg(0));
                        put_str(&mut buf, &mut n, b" x1=");
                        put_hex(&mut buf, &mut n, xreg(1));
                        put_str(&mut buf, &mut n, b" frames=");
                        let mut fp = xreg(29);
                        for _ in 0..10 {
                            if !(0xf00000000..0xf20000000).contains(&fp) && !(0x7000000000..0x8000000000).contains(&fp) {
                                break;
                            }
                            let ret = unsafe { *((fp + 8) as *const u64) };
                            put_hex(&mut buf, &mut n, ret);
                            put_str(&mut buf, &mut n, b",");
                            fp = unsafe { *(fp as *const u64) };
                        }
                        buf[n] = b'\n';
                        n += 1;
                        write(2, buf.as_ptr(), n);
                    }
                    let inv_hit = [0xf10100de8u64, 0xf10100d60, 0xf10108f28, 0xf10108ee0, 0xf10100520, 0xf10100df0, 0xf10108ed0, 0xf10108ed8, 0xf10102f60, 0xf10102f70, 0xf10100d88, 0xf10100dd0, 0xf10100de0].iter().any(|&a| addr < a + 8 && addr + store_size > a);
                    if inv_hit {
                        let mut buf = [0u8; 2048];
                        let mut n = 0usize;
                        put_str(&mut buf, &mut n, b"INVWRITE addr=");
                        put_hex(&mut buf, &mut n, addr);
                        put_str(&mut buf, &mut n, b" pc=");
                        put_hex(&mut buf, &mut n, pc);
                        put_str(&mut buf, &mut n, b" lr=");
                        put_hex(&mut buf, &mut n, xreg(30));
                        put_str(&mut buf, &mut n, b" val=");
                        put_hex(&mut buf, &mut n, wval);
                        put_str(&mut buf, &mut n, b" x0=");
                        put_hex(&mut buf, &mut n, xreg(0));
                        put_str(&mut buf, &mut n, b" x1=");
                        put_hex(&mut buf, &mut n, xreg(1));
                        put_str(&mut buf, &mut n, b" frames=");
                        let mut fp = xreg(29);
                        for _ in 0..12 {
                            if !(0xf00000000..0xf20000000).contains(&fp) && !(0x7000000000..0x8000000000).contains(&fp) {
                                break;
                            }
                            let ret = unsafe { *((fp + 8) as *const u64) };
                            put_hex(&mut buf, &mut n, ret);
                            put_str(&mut buf, &mut n, b",");
                            fp = unsafe { *(fp as *const u64) };
                        }
                        buf[n] = b'\n';
                        n += 1;
                        write(2, buf.as_ptr(), n);
                    }
                    let vwt_addr = VWT_WATCH_ADDR.load(std::sync::atomic::Ordering::Relaxed);
                    if vwt_addr != 0 && addr < vwt_addr + 0x58 && addr + store_size > vwt_addr + 0x40 {
                        let mut buf = [0u8; 2048];
                        let mut n = 0usize;
                        put_str(&mut buf, &mut n, b"VWTWRITE addr=");
                        put_hex(&mut buf, &mut n, addr);
                        put_str(&mut buf, &mut n, b" pc=");
                        put_hex(&mut buf, &mut n, pc);
                        put_str(&mut buf, &mut n, b" lr=");
                        put_hex(&mut buf, &mut n, xreg(30));
                        put_str(&mut buf, &mut n, b" val=");
                        put_hex(&mut buf, &mut n, wval);
                        put_str(&mut buf, &mut n, b" x0=");
                        put_hex(&mut buf, &mut n, xreg(0));
                        put_str(&mut buf, &mut n, b" x1=");
                        put_hex(&mut buf, &mut n, xreg(1));
                        put_str(&mut buf, &mut n, b" x2=");
                        put_hex(&mut buf, &mut n, xreg(2));
                        buf[n] = b'\n';
                        n += 1;
                        write(2, buf.as_ptr(), n);
                    }
                    let corrupt = addr >= 0xf10000840 && addr < 0xf10000850 && store_size >= 8 && (0xf00000000..0xf20000000).contains(&wval);
                    let nodewrite = (addr < 0xf10000850 && addr + store_size > 0xf10000840) || (addr < 0xf100005d0 && addr + store_size > 0xf100005c0) || (addr < 0xf1000081c && addr + store_size > 0xf10000819);
                    if corrupt || nodewrite {
                        let mut buf = [0u8; 2048];
                        let mut n = 0usize;
                        put_str(&mut buf, &mut n, if corrupt { b"WRITE840 addr=" } else { b"NODEWRITE addr=" });
                        put_hex(&mut buf, &mut n, addr);
                        put_str(&mut buf, &mut n, b" pc=");
                        put_hex(&mut buf, &mut n, pc);
                        put_str(&mut buf, &mut n, b" lr=");
                        put_hex(&mut buf, &mut n, xreg(30));
                        for i in 0..10usize {
                            put_str(&mut buf, &mut n, b" x");
                            buf[n] = b'0' + i as u8;
                            n += 1;
                            buf[n] = b'=';
                            n += 1;
                            put_hex(&mut buf, &mut n, xreg(i));
                        }
                        for i in [19usize, 20, 21, 23, 24, 25, 26] {
                            put_str(&mut buf, &mut n, b" x");
                            buf[n] = b'0' + (i / 10) as u8;
                            n += 1;
                            buf[n] = b'0' + (i % 10) as u8;
                            n += 1;
                            buf[n] = b'=';
                            n += 1;
                            put_hex(&mut buf, &mut n, xreg(i));
                        }
                        buf[n] = b'\n';
                        n += 1;
                        write(2, buf.as_ptr(), n);
                        {
                            let tbl = 0x6a09a8528u64;
                            let bmp = *((tbl + 0x40) as *const u64);
                            let sds = *((tbl + 0x50) as *const u64);
                            n = 0;
                            put_str(&mut buf, &mut n, b"  table used=");
                            put_hex(&mut buf, &mut n, *((tbl + 0x1c) as *const u32) as u64);
                            put_str(&mut buf, &mut n, b" cursor=");
                            put_hex(&mut buf, &mut n, *((tbl + 0x24) as *const u32) as u64);
                            put_str(&mut buf, &mut n, b" bmp=");
                            put_hex(&mut buf, &mut n, bmp);
                            put_str(&mut buf, &mut n, b" bmp0=");
                            put_hex(&mut buf, &mut n, if bmp != 0 { *(bmp as *const u64) } else { 0 });
                            put_str(&mut buf, &mut n, b" bmpcnt=");
                            put_hex(&mut buf, &mut n, *((tbl + 0x48) as *const u64));
                            put_str(&mut buf, &mut n, b" sds=");
                            put_hex(&mut buf, &mut n, sds);
                            put_str(&mut buf, &mut n, b" sds0=");
                            put_hex(&mut buf, &mut n, if sds != 0 { *(sds as *const u64) } else { 0 });
                            put_str(&mut buf, &mut n, b" oldbmp0=");
                            put_hex(&mut buf, &mut n, *(0xf10102f60u64 as *const u64));
                            buf[n] = b'\n';
                            n += 1;
                            write(2, buf.as_ptr(), n);
                        }
                        for (tag, meta) in [(b"  meta@x2:" as &[u8], xreg(2)), (b"  meta@x6:", xreg(6)), (b"  meta@x7:", xreg(7)), (b"  meta@x21:", xreg(21)), (b"  type@x25:", xreg(25)), (b"  tmeta0:", if xreg(25) != 0 { *(xreg(25) as *const u64) } else { 0 }), (b"  tmeta8:", if xreg(25) != 0 { *((xreg(25) + 8) as *const u64) } else { 0 })] {
                            n = 0;
                            put_str(&mut buf, &mut n, tag);
                            put_hex(&mut buf, &mut n, meta);
                            if (0xf00000000..0xf20000000).contains(&meta) || (0x6a0000000..0x6b0000000).contains(&meta) || (0x7c0000000..0x7d0000000).contains(&meta) {
                                for i in 0..6u64 {
                                    buf[n] = b' ';
                                    n += 1;
                                    put_hex(&mut buf, &mut n, *((meta + i * 8) as *const u64));
                                }
                                let wit = *((meta - 8) as *const u64);
                                put_str(&mut buf, &mut n, b" wit=");
                                put_hex(&mut buf, &mut n, wit);
                                if (0xf00000000..0xf20000000).contains(&wit) || (0x6a0000000..0x6b0000000).contains(&wit) || (0x7c0000000..0x7d0000000).contains(&wit) {
                                    put_str(&mut buf, &mut n, b" size=");
                                    put_hex(&mut buf, &mut n, *((wit + 0x40) as *const u64));
                                    put_str(&mut buf, &mut n, b" stride=");
                                    put_hex(&mut buf, &mut n, *((wit + 0x48) as *const u64));
                                    put_str(&mut buf, &mut n, b" flags=");
                                    put_hex(&mut buf, &mut n, *((wit + 0x50) as *const u64));
                                }
                                let desc = *((meta + 8) as *const u64);
                                if (0x6a0000000..0x6b0000000).contains(&desc) || (0x7c0000000..0x7d0000000).contains(&desc) {
                                    let rel = *((desc + 8) as *const u32) as i32 as i64;
                                    let name_addr = (desc + 8).wrapping_add(rel as u64);
                                    if !((0x6a0000000..0x6b0000000).contains(&name_addr) || (0x7c0000000..0x7d0000000).contains(&name_addr)) {
                                        buf[n] = b'\n';
                                        n += 1;
                                        write(2, buf.as_ptr(), n);
                                        continue;
                                    }
                                    put_str(&mut buf, &mut n, b" name=");
                                    for i in 0..24u64 {
                                        let c = *((name_addr + i) as *const u8);
                                        if c == 0 {
                                            break;
                                        }
                                        buf[n] = c;
                                        n += 1;
                                    }
                                }
                            }
                            buf[n] = b'\n';
                            n += 1;
                            write(2, buf.as_ptr(), n);
                        }
                        if VWT_WATCH_ADDR.load(std::sync::atomic::Ordering::Relaxed) == 0 {
                            let meta = 0xf1011a828u64;
                            if *(meta as *const u64) == 0x200 {
                                let wit = *((meta - 8) as *const u64);
                                if (0xf00000000..0xf20000000).contains(&wit) {
                                    VWT_WATCH_ADDR.store(wit, std::sync::atomic::Ordering::Relaxed);
                                    VWT_WATCH_PAGE.store(wit & !0xfff, std::sync::atomic::Ordering::Relaxed);
                                    mprotect(wit & !0xfff, 0x1000, 1);
                                    let mut buf = [0u8; 2048];
                                    let mut n = 0usize;
                                    put_str(&mut buf, &mut n, b"VWTARM wit=");
                                    put_hex(&mut buf, &mut n, wit);
                                    put_str(&mut buf, &mut n, b" size=");
                                    put_hex(&mut buf, &mut n, *((wit + 0x40) as *const u64));
                                    put_str(&mut buf, &mut n, b" flags=");
                                    put_hex(&mut buf, &mut n, *((wit + 0x50) as *const u64));
                                    buf[n] = b'\n';
                                    n += 1;
                                    write(2, buf.as_ptr(), n);
                                }
                            }
                        }
                        if corrupt {
                            exit(140);
                        }
                    }
                    let insn = *(pc as *const u32);
                    let rt = (insn & 0x1f) as usize;
                    let rn = ((insn >> 5) & 0x1f) as usize;
                    let base = xreg(rn);
                    let mut done = false;
                    mprotect(addr & !0xfff, 0x1000, 3);
                    let rs = ((insn >> 16) & 0x1f) as usize;
                    let set_reg = |r: usize, v: u64| {
                        if r != 31 {
                            unsafe { *(mctx.add((r + 1) * 8) as *mut u64) = v };
                        }
                    };
                    if insn & 0xff600c00 == 0xf8200000 || insn & 0xff600c00 == 0xb8200000 {
                        // LDADD/LDCLR/LDSET/SWP family (Rt=31 is STADD etc.)
                        let wide = insn & 0xff600c00 == 0xf8200000;
                        let sub = (insn >> 12) & 0xf;
                        if wide {
                            let old = *(base as *const u64);
                            let s = vreg(rs);
                            let newv = match sub {
                                0 => old.wrapping_add(s),
                                1 => old & !s,
                                2 => old ^ s,
                                3 => old | s,
                                8 => s,
                                _ => old,
                            };
                            *(base as *mut u64) = newv;
                            set_reg(rt, old);
                        } else {
                            let old = *(base as *const u32) as u64;
                            let s = vreg(rs) & 0xffffffff;
                            let newv = match sub {
                                0 => old.wrapping_add(s),
                                1 => old & !s,
                                2 => old ^ s,
                                3 => old | s,
                                8 => s,
                                _ => old,
                            } & 0xffffffff;
                            *(base as *mut u32) = newv as u32;
                            set_reg(rt, old);
                        }
                        done = true;
                    } else if insn & 0xff207c00 == 0xc8207c00 || insn & 0xff207c00 == 0x88207c00 {
                        // CAS: Rs=expected, Rt=new; Rs := old
                        let wide = insn & 0xff207c00 == 0xc8207c00;
                        if wide {
                            let old = *(base as *const u64);
                            if old == vreg(rs) {
                                *(base as *mut u64) = vreg(rt);
                            }
                            set_reg(rs, old);
                        } else {
                            let old = *(base as *const u32) as u64;
                            if old == vreg(rs) & 0xffffffff {
                                *(base as *mut u32) = vreg(rt) as u32;
                            }
                            set_reg(rs, old);
                        }
                        done = true;
                    } else if insn & 0xff800000 == 0xc8000000 || insn & 0xff800000 == 0x88000000 {
                        // STXR: Rs=status, Rt=value
                        if insn & 0xff800000 == 0xc8000000 {
                            *(base as *mut u64) = vreg(rt);
                        } else {
                            *(base as *mut u32) = vreg(rt) as u32;
                        }
                        set_reg(rs, 0);
                        done = true;
                    } else if insn & 0xfffffc00 == 0x089ffc00 || insn & 0xfffffc00 == 0x489ffc00 || insn & 0xfffffc00 == 0x889ffc00 || insn & 0xfffffc00 == 0xc89ffc00 {
                        // STLR family
                        match insn >> 30 {
                            0 => *(base as *mut u8) = vreg(rt) as u8,
                            1 => *(base as *mut u16) = vreg(rt) as u16,
                            2 => *(base as *mut u32) = vreg(rt) as u32,
                            _ => *(base as *mut u64) = vreg(rt),
                        }
                        done = true;
                    } else if insn & 0xffc00000 == 0xf9000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64 * 8;
                        *((base + imm) as *mut u64) = vreg(rt);
                        done = true;
                    } else if insn & 0xffc00000 == 0x39000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64;
                        *((base + imm) as *mut u8) = vreg(rt) as u8;
                        done = true;
                    } else if insn & 0xffc00000 == 0x79000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64 * 2;
                        *((base + imm) as *mut u16) = vreg(rt) as u16;
                        done = true;
                    } else if insn & 0xffc00000 == 0xb9000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64 * 4;
                        *((base + imm) as *mut u32) = vreg(rt) as u32;
                        done = true;
                    } else if insn & 0xff800000 == 0xa9800000 || insn & 0xff800000 == 0xa8800000 || insn & 0xff800000 == 0xa9000000 {
                        let rt2 = ((insn >> 10) & 0x1f) as usize;
                        let imm7 = (((insn >> 15) & 0x7f) as i64) << 57 >> 57;
                        let off = imm7 * 8;
                        let pre = insn & 0xff800000 == 0xa9800000;
                        let post = insn & 0xff800000 == 0xa8800000;
                        let target = if post { base } else { (base as i64 + off) as u64 };
                        *(target as *mut u64) = vreg(rt);
                        *((target + 8) as *mut u64) = vreg(rt2);
                        if pre || post {
                            let nb = (base as i64 + off) as u64;
                            if rn == 31 {
                                *(mctx.add(32 * 8) as *mut u64) = nb;
                            } else {
                                *(mctx.add((rn + 1) * 8) as *mut u64) = nb;
                            }
                        }
                        done = true;
                    } else if insn & 0xffe00000 == 0xf8000000 {
                        let imm9 = (((insn >> 12) & 0x1ff) as i64) << 55 >> 55;
                        *((base as i64 + imm9) as *mut u64) = vreg(rt);
                        done = true;
                    } else if insn & 0xffe00000 == 0x38000000 {
                        let imm9 = (((insn >> 12) & 0x1ff) as i64) << 55 >> 55;
                        *((base as i64 + imm9) as *mut u8) = vreg(rt) as u8;
                        done = true;
                    } else if insn & 0xffe00000 == 0x78000000 {
                        let imm9 = (((insn >> 12) & 0x1ff) as i64) << 55 >> 55;
                        *((base as i64 + imm9) as *mut u16) = vreg(rt) as u16;
                        done = true;
                    } else if insn & 0xffe00000 == 0xb8000000 {
                        let imm9 = (((insn >> 12) & 0x1ff) as i64) << 55 >> 55;
                        *((base as i64 + imm9) as *mut u32) = vreg(rt) as u32;
                        done = true;
                    } else if insn & 0xffe00c00 == 0xf8200800 || insn & 0xffe00c00 == 0x38200800 || insn & 0xffe00c00 == 0x78200800 || insn & 0xffe00c00 == 0xb8200800 {
                        // STR/B/H (register): option in bits
                        // 15:13, S (shift) in bit 12.
                        let rm = ((insn >> 16) & 0x1f) as usize;
                        let option = (insn >> 13) & 7;
                        let s = (insn >> 12) & 1;
                        let size_log = match insn & 0xff000000 {
                            0xf8000000 => 3u32,
                            0xb8000000 => 2,
                            0x78000000 => 1,
                            _ => 0,
                        };
                        let raw = vreg(rm);
                        let ext = match option {
                            0b010 => (raw as u32) as u64,
                            0b110 => (raw as u32 as i32) as i64 as u64,
                            0b111 => raw,
                            _ => raw,
                        };
                        let off = ext << if s == 1 { size_log } else { 0 };
                        let target = base.wrapping_add(off);
                        match size_log {
                            3 => *(target as *mut u64) = vreg(rt),
                            2 => *(target as *mut u32) = vreg(rt) as u32,
                            1 => *(target as *mut u16) = vreg(rt) as u16,
                            _ => *(target as *mut u8) = vreg(rt) as u8,
                        }
                        done = true;
                    } else if insn & 0xfffffc00 == 0xc89f7c00 {
                        *(base as *mut u64) = vreg(rt);
                        done = true;
                    } else if insn & 0xff800000 == 0x29000000 || insn & 0xff800000 == 0x29800000 || insn & 0xff800000 == 0x28800000 {
                        // STP W pair.
                        let rt2 = ((insn >> 10) & 0x1f) as usize;
                        let imm7 = (((insn >> 15) & 0x7f) as i64) << 57 >> 57;
                        let off = imm7 * 4;
                        let post = insn & 0xff800000 == 0x28800000;
                        let pre = insn & 0xff800000 == 0x29800000;
                        let target = if post { base } else { (base as i64 + off) as u64 };
                        *(target as *mut u32) = vreg(rt) as u32;
                        *((target + 4) as *mut u32) = vreg(rt2) as u32;
                        if pre || post {
                            let nb = (base as i64 + off) as u64;
                            if rn == 31 {
                                *(mctx.add(32 * 8) as *mut u64) = nb;
                            } else {
                                *(mctx.add((rn + 1) * 8) as *mut u64) = nb;
                            }
                        }
                        done = true;
                    } else if insn & 0xff800000 == 0x6d000000 || insn & 0xff800000 == 0x6d800000 || insn & 0xff800000 == 0x6c800000 || insn & 0xff800000 == 0x2d000000 || insn & 0xff800000 == 0x2d800000 || insn & 0xff800000 == 0x2c800000 {
                        // STP D/S pair (SIMD).
                        let rt2 = ((insn >> 10) & 0x1f) as usize;
                        let imm7 = (((insn >> 15) & 0x7f) as i64) << 57 >> 57;
                        let is_d = insn & 0x40000000 != 0;
                        let scale = if is_d { 8 } else { 4 };
                        let off = imm7 * scale;
                        let post = insn & 0x00800000 == 0 && insn & 0xff800000 != 0x6d000000 && insn & 0xff800000 != 0x2d000000;
                        let pre = insn & 0xff800000 == 0x6d800000 || insn & 0xff800000 == 0x2d800000;
                        let target = if post { base } else { (base as i64 + off) as u64 };
                        for (k, r) in [rt, rt2].iter().enumerate() {
                            let vbase = mctx.add(272 + 16 + r * 16);
                            if is_d {
                                *((target + k as u64 * 8) as *mut u64) = *(vbase as *const u64);
                            } else {
                                *((target + k as u64 * 4) as *mut u32) = *(vbase as *const u32);
                            }
                        }
                        if pre || post {
                            let nb = (base as i64 + off) as u64;
                            if rn == 31 {
                                *(mctx.add(32 * 8) as *mut u64) = nb;
                            } else {
                                *(mctx.add((rn + 1) * 8) as *mut u64) = nb;
                            }
                        }
                        done = true;
                    } else if insn & 0xff800000 == 0xad000000 || insn & 0xff800000 == 0xad800000 || insn & 0xff800000 == 0xac800000 {
                        // STP Q pair (SIMD).
                        let rt2 = ((insn >> 10) & 0x1f) as usize;
                        let imm7 = (((insn >> 15) & 0x7f) as i64) << 57 >> 57;
                        let off = imm7 * 16;
                        let post = insn & 0xff800000 == 0xac800000;
                        let pre = insn & 0xff800000 == 0xad800000;
                        let target = if post { base } else { (base as i64 + off) as u64 };
                        for (k, r) in [rt, rt2].iter().enumerate() {
                            let vbase = mctx.add(272 + 16 + r * 16);
                            let lo = *(vbase as *const u64);
                            let hi = *(vbase.add(8) as *const u64);
                            *((target + k as u64 * 16) as *mut u64) = lo;
                            *((target + k as u64 * 16 + 8) as *mut u64) = hi;
                        }
                        if pre || post {
                            let nb = (base as i64 + off) as u64;
                            if rn == 31 {
                                *(mctx.add(32 * 8) as *mut u64) = nb;
                            } else {
                                *(mctx.add((rn + 1) * 8) as *mut u64) = nb;
                            }
                        }
                        done = true;
                    } else if insn & 0xffc00000 == 0xfd000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64 * 8;
                        let vbase = mctx.add(272 + 16 + rt * 16);
                        *((base + imm) as *mut u64) = *(vbase as *const u64);
                        done = true;
                    } else if insn & 0xffc00000 == 0xbd000000 {
                        let imm = ((insn >> 10) & 0xfff) as u64 * 4;
                        let vbase = mctx.add(272 + 16 + rt * 16);
                        *((base + imm) as *mut u32) = *(vbase as *const u32);
                        done = true;
                    } else if insn & 0xffe00000 == 0x3c800000 || insn & 0xffe00000 == 0xfc000000 || insn & 0xffe00000 == 0xbc000000 || insn & 0xffe00000 == 0x7c000000 || insn & 0xffe00000 == 0x3c000000 {
                        // STUR (SIMD) unscaled imm9.
                        let imm9 = (((insn >> 12) & 0x1ff) as i64) << 55 >> 55;
                        let target = (base as i64 + imm9) as u64;
                        let vbase = mctx.add(272 + 16 + rt * 16);
                        match insn & 0xffe00000 {
                            0x3c800000 => {
                                *(target as *mut u64) = *(vbase as *const u64);
                                *((target + 8) as *mut u64) = *(vbase.add(8) as *const u64);
                            }
                            0xfc000000 => *(target as *mut u64) = *(vbase as *const u64),
                            0xbc000000 => *(target as *mut u32) = *(vbase as *const u32),
                            0x7c000000 => *(target as *mut u16) = *(vbase as *const u16),
                            _ => *(target as *mut u8) = *(vbase as *const u8),
                        }
                        done = true;
                    } else if insn & 0xffe00c00 == 0x3ca00800 || insn & 0xffe00c00 == 0xfca00800 || insn & 0xffe00c00 == 0xbca00800 || insn & 0xffe00c00 == 0x7ca00800 || insn & 0xffe00c00 == 0x3ca00000 {
                        // STR (SIMD, register offset).
                        let rm = ((insn >> 16) & 0x1f) as usize;
                        let option = (insn >> 13) & 7;
                        let s = (insn >> 12) & 1;
                        let size_log = match insn & 0xffe00c00 {
                            0x3ca00800 => 4u32,
                            0xfca00800 => 3,
                            0xbca00800 => 2,
                            0x7ca00800 => 1,
                            _ => 0,
                        };
                        let raw = vreg(rm);
                        let ext = match option {
                            0b010 => (raw as u32) as u64,
                            0b110 => (raw as u32 as i32) as i64 as u64,
                            _ => raw,
                        };
                        let target = base.wrapping_add(ext << if s == 1 { size_log } else { 0 });
                        let vbase = mctx.add(272 + 16 + rt * 16);
                        match size_log {
                            4 => {
                                *(target as *mut u64) = *(vbase as *const u64);
                                *((target + 8) as *mut u64) = *(vbase.add(8) as *const u64);
                            }
                            3 => *(target as *mut u64) = *(vbase as *const u64),
                            2 => *(target as *mut u32) = *(vbase as *const u32),
                            1 => *(target as *mut u16) = *(vbase as *const u16),
                            _ => *(target as *mut u8) = *(vbase as *const u8),
                        }
                        done = true;
                    } else if insn & 0xffc00000 == 0x3d800000 {
                        // STR Q (unsigned imm): vregs live in
                        // the fpsimd context after pstate:
                        // magic(4) size(4) fpsr(4) fpcr(4)
                        // then 32 x 16-byte regs at +272+16.
                        let imm = ((insn >> 10) & 0xfff) as u64 * 16;
                        let vbase = mctx.add(272 + 16 + rt * 16);
                        let lo = *(vbase as *const u64);
                        let hi = *(vbase.add(8) as *const u64);
                        *((base + imm) as *mut u64) = lo;
                        *((base + imm + 8) as *mut u64) = hi;
                        done = true;
                    }
                    mprotect(addr & !0xfff, 0x1000, 1);
                    if done {
                        *(mctx.add(33 * 8) as *mut u64) = pc + 4;
                        return;
                    }
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"WATCH-UNDECODED addr=");
                    put_hex(&mut buf, &mut n, addr);
                    put_str(&mut buf, &mut n, b" pc=");
                    put_hex(&mut buf, &mut n, pc);
                    put_str(&mut buf, &mut n, b" insn=");
                    put_hex(&mut buf, &mut n, insn as u64);
                    buf[n] = b'\n';
                    n += 1;
                    write(2, buf.as_ptr(), n);
                    exit(141);
                }
                {
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"  mctx:");
                    for i in 0..36usize {
                        buf[n] = b' ';
                        n += 1;
                        put_hex(&mut buf, &mut n, reg(i));
                        if n > 440 {
                            write(2, buf.as_ptr(), n);
                            n = 0;
                        }
                    }
                    buf[n] = b'\n';
                    n += 1;
                    write(2, buf.as_ptr(), n);
                }
                let mut buf = [0u8; 2048];
                let mut n = 0usize;
                put_str(&mut buf, &mut n, b"SEGV addr=");
                put_hex(&mut buf, &mut n, addr);
                put_str(&mut buf, &mut n, b" pc=");
                put_hex(&mut buf, &mut n, pc);
                put_str(&mut buf, &mut n, b" lr=");
                put_hex(&mut buf, &mut n, xreg(30));
                put_str(&mut buf, &mut n, b" sp=");
                put_hex(&mut buf, &mut n, sp);
                for i in 0..29usize {
                    put_str(&mut buf, &mut n, b" x");
                    if i >= 10 {
                        buf[n] = b'0' + (i / 10) as u8;
                        n += 1;
                    }
                    buf[n] = b'0' + (i % 10) as u8;
                    n += 1;
                    buf[n] = b'=';
                    n += 1;
                    put_hex(&mut buf, &mut n, xreg(i));
                    if n > 440 {
                        write(2, buf.as_ptr(), n);
                        n = 0;
                    }
                }
                buf[n] = b'\n';
                n += 1;
                write(2, buf.as_ptr(), n);
                // Dump instruction words around pc and a few
                // candidate object pointers for symbolization.
                let mut buf = [0u8; 2048];
                let mut n = 0usize;
                put_str(&mut buf, &mut n, b"  code@pc-64:");
                for i in 0..if pc > 0x10000 { 24u64 } else { 0 } {
                    let w = *((pc - 64 + i * 4) as *const u32);
                    buf[n] = b' ';
                    n += 1;
                    put_hex(&mut buf, &mut n, w as u64);
                    if n > 440 {
                        write(2, buf.as_ptr(), n);
                        n = 0;
                    }
                }
                buf[n] = b'\n';
                n += 1;
                write(2, buf.as_ptr(), n);
                {
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"  stackrets:");
                    for i in 0..384u64 {
                        let w = *((sp + i * 8) as *const u64);
                        if (0x600000000..0x800000000).contains(&w) {
                            buf[n] = b' ';
                            n += 1;
                            put_hex(&mut buf, &mut n, w);
                            if n > 440 { write(2, buf.as_ptr(), n); n = 0; }
                        }
                    }
                    buf[n] = b'\n'; n += 1;
                    write(2, buf.as_ptr(), n);
                }
                for (name, base) in [(b"x21m" as &[u8], xreg(21) & 0x00ff_ffff_ffff_ffff), (b"x20d", xreg(20)), (b"x29m50" as &[u8], xreg(29).wrapping_sub(0x50)), (b"x29m1c", xreg(29).wrapping_sub(0x1c0)), (b"x0" as &[u8], xreg(0)), (b"x1", xreg(1)), (b"node840", 0xf10000840u64), (b"node8e4", 0xf100008e4u64), (b"node818", 0xf10000818u64), (b"node5c0", 0xf100005c0u64), (b"sp", sp), (b"graph180", 0xf10100c70u64 + 0x180), (b"graphf0", 0xf10100c70u64 + 0xf0), (b"iagtable", 0x6a09a8528u64), (b"x0m8", xreg(0).wrapping_sub(8)), (b"x14", xreg(14)), (b"got602b8", 0x6a0a602b8u64), (b"got5d4d0", 0x6a0a5d4d0u64), (b"got5abe8", 0x6a0a5abe8u64), (b"vwt", if (0xf00000000..0xf20000000).contains(&xreg(0)) { *((xreg(0) - 8) as *const u64) } else { 0 }), (b"desc", if (0xf00000000..0xf20000000).contains(&xreg(0)) { *((xreg(0) + 8) as *const u64) } else { 0 }), (b"x25", xreg(25)), (b"x26", xreg(26)), (b"x28", xreg(28)), (b"x24", xreg(24)), (b"x20", xreg(20)), (b"x2", xreg(2)), (b"x19", xreg(19)), (b"x29m50", xreg(29).wrapping_sub(0x50)), (b"x29m1c", xreg(29).wrapping_sub(0x1c0))] {
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"  mem@");
                    put_str(&mut buf, &mut n, name);
                    put_str(&mut buf, &mut n, b"=");
                    put_hex(&mut buf, &mut n, base);
                    put_str(&mut buf, &mut n, b":");
                    if (0xf00000000..0xf20000000).contains(&base) || (0x6a0000000..0x6b0000000).contains(&base) || (0xf08000000..0xf09000000).contains(&base) || (0xf00000000..0xf20000000).contains(&base) {
                        for i in 0..32u64 {
                            let w = *((base + i * 8) as *const u64);
                            buf[n] = b' ';
                            n += 1;
                            put_hex(&mut buf, &mut n, w);
                        }
                    }
                    buf[n] = b'\n';
                    n += 1;
                    write(2, buf.as_ptr(), n);
                }
                let mut fp = xreg(29);
                for _ in 0..24 {
                    if fp == 0 || fp & 7 != 0 {
                        break;
                    }
                    let next = *(fp as *const u64);
                    let ret = *((fp + 8) as *const u64);
                    let mut buf = [0u8; 2048];
                    let mut n = 0usize;
                    put_str(&mut buf, &mut n, b"  frame fp=");
                    put_hex(&mut buf, &mut n, fp);
                    put_str(&mut buf, &mut n, b" ret=");
                    put_hex(&mut buf, &mut n, ret);
                    buf[n] = b'\n';
                    n += 1;
                    write(2, buf.as_ptr(), n);
                    if next <= fp {
                        break;
                    }
                    fp = next;
                }
                exit(139);
            }
        }
        extern "C" {
            fn sigaction(sig: i32, act: *const u64, old: *mut u64) -> i32;
            fn sigaltstack(ss: *const u64, old: *mut u64) -> i32;
        }
        // Raw syscalls: libc write/exit interposition in
        // this binary cannot be trusted from a signal
        // handler (the handler ran but produced no output).
        unsafe fn write(fd: i32, buf: *const u8, len: usize) -> isize {
            let ret: isize;
            core::arch::asm!(
                "svc #0",
                in("x8") 64u64,
                in("x0") fd as u64,
                in("x1") buf as u64,
                in("x2") len as u64,
                lateout("x0") ret,
            );
            ret
        }
        unsafe fn exit(code: i32) -> ! {
            core::arch::asm!(
                "svc #0",
                in("x8") 94u64,
                in("x0") code as u64,
                options(noreturn)
            );
        }
        // Alternate stack so a stack-overflow SIGSEGV can
        // still report instead of double-faulting silently.
        static mut ALT_STACK: [u8; 65536] = [0; 65536];
        let alt: [u64; 3] = [
            core::ptr::addr_of_mut!(ALT_STACK) as u64,
            0,
            65536,
        ];
        let alt_rc = sigaltstack(alt.as_ptr(), core::ptr::null_mut());
        // Bionic LP64 struct sigaction: int sa_flags first,
        // then the handler pointer, mask, restorer.
        let mut action: [u64; 32] = [0; 32];
        action[0] = 4 | 0x0800_0000; // SA_SIGINFO | SA_ONSTACK
        action[1] = handler as usize as u64;
        let rc = sigaction(11, action.as_ptr(), core::ptr::null_mut());
        for sig in [4, 5, 7] {
            sigaction(sig, action.as_ptr(), core::ptr::null_mut());
        }
        let mut old: [u64; 32] = [0; 32];
        let rc2 = sigaction(11, core::ptr::null(), old.as_mut_ptr());
        eprintln!(
            "segv reporter: sigaltstack rc={alt_rc} sigaction rc={rc} readback rc={rc2} handler={:#x} flags={:#x}",
            old[1], old[0]
        );
    }
}

fn fixture_path() -> PathBuf {
    std::env::var_os("SWIFT_FIXTURE_IPA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/SwiftUIFixture.ipa")
        })
}

fn components_dir() -> PathBuf {
    std::env::var_os("GUEST_COMPONENTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../guest-components-image/guest-image")
        })
}

fn stub_image_dir() -> PathBuf {
    std::env::var_os("GUEST_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-image")
        })
}

fn link_tree(from: &Path, into: &Path) {
    // The destination directory itself must exist before
    // file symlinks land in it; framework bundles linked
    // directly (link_stub_tree) otherwise lose every file.
    let _ = std::fs::create_dir_all(into);
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    for entry in entries.flatten() {
        let src = entry.path();
        let dst = into.join(entry.file_name());
        if src.is_dir() {
            let _ = std::fs::create_dir_all(&dst);
            link_tree(&src, &dst);
        } else if !dst.exists() {
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&src, &dst);
            #[cfg(not(unix))]
            let _ = std::fs::copy(&src, &dst);
        }
    }
}

/// Frameworks in the fixture's dependency closure. The full
/// stub image carries 200+ survey frameworks; binding all of
/// them under qemu takes tens of minutes of emulated host
/// code and proves nothing about the fixture, whose dyld
/// closure is what a real launch loads. The full-image bind
/// is verified on the host (SWIFT_FIXTURE_FULL_IMAGE=1).
const CLOSURE_FRAMEWORKS: &[&str] = &[
    "Foundation",
    "CoreFoundation",
    "Combine",
    "UIKit",
    "CoreGraphics",
    "QuartzCore",
    "CoreText",
    "ImageIO",
    "CoreServices",
    "CFNetwork",
    "Security",
    "SystemConfiguration",
    "CoreData",
    "CoreLocation",
    "UniformTypeIdentifiers",
    "Metal",
    "AVFoundation",
    "CoreMedia",
    "CoreVideo",
    "CoreAudio",
    "AudioToolbox",
    "Accelerate",
    "simd",
    "Accessibility",
    "CoreTransferable",
    "Network",
];

fn link_stub_tree(stubs: &Path, into: &Path) {
    if std::env::var_os("SWIFT_FIXTURE_FULL_IMAGE").is_some() {
        link_tree(stubs, into);
        return;
    }
    // Root files (stub-classes.txt) and usr/ come across
    // whole; frameworks are filtered to the closure.
    let Ok(entries) = std::fs::read_dir(stubs) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let src = entry.path();
        if name == "System" {
            let frameworks = src.join("Library/Frameworks");
            let dst_frameworks = into.join("System/Library/Frameworks");
            let _ = std::fs::create_dir_all(&dst_frameworks);
            if let Ok(framework_entries) = std::fs::read_dir(&frameworks) {
                for framework in framework_entries.flatten() {
                    let dir_name = framework.file_name().to_string_lossy().to_string();
                    let stem = dir_name.trim_end_matches(".framework");
                    if CLOSURE_FRAMEWORKS.contains(&stem) {
                        link_tree(&framework.path(), &dst_frameworks.join(&dir_name));
                    }
                }
            }
            // Non-framework System content (Library/PrivateFrameworks
            // is skipped with the closure filter).
            let library = src.join("Library");
            if let Ok(library_entries) = std::fs::read_dir(&library) {
                for item in library_entries.flatten() {
                    if item.file_name() != "Frameworks" && item.file_name() != "PrivateFrameworks" {
                        link_tree(&item.path(), &into.join("System/Library").join(item.file_name()));
                    }
                }
            }
        } else if src.is_dir() {
            link_tree(&src, &into.join(&name));
        } else {
            let dst = into.join(&name);
            if !dst.exists() {
                #[cfg(unix)]
                let _ = std::os::unix::fs::symlink(&src, &dst);
                #[cfg(not(unix))]
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }
}

/// Merge the P3 stub image and the P2 components image into
/// one system root. P2 wins on shared paths (its C libraries
/// are the real builds); P3 supplies the framework stubs,
/// guest UIKit/Foundation dylibs, libSystem, and
/// stub-classes.txt.
fn merged_root() -> Option<PathBuf> {
    let components = components_dir();
    let stubs = stub_image_dir();
    if !components.join("usr/lib/swift/libswiftCore.dylib").is_file()
        || !stubs.join("usr/lib/libSystem.B.dylib").is_file()
    {
        eprintln!(
            "guest components or stub image missing ({} / {}); probe skipped",
            components.display(),
            stubs.display()
        );
        return None;
    }
    let root = std::env::temp_dir().join(format!("swift-guest-image-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).ok()?;
    // Components first: link_tree keeps the first writer, so
    // real component frameworks (Combine, SwiftUI) shadow
    // their survey stubs; the stub tree fills the rest. The
    // repo guest-system tree carries the real guest dylibs
    // (Combine, UIKit, QuartzCore, WebKit, AVFoundation)
    // that the P3 stub image only surveys, so it links
    // between components and stubs: a SwiftUI typeref's
    // indirect symbolic reference to a Combine descriptor
    // must land on the real descriptor, not a bulk trap.
    link_tree(&components, &root);
    let guest_system = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/guest-dylib/guest-system");
    if guest_system.is_dir() {
        link_tree(&guest_system, &root);
    }
    link_stub_tree(&stubs, &root);
    Some(root)
}

#[test]
fn swiftui_fixture_runs_on_guest_components() {
    install_segv_reporter();
    if std::env::var_os("SEGV_SELFTEST").is_some() {
        eprintln!("segv selftest: dereferencing unmapped");
        unsafe {
            let p = 0xdead_0000usize as *const u64;
            eprintln!("selftest read {}", core::ptr::read_volatile(p));
        }
    }
    let Some(root) = merged_root() else {
        return;
    };
    let ipa = std::fs::read(fixture_path()).expect("SwiftFixture.ipa fixture present");
    let mut session =
        android_bridge::hle_dispatch::launch_real_ipa_session_with_system(&ipa, Some(root.as_path()))
            .expect("swift fixture session launch");
    let report = session.report().clone();

    eprintln!("system images: {} loaded", report.system_images.len());
    eprintln!("system skipped (wrong arch): {:?}", report.system_skipped_images);
    for name in &report.system_images {
        if name.contains("swift") || name.contains("libSystem") || name.contains("libc++") {
            eprintln!("  image {name}");
        }
    }
    eprintln!("system bound symbols: {}", report.system_bound_symbols.len());
    eprintln!("bulk bound symbols: {:?}", report.bulk_bound_symbols);
    eprintln!("unresolved: {:?}", report.unresolved_symbols);
    for watch in [
        "_pthread_self",
        "_pthread_getspecific",
        "_pthread_setspecific",
        "_pthread_key_init_np",
        "_dlopen",
        "_write",
        "_malloc",
        "_objc_getProtocol",
        "_objc_allocateClassPair",
        "_dyld_register_func_for_add_image",
        "_dyld_image_count",
    ] {
        let where_ = if report.system_bound_symbols.iter().any(|s| s == watch) {
            "system"
        } else if report.bulk_bound_symbols.iter().any(|s| s == watch) {
            "bulk"
        } else if report.shipped_bound_symbols.iter().any(|s| s == watch) {
            "shipped"
        } else {
            "hle-or-unbound"
        };
        eprintln!("watch {watch}: {where_}");
    }
    eprintln!("initializers: {}/{}", report.initializers_run, report.initializers_found);
    eprintln!("dispatches: {}", report.dispatch_count);
    eprintln!("guest IMP calls: {}", report.guest_imp_calls);
    eprintln!("unknown: {:?}", report.unknown_dispatches);
    eprintln!("traps: {:?}", report.traps);
    eprintln!("fatal: {:?}", report.fatal);
    eprintln!("main_return: {:?}", report.main_return);
    eprintln!("log lines: {:?}", report.log_lines);
    eprintln!("guest open paths: {:?}", report.guest_open_paths);
    let mut census: Vec<&android_bridge::audit::CensusEntry> =
        report.selector_census.iter().collect();
    census.sort_by(|a, b| b.count.cmp(&a.count));
    eprintln!("selector census top-200:");
    for entry in census.iter().take(200) {
        eprintln!(
            "  {} {} {} implemented={}",
            entry.count, entry.class, entry.selector, entry.implemented
        );
    }
    let mut traps: Vec<(&String, &u64)> = report.bulk_trap_hits.iter().map(|(k, v)| (k, v)).collect();
    traps.sort_by(|a, b| b.1.cmp(a.1));
    eprintln!("bulk trap hits top-20:");
    for (name, count) in traps.iter().take(20) {
        eprintln!("  {count} {name}");
    }

    assert!(
        report
            .system_images
            .iter()
            .any(|n| n == "/System/Library/Frameworks/SwiftUI.framework/SwiftUI"),
        "guest SwiftUI loaded from the components image"
    );
    assert!(
        report
            .system_images
            .iter()
            .any(|n| n == "/usr/lib/swift/libswiftFoundation.dylib"),
        "guest Foundation loaded from the components image"
    );
    assert!(
        report
            .system_bound_symbols
            .iter()
            .any(|s| s.contains("s7SwiftUI")),
        "fixture binds SwiftUI symbols into the guest dylib: {:?}",
        report.system_bound_symbols.len()
    );
    assert!(report.fatal.is_none(), "no fatal: {:?}", report.fatal);
    assert!(
        report.unresolved_symbols.is_empty(),
        "every import binds: {:?}",
        report.unresolved_symbols
    );

    #[cfg(target_arch = "aarch64")]
    {
        assert!(report.executed, "guest code executed");
        assert!(session.window_is_guest(), "guest window is key and visible");
        assert_eq!(session.window_size(), (390.0, 844.0));
        assert!(session.unknown_dispatches().is_empty(), "0 unknown dispatches");

        // Write-watch the IAG node page (see handler).
        if std::env::var_os("WATCH_RECOG").is_some() {
            unsafe {
                core::arch::asm!(
                    "svc #0",
                    in("x8") 226u64,
                    in("x0") 0xf04000000u64,
                    in("x1") 0x1000u64,
                    in("x2") 1u64,
                    lateout("x0") _,
                );
            }
            eprintln!("phase: recog page write-watched");
        }
        if std::env::var_os("WATCH_NODE_PAGE").is_some() {
            unsafe {
                core::arch::asm!(
                    "svc #0",
                    in("x8") 226u64,
                    in("x0") 0xf10000000u64,
                    in("x1") 0x1000u64,
                    in("x2") 1u64,
                    lateout("x0") _,
                );
            }
            eprintln!("phase: node page write-watched");
            for off in [0x800u64, 0x818, 0x840] {
                let a = 0xf10000000 + off;
                let w: Vec<String> = (0..6).map(|i| format!("{:#x}", unsafe { *((a + i * 8) as *const u64) })).collect();
                eprintln!("phase: mem@{a:#x} {}", w.join(" "));
            }
            let graph = 0xf10100c70u64;
            let types = unsafe { *((graph + 0x80) as *const u64) };
            let type_count = unsafe { *((graph + 0x88) as *const u32) };
            eprintln!("phase: graph types={types:#x} count={type_count}");
            for idx in [1u64, 2, 3, 10, 40] {
                if idx >= type_count as u64 { continue; }
                let t = unsafe { *((types + idx * 8) as *const u64) };
                let meta = unsafe { *(t as *const u64) };
                let desc = unsafe { *((meta + 8) as *const u64) };
                let rel = unsafe { *((desc + 8) as *const u32) } as i32 as i64;
                let name_addr = (desc + 8).wrapping_add(rel as u64);
                let mut name = String::new();
                for i in 0..40u64 {
                    let b = unsafe { *((name_addr + i) as *const u8) };
                    if b == 0 { break; }
                    name.push(b as char);
                }
                let vmeta = unsafe { *((t + 8) as *const u64) };
                let vdesc = unsafe { *((vmeta + 8) as *const u64) };
                let vrel = unsafe { *((vdesc + 8) as *const u32) } as i32 as i64;
                let vname_addr = (vdesc + 8).wrapping_add(vrel as u64);
                let mut vname = String::new();
                if (0x6a0000000..0x6b0000000).contains(&vname_addr) {
                    for i in 0..40u64 {
                        let b = unsafe { *((vname_addr + i) as *const u8) };
                        if b == 0 { break; }
                        vname.push(b as char);
                    }
                }
                let upd = unsafe { *((t + 0x10) as *const u64) };
                eprintln!("phase: type{idx} t={t:#x} meta={meta:#x} name={name} vmeta={vmeta:#x} vname={vname} upd={upd:#x}");
            }
            for sg in [0xf10102e40u64, 0xf10103840, 0xf10108ec0] {
                let w: Vec<String> = (0..8).map(|i| format!("{:#x}", unsafe { *((sg + i * 8) as *const u64) })).collect();
                eprintln!("phase: subgraph@{sg:#x} {}", w.join(" "));
            }
            let data_meta = unsafe { *(0x6a0919100u64 as *const u64) };
            if data_meta != 0 {
                let w: Vec<String> = (0..20).map(|i| format!("{:#x}", unsafe { *((data_meta + i * 8) as *const u64) })).collect();
                eprintln!("phase: Data meta={data_meta:#x} {}", w.join(" "));
                let wit = unsafe { *((data_meta - 8) as *const u64) };
                eprintln!("phase: Data wit={wit:#x} size={:#x} stride={:#x} flags={:#x}", unsafe { *((wit + 0x40) as *const u64) }, unsafe { *((wit + 0x48) as *const u64) }, unsafe { *((wit + 0x50) as *const u64) });
                let offs: Vec<String> = (0..24).map(|i| format!("{}", unsafe { *((data_meta + 16 + i * 4) as *const u32) })).collect();
                eprintln!("phase: Data field offsets {}", offs.join(" "));
            }
            let gh_meta = unsafe { *(0x6a0918f90u64 as *const u64) };
            eprintln!("phase: GraphHost meta={gh_meta:#x} data_off_global={:#x}", unsafe { *(0x6a09a8868u64 as *const u64) });
            if gh_meta != 0 {
                let w: Vec<String> = (0..40).map(|i| format!("{:#x}", unsafe { *((gh_meta + i * 8) as *const u64) })).collect();
                eprintln!("phase: GraphHost meta words {}", w.join(" "));
            }
            let table = 0x6a09a8528u64;
            let bitmap = unsafe { *((table + 0x40) as *const u64) };
            let seeds = unsafe { *((table + 0x50) as *const u64) };
            eprintln!("phase: table={table:#x} bitmap={bitmap:#x} bitmap0={:#x} seeds={seeds:#x} seeds0={:#x}", unsafe { *(bitmap as *const u64) }, unsafe { *(seeds as *const u64) });
            eprintln!("phase: table used={} cursor={} bmpcnt={:#x} sdscnt={:#x}", unsafe { *((table + 0x1c) as *const u32) }, unsafe { *((table + 0x24) as *const u32) }, unsafe { *((table + 0x48) as *const u64) }, unsafe { *((table + 0x58) as *const u64) });
            if std::env::var_os("WATCH_BITMAP").is_some() {
                BITMAP_WATCH_ADDR.store(bitmap, std::sync::atomic::Ordering::Relaxed);
                BITMAP_WATCH_PAGE.store(bitmap & !0xfff, std::sync::atomic::Ordering::Relaxed);
                unsafe {
                    core::arch::asm!(
                        "svc #0",
                        in("x8") 226u64,
                        in("x0") bitmap & !0xfff,
                        in("x1") 0x1000u64,
                        in("x2") 1u64,
                        lateout("x0") _,
                    );
                }
                eprintln!("phase: bitmap page write-watched");
            }
            for page in [0xf10100000u64, 0xf10102000, 0xf10108000] {
                let rc: u64;
                unsafe {
                    core::arch::asm!(
                        "svc #0",
                        in("x8") 226u64,
                        in("x0") page,
                        in("x1") 0x1000u64,
                        in("x2") 1u64,
                        lateout("x0") rc,
                    );
                }
                eprintln!("phase: inv mprotect {page:#x} rc={rc:#x}");
            }
            eprintln!("phase: inv pages write-watched graph180={:#x} graph178={:#x} sg68={:#x} sg20={:#x} st10={:#x}", unsafe { *(0xf10100df0u64 as *const u64) }, unsafe { *(0xf10100de8u64 as *const u64) }, unsafe { *(0xf10108f28u64 as *const u64) }, unsafe { *(0xf10108ee0u64 as *const u64) }, unsafe { *(0xf10100520u64 as *const u64) });
            eprintln!("phase: bitmap selftest store");
            unsafe { *(0xf10102f60u64 as *mut u64) = 0x3f };
            eprintln!("phase: bitmap selftest done bmp0={:#x}", unsafe { *(0xf10102f60u64 as *const u64) });
            // Watch the DynamicViewContainer.Value VWT size
            // field: metadata at 0xf1011a828 in the watch2
            // run (deterministic layout); VWT ptr at meta-8.
            let meta = 0xf1011a828u64;
            let kind = unsafe { *(meta as *const u64) };
            eprintln!("phase: value meta kind={kind:#x}");
            let wit = if kind == 0x200 { unsafe { *((meta - 8) as *const u64) } } else { 0 };
            if wit != 0 {
                eprintln!("phase: value meta wit={wit:#x} size={:#x}", unsafe { *((wit + 0x40) as *const u64) });
            }
            if (0xf00000000..0xf20000000).contains(&wit) {
                VWT_WATCH_ADDR.store(wit, std::sync::atomic::Ordering::Relaxed);
                VWT_WATCH_PAGE.store(wit & !0xfff, std::sync::atomic::Ordering::Relaxed);
                unsafe {
                    core::arch::asm!(
                        "svc #0",
                        in("x8") 226u64,
                        in("x0") wit & !0xfff,
                        in("x1") 0x1000u64,
                        in("x2") 1u64,
                        lateout("x0") _,
                    );
                }
                eprintln!("phase: vwt page write-watched");
            }
        }

        if let Ok(off) = std::env::var("WATCH_ADDR") {
            let off = u64::from_str_radix(off.trim().trim_start_matches("0x"), 16).unwrap_or(0);
            let addr = if off > 0x100000000 { off } else { 0x6a0000000u64 + off };
            VWT_WATCH_ADDR.store(addr, std::sync::atomic::Ordering::Relaxed);
            VWT_WATCH_PAGE.store(addr & !0xfff, std::sync::atomic::Ordering::Relaxed);
            unsafe {
                core::arch::asm!("svc #0", in("x8") 226u64, in("x0") addr & !0xfff, in("x1") 0x1000u64, in("x2") 1u64, lateout("x0") _);
                eprintln!("phase: watch addr {addr:#x} val={:#x}", *(addr as *const u64));
            }
        }
        if let Ok(off) = std::env::var("PATCH_BRK") {
            let off = u64::from_str_radix(off.trim_start_matches("0x"), 16).unwrap_or(0);
            let addr = 0x6a0000000u64 + off;
            unsafe {
                let page = addr & !0xfff;
                core::arch::asm!("svc #0", in("x8") 226u64, in("x0") page, in("x1") 0x1000u64, in("x2") 7u64, lateout("x0") _);
                let old = *(addr as *const u32);
                *(addr as *mut u32) = 0xd4200000;
                eprintln!("patched brk at {addr:#x} old={old:#x}");
            }
        }
        if let Ok(list) = std::env::var("PATCH_WORDS") {
            for pair in list.split(',') {
                let mut it = pair.split(':');
                let off = u64::from_str_radix(it.next().unwrap_or("0").trim().trim_start_matches("0x"), 16).unwrap_or(0);
                let word = u32::from_str_radix(it.next().unwrap_or("0").trim().trim_start_matches("0x"), 16).unwrap_or(0);
                if off == 0 || word == 0 { continue; }
                let addr = if off > 0x100000000 { off } else { 0x6a0000000u64 + off };
                unsafe {
                    let page = addr & !0xfff;
                    core::arch::asm!("svc #0", in("x8") 226u64, in("x0") page, in("x1") 0x1000u64, in("x2") 7u64, lateout("x0") _);
                    eprintln!("patched word at {addr:#x} old={:#x} new={word:#x}", *(addr as *const u32));
                    *(addr as *mut u32) = word;
                }
            }
        }
        if let Ok(list) = std::env::var("PATCH_BRKS") {
            for (i, off) in list.split(',').enumerate() {
                let off = u64::from_str_radix(off.trim().trim_start_matches("0x"), 16).unwrap_or(0);
                if off == 0 || i >= 32 { continue; }
                let addr = if off > 0x100000000 { off } else { 0x6a0000000u64 + off };
                unsafe {
                    let page = addr & !0xfff;
                    core::arch::asm!("svc #0", in("x8") 226u64, in("x0") page, in("x1") 0x1000u64, in("x2") 7u64, lateout("x0") _);
                    let old = *(addr as *const u32);
                    BRK_ORIG[i].store(old as u64, std::sync::atomic::Ordering::Relaxed);
                    BRK_ADDR[i].store(addr, std::sync::atomic::Ordering::Relaxed);
                    *(addr as *mut u32) = 0xd4200000;
                    eprintln!("patched brktrace at {addr:#x} old={old:#x}");
                }
            }
        }
        if let Ok(off) = std::env::var("DUMP_WITNESS") {
            let off = u64::from_str_radix(off.trim().trim_start_matches("0x"), 16).unwrap_or(0);
            let base = if off > 0x100000000 { off } else { 0x6a0000000u64 + off };
            for i in 0..16u64 {
                eprintln!("witness[{i}] @{:#x} = {:#x}", base + i * 8, unsafe { *((base + i * 8) as *const u64) });
            }
        }
        let tick_count: u32 = std::env::var("SWIFTUI_TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
        for i in 0..tick_count {
            eprintln!("phase: tick {i} recog isa={:#x} word8={:#x}", unsafe { *(0xf04000480u64 as *const u64) }, unsafe { *(0xf04000488u64 as *const u64) });
            if std::env::var_os("DUMP_HOSTING").is_some() {
                for base in [0xf040001a0u64, 0xf04000480] {
                    let words: Vec<String> = (0..40).map(|k| format!("{:#x}", unsafe { *((base + k * 8) as *const u64) })).collect();
                    eprintln!("hostdump {base:#x} {}", words.join(" "));
                }
            }
            session.tick(100).expect("tick");
        }
        eprintln!("phase: ticks done");
        eprintln!("post-tick dispatches={} guest_imp={} unknown={:?}", session.dispatch_count(), session.guest_imp_calls(), session.unknown_dispatches());
        let mut traps = session.trap_dispatches();
        traps.sort_by(|a, b| b.2.cmp(&a.2));
        eprintln!("post-tick trap dispatches top-30:");
        for (class, sel, count) in traps.iter().take(30) {
            eprintln!("  {count} {class} {sel}");
        }
        let stats = session.ui_stats();
        eprintln!("labels: {:?}", stats.label_texts);
        eprintln!("buttons: {}", stats.buttons);
        eprintln!("button rects: {:?}", session.button_rects());
        eprintln!("label rects: {:?}", session.label_rects());

        let (w, h, frame) = session.render_frame(780, 1688).expect("initial frame");
        session
            .render_png(780, 1688, "/home/hatch/workspace/swiftui-fixture-initial.png")
            .expect("initial PNG");
        let clusters = dark_clusters(w, h, &frame);
        eprintln!("dark clusters (x0,y0,x1,y1,count): {clusters:?}");
        assert!(
            clusters.len() >= 3,
            "SwiftUI rows + count + button render as content clusters: {clusters:?}"
        );
        let total_dark: usize = clusters.iter().map(|c| c.4).sum();
        assert!(total_dark > 200, "rendered text pixels present: {total_dark}");

        // The Increment button is the lowest content cluster.
        let button = clusters.last().expect("button cluster");
        let cx = (button.0 + button.2) as f32 / 2.0 * (390.0 / w as f32);
        let cy = (button.1 + button.3) as f32 / 2.0 * (844.0 / h as f32);
        let cx = std::env::var("TAP_X").ok().and_then(|v| v.parse().ok()).unwrap_or(cx);
        let cy = std::env::var("TAP_Y").ok().and_then(|v| v.parse().ok()).unwrap_or(cy);
        eprintln!("cgmeta pre-tap {:#x} {:#x} {:#x} {:#x}", unsafe { *(0x800010970u64 as *const u64) }, unsafe { *(0x800010978u64 as *const u64) }, unsafe { *(0x800010980u64 as *const u64) }, unsafe { *(0x800010990u64 as *const u64) });
        eprintln!("tapping button cluster at window ({cx}, {cy})");
        let before = session.dispatch_count();
        if std::env::var_os("TAP_SCAN").is_some() {
            for ty in [435.0f32, 449.0, 463.0, 477.0, 491.0, 505.0, 519.0, 533.0, 421.0, 407.0] {
                for tx in [195.0f32, 169.0, 221.0, 143.0, 247.0] {
                    tap(&mut session, tx, ty);
                    session.tick(100).expect("tick after tap");
                    eprintln!("tapscan ({tx},{ty}) presses={} dispatches={}", session.guest_presses(), session.dispatch_count());
                }
            }
        } else {
            tap(&mut session, cx, cy);
        }
        for _ in 0..4 {
            session.tick(100).expect("tick after tap");
        }
        let (w2, h2, frame2) = session.render_frame(780, 1688).expect("tapped frame");
        session
            .render_png(780, 1688, "/home/hatch/workspace/swiftui-fixture-tapped.png")
            .expect("tapped PNG");
        let changed = frame
            .iter()
            .zip(frame2.iter())
            .filter(|(a, b)| a != b)
            .count();
        eprintln!(
            "after tap: dispatches {} -> {}, guest presses {}, changed bytes {}",
            before,
            session.dispatch_count(),
            session.guest_presses(),
            changed
        );
        eprintln!("labels after tap: {:?}", session.ui_stats().label_texts);
        assert!(
            changed > 50,
            "Count text changes after Increment tap (changed bytes {changed})"
        );
        assert!(
            session.unknown_dispatches().is_empty(),
            "0 unknown dispatches after tap: {:?}",
            session.unknown_dispatches()
        );
        eprintln!(
            "SwiftUI execution proof: {} dispatches, {} guest IMP calls",
            session.dispatch_count(),
            session.guest_imp_calls()
        );
    }
}

fn tap(session: &mut android_bridge::hle_dispatch::RealAppSession, x: f32, y: f32) {
    use android_bridge::touch::TouchPhase;
    session.touch_window(TouchPhase::Down, x, y).expect("touch down");
    session.touch_window(TouchPhase::Up, x, y).expect("touch up");
}

/// Group dark (text-like) pixels into row clusters:
/// (x0, y0, x1, y1, dark_count) per cluster, top to bottom.
fn dark_clusters(w: u32, h: u32, rgba: &[u8]) -> Vec<(u32, u32, u32, u32, usize)> {
    let dark = |x: u32, y: u32| -> bool {
        let i = ((y * w + x) * 4) as usize;
        rgba[i] < 100 && rgba[i + 1] < 100 && rgba[i + 2] < 100
    };
    let mut clusters: Vec<(u32, u32, u32, u32, usize)> = Vec::new();
    let mut y = 0;
    while y < h {
        let mut row_dark = 0usize;
        for x in 0..w {
            if dark(x, y) {
                row_dark += 1;
            }
        }
        if row_dark < 3 {
            y += 1;
            continue;
        }
        let y0 = y;
        let (mut x0, mut x1, mut count) = (w, 0u32, 0usize);
        while y < h {
            let mut rd = 0usize;
            for x in 0..w {
                if dark(x, y) {
                    rd += 1;
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                }
            }
            if rd < 3 {
                break;
            }
            count += rd;
            y += 1;
        }
        clusters.push((x0, y0, x1, y - 1, count));
    }
    clusters
}
