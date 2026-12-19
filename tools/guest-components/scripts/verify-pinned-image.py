#!/usr/bin/env python3
"""Fail the APK build when the staged guest-components image is not the
pinned known-good image, or when any guarded SwiftUI/libswiftCore patch
site in hle_dispatch.rs does not match the staged binaries.

The v0.172.0 tester crash (SwiftUI+0x48aff4, tagged x21) was not a new
tagged-box site: Build APK staged the latest guest-components artifact
unpinned, the rebuilt SwiftUI image (stamp ed01e089) matched 0/388
tagged-box patch sites, and every guarded patch silently refused.
The patch tables were regenerated for that image
(regen-patch-tables.py) and the pin moved to it; pinning the artifact
plus this check makes that class of drift a build failure instead of
a device crash.

Usage: verify-pinned-image.py <guest-image-dir> <expected-stamp> [hle_dispatch.rs]
"""
import hashlib
import os
import re
import struct
import sys

def image_stamp(root):
    files = []
    for dirpath, _dirnames, filenames in os.walk(root):
        for name in filenames:
            files.append(os.path.relpath(os.path.join(dirpath, name), root))
    files.sort()
    digest = hashlib.sha256()
    for rel in files:
        digest.update(rel.encode("utf-8"))
        with open(os.path.join(root, rel), "rb") as fh:
            digest.update(fh.read())
    return len(files), digest.hexdigest()


def word(data, off):
    if off + 4 > len(data):
        return None
    return struct.unpack_from("<I", data, off)[0]


def fn_segment(src, name):
    start = src.index("fn " + name)
    nxt = src.find("\nfn ", start + 1)
    return src[start:nxt if nxt != -1 else len(src)]


def hexint(text):
    return int(text.replace("_", ""), 16)


def check_sites(label, data, sites, cave_words, cave_word):
    """sites: [(site, site_word, cave)]; cave must hold cave_words copies
    of cave_word. Returns (checked, [mismatch descriptions])."""
    bad = []
    for site, site_word, cave in sites:
        if word(data, site) != site_word:
            bad.append(
                f"{label} site {site:#x}: word {word(data, site)!r} != {site_word:#x}"
            )
        for i in range(cave_words):
            if word(data, cave + i * 4) != cave_word:
                bad.append(f"{label} cave {cave + i * 4:#x} is not padding")
                break
    return len(sites), bad


def tuple_sites(segment):
    return [
        (hexint(a), hexint(b), hexint(c))
        for a, b, c in re.findall(
            r"\((0x[0-9a-f_]+),\s*(0x[0-9a-f_]+),\s*(0x[0-9a-f_]+)[,)]", segment
        )
    ]


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    root, expected_stamp = sys.argv[1], sys.argv[2]
    dispatch = sys.argv[3] if len(sys.argv) > 3 else (
        "crates/android-bridge/src/hle_dispatch.rs"
    )
    failures = []

    count, stamp = image_stamp(root)
    print(f"guest-components image: {count} files, stamp {stamp}")
    if stamp != expected_stamp:
        failures.append(
            f"stamp mismatch: staged {stamp} != pinned {expected_stamp}; "
            "update the pin and regenerate the SwiftUI patch tables together"
        )

    with open(dispatch) as fh:
        src = fh.read()
    swiftui_path = os.path.join(
        root, "System/Library/Frameworks/SwiftUI.framework/SwiftUI"
    )
    core_path = os.path.join(root, "usr/lib/swift/libswiftCore.dylib")
    with open(swiftui_path, "rb") as fh:
        swiftui = fh.read()
    with open(core_path, "rb") as fh:
        swiftcore = fh.read()

    total = 0
    # Single-site word-sequence patches.
    for name in ("patch_guest_swiftui_find_partial",
                 "patch_guest_swiftui_render_assert"):
        seg = fn_segment(src, name)
        off = hexint(re.search(r"const OFF: usize = (0x[0-9a-f_]+)", seg).group(1))
        expect = [hexint(w) for w in re.findall(
            r"0x[0-9a-f_]+", re.search(r"const EXPECT: \[u32; 3\] = \[(.*?)\]", seg).group(1)
        )]
        total += 1
        for i, want in enumerate(expect):
            if word(swiftui, off + i * 4) != want:
                failures.append(f"{name} word at {off + i * 4:#x} mismatch")
    # Cave patches: (label, binary, cave word count, cave padding word).
    # SwiftUI caves live in the zero padding at the __TEXT segment
    # tail; the libswiftCore caves are zero padding after __eh_frame.
    for name, data, cave_words, cave_word in (
        ("patch_guest_swiftui_box_deref", swiftui, 4, 0),
        ("patch_guest_swiftui_box_deref_x4x23", swiftui, 4, 0),
        ("patch_guest_swiftui_box_deref_x21", swiftui, 4, 0),
        ("patch_guest_swiftui_tagged_deref_sweep", swiftui, 3, 0),
        ("patch_guest_swiftcore_small_metadata_guard", swiftcore, 7, 0),
        ("patch_guest_swiftcore_descriptor_guard", swiftcore, 19, 0),
        ("patch_guest_swiftcore_descriptor_parent_guard", swiftcore, 20, 0),
        ("patch_guest_swiftcore_descriptor_parent2_guard", swiftcore, 20, 0),
        ("patch_guest_swiftcore_accessor_call_guard", swiftcore, 20, 0),
        ("patch_guest_swiftui_null_metadata_guard", swiftui, 4, 0),
    ):
        sites = tuple_sites(fn_segment(src, name))
        checked, bad = check_sites(name, data, sites, cave_words, cave_word)
        total += checked
        print(f"{name}: {checked} sites")
        failures.extend(bad[:5])
        if len(bad) > 5:
            failures.append(f"{name}: ... and {len(bad) - 5} more mismatches")

    if failures:
        print("PINNED IMAGE VERIFICATION FAILED:", file=sys.stderr)
        for failure in failures:
            print("  " + failure, file=sys.stderr)
        sys.exit(1)
    print(f"pinned image verified: stamp matches, {total} patch sites match")


if __name__ == "__main__":
    main()
