#!/usr/bin/env python3
"""Apply guest backports onto the pinned OpenSwiftUI 0.20.0 clone.

0.20.0 is the newest tag on swift-tools 6.2 (0.21.0+ need tools 6.3,
which no released toolchain on the macos-26 runner provides), so
upstream fixes that land after it reach the guest build as backports
instead of a pin bump. Each backport is vendored under
backports/<name>/ with its upstream commit and license in the file
headers, and applied here before scripts/rename-openswiftui.py runs,
so vendored files keep upstream module names.

Backports:
- openswiftui-0.20-longpress: LongPressGesture,
  View.onLongPressGesture, SpatialLongPressGesture,
  DelayedLongPressGesture (upstream d940c196, #1308, MIT). Every
  dependency already exists in the 0.20.0 tree as package API
  (PrimitiveGesture/PubliclyPrimitiveGesture, EventListener,
  TappableEvent/TappableSpatialEvent, DurationGesture,
  DistanceGesture, Map2Gesture ended/enabled/gated, EventFilter,
  GestureCallbacks, CancellableGesture, GestureCategory.longPress)
  except PrimitiveButtonGesture/ButtonPressingAction, whose only use
  sits behind GestureContainerFeature, hardcoded off at 0.20.0; that
  dead branch is dropped in the vendored copy. The commit's two tvOS
  availability macros (OpenSwiftUI_tvOS_v2_0, OpenSwiftUI_tvOS_v6_0)
  are inserted into Package.swift below.

Usage: apply-openswiftui-backports.py <OpenSwiftUI clone dir>
"""
import os
import shutil
import sys

root = sys.argv[1]
gc_dir = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# 1. LongPressGesture backport files into the OpenSwiftUI target.
backport = os.path.join(gc_dir, "backports", "openswiftui-0.20-longpress")
dest_dir = os.path.join(root, "Sources", "OpenSwiftUI", "Event", "Gesture")
if not os.path.isdir(dest_dir):
    print(f"FAIL: gesture dir not found: {dest_dir}")
    sys.exit(1)
for name in ("LongPressGesture.swift",
             "PressableGestureCallbacks.swift",
             "SpatialLongPressGesture.swift"):
    src = os.path.join(backport, name)
    dst = os.path.join(dest_dir, name)
    if os.path.exists(dst):
        if open(dst, "rb").read() == open(src, "rb").read():
            print(f"backport: {name} already applied, skipping")
            continue
        # 0.20.0 has none of these; a different file here means the
        # pin moved and the backport must be re-audited, not kept.
        print(f"FAIL: {dst} exists with different content; re-audit")
        sys.exit(1)
    shutil.copyfile(src, dst)
    print(f"backport: {name} -> Sources/OpenSwiftUI/Event/Gesture/")

# 2. tvOS availability macros from the same upstream commit, inserted
# after the anchors upstream used. Idempotent; fails loudly if the
# 0.20.0 manifest anchors move.
manifest_path = os.path.join(root, "Package.swift")
manifest = open(manifest_path).read()
insertions = (
    ('.enableExperimentalFeature("AvailabilityMacro=OpenSwiftUI_macOS_v2_0:',
     '            .enableExperimentalFeature("AvailabilityMacro=OpenSwiftUI_tvOS_v2_0:'
     '\\(ignoreAvailability ? minimumVersion : "tvOS 14.0")"),\n'),
    ('.enableExperimentalFeature("AvailabilityMacro=OpenSwiftUI_v6_0:',
     '            .enableExperimentalFeature("AvailabilityMacro=OpenSwiftUI_tvOS_v6_0:'
     '\\(ignoreAvailability ? minimumVersion : "tvOS 18.0")"),\n'),
)
for anchor, line in insertions:
    macro = line.split("AvailabilityMacro=")[1].split(":")[0]
    if f"AvailabilityMacro={macro}:" in manifest:
        print(f"backport: {macro} already defined, skipping")
        continue
    idx = manifest.find(anchor)
    if idx == -1:
        print(f"FAIL: anchor not found in Package.swift: {anchor}")
        sys.exit(1)
    end = manifest.find("\n", idx) + 1
    manifest = manifest[:end] + line + manifest[end:]
    print(f"backport: {macro} macro inserted into Package.swift")
open(manifest_path, "w").write(manifest)
print("backports applied")
