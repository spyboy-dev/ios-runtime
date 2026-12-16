# Registry re-audit 2, 2026-12-16

Re-audit of the API registry against main `f1a1ff0` (v0.154.0),
same counting rule as re-audit 1 (`docs/reference/coverage-counting.md`:
host covered set union guest-dylib verdicts, denominators
unchanged). Baseline: re-audit 1 on 2026-12-16 at 15.8% overall
(`docs/REGISTRY-AUDIT-2026-12-16.md`), against `3c913f7` (v0.153.0).

Run (from repo root):

```
python3 tools/ipa-audit/guest-inventory.py guest-inv.tsv
NM=<llvm-nm> python3 tools/ipa-audit/swift-inventory.py \
  <guest-image>/usr/lib/swift/libswiftFoundation.dylib \
  swift-foundation.tsv Foundation
NM=<llvm-nm> python3 tools/ipa-audit/swift-inventory.py \
  tools/guest-dylib/guest-system/System/Library/Frameworks/Combine.framework/Combine \
  swift-combine.tsv Combine
ipa-audit --registry --guest-inventory guest-inv.tsv \
  --swift-inventory swift-inv.tsv
```

Swift parse counts are identical to re-audit 1 (Foundation
9,146/9,601 symbols, Combine 7,856/9,276). Guest inventory:
150 classes, 2,581 rows (2,057 real, 379 storage-only, 134
internal, 11 shell).

Between `3c913f7` and `f1a1ff0` the only framework-adjacent
change is `crates/android-bridge/tests/app_gate_probe.rs`
(app gate widening, v0.154.0); no host framework code and no
guest-dylib source changed. The audit confirms the numbers did
not move.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,624 selectors beyond the SDK snapshot).

| framework | host only | guest adds | adjusted | re-audit 1 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,525 entries | **15.8%** | 15.8% |
| UIKit | 31.0% | +52 (45 sel, 7 class) | 31.2% | 31.2% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.2% | 29.2% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.5% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | 1.8% |
| Metal | 5.9% | +98 (81 sel, 17 class) | 7.1% | 7.1% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.8%**, unchanged vs re-audit 1 (+0.0 points).
Every framework line is unchanged to the entry. Host-only
15.1%, guest adds +1,525 entries.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0%. Two reasons, both structural:

1. The SwiftUI tap gate (`97315c6` on `verify/swiftui-exec`,
   qemu-aarch64 fixture tap Count 0 to 1) is not on main. This
   audit ran against `f1a1ff0`; the branch's host changes
   (run-loop observer firing in `guest_libsystem.rs`,
   `find_partial` equality repair in `hle_dispatch.rs`) are not
   in this tree, so the host covered set cannot include them.
2. Even on that branch, the counting rule credits SwiftUI only
   through inventory inputs, and none exist: `guest-inventory.py`
   parses six guest sources, none of them SwiftUI, and the Swift
   inventory inputs are the Foundation and Combine dylibs. Tap
   proof is fixture behavior evidence, not registry entries; no
   (owner, selector) or Swift type entries map from it under the
   existing tooling.

Crediting the tap proof needs a rule or tooling change (a SwiftUI
inventory input, or a fixture-frame credit rule), made explicitly
in a later audit, not silently here. When `verify/swiftui-exec`
folds to main, re-run this audit; SwiftUI moves only if that
change lands with it.

One tooling fix rode along: the `guest-inventory.py` docstring
now lists `GuestMetal.m` (added to SOURCES in re-audit 1, missing
from the docstring). No behavior change.
