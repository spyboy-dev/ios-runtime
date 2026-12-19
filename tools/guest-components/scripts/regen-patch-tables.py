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
    whose base register may hold a tagged enum box. Two scans union:
    a linear per-function scan (base is the source of a tag extract
    -- lsr/ubfx #60..#63, and/ands against the top tag bits or bit 0,
    tbz/tbnz #62/#63 -- earlier in the same function, before that
    register is redefined; a register loaded from the [x19,#0x110]
    frame slot counts as tagged, the ViewUpdater box slot from the
    v0.170.0 fault, and a callee-saved tagged register restored from
    the stack stays tagged), which covers dereferences on paths
    where the extract sat in a caller or a sibling arm; and a CFG
    may-analysis over basic blocks with decoded jump-table edges,
    mov propagation, and caller-saved clobber at calls, which covers
    switch arms the linear scan loses when one arm redefines the box
    register before the later arms dereference it (the v0.177.0
    fault at SwiftUI+0x4babac, `ldrb w8,[x22,#0x20]` in
    DisplayList.ViewUpdater.Platform._makeItem, whose kind switch
    redefines x22 in an earlier arm). Scratch is the load's own
    destination register unless that is also the index register;
    stores and SIMD loads use x16 (x17 when x16 looks live).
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


def branch_target(base, i, w):
    addr = base + i * 4
    if (w & 0x7C000000) == 0x14000000:  # b/bl
        imm = w & 0x03FFFFFF
        if imm & 0x02000000:
            imm -= 0x04000000
        return addr + imm * 4
    if (w & 0xFF000010) == 0x54000000:  # b.cond
        imm = (w >> 5) & 0x7FFFF
        if imm & 0x40000:
            imm -= 0x80000
        return addr + imm * 4
    if (w & 0x7E000000) in (0x34000000, 0x36000000):  # cbz/tbz family
        imm = (w >> 5) & 0x3FFF
        if imm & 0x2000:
            imm -= 0x4000
        return addr + imm * 4
    return None


def cfg_sweep(ws, base, starts, data):
    """May-tagged dataflow over basic blocks. Jump-table edges are
    decoded from the adr/ldrsw/add/br pattern (and ldrb/ldrh scaled
    variants); other indirect branches get no successors."""
    n = len(ws)
    start_set = set(starts)

    def successors(i):
        w = ws[i]
        if (w & 0xFC000000) == 0x94000000:  # bl
            return [i + 1] if i + 1 < n else []
        if (w & 0x7C000000) == 0x14000000:  # b
            t = branch_target(base, i, w)
            return [(t - base) // 4] if t is not None \
                and base <= t < base + n * 4 else []
        if w >> 24 == 0xD6:  # br/blr/ret
            return [i + 1] if ((w >> 21) & 7) == 1 and i + 1 < n else []
        t = branch_target(base, i, w)
        if t is not None:
            out = [i + 1] if i + 1 < n else []
            if base <= t < base + n * 4:
                out.append((t - base) // 4)
            return out
        return [i + 1] if i + 1 < n else []

    succ_insn = [successors(i) for i in range(n)]
    leaders = {0}
    for i in range(n):
        if base + i * 4 in start_set:
            leaders.add(i)
        for s in succ_insn[i]:
            if s != i + 1:
                leaders.add(s)
        if branch_target(base, i, ws[i]) is not None or ws[i] >> 24 == 0xD6:
            if i + 1 < n:
                leaders.add(i + 1)
    leaders = sorted(leaders)
    blocks = []
    block_of = [0] * n
    for bi, st in enumerate(leaders):
        en = leaders[bi + 1] if bi + 1 < len(leaders) else n
        blocks.append((st, en))
        for i in range(st, en):
            block_of[i] = bi
    succ = [set() for _ in blocks]
    pred = [set() for _ in blocks]
    for bi, (st, en) in enumerate(blocks):
        for s in succ_insn[en - 1]:
            succ[bi].add(block_of[s])
            pred[block_of[s]].add(bi)

    def jump_table_targets(bi):
        st, en = blocks[bi]
        br_reg = (ws[en - 1] >> 5) & 31
        regs = {}
        for i in range(max(0, en - 16), en - 1):
            w = ws[i]
            addr = base + i * 4
            if (w & 0x9F000000) == 0x10000000:  # adr
                imm = ((w >> 5) & 0x7FFFF) << 2 | (w >> 29) & 3
                if imm & 0x100000:
                    imm -= 0x200000
                regs[w & 31] = addr + imm
            elif (w & 0x9F000000) == 0x90000000:  # adrp
                imm = ((w >> 5) & 0x7FFFF) << 2 | (w >> 29) & 3
                if imm & 0x100000:
                    imm -= 0x200000
                regs[w & 31] = (addr & ~0xFFF) + (imm << 12)
            elif (w & 0xFF800000) == 0x91000000:  # add imm
                rn = (w >> 5) & 31
                if rn in regs:
                    regs[w & 31] = regs[rn] + ((w >> 10) & 0xFFF)
        for i in range(max(0, en - 16), en - 1):
            w = ws[i]
            is_ldrsw = (w & 0xFFE0FC00) == 0xB8A07800
            is_ldrb = (w & 0xFFE0FC00) == 0x38607800
            is_ldrh = (w & 0xFFE0FC00) == 0x78607800
            if not (is_ldrsw or is_ldrb or is_ldrh):
                continue
            rn = (w >> 5) & 31
            if rn not in regs:
                continue
            adr_base = None
            for j in range(i, en - 1):
                wj = ws[j]
                if (wj & 0xFFE0FC00) == 0x8B000000 and (wj & 31) == br_reg:
                    for r in ((wj >> 5) & 31, (wj >> 16) & 31):
                        if r in regs:
                            adr_base = regs[r]
            if adr_base is None:
                continue
            targets = []
            for k in range(64):
                if is_ldrsw:
                    off = struct.unpack_from("<i", data, regs[rn] + k * 4)[0]
                    scale = 1
                elif is_ldrh:
                    off = struct.unpack_from("<H", data, regs[rn] + k * 2)[0]
                    scale = 2
                else:
                    off = data[regs[rn] + k]
                    scale = 4
                t = adr_base + off * scale
                if base <= t < base + n * 4 and (t - base) % 4 == 0:
                    targets.append((t - base) // 4)
                else:
                    break
            return targets
        return []

    for bi, (st, en) in enumerate(blocks):
        w = ws[en - 1]
        if w >> 24 == 0xD6 and ((w >> 21) & 7) == 0:  # br reg
            for t in jump_table_targets(bi):
                succ[bi].add(block_of[t])
                pred[block_of[t]].add(bi)

    def transfer(bi, tagged):
        tagged = set(tagged)
        sites = []
        st, en = blocks[bi]
        for i in range(st, en):
            w = ws[i]
            if is_ls(w):
                b = (w >> 5) & 31
                if b in tagged and b != 31 and not ls_writeback(w):
                    sites.append((base + i * 4, w))
            src = tag_extract_src(w)
            dests = dest_regs(w)
            stack_restore = is_ls(w) and ls_is_load(w) \
                and ((w >> 5) & 31) == 31
            mov_src = (w >> 16) & 31 if (w & 0xFFE0FC00) == 0xAA0003E0 \
                else None
            for d in dests:
                if stack_restore and 19 <= d <= 28:
                    continue
                tagged.discard(d)
            if mov_src is not None and mov_src in tagged and dests:
                tagged.add(dests[0])
            if src is not None and src not in dests and src != 31:
                tagged.add(src)
            if (w & 0xFFFFFC00) == 0xF9408800:  # ldr xRt, [x19, #0x110]
                tagged.add(w & 31)
            if (w & 0xFC000000) == 0x94000000 or \
                    (w >> 24 == 0xD6 and ((w >> 21) & 7) == 1):
                tagged = {r for r in tagged if 19 <= r <= 28}
        return tagged, sites

    in_state = [set() for _ in blocks]
    out_state = [set() for _ in blocks]
    work = list(range(len(blocks)))
    in_work = set(work)
    while work:
        bi = work.pop()
        in_work.discard(bi)
        new_in = set()
        for p in pred[bi]:
            new_in |= out_state[p]
        in_state[bi] = new_in
        new_out, _ = transfer(bi, in_state[bi])
        if new_out != out_state[bi]:
            out_state[bi] = new_out
            for s in succ[bi]:
                if s not in in_work:
                    work.append(s)
                    in_work.add(s)
    sites = []
    for bi in range(len(blocks)):
        sites += transfer(bi, in_state[bi])[1]
    return sites


def reg_read(w, reg):
    # Conservative: reg appears in Rn/Rm/Rt fields of a non-branch insn.
    if (w & 0x7C000000) == 0x14000000:
        return False
    return reg in ((w >> 5) & 31, (w >> 16) & 31, w & 31)


def scratch_for(ws, base, addr, w):
    # Register-offset forms read an index register; the cave masks
    # the base into scratch before replaying, so scratch must not
    # be the index (or, for stores, the stored register).
    index = (w >> 16) & 31 if is_single_other(w) and (w >> 21) & 1 else None
    if ls_is_load(w) and not is_simd_ls(w) and (w & 31) != 31 \
            and (w & 31) != index:
        return w & 31
    idx = (addr - base) // 4
    for cand in (16, 17):
        if cand == index or (not ls_is_load(w) and cand == (w & 31)):
            continue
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


def find_unique_any(ws, base, words, label):
    # Same site, register allocation differs between compiler
    # versions (box x4 tag2: ldp x0, x26/x25, [x4, #16]).
    hits = [base + i * 4 for i, w in enumerate(ws) if w in words]
    if len(hits) != 1:
        sys.exit(f"{label}: expected 1 hit for "
                 f"{[hex(w) for w in words]}, got "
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
              find_unique_any(ws, base, (0xA9416880, 0xA9416480), "box x4 tag2")]
    # x23 second-box loads inside the x8 helper function.
    fn_start = max(s for s in starts if s <= box_x8[0])
    fn_end = min([s for s in starts if s > box_x8[0]] + [base + len(ws) * 4])
    # ldp rt, rt2, [x23, #16]; rt/rt2 allocation differs between
    # compiler versions (second site was x8/x9, now x7/x8).
    box_x23 = [base + i * 4 for i, w in enumerate(ws)
               if (w & 0xFFFF83E0) == 0xA94102E0
               and fn_start <= base + i * 4 < fn_end]
    if len(box_x23) != 2:
        sys.exit(f"box x23: expected 2 sites, got {[hex(x) for x in box_x23]}")
    # Canonicalize x21 extract sites: lsr x9, x21, #60 is unique; the
    # lsr x8, x21, #60 in the same function is the second. The
    # extract word is no longer unique (a second kind switch uses
    # x21 too); the canonicalize pair is the one whose second
    # extract follows within 0x1000 (0xac4 apart in the previous
    # image, 0xab8 in this one).
    a_hits = [base + i * 4 for i, w in enumerate(ws) if w == 0xD37CFEA9]
    b_hits = [base + i * 4 for i, w in enumerate(ws) if w == 0xD37CFEA8]
    pairs = []
    for a in a_hits:
        after = [b for b in b_hits if b > a]
        if after and after[0] - a < 0x1000:
            pairs.append((a, after[0]))
    if len(pairs) != 1:
        sys.exit(f"x21 extract pair: expected 1, got "
                 f"{[(hex(a), hex(b)) for a, b in pairs]}")
    x21_a, x21_b = pairs[0][0], [pairs[0][1]]

    for label, sites in (("box_deref", box_x8),
                         ("box_deref_x4x23", box_x4 + box_x23),
                         ("box_deref_x21", [x21_a, x21_b[0]])):
        print(f"{label} sites:")
        for site in sites:
            cave = alloc_cave(4)
            print(f"    ({site:#x}, {word_at(site):#010x}, {cave:#x}),")

    sites = sorted(set(sweep(ws, base, starts))
                   | set(cfg_sweep(ws, base, starts, data)))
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
