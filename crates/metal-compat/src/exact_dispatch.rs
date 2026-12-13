//! Exact-thread compute dispatch planning and the fragment
//! raster sample-count requirement.
//!
//! Metal `dispatchThreads:threadsPerThreadgroup:` launches
//! exactly `threadsPerGrid` threads: boundary threadgroups
//! are smaller than `threadsPerThreadgroup`, they are not
//! padded up to it. Vulkan workgroups have one fixed local
//! size per dispatch, so a single rounded-up dispatch would
//! run surplus invocations the guest never asked for (and
//! workgroup barriers would no longer be uniform over the
//! guest's threadgroups). The exact plan below splits the
//! grid into at most eight rectangular regions: per axis the
//! grid is a whole-threadgroup part plus a remainder part,
//! and the 2^3 combinations of those parts are the regions.
//! Each region dispatches with a local size of
//! `min(threadsPerThreadgroup, region extent)` per axis,
//! which divides the region extent exactly, so every region
//! is whole workgroups of its own local size, barriers stay
//! uniform inside a region, and no invocation is surplus.
//! The executor issues one Vulkan dispatch per region with
//! the region origin as the logical-grid offset. When the
//! grid is an exact multiple of the threadgroup on every
//! axis, the plan is the whole-workgroups fast path: one
//! dispatch, no regions. That path is only taken when
//! coverage is provably complete; otherwise the exact plan
//! is the default. (WTLIntelGfx metal2vulkan, LGPL-3.0-or-
//! later, oracle only; see `docs/reference/wtl-metal2vulkan.md`,
//! round 81.)
//!
//! Fragment shaders calling `air.get_num_samples` need the
//! pipeline's exact raster sample count baked in, because
//! Vulkan has no shader-side query for it. Unknown or
//! invalid counts fail visibly instead of guessing.
//!
//! Call-site expectation: the compute encoder has no
//! `dispatchThreads` path yet, so nothing calls this today.
//! When it lands, encoding must ask [`plan_exact_dispatch`]
//! once per dispatch and issue exactly the planned
//! dispatches; pipeline creation for a fragment shader that
//! uses `get_num_samples` must ask
//! [`require_raster_sample_count`] and refuse on error.

use std::fmt;

/// Largest threadgroup (product of the three axes) the
/// planner accepts. Matches Metal's
/// `maxTotalThreadsPerThreadgroup` floor of 1024 on Apple
/// GPUs and Vulkan's guaranteed
/// `maxComputeWorkGroupInvocations` minimum, so a planned
/// local size is dispatchable on either side.
pub const MAX_THREADS_PER_THREADGROUP: u64 = 1024;

/// Most regions an exact plan ever contains: two parts per
/// axis (whole-threadgroup part, remainder part) over three
/// axes.
pub const MAX_EXACT_REGIONS: usize = 8;

/// A 3D size: a thread grid, a threadgroup, an origin, or a
/// workgroup count, depending on where it sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DispatchSize {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl DispatchSize {
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    fn axes(self) -> [u32; 3] {
        [self.x, self.y, self.z]
    }

    /// Product of the axes, `None` on `u64` overflow.
    pub fn volume(self) -> Option<u64> {
        self.axes()
            .into_iter()
            .try_fold(1u64, |acc, axis| acc.checked_mul(u64::from(axis)))
    }
}

/// Which axis a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchAxis {
    X,
    Y,
    Z,
}

impl fmt::Display for DispatchAxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::X => write!(f, "x"),
            Self::Y => write!(f, "y"),
            Self::Z => write!(f, "z"),
        }
    }
}

/// Why a dispatch or sample-count requirement was refused.
/// Every refusal is typed and visible; nothing falls back
/// to a rounded-up dispatch or a guessed sample count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDispatchError {
    /// `threadsPerGrid` has a zero axis; Metal grids are
    /// at least 1 on every axis.
    ZeroGridDimension { axis: DispatchAxis },
    /// `threadsPerThreadgroup` has a zero axis.
    ZeroThreadgroupDimension { axis: DispatchAxis },
    /// The threadgroup product exceeds
    /// [`MAX_THREADS_PER_THREADGROUP`].
    ThreadgroupTooLarge { threads: u128, cap: u64 },
    /// A volume or count overflowed `u64`.
    Overflow { what: &'static str },
    /// The fragment shader uses `get_num_samples` but the
    /// pipeline's raster sample count is unknown.
    UnknownRasterSampleCount,
    /// The raster sample count is not one of 1, 2, 4, 8,
    /// 16, 32, 64.
    InvalidRasterSampleCount { count: u32 },
}

impl fmt::Display for ExactDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroGridDimension { axis } => {
                write!(f, "threadsPerGrid.{axis} is zero")
            }
            Self::ZeroThreadgroupDimension { axis } => {
                write!(f, "threadsPerThreadgroup.{axis} is zero")
            }
            Self::ThreadgroupTooLarge { threads, cap } => {
                write!(f, "threadgroup of {threads} threads exceeds the {cap} cap")
            }
            Self::Overflow { what } => write!(f, "{what} overflows u64"),
            Self::UnknownRasterSampleCount => write!(
                f,
                "fragment shader uses get_num_samples but the raster \
                 sample count is unknown"
            ),
            Self::InvalidRasterSampleCount { count } => write!(
                f,
                "raster sample count {count} is not one of \
                 1, 2, 4, 8, 16, 32, 64"
            ),
        }
    }
}

impl std::error::Error for ExactDispatchError {}

/// One rectangular piece of an exact plan: dispatch
/// `groups` workgroups of `local_size` threads, with the
/// logical grid offset by `origin`. `local_size` divides
/// `extent` on every axis and `groups * local_size ==
/// extent`, so the region runs exactly `extent` threads
/// with no surplus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchRegion {
    pub origin: DispatchSize,
    pub extent: DispatchSize,
    pub local_size: DispatchSize,
    pub groups: DispatchSize,
}

impl DispatchRegion {
    /// Threads this region launches; equals its extent
    /// volume by construction.
    pub fn invocations(&self) -> u64 {
        // Extent is a sub-box of a grid whose volume was
        // checked, so this cannot overflow.
        self.extent.volume().unwrap_or(u64::MAX)
    }
}

/// How to dispatch one `dispatchThreads` call exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDispatchPlan {
    /// The grid is an exact multiple of the threadgroup on
    /// every axis: one dispatch of `groups` whole
    /// workgroups of `local_size` threads.
    WholeWorkgroups {
        groups: DispatchSize,
        local_size: DispatchSize,
    },
    /// Boundary threadgroups are smaller than the
    /// threadgroup: at most [`MAX_EXACT_REGIONS`] region
    /// dispatches that cover the grid exactly, with no
    /// overlap and no surplus invocation.
    ExactRegions { regions: Vec<DispatchRegion> },
}

impl ExactDispatchPlan {
    /// Vulkan dispatches the executor must issue.
    pub fn dispatch_count(&self) -> usize {
        match self {
            Self::WholeWorkgroups { .. } => 1,
            Self::ExactRegions { regions } => regions.len(),
        }
    }

    /// Threads launched in total; equals the grid volume.
    pub fn total_invocations(&self) -> u64 {
        match self {
            Self::WholeWorkgroups { groups, local_size } => groups
                .volume()
                .and_then(|g| local_size.volume().and_then(|l| g.checked_mul(l)))
                .unwrap_or(u64::MAX),
            Self::ExactRegions { regions } => regions.iter().map(DispatchRegion::invocations).sum(),
        }
    }
}

const AXES: [DispatchAxis; 3] = [DispatchAxis::X, DispatchAxis::Y, DispatchAxis::Z];

/// Plan an exact `dispatchThreads` launch.
///
/// Refuses a zero axis in either size, a threadgroup over
/// [`MAX_THREADS_PER_THREADGROUP`], and a grid volume that
/// overflows `u64`. Otherwise the plan covers the grid
/// exactly: whole workgroups when every axis divides, else
/// at most eight regions.
pub fn plan_exact_dispatch(
    threads_per_grid: DispatchSize,
    threads_per_threadgroup: DispatchSize,
) -> Result<ExactDispatchPlan, ExactDispatchError> {
    let grid = threads_per_grid.axes();
    let group = threads_per_threadgroup.axes();
    for (axis, &value) in AXES.iter().zip(&grid) {
        if value == 0 {
            return Err(ExactDispatchError::ZeroGridDimension { axis: *axis });
        }
    }
    for (axis, &value) in AXES.iter().zip(&group) {
        if value == 0 {
            return Err(ExactDispatchError::ZeroThreadgroupDimension { axis: *axis });
        }
    }
    // u128 so a huge threadgroup reports its real size
    // against the cap instead of wrapping.
    let threads: u128 = group.iter().map(|&v| u128::from(v)).product();
    if threads > u128::from(MAX_THREADS_PER_THREADGROUP) {
        return Err(ExactDispatchError::ThreadgroupTooLarge {
            threads,
            cap: MAX_THREADS_PER_THREADGROUP,
        });
    }
    if threads_per_grid.volume().is_none() {
        return Err(ExactDispatchError::Overflow {
            what: "threadsPerGrid volume",
        });
    }

    if grid.iter().zip(&group).all(|(g, t)| g % t == 0) {
        return Ok(ExactDispatchPlan::WholeWorkgroups {
            groups: DispatchSize::new(grid[0] / group[0], grid[1] / group[1], grid[2] / group[2]),
            local_size: threads_per_threadgroup,
        });
    }

    // Per axis: [whole part (origin 0, extent floor*t),
    // remainder part (origin floor*t, extent grid % t)].
    // Either part can be empty; empty combinations drop out.
    let parts: [[(u32, u32); 2]; 3] = std::array::from_fn(|i| {
        let whole = grid[i] / group[i] * group[i];
        [(0, whole), (whole, grid[i] - whole)]
    });
    let mut regions = Vec::with_capacity(MAX_EXACT_REGIONS);
    for &(ox, ex) in &parts[0] {
        for &(oy, ey) in &parts[1] {
            for &(oz, ez) in &parts[2] {
                if ex == 0 || ey == 0 || ez == 0 {
                    continue;
                }
                let extent = DispatchSize::new(ex, ey, ez);
                let local_size =
                    DispatchSize::new(group[0].min(ex), group[1].min(ey), group[2].min(ez));
                // local divides extent per axis: extent is a
                // multiple of the threadgroup axis (whole
                // part) or smaller than it (remainder part,
                // where local == extent).
                let groups =
                    DispatchSize::new(ex / local_size.x, ey / local_size.y, ez / local_size.z);
                regions.push(DispatchRegion {
                    origin: DispatchSize::new(ox, oy, oz),
                    extent,
                    local_size,
                    groups,
                });
            }
        }
    }
    debug_assert!(!regions.is_empty() && regions.len() <= MAX_EXACT_REGIONS);
    Ok(ExactDispatchPlan::ExactRegions { regions })
}

/// Raster sample counts Metal pipelines accept.
pub const VALID_RASTER_SAMPLE_COUNTS: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

/// A validated raster sample count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RasterSampleCount(u32);

impl RasterSampleCount {
    pub fn new(count: u32) -> Result<Self, ExactDispatchError> {
        if VALID_RASTER_SAMPLE_COUNTS.contains(&count) {
            Ok(Self(count))
        } else {
            Err(ExactDispatchError::InvalidRasterSampleCount { count })
        }
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// Resolve the sample count a fragment shader needs.
///
/// A shader that uses `get_num_samples` must get the
/// pipeline's exact count: `None` (unknown) and counts
/// outside [`VALID_RASTER_SAMPLE_COUNTS`] are typed
/// refusals, never a guess. A shader that does not use it
/// needs nothing and resolves to `None` whatever the
/// pipeline carries.
pub fn require_raster_sample_count(
    uses_get_num_samples: bool,
    pipeline_sample_count: Option<u32>,
) -> Result<Option<RasterSampleCount>, ExactDispatchError> {
    if !uses_get_num_samples {
        return Ok(None);
    }
    match pipeline_sample_count {
        None => Err(ExactDispatchError::UnknownRasterSampleCount),
        Some(count) => RasterSampleCount::new(count).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn size(x: u32, y: u32, z: u32) -> DispatchSize {
        DispatchSize::new(x, y, z)
    }

    /// Expand a plan to per-cell coverage counts and check
    /// the probe gate: every grid cell covered exactly
    /// once, nothing outside the grid, region count within
    /// the cap, local size dividing extent, no surplus.
    fn assert_exact_cover(grid: DispatchSize, group: DispatchSize) {
        let plan = plan_exact_dispatch(grid, group)
            .unwrap_or_else(|e| panic!("grid {grid:?} group {group:?}: {e}"));
        assert_eq!(
            plan.total_invocations(),
            grid.volume().unwrap(),
            "surplus or missing invocations: grid {grid:?} group {group:?}"
        );
        let regions: Vec<DispatchRegion> = match &plan {
            ExactDispatchPlan::WholeWorkgroups { groups, local_size } => {
                assert_eq!(*local_size, group);
                vec![DispatchRegion {
                    origin: size(0, 0, 0),
                    extent: grid,
                    local_size: *local_size,
                    groups: *groups,
                }]
            }
            ExactDispatchPlan::ExactRegions { regions } => {
                assert!(
                    regions.len() <= MAX_EXACT_REGIONS,
                    "{} regions for grid {grid:?} group {group:?}",
                    regions.len()
                );
                assert!(!regions.is_empty());
                regions.clone()
            }
        };
        let mut cover: HashMap<(u32, u32, u32), u32> = HashMap::new();
        for region in &regions {
            for axis in 0..3 {
                let (extent, local, groups) = (
                    region.extent.axes()[axis],
                    region.local_size.axes()[axis],
                    region.groups.axes()[axis],
                );
                assert_eq!(local, group.axes()[axis].min(extent));
                assert_eq!(groups * local, extent, "local must divide extent");
            }
            assert!(region.local_size.volume().unwrap() <= MAX_THREADS_PER_THREADGROUP);
            for x in region.origin.x..region.origin.x + region.extent.x {
                for y in region.origin.y..region.origin.y + region.extent.y {
                    for z in region.origin.z..region.origin.z + region.extent.z {
                        *cover.entry((x, y, z)).or_default() += 1;
                    }
                }
            }
        }
        assert_eq!(
            cover.len() as u64,
            grid.volume().unwrap(),
            "coverage size: grid {grid:?} group {group:?}"
        );
        assert!(
            cover.values().all(|&n| n == 1),
            "overlap or gap: grid {grid:?} group {group:?}"
        );
        assert!(cover
            .keys()
            .all(|&(x, y, z)| x < grid.x && y < grid.y && z < grid.z));
    }

    #[test]
    fn exact_cover_over_small_grids_and_threadgroups() {
        let groups = [
            size(1, 1, 1),
            size(2, 1, 1),
            size(1, 3, 1),
            size(4, 4, 1),
            size(3, 5, 2),
            size(8, 8, 8),
            size(16, 1, 1),
            size(7, 7, 7),
            size(32, 32, 1),
        ];
        for group in groups {
            for gx in 1..=17u32 {
                for gy in [1u32, 2, 3, 5, 8, 13, 16] {
                    for gz in [1u32, 2, 4, 9] {
                        assert_exact_cover(size(gx, gy, gz), group);
                    }
                }
            }
        }
    }

    #[test]
    fn whole_workgroups_fast_path_only_when_exact() {
        assert_eq!(
            plan_exact_dispatch(size(64, 32, 4), size(16, 8, 4)).unwrap(),
            ExactDispatchPlan::WholeWorkgroups {
                groups: size(4, 4, 1),
                local_size: size(16, 8, 4),
            }
        );
        // One remainder axis is enough to leave the fast path.
        let plan = plan_exact_dispatch(size(64, 33, 4), size(16, 8, 4)).unwrap();
        assert!(matches!(plan, ExactDispatchPlan::ExactRegions { .. }));
        assert_eq!(plan.dispatch_count(), 2);
    }

    #[test]
    fn boundary_regions_are_smaller_not_padded() {
        // 10 = 8 + 2 on x, exact on y: whole strip plus a
        // 2-wide boundary strip with local size 2.
        let plan = plan_exact_dispatch(size(10, 8, 1), size(8, 8, 1)).unwrap();
        let ExactDispatchPlan::ExactRegions { regions } = plan else {
            panic!("expected exact regions");
        };
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].extent, size(8, 8, 1));
        assert_eq!(regions[0].local_size, size(8, 8, 1));
        assert_eq!(regions[1].origin, size(8, 0, 0));
        assert_eq!(regions[1].extent, size(2, 8, 1));
        assert_eq!(regions[1].local_size, size(2, 8, 1));
        assert_eq!(regions[1].groups, size(1, 1, 1));
    }

    #[test]
    fn grid_smaller_than_threadgroup_is_one_region() {
        let plan = plan_exact_dispatch(size(3, 2, 1), size(8, 8, 8)).unwrap();
        let ExactDispatchPlan::ExactRegions { regions } = plan else {
            panic!("expected exact regions");
        };
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].local_size, size(3, 2, 1));
        assert_eq!(regions[0].groups, size(1, 1, 1));
    }

    #[test]
    fn worst_case_is_eight_regions() {
        // Remainder on every axis with a whole part too.
        let plan = plan_exact_dispatch(size(9, 9, 9), size(8, 8, 8)).unwrap();
        assert_eq!(plan.dispatch_count(), MAX_EXACT_REGIONS);
    }

    #[test]
    fn refusals_are_typed() {
        for (grid, axis) in [
            (size(0, 1, 1), DispatchAxis::X),
            (size(1, 0, 1), DispatchAxis::Y),
            (size(1, 1, 0), DispatchAxis::Z),
        ] {
            assert_eq!(
                plan_exact_dispatch(grid, size(1, 1, 1)),
                Err(ExactDispatchError::ZeroGridDimension { axis })
            );
        }
        for (group, axis) in [
            (size(0, 1, 1), DispatchAxis::X),
            (size(1, 0, 1), DispatchAxis::Y),
            (size(1, 1, 0), DispatchAxis::Z),
        ] {
            assert_eq!(
                plan_exact_dispatch(size(1, 1, 1), group),
                Err(ExactDispatchError::ZeroThreadgroupDimension { axis })
            );
        }
        assert_eq!(
            plan_exact_dispatch(size(2048, 1, 1), size(1025, 1, 1)),
            Err(ExactDispatchError::ThreadgroupTooLarge {
                threads: 1025,
                cap: MAX_THREADS_PER_THREADGROUP,
            })
        );
        assert_eq!(
            plan_exact_dispatch(size(64, 64, 1), size(32, 33, 1)),
            Err(ExactDispatchError::ThreadgroupTooLarge {
                threads: 1056,
                cap: MAX_THREADS_PER_THREADGROUP,
            })
        );
        // At the cap is fine, however it is factored.
        assert!(plan_exact_dispatch(size(32, 32, 1), size(32, 32, 1)).is_ok());
        assert!(plan_exact_dispatch(size(1024, 1, 1), size(1024, 1, 1)).is_ok());
        // Huge threadgroup reports its size, no wrap.
        assert_eq!(
            plan_exact_dispatch(size(1, 1, 1), size(u32::MAX, u32::MAX, 1)),
            Err(ExactDispatchError::ThreadgroupTooLarge {
                threads: u128::from(u32::MAX) * u128::from(u32::MAX),
                cap: MAX_THREADS_PER_THREADGROUP,
            })
        );
        assert_eq!(
            plan_exact_dispatch(size(u32::MAX, u32::MAX, u32::MAX), size(1, 1, 1)),
            Err(ExactDispatchError::Overflow {
                what: "threadsPerGrid volume",
            })
        );
    }

    #[test]
    fn raster_sample_count_rules() {
        for count in VALID_RASTER_SAMPLE_COUNTS {
            assert_eq!(
                require_raster_sample_count(true, Some(count)).unwrap(),
                Some(RasterSampleCount::new(count).unwrap())
            );
            assert_eq!(RasterSampleCount::new(count).unwrap().get(), count);
        }
        assert_eq!(
            require_raster_sample_count(true, None),
            Err(ExactDispatchError::UnknownRasterSampleCount)
        );
        for count in [0u32, 3, 5, 6, 12, 24, 48, 128, u32::MAX] {
            assert_eq!(
                require_raster_sample_count(true, Some(count)),
                Err(ExactDispatchError::InvalidRasterSampleCount { count })
            );
        }
        // Not using get_num_samples needs nothing, known or not.
        assert_eq!(require_raster_sample_count(false, None), Ok(None));
        assert_eq!(require_raster_sample_count(false, Some(4)), Ok(None));
        assert_eq!(require_raster_sample_count(false, Some(3)), Ok(None));
    }
}
