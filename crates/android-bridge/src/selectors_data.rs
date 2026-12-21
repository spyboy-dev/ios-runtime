//! Selector completion batch 8: MapKit, CoreLocation,
//! CoreData, and CloudKit local surface.
//!
//! Batch 2 owns the MapKit/CoreData property pairs. This
//! batch covers the rest of the local (no-server) surface:
//!
//! - CoreLocation and CloudKit property pairs (getter plus
//!   `setX:` setter in the registry) wired to per-object
//!   storage: a setter stores, the getter returns it, unset
//!   reads the typed default. Struct-valued properties are
//!   excluded; they travel in vector registers or stret.
//! - Every `init`/`initWith...` constructor in the four
//!   frameworks returns the receiver and records its first
//!   object argument, so `recordType`, `recordName`, `name`,
//!   and friends read back what the app passed in. The
//!   object is then usable through the property storage
//!   above instead of dying on an unknown selector.
//! - Key-value storage (`setObject:forKey:` /
//!   `objectForKey:` and the KVC spelling) where the
//!   registry declares it: CKRecord fields and managed
//!   object values roundtrip per receiver. Keys are guest
//!   string addresses, so identity is by address; the same
//!   constant string the app set with reads back.
//! - Curated local state with observable behavior:
//!   CLLocationManager authorization and availability,
//!   CLLocation coordinate-derived doubles and haversine
//!   `distanceFromLocation:`, NSManagedObjectContext
//!   change tracking and local save, MKMapView annotation
//!   and overlay membership, CKContainer default container.
//!
//! CloudKit server operations (fetch/save with completion
//! handlers) are not covered: they need the network service
//! and block invocation, and faking their callbacks would
//! report success for data that never left the device.
//! Guest IMPs still win dispatch, so a guest dylib
//! implementation is never shadowed by this host storage.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Frameworks in this batch.
pub(crate) const DATA_FRAMEWORKS: [&str; 4] = ["MapKit", "CoreLocation", "CoreData", "CloudKit"];

/// Frameworks whose property pairs this batch owns. MapKit
/// and CoreData pairs belong to batch 2.
const PAIR_FRAMEWORKS: [&str; 2] = ["CoreLocation", "CloudKit"];

/// Stored value: integer/object lane and floating lane.
pub(crate) type DataValue = (u64, f64);

/// Per-object storage keyed by (receiver, class, key).
/// Property names, `kv:<key addr>`, and internal state keys
/// (`@auth`, `@hasChanges`, ...) share the map.
pub(crate) type DataStorage = HashMap<(u64, String, String), DataValue>;

fn registry_rows() -> &'static HashSet<(&'static str, &'static str, bool)> {
    static ROWS: OnceLock<HashSet<(&'static str, &'static str, bool)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, _)| DATA_FRAMEWORKS.contains(framework))
            .map(|(_, class, selector, is_class)| (*class, *selector, *is_class))
            .collect()
    })
}

fn in_framework(class: &str, frameworks: &[&str]) -> bool {
    matches!(api_registry::class_framework(class), Some(f) if frameworks.contains(&f))
}

fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

fn is_struct_property(property: &str) -> bool {
    let lower = property.to_ascii_lowercase();
    [
        "transform",
        "rect",
        "bounds",
        "region",
        "coordinate",
        "center",
        "insets",
        "matrix",
        "vector",
        "quaternion",
        "euler",
        "contentsize",
        "contentoffset",
        "anchorpoint",
        "frame",
        "size",
        "point",
        "range",
        "timescale",
        "timerange",
        "dimensions",
        "extent",
        "location",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn is_float_property(property: &str) -> bool {
    let lower = property.to_ascii_lowercase();
    [
        "rate",
        "volume",
        "opacity",
        "scale",
        "angle",
        "duration",
        "width",
        "height",
        "radius",
        "zoom",
        "level",
        "gain",
        "pitch",
        "speed",
        "alpha",
        "latitude",
        "longitude",
        "altitude",
        "heading",
        "course",
        "distance",
        "threshold",
        "factor",
        "ratio",
        "interval",
        "delay",
        "accuracy",
        "span",
        "delta",
        "offset",
        "padding",
        "margin",
        "spacing",
        "quality",
        "weight",
        "score",
        "confidence",
        "fraction",
        "percent",
        "multiplier",
        "constant",
        "priority",
        "temperature",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn getter_property(class: &str, selector: &str) -> Option<String> {
    if selector.contains(':') || selector.starts_with("init") {
        return None;
    }
    let rows = registry_rows();
    if !rows.contains(&(class, selector, false)) {
        return None;
    }
    let mut chars = selector.chars();
    let first = chars.next()?;
    let setter = format!("set{}{}:", first.to_ascii_uppercase(), chars.as_str());
    if rows.contains(&(class, setter.as_str(), false)) {
        return Some(selector.to_string());
    }
    if let Some(rest) = selector.strip_prefix("is") {
        if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
            let setter = format!("set{rest}:");
            if rows.contains(&(class, setter.as_str(), false)) {
                let mut chars = rest.chars();
                let first = chars.next()?;
                return Some(format!("{}{}", first.to_ascii_lowercase(), chars.as_str()));
            }
        }
    }
    None
}

fn setter_property(class: &str, selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() {
        return None;
    }
    let rows = registry_rows();
    if !rows.contains(&(class, selector, false)) {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
    if rows.contains(&(class, property.as_str(), false)) {
        return Some(property);
    }
    let bool_getter = format!("is{rest}");
    if rows.contains(&(class, bool_getter.as_str(), false)) {
        return Some(property);
    }
    None
}

fn pair_property(class: &str, selector: &str) -> Option<String> {
    if !in_framework(class, &PAIR_FRAMEWORKS) || is_protocol_class(class) {
        return None;
    }
    let property = getter_property(class, selector).or_else(|| setter_property(class, selector))?;
    if is_struct_property(&property) {
        None
    } else {
        Some(property)
    }
}

/// Key-value selectors wired to per-receiver storage.
const KV_SELECTORS: [&str; 5] = [
    "setObject:forKey:",
    "objectForKey:",
    "setValue:forKey:",
    "valueForKey:",
    "removeObjectForKey:",
];

/// Curated local-state selectors: (class, selector). Every
/// entry is registry-declared; `data_covered` only counts
/// rows the registry actually has.
const CURATED: &[(&str, &str)] = &[
    // CLLocationManager availability and authorization.
    ("CLLocationManager", "locationServicesEnabled"),
    ("CLLocationManager", "headingAvailable"),
    ("CLLocationManager", "isRangingAvailable"),
    ("CLLocationManager", "deferredLocationUpdatesAvailable"),
    ("CLLocationManager", "regionMonitoringAvailable"),
    ("CLLocationManager", "authorizationStatus"),
    ("CLLocationManager", "requestAlwaysAuthorization"),
    ("CLLocationManager", "requestWhenInUseAuthorization"),
    ("CLLocationManager", "startUpdatingLocation"),
    ("CLLocationManager", "stopUpdatingLocation"),
    ("CLLocationManager", "startUpdatingHeading"),
    ("CLLocationManager", "stopUpdatingHeading"),
    (
        "CLLocationManager",
        "startMonitoringSignificantLocationChanges",
    ),
    (
        "CLLocationManager",
        "stopMonitoringSignificantLocationChanges",
    ),
    ("CLLocationManager", "startMonitoringVisits"),
    ("CLLocationManager", "stopMonitoringVisits"),
    ("CLLocationManager", "location"),
    ("CLLocationManager", "heading"),
    // CLLocation derived doubles and distance.
    ("CLLocation", "altitude"),
    ("CLLocation", "ellipsoidalAltitude"),
    ("CLLocation", "horizontalAccuracy"),
    ("CLLocation", "verticalAccuracy"),
    ("CLLocation", "course"),
    ("CLLocation", "courseAccuracy"),
    ("CLLocation", "speed"),
    ("CLLocation", "speedAccuracy"),
    ("CLLocation", "distanceFromLocation:"),
    ("CLLocation", "distanceFrom:"),
    ("CLLocation", "getDistanceFrom:"),
    // NSManagedObjectContext local change tracking.
    ("NSManagedObjectContext", "hasChanges"),
    ("NSManagedObjectContext", "save:"),
    ("NSManagedObjectContext", "insertObject:"),
    ("NSManagedObjectContext", "deleteObject:"),
    ("NSManagedObjectContext", "rollback"),
    ("NSManagedObjectContext", "reset"),
    ("NSManagedObjectContext", "countForFetchRequest:error:"),
    ("NSManagedObjectContext", "processPendingChanges"),
    // MKMapView annotation and overlay membership.
    ("MKMapView", "addAnnotation:"),
    ("MKMapView", "removeAnnotation:"),
    ("MKMapView", "addOverlay:"),
    ("MKMapView", "removeOverlay:"),
    ("MKMapView", "selectAnnotation:animated:"),
    ("MKMapView", "deselectAnnotation:animated:"),
    // CKContainer singleton.
    ("CKContainer", "defaultContainer"),
    ("CKContainer", "containerIdentifier"),
    // Identity getters fed by the recorded init argument.
    ("CKRecord", "recordType"),
    ("CKRecordID", "recordName"),
];

fn is_init(selector: &str) -> bool {
    selector == "init" || selector.starts_with("initWith")
}

/// Whether this batch dispatch handles (class, selector).
/// `is_class_method` matters: constructors and property
/// pairs are instance sends; the curated table mixes both
/// and registry membership decides.
pub(crate) fn data_covers(class: &str, selector: &str, is_class_method: bool) -> bool {
    if !in_framework(class, &DATA_FRAMEWORKS) || is_protocol_class(class) {
        return false;
    }
    let rows = registry_rows();
    if !rows.contains(&(class, selector, is_class_method)) {
        return false;
    }
    if !is_class_method && is_init(selector) {
        return true;
    }
    if !is_class_method && pair_property(class, selector).is_some() {
        return true;
    }
    if !is_class_method && KV_SELECTORS.contains(&selector) {
        return true;
    }
    CURATED.contains(&(class, selector))
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set. Instance and class rows both
/// count once per declaring pair.
pub(crate) fn data_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    let mut seen = HashSet::new();
    for (framework, class, selector, is_class) in api_registry::SELECTORS {
        if !DATA_FRAMEWORKS.contains(framework) {
            continue;
        }
        if data_covers(class, selector, *is_class)
            && seen.insert((class.to_string(), selector.to_string()))
        {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

fn get(storage: &DataStorage, addr: u64, class: &str, key: &str) -> DataValue {
    storage
        .get(&(addr, class.to_string(), key.to_string()))
        .copied()
        .unwrap_or((0, 0.0))
}

fn put(storage: &mut DataStorage, addr: u64, class: &str, key: &str, value: DataValue) {
    storage.insert((addr, class.to_string(), key.to_string()), value);
}

/// Record constructor arguments worth reading back: the
/// first object argument (record type, record name, model
/// name) and, for CLLocation, the coordinate doubles in
/// argument order.
fn record_init(storage: &mut DataStorage, class: &str, call: &MsgCall) {
    let addr = call.object_addr;
    if let Some(&first) = call.args.ints.first() {
        if first != 0 {
            put(storage, addr, class, "@initArg", (first, 0.0));
        }
    }
    if class == "CLLocation" {
        // initWithLatitude:longitude: and the
        // initWithCoordinate:... family both lead with the
        // latitude/longitude doubles.
        put(storage, addr, class, "@latitude", (0, call.args.double(0)));
        put(storage, addr, class, "@longitude", (0, call.args.double(1)));
        // initWithCoordinate:altitude:horizontalAccuracy:
        // verticalAccuracy:... carries the rest in order.
        if call.selector.contains("altitude:") {
            put(storage, addr, class, "altitude", (0, call.args.double(2)));
            put(
                storage,
                addr,
                class,
                "horizontalAccuracy",
                (0, call.args.double(3)),
            );
            put(
                storage,
                addr,
                class,
                "verticalAccuracy",
                (0, call.args.double(4)),
            );
            if call.selector.contains("course:") {
                put(storage, addr, class, "course", (0, call.args.double(5)));
                if call.selector.contains("courseAccuracy:") {
                    put(
                        storage,
                        addr,
                        class,
                        "courseAccuracy",
                        (0, call.args.double(6)),
                    );
                    put(storage, addr, class, "speed", (0, call.args.double(7)));
                } else if call.selector.contains("speed:") {
                    put(storage, addr, class, "speed", (0, call.args.double(6)));
                }
            }
        }
    }
}

fn haversine_meters(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const EARTH_RADIUS_M: f64 = 6_371_000.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * a.sqrt().asin()
}

/// Dispatch one batch 8 send. `None` when not covered, so
/// the caller keeps walking the superclass chain.
pub(crate) fn data_dispatch(
    storage: &mut DataStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if !data_covers(class, &call.selector, call.is_class_method) {
        return None;
    }
    let addr = call.object_addr;
    let selector = call.selector.as_str();

    if !call.is_class_method && is_init(selector) {
        record_init(storage, class, call);
        return Some(Ok(MsgSendResult::Value(addr)));
    }

    if let Some(property) = pair_property(class, selector) {
        if setter_property(class, selector).is_some() {
            put(
                storage,
                addr,
                class,
                &property,
                (call.args.ints[0], call.args.double(0)),
            );
            return Some(Ok(MsgSendResult::Void));
        }
        let (int_lane, float_lane) = get(storage, addr, class, &property);
        return Some(Ok(if is_float_property(&property) {
            MsgSendResult::Double(float_lane)
        } else {
            MsgSendResult::Value(int_lane)
        }));
    }

    match selector {
        "setObject:forKey:" | "setValue:forKey:" => {
            let key = format!("kv:{:#x}", call.args.ints[1]);
            put(
                storage,
                addr,
                class,
                &key,
                (call.args.ints[0], call.args.double(0)),
            );
            return Some(Ok(MsgSendResult::Void));
        }
        "objectForKey:" | "valueForKey:" => {
            let key = format!("kv:{:#x}", call.args.ints[0]);
            let (value, _) = get(storage, addr, class, &key);
            return Some(Ok(MsgSendResult::Value(value)));
        }
        "removeObjectForKey:" => {
            let key = format!("kv:{:#x}", call.args.ints[0]);
            storage.remove(&(addr, class.to_string(), key));
            return Some(Ok(MsgSendResult::Void));
        }
        _ => {}
    }

    // Curated local state.
    let result = match (class, selector) {
        ("CLLocationManager", "locationServicesEnabled")
        | ("CLLocationManager", "headingAvailable")
        | ("CLLocationManager", "isRangingAvailable")
        | ("CLLocationManager", "deferredLocationUpdatesAvailable")
        | ("CLLocationManager", "regionMonitoringAvailable") => MsgSendResult::Value(1),
        ("CLLocationManager", "authorizationStatus") => {
            let (status, _) = get(storage, addr, class, "@auth");
            // Default authorizedWhenInUse; the request
            // selectors below move it.
            MsgSendResult::Value(if status == 0 { 4 } else { status })
        }
        ("CLLocationManager", "requestAlwaysAuthorization") => {
            put(storage, addr, class, "@auth", (3, 0.0));
            MsgSendResult::Void
        }
        ("CLLocationManager", "requestWhenInUseAuthorization") => {
            put(storage, addr, class, "@auth", (4, 0.0));
            MsgSendResult::Void
        }
        ("CLLocationManager", "location") | ("CLLocationManager", "heading") => {
            MsgSendResult::Value(0)
        }
        ("CLLocation", "altitude")
        | ("CLLocation", "ellipsoidalAltitude")
        | ("CLLocation", "horizontalAccuracy")
        | ("CLLocation", "verticalAccuracy")
        | ("CLLocation", "course")
        | ("CLLocation", "courseAccuracy")
        | ("CLLocation", "speed")
        | ("CLLocation", "speedAccuracy") => {
            let key = if selector == "ellipsoidalAltitude" {
                "altitude"
            } else {
                selector
            };
            MsgSendResult::Double(get(storage, addr, class, key).1)
        }
        ("CLLocation", "distanceFromLocation:")
        | ("CLLocation", "distanceFrom:")
        | ("CLLocation", "getDistanceFrom:") => {
            let other = call.args.ints[0];
            let (_, lat1) = get(storage, addr, class, "@latitude");
            let (_, lon1) = get(storage, addr, class, "@longitude");
            let (_, lat2) = get(storage, other, class, "@latitude");
            let (_, lon2) = get(storage, other, class, "@longitude");
            MsgSendResult::Double(haversine_meters(lat1, lon1, lat2, lon2))
        }
        ("NSManagedObjectContext", "hasChanges") => {
            MsgSendResult::Value(get(storage, addr, class, "@hasChanges").0)
        }
        ("NSManagedObjectContext", "save:") => {
            put(storage, addr, class, "@hasChanges", (0, 0.0));
            MsgSendResult::Value(1)
        }
        ("NSManagedObjectContext", "insertObject:")
        | ("NSManagedObjectContext", "deleteObject:") => {
            put(storage, addr, class, "@hasChanges", (1, 0.0));
            MsgSendResult::Void
        }
        ("NSManagedObjectContext", "rollback") | ("NSManagedObjectContext", "reset") => {
            put(storage, addr, class, "@hasChanges", (0, 0.0));
            MsgSendResult::Void
        }
        ("NSManagedObjectContext", "countForFetchRequest:error:") => MsgSendResult::Value(0),
        ("MKMapView", "addAnnotation:") | ("MKMapView", "addOverlay:") => {
            let key = format!("member:{:#x}", call.args.ints[0]);
            put(storage, addr, class, &key, (1, 0.0));
            MsgSendResult::Void
        }
        ("MKMapView", "removeAnnotation:") | ("MKMapView", "removeOverlay:") => {
            let key = format!("member:{:#x}", call.args.ints[0]);
            storage.remove(&(addr, class.to_string(), key));
            MsgSendResult::Void
        }
        ("MKMapView", "selectAnnotation:animated:") => {
            put(storage, addr, class, "@selected", (call.args.ints[0], 0.0));
            MsgSendResult::Void
        }
        ("MKMapView", "deselectAnnotation:animated:") => {
            put(storage, addr, class, "@selected", (0, 0.0));
            MsgSendResult::Void
        }
        ("CKContainer", "defaultContainer") => MsgSendResult::Value(addr),
        ("CKContainer", "containerIdentifier")
        | ("CKRecord", "recordType")
        | ("CKRecordID", "recordName") => {
            MsgSendResult::Value(get(storage, addr, class, "@initArg").0)
        }
        // Start/stop monitoring and processPendingChanges:
        // local state only, no observable return.
        _ => MsgSendResult::Void,
    };
    Some(Ok(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc_runtime::bridge::MsgSendArgs;

    fn call(
        class: &str,
        addr: u64,
        selector: &str,
        is_class: bool,
        ints: [u64; 6],
        floats: [f64; 8],
    ) -> MsgCall {
        MsgCall {
            class: class.to_string(),
            is_class_method: is_class,
            object: None,
            object_addr: addr,
            selector: selector.to_string(),
            args: MsgSendArgs {
                ints,
                floats: floats.map(|f| f.to_bits() as u128),
                stack: [0; 32],
            },
            super_class: None,
            stret_dest: 0,
        }
    }

    fn send(
        storage: &mut DataStorage,
        class: &str,
        addr: u64,
        selector: &str,
        ints: [u64; 6],
        floats: [f64; 8],
    ) -> MsgSendResult {
        let call = call(class, addr, selector, false, ints, floats);
        match data_dispatch(storage, class, &call) {
            Some(Ok(result)) => result,
            other => panic!("{class} {selector}: expected dispatch, got {other:?}"),
        }
    }

    #[test]
    fn cloudkit_property_and_kv_roundtrip() {
        let mut storage = DataStorage::new();
        // CKRecord init records the record type.
        let result = send(
            &mut storage,
            "CKRecord",
            0x1000,
            "initWithRecordType:",
            [0xAA, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(0x1000)));
        let result = send(
            &mut storage,
            "CKRecord",
            0x1000,
            "recordType",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(0xAA)));
        // Field storage roundtrips by key address.
        send(
            &mut storage,
            "CKRecord",
            0x1000,
            "setObject:forKey:",
            [0xBB, 0xCC, 0, 0, 0, 0],
            [0.0; 8],
        );
        let result = send(
            &mut storage,
            "CKRecord",
            0x1000,
            "objectForKey:",
            [0xCC, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(0xBB)));
        // A CloudKit property pair stores and reads back.
        assert!(data_covers("CKOperation", "allowsCellularAccess", false));
        send(
            &mut storage,
            "CKOperation",
            0x2000,
            "setAllowsCellularAccess:",
            [1, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        let result = send(
            &mut storage,
            "CKOperation",
            0x2000,
            "allowsCellularAccess",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(1)));
    }

    #[test]
    fn location_distance_and_authorization() {
        let mut storage = DataStorage::new();
        // Bhopal to Indore is roughly 175 km.
        let mut floats = [0.0; 8];
        floats[0] = 23.2599;
        floats[1] = 77.4126;
        send(
            &mut storage,
            "CLLocation",
            0x1000,
            "initWithLatitude:longitude:",
            [0; 6],
            floats,
        );
        floats[0] = 22.7196;
        floats[1] = 75.8577;
        send(
            &mut storage,
            "CLLocation",
            0x2000,
            "initWithLatitude:longitude:",
            [0; 6],
            floats,
        );
        let result = send(
            &mut storage,
            "CLLocation",
            0x1000,
            "distanceFromLocation:",
            [0x2000, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        match result {
            MsgSendResult::Double(meters) => {
                assert!((160_000.0..190_000.0).contains(&meters), "got {meters}")
            }
            other => panic!("expected distance, got {other:?}"),
        }
        let result = send(
            &mut storage,
            "CLLocationManager",
            0x3000,
            "authorizationStatus",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(4)));
        send(
            &mut storage,
            "CLLocationManager",
            0x3000,
            "requestAlwaysAuthorization",
            [0; 6],
            [0.0; 8],
        );
        let result = send(
            &mut storage,
            "CLLocationManager",
            0x3000,
            "authorizationStatus",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(3)));
    }

    #[test]
    fn coredata_change_tracking_and_map_membership() {
        let mut storage = DataStorage::new();
        send(
            &mut storage,
            "NSManagedObjectContext",
            0x1000,
            "insertObject:",
            [0xAA, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        let result = send(
            &mut storage,
            "NSManagedObjectContext",
            0x1000,
            "hasChanges",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(1)));
        let result = send(
            &mut storage,
            "NSManagedObjectContext",
            0x1000,
            "save:",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(1)));
        let result = send(
            &mut storage,
            "NSManagedObjectContext",
            0x1000,
            "hasChanges",
            [0; 6],
            [0.0; 8],
        );
        assert!(matches!(result, MsgSendResult::Value(0)));
        // Map membership is stored, removal clears it.
        send(
            &mut storage,
            "MKMapView",
            0x2000,
            "addAnnotation:",
            [0xBB, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        assert_eq!(get(&storage, 0x2000, "MKMapView", "member:0xbb").0, 1);
        send(
            &mut storage,
            "MKMapView",
            0x2000,
            "removeAnnotation:",
            [0xBB, 0, 0, 0, 0, 0],
            [0.0; 8],
        );
        assert_eq!(get(&storage, 0x2000, "MKMapView", "member:0xbb").0, 0);
    }

    #[test]
    fn covered_set_is_large_and_scoped() {
        let covered = data_covered();
        eprintln!("selectors_data covered {}", covered.len());
        assert!(covered.len() > 600, "covered {}", covered.len());
        // Struct properties and server operations stay out.
        assert!(!data_covers("CLLocation", "coordinate", false));
        assert!(!data_covers(
            "CKDatabase",
            "saveRecord:completionHandler:",
            false
        ));
        // Outside the batch frameworks.
        assert!(!data_covers("UIView", "alpha", false));
        // Batch 2 owns MapKit property pairs; not double counted here.
        assert!(!data_covers("MKMapView", "showsBuildings", false));
    }
}
