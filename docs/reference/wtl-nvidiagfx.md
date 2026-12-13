# WTLNvidiaGfx (oracle)

Source: https://github.com/watchthelight-labs/WTLNvidiaGfx
(head 050e2fe, checked 2026-12-14). Fork of nullmoth's NVIDIA
Metal driver for macOS. License: PolyForm Noncommercial 1.0.0.
Oracle only: behavior and architecture, no code copied.

## Semantics that transfer

- CoreAnimation uploads only level 0 of a mipmapped texture it
  draws text into, then samples it trilinear. If levels 1+ stay
  unwritten (zero), the content vanishes at minification. The
  driver fills the never-written levels from the level-0 upload.
  Rule: track which mip levels were ever written; a level-0
  upload fills unwritten levels, never overwrites a level the
  guest wrote or generated explicitly.
- A shader's own sampler overwriting the app's sampler slot
  turned Dock/Control Center blur into blocks (nullmoth #363).
  Rule: sampler slots bound by the app are app-owned; a
  shader-declared sampler gets its own slot and must not replace
  the app binding at the same index.
- When the shared shader-cache folder is refused by the sandbox,
  cache translated shaders in the process's own cache folder
  instead of re-translating every boot (already covered here by
  the in-memory fallback and cache-generations work).

## Audit against this runtime (2026-12-14)

metal-compat CPU textures carry mip levels and a box-filter
generate path, but there is no written-level tracking and no
fill-unwritten-levels step on level-0 upload. No sampler-slot
ownership rule exists in the encoder surface.

Adopted: verify/mip-unwritten-fill.
