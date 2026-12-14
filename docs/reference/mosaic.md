# Mosaic (oracle notes)

Source: https://github.com/CTRLZer0/Mosaic, head d5a90eb,
checked 2026-12-14 (research round 89).
License: GPL-3.0 (README badge says AGPL-3.0). Oracle only:
semantics and architecture, no code copied.

Mosaic runs macOS applications on iPadOS (primary) and
Windows (active development); Android and Linux hosts are
roadmap. The route is not adoptable here — we run iOS guests
on Android — but its loading discipline transfers.

## Dependency Engine and closure-wide import audit

Compatibility work starts from the complete guest dependency
closure, not from crash-by-crash shims:

1. Inspect the complete guest dependency closure.
2. Resolve imports against the provider registry.
3. Generate ABI-safe exports where possible.
4. Implement typed behavior only where semantics require it.
5. Validate with deterministic host tests.
6. Confirm on the real target platform.

The Dependency Engine analyzes the closure, resolves
providers, follows re-exports, and separates four provider
classes per import:

- native forwarding (host already provides it),
- native augmentation (host provides it, wrapped),
- own implementation (Mosaic-owned behavior),
- explicit fallback (named, not silent).

A closure-wide import audit in `mosaic-run` (42a64b9)
reports this classification for the whole closure before
launch.

## Gap in this runtime

Our audit extracts imports per image (`ipa-loader` audit)
and classifies symbols only as Real or BulkTrap
(`android-bridge` coverage report). Three cases collapse
into that binary split:

- an import satisfied by another embedded guest framework
  in the same closure (guest-provided, not runtime work),
- a weak import dyld binds to 0 when missing (legal, not a
  coverage hole),
- a strong missing import (the real hole).

Coverage and launch-readiness numbers can therefore blame
the runtime for symbols the guest closure itself provides,
and weak imports inflate the missing count.

Adopted round 89: `verify/closure-provider-audit` —
GuestProvided / WeakZero / BulkTrap / Real provider routes
over the whole closure, deduplicated, with per-library
totals.

## Checked, not adopted

- ARM64e guests through Dynarmic with unsigned pointers
  (e2cbc0d): dynamic translation for hosts without pointer
  authentication. We execute arm64 natively and already
  handle arm64e chained fixups and PAC
  (`dyld-compat` arm64e module, `verify/arm64e-pac`).
- File-backed AOT execution and JIT integration: platform
  constraints of the iPadOS host, not ours.
- WindowServer / multi-window and sandbox models: our
  guest window and app sandbox already cover the shapes
  our guests exercise.
