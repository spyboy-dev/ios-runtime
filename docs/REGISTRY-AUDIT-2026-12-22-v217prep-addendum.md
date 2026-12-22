# Registry re-audit addendum, 2026-12-22 (v217 prep)

Addendum to `docs/REGISTRY-AUDIT-2026-12-22-v216prep.md`, which
audited `9d94643` (widen41-49) and is already merged into
`verify/v217` (`7592136`, merge `544b51a`). This addendum covers
what landed after that head: the v0.216.0 fixes (`992c1dd`,
`1d410ac`), gate widening 50-53 (NSDateInterval,
NSDateIntervalFormatter, NSRelativeDateTimeFormatter,
NSDateComponentsFormatter), and the SwiftUI tagged
dictionary-storage deref fix in `7592136`. Same counting rule
(`docs/reference/coverage-counting.md`). 9 days left to
2026-12-31.

## Guest inventory, reproduced

`python3 tools/ipa-audit/guest-inventory.py` at both heads:

- v216 prep (`26669ea`): 173 classes, 2,941 printed rows
  (2,337 real, 435 storage-only, 157 internal, 12 shell);
  TSV 2,939 rows, 2,335 real. Matches the v216 prep doc
  exactly.
- v217 (`7592136`): 173 classes, 2,944 printed rows
  (2,340 real, rest unchanged); TSV 2,942 rows, 2,338 real.

The +3 real rows are the v0.216.0 guest descriptor-sort and
predicate-filter IMPs (`NSArray sortedArrayUsingDescriptors:`,
`NSMutableArray sortUsingDescriptors:`,
`NSMutableArray filterUsingPredicate:`). All three selectors
are already in the host covered set (foundation wave1 tables
at both heads), so they add no new union entries. Widen50-53
added guest header declarations for the four classes but no
guest IMPs, so the guest inventory does not move for them.

## Host surface, widen50-53

All four classes were already in the host wave1 tables at
`26669ea`, with their main selectors (`initWithStartDate:duration:`,
`initWithStartDate:endDate:`, `startDate`, `endDate`,
`stringFromDate:toDate:`, `localizedStringForDate:relativeToDate:`,
`dateStyle`, `timeStyle`, `dateTimeStyle`, `maximumUnitCount`,
`unitsStyle`). Widen50-53 deepened behavior on already-counted
surface, as widen41-49 did. A few dispatch selectors are new
strings (`localizedStringFromDateComponents:unitsStyle:`,
`referenceDate`, `includesApproximationPhrase`,
`includesTimeRemainingPhrase` and setters); whether the
registry tool credits them depends on its covered-set
extraction, and even crediting all of them moves the exact
share by under 0.005 points.

## SwiftUI line

Unchanged. `tools/ipa-audit/swiftui-proven.tsv` is identical
at `26669ea` and `7592136`: 7 credited types (App,
WindowGroup, VStack, ForEach, Text, Button, State) of 7,207
SwiftUI registry entries, 0.1%; HStack, ZStack, Spacer stay
unproven. The `7592136` tagged dictionary-storage deref fix
repairs the already-credited Text path; it proves no new
SwiftUI type.

## Numbers

Coverage is unchanged at printed precision: **34.4% host /
35.0% guest-adjusted**. Exact v216 prep figures were
34.440% host (69,784 of 202,625) and 35.014% guest-adjusted
(+1,163 guest entries); widen50-53 and the SwiftUI fix add no
guest union entries and at most a handful of host selectors,
so the exact figures move by less than 0.005 points. The
exact recount needs a full `ipa-audit --registry` run
(release build), deferred to the v218 fold after v0.217.0
publishes; this addendum was checked with the light guest
inventory only, no build, no CI.
