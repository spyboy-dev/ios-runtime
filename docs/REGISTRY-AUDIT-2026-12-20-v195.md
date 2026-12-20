# Registry re-audit, 2026-12-20 (v0.195.0)

Re-audit of the API registry against `62ce4c7` (v0.195.0),
same counting rule as the earlier re-audits
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged). Baseline is the
v0.177.0 audit at 33.7% host / 34.2% guest-adjusted. This run
covers the widening and guest slices folded between v0.177.0
and v0.195.0.

Run (from repo root):

```
python3 tools/ipa-audit/guest-inventory.py guest-inv.tsv
NM=<llvm-nm> python3 tools/ipa-audit/swift-inventory.py \
  <guest-image>/usr/lib/swift/libswiftFoundation.dylib \
  swift-foundation.tsv Foundation
NM=<llvm-nm> python3 tools/ipa-audit/swift-inventory.py \
  tools/guest-dylib/guest-system/System/Library/Frameworks/Combine.framework/Combine \
  swift-combine.tsv Combine
head -1 swift-foundation.tsv > swift-inv.tsv
tail -n +2 swift-foundation.tsv >> swift-inv.tsv
tail -n +2 swift-combine.tsv >> swift-inv.tsv
ipa-audit --registry --guest-inventory guest-inv.tsv \
  --swift-inventory swift-inv.tsv
```

Guest inventory: 173 classes, 2,886 rows (2,284 real, 434
storage-only, 156 internal, 12 shell). Swift parse counts are
unchanged: Foundation 9,146/9,601 symbols, 440 types, 3,082
members; Combine 9,688/11,478 symbols, 235 types, 700 members.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 68 classes and
20,754 selectors beyond the SDK snapshot, +2 selectors vs
v0.177.0).

| framework | host only | guest adds | adjusted | v0.177.0 adjusted |
|---|---|---|---|---|
| overall | 34.4% | +1,156 entries | **35.0%** | 34.2% |
| UIKit | 44.1% | +46 (37 sel, 9 class) | 44.3% | 43.8% |
| Foundation | 45.0% | +864 (74 type, 790 fn) | 49.3% | 49.2% |
| QuartzCore | 41.8% | +56 (34 sel, 22 class) | 45.2% | 45.2% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 48.7% | +11 (5 sel, 6 class) | 48.8% | 47.7% |
| AVFAudio | 27.6% | +5 (4 sel, 1 class) | 27.8% | 26.8% |
| Metal | 22.0% | +56 (36 sel, 20 class) | 22.6% | 22.2% |
| WebKit | 36.0% | +15 (7 sel, 8 class) | 36.3% | 34.9% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall host coverage is **34.4%**, +0.7 points vs v0.177.0.
Guest-adjusted coverage is **35.0%**, +0.8 points. 83 framework
lines moved host-side; the largest gains are
LocalAuthenticationEmbeddedUI (0.0% to 100.0%),
AppTrackingTransparency (16.7% to 41.7%), AppClip (40.0% to
60.0%), FileProvider (14.3% to 33.9%), and ThreadNetwork
(15.2% to 33.3%). Guest adds grew from 1,128 to 1,156 entries,
all of it in UIKit (+23) and WebKit (+5).

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0% under the counting rule: no SwiftUI inventory
input exists, and the rule credits SwiftUI only once a fixture
renders a frame through counted surface. Crediting shipped
SwiftUI behavior needs a rule or tooling change, made explicitly
in a later audit, not silently here.
