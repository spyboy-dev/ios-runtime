#!/usr/bin/env python3
"""Regenerate the guarded SwiftUI patch tables in hle_dispatch.rs for a
new guest-components SwiftUI binary.

The tables are guarded on exact instruction words, so they only match
the one pinned guest image (see verify-pinned-image.py). When the pin
moves to a rebuilt image, run this against that image's SwiftUI binary
and paste the emitted tables over the old ones, together with the pin
update in build-apk.yml:

    regen-patch-tables.py <guest-image>/System/Library/Frameworks/SwiftUI.framework/SwiftUI

What it emits:
  * find_partial / render_assert single sites, found by unique
    instruction patterns (asserted unique).
  * The IAG enum-projection helper sites (box_deref x8, x4/x23) and
    the DisplayList canonicalize x21 extract sites, found by unique
    load/extract words in the helper cluster.
  * The tagged-box dereference sweep: every load/store in __text
    whose base register is the source of a tag extract (lsr/ubfx
    #60..#63, and/ands against the top tag bits or bit 0, tbz/tbnz
    #62/#63) earlier in the same function, before that register is
    redefined. Two additions from the v0.168-v0.170 tester faults:
    a register loaded from the [x19,#0x110] frame slot counts as
    tagged (the ViewUpdater box slot), and a callee-saved tagged
    register restored from the stack stays tagged. The scan is
    linear per function on purpose: a box register stays tagged on
    paths where the extract did not execute, which is exactly where
    the dereferences fault on a no-top-byte-ignore emulator.
    Scratch is the load's own destination register; stores and SIMD
    loads use x16 (x17 when x16 looks live across the site).
  * Caves are allocated sequentially in the zero padding at the tail
    of the __TEXT segment (after the last section, inside the mapped
    segment), guarded on zero words. The old brk-sled caves overlapped
    trap entries; the padding has no branch targets and no fallthrough.

Validated against the previous pinned image (stamp b399c3da): the
sweep finds 377 of the 388 hand-grown sites plus wider coverage from
the and-bit0 / field-slot / stack-restore rules. The 11 it misses are
in the two hand-added fault functions whose tag extract sits in a
caller; the helper patches above cover the equivalent paths in the
new layout, and the sweep covers the canonicalize dereferences
(including SwiftUI+0x48aff4, the v0.172.0 crash site).
"""
import struct
import sys


def parse_macho(data):
    if struct.unpack_from("<I", data, 0)[0] != 0xFEEDFACF:
        sys.exit("not a 64-bit Mach-O")
    ncmds = struct.unpack_from("<I", data, 16)[0]
    off = 32
    sections = []
    segments = []
    func_starts = None
    for _ in range(ncmds):
        cmd, cmdsize = struct.unpack_from("<II", data, off)
        if cmd == 0x19:  # LC_SEGMENT_64
            segname = data[off + 8:off + 24].split(b"\0")[0].decode()
            vmaddr, vmsize, fileoff, filesize = struct.unpack_from(
                "<QQQQ", data, off + 24)
            segments.append((segname, vmaddr, vmsize, fileoff, filesize))
            nsects = struct.unpack_from("<I", data, off + 64)[0]
            soff = off + 72
            for _ in range(nsects):
                name = data[soff:soff + 16].split(b"\0")[0].decode()
                addr, size = struct.unpack_from("<QQ", data, soff + 32)
                offset = struct.unpack_from("<I", data, soff + 48)[0]
                sections.append((segname, name, addr, size, offset))
                soff += 80
        elif cmd == 0x26:  # LC_FUNCTION_STARTS
            dataoff, datasize = struct.unpack_from("<II", data, off + 8)
            func_starts = data[dataoff:dataoff + datasize]
        off += cmdsize
    starts = []
    addr = 0
    i = 0
    while i < len(func_starts):
        shift = 0
        val = 0
        while True:
            b = func_starts[i]
            i += 1
            val |= (b & 0x7F) << shift
            shift += 7
            if not b & 0x80:
                break
        if val == 0:
            break
        addr += val
        starts.append(addr)
    return sections, segments, starts


def is_pair(w):
    return (w & 0x3A000000) == 0x28000000


def is_single_uimm(w):
    return (w & 0x3B000000) == 0x39000000


def is_single_other(w):
    return (w & 0x3A000000) == 0x38000000


def is_ls(w):
    return is_pair(w) or is_single_uimm(w) or is_single_other(w)


def is_simd_ls(w):
    return bool(w >> 26 & 1) and is_ls(w)


def ls_is_load(w):
    if is_pair(w):
        return bool(w >> 22 & 1)
    return ((w >> 22) & 3) != 0


def ls_writeback(w):
    if is_single_uimm(w):
        return False
    if is_pair(w):
        return ((w >> 23) & 3) in (1, 3)
    if is_single_other(w):
        if w >> 21 & 1:
            return False
        return ((w >> 10) & 3) in (1, 3)
    return False


def decode_bitmask(w):
    n = (w >> 22) & 1
    immr = (w >> 16) & 0x3F
    imms = (w >> 10) & 0x3F
    x = (n << 6) | (~imms & 0x3F)
    length = x.bit_length() - 1
    if length < 1:
        return None
    levels = (1 << length) - 1
    s = imms & levels
    r = immr & levels
    esize = 1 << length
    welem = (1 << (s + 1)) - 1
    if r:
        welem = ((welem >> r) | (welem << (esize - r))) & ((1 << esize) - 1)
    mask = 0
    for i in range(0, 64, esize):
        mask |= welem << i
    return mask


def tag_extract_src(w):
    if (w & 0xFFC00000) in (0xD3400000, 0x93400000):  # ubfm/sbfm 64
        if ((w >> 16) & 0x3F) >= 60:
            return (w >> 5) & 31
    if (w & 0xFF800000) in (0x92000000, 0xF2000000):  # and/ands imm
        m = decode_bitmask(w)
        if m and m & ~0xF000000000000001 == 0:
            return (w >> 5) & 31
    if (w & 0x7E000000) == 0x36000000:  # tbz/tbnz
        bit = ((w >> 31) & 1) * 32 + ((w >> 19) & 31)
        if bit in (62, 63):
            return w & 31
    return None


def dest_regs(w):
    """GPRs written by w (approximate; missing a write only leaves a
    stale tagged mark, which is the safe side)."""
    if is_ls(w):
        if ls_is_load(w) and not is_simd_ls(w):
            regs = [w & 31]
            if is_pair(w):
                regs.append((w >> 10) & 31)
            return regs
        return []
    if (w & 0x7C000000) == 0x14000000:  # b/bl
        return [30] if w >> 31 else []
    if (w & 0xFF000010) == 0x54000000:  # b.cond
        return []
    if (w & 0x7E000000) in (0x34000000, 0x36000000):  # cbz/tbz
        return []
    if w >> 24 == 0xD6:  # br/blr/ret and PAC variants
        return [30] if ((w >> 21) & 7) == 1 else []
    if w >> 24 == 0xD4:  # brk/svc/hlt
        return []
    if (w & 0xFFC00000) == 0xD5000000:  # sys/msr/hint; mrs writes Rt
        return [w & 31] if (w >> 24) == 0xD5 and ((w >> 21) & 7) == 3 else []
    if (w & 0x7FE00000) == 0x7A400000:  # ccmp/ccmn
        return []
    if ((w >> 25) & 7) == 7:  # SIMD/FP class
        return []
    return [w & 31]


def sweep(ws, base, starts):
    start_set = set(starts)
    tagged = set()
    sites = []
    for idx, w in enumerate(ws):
        addr = base + idx * 4
        if addr in start_set:
            tagged = set()
        if is_ls(w):
            b = (w >> 5) & 31
            if b in tagged and b != 31 and not ls_writeback(w):
                sites.append((addr, w))
        src = tag_extract_src(w)
        dests = dest_regs(w)
        stack_restore = is_ls(w) and ls_is_load(w) and ((w >> 5) & 31) == 31
        for d in dests:
            if stack_restore and 19 <= d <= 28:
                continue
            tagged.discard(d)
        if src is not None and src not in dests and src != 31:
            tagged.add(src)
        if (w & 0xFFFFFC00) == 0xF9408800:  # ldr xRt, [x19, #0x110]
            tagged.add(w & 31)
    return sites


def reg_read(w, reg):
    # Conservative: reg appears in Rn/Rm/Rt fields of a non-branch insn.
    if (w & 0x7C000000) == 0x14000000:
        return False
    return reg in ((w >> 5) & 31, (w >> 16) & 31, w & 31)


def scratch_for(ws, base, addr, w):
    if ls_is_load(w) and not is_simd_ls(w) and (w & 31) != 31:
        return w & 31
    idx = (addr - base) // 4
    for cand in (16, 17):
        written_before = any(
            cand in dest_regs(ws[j]) for j in range(max(0, idx - 8), idx))
        read_after = False
        for j in range(idx + 1, min(len(ws), idx + 9)):
            if cand in dest_regs(ws[j]):
                break
            if reg_read(ws[j], cand):
                read_after = True
                break
        if not (written_before and read_after):
            return cand
    return 16


def find_unique(ws, base, word, label):
    hits = [base + i * 4 for i, w in enumerate(ws) if w == word]
    if len(hits) != 1:
        sys.exit(f"{label}: expected 1 hit for {word:#x}, got "
                 f"{[hex(h) for h in hits]}")
    return hits[0]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    data = open(sys.argv[1], "rb").read()
    sections, segments, starts = parse_macho(data)
    text = [s for s in sections if s[1] == "__text"][0]
    _, _, taddr, tsize, toff = text
    ws = list(struct.unpack_from("<%dI" % (tsize // 4), data, toff))
    base = taddr

    def word_at(addr):
        return struct.unpack_from("<I", data, addr)[0]

    # Cave space: zero padding at the __TEXT segment tail.
    text_seg = [s for s in segments if s[0] == "__TEXT"][0]
    _, vmaddr, vmsize, fileoff, filesize = text_seg
    seg_end = vmaddr + filesize
    last_section_end = max(
        addr + size for seg, _n, addr, size, _o in sections if seg == "__TEXT")
    cave_start = (last_section_end + 0xFFF) & ~0xFFF
    if cave_start >= seg_end:
        sys.exit("no __TEXT tail padding for caves")
    for addr in range(cave_start, seg_end, 4):
        if word_at(addr) != 0:
            sys.exit(f"cave padding not zero at {addr:#x}")
    cave_cursor = [cave_start]

    def alloc_cave(words):
        cave = cave_cursor[0]
        cave_cursor[0] += words * 4
        if cave_cursor[0] > seg_end:
            sys.exit("cave space exhausted")
        return cave

    # find_partial: unique cmp x21, x20; b.lo
    fp = None
    for i in range(len(ws) - 2):
        if ws[i] == 0xEB1402BF and ws[i + 1] == 0x54FFFE43:
            if fp is not None:
                sys.exit("find_partial pattern not unique")
            fp = base + i * 4
    if fp is None:
        sys.exit("find_partial pattern not found")
    print(f"find_partial OFF {fp:#x} EXPECT "
          f"[{word_at(fp):#010x}, {word_at(fp + 4):#010x}, "
          f"{word_at(fp + 8):#010x}]")

    # render_assert: tbnz w?, #0 -> brk, with mov w2, #152 / mov w5, #1
    # in the preceding instructions (swift_isEscapingClosureAtFileLocation
    # argument setup).
    ra = None
    for i in range(10, len(ws)):
        w = ws[i]
        if (w & 0xFFF80000) != 0x37000000:  # tbnz wRt, #0
            continue
        imm = (w >> 5) & 0x3FFF
        if imm & 0x2000:
            imm -= 0x4000
        target = base + i * 4 + imm * 4
        if not (0 <= target - base < len(ws) * 4):
            continue
        if ws[(target - base) // 4] != 0xD4200020:
            continue
        window = ws[i - 10:i]
        if 0x52801302 in window and 0x52800025 in window:
            if ra is not None:
                sys.exit("render_assert pattern not unique")
            ra = base + i * 4
    if ra is None:
        sys.exit("render_assert pattern not found")
    print(f"render_assert OFF {ra:#x} EXPECT "
          f"[{word_at(ra):#010x}, {word_at(ra + 4):#010x}, "
          f"{word_at(ra + 8):#010x}]")

    # Helper sites by unique load words.
    box_x8 = [find_unique(ws, base, 0xA9415100, "box x8 tag1"),
              find_unique(ws, base, 0xA9412900, "box x8 tag2")]
    box_x4 = [find_unique(ws, base, 0xA9416080, "box x4 tag1"),
              find_unique(ws, base, 0xA9416880, "box x4 tag2")]
    # x23 second-box loads inside the x8 helper function.
    fn_start = max(s for s in starts if s <= box_x8[0])
    fn_end = min([s for s in starts if s > box_x8[0]] + [base + len(ws) * 4])
    box_x23 = [base + i * 4 for i, w in enumerate(ws)
               if w == 0xA94126E8 and fn_start <= base + i * 4 < fn_end]
    if len(box_x23) != 2:
        sys.exit(f"box x23: expected 2 sites, got {[hex(x) for x in box_x23]}")
    # Canonicalize x21 extract sites: lsr x9, x21, #60 is unique; the
    # lsr x8, x21, #60 in the same function is the second.
    x21_a = find_unique(ws, base, 0xD37CFEA9, "x21 extract a")
    fn_start = max(s for s in starts if s <= x21_a)
    fn_end = min([s for s in starts if s > x21_a] + [base + len(ws) * 4])
    # The canonicalize function is large and split by function starts;
    # search a window after the first extract instead.
    x21_b = [base + i * 4 for i, w in enumerate(ws)
             if w == 0xD37CFEA8 and x21_a < base + i * 4 < x21_a + 0x2000]
    if len(x21_b) != 1:
        sys.exit(f"x21 extract b: expected 1 site, got {[hex(x) for x in x21_b]}")

    for label, sites in (("box_deref", box_x8),
                         ("box_deref_x4x23", box_x4 + box_x23),
                         ("box_deref_x21", [x21_a, x21_b[0]])):
        print(f"{label} sites:")
        for site in sites:
            cave = alloc_cave(4)
            print(f"    ({site:#x}, {word_at(site):#010x}, {cave:#x}),")

    sites = sweep(ws, base, starts)
    # Helper dereferences are patched in place by the helper tables;
    # a sweep entry for the same site would refuse on the branch word.
    helper_sites = set(box_x8 + box_x4 + box_x23)
    sites = [(a, w) for a, w in sites if a not in helper_sites]
    print(f"tagged_deref_sweep sites: {len(sites)}")
    for addr, w in sites:
        cave = alloc_cave(3)
        scratch = scratch_for(ws, base, addr, w)
        print(f"    ({addr:#x}, {w:#010x}, {cave:#x}, {scratch}),")
    print(f"cave space {cave_start:#x}..{cave_cursor[0]:#x} "
          f"of {seg_end:#x}", file=sys.stderr)


if __name__ == "__main__":
    main()
