//! CARenderer-style update-region and scheduling core.
//!
//! Semantics follow the QuartzCore `CARenderer` contract as
//! recorded in `docs/reference/opencoreanimation.md`
//! (OpenCoreAnimation, MIT, oracle only; no code copied):
//! automatic update regions cover old and new extents plus
//! overflowing descendants, active animations / unprocessed
//! terminal frames / effects conservatively invalidate the
//! destination bounds, `next_frame_time` lets a scheduler
//! sleep until work exists, clean static trees skip
//! submission while a manual render stays unconditional, and
//! a submission acknowledges only the generation it began
//! with.
//!
//! This is a pure core over layer extent/state inputs. It
//! does not composite anything and does not depend on the
//! damage-present / damage-tiles / surface-repaint slices.
//!
//! Integration seam for the parent publish step:
//! - Guest dispatch (`CARenderer` in android-bridge) maps
//!   `beginFrameAtTime:timeStamp:` / `addUpdateRect:` /
//!   `render` / `endFrame` / `nextFrameTime` onto
//!   [`RendererCore::begin_frame`],
//!   [`RendererCore::set_explicit_update_regions`],
//!   [`RendererCore::render`], [`RendererCore::end_frame`],
//!   and [`RendererCore::next_frame_time`].
//! - The present path feeds [`snapshot_tree`] (or its own
//!   flattened nodes) plus [`AnimationTiming`] values each
//!   frame, and uses [`FramePlan::regions`] as the damage
//!   list for the surface repaint / tile layers below it.
//! - Layer transforms are not folded into extents here; a
//!   caller with transformed layers must supply frames that
//!   already bound the transformed content, or extend
//!   [`LayerNodeInput`] when wiring the real tree.

use crate::{CALayer, LayerId};
use coregraphics::CGRect;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Effect state that forces conservative invalidation.
/// Accepted as an input so callers whose layer type does
/// not track every flag can still drive the core.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EffectFlags {
    pub shadow: bool,
    pub filter: bool,
    pub mask: bool,
    pub group_opacity: bool,
}

impl EffectFlags {
    pub fn any(&self) -> bool {
        self.shadow || self.filter || self.mask || self.group_opacity
    }
}

/// One flattened layer for a frame. `frame` is in parent
/// coordinates (root nodes: destination coordinates);
/// absolute extents accumulate ancestor origins minus
/// ancestor `bounds_origin`, so a descendant overflowing
/// its parent still contributes its full extent.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerNodeInput {
    pub id: LayerId,
    pub parent: Option<LayerId>,
    pub frame: CGRect,
    pub bounds_origin: (f32, f32),
    pub hidden: bool,
    pub effects: EffectFlags,
    /// Caller-bumped content revision. A change with no
    /// geometry change still invalidates the extent.
    pub content_revision: u64,
}

impl LayerNodeInput {
    pub fn new(id: LayerId, parent: Option<LayerId>, frame: CGRect) -> Self {
        Self {
            id,
            parent,
            frame,
            bounds_origin: (0.0, 0.0),
            hidden: false,
            effects: EffectFlags::default(),
            content_revision: 0,
        }
    }
}

/// Flatten a real [`CALayer`] tree into core inputs,
/// deriving effect flags from the fields the layer type
/// already carries.
pub fn snapshot_tree(root: &CALayer) -> Vec<LayerNodeInput> {
    fn walk(layer: &CALayer, parent: Option<LayerId>, out: &mut Vec<LayerNodeInput>) {
        out.push(LayerNodeInput {
            id: layer.id,
            parent,
            frame: layer.frame,
            bounds_origin: (layer.bounds_origin.x, layer.bounds_origin.y),
            hidden: layer.hidden,
            effects: EffectFlags {
                shadow: layer.shadow_opacity > 0.0,
                filter: !layer.filters.is_empty()
                    || !layer.background_filters.is_empty()
                    || layer.compositing_filter.is_some(),
                mask: layer.mask.is_some(),
                group_opacity: layer.allows_group_opacity && layer.opacity < 1.0,
            },
            content_revision: 0,
        });
        for child in &layer.sublayers {
            walk(child, Some(layer.id), out);
        }
    }
    let mut out = Vec::new();
    walk(root, None, &mut out);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationState {
    /// Begins in the future; no work until `begin_time`.
    Future,
    Active,
    /// Paused. Once its committed state has been drawn it
    /// does not keep the tree dirty.
    Paused,
}

/// Animation lifecycle input for scheduling and
/// conservative invalidation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationTiming {
    pub begin_time: f64,
    pub end_time: f64,
    pub state: AnimationState,
    /// The animation finished but its terminal frame has
    /// not been drawn yet. `Some(t)` is when that frame
    /// became due.
    pub terminal_frame_due: Option<f64>,
}

impl AnimationTiming {
    pub fn active(begin_time: f64, end_time: f64) -> Self {
        Self {
            begin_time,
            end_time,
            state: AnimationState::Active,
            terminal_frame_due: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderDecision {
    /// Clean static tree: no submission, zero regions.
    Skip,
    /// Automatic (or explicit) update regions apply.
    Render,
    /// Manual render request: unconditional.
    Force,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramePlan {
    pub decision: RenderDecision,
    /// Update regions in destination coordinates, clipped
    /// to the destination bounds, merged where they touch.
    pub regions: Vec<CGRect>,
    pub media_time: f64,
    /// Generation this frame began with; the only one its
    /// submission may acknowledge.
    pub generation: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndReport {
    pub acknowledged_generation: u64,
    /// A mutation arrived after this frame began (or the
    /// tree moved on), so the next frame is still dirty.
    pub still_dirty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererError {
    FrameAlreadyBegun,
    NoFrameBegun,
    DoubleRender,
    EndBeforeRender,
    InvalidMediaTime,
    InvalidTree(String),
}

impl fmt::Display for RendererError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FrameAlreadyBegun => write!(f, "begin_frame while a frame is already begun"),
            Self::NoFrameBegun => write!(f, "no frame begun"),
            Self::DoubleRender => write!(f, "render called twice in one frame"),
            Self::EndBeforeRender => write!(f, "end_frame before render"),
            Self::InvalidMediaTime => write!(f, "media time is not finite"),
            Self::InvalidTree(why) => write!(f, "invalid layer tree: {why}"),
        }
    }
}

impl std::error::Error for RendererError {}

/// Smallest rect covering both inputs.
pub fn union_rect(a: CGRect, b: CGRect) -> CGRect {
    let x = a.x().min(b.x());
    let y = a.y().min(b.y());
    CGRect::new(
        x,
        y,
        a.max_x().max(b.max_x()) - x,
        a.max_y().max(b.max_y()) - y,
    )
}

fn clip_rect(r: CGRect, bounds: CGRect) -> Option<CGRect> {
    if !r.x().is_finite() || !r.y().is_finite() || !r.width().is_finite() || !r.height().is_finite()
    {
        return None;
    }
    let x = r.x().max(bounds.x());
    let y = r.y().max(bounds.y());
    let max_x = r.max_x().min(bounds.max_x());
    let max_y = r.max_y().min(bounds.max_y());
    if max_x <= x || max_y <= y {
        None
    } else {
        Some(CGRect::new(x, y, max_x - x, max_y - y))
    }
}

/// Clip to `bounds`, drop empties, and merge rects that
/// intersect or touch into their bounding union.
pub fn merge_regions(regions: Vec<CGRect>, bounds: CGRect) -> Vec<CGRect> {
    let mut merged: Vec<CGRect> = Vec::new();
    for r in regions {
        let Some(mut r) = clip_rect(r, bounds) else {
            continue;
        };
        let mut i = 0;
        while i < merged.len() {
            let m = merged[i];
            let touches = r.x() <= m.max_x()
                && m.x() <= r.max_x()
                && r.y() <= m.max_y()
                && m.y() <= r.max_y();
            if touches {
                r = union_rect(r, m);
                merged.swap_remove(i);
                i = 0;
            } else {
                i += 1;
            }
        }
        merged.push(r);
    }
    merged.sort_by(|a, b| {
        a.y()
            .partial_cmp(&b.y())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.x()
                    .partial_cmp(&b.x())
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    merged
}

#[derive(Debug, Clone, PartialEq)]
struct SubmittedNode {
    /// Absolute extent, `None` when effectively hidden.
    extent: Option<CGRect>,
    effects: EffectFlags,
    content_revision: u64,
}

struct OpenFrame {
    plan: FramePlan,
    snapshot: HashMap<LayerId, SubmittedNode>,
    rendered: bool,
    /// Dirty marks this frame began with; only these may
    /// be cleared by its submission.
    began_dirty_ids: HashMap<LayerId, u64>,
    began_unknown_dirty: bool,
}

pub struct RendererCore {
    destination_bounds: CGRect,
    generation: u64,
    acknowledged_generation: u64,
    submitted: HashMap<LayerId, SubmittedNode>,
    has_submitted: bool,
    /// Layer -> generation of its latest dirty mark.
    dirty_ids: HashMap<LayerId, u64>,
    unknown_dirty: bool,
    explicit_regions: Option<Vec<CGRect>>,
    animations: Vec<AnimationTiming>,
    open: Option<OpenFrame>,
}

impl RendererCore {
    pub fn new(destination_bounds: CGRect) -> Self {
        Self {
            destination_bounds,
            generation: 0,
            acknowledged_generation: 0,
            submitted: HashMap::new(),
            has_submitted: false,
            dirty_ids: HashMap::new(),
            unknown_dirty: false,
            explicit_regions: None,
            animations: Vec::new(),
            open: None,
        }
    }

    pub fn destination_bounds(&self) -> CGRect {
        self.destination_bounds
    }

    pub fn set_destination_bounds(&mut self, bounds: CGRect) {
        if bounds != self.destination_bounds {
            self.destination_bounds = bounds;
            self.note_mutation();
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Record a mutation whose extent the core cannot see
    /// (contents swap, paint change). Conservatively
    /// invalidates the destination bounds next frame.
    pub fn note_mutation(&mut self) {
        self.generation += 1;
        self.unknown_dirty = true;
    }

    /// Record a mutation confined to one layer's extent.
    pub fn mark_dirty(&mut self, id: LayerId) {
        self.generation += 1;
        self.dirty_ids.insert(id, self.generation);
    }

    /// Explicit update regions for the next begun frame,
    /// overriding the automatic computation. Consumed by
    /// that frame's `end_frame`. An empty vec is an
    /// explicit "nothing to update" and still renders
    /// (the caller asserted the regions).
    pub fn set_explicit_update_regions(&mut self, regions: Option<Vec<CGRect>>) {
        self.explicit_regions = regions;
    }

    /// Publish current animation timings outside a frame
    /// so `next_frame_time` can schedule against them.
    pub fn set_animations(&mut self, animations: Vec<AnimationTiming>) {
        self.animations = animations;
    }

    fn resolve(nodes: &[LayerNodeInput]) -> Result<HashMap<LayerId, SubmittedNode>, RendererError> {
        let by_id: HashMap<LayerId, &LayerNodeInput> = nodes.iter().map(|n| (n.id, n)).collect();
        if by_id.len() != nodes.len() {
            return Err(RendererError::InvalidTree("duplicate layer id".into()));
        }
        fn absolute(
            node: &LayerNodeInput,
            by_id: &HashMap<LayerId, &LayerNodeInput>,
            depth: usize,
        ) -> Result<(CGRect, bool), RendererError> {
            if depth > by_id.len() {
                return Err(RendererError::InvalidTree("parent cycle".into()));
            }
            match node.parent {
                None => Ok((node.frame, !node.hidden)),
                Some(parent_id) => {
                    let parent = by_id.get(&parent_id).ok_or_else(|| {
                        RendererError::InvalidTree(format!("missing parent {parent_id:?}"))
                    })?;
                    let (parent_abs, parent_visible) = absolute(parent, by_id, depth + 1)?;
                    let frame = CGRect::new(
                        parent_abs.x() - parent.bounds_origin.0 + node.frame.x(),
                        parent_abs.y() - parent.bounds_origin.1 + node.frame.y(),
                        node.frame.width(),
                        node.frame.height(),
                    );
                    Ok((frame, parent_visible && !node.hidden))
                }
            }
        }
        let mut out = HashMap::with_capacity(nodes.len());
        for node in nodes {
            let (extent, visible) = absolute(node, &by_id, 0)?;
            out.insert(
                node.id,
                SubmittedNode {
                    extent: visible.then_some(extent),
                    effects: node.effects,
                    content_revision: node.content_revision,
                },
            );
        }
        Ok(out)
    }

    pub fn begin_frame(
        &mut self,
        media_time: f64,
        nodes: &[LayerNodeInput],
        animations: Vec<AnimationTiming>,
    ) -> Result<FramePlan, RendererError> {
        self.begin(media_time, nodes, animations, false)
    }

    /// Manual render: unconditional, even on a clean tree.
    pub fn begin_frame_forced(
        &mut self,
        media_time: f64,
        nodes: &[LayerNodeInput],
        animations: Vec<AnimationTiming>,
    ) -> Result<FramePlan, RendererError> {
        self.begin(media_time, nodes, animations, true)
    }

    fn begin(
        &mut self,
        media_time: f64,
        nodes: &[LayerNodeInput],
        animations: Vec<AnimationTiming>,
        forced: bool,
    ) -> Result<FramePlan, RendererError> {
        if self.open.is_some() {
            return Err(RendererError::FrameAlreadyBegun);
        }
        if !media_time.is_finite() {
            return Err(RendererError::InvalidMediaTime);
        }
        let snapshot = Self::resolve(nodes)?;
        self.animations = animations;

        let active = self
            .animations
            .iter()
            .any(|a| a.state == AnimationState::Active);
        let terminal_pending = self
            .animations
            .iter()
            .any(|a| a.terminal_frame_due.is_some());
        let effects_present = snapshot
            .values()
            .any(|n| n.extent.is_some() && n.effects.any());

        // Automatic regions: union of old and new extents
        // for every added / removed / moved / resized /
        // re-shown / content-changed layer.
        let mut regions: Vec<CGRect> = Vec::new();
        let mut tree_changed = !self.has_submitted;
        let ids: HashSet<LayerId> = snapshot
            .keys()
            .chain(self.submitted.keys())
            .copied()
            .collect();
        for id in ids {
            let old = self.submitted.get(&id);
            let new = snapshot.get(&id);
            let changed = match (old, new) {
                (Some(o), Some(n)) => {
                    o.extent != n.extent
                        || o.effects != n.effects
                        || o.content_revision != n.content_revision
                }
                _ => true,
            };
            if changed {
                tree_changed = true;
                if let Some(extent) = old.and_then(|o| o.extent) {
                    regions.push(extent);
                }
                if let Some(extent) = new.and_then(|n| n.extent) {
                    regions.push(extent);
                }
            }
        }
        // Marked-dirty layers invalidate their extent even
        // with no snapshot-visible change.
        for id in self.dirty_ids.keys() {
            match snapshot.get(id).and_then(|n| n.extent) {
                Some(extent) => regions.push(extent),
                // Unknown or hidden: extent unknowable.
                None => regions.push(self.destination_bounds),
            }
        }

        let dirty = tree_changed
            || !self.dirty_ids.is_empty()
            || self.unknown_dirty
            || self.generation != self.acknowledged_generation;

        let (decision, regions) = if let Some(explicit) = &self.explicit_regions {
            let decision = if forced {
                RenderDecision::Force
            } else {
                RenderDecision::Render
            };
            (
                decision,
                merge_regions(explicit.clone(), self.destination_bounds),
            )
        } else if forced {
            (
                RenderDecision::Force,
                merge_regions(vec![self.destination_bounds], self.destination_bounds),
            )
        } else if !dirty && !active && !terminal_pending {
            // Clean static tree (future/paused animations
            // included): skip submission entirely.
            (RenderDecision::Skip, Vec::new())
        } else if active || terminal_pending || self.unknown_dirty || (effects_present && dirty) {
            // Conservative: animations, terminal frames,
            // unseen mutations, and effects invalidate the
            // whole destination.
            (
                RenderDecision::Render,
                merge_regions(vec![self.destination_bounds], self.destination_bounds),
            )
        } else {
            (
                RenderDecision::Render,
                merge_regions(regions, self.destination_bounds),
            )
        };

        let plan = FramePlan {
            decision,
            regions,
            media_time,
            generation: self.generation,
        };
        self.open = Some(OpenFrame {
            plan: plan.clone(),
            snapshot,
            rendered: false,
            began_dirty_ids: self.dirty_ids.clone(),
            began_unknown_dirty: self.unknown_dirty,
        });
        Ok(plan)
    }

    /// Update regions of the open frame.
    pub fn update_regions(&self) -> Result<&[CGRect], RendererError> {
        self.open
            .as_ref()
            .map(|f| f.plan.regions.as_slice())
            .ok_or(RendererError::NoFrameBegun)
    }

    pub fn render(&mut self) -> Result<(), RendererError> {
        let frame = self.open.as_mut().ok_or(RendererError::NoFrameBegun)?;
        if frame.rendered {
            return Err(RendererError::DoubleRender);
        }
        frame.rendered = true;
        Ok(())
    }

    pub fn end_frame(&mut self) -> Result<EndReport, RendererError> {
        let frame = self.open.take().ok_or(RendererError::NoFrameBegun)?;
        if frame.plan.decision != RenderDecision::Skip && !frame.rendered {
            // Put it back: the caller can still render.
            self.open = Some(frame);
            return Err(RendererError::EndBeforeRender);
        }
        self.explicit_regions = None;
        if frame.plan.decision == RenderDecision::Skip {
            return Ok(EndReport {
                acknowledged_generation: self.acknowledged_generation,
                still_dirty: false,
            });
        }
        // Acknowledge only what this frame began with. A
        // mutation during/after submission bumped the
        // generation and added fresh dirty marks; those
        // survive for the next frame.
        self.submitted = frame.snapshot;
        self.has_submitted = true;
        self.acknowledged_generation = frame.plan.generation;
        // Clear only marks this frame began with; a mark
        // re-stamped during the frame carries a newer
        // generation and survives.
        for (id, mark_generation) in &frame.began_dirty_ids {
            if self.dirty_ids.get(id) == Some(mark_generation) {
                self.dirty_ids.remove(id);
            }
        }
        if frame.began_unknown_dirty && self.generation == frame.plan.generation {
            self.unknown_dirty = false;
        }
        // Terminal frames drawn by this submission are no
        // longer pending for scheduling purposes.
        for animation in &mut self.animations {
            animation.terminal_frame_due = None;
        }
        Ok(EndReport {
            acknowledged_generation: frame.plan.generation,
            still_dirty: self.generation != frame.plan.generation
                || !self.dirty_ids.is_empty()
                || self.unknown_dirty,
        })
    }

    /// Earliest time at which work exists: a pending
    /// mutation (now), a future animation's begin, an
    /// active animation's completion, or a terminal
    /// frame's due time. `None` when clean and static, so
    /// the scheduler can sleep.
    pub fn next_frame_time(&self, now: f64) -> Option<f64> {
        let mut earliest: Option<f64> = None;
        let mut consider = |t: f64| {
            if t.is_finite() {
                earliest = Some(earliest.map_or(t, |e: f64| e.min(t)));
            }
        };
        if self.unknown_dirty
            || !self.dirty_ids.is_empty()
            || self.generation != self.acknowledged_generation
        {
            consider(now);
        }
        for animation in &self.animations {
            if let Some(due) = animation.terminal_frame_due {
                consider(due);
            }
            match animation.state {
                AnimationState::Future => consider(animation.begin_time),
                AnimationState::Active => {
                    if animation.end_time > now {
                        consider(animation.end_time);
                    } else if animation.terminal_frame_due.is_none() {
                        // Past its end with no terminal frame
                        // recorded: completion work is due.
                        consider(now);
                    }
                }
                AnimationState::Paused => {}
            }
        }
        earliest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> CGRect {
        CGRect::new(0.0, 0.0, 400.0, 800.0)
    }

    fn node(id: u32, parent: Option<u32>, frame: CGRect) -> LayerNodeInput {
        LayerNodeInput::new(LayerId(id), parent.map(LayerId), frame)
    }

    fn root_and_child(child_frame: CGRect) -> Vec<LayerNodeInput> {
        vec![node(1, None, bounds()), node(2, Some(1), child_frame)]
    }

    /// Submit one frame fully and assert it rendered.
    fn submit(core: &mut RendererCore, t: f64, nodes: &[LayerNodeInput]) -> FramePlan {
        let plan = core.begin_frame(t, nodes, Vec::new()).unwrap();
        if plan.decision != RenderDecision::Skip {
            core.render().unwrap();
        }
        core.end_frame().unwrap();
        plan
    }

    fn covers(regions: &[CGRect], r: CGRect) -> bool {
        regions.iter().any(|region| {
            region.x() <= r.x()
                && region.y() <= r.y()
                && region.max_x() >= r.max_x()
                && region.max_y() >= r.max_y()
        })
    }

    #[test]
    fn move_unions_old_and_new_extents() {
        let mut core = RendererCore::new(bounds());
        submit(
            &mut core,
            0.0,
            &root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0)),
        );
        let plan = submit(
            &mut core,
            1.0,
            &root_and_child(CGRect::new(200.0, 300.0, 50.0, 50.0)),
        );
        assert_eq!(plan.decision, RenderDecision::Render);
        assert!(
            covers(&plan.regions, CGRect::new(10.0, 10.0, 50.0, 50.0)),
            "old extent"
        );
        assert!(
            covers(&plan.regions, CGRect::new(200.0, 300.0, 50.0, 50.0)),
            "new extent"
        );
        assert!(!covers(&plan.regions, bounds()), "not full destination");
    }

    #[test]
    fn resize_unions_old_and_new_extents() {
        let mut core = RendererCore::new(bounds());
        submit(
            &mut core,
            0.0,
            &root_and_child(CGRect::new(10.0, 10.0, 100.0, 100.0)),
        );
        // Shrink: the vacated ring must be repainted.
        let plan = submit(
            &mut core,
            1.0,
            &root_and_child(CGRect::new(10.0, 10.0, 40.0, 40.0)),
        );
        assert!(covers(&plan.regions, CGRect::new(10.0, 10.0, 100.0, 100.0)));
    }

    #[test]
    fn removal_leaves_no_stale_region() {
        let mut core = RendererCore::new(bounds());
        submit(
            &mut core,
            0.0,
            &root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0)),
        );
        let plan = submit(&mut core, 1.0, &[node(1, None, bounds())]);
        assert_eq!(plan.decision, RenderDecision::Render);
        assert!(covers(&plan.regions, CGRect::new(10.0, 10.0, 50.0, 50.0)));
        // And the frame after removal is clean again.
        let plan = submit(&mut core, 2.0, &[node(1, None, bounds())]);
        assert_eq!(plan.decision, RenderDecision::Skip);
        assert!(plan.regions.is_empty());
    }

    #[test]
    fn hide_and_show_invalidate_extent() {
        let mut core = RendererCore::new(bounds());
        submit(
            &mut core,
            0.0,
            &root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0)),
        );
        let mut hidden = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        hidden[1].hidden = true;
        let plan = submit(&mut core, 1.0, &hidden);
        assert!(covers(&plan.regions, CGRect::new(10.0, 10.0, 50.0, 50.0)));
        let plan = submit(
            &mut core,
            2.0,
            &root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0)),
        );
        assert!(covers(&plan.regions, CGRect::new(10.0, 10.0, 50.0, 50.0)));
    }

    #[test]
    fn overflowing_descendant_contributes_full_extent() {
        let mut core = RendererCore::new(bounds());
        // Parent is 100x100 at origin; child overflows to
        // x=300, well outside the parent's bounds.
        let tree = |child_x: f32| {
            vec![
                node(1, None, CGRect::new(0.0, 0.0, 100.0, 100.0)),
                node(2, Some(1), CGRect::new(child_x, 10.0, 80.0, 40.0)),
            ]
        };
        submit(&mut core, 0.0, &tree(220.0));
        let plan = submit(&mut core, 1.0, &tree(20.0));
        assert!(
            covers(&plan.regions, CGRect::new(220.0, 10.0, 80.0, 40.0)),
            "old overflow"
        );
        assert!(
            covers(&plan.regions, CGRect::new(20.0, 10.0, 80.0, 40.0)),
            "new extent"
        );
    }

    #[test]
    fn explicit_regions_override_automatic() {
        let mut core = RendererCore::new(bounds());
        submit(
            &mut core,
            0.0,
            &root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0)),
        );
        core.set_explicit_update_regions(Some(vec![CGRect::new(5.0, 5.0, 20.0, 20.0)]));
        let plan = submit(
            &mut core,
            1.0,
            &root_and_child(CGRect::new(200.0, 200.0, 50.0, 50.0)),
        );
        assert_eq!(plan.regions, vec![CGRect::new(5.0, 5.0, 20.0, 20.0)]);
        // Consumed: next identical frame skips.
        let plan = submit(
            &mut core,
            2.0,
            &root_and_child(CGRect::new(200.0, 200.0, 50.0, 50.0)),
        );
        assert_eq!(plan.decision, RenderDecision::Skip);
    }

    #[test]
    fn active_animation_invalidates_destination() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        let plan = core
            .begin_frame(1.0, &tree, vec![AnimationTiming::active(0.5, 2.0)])
            .unwrap();
        assert_eq!(plan.decision, RenderDecision::Render);
        assert_eq!(plan.regions, vec![bounds()]);
        core.render().unwrap();
        core.end_frame().unwrap();
    }

    #[test]
    fn terminal_frame_invalidates_destination() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        let terminal = AnimationTiming {
            begin_time: 0.0,
            end_time: 1.0,
            state: AnimationState::Paused,
            terminal_frame_due: Some(1.0),
        };
        let plan = core.begin_frame(1.0, &tree, vec![terminal]).unwrap();
        assert_eq!(plan.decision, RenderDecision::Render);
        assert_eq!(plan.regions, vec![bounds()]);
        core.render().unwrap();
        core.end_frame().unwrap();
        // Terminal frame drawn: scheduler can sleep.
        assert_eq!(core.next_frame_time(1.0), None);
    }

    #[test]
    fn effects_invalidate_destination_on_change() {
        for effects in [
            EffectFlags {
                shadow: true,
                ..Default::default()
            },
            EffectFlags {
                filter: true,
                ..Default::default()
            },
            EffectFlags {
                mask: true,
                ..Default::default()
            },
            EffectFlags {
                group_opacity: true,
                ..Default::default()
            },
        ] {
            let mut core = RendererCore::new(bounds());
            let mut tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
            tree[1].effects = effects;
            submit(&mut core, 0.0, &tree);
            // Clean static effect tree still skips.
            let plan = submit(&mut core, 1.0, &tree);
            assert_eq!(plan.decision, RenderDecision::Skip);
            // A small move with effects present repaints all.
            tree[1].frame = CGRect::new(12.0, 10.0, 50.0, 50.0);
            let plan = submit(&mut core, 2.0, &tree);
            assert_eq!(plan.regions, vec![bounds()], "effects {effects:?}");
        }
    }

    #[test]
    fn unseen_mutation_invalidates_destination() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        core.note_mutation();
        let plan = submit(&mut core, 1.0, &tree);
        assert_eq!(plan.regions, vec![bounds()]);
        let plan = submit(&mut core, 2.0, &tree);
        assert_eq!(plan.decision, RenderDecision::Skip);
    }

    #[test]
    fn marked_dirty_layer_invalidates_only_its_extent() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        core.mark_dirty(LayerId(2));
        let plan = submit(&mut core, 1.0, &tree);
        assert_eq!(plan.regions, vec![CGRect::new(10.0, 10.0, 50.0, 50.0)]);
    }

    #[test]
    fn content_revision_change_invalidates_extent() {
        let mut core = RendererCore::new(bounds());
        let mut tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        tree[1].content_revision = 1;
        let plan = submit(&mut core, 1.0, &tree);
        assert_eq!(plan.regions, vec![CGRect::new(10.0, 10.0, 50.0, 50.0)]);
    }

    #[test]
    fn next_frame_time_animation_end_and_future_begin() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        assert_eq!(core.next_frame_time(0.0), None, "clean static sleeps");
        core.set_animations(vec![
            AnimationTiming::active(0.0, 3.0),
            AnimationTiming {
                begin_time: 5.0,
                end_time: 6.0,
                state: AnimationState::Future,
                terminal_frame_due: None,
            },
        ]);
        assert_eq!(
            core.next_frame_time(1.0),
            Some(3.0),
            "earliest is active end"
        );
        core.set_animations(vec![AnimationTiming {
            begin_time: 5.0,
            end_time: 6.0,
            state: AnimationState::Future,
            terminal_frame_due: None,
        }]);
        assert_eq!(core.next_frame_time(1.0), Some(5.0), "future begin");
        // Future animation alone does not dirty a clean tree.
        let plan = core
            .begin_frame(1.0, &tree, core.animations.clone())
            .unwrap();
        assert_eq!(plan.decision, RenderDecision::Skip);
        core.end_frame().unwrap();
    }

    #[test]
    fn next_frame_time_terminal_and_dirty() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        core.set_animations(vec![AnimationTiming {
            begin_time: 0.0,
            end_time: 2.0,
            state: AnimationState::Paused,
            terminal_frame_due: Some(2.0),
        }]);
        assert_eq!(core.next_frame_time(1.0), Some(2.0));
        core.set_animations(Vec::new());
        core.mark_dirty(LayerId(2));
        assert_eq!(
            core.next_frame_time(1.5),
            Some(1.5),
            "dirty work is due now"
        );
    }

    #[test]
    fn clean_tree_skips_but_force_renders() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        let plan = submit(&mut core, 1.0, &tree);
        assert_eq!(plan.decision, RenderDecision::Skip);
        assert!(plan.regions.is_empty());
        let plan = core.begin_frame_forced(2.0, &tree, Vec::new()).unwrap();
        assert_eq!(plan.decision, RenderDecision::Force);
        assert_eq!(plan.regions, vec![bounds()]);
        core.render().unwrap();
        core.end_frame().unwrap();
        // Force does not dirty the following frame.
        let plan = submit(&mut core, 3.0, &tree);
        assert_eq!(plan.decision, RenderDecision::Skip);
    }

    #[test]
    fn paused_animation_skips_after_commit_drawn() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        let paused = AnimationTiming {
            begin_time: 0.0,
            end_time: 9.0,
            state: AnimationState::Paused,
            terminal_frame_due: None,
        };
        let plan = core.begin_frame(1.0, &tree, vec![paused]).unwrap();
        assert_eq!(plan.decision, RenderDecision::Skip);
        core.end_frame().unwrap();
        assert_eq!(core.next_frame_time(1.0), None);
    }

    #[test]
    fn generation_guard_mutation_during_frame_stays_dirty() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        core.mark_dirty(LayerId(2));
        let plan = core.begin_frame(1.0, &tree, Vec::new()).unwrap();
        assert_eq!(plan.decision, RenderDecision::Render);
        // Mutation lands after begin, before submission.
        core.mark_dirty(LayerId(2));
        core.render().unwrap();
        let report = core.end_frame().unwrap();
        assert_eq!(report.acknowledged_generation, plan.generation);
        assert!(
            report.still_dirty,
            "older frame must not erase newer mutation"
        );
        // Next frame renders the surviving dirty mark...
        let plan = submit(&mut core, 2.0, &tree);
        assert_eq!(plan.decision, RenderDecision::Render);
        assert_eq!(plan.regions, vec![CGRect::new(10.0, 10.0, 50.0, 50.0)]);
        // ...and only then is the tree clean.
        let plan = submit(&mut core, 3.0, &tree);
        assert_eq!(plan.decision, RenderDecision::Skip);
    }

    #[test]
    fn generation_guard_unseen_mutation_during_frame() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        submit(&mut core, 0.0, &tree);
        let plan = core.begin_frame_forced(1.0, &tree, Vec::new()).unwrap();
        core.note_mutation();
        core.render().unwrap();
        let report = core.end_frame().unwrap();
        assert_eq!(report.acknowledged_generation, plan.generation);
        assert!(report.still_dirty);
        let plan = submit(&mut core, 2.0, &tree);
        assert_eq!(plan.regions, vec![bounds()]);
    }

    #[test]
    fn out_of_order_lifecycle_errors() {
        let mut core = RendererCore::new(bounds());
        let tree = root_and_child(CGRect::new(10.0, 10.0, 50.0, 50.0));
        assert_eq!(core.render(), Err(RendererError::NoFrameBegun));
        assert_eq!(core.end_frame(), Err(RendererError::NoFrameBegun));
        assert_eq!(core.update_regions(), Err(RendererError::NoFrameBegun));
        assert_eq!(
            core.begin_frame(f64::NAN, &tree, Vec::new()),
            Err(RendererError::InvalidMediaTime)
        );
        core.begin_frame(0.0, &tree, Vec::new()).unwrap();
        assert_eq!(
            core.begin_frame(0.0, &tree, Vec::new()),
            Err(RendererError::FrameAlreadyBegun)
        );
        // End before render fails and leaves the frame open.
        assert_eq!(core.end_frame(), Err(RendererError::EndBeforeRender));
        core.render().unwrap();
        assert_eq!(core.render(), Err(RendererError::DoubleRender));
        core.end_frame().unwrap();
        assert_eq!(core.end_frame(), Err(RendererError::NoFrameBegun));
    }

    #[test]
    fn invalid_tree_is_typed_error() {
        let mut core = RendererCore::new(bounds());
        let orphan = vec![node(2, Some(99), CGRect::new(0.0, 0.0, 10.0, 10.0))];
        assert!(matches!(
            core.begin_frame(0.0, &orphan, Vec::new()),
            Err(RendererError::InvalidTree(_))
        ));
        let dup = vec![node(1, None, bounds()), node(1, None, bounds())];
        assert!(matches!(
            core.begin_frame(0.0, &dup, Vec::new()),
            Err(RendererError::InvalidTree(_))
        ));
    }

    #[test]
    fn regions_clip_to_destination() {
        let mut core = RendererCore::new(bounds());
        let tree = vec![
            node(1, None, bounds()),
            node(2, Some(1), CGRect::new(380.0, 780.0, 100.0, 100.0)),
        ];
        let plan = submit(&mut core, 0.0, &tree);
        for region in &plan.regions {
            assert!(region.max_x() <= 400.0 && region.max_y() <= 800.0);
        }
        assert!(covers(&plan.regions, CGRect::new(380.0, 780.0, 20.0, 20.0)));
    }

    #[test]
    fn snapshot_tree_derives_effects_from_calayer() {
        let mut root = CALayer::new(LayerId(1), "root", bounds());
        let mut child = CALayer::new(LayerId(2), "child", CGRect::new(10.0, 10.0, 50.0, 50.0));
        child.shadow_opacity = 0.5;
        child.filters = vec!["blur".into()];
        root.sublayers.push(child);
        let nodes = snapshot_tree(&root);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[1].parent, Some(LayerId(1)));
        assert!(nodes[1].effects.shadow && nodes[1].effects.filter);
        assert!(!nodes[0].effects.any());
    }
}
