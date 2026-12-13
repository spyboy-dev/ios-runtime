# WTLIntelGfx metal2vulkan translator (oracle)

Source: https://github.com/watchthelight-labs/WTLIntelGfx
(`translator/translator`, head 137618a, checked 2026-12-13).
License: LGPL-3.0-or-later. Oracle only: semantics and
architecture, no code copied. Separate from
steelbrain/metal2vulkan (see metal2vulkan.md).

Rust translator from Metal AIR (LLVM bitcode or sanitized IR)
to Vulkan 1.2 SPIR-V, native emitter plus retained-SPIR-V
passes, consumer reflection for descriptors, stage interfaces,
function constants, argument buffers, and conservative buffer
byte footprints.

## Semantics that transfer

- Exact-thread dispatch: `dispatchThreads` can make boundary
  workgroups smaller than `threadsPerThreadgroup`. Exact grids
  expose specializable local sizes and a reflected dispatch
  plan: at most eight rectangular region dispatches, each with
  a 48-byte logical-grid payload, no surplus invocations,
  uniform workgroup barriers. A whole-workgroups fast path is
  only for callers that prove every launch covers complete
  workgroups; otherwise the exact plan is the default.
- Raster sample count: fragment AIR calling
  `air.get_num_samples` needs the pipeline's exact sample
  count because Vulkan has no shader-side query. Accepted
  counts are powers of two up to 64; unknown count fails
  visibly instead of guessing.
- Reflection contract: descriptor layout is read from three
  places (top-level bindings, implicit imageblock attachments,
  fragment imageblock members). Synthesized resources get
  deliberate binding numbers; never derive a binding from list
  position or Metal index. Entries with no descriptor consume
  none.
- Failure shape: translation failure reports a typed fallback
  and writes a reproducer; unsupported input fails visibly
  instead of returning known-invalid SPIR-V. `spirv-val`
  proves structural validity, not agreement with Metal or
  correct pixels; semantic claims need an authored validation
  ladder.

## Gap in this project

`dispatchThreads:threadsPerThreadgroup:` is registry-only; no
exact-grid region planner and no raster-sample-count
requirement surface in metal-compat.

Adopted 2026-12-13: verify/exact-thread-dispatch (region
planner core with exact-cover probe).
