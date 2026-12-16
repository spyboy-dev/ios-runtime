# Registry re-audit, 2026-12-16

Re-audit of the API registry against main `3c913f7` (v0.153.0),
run with the counting rule in `docs/reference/coverage-counting.md`
(host covered set union guest-dylib verdicts, denominators
unchanged). Baseline: 2026-12-08 audit at 15.7% overall, carried
unchanged through v0.149.0 to v0.153.0.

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

Swift parse counts are byte-identical to 2026-12-08
(Foundation 9,146/9,601 symbols, Combine 7,856/9,276): the guest
Swift dylibs did not change. One tooling fix rode along:
`guest-inventory.py` now parses `GuestMetal.m`, which landed
after the December audit; the Metal guest slice was previously
invisible to the audit, not absent.

## Numbers

Registry totals unchanged: 7,225 classes, 1,647 protocols,
85,481 selectors, 5,390 functions, 7,447 constants, 6,139 Swift
types, 70,106 Swift functions (runtime union adds 4 classes and
20,624 selectors beyond the SDK snapshot).

| framework | host only | guest adds | adjusted | Dec 8 adjusted |
|---|---|---|---|---|
| overall | 15.1% | +1,525 entries | **15.8%** | 15.7% |
| UIKit | 31.0% | +52 (45 sel, 7 class) | 31.2% | 31.2% |
| Foundation | 24.8% | +880 (13 sel, 3 class, 74 type, 790 fn) | 29.2% | 29.2% |
| QuartzCore | 13.3% | +305 (283 sel, 22 class) | 31.5% | 31.1% |
| Combine | 0.0% | +103 (27 type, 76 fn) | 15.6% | 15.6% |
| AVFoundation | 10.9% | +47 (41 sel, 6 class) | 11.3% | 11.3% |
| AVFAudio | 1.5% | +8 (7 sel, 1 class) | 1.8% | new line |
| Metal | 5.9% | +98 (81 sel, 17 class) | 7.1% | 5.9% |
| WebKit | 3.1% | +32 (26 sel, 6 class) | 3.7% | 3.7% |
| SwiftUI | 0.0% | +0 | 0.0% | 0.0% |

Overall **15.8%**, +0.1 point vs the 15.7% baseline. Host-only
moved 15.0% to 15.1% (UIKit host selectors). Guest adds moved
1,400 to 1,525 entries (+125): Metal +98 (now inventoried),
Foundation +12 (NSData, NSString dataUsingEncoding,
NSJSONSerialization guest slice: selectors 4 to 13, classes 0
to 3), QuartzCore +7 (selectors 277 to 283, classes 21 to 22),
AVFAudio +8 (audio slices, first counted line). UIKit, Combine,
AVFoundation, and WebKit guest adds are unchanged to the entry.

Machinery tier reads 6 real, 8 stub, 6 missing, as printed by
the registry's machinery table.

## What did not move the number, and why

v0.152.0 (svc trap, Mach IPC) and v0.153.0 (seccomp guard,
arm64e PAC/RCpc rewriting) ship kernel semantics: they make
already-counted surface execute instead of trapping. They add
no registry entries and change no verdicts, so the percentage
correctly stays put; the CHANGELOG lines saying "coverage stays
15.7%" remain accurate for those releases, superseded by this
audit at 15.8%.

SwiftUI stays 0.0%. The counting rule credits SwiftUI only when
a fixture renders a frame, and the audit has no SwiftUI guest
inventory input; the guest SwiftUI frame that renders today is
not credited by this tooling, and tap proof (Count 0 to 1) is
still open. No percentage is claimed for it here.
