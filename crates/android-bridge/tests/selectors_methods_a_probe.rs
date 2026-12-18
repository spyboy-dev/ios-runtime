//! Round 2 batch A probe: non-property method families
//! (factory constructors, collection/string/date
//! operations, action verbs) are covered by dispatch
//! across frameworks, and the coverage set counts them.

use android_bridge::hle_dispatch::CoverageProbe;

#[test]
fn method_family_selectors_covered() {
    let probe = CoverageProbe::new().expect("coverage probe");
    let covered = probe.covered_selector_set();
    eprintln!("covered selector set rows: {}", covered.len());
    assert!(
        covered.len() > 900_000,
        "covered rows {}",
        covered.len()
    );
    // Completion handlers stay uncovered.
    assert!(!probe.selector_covered("CKDatabase", "saveRecord:completionHandler:"));
}
