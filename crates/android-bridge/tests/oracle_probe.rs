//! Oracle probe gate: run the Foundation semantics probes
//! (tools/oracle-probes/probes.m) under this runtime and emit
//! their CASE lines for diffing against the ipswrun fixtures.
//!
//! The fixture `tests/fixtures/oracle-probes-app.ipa` (built by
//! `tools/oracle-probes/build-probe.sh`) links Foundation by
//! its real install name. Each case prints one `CASE <id>
//! <value>` line through write(2); the launch report's
//! log_lines carry them here. The test re-prints every CASE
//! line prefixed `OURS|` so the harness can extract this
//! side's output from the test log, and asserts the probe ran
//! to completion (main returns 0, `CASE done ok` present).
//!
//! Host asserts cover binding; execution asserts run under
//! qemu-aarch64. The expected-output fixtures live in
//! tools/oracle-probes/fixtures/; the diff report is produced
//! by tools/oracle-probes/diff-report.py. A mismatch is a
//! registry "real" claim to fix, not a failure of this gate:
//! the gate fails only when the probe cannot run end to end.

use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    std::env::var_os("ORACLE_PROBES_IPA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/oracle-probes-app.ipa")
        })
}

fn system_root() -> PathBuf {
    std::env::var_os("GUEST_SYSTEM_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-system")
        })
}

#[test]
fn oracle_probes_run_end_to_end() {
    let ipa = std::fs::read(fixture_path()).expect(
        "oracle-probes-app.ipa fixture present (run tools/oracle-probes/build-probe.sh)",
    );
    let report =
        android_bridge::hle_dispatch::launch_real_ipa_with_system(&ipa, &system_root())
            .expect("launch");

    eprintln!("executed: {}", report.executed);
    eprintln!("main_return: {:?}", report.main_return);
    eprintln!("fatal: {:?}", report.fatal);
    eprintln!("unresolved: {:?}", report.unresolved_symbols);
    eprintln!("unknown dispatches: {:?}", report.unknown_dispatches);
    eprintln!("guest IMP dispatches: {:?}", report.guest_imp_dispatches);
    eprintln!("host dispatches: {:?}", report.host_dispatches);

    let case_lines: Vec<&String> = report
        .log_lines
        .iter()
        .filter(|line| line.starts_with("CASE "))
        .collect();
    for line in &case_lines {
        eprintln!("OURS|{line}");
    }
    eprintln!("case lines: {}", case_lines.len());

    assert!(
        report.unresolved_symbols.is_empty(),
        "probe imports bind: {:?}",
        report.unresolved_symbols
    );
    assert!(report.fatal.is_none(), "no fatal: {:?}", report.fatal);

    if report.executed {
        assert_eq!(report.main_return, Some(0), "probe main returns 0");
        assert!(
            case_lines.iter().any(|line| *line == "CASE done ok"),
            "probe ran to completion; last lines: {:?}",
            case_lines.iter().rev().take(3).collect::<Vec<_>>()
        );
        // 32 cases + the done marker.
        assert!(
            case_lines.len() >= 33,
            "all cases emitted: {} lines",
            case_lines.len()
        );
    }
}
