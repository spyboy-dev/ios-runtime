# PAuth trap-time SIGILL wiring: assessment (2026-12-22)

Verdict: do not wire today. The decoder core is ready, but there is
no safe production registrant for guest RX ranges, and the
in-handler page-protection toggle is unproven on device. A handler
installed now would either cover nothing real or risk rewriting
stale ranges. Load-time rewriting (`nopauth`, materialize-time ISA
rewrite) already covers every image the loader and dlopen staging
produce; the uncovered case is private RX code appearing after
load, and that path does not exist as real RX mappings yet.

## What exists

- `crates/dyld-compat/src/pauth_rewrite.rs` (958 lines, 12 tests):
  pure decoder plus a `RangeTracker` with unmap/replacement/
  protect/exec invalidation. Zero callers; its own header says
  handler wiring is the caller's job and not done.
- The word decoder is shared: `guest_memory::isa::plain_equivalent`
  with `IsaRewriteOptions::for_host()`. `native-executor` already
  depends on `guest-memory`, so a handler needs no new crate edge
  for decoding (only the HINT-space PAC names live solely in
  `pauth_rewrite::decode`; those forms execute as NOP without
  FEAT_PAuth and never trap).
- One SIGILL handler already exists in the executor:
  `counter_emulation` (CNTPCT/CNTFRQ emulation), installed once
  from `enter_guest_once`, chaining non-counter traps to the
  disposition captured at install. In the app that capture is
  `startup_trail`'s crash handler, installed earlier from
  `MainActivity.onCreate`. Any PAuth path must extend this handler,
  not install a second SIGILL handler that would fight its
  chaining.

## Blockers

1. **No range owner.** Trap-time rewrite is only safe for ranges
   known to be private guest RX, forgotten on unmap, replacement
   and protection change, or a reused address gets its bytes
   rewritten. No single owner tracks that today:
   - Production guest `mmap` is HLE heap allocation ignoring
     protections, and guest `mprotect` is a no-op returning 0
     (`crates/android-bridge/src/guest_libsystem.rs`, `f::MMAP` /
     `f::MPROTECT`). Guest JIT code therefore never becomes a real
     RX host mapping through the session path; registering ranges
     there registers nothing executable.
   - `darwin-kernel` has real whole-mapping mmap/mprotect/munmap,
     but that is the syscall layer, not the HLE session path, so
     wiring only it gives no production coverage.
   - Materialized images (`macho-loader::materialize*`) and dlopen
     staging (`hle_dispatch` prepare/nopauth) already rewrite at
     load; `RealMapping` drop has no unregister hook, so ranges
     registered there would go stale on unload and address reuse.
2. **Tracker is not signal-safe.** `RangeTracker` is a `Vec` that
   allocates and mutates on track/forget; reading it from a signal
   handler races those mutations. The handler needs a fixed-size
   atomic range table (lock-free read, register/forget from normal
   context) in `native-executor` or `guest-memory`, duplicating
   the tracker's invalidation rules at every registrant.
3. **In-handler protection toggle unproven.** Guest RX pages are
   W^X (`RealMapping` rejects W+X). Rewriting in place means
   `mprotect` RX->RW, store, icache flush (`dc cvau`/`ic ivau`),
   `mprotect` back to RX, resume at the same PC. `mprotect` is
   async-signal-safe, but: the Android SELinux/W^X behaviour of
   toggling an anonymous RX page writable and back is unproven on
   the Snapdragon 720G target; the writable window covers a whole
   host granule (up to 16 KB); if the restore `mprotect` fails the
   page stays non-executable and the resumed guest dies with
   SIGSEGV inside no recovery path. Guest entry is serialized, so
   concurrent guest traps on one page are not expected, but that
   invariant would become load-bearing.
4. **No local proof possible in this stream.** The handler is
   `cfg(all(unix, target_arch = "aarch64"))`; the build host is
   x86_64, so a targeted test would not even compile the handler.
   Proof needs the aarch64 tester plus a device run for the
   SELinux toggle, neither available while the v222 publish stream
   owns CI.

## Design when unblocked

Prerequisite: one mapping lifecycle owner. Put register/forget in
`guest-memory::RealMapping` itself (register when a mapping
becomes RX, forget on `protect` away from RX and on drop), and
make HLE `mmap`/`mprotect` honour protections with real mappings
so post-load guest code actually lands RX. Then:

- Fixed atomic range table (e.g. 512 slots, start/end atomics,
  claim by CAS) in `native-executor`; register/forget are the
  `RealMapping` hooks above, nothing else registers.
- Extend the `counter_emulation` SIGILL handler: after the counter
  decode fails, range-check the fault PC first (never dereference
  an unchecked PC; host PCs chain untouched), read the word,
  decode with the `IsaRewriteOptions` cached at install time
  (never rewrite a family the host executes: on a FEAT_PAuth host
  an `autia` trap is a real authentication failure and must chain,
  not become `nop`).
- On a plain equivalent: `mprotect` the granule RW, store, flush
  icache, restore RX, resume at the same PC. Any `mprotect`
  failure chains to the previous disposition. No-plain-equivalent
  forms (`pacga`, `stlur`, out-of-range `ldraa`) chain; there is
  no emulation fallback today.
- Tests: pure table/decode tests on any host; aarch64 probe in the
  `counter_emulation` test shape (fabricated ucontext over a real
  RX page holding `autia`/`ldapr`, assert word rewritten and PC
  unchanged; non-guest PC chains); device probe for the SELinux
  toggle before release.

Until the mapping-owner prerequisite lands, trap-time rewrite
stays unwired and load-time rewrite remains the only path.

## Update (2026-12-22, verify/guest-mapping-lifecycle)

Blocker 2's table and blocker 1's `RealMapping` hooks landed:
`guest_memory::rx_ranges` is a fixed 1024-slot atomic RX range
table (register/forget in normal context under a writer spinlock,
signal-safe lock-free `contains` with per-slot sequence counters,
every race and a full table fail closed). It lives in
`guest-memory`, not `native-executor`, because `RealMapping` is
the registrant and `native-executor` already depends on
`guest-memory`. `RealMapping` registers on exec construction and
whole-mapping protect to exec, forgets on protect away from
exec, on any subrange protect (whole-mapping registration would
be inexact), and on drop before `munmap`. Still missing before
trap-time wiring: HLE guest `mmap`/`mprotect` honouring
protections with real mappings (post-load guest code still never
lands RX), the handler extension itself, and the on-device
SELinux toggle proof (blockers 1 in part, 3, 4).

## Update (2026-12-22, verify/hle-mmap-mapping)

Blocker 1's HLE half landed: guest `mmap`/`mprotect`/`munmap`/
`msync` in `guest_libsystem` are real host mappings honouring
protections, no longer heap allocation plus a no-op `mprotect`.
Whole-mapping exec registers through `RealMapping`; exec
subranges of a `PROT_NONE` reservation (the JIT pattern)
register their exact span in the RX table and are forgotten
before any overlapping protect or unmap. Core resolver/writable/
executable spans track the same transitions, so host reads and
writes refuse `PROT_NONE`/RX spans instead of faulting. Refused
honestly with errno: W+X (MAP_JIT included), `MAP_FIXED`,
partial `munmap` (no mapping splitting yet), file mappings are
a private snapshot (`MAP_SHARED` does not write back). Still
missing before trap-time wiring: the handler extension itself
(extend `counter_emulation`, range-check first, chain on any
failure) and the on-device SELinux RX->RW->RX toggle proof on
the Snapdragon 720G target (blockers 3, 4). Trap-time rewrite
stays unwired until both land; load-time rewrite remains the
only path.

## Update (2026-12-22, verify/pauth-trap-handler)

The handler extension landed, gated off by default. New
`native-executor::pauth_trap` holds the pure decision logic
(gate, PC sanity, SIGSEGV fault-at-PC, RX-table membership
before any word read, shared `plain_equivalent` decode under
host options cached at install; `pac*`/`aut*`/`xpac*` rewrite
to identity `nop`, branch/ret/load forms to their plain
equivalents, `pacga`/`stlur`/out-of-range `ldraa` chain) and
the in-place rewrite (granule RX->RW, store, `dc cvau`/`ic
ivau`, restore RX; any `mprotect` failure chains, PC resumes
unchanged on success). The existing `counter_emulation`
SIGILL handler is extended, not duplicated: counter decode
keeps its exact prior behaviour while the gate is off, and
the SIGSEGV half is installed only when
`IOS_RUNTIME_PAUTH_TRAP=1` (or `true`/`yes`) is set at
install, chaining to the disposition captured then. Host
proof: decision/decode/table-lookup/gate/granule unit tests
on x86_64, plus an aarch64-only probe rewriting `autia` over
a real registered RX page (compiles only on aarch64; not run
on the x86_64 build host). Still missing, and the reason the
gate defaults off: the on-device proof on the Snapdragon
720G target with the gate enabled, post-load guest RX code
(HLE `mmap`/`mprotect` JIT pattern) trapping on `autia`/
`ldapr`, the SELinux/W^X RX->RW->RX toggle succeeding, and
execution resuming at the rewritten word, plus the SIGSEGV
instruction-side path and restore-failure behaviour. Until
that lands, load-time rewrite remains the only production
path.

## Update (2026-12-22, verify/pauth-trap-enable-proof)

The enablement proof now runs end to end under
qemu-aarch64 `-cpu cortex-a53` (no FEAT_PAuth, no
FEAT_LRCPC, the Snapdragon 720G class):
`crates/native-executor/tests/pauth_trap_proof.rs` re-execs
itself per scenario because handler install is
once-per-process and the chain scenarios must die by
signal. Gate on (`IOS_RUNTIME_PAUTH_TRAP=1`): a registered
guest RX page executing `pacia`/`autia`/`xpaci`/`ldraa`/
`ldapr`/`ldapur`/`blraa`/`braa` traps per word, rewrites
each in place to its plain equivalent (8 rewrites, 0
chains), resumes at the same PC with correct results
(89 via `blraa` helper, 107 via `braa` tail jump), and a
second run executes the plain words with zero new traps.
`retaa` executes natively with plain `ret` semantics on
this CPU model and does not trap, so its rewrite stays
unit-proven only. The counter `mrs` path still emulates
with the gate on. Gate off, gate on with an unregistered
PC, and gate on with `pacga` (no plain equivalent) each
die with the original SIGILL: chaining neither rewrites
nor swallows. Run command is in the test header. Still
missing before flipping the gate default, unchanged: the
on-device Snapdragon 720G proof (SELinux/W^X RX->RW->RX
toggle on post-load guest RX code, SIGSEGV
instruction-side path, restore-failure behaviour), which
qemu cannot produce.

## Update (2026-12-22, verify/pauth-sigsegv-restore)

The two off-device gaps from the enablement proof are
closed; the gate default stays off.

SIGSEGV instruction-side path and toggle failure: when the
RX->RW toggle fails (read-only page after registration,
protection revoked, W^X denial) nothing has changed, so
the handler single-step emulates the plain equivalent in
the saved register file (`pauth_trap::emulate_plain`:
identity forms advance the PC, `braa`/`blraa`/`retaa`
redirect it, `ldraa`/`ldapr`/`ldapur` perform the plain
load including writeback and sign extension; misaligned
or wrapping load addresses refuse and chain). Every
emulation moves the PC off the trapping word, so the
handler cannot loop on one instruction; a guest loop over
an unrewritable word traps once per iteration. Proven
under qemu cortex-a53 by the new `segv-rewrite-fault`
scenario in `tests/pauth_trap_proof.rs`: a registered page
with exec revoked whose granule cannot be toggled writable
(shared mapping of a read-only file) faults SIGSEGV at the
PC, `autia` emulates forward, `braa` emulates away to the
helper, correct result on two runs, 4 emulations, 0
rewrites, 0 chains, guest text untouched. The word read
still relies on the registration invariant (registered
means readable; HLE protect/unmap forgets the range before
revoking); a range revoked to `PROT_NONE` behind the
runtime's back faults the read inside the handler, chains
on the host PC, and dies once instead of looping.

Restore failure: if restoring RX after the store fails,
the granule is sealed read-only (write dropped, no
writable guest text silently left behind), rewriting
latches off for the rest of the process
(`pauth_trap::rewriting_disabled`), the named error
`PauthTrapError::RestoreFailed { pc, granule_base }` is
surfaced via `pauth_trap::last_error`, and the current
word is emulated so the guest never resumes into a
non-executable page. Later traps emulate or chain; no
granule is toggled writable again. The failure sequence
(toggle/store/restore/seal classification, latch, error
surface) is unit-proven over an abstract protect closure;
qemu cannot produce a restore failure without fault
injection, and none was shipped for it.

Still device-only, and the whole remaining gate-on
question: on the physical Snapdragon 720G, (1) whether
the app SELinux domain permits the RX->RW->RX `mprotect`
toggle on post-load guest pages at all (W^X / `execmem`
policy; if it denies the first toggle, the emulation
fallback above is what runs, per-trap, and the gate
decision becomes a performance call, not a correctness
one); (2) whether the authentication forms deliver
SIGILL or SIGSEGV from the real kernel (both are handled
and proven); (3) cache maintenance on Cortex-A76/A55 and
the 4K/16K granule on the actual device; (4) restore
behaviour under that policy (the latch/seal/error path
above is the containment if it ever fires). Flipping the
gate default is a device verdict on those four points,
not a code gap.
