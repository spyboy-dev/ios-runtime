# IpaBox (wkbin/IpaBox)

GPL-3.0, oracle only: semantics and architecture, own code.
Head d215306 (v0.9.0), checked 2026-12-14.

An iDroid fork: full-iOS boot from user-prepared firmware,
route not adoptable (ours is HLE guest dylibs). Value is
its device-specific GPU/display fixes on top of upstream.

## Mali-G925 / Dimensity 9400 GPU floor

- `VK_EXT_robustness2` is optional, with null-descriptor
  compatibility when it is absent, instead of failing the
  device.
- `R32Float` targets that cannot blend get a fallback
  rather than a broken pipeline.
- Subpass shadow-copy fix; compressed-texture fix;
  window-replace plus release fences in the Mali stack.

Our state at audit (origin/main 166c66c): driver_floor
makes `nullDescriptor` required
(crates/metal-compat/src/driver_floor.rs), so a Mali
without robustness2 fails the floor outright. Adoption:
verify/mali-floor-fallback (optional nullDescriptor with
a dummy-descriptor binding plan, R32Float blend fallback
verdict).

## Idle VRR drop

120 Hz output is locked via ASurfaceTransaction frame-rate
control, but after 1 s with no new frames the panel
request drops (preferredDisplayModeId 0) and boosts back
on new frames. Only when the locked rate is above 60 Hz
and the panel is on; disconnect clears the request.

Our display_rate policy never drops the guest floor
within a boot and has no idle panel release. Folded into
display_rate expectations; the guest beat must not move,
only the panel request.

## Buffer release fences

Android 17 release fence fds are forwarded to the guest
when it opted in, otherwise waited on a worker thread
(poll on fence + socket hangup) before the release is
acknowledged. EAGAIN and ETOOMANYREFS are handled, not
treated as fatal; a fence is never silently dropped,
because reusing a buffer the compositor still reads
corrupts the next frame.

Folded into damage-present / surface-repaint
expectations: completion-before-reuse already required
there; fence forwarding is the zero-wait form.
