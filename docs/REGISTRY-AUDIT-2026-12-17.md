# Registry re-audit 3, 2026-12-17

Re-audit of the API registry against main `395e098` (v0.155.0),
same counting rule as re-audits 1 and 2
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged). Baseline:
re-audit 2 on 2026-12-16 at 15.8% overall
(`docs/REGISTRY-AUDIT-2026-12-16-2.md` on the unmerged
`verify/registry-reaudit2` branch), against `f1a1ff0` (v0.154.0).
This re-audit supersedes re-audit 2, which never merged; its
Verify CI failure was an `audio_drift_probe` SIGSEGV under qemu
on the v154 base, unrelated to its docs-only diff.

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

Swift Foundation parse counts are identical to re-audits 1 and 2
(9,146/9,601 symbols, 440 types, 3,082 members). The guest
Combine binary changed in the v155 range (resilient guest
Combine build, `89bd37b`): 9,688/11,478 symbols parsed, 235
types, 700 members, up from 7,856/9,276. The extra symbols match
no additional registry entries; Combine guest adds are unchanged
to the entry.

Guest inventory: 150 classes, 2,581 rows (2,063 real, 373
storage-only, 134 internal, 11 shell). Against re-audit 2
(2,057 real, 379 storage-only), six GuestUIKit IMPs flipped
storage-only to real (`UIResponder touchesBegan/Cancelled/
Ended/Moved:withEvent:`, `UIView setNeedsLayout`, `UIWindow
windowScene`) from the responder-chain and clamped-frame guest
UIKit work in the v155 range. All six were already host-covered,
so UIKit guest adds are unchanged.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,626 selectors beyond the SDK snapshot, +2 selectors vs
re-audit 2).

| framework | host only | guest adds | adjusted | re-audit 2 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,525 entries | **15.9%** | 15.8% |
| UIKit | 31.1% | +52 (45 sel, 7 class) | 31.3% | 31.2% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.3% | 29.2% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.5% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | 1.8% |
| Metal | 5.9% | +98 (81 sel, 17 class) | 7.1% | 7.1% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.9%**, +0.1 point vs re-audit 2. The movement is
host-side: UIKit host-only 31.0% to 31.1% (gesture-recognizer
host routing in the v155 range), guest adds unchanged at
+1,525 entries to the entry in every framework.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0% under the counting rule, even though the
SwiftUI tap gate (`97315c6`, fixture tap Count 0 to 1 under
qemu) is on main now, merged in the v155 range (`9be1e62`). The
rule credits SwiftUI only through inventory inputs, and none
exist: `guest-inventory.py` parses six guest sources, none of
them SwiftUI, and the Swift inventory inputs are the Foundation
and Combine dylibs. Tap proof is fixture behavior evidence, not
registry entries; no (owner, selector) or Swift type entries map
from it under the existing tooling.

Crediting the tap proof needs a rule or tooling change (a SwiftUI
inventory input, or a fixture-frame credit rule), made explicitly
in a later audit, not silently here.

One tooling fix rode along: the `guest-inventory.py` docstring
now lists `GuestMetal.m` (added to SOURCES in re-audit 1, missing
from the docstring). No behavior change.
