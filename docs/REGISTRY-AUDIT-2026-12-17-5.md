# Registry re-audit 5, 2026-12-17

Re-audit of the API registry against `c63729a` (v0.160.0 on
`verify/v160`; main `3d6fe6c` v0.159.0), same counting rule as
re-audits 1 to 4 (`docs/reference/coverage-counting.md`: host
covered set union guest-dylib verdicts, denominators unchanged).
Baseline: re-audit 4 on 2026-12-17 at 15.9% overall
(`docs/REGISTRY-AUDIT-2026-12-17-4.md`), against `90dd42c`
(v0.156.0). Question for this re-audit: do the v159 calculator
device-launch fix and the v160 heap class copy fix move the
overall percentage? They do not move any host line; the only
movement is guest-side Metal, from the v157 range.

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

Swift Foundation and guest Combine parse counts are identical
to re-audits 1 to 4 (Foundation 9,146/9,601 symbols, 440 types,
3,082 members; Combine 9,688/11,478 symbols parsed, 235 types,
700 members). Both swift inventory TSVs are byte-identical to
re-audit 4.

Guest inventory: 154 classes, 2,659 rows (2,098 real, 411
storage-only, 140 internal, 10 shell), up from 150 classes and
2,581 rows in re-audit 4. The range `90dd42c..c63729a` adds 79
new (class, selector) rows and removes 1 (the
`MTLSamplerDescriptor` shell row, now implemented). New classes:
`MTLBlitCommandEncoder`, `MTLRenderPassStencilAttachmentDescriptor`,
`MTLStencilDescriptor`, `UISearchBar`. New real rows: 58, from
the Metal stencil/mipmap guest work (`87edd8d`) and the guest
`UISearchBar` (`3ab1c68`).

One offsetting change: 23 `UIViewController` accessors flip
real to storage-only. The SwiftUI device crash fix (`32127b3`)
split `UIViewController` init into `gu_viewControllerCommonInit`,
which carries the internal verdict, so the ivar writes there no
longer credit the plain accessors under the existing classifier.
All 23 entries were already host-covered, and the new
`UISearchBar` guest selectors are host-covered too (host search
delegate sync landed in the same range), so UIKit guest adds are
unchanged to the entry at +52.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,626 selectors beyond the SDK snapshot).

| framework | host only | guest adds | adjusted | re-audit 4 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,551 entries | **15.9%** | 15.9% |
| UIKit | 31.1% | +52 (45 sel, 7 class) | 31.3% | 31.3% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.3% | 29.3% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.5% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | 1.8% |
| Metal | 5.9% | +124 (104 sel, 20 class) | 7.4% | 7.1% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.9%**, unchanged at one decimal vs re-audit 4.
Guest adds rise 1,525 to 1,551 (+26 entries, all Metal: +23
selectors, +3 classes from stencil descriptors and operations,
blit mipmap generation, and texture `mipmapLevelCount`), which
moves Metal adjusted 7.1% to 7.4% and leaves the rounded overall
where it was. Host-only percentages are identical in every
framework to the entry: the v159 calculator launch fix
(`124d3c5`) and the v160 heap class copy fix (`41a905d`) change
launch-path behavior, not registry surface, so no host line
moves.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0% under the counting rule. The v158 SwiftUI
device crash fix (`32127b3`) is a guest UIKit gesture init
recursion fix; it adds no SwiftUI inventory input. As in
re-audits 3 and 4: `guest-inventory.py` parses six guest sources,
none of them SwiftUI, the Swift inventory inputs are the
Foundation and Combine dylibs, and `guest-system` carries no
SwiftUI framework. No (owner, selector) or Swift type entries
map from fixture tap or crash-fix behavior under the existing
tooling.

Crediting shipped SwiftUI needs a rule or tooling change (a
SwiftUI inventory input, or a fixture-frame credit rule), made
explicitly in a later audit, not silently here.
