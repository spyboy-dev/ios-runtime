# Registry re-audit, 2026-12-22 (v216 prep)

Re-audit of the API registry against `9d94643`
(`prep/v216-fold2`: v0.215.0 main `83464e2` plus the
widen41-49 gate slices and guest-components packaging),
same counting rule as the earlier re-audits
(`docs/reference/coverage-counting.md`: host covered set union
guest-dylib verdicts, denominators unchanged). Baseline is the
v0.214.0 audit at 34.4% host / 35.0% guest-adjusted
(`docs/REGISTRY-AUDIT-2026-12-21-v214.md`, already on this head).
9 days left to 2026-12-31.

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
CARGO_BUILD_JOBS=1 cargo build --release -p ipa-audit --offline
ipa-audit --registry --guest-inventory guest-inv.tsv \
  --swift-inventory swift-inv.tsv
```

Guest inventory: 173 classes, 2,941 rows as printed by the
script (2,337 real, 435 storage-only, 157 internal, 12 shell;
the written TSV dedupes to 2,939 rows, 2,335 real). That is
+55 printed rows vs v0.214.0 (2,886), +53 real. Swift parse
counts are unchanged: Foundation 9,146/9,601 symbols, 440
types, 3,082 members; Combine 9,688/11,478 symbols, 235
types, 700 members. SwiftUI proven inventory unchanged:
7 real type rows credited, 3 unproven rows not credited.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 68 classes and
20,769 selectors beyond the SDK snapshot, +12 selectors vs
v0.214.0).

Host real counts from the framework table: 831/7,293 classes,
67,541/106,250 selectors, 936/5,390 functions, 476/7,447
constants; 69,784 real of 202,625 total entries including the
Swift surface. Vs v0.214.0 that is +12 real selectors and +12
total entries, so the exact host share moves 34.436% to
34.440%. The rest binds as bulk stubs; the registry output does
not split stub from missing outside the machinery tier.

| framework | host only | guest adds | adjusted | v0.214.0 adjusted |
|---|---|---|---|---|
| overall | 34.4% | +1,163 entries | **35.0%** | 35.0% |
| UIKit | 44.1% | +46 (37 sel, 9 class) | 44.3% | 44.3% |
| Foundation | 45.0% | +864 (74 type, 790 fn) | 49.4% | 49.3% |
| QuartzCore | 41.8% | +56 (34 sel, 22 class) | 45.2% | 45.2% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 48.7% | +11 (5 sel, 6 class) | 48.8% | 48.8% |
| AVFAudio | 27.6% | +5 (4 sel, 1 class) | 27.8% | 27.8% |
| Metal | 22.0% | +56 (36 sel, 20 class) | 22.6% | 22.6% |
| WebKit | 36.0% | +15 (7 sel, 8 class) | 36.3% | 36.3% |
| SwiftUI | 0.0% | +7 (7 type) | 0.1% | 0.1% |

Overall host coverage is **34.4%**, unchanged vs v0.214.0 at
the printed precision (+0.004 points exact). Guest-adjusted
coverage is **35.0%**, also unchanged at the printed precision
(35.010% to 35.014% exact). Guest adds are still 1,163 entries:
the +53 real guest IMPs since v0.214.0 overlap the host covered
set or fall outside the registry, so they add no new union
entries. The widen41-49 slices deepened behavior on
already-counted Foundation surface (archiver, predicate,
attributed string, measurement, index path, cache, character
set, ISO8601 and byte-count formatters); that work shows up in
gate fixtures, not in registry surface. Foundation adjusted
crosses a rounding boundary, 49.3% to 49.4%, on the +12 host
selectors with guest adds unchanged at +864.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## SwiftUI line

Unchanged from v0.214.0: 7 credited types (App, WindowGroup,
VStack, ForEach, Text, Button, State) of 7,207 SwiftUI registry
entries, 0.1%, under the curated
`tools/ipa-audit/swiftui-proven.tsv` rule. HStack, ZStack, and
Spacer stay unproven and credit nothing. No new SwiftUI surface
was proven by the slices folded into this head.
