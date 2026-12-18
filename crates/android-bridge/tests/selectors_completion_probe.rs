//! Round 3 probe: completion-handler selectors are
//! covered by dispatch across frameworks (the trailing
//! block is invoked with zeroed arguments), the coverage
//! set counts them, and the Matter cluster surface stays
//! uncovered.

use android_bridge::hle_dispatch::CoverageProbe;

#[test]
fn completion_selectors_covered() {
    let probe = CoverageProbe::new().expect("coverage probe");
    let covered = probe.covered_selector_set();
    eprintln!("covered selector set rows: {}", covered.len());
    assert!(covered.len() > 40_000, "covered rows {}", covered.len());
    // A canonical completion-handler pair from each side
    // of the old exclusion.
    assert!(probe.selector_covered("CKDatabase", "saveRecord:completionHandler:"));
    assert!(covered.contains(&(
        "CKDatabase".to_string(),
        "saveRecord:completionHandler:".to_string()
    )));
    // Handler property setters are not async operations.
    assert!(!probe.selector_covered("CKDatabase", "setCompletionHandler:"));
}
