# Registry re-audit 4, 2026-12-17

Re-audit of the API registry against main `90dd42c` (v0.156.0),
same counting rule as re-audits 1, 2 and 3
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged). Baseline:
re-audit 3 on 2026-12-17 at 15.9% overall
(`docs/REGISTRY-AUDIT-2026-12-17.md`), against `395e098`
(v0.155.0). Question for this re-audit: does guest-pack
shipping in the v156 range move SwiftUI under the unchanged
counting rule? It does not; see the SwiftUI line below.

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

Swift Foundation parse counts are identical to re-audits 1, 2
and 3 (9,146/9,601 symbols, 440 types, 3,082 members). The
guest Combine parse is identical to re-audit 3 (9,688/11,478
symbols parsed, 235 types, 700 members).

Guest inventory: 150 classes, 2,581 rows (2,063 real, 373
storage-only, 134 internal, 11 shell), identical to re-audit 3
to the row. The v156 range changed no guest-dylib source and
no guest-system binary: `395e098..90dd42c` touches
`tools/guest-dylib/src/` and `tools/guest-dylib/guest-system/`
not at all, and no host crate source (one new delivery-probe
test file aside). The range is guest-pack launcher packaging
(`61222e3`), its test fix (`68647e2`), the merged re-audit 3
(`8dbff72`, `3d4ec21`), and the version bump (`90dd42c`).

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,626 selectors beyond the SDK snapshot).

| framework | host only | guest adds | adjusted | re-audit 3 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,525 entries | **15.9%** | 15.9% |
| UIKit | 31.1% | +52 (45 sel, 7 class) | 31.3% | 31.3% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.3% | 29.3% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.5% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | 1.8% |
| Metal | 5.9% | +98 (81 sel, 17 class) | 7.1% | 7.1% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.9%**, unchanged vs re-audit 3 (+0.0 points). Host
and guest adds are identical in every framework to the entry.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

SwiftUI stays 0.0% under the counting rule, and guest-pack
shipping does not change that. The v156 guest-pack work
(`61222e3`) packages the guest-components image into APK
assets at build time; it ships SwiftUI binaries to devices,
but the counting rule credits SwiftUI only through inventory
inputs, and none exist: `guest-inventory.py` parses six guest
sources, none of them SwiftUI, the Swift inventory inputs are
the Foundation and Combine dylibs, and `guest-system` carries
no SwiftUI framework. Packaging changes where binaries live,
not what the audit parses. The SwiftUI tap proof remains
fixture behavior evidence, not registry entries; no (owner,
selector) or Swift type entries map from it under the existing
tooling.

Crediting shipped SwiftUI needs a rule or tooling change (a
SwiftUI inventory input, or a fixture-frame credit rule), made
explicitly in a later audit, not silently here.
