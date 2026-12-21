//! Selector completion batch 5: QuartzCore property surface.
//!
//! CoreGraphics exposes a C API (already wired through the
//! CGContext/CGColor C-function table) and Swift value types,
//! so it has no Objective-C property pairs to wire. QuartzCore
//! does: emitter, shape, text, gradient, replicator, metal and
//! animation classes declare hundreds of configuration
//! properties whose sends landed on typed unknown-selector
//! errors whenever the guest dylib had no IMP for them. This
//! module wires every registry property pair (a no-argument
//! getter plus its `setX:` setter) in QuartzCore, plus the
//! CALayer scalar/object properties whose setters the registry
//! snapshot omits, to per-object storage: a setter stores the
//! value, the getter returns it, and an unset property returns
//! its typed default (nil/0 for object, integer, and bool
//! properties, 0.0 for floating properties). The roundtrip is
//! observable guest behavior, and it is the same storage
//! semantics the real framework exposes for plain configuration
//! properties (emitter rates, shape stroke settings, animation
//! timing, and the like).
//!
//! Struct-valued properties (bounds, frame, position,
//! transform, anchorPoint, contentsRect, shadowOffset) are
//! excluded: they travel in vector registers or through stret,
//! and a scalar store would corrupt them. Guest IMPs still win
//! dispatch in phase 1, so a guest dylib implementation of any
//! of these selectors is never shadowed by this host storage;
//! the host step only answers where no guest IMP exists.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Frameworks covered by this batch.
pub(crate) const QUARTZ_FRAMEWORKS: [&str; 1] = ["QuartzCore"];

/// CALayer-family scalar/object properties whose registry
/// entries carry the getter but not the setter. Both forms
/// dispatch to the same storage, so the roundtrip holds even
/// though only the getter counts in the registry set.
const EXTRA_PROPERTIES: &[&str] = &[
    "actions",
    "allowsEdgeAntialiasing",
    "allowsGroupOpacity",
    "anchorPointZ",
    "autoresizingMask",
    "backgroundColor",
    "backgroundFilters",
    "borderColor",
    "borderWidth",
    "compositingFilter",
    "constraints",
    "contents",
    "contentsAreFlipped",
    "contentsFormat",
    "contentsGravity",
    "contentsHeadroom",
    "contentsScale",
    "cornerCurve",
    "cornerRadius",
    "delegate",
    "doubleSided",
    "drawsAsynchronously",
    "edgeAntialiasingMask",
    "filters",
    "geometryFlipped",
    "hidden",
    "layoutManager",
    "magnificationFilter",
    "mask",
    "maskedCorners",
    "masksToBounds",
    "minificationFilter",
    "minificationFilterBias",
    "name",
    "needsDisplayOnBoundsChange",
    "opacity",
    "opaque",
    "preferredDynamicRange",
    "rasterizationScale",
    "shadowColor",
    "shadowOpacity",
    "shadowPath",
    "shadowRadius",
    "shouldRasterize",
    "style",
    "toneMapMode",
    "wantsDynamicContentScaling",
    "wantsExtendedDynamicRangeContent",
    "zPosition",
    "allowsOverdamping",
    "bounce",
    "fadeInDuration",
    "fadeOutDuration",
    "filter",
    "fontSize",
    "frameInterval",
    "locations",
    "perceptualDuration",
    "preferredFramesPerSecond",
    "removedOnCompletion",
    "renderMode",
    "scrollMode",
    "seed",
    "settlingDuration",
    "startProgress",
    "subtype",
    "targetTimestamp",
    "timestamp",
    "type",
    "usesSceneTimeBase",
    "valueFunction",
    "wrapped",
];

/// Stored property value: the integer/object lane and the
/// floating lane of the setter argument, kept side by side
/// so the getter can answer in whichever lane its type
/// uses.
pub(crate) type QuartzValue = (u64, f64);

/// Per-object property storage, keyed by (receiver address,
/// property name). The declaring class is not part of the
/// key: dispatch walks the superclass chain, and a setter
/// covered at a subclass step must read back through a
/// getter covered at a superclass step on the same object.
pub(crate) type QuartzStorage = HashMap<(u64, String), QuartzValue>;

/// Every registry (class, selector) pair in QuartzCore,
/// for pair detection.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, _)| QUARTZ_FRAMEWORKS.contains(framework))
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Whether the registry declares this class in QuartzCore.
fn in_quartz_framework(class: &str) -> bool {
    matches!(
        api_registry::class_framework(class),
        Some(framework) if QUARTZ_FRAMEWORKS.contains(&framework)
    )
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
        "timerange",
        "dimensions",
        "extent",
        "location",
        "position",
        "offset",
        "visible",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
        && property != "anchorPointZ"
        && property != "emitterZPosition"
        && property != "zPosition"
}

/// Floating-point property names: the getter answers in
/// the double lane. Everything else answers in the
/// integer/object lane, which also carries bool and enum
/// properties exactly.
fn is_float_property(property: &str) -> bool {
    if matches!(
        property,
        "anchorPointZ"
            | "beginTime"
            | "birthRate"
            | "contentsHeadroom"
            | "contentsScale"
            | "cornerRadius"
            | "damping"
            | "duration"
            | "emitterZPosition"
            | "endProgress"
            | "initialVelocity"
            | "instanceAlphaOffset"
            | "instanceBlueOffset"
            | "instanceGreenOffset"
            | "instanceRedOffset"
            | "levelOfDetailBias"
            | "levelsOfDetailBias"
            | "lifetime"
            | "mass"
            | "minificationFilterBias"
            | "opacity"
            | "rasterizationScale"
            | "repeatDuration"
            | "shadowOpacity"
            | "speed"
            | "stiffness"
            | "timeOffset"
            | "velocity"
            | "zPosition"
    ) {
        return true;
    }
    let lower = property.to_ascii_lowercase();
    [
        "rate",
        "opacity",
        "scale",
        "angle",
        "duration",
        "width",
        "height",
        "radius",
        "level",
        "speed",
        "alpha",
        "latitude",
        "longitude",
        "distance",
        "factor",
        "ratio",
        "interval",
        "delay",
        "bias",
        "phase",
        "progress",
        "multiplier",
        "span",
        "delta",
        "padding",
        "margin",
        "spacing",
        "linewidth",
        "strokewidth",
        "strokestart",
        "strokeend",
        "miterlimit",
        "dashphase",
        "blur",
        "shadowradius",
        "shadowopacity",
        "emission",
        "initialvelocity",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// The property name behind a getter selector, when the
/// registry also declares its setter on the same class, or
/// the property is a known CALayer scalar/object property.
/// Handles the `isX` bool getter spelling.
fn getter_property(class: &str, selector: &str) -> Option<String> {
    if selector.contains(':') || selector.starts_with("init") {
        return None;
    }
    if EXTRA_PROPERTIES.contains(&selector) {
        return Some(selector.to_string());
    }
    if let Some(rest) = selector.strip_prefix("is") {
        if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
            let mut chars = rest.chars();
            let first = chars.next()?;
            let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
            if EXTRA_PROPERTIES.contains(&property.as_str()) {
                return Some(property);
            }
        }
    }
    let pairs = registry_pairs();
    if !pairs.contains(&(class, selector)) {
        return None;
    }
    // Plain getter: `birthRate` pairs with `setBirthRate:`.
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
/// registry also declares a matching getter, or the
/// property is a known CALayer scalar/object property.
fn setter_property(class: &str, selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
    if EXTRA_PROPERTIES.contains(&property.as_str()) {
        return Some(property);
    }
    let pairs = registry_pairs();
    if !pairs.contains(&(class, selector)) {
        return None;
    }
    if pairs.contains(&(class, property.as_str())) {
        return Some(property);
    }
    let bool_getter = format!("is{rest}");
    if pairs.contains(&(class, bool_getter.as_str())) {
        return Some(property);
    }
    None
}

/// Whether this (class, selector) is a QuartzCore property
/// getter or setter with host storage behind it.
pub(crate) fn quartz_covers(class: &str, selector: &str) -> bool {
    if !in_quartz_framework(class) {
        return false;
    }
    let property = getter_property(class, selector).or_else(|| setter_property(class, selector));
    match property {
        Some(property) => !is_struct_property(&property),
        None => false,
    }
}

/// Every registry (class, selector) this batch covers, for
/// the registry coverage set.
pub(crate) fn quartz_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    for (framework, class, selector, is_class_method) in api_registry::SELECTORS {
        if *is_class_method || !QUARTZ_FRAMEWORKS.contains(framework) {
            continue;
        }
        if quartz_covers(class, selector) {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered.sort();
    covered.dedup();
    covered
}

/// Dispatch one QuartzCore property send. `None` when the
/// selector is not a covered property, so the caller keeps
/// walking the superclass chain.
pub(crate) fn quartz_dispatch(
    storage: &mut QuartzStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if call.is_class_method || !quartz_covers(class, &call.selector) {
        return None;
    }
    if let Some(property) = setter_property(class, &call.selector) {
        let value = (call.args.ints[0], call.args.double(0));
        storage.insert((call.object_addr, property), value);
        return Some(Ok(MsgSendResult::Void));
    }
    let property = getter_property(class, &call.selector)?;
    let (int_lane, float_lane) = storage
        .get(&(call.object_addr, property.clone()))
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
    fn property_roundtrip_emitter_shape_and_layer() {
        let mut storage = QuartzStorage::new();
        // Emitter float property pair from the registry.
        let set = call("CAEmitterCell", 0x1000, "setBirthRate:", 0, 42.5);
        assert!(matches!(
            quartz_dispatch(&mut storage, "CAEmitterCell", &set),
            Some(Ok(MsgSendResult::Void))
        ));
        let get = call("CAEmitterCell", 0x1000, "birthRate", 0, 0.0);
        match quartz_dispatch(&mut storage, "CAEmitterCell", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 42.5),
            other => panic!("expected double roundtrip, got {other:?}"),
        }
        // Shape layer float property, unset reads typed default.
        let get = call("CAShapeLayer", 0x2000, "lineWidth", 0, 0.0);
        match quartz_dispatch(&mut storage, "CAShapeLayer", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 0.0),
            other => panic!("expected default 0.0, got {other:?}"),
        }
        let set = call("CAShapeLayer", 0x2000, "setLineWidth:", 0, 3.25);
        assert!(quartz_dispatch(&mut storage, "CAShapeLayer", &set).is_some());
        let get = call("CAShapeLayer", 0x2000, "lineWidth", 0, 0.0);
        match quartz_dispatch(&mut storage, "CAShapeLayer", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 3.25),
            other => panic!("expected stored 3.25, got {other:?}"),
        }
        // CALayer opacity: registry getter only, setter form
        // still roundtrips through the same storage.
        let set = call("CALayer", 0x3000, "setOpacity:", 0, 0.75);
        assert!(quartz_dispatch(&mut storage, "CALayer", &set).is_some());
        let get = call("CALayer", 0x3000, "opacity", 0, 0.0);
        match quartz_dispatch(&mut storage, "CALayer", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 0.75),
            other => panic!("expected stored 0.75, got {other:?}"),
        }
        // Bool property through the isX getter spelling,
        // isolated per receiver.
        let set = call("CALayer", 0x3000, "setHidden:", 1, 0.0);
        assert!(quartz_dispatch(&mut storage, "CALayer", &set).is_some());
        let get = call("CALayer", 0x3000, "isHidden", 0, 0.0);
        match quartz_dispatch(&mut storage, "CALayer", &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 1),
            other => panic!("expected stored 1, got {other:?}"),
        }
        let other_receiver = call("CALayer", 0x4000, "isHidden", 0, 0.0);
        match quartz_dispatch(&mut storage, "CALayer", &other_receiver) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0),
            other => panic!("expected isolated default, got {other:?}"),
        }
        // Object property stores the pointer lane exactly.
        let set = call("CATextLayer", 0x5000, "setString:", 0xdead_beef, 0.0);
        assert!(quartz_dispatch(&mut storage, "CATextLayer", &set).is_some());
        let get = call("CATextLayer", 0x5000, "string", 0, 0.0);
        match quartz_dispatch(&mut storage, "CATextLayer", &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0xdead_beef),
            other => panic!("expected stored pointer, got {other:?}"),
        }
    }

    #[test]
    fn struct_and_non_property_selectors_not_covered() {
        // Struct-valued layer geometry stays excluded.
        assert!(!quartz_covers("CALayer", "bounds"));
        assert!(!quartz_covers("CALayer", "setBounds:"));
        assert!(!quartz_covers("CALayer", "frame"));
        assert!(!quartz_covers("CALayer", "transform"));
        assert!(!quartz_covers("CALayer", "anchorPoint"));
        assert!(!quartz_covers("CALayer", "position"));
        // Real methods, not property pairs.
        assert!(!quartz_covers("CALayer", "addSublayer:"));
        assert!(!quartz_covers("CALayer", "display"));
        assert!(!quartz_covers("CATransaction", "begin"));
        // Outside QuartzCore.
        assert!(!quartz_covers("UIView", "alpha"));
        assert!(!quartz_covers("CGContext", "alphaInfo"));
    }

    #[test]
    fn covered_set_is_large() {
        let covered = quartz_covered();
        // Registry property pairs plus CALayer getter-only
        // properties across the QuartzCore classes.
        assert!(
            covered.len() > 280,
            "quartz covered only {} selectors",
            covered.len()
        );
        println!("quartz covered selectors: {}", covered.len());
    }
}
