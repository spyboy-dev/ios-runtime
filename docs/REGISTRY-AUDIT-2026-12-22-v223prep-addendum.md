# Registry re-audit addendum, 2026-12-22 (v223 prep)

Addendum to the v221 prep addendum (`7bdcea9` on
`prep/registry-reaudit-v221`, not in this lineage), which
covered through gate widening 59. This addendum covers
widening 60, NSProgress (`631e92c`, in `prep/v222-fold`
`dc5f873`), and widening 61, NSOperationQueue (`3a1e9a5`,
in `prep/v223-fold` `9bfbc35`, this branch's base), both
folded onto v0.221.0 (`5370d87`). Same counting rule
(`docs/reference/coverage-counting.md`). 9 days left to
2026-12-31.

## Guest inventory, reproduced

`python3 tools/ipa-audit/guest-inventory.py` at each head:

- v0.221.0 (`5370d87`), `prep/v222-fold` (`dc5f873`), and
  `prep/v223-fold` (`9bfbc35`): identical counts at all
  three heads, 173 classes, 2,944 printed rows (2,340 real,
  435 storage-only, 157 internal, 12 shell); TSV 2,942 rows,
  2,338 real. The TSV is byte-identical across the three
  heads and matches the v217/v221 prep figures.

The only guest-source change from `5370d87` to `9bfbc35`
is 159 added declaration lines in `GuestFoundation.h`
(83 for widening 60, 76 for widening 61): `@interface`
declarations for NSProgress, NSOperation, NSBlockOperation,
and NSOperationQueue as host classes. No guest `.m` file
changed and no guest IMPs were added, so widening 60-61
adds no guest union entries.

## Host surface, widening 60-61

All four classes were already in the host wave1 tables at
`5370d87`. The slices deepened behavior on those classes:
the NSProgress implicit-child tree, fraction roll-up,
cancel/pause/resume propagation, and file/throughput
userInfo views; and NSOperationQueue priority order,
barrier drain, suspended and zero-concurrency holds,
dependency readiness, and `currentQueue` inside operation
blocks. The wave1 selector tables grow: NSProgress
40 to 66 entries, NSOperation 23 to 29, NSBlockOperation
unchanged at 3, NSOperationQueue 21 to 22, 33 added
entries in total. Of those, 31 match Foundation selector
entries in `crates/api-registry/src/data.rs`; the two
exceptions, `isIndeterminate` and `isVoid`, are not
registry entries. Those two are also the only wholly new
selector strings in the foundation and bridge sources:
every other added selector string already occurred at
`5370d87` in dispatch arms or other class tables. The
remaining new quoted strings are the six `NSProgress*Key`
userInfo constants, `NSProgressSubscriber`,
`NSOperationQueue Main Queue`, and type encodings. The
four class names were added to both batch-exclusion lists
in `selectors_foundation.rs`, which routes them to the
real handlers instead of batch stubs, and the bridge
`static_superclass` table gains NSProgress, NSOperation,
and NSBlockOperation (NSOperationQueue was already there).

Whether the registry tool credits all 31 registry-matching
entries as new depends on its covered-set extraction and
on what the batch routes already covered at `5370d87`.
Crediting all 31 would move the exact host share by
31 of 202,625 entries, 0.015 points at most.

## SwiftUI line

Unchanged. `tools/ipa-audit/swiftui-proven.tsv` is identical
at `5370d87`, `dc5f873`, and `9bfbc35`: 7 credited types
(App, WindowGroup, VStack, ForEach, Text, Button, State)
of 7,207 SwiftUI registry entries, 0.1%; HStack, ZStack,
and Spacer stay unproven.

## Numbers

Coverage is carried unchanged at **34.4% host / 35.0%
guest-adjusted**, not recomputed. The exact v216 prep
figures, 34.440% host (69,784 of 202,625) and 35.014%
guest-adjusted (+1,163 guest entries), stand as the last
exact count: the guest inventory is byte-identical to the
baseline, so the guest side does not move, and the host
side moves by at most the 0.015 points bounded above.
The exact host recount needs a full `ipa-audit --registry`
run (release build), which this branch-only check does not
run while the v221 stream owns CI. That recount stays
deferred to the fold that publishes these slices. This
addendum was checked with the light guest inventory only,
no build, no CI, no push.
