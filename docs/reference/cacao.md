# Cacao (oracle)

Source: https://github.com/PureSwift/Cacao at da069f6, checked
2026-12-13. License MIT. Behavior and architecture notes only.

Pure-Swift SwiftUI implementation for Linux and macOS. Source-level
API, not binary compatible; it cannot replace the guest OpenSwiftUI
dylib. The transferable part is the rendering pipeline.

## Pipeline

- A retained view graph (path identity, dirty flags) evaluates views
  and builds a display list: paths, colors, text, images, effects.
  The display-list module has no SwiftUI dependency.
- Commit diffs the display list into a retained layer tree.
- Content is rasterized only when its content version changes. Each
  layer's drawing is cached as a GPU texture keyed by layer plus
  content version. Plain rectangular layers skip rasterization.
- Scrolling and animation composite cached textures every frame: no
  evaluation, no layout, no rasterization, no texture upload.
  Asserted by compositor counters in tests. A 10,000-row list keeps
  under 900 nodes; median scroll frame 1.6 ms in a debug build.
- Layout is memoized per node by proposal within a pass; dirty flags
  propagate up from changed nodes; unchanged subtrees keep their
  placement. 34 layout cases match Apple's SwiftUI frame-for-frame
  on macOS (LayoutParity tests).
- Blur is GPU halving with linear filtering, about one halving per
  doubling of radius. Color effects are matrices applied to colors
  and decoded images, costing nothing per frame.

## Audit against this runtime (origin/main 7af3199)

The swiftui and coreanimation crates have no content-version layer
raster cache and no display-list commit diff; raster caching exists
only for shadow paths and tiles. A scroll or transform-only frame
therefore has no retained-texture path to composite from.

Adopted: `verify/layer-content-version` — retained layer tree built
from a display list, rasterize only on content-version change,
transform/opacity/scroll composite without rasterizing. Probe:
counters assert a scroll frame performs zero rasterizations and a
content change re-rasterizes exactly the changed layer.
