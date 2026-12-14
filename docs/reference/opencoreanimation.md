# OpenCoreAnimation (oracle notes)

Source: https://github.com/1amageek/OpenCoreAnimation,
head e0205a1, checked 2026-12-14 (research round 89).
License: MIT. Oracle only: semantics, no code copied.

QuartzCore API compatibility for WebAssembly, rendered with
WebGPU. 807 native tests; behavior cross-checked against
real QuartzCore on macOS (stored vs zero/unknown vs
inherited vs instance defaults, fresh vs changed archive
decisions, final bitmap pixels). The verified-status table
in its README is the useful part: each contract states what
was proven and how.

## CARenderer contract

`CARenderer` is a QuartzCore-compatible class:
`beginFrame`, automatic and explicit update regions,
supplied media-time presentation evaluation, `nextFrameTime`,
`render`, `endFrame`, over one backend contract shared with
the animation engine.

- Automatic update regions include overflowing descendants
  plus both old and new extents, so moved or removed
  content cannot leave stale pixels.
- Active animations, unprocessed terminal frames, and
  effects conservatively invalidate the destination bounds.
- `nextFrameTime` publishes lifecycle and
  animation-completion times, so a scheduler can sleep
  until work exists instead of polling every vsync.
- Clean static trees skip submission; future animations and
  paused animations after their committed state is drawn
  also skip. Manual `renderFrame()` remains unconditional.
- Submission clears only matching content revisions and
  acknowledges only the committed generation it began
  with; a later mutation or commit cannot be erased by an
  older frame.
- Unsupported committed features return typed failures
  naming the feature, never silent omission with success.

## Layer key contracts

- `CALayer.defaultValue(forKey:)` returns typed
  QuartzCore defaults for geometry, contents, appearance,
  rasterization, and timing keys; shape, gradient,
  replicator, emitter, text, tiled, and scroll layers
  override specialized defaults and inherit base values.
  Fresh layers: opaque-black borders, edge antialiasing
  enabled, infinite duration, Helvetica text.
- `CALayer.shouldArchiveValue(forKey:)` compares each
  supported property with its archive default; unknown
  keys defer through the class hierarchy. Runtime-only
  values (frame-rate hints, spring initial velocity) are
  not archived; unknown animation keys fail closed.
- `CALayer.needsDisplay(forKey:)` is `false` for the base
  and non-text layers; `CATextLayer` names ten
  text/style/scale redraw keys. Text mutations set
  display-invalid only when a stored value changes.
- Implicit transactions schedule only after a mutation
  creates work; manual outermost commit and `flush()`
  cancel active timers; a shared generation prevents stale
  callbacks from committing a later transaction.

## Gap in this runtime

Zero hits for `defaultValue`, `shouldArchiveValue`,
`needsDisplayForKey`, or `CARenderer` in `coreanimation`
and `android-bridge` at round 89. Our present path has
damage tracking (damage-present / damage-tiles /
surface-repaint slices), but no renderer-level update
region contract (old+new extents, conservative
invalidation), no next-frame-time scheduling surface, and
no clean-tree submission skip at the layer level.

Adopted round 89: `verify/ca-renderer-regions` —
update-region union of old and new extents with
overflowing descendants, conservative invalidation for
animations/effects, next-frame-time computation, and
clean-tree skip, probe-gated.

Deferred: layer default/archive/needsDisplay key contracts
and implicit-transaction scheduling rules above. Recorded
here for a later round.
