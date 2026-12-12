//! Content-version layer raster cache: display-list commit diff
//! against a retained layer tree.
//!
//! Model (behavior/architecture oracle: PureSwift/Cacao, MIT;
//! no code copied): a producer (SwiftUI evaluation, a guest
//! CoreAnimation transaction) emits a flat display list whose
//! items carry stable path identity plus a content version.
//! Commit diffs that list against the retained layer tree by
//! identity. A layer whose content version (and raster scale and
//! pixel size) is unchanged keeps its existing raster; only
//! new or changed content is rasterized; removed layers drop
//! their raster and cache entries. Scroll, transform, and
//! opacity are composite-time properties: changing only those
//! produces a new draw list from cached rasters with zero
//! rasterizations.
//!
//! Honest scope: this is the invalidation/cache core. A
//! "rasterization" here records a [`RasterDescriptor`] (identity,
//! version, scale, pixel size, byte estimate) and bumps the
//! counters; it does not draw pixels or upload a GPU texture.
//! GPU texture allocation/upload keyed by `raster_id` is parent
//! wiring, as is feeding this from guest SwiftUI/CoreAnimation
//! dispatch. Plain rectangular layers skip rasterization
//! entirely, matching the oracle: a solid color needs no texture.

use coregraphics::CGRect;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Stable identity of a layer across commits: its structural
/// path in the producer's view/layer tree (e.g. `0/2/1`).
/// Identity, not position in the display list, decides whether
/// a layer is retained, so reordering alone never re-rasterizes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayerIdentity(String);

impl LayerIdentity {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Identity from structural path segments, root first.
    pub fn path(segments: &[u32]) -> Self {
        let mut s = String::new();
        for (i, seg) in segments.iter().enumerate() {
            if i > 0 {
                s.push('/');
            }
            s.push_str(&seg.to_string());
        }
        Self(s)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LayerIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for LayerIdentity {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

/// Producer-supplied content version. The producer bumps it (or
/// changes the content hash) exactly when the layer's drawn
/// content changes; frame/opacity/transform/scroll changes must
/// not bump it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentVersion(pub u64);

/// What a layer draws. Only `Raster` content is rasterized.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerContent {
    /// Solid-color rectangle: composited directly, never
    /// rasterized, whatever its version.
    PlainRect { color: [f32; 4] },
    /// Drawn content (text, path, image, effects). `hash` is a
    /// producer content hash; together with the item's
    /// [`ContentVersion`] it identifies the raster. Either
    /// changing re-rasterizes.
    Raster { hash: u64 },
}

/// One display-list item: a layer's content plus its
/// composite-time geometry. `frame`, `opacity`, `transform`,
/// and `scroll_offset` may change every frame without
/// invalidating the raster; `content`, `version`, `scale`, and
/// the frame's size may not.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayItem {
    pub identity: LayerIdentity,
    pub version: ContentVersion,
    pub content: LayerContent,
    pub frame: CGRect,
    pub opacity: f32,
    /// Column-major 4x4, same layout as [`crate::identity_transform`].
    pub transform: [f32; 16],
    /// Scroll offset applied at composite time: the effective
    /// origin is `frame.origin - scroll_offset`.
    pub scroll_offset: (f32, f32),
    /// Contents scale (raster pixels per point), e.g. 2.0/3.0.
    pub scale: f32,
}

impl DisplayItem {
    pub fn raster(
        identity: impl Into<LayerIdentity>,
        version: u64,
        hash: u64,
        frame: CGRect,
    ) -> Self {
        Self {
            identity: identity.into(),
            version: ContentVersion(version),
            content: LayerContent::Raster { hash },
            frame,
            opacity: 1.0,
            transform: crate::identity_transform(),
            scroll_offset: (0.0, 0.0),
            scale: 1.0,
        }
    }

    pub fn plain_rect(
        identity: impl Into<LayerIdentity>,
        version: u64,
        color: [f32; 4],
        frame: CGRect,
    ) -> Self {
        Self {
            content: LayerContent::PlainRect { color },
            ..Self::raster(identity, version, 0, frame)
        }
    }

    fn pixel_size(&self) -> (u32, u32) {
        let w = (self.frame.size.width * self.scale).ceil();
        let h = (self.frame.size.height * self.scale).ceil();
        (
            if w.is_finite() && w > 0.0 {
                w as u32
            } else {
                0
            },
            if h.is_finite() && h > 0.0 {
                h as u32
            } else {
                0
            },
        )
    }
}

/// Record of one rasterization: the cache value a GPU backend
/// would back with a texture. `raster_id` is stable for as long
/// as the raster is retained or cached, so a backend can key
/// texture lifetime on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterDescriptor {
    pub raster_id: u64,
    pub identity: LayerIdentity,
    pub version: ContentVersion,
    pub hash: u64,
    pub scale_bits: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// RGBA8 byte estimate: `pixel_width * pixel_height * 4`.
    pub byte_len: usize,
}

impl RasterDescriptor {
    pub fn scale(&self) -> f32 {
        f32::from_bits(self.scale_bits)
    }
}

/// Cache key: layer identity + content version + content hash +
/// scale + pixel size. Size is part of the key because a raster
/// drawn for one bounds cannot serve another; a pure position
/// change keeps the same key and therefore the same raster.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RasterKey {
    identity: LayerIdentity,
    version: ContentVersion,
    hash: u64,
    scale_bits: u32,
    pixel_width: u32,
    pixel_height: u32,
}

/// Cumulative counters, exposed for probes. The load-bearing
/// assertion: a scroll/transform/opacity-only frame leaves
/// `rasterizations` unchanged.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompositorCounters {
    pub commits: u64,
    pub composites: u64,
    pub rasterizations: u64,
    pub cache_hits: u64,
    pub layers_retained: u64,
    pub layers_dropped: u64,
    pub plain_rects: u64,
}

/// What one commit did, per layer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitReport {
    /// Layers rasterized by this commit, in display-list order.
    pub rasterized: Vec<LayerIdentity>,
    /// Layers that kept an existing raster (unchanged content,
    /// or a cache hit on reverted content).
    pub retained: Vec<LayerIdentity>,
    /// Layers present before and absent now; rasters dropped.
    pub dropped: Vec<LayerIdentity>,
    pub cache_hits: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommitError {
    DuplicateIdentity(LayerIdentity),
    InvalidScale { identity: LayerIdentity, scale: f32 },
}

impl fmt::Display for CommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateIdentity(id) => {
                write!(f, "duplicate layer identity {id} in display list")
            }
            Self::InvalidScale { identity, scale } => {
                write!(f, "invalid contents scale {scale} for layer {identity}")
            }
        }
    }
}

impl std::error::Error for CommitError {}

/// Composite-time override for one layer: scroll, transform,
/// and/or opacity for a single frame, without a commit. This is
/// the scroll/animation fast path; it cannot rasterize.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CompositeOverride {
    pub scroll_offset: Option<(f32, f32)>,
    pub opacity: Option<f32>,
    pub transform: Option<[f32; 16]>,
}

/// One entry of a composited draw list, back-to-front in
/// display-list order.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawItem {
    pub identity: LayerIdentity,
    /// Cached raster to draw, or `None` for plain rects and
    /// zero-size content.
    pub raster: Option<RasterDescriptor>,
    pub plain_color: Option<[f32; 4]>,
    /// Frame with scroll offset applied.
    pub frame: CGRect,
    pub opacity: f32,
    pub transform: [f32; 16],
}

#[derive(Debug, Clone)]
struct RetainedLayer {
    item: DisplayItem,
    raster: Option<RasterDescriptor>,
}

/// Retained layer tree + raster cache. Feed it display lists
/// with [`Self::commit`]; draw with [`Self::composite`] or
/// [`Self::composite_with`].
#[derive(Debug, Default)]
pub struct ContentVersionCompositor {
    /// Retained layers in last-committed display-list (z) order.
    layers: Vec<RetainedLayer>,
    cache: HashMap<RasterKey, RasterDescriptor>,
    counters: CompositorCounters,
    next_raster_id: u64,
}

impl ContentVersionCompositor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn counters(&self) -> CompositorCounters {
        self.counters
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    pub fn cached_raster_count(&self) -> usize {
        self.cache.len()
    }

    pub fn raster_for(&self, identity: &LayerIdentity) -> Option<&RasterDescriptor> {
        self.layers
            .iter()
            .find(|l| &l.item.identity == identity)
            .and_then(|l| l.raster.as_ref())
    }

    /// Diff `items` against the retained tree by identity and
    /// rasterize only new/changed content. On error the
    /// retained tree is left untouched.
    pub fn commit(&mut self, items: &[DisplayItem]) -> Result<CommitReport, CommitError> {
        let mut seen: HashSet<&LayerIdentity> = HashSet::with_capacity(items.len());
        for item in items {
            if !seen.insert(&item.identity) {
                return Err(CommitError::DuplicateIdentity(item.identity.clone()));
            }
            if !item.scale.is_finite() || item.scale <= 0.0 {
                return Err(CommitError::InvalidScale {
                    identity: item.identity.clone(),
                    scale: item.scale,
                });
            }
        }

        let mut report = CommitReport::default();
        let old: HashMap<LayerIdentity, Option<RasterDescriptor>> = self
            .layers
            .drain(..)
            .map(|l| (l.item.identity, l.raster))
            .collect();

        // Removed layers drop their raster and every cache entry
        // for that identity, so a later re-add re-rasterizes
        // instead of resurrecting a stale texture.
        for identity in old.keys() {
            if !seen.contains(identity) {
                report.dropped.push(identity.clone());
            }
        }
        if !report.dropped.is_empty() {
            let dropped: HashSet<&LayerIdentity> = report.dropped.iter().collect();
            self.cache.retain(|key, _| !dropped.contains(&key.identity));
            self.counters.layers_dropped += report.dropped.len() as u64;
        }

        let mut layers = Vec::with_capacity(items.len());
        for item in items {
            let mut item = item.clone();
            item.opacity = item.opacity.clamp(0.0, 1.0);
            let raster = match item.content {
                LayerContent::PlainRect { .. } => {
                    self.counters.plain_rects += 1;
                    None
                }
                LayerContent::Raster { hash } => {
                    let (pixel_width, pixel_height) = item.pixel_size();
                    if pixel_width == 0 || pixel_height == 0 {
                        None
                    } else {
                        let key = RasterKey {
                            identity: item.identity.clone(),
                            version: item.version,
                            hash,
                            scale_bits: item.scale.to_bits(),
                            pixel_width,
                            pixel_height,
                        };
                        if let Some(cached) = self.cache.get(&key) {
                            // Unchanged content (the common scroll/
                            // animation commit) or reverted content:
                            // keep the existing raster as-is.
                            report.cache_hits += 1;
                            report.retained.push(item.identity.clone());
                            Some(cached.clone())
                        } else {
                            self.next_raster_id += 1;
                            let descriptor = RasterDescriptor {
                                raster_id: self.next_raster_id,
                                identity: item.identity.clone(),
                                version: item.version,
                                hash,
                                scale_bits: item.scale.to_bits(),
                                pixel_width,
                                pixel_height,
                                byte_len: pixel_width as usize * pixel_height as usize * 4,
                            };
                            self.cache.insert(key, descriptor.clone());
                            self.counters.rasterizations += 1;
                            report.rasterized.push(item.identity.clone());
                            Some(descriptor)
                        }
                    }
                }
            };
            layers.push(RetainedLayer { item, raster });
        }

        self.counters.commits += 1;
        self.counters.cache_hits += report.cache_hits;
        self.counters.layers_retained += report.retained.len() as u64;
        self.layers = layers;
        Ok(report)
    }

    /// Draw list from the retained tree as last committed.
    pub fn composite(&mut self) -> Vec<DrawItem> {
        self.composite_with(&[])
    }

    /// Draw list with per-layer scroll/transform/opacity
    /// overrides for this frame. Takes the retained rasters
    /// as-is: zero rasterizations, zero cache lookups, by
    /// construction. Overrides for unknown identities are
    /// ignored; retained state is not mutated.
    pub fn composite_with(
        &mut self,
        overrides: &[(LayerIdentity, CompositeOverride)],
    ) -> Vec<DrawItem> {
        self.counters.composites += 1;
        let overrides: HashMap<&LayerIdentity, &CompositeOverride> =
            overrides.iter().map(|(id, o)| (id, o)).collect();
        self.layers
            .iter()
            .map(|layer| {
                let item = &layer.item;
                let over = overrides.get(&item.identity).copied();
                let scroll = over
                    .and_then(|o| o.scroll_offset)
                    .unwrap_or(item.scroll_offset);
                let mut frame = item.frame;
                frame.origin.x -= scroll.0;
                frame.origin.y -= scroll.1;
                DrawItem {
                    identity: item.identity.clone(),
                    raster: layer.raster.clone(),
                    plain_color: match item.content {
                        LayerContent::PlainRect { color } => Some(color),
                        LayerContent::Raster { .. } => None,
                    },
                    frame,
                    opacity: over
                        .and_then(|o| o.opacity)
                        .unwrap_or(item.opacity)
                        .clamp(0.0, 1.0),
                    transform: over.and_then(|o| o.transform).unwrap_or(item.transform),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(x: f32, y: f32) -> CGRect {
        CGRect::new(x, y, 100.0, 50.0)
    }

    fn list() -> Vec<DisplayItem> {
        vec![
            DisplayItem::plain_rect("0", 1, [1.0, 0.0, 0.0, 1.0], frame(0.0, 0.0)),
            DisplayItem::raster("0/0", 1, 11, frame(0.0, 0.0)),
            DisplayItem::raster("0/1", 1, 22, frame(0.0, 50.0)),
            DisplayItem::raster("0/2", 1, 33, frame(0.0, 100.0)),
        ]
    }

    fn raster_ids(draw: &[DrawItem]) -> Vec<Option<u64>> {
        draw.iter()
            .map(|d| d.raster.as_ref().map(|r| r.raster_id))
            .collect()
    }

    #[test]
    fn first_commit_rasterizes_each_content_layer_once() {
        let mut c = ContentVersionCompositor::new();
        let report = c.commit(&list()).unwrap();
        assert_eq!(report.rasterized.len(), 3);
        assert!(report.retained.is_empty());
        assert!(report.dropped.is_empty());
        assert_eq!(c.counters().rasterizations, 3);
        assert_eq!(c.counters().plain_rects, 1);
        let draw = c.composite();
        assert_eq!(draw.len(), 4);
        assert_eq!(draw[0].plain_color, Some([1.0, 0.0, 0.0, 1.0]));
        assert!(draw[0].raster.is_none());
        // Distinct raster per content layer, sized at scale 1.
        let ids = raster_ids(&draw);
        assert_eq!(ids[1..], [Some(1), Some(2), Some(3)]);
        let r = draw[1].raster.as_ref().unwrap();
        assert_eq!(
            (r.pixel_width, r.pixel_height, r.byte_len),
            (100, 50, 20_000)
        );
    }

    #[test]
    fn identical_recommit_rasterizes_zero() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let before = raster_ids(&c.composite());
        let report = c.commit(&list()).unwrap();
        assert!(report.rasterized.is_empty());
        assert_eq!(report.retained.len(), 3);
        assert_eq!(report.cache_hits, 3);
        assert_eq!(c.counters().rasterizations, 3);
        assert_eq!(raster_ids(&c.composite()), before);
    }

    #[test]
    fn scroll_transform_opacity_only_frame_rasterizes_zero() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let before = raster_ids(&c.composite());

        // Fast path: composite-time overrides, no commit at all.
        let draw = c.composite_with(&[(
            LayerIdentity::from("0/1"),
            CompositeOverride {
                scroll_offset: Some((0.0, 120.0)),
                opacity: Some(0.5),
                transform: Some(crate::translation_transform(4.0, 8.0)),
            },
        )]);
        assert_eq!(c.counters().rasterizations, 3);
        assert_eq!(raster_ids(&draw), before);
        assert_eq!(draw[2].frame.origin.y, 50.0 - 120.0);
        assert_eq!(draw[2].opacity, 0.5);
        assert_eq!(draw[2].transform[12], 4.0);
        // Retained state untouched by the override.
        assert_eq!(c.composite()[2].frame.origin.y, 50.0);

        // Same via a commit that changes only geometry/opacity.
        let mut moved = list();
        for item in &mut moved {
            item.frame.origin.y -= 200.0;
            item.opacity = 0.25;
            item.scroll_offset = (0.0, 200.0);
            item.transform = crate::scale_transform(1.5, 1.5);
        }
        let report = c.commit(&moved).unwrap();
        assert!(report.rasterized.is_empty());
        assert_eq!(c.counters().rasterizations, 3);
        assert_eq!(raster_ids(&c.composite()), before);
    }

    #[test]
    fn one_content_change_rerasterizes_exactly_that_layer() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let before = raster_ids(&c.composite());
        let mut changed = list();
        changed[2].version = ContentVersion(2);
        changed[2].content = LayerContent::Raster { hash: 99 };
        let report = c.commit(&changed).unwrap();
        assert_eq!(report.rasterized, vec![LayerIdentity::from("0/1")]);
        assert_eq!(report.retained.len(), 2);
        assert_eq!(c.counters().rasterizations, 4);
        let after = raster_ids(&c.composite());
        assert_eq!(after[1], before[1]);
        assert_ne!(after[2], before[2]);
        assert_eq!(after[3], before[3]);
    }

    #[test]
    fn reverted_content_is_a_cache_hit_not_a_rasterization() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let original = c.raster_for(&LayerIdentity::from("0/0")).unwrap().raster_id;
        let mut changed = list();
        changed[1].version = ContentVersion(2);
        c.commit(&changed).unwrap();
        let report = c.commit(&list()).unwrap();
        assert!(report.rasterized.is_empty());
        assert_eq!(
            c.raster_for(&LayerIdentity::from("0/0")).unwrap().raster_id,
            original
        );
    }

    #[test]
    fn removing_a_layer_drops_it_and_its_cache() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let mut smaller = list();
        smaller.remove(2); // drop 0/1
        let report = c.commit(&smaller).unwrap();
        assert_eq!(report.dropped, vec![LayerIdentity::from("0/1")]);
        assert!(report.rasterized.is_empty());
        assert_eq!(c.layer_count(), 3);
        assert_eq!(c.counters().layers_dropped, 1);
        assert!(c.raster_for(&LayerIdentity::from("0/1")).is_none());
        // Re-adding the same content re-rasterizes: the cache
        // entry was dropped with the layer.
        let report = c.commit(&list()).unwrap();
        assert_eq!(report.rasterized, vec![LayerIdentity::from("0/1")]);
    }

    #[test]
    fn scale_change_rerasterizes_at_new_pixel_size() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let mut scaled = list();
        scaled[1].scale = 2.0;
        let report = c.commit(&scaled).unwrap();
        assert_eq!(report.rasterized, vec![LayerIdentity::from("0/0")]);
        let r = c.raster_for(&LayerIdentity::from("0/0")).unwrap();
        assert_eq!((r.pixel_width, r.pixel_height), (200, 100));
        assert_eq!(r.scale(), 2.0);
        // Scaling back hits the original cache entry.
        let report = c.commit(&list()).unwrap();
        assert!(report.rasterized.is_empty());
    }

    #[test]
    fn reorder_and_resize_semantics() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        // Reorder alone: identity decides retention, z-order
        // follows the new list, nothing re-rasterizes.
        let mut reordered = list();
        reordered.swap(1, 3);
        let report = c.commit(&reordered).unwrap();
        assert!(report.rasterized.is_empty());
        let draw = c.composite();
        assert_eq!(draw[1].identity.as_str(), "0/2");
        assert_eq!(draw[3].identity.as_str(), "0/0");
        // A bounds-size change cannot reuse the old raster.
        let mut resized = reordered.clone();
        resized[1].frame.size.width = 120.0;
        let report = c.commit(&resized).unwrap();
        assert_eq!(report.rasterized, vec![LayerIdentity::from("0/2")]);
    }

    #[test]
    fn invalid_commits_leave_the_tree_untouched() {
        let mut c = ContentVersionCompositor::new();
        c.commit(&list()).unwrap();
        let mut dup = list();
        dup.push(DisplayItem::raster("0/0", 9, 9, frame(0.0, 0.0)));
        assert!(matches!(
            c.commit(&dup),
            Err(CommitError::DuplicateIdentity(_))
        ));
        let mut bad_scale = list();
        bad_scale[1].scale = 0.0;
        assert!(matches!(
            c.commit(&bad_scale),
            Err(CommitError::InvalidScale { .. })
        ));
        assert_eq!(c.layer_count(), 4);
        assert_eq!(c.counters().rasterizations, 3);
        assert_eq!(c.counters().commits, 1);
    }

    #[test]
    fn zero_size_content_and_path_identity() {
        let mut c = ContentVersionCompositor::new();
        let items = vec![DisplayItem::raster(
            LayerIdentity::path(&[0, 2, 1]),
            1,
            7,
            CGRect::new(0.0, 0.0, 0.0, 50.0),
        )];
        assert_eq!(items[0].identity.as_str(), "0/2/1");
        let report = c.commit(&items).unwrap();
        assert!(report.rasterized.is_empty());
        assert!(c.composite()[0].raster.is_none());
    }
}
