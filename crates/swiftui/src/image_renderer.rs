//! Host `ImageRenderer` core (round 61 adoption).
//!
//! Semantics follow the upstream OpenSwiftUI implementation
//! (commit b6aca5c, #1310, MIT; behavior only, our own code):
//! a renderer over a content view with a scale, a proposed size,
//! and an opaque flag, producing `cgImage` / `uiImage` output.
//! The bundled geometry-observer rule is implemented here too:
//! a new observer is notified on its first measurement with the
//! invalid size as the previous value, and after a reset the
//! next measurement becomes a silent baseline.
//!
//! Honest scope: this is a descriptor core, not a rasterizer.
//! It resolves the point size, pixel dimensions, scale, and
//! opacity a render would produce; it does not draw pixels.
//! The host crate has no layout-measure pass for arbitrary
//! `ViewNode` trees, so the content point size comes from the
//! node's explicit size (image frame, geometry reader size,
//! scroll content size, `.frame` modifier, stack aggregation)
//! or from a measured size the caller supplies with
//! `set_content_size`. Actual rasterization waits on the
//! guest SwiftUI frame path; the guest OpenSwiftUI pin (0.20.0)
//! predates upstream `ImageRenderer` and is not touched here.

use crate::{Modifier, ViewNode};
use coregraphics::CGSize;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

/// Scale used when the caller never sets one. Apple's default
/// is the display scale; the host has no display attached, so
/// the named default is 1.0 rather than a guessed device scale.
pub const DEFAULT_RENDER_SCALE: f32 = 1.0;

/// `CGSize.invalidValue`: both dimensions negative infinity.
/// The first geometry notification reports this as the previous
/// size, distinguishing "never measured" from a real zero size.
pub fn invalid_size() -> CGSize {
    CGSize::new(f32::NEG_INFINITY, f32::NEG_INFINITY)
}

/// True for the invalid-size sentinel (either dimension
/// negative infinity).
pub fn is_invalid_size(size: CGSize) -> bool {
    size.width == f32::NEG_INFINITY || size.height == f32::NEG_INFINITY
}

/// A proposed size for the rendered content, mirroring
/// `ProposedViewSize`: each dimension may be unspecified, in
/// which case the content's own size stands for that axis.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProposedSize {
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl ProposedSize {
    /// No proposal on either axis.
    pub fn unspecified() -> Self {
        Self::default()
    }

    /// An exact proposal on both axes.
    pub fn exact(size: CGSize) -> Self {
        Self {
            width: Some(size.width),
            height: Some(size.height),
        }
    }

    /// Resolve against the content size: a proposed dimension
    /// overrides the content dimension on that axis only.
    pub fn resolve(&self, content: CGSize) -> CGSize {
        CGSize::new(
            self.width.unwrap_or(content.width),
            self.height.unwrap_or(content.height),
        )
    }
}

/// Why a renderer setting was refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageRendererError {
    /// Scale must be finite and greater than zero; the refused
    /// value is carried so the caller can report it.
    InvalidScale(f32),
}

impl fmt::Display for ImageRendererError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScale(scale) => {
                write!(f, "invalid render scale {scale}: must be finite and > 0")
            }
        }
    }
}

impl std::error::Error for ImageRendererError {}

fn validate_scale(scale: f32) -> Result<f32, ImageRendererError> {
    if scale.is_finite() && scale > 0.0 {
        Ok(scale)
    } else {
        Err(ImageRendererError::InvalidScale(scale))
    }
}

/// The explicit point size a node carries, if any. Nodes whose
/// size only a layout pass could know (text, buttons, lists)
/// contribute zero; callers with a measured size supply it via
/// `ImageRenderer::set_content_size` instead of this estimate
/// being treated as layout truth.
pub fn explicit_content_size(node: &ViewNode) -> CGSize {
    match node {
        ViewNode::Image { width, height, .. } => CGSize::new(*width, *height),
        ViewNode::GeometryReader { size, .. } => *size,
        ViewNode::ScrollView { content_size, .. } => *content_size,
        ViewNode::Modified { child, modifier } => {
            let inner = explicit_content_size(child);
            match modifier {
                Modifier::Frame { width, height, .. } => {
                    CGSize::new(width.unwrap_or(inner.width), height.unwrap_or(inner.height))
                }
                _ => inner,
            }
        }
        ViewNode::VStack { spacing, children, .. } => {
            let mut width = 0.0f32;
            let mut height = 0.0f32;
            for (i, child) in children.iter().enumerate() {
                let s = explicit_content_size(child);
                width = width.max(s.width);
                height += s.height;
                if i + 1 < children.len() {
                    height += crate::stack_gaps(children, crate::StackAxis::Vertical, *spacing)[i];
                }
            }
            CGSize::new(width, height)
        }
        ViewNode::HStack { spacing, children, .. } => {
            let mut width = 0.0f32;
            let mut height = 0.0f32;
            for (i, child) in children.iter().enumerate() {
                let s = explicit_content_size(child);
                width += s.width;
                height = height.max(s.height);
                if i + 1 < children.len() {
                    width += crate::stack_gaps(children, crate::StackAxis::Horizontal, *spacing)[i];
                }
            }
            CGSize::new(width, height)
        }
        ViewNode::ZStack { children } => {
            let mut size = CGSize::new(0.0, 0.0);
            for child in children {
                let s = explicit_content_size(child);
                size.width = size.width.max(s.width);
                size.height = size.height.max(s.height);
            }
            size
        }
        _ => CGSize::new(0.0, 0.0),
    }
}

static NEXT_PROVIDER_ID: AtomicU64 = AtomicU64::new(1);

/// A renderer over one content node. `scale`, `is_opaque`, and
/// `proposed_size` mirror the mutable `ImageRenderer`
/// properties; changing them affects the next render.
pub struct ImageRenderer {
    content: ViewNode,
    content_size: CGSize,
    scale: Option<f32>,
    is_opaque: bool,
    proposed_size: ProposedSize,
    provider_id: u64,
}

impl ImageRenderer {
    /// Renderer over `content`, sized from the node's explicit
    /// size (see `explicit_content_size`), default scale,
    /// transparent, no proposed size.
    pub fn new(content: ViewNode) -> Self {
        let content_size = explicit_content_size(&content);
        Self {
            content,
            content_size,
            scale: None,
            is_opaque: false,
            proposed_size: ProposedSize::unspecified(),
            provider_id: NEXT_PROVIDER_ID.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// Renderer over `content` with a caller-measured content
    /// point size (the layout result this core cannot compute).
    pub fn with_content_size(content: ViewNode, content_size: CGSize) -> Self {
        let mut renderer = Self::new(content);
        renderer.content_size = content_size;
        renderer
    }

    pub fn content(&self) -> &ViewNode {
        &self.content
    }

    pub fn content_size(&self) -> CGSize {
        self.content_size
    }

    /// Supply the measured content point size, replacing the
    /// explicit-size estimate.
    pub fn set_content_size(&mut self, size: CGSize) {
        self.content_size = size;
    }

    /// The effective scale: the set value, or
    /// `DEFAULT_RENDER_SCALE` when never set.
    pub fn scale(&self) -> f32 {
        self.scale.unwrap_or(DEFAULT_RENDER_SCALE)
    }

    /// True while the scale is still the named default rather
    /// than a caller-set value.
    pub fn uses_default_scale(&self) -> bool {
        self.scale.is_none()
    }

    /// Set the scale. Non-finite or non-positive values are
    /// refused typed and leave the previous scale in place;
    /// nothing is silently clamped.
    pub fn set_scale(&mut self, scale: f32) -> Result<(), ImageRendererError> {
        self.scale = Some(validate_scale(scale)?);
        Ok(())
    }

    pub fn is_opaque(&self) -> bool {
        self.is_opaque
    }

    pub fn set_opaque(&mut self, opaque: bool) {
        self.is_opaque = opaque;
    }

    pub fn proposed_size(&self) -> ProposedSize {
        self.proposed_size
    }

    pub fn set_proposed_size(&mut self, proposed: ProposedSize) {
        self.proposed_size = proposed;
    }

    /// Identity of the image provider behind this renderer's
    /// output. Images rendered by the same renderer share a
    /// provider and compare equal by it, matching upstream
    /// same-provider image equality.
    pub fn provider_id(&self) -> u64 {
        self.provider_id
    }

    /// The point size a render would produce: the proposed
    /// size resolved over the content size.
    pub fn rendered_point_size(&self) -> CGSize {
        self.proposed_size.resolve(self.content_size)
    }

    /// Render the output descriptor, or `None` when the
    /// resolved point size is empty (either dimension zero,
    /// negative, or non-finite): an empty content renders no
    /// image, never a zero-pixel one.
    pub fn render(&self) -> Option<RenderedImage> {
        let point_size = self.rendered_point_size();
        if !point_size.width.is_finite()
            || !point_size.height.is_finite()
            || point_size.width <= 0.0
            || point_size.height <= 0.0
        {
            return None;
        }
        let scale = self.scale();
        Some(RenderedImage {
            provider_id: self.provider_id,
            point_size,
            pixel_width: pixel_dimension(point_size.width, scale),
            pixel_height: pixel_dimension(point_size.height, scale),
            scale,
            is_opaque: self.is_opaque,
        })
    }

    /// The `cgImage` output form, `None` for empty content.
    pub fn cg_image(&self) -> Option<CGImageDescriptor> {
        self.render().map(|image| image.cg_image())
    }

    /// The `uiImage` output form, `None` for empty content.
    pub fn ui_image(&self) -> Option<UIImageDescriptor> {
        self.render().map(|image| image.ui_image())
    }
}

/// Pixel count for one axis: point size times scale, rounded
/// up (`ceil`) so a fractional point is never clipped, with a
/// floor of one pixel for any positive point size.
fn pixel_dimension(points: f32, scale: f32) -> u32 {
    ((points * scale).ceil() as u32).max(1)
}

/// What one render produces, descriptor-only: dimensions,
/// scale, and opacity, with no pixel buffer behind it yet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderedImage {
    provider_id: u64,
    pub point_size: CGSize,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub scale: f32,
    pub is_opaque: bool,
}

impl RenderedImage {
    pub fn provider_id(&self) -> u64 {
        self.provider_id
    }

    /// Same-provider equality: two images from one renderer
    /// share a provider even if a later render changed size.
    pub fn same_provider(&self, other: &RenderedImage) -> bool {
        self.provider_id == other.provider_id
    }

    /// An opaque render has no alpha channel; a transparent
    /// one does.
    pub fn has_alpha(&self) -> bool {
        !self.is_opaque
    }

    pub fn cg_image(&self) -> CGImageDescriptor {
        CGImageDescriptor {
            provider_id: self.provider_id,
            pixel_width: self.pixel_width,
            pixel_height: self.pixel_height,
            scale: self.scale,
            is_opaque: self.is_opaque,
        }
    }

    pub fn ui_image(&self) -> UIImageDescriptor {
        UIImageDescriptor {
            provider_id: self.provider_id,
            point_size: self.point_size,
            pixel_width: self.pixel_width,
            pixel_height: self.pixel_height,
            scale: self.scale,
            is_opaque: self.is_opaque,
        }
    }
}

/// The `cgImage` descriptor form: pixel dimensions plus the
/// renderer scale that produced them (a real `CGImage` carries
/// no scale of its own; it is kept here as render metadata so
/// the point size stays recoverable).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CGImageDescriptor {
    pub provider_id: u64,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub scale: f32,
    pub is_opaque: bool,
}

impl CGImageDescriptor {
    pub fn has_alpha(&self) -> bool {
        !self.is_opaque
    }
}

/// The `uiImage` descriptor form: point size and scale, the
/// pair a real `UIImage` reports, plus pixel dimensions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UIImageDescriptor {
    pub provider_id: u64,
    pub point_size: CGSize,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub scale: f32,
    pub is_opaque: bool,
}

impl UIImageDescriptor {
    pub fn has_alpha(&self) -> bool {
        !self.is_opaque
    }
}

/// One geometry-observer notification: the size before and the
/// size now. On the first notification `previous` is the
/// invalid-size sentinel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeometryChange {
    pub previous: CGSize,
    pub current: CGSize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ObserverState {
    /// Never measured: the first measurement notifies.
    New,
    /// Tracking a baseline; changes notify, repeats do not.
    Tracking(CGSize),
    /// Reset since the last measurement: the next measurement
    /// becomes the baseline silently.
    ResetPending,
}

/// Geometry size observer with upstream first-notification
/// semantics: a new observer is notified on its first
/// measurement (previous size = `invalid_size()`), later
/// measurements notify only on change, and after `reset` the
/// next measurement is a silent baseline with no callback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeometrySizeObserver {
    state: ObserverState,
}

impl Default for GeometrySizeObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl GeometrySizeObserver {
    pub fn new() -> Self {
        Self {
            state: ObserverState::New,
        }
    }

    /// Feed one measurement. Returns the notification to
    /// deliver, or `None` for a repeat size or the silent
    /// post-reset baseline.
    pub fn observe(&mut self, size: CGSize) -> Option<GeometryChange> {
        match self.state {
            ObserverState::New => {
                self.state = ObserverState::Tracking(size);
                Some(GeometryChange {
                    previous: invalid_size(),
                    current: size,
                })
            }
            ObserverState::Tracking(previous) => {
                if previous == size {
                    None
                } else {
                    self.state = ObserverState::Tracking(size);
                    Some(GeometryChange {
                        previous,
                        current: size,
                    })
                }
            }
            ObserverState::ResetPending => {
                self.state = ObserverState::Tracking(size);
                None
            }
        }
    }

    /// Reset the observer: the next measurement becomes the
    /// baseline without invoking the callback, even if it
    /// differs from the size tracked before the reset.
    pub fn reset(&mut self) {
        self.state = ObserverState::ResetPending;
    }

    /// The baseline size currently tracked, if a measurement
    /// has established one.
    pub fn current_size(&self) -> Option<CGSize> {
        match self.state {
            ObserverState::Tracking(size) => Some(size),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_renderer(width: f32, height: f32) -> ImageRenderer {
        ImageRenderer::new(ViewNode::image("photo", width, height))
    }

    #[test]
    fn pixel_dimensions_at_scales_1_2_3() {
        for (scale, expected) in [(1.0, (100, 50)), (2.0, (200, 100)), (3.0, (300, 150))] {
            let mut renderer = image_renderer(100.0, 50.0);
            renderer.set_scale(scale).unwrap();
            let image = renderer.render().expect("non-empty content renders");
            assert_eq!((image.pixel_width, image.pixel_height), expected);
            assert_eq!(image.point_size, CGSize::new(100.0, 50.0));
            assert_eq!(image.scale, scale);
        }
    }

    #[test]
    fn fractional_points_round_up_never_clip() {
        let mut renderer = image_renderer(10.2, 10.5);
        renderer.set_scale(2.0).unwrap();
        let image = renderer.render().unwrap();
        // ceil(20.4) = 21, ceil(21.0) = 21.
        assert_eq!((image.pixel_width, image.pixel_height), (21, 21));
        // A sub-pixel point size still yields one pixel.
        let tiny = image_renderer(0.1, 0.1).render().unwrap();
        assert_eq!((tiny.pixel_width, tiny.pixel_height), (1, 1));
    }

    #[test]
    fn default_scale_is_named_one() {
        let renderer = image_renderer(40.0, 40.0);
        assert!(renderer.uses_default_scale());
        assert_eq!(renderer.scale(), DEFAULT_RENDER_SCALE);
        assert_eq!(renderer.render().unwrap().pixel_width, 40);
    }

    #[test]
    fn proposed_size_overrides_per_axis() {
        let mut renderer = image_renderer(100.0, 50.0);
        renderer.set_scale(2.0).unwrap();
        renderer.set_proposed_size(ProposedSize::exact(CGSize::new(30.0, 20.0)));
        let image = renderer.render().unwrap();
        assert_eq!(image.point_size, CGSize::new(30.0, 20.0));
        assert_eq!((image.pixel_width, image.pixel_height), (60, 40));
        // One axis proposed: the other keeps the content size.
        renderer.set_proposed_size(ProposedSize {
            width: Some(10.0),
            height: None,
        });
        let image = renderer.render().unwrap();
        assert_eq!(image.point_size, CGSize::new(10.0, 50.0));
        assert_eq!((image.pixel_width, image.pixel_height), (20, 100));
    }

    #[test]
    fn opaque_propagates_to_both_forms() {
        let mut renderer = image_renderer(10.0, 10.0);
        let transparent = renderer.render().unwrap();
        assert!(!transparent.is_opaque && transparent.has_alpha());
        assert!(transparent.cg_image().has_alpha());
        assert!(transparent.ui_image().has_alpha());
        renderer.set_opaque(true);
        let opaque = renderer.render().unwrap();
        assert!(opaque.is_opaque && !opaque.has_alpha());
        assert!(!opaque.cg_image().has_alpha());
        assert!(!opaque.ui_image().has_alpha());
    }

    #[test]
    fn cg_and_ui_forms_carry_scale() {
        let mut renderer = image_renderer(24.0, 12.0);
        renderer.set_scale(3.0).unwrap();
        let cg = renderer.cg_image().unwrap();
        assert_eq!((cg.pixel_width, cg.pixel_height), (72, 36));
        assert_eq!(cg.scale, 3.0);
        let ui = renderer.ui_image().unwrap();
        assert_eq!(ui.point_size, CGSize::new(24.0, 12.0));
        assert_eq!((ui.pixel_width, ui.pixel_height), (72, 36));
        assert_eq!(ui.scale, 3.0);
        assert_eq!(cg.provider_id, ui.provider_id);
    }

    #[test]
    fn zero_or_empty_content_renders_no_image() {
        for (w, h) in [(0.0, 0.0), (0.0, 50.0), (50.0, 0.0), (-10.0, 50.0)] {
            let renderer = image_renderer(w, h);
            assert!(renderer.render().is_none(), "{w}x{h} must not render");
            assert!(renderer.cg_image().is_none());
            assert!(renderer.ui_image().is_none());
        }
        // A zero proposed size empties otherwise real content.
        let mut renderer = image_renderer(100.0, 50.0);
        renderer.set_proposed_size(ProposedSize::exact(CGSize::new(0.0, 20.0)));
        assert!(renderer.render().is_none());
        // Content with no explicit size is empty until measured.
        let mut text = ImageRenderer::new(ViewNode::text("hello"));
        assert!(text.render().is_none());
        text.set_content_size(CGSize::new(60.0, 20.0));
        assert_eq!(text.render().unwrap().pixel_width, 60);
    }

    #[test]
    fn invalid_scale_refused_typed_and_keeps_previous() {
        let mut renderer = image_renderer(10.0, 10.0);
        renderer.set_scale(2.0).unwrap();
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            match renderer.set_scale(bad) {
                Err(ImageRendererError::InvalidScale(refused)) => {
                    assert!(refused == bad || (refused.is_nan() && bad.is_nan()));
                }
                other => panic!("scale {bad} must be refused, got {other:?}"),
            }
            assert_eq!(renderer.scale(), 2.0, "refusal keeps previous scale");
        }
    }

    #[test]
    fn explicit_size_from_frame_and_stacks() {
        let framed = ViewNode::modified(
            ViewNode::text("label"),
            Modifier::Frame {
                width: Some(80.0),
                height: Some(24.0),
                alignment: crate::FrameAlignment::Center,
            },
        );
        assert_eq!(explicit_content_size(&framed), CGSize::new(80.0, 24.0));
        let stack = ViewNode::vstack(vec![
            ViewNode::image("a", 30.0, 10.0),
            ViewNode::image("b", 50.0, 20.0),
        ]);
        // Width is the widest child; height sums with spacing.
        let size = explicit_content_size(&stack);
        assert_eq!(size.width, 50.0);
        assert!(size.height >= 30.0);
        assert!(ImageRenderer::new(stack).render().is_some());
    }

    #[test]
    fn same_renderer_images_share_provider() {
        let mut renderer = image_renderer(10.0, 10.0);
        let first = renderer.render().unwrap();
        renderer.set_proposed_size(ProposedSize::exact(CGSize::new(20.0, 20.0)));
        let second = renderer.render().unwrap();
        assert!(first.same_provider(&second));
        let other = image_renderer(10.0, 10.0).render().unwrap();
        assert!(!first.same_provider(&other));
    }

    #[test]
    fn geometry_first_measurement_notifies_with_invalid_previous() {
        let mut observer = GeometrySizeObserver::new();
        let first = observer
            .observe(CGSize::new(320.0, 480.0))
            .expect("first measurement notifies");
        assert_eq!(first.current, CGSize::new(320.0, 480.0));
        assert!(is_invalid_size(first.previous));
        assert_eq!(
            first.previous,
            CGSize::new(f32::NEG_INFINITY, f32::NEG_INFINITY)
        );
        // Repeat size: no notification. Change: notifies with
        // the real previous size.
        assert!(observer.observe(CGSize::new(320.0, 480.0)).is_none());
        let change = observer.observe(CGSize::new(480.0, 320.0)).unwrap();
        assert_eq!(change.previous, CGSize::new(320.0, 480.0));
        assert_eq!(change.current, CGSize::new(480.0, 320.0));
        assert_eq!(observer.current_size(), Some(CGSize::new(480.0, 320.0)));
    }

    #[test]
    fn geometry_reset_makes_next_measurement_silent_baseline() {
        let mut observer = GeometrySizeObserver::new();
        observer.observe(CGSize::new(100.0, 100.0)).unwrap();
        observer.reset();
        // Even a different size after reset is baseline only.
        assert!(observer.observe(CGSize::new(200.0, 50.0)).is_none());
        assert_eq!(observer.current_size(), Some(CGSize::new(200.0, 50.0)));
        // Tracking resumes from the new baseline.
        assert!(observer.observe(CGSize::new(200.0, 50.0)).is_none());
        let change = observer.observe(CGSize::new(210.0, 50.0)).unwrap();
        assert_eq!(change.previous, CGSize::new(200.0, 50.0));
        // Reset before any measurement: first size is baseline.
        let mut fresh = GeometrySizeObserver::new();
        fresh.reset();
        assert!(fresh.observe(CGSize::new(10.0, 10.0)).is_none());
    }
}
