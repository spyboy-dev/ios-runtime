# Registry re-audit, 2026-12-21 (v0.214.0)

Re-audit of the API registry against `4f2b2bf` (v0.214.0),
same counting rule as the earlier re-audits
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged). Baseline is the
v0.195.0 audit at 34.4% host / 35.0% guest-adjusted
(`docs/REGISTRY-AUDIT-2026-12-20-v195.md`). This run covers the
slices folded between v0.195.0 and v0.214.0, including the
SwiftUI tap phases that proved guest Count 0->1 on tester
50769298719.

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
tail -n +2 tools/ipa-audit/swiftui-proven.tsv >> swift-inv.tsv
ipa-audit --registry --guest-inventory guest-inv.tsv \
  --swift-inventory swift-inv.tsv
```

Guest inventory: 173 classes, 2,886 rows (2,284 real, 434
storage-only, 156 internal, 12 shell), identical counts to
v0.195.0. Swift parse counts are unchanged: Foundation
9,146/9,601 symbols, 440 types, 3,082 members; Combine
9,688/11,478 symbols, 235 types, 700 members.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 68 classes and
20,757 selectors beyond the SDK snapshot, +3 selectors vs
v0.195.0).

Host real counts from the framework table: 831/7,293 classes,
67,529/106,238 selectors, 936/5,390 functions, 476/7,447
constants; 69,772 real of 202,613 total entries including the
Swift surface. The rest binds as bulk stubs; the registry
output does not split stub from missing outside the machinery
tier.

| framework | host only | guest adds | adjusted | v0.195.0 adjusted |
|---|---|---|---|---|
| overall | 34.4% | +1,163 entries | **35.0%** | 35.0% |
| UIKit | 44.1% | +46 (37 sel, 9 class) | 44.3% | 44.3% |
| Foundation | 45.0% | +864 (74 type, 790 fn) | 49.3% | 49.3% |
| QuartzCore | 41.8% | +56 (34 sel, 22 class) | 45.2% | 45.2% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 48.7% | +11 (5 sel, 6 class) | 48.8% | 48.8% |
| AVFAudio | 27.6% | +5 (4 sel, 1 class) | 27.8% | 27.8% |
| Metal | 22.0% | +56 (36 sel, 20 class) | 22.6% | 22.6% |
| WebKit | 36.0% | +15 (7 sel, 8 class) | 36.3% | 36.3% |
| SwiftUI | 0.0% | +7 (7 type) | 0.1% | 0.0% |

Overall host coverage is **34.4%**, unchanged vs v0.195.0 at
the printed precision. Guest-adjusted coverage is **35.0%**,
also unchanged at the printed precision. Guest adds are
1,163 entries: the 1,156 above plus 7 SwiftUI types credited
by the explicit inventory rule below. The v0.196.0 to
v0.214.0 slices were launch-path, tap-dispatch, and
gate-fixture work; the only registry surface they added is
the proven SwiftUI fixture path.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI now credits under an explicit inventory rule
(`docs/reference/coverage-counting.md`): the curated
`tools/ipa-audit/swiftui-proven.tsv` labels each row real,
stub, or unproven, and the tool credits only `real` rows.
Real is exactly the surface the guest fixture renders/taps
(Count 0->1 proven on tester 50769298719): App, WindowGroup,
VStack, ForEach, Text, Button, State. That is 7 types of
7,207 SwiftUI registry entries, 0.1%. HStack, ZStack, and
Spacer are present in the guest OpenSwiftUI dylib but have
no frame proof, so they are labeled unproven and credit
nothing. No export inventory is taken of the guest SwiftUI
dylib: counting every exported symbol would credit stub
bodies as behavior. Function rows stay uncredited until
matching is signature-exact, because base-name matching
credits every overload (one `WindowGroup.init` row would
credit 32 entries). The 7-entry credit and the 7,207
denominator are asserted by the api-registry
`swift_inventory` tests, which run the same counting code
`ipa-audit --registry` calls; the guest and Swift inventory
inputs above reproduce the v0.214.0 parse counts exactly
(guest 173 classes / 2,886 rows; Foundation 9,146/9,601,
440 types, 3,082 members; Combine 9,688/11,478, 235 types,
700 members).
