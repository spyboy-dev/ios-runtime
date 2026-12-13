//! ADPF hint probe (host-side): absent API falls back
//! clean, target math, perf-mask intersect, the
//! shader-compile exclusion, and multi-thread ranking
//! under a cap (frame thread kept past the compile pool
//! it shares a name prefix with). Runs in the host-tests job;
//! on x86_64 Linux there is no libandroid.so, which is
//! exactly the absent-API path Android < 13 takes.

use android_bridge::adpf::{
    api_available, classify_thread_role, intersect_perf, perf_mask_from_max_freqs, placement_plan,
    report_present_work, select_hint_threads, target_ns_for_period, target_ns_for_rate, DropReason,
    HintRole, HintSession, HintThreadCandidate, Placement, ThreadRole,
};

#[test]
fn adpf_probe() {
    // Target math: requested rate, 120 Hz default.
    assert_eq!(target_ns_for_rate(120), 8_333_333);
    assert_eq!(target_ns_for_rate(60), 16_666_667);
    assert_eq!(target_ns_for_rate(0), 8_333_333);
    assert_eq!(target_ns_for_period(0), 8_333_333);
    assert_eq!(target_ns_for_period(16_666_667), 16_666_667);

    // Perf mask + inherited intersect (never widened).
    let freqs = [1800, 1800, 1800, 1800, 3200, 3200, 3200, 3200];
    let perf = perf_mask_from_max_freqs(&freqs);
    assert_eq!(perf, 0b1111_0000);
    assert_eq!(intersect_perf(0xff, perf), Some(0xf0));
    assert_eq!(intersect_perf(0x0f, perf), None);

    // Placement: frame threads pin at nice -8,
    // shader-compile workers excluded.
    assert_eq!(
        placement_plan(ThreadRole::DisplayLink, 0xff, perf),
        Some(Placement {
            mask: 0xf0,
            nice: -8
        })
    );
    assert_eq!(placement_plan(ThreadRole::ShaderCompile, 0xff, perf), None);
    assert!(HintSession::create(ThreadRole::ShaderCompile, &[1], 8_333_333).is_none());

    // Absent API: clean fallback, reporting is a no-op.
    #[cfg(not(target_os = "android"))]
    {
        assert!(!api_available());
        assert!(HintSession::create(ThreadRole::DisplayLink, &[1], 8_333_333).is_none());
        report_present_work(5_000_000, 8_333_333);
        report_present_work(25_000_000, 16_666_667);
    }

    // Multi-thread ranking under a cap of five: the
    // window/draw thread shares the `vkfx-` prefix with
    // the shader compile pool and is listed after five
    // pool workers; ranking by role keeps it, prefix
    // grouping would have truncated it away.
    let mut candidates: Vec<HintThreadCandidate> = (0..5)
        .map(|i| HintThreadCandidate::new(20 + i, format!("vkfx-compile-{i}")))
        .collect();
    candidates.push(HintThreadCandidate::new(30, "vkfx-window"));
    candidates.push(HintThreadCandidate::new(31, "gpu-submit"));
    candidates.push(HintThreadCandidate::new(32, "gpu-complete"));
    candidates.push(HintThreadCandidate::new(33, "gpu-service"));
    candidates.push(HintThreadCandidate::new(34, "display-vsync"));
    candidates.push(HintThreadCandidate::new(35, "host-io"));
    let sel = select_hint_threads(&candidates, 5);
    assert_eq!(sel.kept_tids(), vec![30, 31, 32, 33, 34]);
    assert_eq!(sel.kept[0].role, HintRole::FrameDraw);
    assert_eq!(sel.dropped_tids(), vec![35, 20, 21, 22, 23, 24]);
    assert!(sel.dropped.iter().all(|d| d.reason == DropReason::Cap));
    // Explicit role beats a misleading name.
    assert_eq!(
        classify_thread_role("vkfx-compile-9", Some(HintRole::FrameDraw)),
        HintRole::FrameDraw
    );
    assert_eq!(
        classify_thread_role("vkfx-window-draw", Some(HintRole::Worker)),
        HintRole::Worker
    );
    // create_ranked reports the ranked set and excludes
    // other/worker threads even with cap room; without
    // the API no session is created.
    let (session, sel) = HintSession::create_ranked(&candidates, 99, target_ns_for_rate(120));
    #[cfg(not(target_os = "android"))]
    {
        assert!(session.is_none());
        assert_eq!(sel.kept_tids(), vec![30, 31, 32, 33, 34]);
        assert_eq!(sel.dropped_tids(), vec![35, 20, 21, 22, 23, 24]);
        assert!(sel.dropped.iter().all(|d| d.reason == DropReason::Excluded));
    }
    drop(session);
    println!(
        "ADPF ranking kept_cap5={:?} dropped_cap5={:?}",
        select_hint_threads(&candidates, 5).kept_tids(),
        select_hint_threads(&candidates, 5).dropped_tids(),
    );

    println!(
        "ADPF api_available={} target_120hz_ns={} target_60hz_ns={} \
         target_default_ns={} perf_mask={:#x} intersect_ff={:?} \
         intersect_0f={:?} display_placement={:?} compile_placement={:?}",
        api_available(),
        target_ns_for_rate(120),
        target_ns_for_rate(60),
        target_ns_for_rate(0),
        perf,
        intersect_perf(0xff, perf),
        intersect_perf(0x0f, perf),
        placement_plan(ThreadRole::DisplayLink, 0xff, perf),
        placement_plan(ThreadRole::ShaderCompile, 0xff, perf),
    );
}
