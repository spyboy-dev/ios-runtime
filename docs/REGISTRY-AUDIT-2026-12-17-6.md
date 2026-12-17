# Registry re-audit 6, 2026-12-17

Re-audit of the API registry against `5bfcd76` (v0.162.0),
same counting rule as re-audits 1 to 5
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged).
Baseline: re-audit 5 on 2026-12-17 at 15.9% overall
(`docs/REGISTRY-AUDIT-2026-12-17-5.md`), against `c63729a`
(v0.160.0). Question for this re-audit: do the v161 SwiftUI emu
relaunch fix and the v162 calculator first-launch fix and PAC
masking move the overall percentage? They do not move any line.
The range `c63729a..5bfcd76` touches host launch-path code only
(`crates/guest-memory/src/pac.rs`, `crates/objc-runtime/src/direct.rs`,
a device probe test); no guest dylib source, no guest-system
binary, and no host registry surface changes in range.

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

Guest inventory: 154 classes, 2,659 rows (2,098 real, 411
storage-only, 140 internal, 10 shell), identical counts to
re-audit 5. Swift Foundation and guest Combine parse counts are
identical to re-audits 1 to 5 (Foundation 9,146/9,601 symbols,
440 types, 3,082 members; Combine 9,688/11,478 symbols parsed,
235 types, 700 members).

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,626 selectors beyond the SDK snapshot).

| framework | host only | guest adds | adjusted | re-audit 5 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,551 entries | **15.9%** | 15.9% |
| UIKit | 31.1% | +52 (45 sel, 7 class) | 31.3% | 31.3% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.3% | 29.3% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.5% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | 1.8% |
| Metal | 5.9% | +124 (104 sel, 20 class) | 7.4% | 7.4% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.9%**, unchanged at one decimal vs re-audit 5. Every
framework line is identical to re-audit 5 to the entry: host-only
percentages and guest adds both hold, because the v161 relaunch
fix (`1f03030`), the v162 calculator first-launch fix (`3111748`),
and the PAC masking under binary translators (`2fc012a`) change
launch-path behavior, not registry surface.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0% under the counting rule. The v161/v162 fixes
are host-side emu relaunch and class-repair changes; they add no
SwiftUI inventory input. As in re-audits 3 to 5:
`guest-inventory.py` parses six guest sources, none of them
SwiftUI, the Swift inventory inputs are the Foundation and
Combine dylibs, and `guest-system` carries no SwiftUI framework.
No (owner, selector) or Swift type entries map from fixture tap
or crash-fix behavior under the existing tooling.

Crediting shipped SwiftUI needs a rule or tooling change (a
SwiftUI inventory input, or a fixture-frame credit rule), made
explicitly in a later audit, not silently here.
