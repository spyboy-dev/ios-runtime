//! Written-level tracking, unwritten-level fill, and sampler
//! slot ownership for CPU textures.
//!
//! Semantics (oracle: `docs/reference/wtl-nvidiagfx.md`,
//! PolyForm Noncommercial, behavior only, no code copied):
//!
//! - Some producers (CoreAnimation text layers are the known
//!   case) upload only mip level 0 of a mipmapped texture and
//!   then sample it trilinear. Levels 1+ that were never
//!   written hold zeros, so the content vanishes under
//!   minification. The driver fills the never-written levels
//!   from the level-0 upload instead.
//! - A level the guest wrote explicitly (a level upload) or
//!   produced with an explicit generate is guest-owned: a
//!   later level-0 fill never overwrites it. Only levels that
//!   are still unwritten, or that a previous fill produced
//!   (driver-owned, so they must track the newest level 0),
//!   are (re)filled.
//! - Sampler slots bound by the app are app-owned. A sampler
//!   declared inside a shader gets its own slot in a separate
//!   namespace and must never replace the app binding at the
//!   same index (that replacement turned blur passes into
//!   blocks in the oracle). This module chooses the separate
//!   slot over a refusal: `bind_shader_declared` always
//!   succeeds and returns a `SamplerSlot::Shader` slot that is
//!   distinct from `SamplerSlot::App` at the same index.
//!
//! Scope: RGBA8 CPU textures built on `round4::Texture2D`,
//! full-level uploads only (no sub-region level writes), box
//! filter downsampling via the existing `Texture2D::mip_level`
//! path. The Vulkan scene renderer consumes the level chain
//! (uploaded levels, or GPU blit generation from level 0).

use crate::round4::Texture2D;
use std::collections::BTreeMap;
use std::fmt;

/// How a mip level got its current contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelOrigin {
    /// Never written; holds zeros.
    Unwritten,
    /// Filled by the driver from a level-0 upload. Driver-owned:
    /// a newer level-0 upload refills it.
    FilledFromLevel0,
    /// Uploaded explicitly by the guest. Guest-owned: fills
    /// never overwrite it.
    ExplicitUpload,
    /// Produced by an explicit guest generate. Guest-owned:
    /// fills never overwrite it.
    Generated,
}

impl LevelOrigin {
    /// Whether the guest owns this level's contents, so a
    /// level-0 fill must preserve it.
    pub fn guest_owned(self) -> bool {
        matches!(self, Self::ExplicitUpload | Self::Generated)
    }
}

/// Typed failures for mip level writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MipFillError {
    InvalidSize {
        width: u32,
        height: u32,
    },
    InvalidLevelCount {
        requested: u32,
        maximum: u32,
    },
    LevelOutOfRange {
        level: u32,
        level_count: u32,
    },
    PixelBufferSize {
        level: u32,
        expected: usize,
        provided: usize,
    },
}

impl fmt::Display for MipFillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize { width, height } => {
                write!(f, "invalid texture size {width}x{height}")
            }
            Self::InvalidLevelCount { requested, maximum } => {
                write!(f, "mip level count {requested} outside 1..={maximum}")
            }
            Self::LevelOutOfRange { level, level_count } => write!(
                f,
                "mip level {level} outside texture with {level_count} levels"
            ),
            Self::PixelBufferSize {
                level,
                expected,
                provided,
            } => write!(
                f,
                "level {level} upload holds {provided} bytes, needs {expected}"
            ),
        }
    }
}

impl std::error::Error for MipFillError {}

pub type MipFillResult<T> = Result<T, MipFillError>;

/// What one level-0 upload (or generate) did to levels 1+.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FillReport {
    /// Levels (re)written by the fill/generate, ascending.
    pub filled_levels: Vec<u32>,
    /// Guest-owned levels left untouched, ascending.
    pub preserved_levels: Vec<u32>,
}

/// Dimensions of mip `level` of a `width`x`height` texture:
/// repeated halving, clamped at 1, matching
/// `Texture2D::downsample_half`.
pub fn level_dimensions(width: u32, height: u32, level: u32) -> (u32, u32) {
    let shift = level.min(31);
    ((width >> shift).max(1), (height >> shift).max(1))
}

/// Full mip chain length for a size, base level included.
pub fn full_mip_count(width: u32, height: u32) -> u32 {
    let max_dim = width.max(height);
    if max_dim == 0 {
        0
    } else {
        32 - max_dim.leading_zeros()
    }
}

/// An RGBA8 CPU texture with per-level written tracking.
///
/// Level 0 uploads fill every level that is unwritten or was
/// previously filled; explicit level uploads and explicit
/// generates mark their levels guest-owned and win over any
/// later fill.
#[derive(Debug, Clone)]
pub struct MipTrackedTexture {
    width: u32,
    height: u32,
    levels: Vec<Texture2D>,
    origins: Vec<LevelOrigin>,
}

impl MipTrackedTexture {
    /// A texture with the full mip chain, all levels unwritten.
    pub fn new(width: u32, height: u32) -> MipFillResult<Self> {
        Self::with_levels(width, height, full_mip_count(width, height))
    }

    /// A texture with `level_count` mip levels (1..=full chain),
    /// all levels unwritten (zero-filled).
    pub fn with_levels(width: u32, height: u32, level_count: u32) -> MipFillResult<Self> {
        if width == 0 || height == 0 {
            return Err(MipFillError::InvalidSize { width, height });
        }
        let maximum = full_mip_count(width, height);
        if level_count == 0 || level_count > maximum {
            return Err(MipFillError::InvalidLevelCount {
                requested: level_count,
                maximum,
            });
        }
        let mut levels = Vec::with_capacity(level_count as usize);
        for level in 0..level_count {
            let (w, h) = level_dimensions(width, height, level);
            let tex = Texture2D::new(w, h, vec![0; w as usize * h as usize * 4])
                .map_err(|_| MipFillError::InvalidSize { width, height })?;
            levels.push(tex);
        }
        Ok(Self {
            width,
            height,
            levels,
            origins: vec![LevelOrigin::Unwritten; level_count as usize],
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn level_count(&self) -> u32 {
        self.levels.len() as u32
    }

    fn check_level(&self, level: u32) -> MipFillResult<()> {
        if level >= self.level_count() {
            Err(MipFillError::LevelOutOfRange {
                level,
                level_count: self.level_count(),
            })
        } else {
            Ok(())
        }
    }

    /// How `level` got its contents; `None` out of range.
    pub fn level_origin(&self, level: u32) -> Option<LevelOrigin> {
        self.origins.get(level as usize).copied()
    }

    /// Whether the guest wrote or generated `level` itself.
    /// Filled and unwritten levels are not guest-written.
    pub fn is_level_guest_written(&self, level: u32) -> bool {
        self.level_origin(level).is_some_and(|o| o.guest_owned())
    }

    /// One texel of one level.
    pub fn level_pixel(&self, level: u32, x: u32, y: u32) -> Option<[u8; 4]> {
        self.levels.get(level as usize)?.pixel(x, y)
    }

    /// Tightly packed RGBA8 pixels of one level.
    pub fn level_pixels(&self, level: u32) -> Option<&[u8]> {
        self.levels.get(level as usize).map(|t| t.pixels())
    }

    /// Upload one full mip level of tightly packed RGBA8.
    ///
    /// Uploading level 0 additionally fills every level 1+
    /// that is unwritten or was filled by an earlier level-0
    /// upload (box-filter downsample of the new level 0);
    /// guest-owned levels (explicit upload or generate) are
    /// preserved and reported. Uploading a level above 0
    /// marks only that level guest-owned and fills nothing.
    pub fn upload_level(&mut self, level: u32, pixels: &[u8]) -> MipFillResult<FillReport> {
        self.check_level(level)?;
        let (w, h) = level_dimensions(self.width, self.height, level);
        let expected = w as usize * h as usize * 4;
        if pixels.len() != expected {
            return Err(MipFillError::PixelBufferSize {
                level,
                expected,
                provided: pixels.len(),
            });
        }
        self.levels[level as usize] =
            Texture2D::new(w, h, pixels.to_vec()).map_err(|_| MipFillError::InvalidSize {
                width: w,
                height: h,
            })?;
        self.origins[level as usize] = LevelOrigin::ExplicitUpload;
        if level == 0 {
            Ok(self.fill_unwritten_levels())
        } else {
            Ok(FillReport::default())
        }
    }

    /// Fill levels 1+ that are not guest-owned from the
    /// current level 0. Guest-owned levels are preserved.
    fn fill_unwritten_levels(&mut self) -> FillReport {
        let mut report = FillReport::default();
        for level in 1..self.level_count() {
            if self.origins[level as usize].guest_owned() {
                report.preserved_levels.push(level);
                continue;
            }
            // mip_level(level) is the existing repeated 2x2 box
            // filter; level < level_count <= full chain, so it
            // is always in range for the base dimensions.
            if let Ok(down) = self.levels[0].mip_level(level) {
                self.levels[level as usize] = down;
                self.origins[level as usize] = LevelOrigin::FilledFromLevel0;
                report.filled_levels.push(level);
            }
        }
        report
    }

    /// Explicit guest generate: box-filter every level 1+
    /// from level 0 and mark them guest-owned, overwriting
    /// explicit level uploads as a real generate does. Later
    /// level-0 fills preserve generated levels.
    pub fn generate_mipmaps(&mut self) -> FillReport {
        let mut report = FillReport::default();
        for level in 1..self.level_count() {
            if let Ok(down) = self.levels[0].mip_level(level) {
                self.levels[level as usize] = down;
                self.origins[level as usize] = LevelOrigin::Generated;
                report.filled_levels.push(level);
            }
        }
        report
    }

    /// Trilinear sample at an explicit LOD: bilinear on the
    /// two bracketing levels, blended by the LOD fraction.
    /// With only level 0 uploaded this reads the filled
    /// levels, so minified content does not vanish.
    pub fn sample_trilinear(&self, u: f32, v: f32, lod: f32) -> [u8; 4] {
        let max_lod = (self.levels.len() - 1) as f32;
        let lod = if lod.is_finite() {
            lod.clamp(0.0, max_lod)
        } else {
            0.0
        };
        let lo = lod.floor() as usize;
        let hi = (lo + 1).min(self.levels.len() - 1);
        let frac = lod - lo as f32;
        let a = self.levels[lo].sample_bilinear(u, v);
        if hi == lo || frac == 0.0 {
            return a;
        }
        let b = self.levels[hi].sample_bilinear(u, v);
        let mut out = [0u8; 4];
        for c in 0..4 {
            out[c] = (a[c] as f32 + (b[c] as f32 - a[c] as f32) * frac).round() as u8;
        }
        out
    }
}

// ---------------------------------------------------------------
// Sampler slot ownership
// ---------------------------------------------------------------

/// Which namespace a sampler slot lives in. The namespaces
/// are disjoint: `App(0)` and `Shader(0)` are different slots
/// holding different samplers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SamplerSlot {
    /// Bound by the app through the encoder; app-owned.
    App(u32),
    /// Declared inside the shader; gets its own slot and
    /// never replaces an app binding at the same index.
    Shader(u32),
}

impl SamplerSlot {
    pub fn index(self) -> u32 {
        match self {
            Self::App(i) | Self::Shader(i) => i,
        }
    }

    pub fn is_app_owned(self) -> bool {
        matches!(self, Self::App(_))
    }
}

/// Sampler bindings with app/shader slot ownership.
///
/// `bind_app` replaces only the app slot at its index;
/// `bind_shader_declared` replaces only the shader slot at
/// its index. Neither can evict the other, whatever order
/// they bind in.
#[derive(Debug, Clone, Default)]
pub struct SamplerSlotTable<T> {
    app: BTreeMap<u32, T>,
    shader: BTreeMap<u32, T>,
}

impl<T> SamplerSlotTable<T> {
    pub fn new() -> Self {
        Self {
            app: BTreeMap::new(),
            shader: BTreeMap::new(),
        }
    }

    /// Bind an app sampler at `index`, replacing any previous
    /// app binding there. Shader-declared slots are untouched.
    pub fn bind_app(&mut self, index: u32, sampler: T) -> SamplerSlot {
        self.app.insert(index, sampler);
        SamplerSlot::App(index)
    }

    /// Bind a shader-declared sampler declared at `index`.
    /// It lands in the shader namespace's own slot; an
    /// app-owned binding at the same index is never replaced.
    pub fn bind_shader_declared(&mut self, index: u32, sampler: T) -> SamplerSlot {
        self.shader.insert(index, sampler);
        SamplerSlot::Shader(index)
    }

    /// The sampler in a resolved slot, if bound.
    pub fn resolve(&self, slot: SamplerSlot) -> Option<&T> {
        match slot {
            SamplerSlot::App(i) => self.app.get(&i),
            SamplerSlot::Shader(i) => self.shader.get(&i),
        }
    }

    /// The app binding at `index`, unaffected by any
    /// shader-declared sampler at the same index.
    pub fn app_sampler(&self, index: u32) -> Option<&T> {
        self.app.get(&index)
    }

    /// The shader-declared binding at `index`, unaffected by
    /// any app sampler at the same index.
    pub fn shader_sampler(&self, index: u32) -> Option<&T> {
        self.shader.get(&index)
    }

    pub fn app_binding_count(&self) -> usize {
        self.app.len()
    }

    pub fn shader_binding_count(&self) -> usize {
        self.shader.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
        rgba.repeat((width * height) as usize)
    }

    #[test]
    fn level0_only_upload_fills_unwritten_and_minified_sample_survives() {
        // The CoreAnimation shape: 8x8, full chain (4 levels),
        // only level 0 uploaded, then sampled trilinear deep
        // in the chain. Before the fill, levels 1+ were zeros
        // and the minified sample vanished.
        let mut tex = MipTrackedTexture::new(8, 8).unwrap();
        assert_eq!(tex.level_count(), 4);
        assert_eq!(tex.level_origin(1), Some(LevelOrigin::Unwritten));
        let report = tex
            .upload_level(0, &solid(8, 8, [200, 100, 50, 255]))
            .unwrap();
        assert_eq!(report.filled_levels, vec![1, 2, 3]);
        assert!(report.preserved_levels.is_empty());
        for level in 1..4 {
            assert_eq!(tex.level_origin(level), Some(LevelOrigin::FilledFromLevel0));
            assert!(!tex.is_level_guest_written(level));
        }
        // Deepest level and a trilinear blend between levels
        // both carry the uploaded color, not zeros.
        assert_eq!(tex.level_pixel(3, 0, 0), Some([200, 100, 50, 255]));
        assert_eq!(tex.sample_trilinear(0.5, 0.5, 3.0), [200, 100, 50, 255]);
        assert_eq!(tex.sample_trilinear(0.5, 0.5, 2.5), [200, 100, 50, 255]);
        assert_eq!(tex.sample_trilinear(0.5, 0.5, 0.0), [200, 100, 50, 255]);
    }

    #[test]
    fn fill_is_box_filtered_not_a_copy() {
        // 2x2 distinct texels downsample to their average.
        let mut tex = MipTrackedTexture::new(2, 2).unwrap();
        let px: Vec<u8> = [
            [0, 0, 0, 255],
            [100, 0, 0, 255],
            [0, 100, 0, 255],
            [100, 100, 200, 255],
        ]
        .concat();
        tex.upload_level(0, &px).unwrap();
        assert_eq!(tex.level_pixel(1, 0, 0), Some([50, 50, 50, 255]));
    }

    #[test]
    fn explicit_level_preserved_across_later_level0_uploads() {
        let mut tex = MipTrackedTexture::new(8, 8).unwrap();
        // Guest writes level 2 (2x2) explicitly first.
        tex.upload_level(2, &solid(2, 2, [9, 9, 9, 255])).unwrap();
        assert!(tex.is_level_guest_written(2));
        let report = tex.upload_level(0, &solid(8, 8, [200, 0, 0, 255])).unwrap();
        assert_eq!(report.filled_levels, vec![1, 3]);
        assert_eq!(report.preserved_levels, vec![2]);
        assert_eq!(tex.level_pixel(2, 0, 0), Some([9, 9, 9, 255]));
        assert_eq!(tex.level_pixel(1, 0, 0), Some([200, 0, 0, 255]));
        // A second level-0 upload refills driver-owned levels
        // with the new color and still preserves level 2.
        let report = tex.upload_level(0, &solid(8, 8, [0, 0, 200, 255])).unwrap();
        assert_eq!(report.filled_levels, vec![1, 3]);
        assert_eq!(report.preserved_levels, vec![2]);
        assert_eq!(tex.level_pixel(1, 0, 0), Some([0, 0, 200, 255]));
        assert_eq!(tex.level_pixel(3, 0, 0), Some([0, 0, 200, 255]));
        assert_eq!(tex.level_pixel(2, 1, 1), Some([9, 9, 9, 255]));
        assert_eq!(tex.level_origin(2), Some(LevelOrigin::ExplicitUpload));
    }

    #[test]
    fn generate_then_level0_upload_preserves_generated_levels() {
        let mut tex = MipTrackedTexture::new(4, 4).unwrap();
        tex.upload_level(0, &solid(4, 4, [80, 80, 80, 255]))
            .unwrap();
        let report = tex.generate_mipmaps();
        assert_eq!(report.filled_levels, vec![1, 2]);
        assert_eq!(tex.level_origin(1), Some(LevelOrigin::Generated));
        // Later level-0 upload: generated levels win, nothing
        // is refilled over them.
        let report = tex
            .upload_level(0, &solid(4, 4, [255, 255, 255, 255]))
            .unwrap();
        assert!(report.filled_levels.is_empty());
        assert_eq!(report.preserved_levels, vec![1, 2]);
        assert_eq!(tex.level_pixel(1, 0, 0), Some([80, 80, 80, 255]));
        assert_eq!(tex.level_pixel(0, 0, 0), Some([255, 255, 255, 255]));
        // A fresh explicit generate is the guest's own request
        // and does refresh them from the new level 0.
        tex.generate_mipmaps();
        assert_eq!(tex.level_pixel(1, 0, 0), Some([255, 255, 255, 255]));
    }

    #[test]
    fn explicit_upload_after_fill_wins_and_sticks() {
        let mut tex = MipTrackedTexture::new(4, 4).unwrap();
        tex.upload_level(0, &solid(4, 4, [10, 10, 10, 255]))
            .unwrap();
        assert_eq!(tex.level_origin(1), Some(LevelOrigin::FilledFromLevel0));
        tex.upload_level(1, &solid(2, 2, [77, 0, 0, 255])).unwrap();
        let report = tex
            .upload_level(0, &solid(4, 4, [20, 20, 20, 255]))
            .unwrap();
        assert_eq!(report.preserved_levels, vec![1]);
        assert_eq!(tex.level_pixel(1, 0, 0), Some([77, 0, 0, 255]));
    }

    #[test]
    fn level_writes_are_checked_typed() {
        let mut tex = MipTrackedTexture::with_levels(8, 8, 2).unwrap();
        assert_eq!(tex.level_count(), 2);
        assert_eq!(
            tex.upload_level(2, &solid(2, 2, [0; 4])),
            Err(MipFillError::LevelOutOfRange {
                level: 2,
                level_count: 2
            })
        );
        assert_eq!(
            tex.upload_level(1, &[0u8; 10]),
            Err(MipFillError::PixelBufferSize {
                level: 1,
                expected: 4 * 4 * 4,
                provided: 10
            })
        );
        assert!(matches!(
            MipTrackedTexture::new(0, 8),
            Err(MipFillError::InvalidSize { .. })
        ));
        assert!(matches!(
            MipTrackedTexture::with_levels(8, 8, 5),
            Err(MipFillError::InvalidLevelCount {
                requested: 5,
                maximum: 4
            })
        ));
        // Odd dimensions halve with clamping, like the
        // existing downsample: 5x3 -> 2x1 -> 1x1.
        assert_eq!(level_dimensions(5, 3, 1), (2, 1));
        assert_eq!(level_dimensions(5, 3, 2), (1, 1));
        let mut odd = MipTrackedTexture::new(5, 3).unwrap();
        let report = odd
            .upload_level(0, &solid(5, 3, [40, 40, 40, 255]))
            .unwrap();
        assert_eq!(report.filled_levels, vec![1, 2]);
        assert_eq!(odd.level_pixel(2, 0, 0), Some([40, 40, 40, 255]));
    }

    #[test]
    fn shader_declared_sampler_never_replaces_app_slot() {
        let mut table: SamplerSlotTable<&str> = SamplerSlotTable::new();
        let app_slot = table.bind_app(0, "app-blur");
        // Shader declares its own sampler at the same index.
        let shader_slot = table.bind_shader_declared(0, "shader-own");
        assert_ne!(app_slot, shader_slot);
        assert_eq!(app_slot, SamplerSlot::App(0));
        assert_eq!(shader_slot, SamplerSlot::Shader(0));
        // App binding survives; each namespace resolves its own.
        assert_eq!(table.app_sampler(0), Some(&"app-blur"));
        assert_eq!(table.shader_sampler(0), Some(&"shader-own"));
        assert_eq!(table.resolve(app_slot), Some(&"app-blur"));
        assert_eq!(table.resolve(shader_slot), Some(&"shader-own"));
        // Rebinding either side leaves the other untouched,
        // in either order.
        table.bind_shader_declared(0, "shader-own-2");
        assert_eq!(table.app_sampler(0), Some(&"app-blur"));
        table.bind_app(0, "app-blur-2");
        assert_eq!(table.shader_sampler(0), Some(&"shader-own-2"));
        assert_eq!(table.app_binding_count(), 1);
        assert_eq!(table.shader_binding_count(), 1);
        // Shader-first order: a later app bind at the index
        // does not evict the shader slot either.
        let mut table2: SamplerSlotTable<u32> = SamplerSlotTable::new();
        table2.bind_shader_declared(3, 30);
        table2.bind_app(3, 3);
        assert_eq!(table2.shader_sampler(3), Some(&30));
        assert_eq!(table2.app_sampler(3), Some(&3));
        assert_eq!(table2.app_sampler(4), None);
    }
}
