//! Guest task introspection: flavor-specific task rights,
//! port-space accounting, purgeable-memory totals, and
//! processor-set rights validation.
//!
//! Semantics (ipswrun round 53, oracle only): enumerating guest
//! tasks grants rights that depend on the requested flavor — a
//! control flavor can act on the task, read/inspect flavors can
//! only look, and a name flavor can only identify it. The
//! port-space query counts the live names in the task's Mach
//! port space, the purgeable query totals the purgeable regions
//! registered against a task, and processor-set operations are
//! validated against the rights actually held on the set (and
//! those rights survive a snapshot/restore of the registry).
//!
//! Limits: this is the host-side registry the layer answers
//! from; it does not add MIG routines (`task_for_pid`,
//! `processor_set_*`) to the guest trap table, and purgeable
//! regions are registered explicitly rather than discovered
//! from guest mappings.

use std::collections::BTreeMap;
use std::fmt;

use crate::mach_ports::{MachPortRegistry, MachRight};

/// `TASK_FLAVOR_CONTROL` (`mach/task.h`): full control port.
pub const TASK_FLAVOR_CONTROL: u32 = 0;
/// `TASK_FLAVOR_READ`: read port (inspect state, no control).
pub const TASK_FLAVOR_READ: u32 = 1;
/// `TASK_FLAVOR_INSPECT`: inspect port (limited state).
pub const TASK_FLAVOR_INSPECT: u32 = 2;
/// `TASK_FLAVOR_NAME`: name port (identity only).
pub const TASK_FLAVOR_NAME: u32 = 3;

/// Which flavor of task port an enumeration grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskFlavor {
    Control,
    Read,
    Inspect,
    Name,
}

impl TaskFlavor {
    pub fn from_u32(v: u32) -> Option<Self> {
        match v {
            TASK_FLAVOR_CONTROL => Some(Self::Control),
            TASK_FLAVOR_READ => Some(Self::Read),
            TASK_FLAVOR_INSPECT => Some(Self::Inspect),
            TASK_FLAVOR_NAME => Some(Self::Name),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> u32 {
        match self {
            Self::Control => TASK_FLAVOR_CONTROL,
            Self::Read => TASK_FLAVOR_READ,
            Self::Inspect => TASK_FLAVOR_INSPECT,
            Self::Name => TASK_FLAVOR_NAME,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Read => "read",
            Self::Inspect => "inspect",
            Self::Name => "name",
        }
    }

    /// Rights this flavor grants. Strictly nested:
    /// control ⊃ read ⊃ inspect ⊃ name.
    pub fn rights(&self) -> TaskRights {
        match self {
            Self::Control => TaskRights(
                TaskRights::NAME
                    | TaskRights::INSPECT
                    | TaskRights::READ
                    | TaskRights::CONTROL
                    | TaskRights::SUSPEND
                    | TaskRights::TERMINATE,
            ),
            Self::Read => TaskRights(TaskRights::NAME | TaskRights::INSPECT | TaskRights::READ),
            Self::Inspect => TaskRights(TaskRights::NAME | TaskRights::INSPECT),
            Self::Name => TaskRights(TaskRights::NAME),
        }
    }
}

/// One capability over a guest task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskRight {
    Name,
    Inspect,
    Read,
    Control,
    Suspend,
    Terminate,
}

impl TaskRight {
    pub fn bit(&self) -> u32 {
        match self {
            Self::Name => TaskRights::NAME,
            Self::Inspect => TaskRights::INSPECT,
            Self::Read => TaskRights::READ,
            Self::Control => TaskRights::CONTROL,
            Self::Suspend => TaskRights::SUSPEND,
            Self::Terminate => TaskRights::TERMINATE,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Inspect => "inspect",
            Self::Read => "read",
            Self::Control => "control",
            Self::Suspend => "suspend",
            Self::Terminate => "terminate",
        }
    }
}

/// A set of [`TaskRight`]s, as granted by a [`TaskFlavor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TaskRights(pub u32);

impl TaskRights {
    pub const NAME: u32 = 1 << 0;
    pub const INSPECT: u32 = 1 << 1;
    pub const READ: u32 = 1 << 2;
    pub const CONTROL: u32 = 1 << 3;
    pub const SUSPEND: u32 = 1 << 4;
    pub const TERMINATE: u32 = 1 << 5;

    pub fn contains(&self, right: TaskRight) -> bool {
        self.0 & right.bit() != 0
    }

    pub fn is_subset_of(&self, other: TaskRights) -> bool {
        self.0 & !other.0 == 0
    }

    pub fn count(&self) -> u32 {
        self.0.count_ones()
    }
}

/// A right over a processor set. Control can assign tasks and
/// threads to the set; read can list its members; name can only
/// identify it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PsetRight {
    Name,
    Read,
    Control,
}

impl PsetRight {
    pub fn bit(&self) -> u32 {
        match self {
            Self::Name => 1 << 0,
            Self::Read => 1 << 1,
            Self::Control => 1 << 2,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Read => "read",
            Self::Control => "control",
        }
    }
}

/// Typed refusals from the introspection registry. A right that
/// is not held is named, never silently downgraded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskIntrospectionError {
    UnknownTask(u32),
    DuplicateTask(u32),
    UnknownFlavor(u32),
    /// The flavor does not grant this right over the task.
    TaskRightNotGranted {
        task: u32,
        flavor: TaskFlavor,
        right: TaskRight,
    },
    UnknownPset(u32),
    DuplicatePset(u32),
    /// The caller does not hold this right on the processor set.
    PsetRightNotHeld {
        pset: u32,
        right: PsetRight,
    },
    UnknownPurgeableRegion {
        task: u32,
        region: u32,
    },
    DuplicatePurgeableRegion {
        task: u32,
        region: u32,
    },
}

impl fmt::Display for TaskIntrospectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTask(t) => write!(f, "unknown guest task {t}"),
            Self::DuplicateTask(t) => write!(f, "guest task {t} already registered"),
            Self::UnknownFlavor(v) => write!(f, "unknown task flavor {v}"),
            Self::TaskRightNotGranted {
                task,
                flavor,
                right,
            } => write!(
                f,
                "{} flavor does not grant {} right over task {task}",
                flavor.name(),
                right.name()
            ),
            Self::UnknownPset(p) => write!(f, "unknown processor set {p}"),
            Self::DuplicatePset(p) => {
                write!(f, "processor set {p} already registered")
            }
            Self::PsetRightNotHeld { pset, right } => {
                write!(f, "{} right not held on processor set {pset}", right.name())
            }
            Self::UnknownPurgeableRegion { task, region } => {
                write!(f, "unknown purgeable region {region} on task {task}")
            }
            Self::DuplicatePurgeableRegion { task, region } => {
                write!(f, "purgeable region {region} already on task {task}")
            }
        }
    }
}

impl std::error::Error for TaskIntrospectionError {}

/// One enumerated guest task with the rights the flavor granted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSnapshot {
    pub task: u32,
    pub pid: i32,
    pub name: String,
    pub flavor: TaskFlavor,
    pub rights: TaskRights,
}

/// Live counts from a task's Mach port space. `live_ports` is
/// the number of names in the space; the per-right fields sum
/// refcounts over those names, so a name holding send+receive
/// contributes to both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PortSpaceCounts {
    pub live_ports: usize,
    pub send_rights: u32,
    pub receive_rights: u32,
    pub send_once_rights: u32,
    pub port_set_rights: u32,
    pub dead_names: usize,
}

impl PortSpaceCounts {
    pub fn total_rights(&self) -> u32 {
        self.send_rights + self.receive_rights + self.send_once_rights + self.port_set_rights
    }

    /// Count the live port space of `registry`. Derived from
    /// the registry itself, so it cannot drift from the names
    /// actually allocated.
    pub fn from_registry(registry: &MachPortRegistry) -> Self {
        let mut counts = Self {
            live_ports: registry.port_count(),
            ..Default::default()
        };
        for name in registry.port_names() {
            let rights = registry.rights(name).unwrap_or_default();
            if rights.is_empty() {
                counts.dead_names += 1;
            }
            for (right, refs) in rights {
                match right {
                    MachRight::Send => counts.send_rights += refs,
                    MachRight::Receive => counts.receive_rights += refs,
                    MachRight::SendOnce => counts.send_once_rights += refs,
                    MachRight::PortSet => counts.port_set_rights += refs,
                    MachRight::DeadName => counts.dead_names += 1,
                }
            }
        }
        counts
    }
}

/// Purgeable-memory totals for one task (or all tasks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PurgeableTotals {
    pub regions: usize,
    pub total_bytes: u64,
    /// Bytes currently volatile: first to go under pressure.
    pub volatile_bytes: u64,
    pub nonvolatile_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PurgeableRegion {
    bytes: u64,
    volatile: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TaskRecord {
    pid: i32,
    name: String,
    purgeable: BTreeMap<u32, PurgeableRegion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PsetRecord {
    name: String,
    /// Bits of [`PsetRight`] currently held.
    held: u32,
}

/// The task/processor-set registry `DarwinLayer` answers
/// introspection queries from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskIntrospection {
    tasks: BTreeMap<u32, TaskRecord>,
    psets: BTreeMap<u32, PsetRecord>,
}

impl TaskIntrospection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_task(
        &mut self,
        task: u32,
        pid: i32,
        name: impl Into<String>,
    ) -> Result<(), TaskIntrospectionError> {
        if self.tasks.contains_key(&task) {
            return Err(TaskIntrospectionError::DuplicateTask(task));
        }
        self.tasks.insert(
            task,
            TaskRecord {
                pid,
                name: name.into(),
                purgeable: BTreeMap::new(),
            },
        );
        Ok(())
    }

    pub fn remove_task(&mut self, task: u32) -> Result<(), TaskIntrospectionError> {
        self.tasks
            .remove(&task)
            .map(|_| ())
            .ok_or(TaskIntrospectionError::UnknownTask(task))
    }

    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    /// Enumerate every guest task, granting each the rights of
    /// `flavor`. Ordered by task id so repeated enumerations
    /// are stable.
    pub fn enumerate(&self, flavor: TaskFlavor) -> Vec<TaskSnapshot> {
        self.tasks
            .iter()
            .map(|(task, rec)| TaskSnapshot {
                task: *task,
                pid: rec.pid,
                name: rec.name.clone(),
                flavor,
                rights: flavor.rights(),
            })
            .collect()
    }

    /// Enumerate by raw flavor value; an unknown flavor is a
    /// typed refusal, not a default grant.
    pub fn enumerate_flavor(
        &self,
        flavor: u32,
    ) -> Result<Vec<TaskSnapshot>, TaskIntrospectionError> {
        let flavor =
            TaskFlavor::from_u32(flavor).ok_or(TaskIntrospectionError::UnknownFlavor(flavor))?;
        Ok(self.enumerate(flavor))
    }

    /// Validate that `flavor` grants `right` over `task`.
    pub fn require_task_right(
        &self,
        task: u32,
        flavor: TaskFlavor,
        right: TaskRight,
    ) -> Result<TaskRights, TaskIntrospectionError> {
        if !self.tasks.contains_key(&task) {
            return Err(TaskIntrospectionError::UnknownTask(task));
        }
        let rights = flavor.rights();
        if rights.contains(right) {
            Ok(rights)
        } else {
            Err(TaskIntrospectionError::TaskRightNotGranted {
                task,
                flavor,
                right,
            })
        }
    }

    // ------------------------------------------------ purgeable

    pub fn register_purgeable(
        &mut self,
        task: u32,
        region: u32,
        bytes: u64,
        volatile: bool,
    ) -> Result<(), TaskIntrospectionError> {
        let rec = self
            .tasks
            .get_mut(&task)
            .ok_or(TaskIntrospectionError::UnknownTask(task))?;
        if rec.purgeable.contains_key(&region) {
            return Err(TaskIntrospectionError::DuplicatePurgeableRegion { task, region });
        }
        rec.purgeable
            .insert(region, PurgeableRegion { bytes, volatile });
        Ok(())
    }

    /// Mark a region volatile/non-volatile (the
    /// `VM_PURGABLE_SET_STATE` transition), returning the
    /// previous volatility.
    pub fn set_purgeable_volatile(
        &mut self,
        task: u32,
        region: u32,
        volatile: bool,
    ) -> Result<bool, TaskIntrospectionError> {
        let rec = self
            .tasks
            .get_mut(&task)
            .ok_or(TaskIntrospectionError::UnknownTask(task))?;
        let entry = rec
            .purgeable
            .get_mut(&region)
            .ok_or(TaskIntrospectionError::UnknownPurgeableRegion { task, region })?;
        Ok(std::mem::replace(&mut entry.volatile, volatile))
    }

    pub fn unregister_purgeable(
        &mut self,
        task: u32,
        region: u32,
    ) -> Result<u64, TaskIntrospectionError> {
        let rec = self
            .tasks
            .get_mut(&task)
            .ok_or(TaskIntrospectionError::UnknownTask(task))?;
        rec.purgeable
            .remove(&region)
            .map(|r| r.bytes)
            .ok_or(TaskIntrospectionError::UnknownPurgeableRegion { task, region })
    }

    /// Purgeable totals for one task.
    pub fn purgeable_totals(&self, task: u32) -> Result<PurgeableTotals, TaskIntrospectionError> {
        let rec = self
            .tasks
            .get(&task)
            .ok_or(TaskIntrospectionError::UnknownTask(task))?;
        Ok(Self::totals(rec.purgeable.values()))
    }

    /// Purgeable totals across every registered task.
    pub fn purgeable_totals_all(&self) -> PurgeableTotals {
        Self::totals(self.tasks.values().flat_map(|r| r.purgeable.values()))
    }

    fn totals<'a>(regions: impl Iterator<Item = &'a PurgeableRegion>) -> PurgeableTotals {
        let mut totals = PurgeableTotals::default();
        for region in regions {
            totals.regions += 1;
            totals.total_bytes += region.bytes;
            if region.volatile {
                totals.volatile_bytes += region.bytes;
            } else {
                totals.nonvolatile_bytes += region.bytes;
            }
        }
        totals
    }

    // ------------------------------------------------ processor sets

    pub fn register_pset(
        &mut self,
        pset: u32,
        name: impl Into<String>,
        held: &[PsetRight],
    ) -> Result<(), TaskIntrospectionError> {
        if self.psets.contains_key(&pset) {
            return Err(TaskIntrospectionError::DuplicatePset(pset));
        }
        self.psets.insert(
            pset,
            PsetRecord {
                name: name.into(),
                held: held.iter().fold(0, |bits, r| bits | r.bit()),
            },
        );
        Ok(())
    }

    pub fn grant_pset_right(
        &mut self,
        pset: u32,
        right: PsetRight,
    ) -> Result<(), TaskIntrospectionError> {
        let rec = self
            .psets
            .get_mut(&pset)
            .ok_or(TaskIntrospectionError::UnknownPset(pset))?;
        rec.held |= right.bit();
        Ok(())
    }

    pub fn revoke_pset_right(
        &mut self,
        pset: u32,
        right: PsetRight,
    ) -> Result<(), TaskIntrospectionError> {
        let rec = self
            .psets
            .get_mut(&pset)
            .ok_or(TaskIntrospectionError::UnknownPset(pset))?;
        rec.held &= !right.bit();
        Ok(())
    }

    pub fn pset_rights_held(&self, pset: u32) -> Result<u32, TaskIntrospectionError> {
        self.psets
            .get(&pset)
            .map(|r| r.held)
            .ok_or(TaskIntrospectionError::UnknownPset(pset))
    }

    /// Validate a processor-set operation against the rights
    /// actually held. A right not held is a typed refusal
    /// naming the set and the right.
    pub fn require_pset_right(
        &self,
        pset: u32,
        right: PsetRight,
    ) -> Result<(), TaskIntrospectionError> {
        let held = self.pset_rights_held(pset)?;
        if held & right.bit() != 0 {
            Ok(())
        } else {
            Err(TaskIntrospectionError::PsetRightNotHeld { pset, right })
        }
    }

    /// Snapshot the whole registry. Processor-set rights (and
    /// purgeable registrations) are part of the snapshot, so a
    /// restore preserves exactly the rights held at snapshot
    /// time — no widening, no loss.
    pub fn snapshot(&self) -> Self {
        self.clone()
    }

    pub fn restore(&mut self, snapshot: Self) {
        *self = snapshot;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_tasks() -> TaskIntrospection {
        let mut reg = TaskIntrospection::new();
        reg.register_task(1, 101, "guest-app").unwrap();
        reg.register_task(2, 202, "guest-helper").unwrap();
        reg
    }

    #[test]
    fn enumerate_two_tasks_rights_differ_by_flavor() {
        let reg = two_tasks();
        let control = reg.enumerate(TaskFlavor::Control);
        let read = reg.enumerate(TaskFlavor::Read);
        let inspect = reg.enumerate(TaskFlavor::Inspect);
        let name = reg.enumerate(TaskFlavor::Name);
        for set in [&control, &read, &inspect, &name] {
            assert_eq!(set.len(), 2);
            assert_eq!(set[0].pid, 101);
            assert_eq!(set[1].pid, 202);
            assert_eq!(set[0].rights, set[1].rights);
        }
        // Strictly nested, every flavor distinct.
        assert!(name[0].rights.is_subset_of(inspect[0].rights));
        assert!(inspect[0].rights.is_subset_of(read[0].rights));
        assert!(read[0].rights.is_subset_of(control[0].rights));
        assert_eq!(name[0].rights.count(), 1);
        assert_eq!(inspect[0].rights.count(), 2);
        assert_eq!(read[0].rights.count(), 3);
        assert_eq!(control[0].rights.count(), 6);
        assert!(control[0].rights.contains(TaskRight::Terminate));
        assert!(!read[0].rights.contains(TaskRight::Control));
        assert!(!inspect[0].rights.contains(TaskRight::Read));
        assert!(!name[0].rights.contains(TaskRight::Inspect));
        // Raw flavor values round-trip; unknown is refused typed.
        assert_eq!(reg.enumerate_flavor(TASK_FLAVOR_READ).unwrap(), read);
        assert_eq!(
            reg.enumerate_flavor(99),
            Err(TaskIntrospectionError::UnknownFlavor(99))
        );
        assert_eq!(
            reg.require_task_right(1, TaskFlavor::Name, TaskRight::Suspend),
            Err(TaskIntrospectionError::TaskRightNotGranted {
                task: 1,
                flavor: TaskFlavor::Name,
                right: TaskRight::Suspend,
            })
        );
        assert!(reg
            .require_task_right(2, TaskFlavor::Control, TaskRight::Suspend)
            .is_ok());
    }

    #[test]
    fn purgeable_totals_reflect_registered_regions() {
        let mut reg = two_tasks();
        reg.register_purgeable(1, 10, 1_048_576, true).unwrap();
        reg.register_purgeable(1, 11, 524_288, false).unwrap();
        reg.register_purgeable(2, 10, 262_144, true).unwrap();
        let t1 = reg.purgeable_totals(1).unwrap();
        assert_eq!(t1.regions, 2);
        assert_eq!(t1.total_bytes, 1_572_864);
        assert_eq!(t1.volatile_bytes, 1_048_576);
        assert_eq!(t1.nonvolatile_bytes, 524_288);
        let all = reg.purgeable_totals_all();
        assert_eq!(all.regions, 3);
        assert_eq!(all.total_bytes, 1_835_008);
        assert_eq!(all.volatile_bytes, 1_310_720);
        // Volatility flip moves bytes between buckets, total held.
        assert!(!reg.set_purgeable_volatile(1, 11, true).unwrap());
        let t1 = reg.purgeable_totals(1).unwrap();
        assert_eq!(t1.volatile_bytes, 1_572_864);
        assert_eq!(t1.nonvolatile_bytes, 0);
        assert_eq!(reg.unregister_purgeable(1, 10).unwrap(), 1_048_576);
        assert_eq!(reg.purgeable_totals(1).unwrap().total_bytes, 524_288);
        assert_eq!(
            reg.purgeable_totals(77),
            Err(TaskIntrospectionError::UnknownTask(77))
        );
        assert_eq!(
            reg.register_purgeable(1, 11, 1, true),
            Err(TaskIntrospectionError::DuplicatePurgeableRegion {
                task: 1,
                region: 11
            })
        );
    }

    #[test]
    fn invalid_pset_right_refused_typed_and_snapshot_preserves() {
        let mut reg = two_tasks();
        reg.register_pset(1, "default", &[PsetRight::Name, PsetRight::Read])
            .unwrap();
        assert!(reg.require_pset_right(1, PsetRight::Read).is_ok());
        assert_eq!(
            reg.require_pset_right(1, PsetRight::Control),
            Err(TaskIntrospectionError::PsetRightNotHeld {
                pset: 1,
                right: PsetRight::Control,
            })
        );
        assert_eq!(
            reg.require_pset_right(9, PsetRight::Read),
            Err(TaskIntrospectionError::UnknownPset(9))
        );
        // Rights held at snapshot time survive restore exactly:
        // a grant after the snapshot does not leak back, and a
        // revoke after it does not lose the snapshot's rights.
        let snap = reg.snapshot();
        reg.grant_pset_right(1, PsetRight::Control).unwrap();
        reg.revoke_pset_right(1, PsetRight::Read).unwrap();
        assert!(reg.require_pset_right(1, PsetRight::Control).is_ok());
        reg.restore(snap);
        assert!(reg.require_pset_right(1, PsetRight::Read).is_ok());
        assert_eq!(
            reg.require_pset_right(1, PsetRight::Control),
            Err(TaskIntrospectionError::PsetRightNotHeld {
                pset: 1,
                right: PsetRight::Control,
            })
        );
    }

    #[test]
    fn port_space_counts_match_live_registry() {
        let mut ports = MachPortRegistry::new();
        let a = ports.allocate();
        let b = ports.allocate();
        ports.insert_right(a, MachRight::Send).unwrap();
        ports.mod_refs(a, MachRight::Send, 1).unwrap();
        let dead = ports.allocate_dead_name();
        let counts = PortSpaceCounts::from_registry(&ports);
        assert_eq!(counts.live_ports, ports.port_count());
        assert_eq!(counts.live_ports, 3);
        assert_eq!(counts.receive_rights, 2);
        assert_eq!(counts.send_rights, 2);
        assert_eq!(counts.dead_names, 1);
        assert_eq!(counts.total_rights(), 4);
        // Deallocating shrinks the count to the live names.
        ports.deallocate(b).unwrap();
        ports.deallocate(dead).unwrap();
        let counts = PortSpaceCounts::from_registry(&ports);
        assert_eq!(counts.live_ports, 1);
        assert_eq!(counts.dead_names, 0);
        assert_eq!(counts.receive_rights, 1);
    }

    #[test]
    fn layer_probe_two_tasks_port_space_purgeable_pset() {
        // Probe gate through DarwinLayer: two guest tasks,
        // flavor rights differ, port-space count matches the
        // live ports allocated in the Mach port space,
        // purgeable total reflects registered regions, and an
        // unheld processor-set right is refused typed.
        let mut layer = crate::DarwinLayer::new();
        layer.register_guest_task(1, 101, "guest-app").unwrap();
        layer.register_guest_task(2, 202, "guest-helper").unwrap();
        let control = layer.enumerate_guest_tasks(TaskFlavor::Control);
        let name = layer.enumerate_guest_tasks(TaskFlavor::Name);
        assert_eq!(control.len(), 2);
        assert_eq!(name.len(), 2);
        assert_ne!(control[0].rights, name[0].rights);
        assert_eq!(control[0].rights.count(), 6);
        assert_eq!(name[0].rights.count(), 1);

        let before = layer.task_port_space();
        let p1 = layer.mach_port_allocate().unwrap();
        let _p2 = layer.mach_port_allocate().unwrap();
        let _p3 = layer.mach_port_allocate().unwrap();
        let space = layer.task_port_space();
        assert_eq!(space.live_ports, before.live_ports + 3);
        assert_eq!(space.live_ports, layer.port_rights().port_count());
        assert_eq!(space.receive_rights, before.receive_rights + 3);
        layer.mach_port_deallocate(p1).unwrap();
        assert_eq!(layer.task_port_space().live_ports, space.live_ports - 1);

        layer
            .register_task_purgeable(1, 10, 1_048_576, true)
            .unwrap();
        layer
            .register_task_purgeable(1, 11, 524_288, false)
            .unwrap();
        let totals = layer.task_purgeable_totals(1).unwrap();
        assert_eq!(totals.total_bytes, 1_572_864);
        assert_eq!(totals.volatile_bytes, 1_048_576);

        layer
            .register_processor_set(1, "default", &[PsetRight::Name, PsetRight::Read])
            .unwrap();
        assert!(layer
            .require_processor_set_right(1, PsetRight::Read)
            .is_ok());
        assert_eq!(
            layer.require_processor_set_right(1, PsetRight::Control),
            Err(TaskIntrospectionError::PsetRightNotHeld {
                pset: 1,
                right: PsetRight::Control,
            })
        );
    }
}
