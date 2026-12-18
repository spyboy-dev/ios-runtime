//! Batch 8 probe: MapKit, CoreLocation, CoreData, and
//! CloudKit local selectors are covered by dispatch, and
//! the classes route instead of placeholdering.

use android_bridge::hle_dispatch::CoverageProbe;

#[test]
fn data_framework_selectors_covered() {
    let probe = CoverageProbe::new().expect("coverage probe");
    for class in [
        "MKMapView",
        "CLLocationManager",
        "NSManagedObjectContext",
        "CKRecord",
    ] {
        assert!(probe.class_routed(class), "{class} should route");
    }
    for (class, selector) in [
        ("MKMapView", "addAnnotation:"),
        ("CLLocationManager", "authorizationStatus"),
        ("CLLocation", "distanceFromLocation:"),
        ("NSManagedObjectContext", "save:"),
        ("CKRecord", "initWithRecordType:"),
        ("CKRecord", "setObject:forKey:"),
        ("CKOperation", "allowsCellularAccess"),
    ] {
        assert!(
            probe.selector_covered(class, selector),
            "{class} {selector} should be covered"
        );
    }
    // CloudKit completion-handler operations are round 3
    // territory now: covered, trailing block invoked.
    assert!(probe.selector_covered("CKDatabase", "saveRecord:completionHandler:"));
    let covered = probe.covered_selector_set();
    let data_rows = covered
        .iter()
        .filter(|(class, _)| {
            matches!(
                api_registry::class_framework(class),
                Some("MapKit" | "CoreLocation" | "CoreData" | "CloudKit")
            )
        })
        .count();
    eprintln!("selectors_data probe covered rows in four frameworks: {data_rows}");
    assert!(data_rows > 600, "covered rows {data_rows}");
}
