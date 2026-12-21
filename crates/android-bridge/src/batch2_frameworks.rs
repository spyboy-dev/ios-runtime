//! Selector completion batch 2: AVFoundation, MapKit, and
//! CoreData property surface.
//!
//! These frameworks had guest-dylib or placeholder coverage
//! only, so most property sends from guest code landed on
//! typed unknown-selector errors. This module wires every
//! registry property pair (a no-argument getter plus its
//! `setX:` setter) in the three frameworks to per-object
//! storage: a setter stores the value, the getter returns
//! it, and an unset property returns its typed default
//! (nil/0 for object, integer, and bool properties, 0.0 for
//! floating properties). The roundtrip is observable guest
//! behavior, and it is the same storage semantics the real
//! frameworks expose for plain configuration properties
//! (capture modes, map display flags, fetch request options,
//! and the like).
//!
//! Struct-valued properties (transforms, regions, rects,
//! coordinates) are excluded: they travel in vector
//! registers or through stret, and a scalar store would
//! corrupt them. Delegate/data-source protocol classes are
//! excluded: their methods belong to guest code. Guest IMPs
//! still win dispatch for guest receivers, so a guest dylib
//! implementation of any of these selectors is never
//! shadowed by this host storage.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Frameworks covered by this batch. Batch 1 owns the
/// UIKit/Foundation surface; WebKit property pairs are
/// almost entirely the legacy DOM CSS classes and are left
/// for a later batch.
pub(crate) const BATCH2_FRAMEWORKS: [&str; 3] = ["AVFoundation", "MapKit", "CoreData"];

/// Stored property value: the integer/object lane and the
/// floating lane of the setter argument, kept side by side
/// so the getter can answer in whichever lane its type
/// uses.
pub(crate) type Batch2Value = (u64, f64);

/// Per-object property storage, keyed by (receiver address,
/// declaring class, property name).
pub(crate) type Batch2Storage = HashMap<(u64, String, String), Batch2Value>;

/// Every registry (class, selector) pair in the batch
/// frameworks, for pair detection.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, _)| BATCH2_FRAMEWORKS.contains(framework))
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Whether the registry declares this class in a batch
/// framework.
fn in_batch_framework(class: &str) -> bool {
    matches!(
        api_registry::class_framework(class),
        Some(framework) if BATCH2_FRAMEWORKS.contains(&framework)
    )
}

/// Classes the guest AVFoundation dylib implements: its
/// IMPs own these properties (player rate/volume, item
/// state), including for bridge receivers that reach guest
/// IMPs only after host routing declines. Host storage
/// must not shadow them.
const GUEST_OWNED_CLASSES: [&str; 7] = [
    "AVAssetTrack",
    "AVAsset",
    "AVURLAsset",
    "AVPlayerItem",
    "AVPlayer",
    "AVPlayerLayer",
    "AVAudioSession",
];

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// Struct-valued property names: excluded, see module docs.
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

/// Floating-point property names: the getter answers in
/// the double lane. Everything else answers in the
/// integer/object lane, which also carries bool and enum
/// properties exactly.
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
        "exposure",
        "focusdistance",
        "whitebalance",
        "temperature",
        "tint",
        "saturation",
        "brightness",
        "contrast",
        "sharpness",
        "quality",
        "bitrate",
        "framerate",
        "samplerate",
        "frequency",
        "amplitude",
        "velocity",
        "acceleration",
        "mass",
        "density",
        "friction",
        "restitution",
        "damping",
        "stiffness",
        "progress",
        "fraction",
        "percent",
        "multiplier",
        "constant",
        "priority",
        "weight",
        "score",
        "confidence",
        "accuracy",
        "span",
        "delta",
        "offset",
        "padding",
        "margin",
        "spacing",
        "linewidth",
        "strokewidth",
        "strokestart",
        "strokeend",
        "miterlimit",
        "dashphase",
        "corner",
        "blur",
        "shadowradius",
        "shadowopacity",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// The property name behind a getter selector, when the
/// registry also declares its setter on the same class.
/// Handles the `isX` bool getter spelling.
fn getter_property(class: &str, selector: &str) -> Option<String> {
    if selector.contains(':')
        || selector.starts_with("init")
        || !selector.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
    {
        return None;
    }
    let pairs = registry_pairs();
    if !pairs.contains(&(class, selector)) {
        return None;
    }
    // Plain getter: `volume` pairs with `setVolume:`.
    let mut chars = selector.chars();
    let first = chars.next()?;
    let setter = format!("set{}{}:", first.to_ascii_uppercase(), chars.as_str());
    if pairs.contains(&(class, setter.as_str())) {
        return Some(selector.to_string());
    }
    // Bool getter: `isEnabled` pairs with `setEnabled:`.
    if let Some(rest) = selector.strip_prefix("is") {
        if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
            let setter = format!("set{rest}:");
            if pairs.contains(&(class, setter.as_str())) {
                let mut chars = rest.chars();
                let first = chars.next()?;
                return Some(format!("{}{}", first.to_ascii_lowercase(), chars.as_str()));
            }
        }
    }
    None
}

/// The property name behind a setter selector, when the
/// registry also declares a matching getter.
fn setter_property(class: &str, selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() {
        return None;
    }
    let pairs = registry_pairs();
    if !pairs.contains(&(class, selector)) {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
    if pairs.contains(&(class, property.as_str())) {
        return Some(property);
    }
    // Acronym getter spelling: `BOOL` pairs with `setBOOL:`.
    if pairs.contains(&(class, rest)) {
        return Some(rest.to_string());
    }
    let bool_getter = format!("is{rest}");
    if pairs.contains(&(class, bool_getter.as_str())) {
        return Some(property);
    }
    None
}

/// Whether this (class, selector) is a batch 2 property
/// getter or setter with host storage behind it.
pub(crate) fn batch2_covers(class: &str, selector: &str) -> bool {
    if !in_batch_framework(class)
        || is_protocol_class(class)
        || GUEST_OWNED_CLASSES.contains(&class)
    {
        return false;
    }
    let property = getter_property(class, selector).or_else(|| setter_property(class, selector));
    match property {
        Some(property) => !is_struct_property(&property),
        None => false,
    }
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set.
pub(crate) fn batch2_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    for (framework, class, selector, is_class_method) in api_registry::SELECTORS {
        if *is_class_method || !BATCH2_FRAMEWORKS.contains(framework) {
            continue;
        }
        if batch2_covers(class, selector) {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

/// Dispatch one batch 2 property send. `None` when the
/// selector is not a covered property pair, so the caller
/// keeps walking the superclass chain.
pub(crate) fn batch2_dispatch(
    storage: &mut Batch2Storage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if call.is_class_method || !batch2_covers(class, &call.selector) {
        return None;
    }
    if let Some(property) = setter_property(class, &call.selector) {
        let value = (call.args.ints[0], call.args.double(0));
        storage.insert((call.object_addr, class.to_string(), property), value);
        return Some(Ok(MsgSendResult::Void));
    }
    let property = getter_property(class, &call.selector)?;
    let (int_lane, float_lane) = storage
        .get(&(call.object_addr, class.to_string(), property.clone()))
        .copied()
        .unwrap_or((0, 0.0));
    if is_float_property(&property) {
        Some(Ok(MsgSendResult::Double(float_lane)))
    } else {
        Some(Ok(MsgSendResult::Value(int_lane)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc_runtime::bridge::MsgSendArgs;

    fn call(class: &str, addr: u64, selector: &str, int_arg: u64, float_arg: f64) -> MsgCall {
        let mut floats = [0u128; 8];
        floats[0] = float_arg.to_bits() as u128;
        MsgCall {
            class: class.to_string(),
            is_class_method: false,
            object: None,
            object_addr: addr,
            selector: selector.to_string(),
            args: MsgSendArgs {
                ints: [int_arg, 0, 0, 0, 0, 0],
                floats,
                stack: [0; 32],
            },
            super_class: None,
            stret_dest: 0,
        }
    }

    #[test]
    fn property_roundtrip_all_three_frameworks() {
        let mut storage = Batch2Storage::new();
        // AVFoundation float property.
        let set = call(
            "AVMutableCompositionTrack",
            0x1000,
            "setPreferredVolume:",
            0,
            0.75,
        );
        assert!(matches!(
            batch2_dispatch(&mut storage, "AVMutableCompositionTrack", &set),
            Some(Ok(MsgSendResult::Void))
        ));
        let get = call(
            "AVMutableCompositionTrack",
            0x1000,
            "preferredVolume",
            0,
            0.0,
        );
        match batch2_dispatch(&mut storage, "AVMutableCompositionTrack", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 0.75),
            other => panic!("expected double roundtrip, got {other:?}"),
        }
        // MapKit bool property, unset reads the typed default.
        let get = call("MKMapView", 0x2000, "showsBuildings", 0, 0.0);
        match batch2_dispatch(&mut storage, "MKMapView", &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0),
            other => panic!("expected default 0, got {other:?}"),
        }
        let set = call("MKMapView", 0x2000, "setShowsBuildings:", 1, 0.0);
        assert!(batch2_dispatch(&mut storage, "MKMapView", &set).is_some());
        let get = call("MKMapView", 0x2000, "showsBuildings", 0, 0.0);
        match batch2_dispatch(&mut storage, "MKMapView", &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 1),
            other => panic!("expected stored 1, got {other:?}"),
        }
        // CoreData integer property, isolated per receiver.
        let set = call("NSFetchRequest", 0x3000, "setFetchLimit:", 42, 0.0);
        assert!(batch2_dispatch(&mut storage, "NSFetchRequest", &set).is_some());
        let get = call("NSFetchRequest", 0x3000, "fetchLimit", 0, 0.0);
        match batch2_dispatch(&mut storage, "NSFetchRequest", &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 42),
            other => panic!("expected stored 42, got {other:?}"),
        }
        let other_receiver = call("NSFetchRequest", 0x4000, "fetchLimit", 0, 0.0);
        match batch2_dispatch(&mut storage, "NSFetchRequest", &other_receiver) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0),
            other => panic!("expected isolated default, got {other:?}"),
        }
    }

    #[test]
    fn non_property_and_struct_selectors_not_covered() {
        // A real method, not a property pair.
        assert!(!batch2_covers("AVPlayer", "play"));
        // Struct-valued property stays excluded.
        assert!(!batch2_covers("MKMapView", "region"));
        assert!(!batch2_covers("MKMapView", "setRegion:"));
        // Outside the batch frameworks.
        assert!(!batch2_covers("UIView", "alpha"));
        assert!(!batch2_covers(
            "WKWebView",
            "allowsBackForwardNavigationGestures"
        ));
    }

    #[test]
    fn covered_set_is_large_and_pair_complete() {
        let covered = batch2_covered();
        // Hundreds of property pairs across the three
        // frameworks; every covered selector is a getter or
        // setter whose pair is also covered.
        assert!(
            covered.len() > 800,
            "batch2 covered only {} selectors",
            covered.len()
        );
        let set: HashSet<(String, String)> = covered.iter().cloned().collect();
        for (class, selector) in &covered {
            if let Some(property) = getter_property(class, selector) {
                let mut chars = property.chars();
                let first = chars.next().unwrap();
                let setter = format!("set{}{}:", first.to_ascii_uppercase(), chars.as_str());
                assert!(
                    set.contains(&(class.clone(), setter)),
                    "getter {class} {selector} without covered setter"
                );
            }
        }
        println!("batch2 covered selectors: {}", covered.len());
    }
}
