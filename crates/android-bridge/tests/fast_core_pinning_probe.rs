//! Fast-core pinning probe (research round 79): injected
//! topologies prove cluster selection; the affinity and
//! priority attempts return typed results on the host and
//! never panic or fail the caller.

use android_bridge::fast_core::{
    pin_current_thread_to, pin_current_thread_with, select_fast_cluster, try_raise_priority,
    ClusterSelection, NoOpReason, PinOptions, PinOutcome, PriorityOutcome, Topology,
};
use std::path::PathBuf;

fn selected(topology: &Topology) -> Vec<usize> {
    match select_fast_cluster(topology) {
        ClusterSelection::FastCluster { cpus, .. } => cpus,
        other => panic!("expected fast cluster, got {other:?}"),
    }
}

#[test]
fn heterogeneous_4_3_1_selects_prime_plus_big() {
    // 4 little @1.8, 3 big @2.8, 1 prime @3.2 GHz (kHz).
    let topology = Topology::from_max_khz(&[
        Some(1_800_000),
        Some(1_800_000),
        Some(1_800_000),
        Some(1_800_000),
        Some(2_800_000),
        Some(2_800_000),
        Some(2_800_000),
        Some(3_200_000),
    ]);
    // 85% of 3.2 GHz = 2.72 GHz: big + prime, no little.
    assert_eq!(selected(&topology), vec![4, 5, 6, 7]);
    match select_fast_cluster(&topology) {
        ClusterSelection::FastCluster {
            max_khz,
            threshold_khz,
            ..
        } => {
            assert_eq!(max_khz, 3_200_000);
            assert_eq!(threshold_khz, 2_720_000);
        }
        other => panic!("expected fast cluster, got {other:?}"),
    }
}

#[test]
fn homogeneous_is_noop() {
    let topology = Topology::from_max_khz(&[Some(2_400_000); 8]);
    assert_eq!(
        select_fast_cluster(&topology),
        ClusterSelection::NoOp(NoOpReason::Homogeneous { max_khz: 2_400_000 })
    );
}

#[test]
fn missing_cpufreq_is_noop() {
    let topology = Topology::from_max_khz(&[None; 8]);
    assert_eq!(
        select_fast_cluster(&topology),
        ClusterSelection::NoOp(NoOpReason::NoData)
    );
    // One known CPU is not a comparison.
    let mut freqs = [None; 8];
    freqs[7] = Some(3_200_000);
    assert_eq!(
        select_fast_cluster(&Topology::from_max_khz(&freqs)),
        ClusterSelection::NoOp(NoOpReason::InsufficientData { known: 1 })
    );
}

#[test]
fn single_cpu_and_empty_are_noop() {
    assert_eq!(
        select_fast_cluster(&Topology::from_max_khz(&[Some(3_000_000)])),
        ClusterSelection::NoOp(NoOpReason::SingleCpu)
    );
    assert_eq!(
        select_fast_cluster(&Topology::default()),
        ClusterSelection::NoOp(NoOpReason::Empty)
    );
}

#[test]
fn unknown_cpus_are_excluded_not_assumed_fast() {
    // cpu0 unknown, cpu1 little, cpu2 prime: pin only to
    // the known-fast cpu2.
    let topology = Topology::from_max_khz(&[None, Some(1_800_000), Some(3_200_000)]);
    assert_eq!(selected(&topology), vec![2]);
}

#[test]
fn sysfs_layout_reads_cpuinfo_then_scaling() {
    let root = std::env::temp_dir().join(format!("fast-core-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |rel: &str, text: &str| {
        let path: PathBuf = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("cpu0/cpufreq/cpuinfo_max_freq", "1800000\n");
    // cpu1: only scaling_max_freq present (fallback).
    write("cpu1/cpufreq/scaling_max_freq", "2800000\n");
    // cpu2: no cpufreq at all; cpufreq dir missing.
    std::fs::create_dir_all(root.join("cpu2")).unwrap();
    // Non-CPU entries are ignored.
    write("cpufreq/policy0/cpuinfo_max_freq", "9999999\n");
    write("online", "0-2\n");

    let topology = Topology::read_from(&root);
    assert_eq!(topology.cpus.len(), 3);
    assert_eq!(topology.cpus[0].max_khz, Some(1_800_000));
    assert_eq!(topology.cpus[1].max_khz, Some(2_800_000));
    assert_eq!(topology.cpus[2].max_khz, None);
    assert_eq!(selected(&topology), vec![1]);

    // Missing root reads as empty, never an error.
    assert_eq!(
        Topology::read_from(&root.join("does-not-exist")),
        Topology::default()
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn affinity_attempt_returns_typed_result_on_host() {
    // Pinning this test thread to CPU 0: succeeds where the
    // cpuset allows it, typed failure where it does not.
    // Either way the caller continues.
    let outcome = pin_current_thread_to(&[0]);
    assert!(
        matches!(
            outcome,
            PinOutcome::Pinned { .. }
                | PinOutcome::AffinityFailed { .. }
                | PinOutcome::UnsupportedPlatform { .. }
        ),
        "unexpected outcome {outcome:?}"
    );
    // Out-of-range and empty sets never reach the syscall.
    assert!(matches!(
        pin_current_thread_to(&[usize::MAX]),
        PinOutcome::InvalidCpus { .. } | PinOutcome::UnsupportedPlatform { .. }
    ));
    assert!(matches!(
        pin_current_thread_to(&[]),
        PinOutcome::InvalidCpus { .. }
    ));
}

#[test]
fn full_pass_with_injected_topology_is_typed() {
    // Heterogeneous topology whose fast CPUs may not exist
    // on this host: Pinned or AffinityFailed, both typed.
    let topology = Topology::from_max_khz(&[
        Some(1_800_000),
        Some(1_800_000),
        Some(3_200_000),
        Some(3_200_000),
    ]);
    let report = pin_current_thread_with(
        &topology,
        PinOptions {
            raise_priority: false,
            ..PinOptions::default()
        },
    );
    assert_eq!(selected(&topology), vec![2, 3]);
    assert!(
        matches!(
            report.pin,
            PinOutcome::Pinned { .. }
                | PinOutcome::AffinityFailed { .. }
                | PinOutcome::UnsupportedPlatform { .. }
        ),
        "unexpected pin outcome {:?}",
        report.pin
    );
    assert_eq!(report.priority, None);

    // No-op topology: no syscall, typed reason carried.
    let report = pin_current_thread_with(
        &Topology::from_max_khz(&[None; 4]),
        PinOptions {
            raise_priority: false,
            ..PinOptions::default()
        },
    );
    assert_eq!(report.pin, PinOutcome::NoOp(NoOpReason::NoData));
}

#[test]
fn priority_raise_is_typed_and_never_fails_caller() {
    // Target the loosest nice value: already at/above on
    // any normal thread, so nothing is actually changed.
    let outcome = try_raise_priority(19);
    assert!(
        matches!(
            outcome,
            PriorityOutcome::AlreadyAtOrAbove { .. }
                | PriorityOutcome::Raised { .. }
                | PriorityOutcome::Failed { .. }
                | PriorityOutcome::UnsupportedPlatform
        ),
        "unexpected outcome {outcome:?}"
    );
}
