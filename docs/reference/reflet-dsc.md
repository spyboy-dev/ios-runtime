# Reflet dyld shared cache — slide info oracle

Source: https://docs.reflet.sh/re/features/dyld-shared-cache/
(documentation; oracle only, no code copied, license not stated
on the page).

## What transfers

- Slide info versions 1 to 5 are all read. A version outside
  that range is refused with its number
  (`unsupported version 6 of the slide info (versions 1 to 5 are
  read)`). Nothing is guessed.
- Authenticated arm64e pointers are rewritten to their plain
  target, and the signing is kept on the relocation: key
  (IA/IB/DA/DB), 16-bit diversity, and whether the pointer's own
  address is blended in. Relocation types:
  `DSC_AUTH_REBASE_*` / `DSC_AUTH_BIND_*`.
- Patch table versions 1 to 4, including uniqued GOT slots:
  which export each bound pointer and each uniqued GOT slot
  belongs to.
- A pointer the cache lists that lands outside every mapping is
  kept as it is and counted, not silently fixed or dropped.
- Import resolution refuses architecture/platform mismatch typed
  (an arm64 binary fits an arm64e cache; other mismatches
  refused), and a missing import says why (library not in cache
  vs library does not export the name).

## Audit of ours (2026-12-13)

`crates/dyld-cache/src/round11.rs` applies v3-style page chains
only: no slide-info version dispatch, no typed unknown-version
refusal. `crates/dyld-compat/src/arm64e.rs` strips
authentication without preserving a key/diversity/blend record,
so a stripped pointer cannot be re-signed or audited later.

## Adoption

`verify/slide-info-versions`: slide-info version gate (1-5,
typed refusal naming the version), authenticated-pointer record
preserving key/diversity/address-blend alongside the plain
target, outside-mapping pointer count. Probe-gated; full v1/v2/
v4/v5 page-chain application is follow-up work behind the gate.
