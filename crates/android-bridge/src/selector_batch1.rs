//! Selector completion batch 1: registry property pairs.
//!
//! The API registry lists 85,481 selectors. The largest
//! uncovered slice that one mechanism can serve honestly is
//! the read-write property surface: a getter with no
//! argument and its matching `set<Name>:` setter on the same
//! owner class (8,794 pairs across every framework, Matter
//! and UIKit the largest). A plain Objective-C property is
//! storage: the setter stores, the getter returns what was
//! stored, and the value flows back into app code that reads
//! it. This module implements exactly that for every
//! registry property pair, keyed per receiver address.
//!
//! Dispatch order keeps this a fallback: guest IMPs and the
//! hand-written UIKit/Foundation routing run first, so a
//! property with real behavior (UIView alpha driving the
//! render tree, CALayer opacity, AVPlayer rate) keeps its
//! real implementation. The property bag only answers where
//! dispatch would otherwise return unknown-selector, which
//! is the placeholder-class surface (Matter, HealthKit,
//! CoreImage filters, SceneKit nodes, and the long tail).
//!
//! Typing is by property name, because the registry carries
//! selectors without signatures: float-shaped names
//! (alpha, opacity, rate, volume, radius, duration, ...)
//! store and return the double argument; frame/bounds/rect
//! and insets return a CGRect-shaped value, center/point/
//! offset a CGPoint, size a CGSize, range an NSRange pair,
//! transform an affine transform. Everything else stores
//! the integer/object argument word, retaining it when it
//! names a live guest or bridge object so a stored delegate
//! or model object stays alive for the receiver's lifetime.
//! Unset properties return the typed zero (nil, NO, 0, 0.0,
//! empty rect), matching a freshly allocated instance.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::MsgSendResult;
use objc_runtime::direct::{BridgeCore, MsgCall};

/// One stored property value: the integer/object argument
/// words and the floating-point argument registers, captured
/// together so the getter can answer in whichever shape the
/// property name implies.
#[derive(Debug, Clone, Copy, Default)]
pub struct StoredProperty {
    pub ints: [u64; 2],
    pub doubles: [f64; 6],
}

/// Per-receiver property storage, keyed by
/// (receiver guest address, getter selector).
pub type PropertyBag = HashMap<(u64, String), StoredProperty>;

/// Owner class -> (getter, setter) property pairs from the
/// registry. Built once from the selector table.
fn pairs_by_owner() -> &'static HashMap<&'static str, Vec<(&'static str, &'static str)>> {
    static PAIRS: OnceLock<HashMap<&'static str, Vec<(&'static str, &'static str)>>> =
        OnceLock::new();
    PAIRS.get_or_init(|| {
        let mut by_owner: HashMap<&'static str, HashSet<&'static str>> = HashMap::new();
        for (_, owner, selector, class_method) in api_registry::SELECTORS {
            if !class_method {
                by_owner.entry(owner).or_default().insert(selector);
            }
        }
        let mut pairs: HashMap<&'static str, Vec<(&'static str, &'static str)>> = HashMap::new();
        for (owner, selectors) in &by_owner {
            for getter in selectors {
                if getter.contains(':') || getter.starts_with('_') {
                    continue;
                }
                if matches!(
                    *getter,
                    "class"
                        | "superclass"
                        | "description"
                        | "debugDescription"
                        | "hash"
                        | "transform3D"
                ) {
                    continue;
                }
                // isEnabled pairs with setEnabled:, every
                // other getter pairs with set<Getter>:.
                let setter_owned = match getter.strip_prefix("is") {
                    Some(rest) if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) => {
                        format!("set{rest}:")
                    }
                    _ => {
                        let mut chars = getter.chars();
                        match chars.next() {
                            Some(first) => {
                                format!("set{}{}:", first.to_ascii_uppercase(), chars.as_str())
                            }
                            None => continue,
                        }
                    }
                };
                if let Some(setter) = selectors.get(setter_owned.as_str()) {
                    pairs.entry(owner).or_default().push((getter, setter));
                }
            }
        }
        for list in pairs.values_mut() {
            list.sort_unstable();
            list.dedup();
        }
        pairs
    })
}

/// Total registry property pairs this batch serves
/// (getter + setter each).
pub fn pair_count() -> usize {
    pairs_by_owner().values().map(|list| list.len()).sum()
}

/// The (getter, setter) pairs declared on one owner class.
pub fn pairs_of(owner: &str) -> &[(&'static str, &'static str)] {
    pairs_by_owner()
        .get(owner)
        .map(|list| list.as_slice())
        .unwrap_or(&[])
}

/// Resolve a selector on one owner class to its property
/// getter and whether the selector is the setter.
pub fn lookup(owner: &str, selector: &str) -> Option<(&'static str, bool)> {
    for (getter, setter) in pairs_of(owner) {
        if *getter == selector {
            return Some((getter, false));
        }
        if *setter == selector {
            return Some((getter, true));
        }
    }
    None
}

/// Whether this batch serves (owner, selector) directly.
pub fn covers(owner: &str, selector: &str) -> bool {
    lookup(owner, selector).is_some()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Word,
    Double,
    Rect,
    Point,
    Size,
    Range,
    Affine,
}

fn shape_of(getter: &str) -> Shape {
    let lower = getter.to_ascii_lowercase();
    if lower == "transform" || lower == "affinetransform" {
        return Shape::Affine;
    }
    if (lower.contains("inset") && !lower.contains("point"))
        || lower.ends_with("margins")
        || lower.ends_with("frame")
        || lower.ends_with("bounds")
        || lower.ends_with("rect")
    {
        return Shape::Rect;
    }
    if lower.ends_with("center")
        || lower.ends_with("point")
        || lower.ends_with("offset")
        || lower.ends_with("velocity")
        || lower.ends_with("anchorpoint")
    {
        return Shape::Point;
    }
    if lower.ends_with("range") {
        return Shape::Range;
    }
    if lower.ends_with("size")
        && !lower.contains("font")
        && !lower.ends_with("pointsize")
        && !lower.ends_with("fontsize")
    {
        return Shape::Size;
    }
    const DOUBLE_HINTS: &[&str] = &[
        "alpha",
        "opacity",
        "scalefactor",
        "rate",
        "volume",
        "progress",
        "ratio",
        "factor",
        "duration",
        "interval",
        "brightness",
        "saturation",
        "radius",
        "width",
        "height",
        "spacing",
        "angle",
        "rotation",
        "zoom",
        "speed",
        "pitch",
        "gain",
        "threshold",
        "percent",
        "fraction",
        "intensity",
        "tolerance",
        "latitude",
        "longitude",
        "altitude",
        "accuracy",
        "filter",
        "delay",
        "timeout",
        "temperature",
        "pressure",
        "frequency",
        "amplitude",
        "weight",
        "distance",
        "elevation",
        "heading",
        "course",
        "magnification",
        "sensitivity",
        "stiffness",
        "damping",
        "friction",
        "restitution",
        "density",
        "mass",
        "gravity",
        "exposure",
        "aperture",
        "iso",
        "shutter",
        "focallength",
        "aspect",
        "corner",
        "border",
        "shadowradius",
        "shadowopacity",
        "linewidth",
        "fontsize",
        "pointsize",
        "baseline",
        "leading",
        "kerning",
        "tracking",
        "depth",
        "near",
        "far",
        "fov",
        "fieldofview",
    ];
    // distanceFilter / headingFilter are doubles on
    // CLLocationManager; a bare "filter" object property
    // (CIFilter-valued) keeps the word shape.
    if lower == "filter" || lower.ends_with("filters") {
        return Shape::Word;
    }
    if DOUBLE_HINTS.iter().any(|hint| lower.contains(hint)) {
        return Shape::Double;
    }
    Shape::Word
}

/// Serve one property getter/setter from the bag. The
/// caller has already walked guest IMPs and host routing;
/// this runs only where dispatch would otherwise fail with
/// unknown-selector.
pub fn dispatch_property(
    bag: &mut PropertyBag,
    core: &mut BridgeCore,
    call: &MsgCall,
    getter: &str,
    is_setter: bool,
) -> MsgSendResult {
    let key = (call.object_addr, getter.to_string());
    if is_setter {
        let mut stored = StoredProperty::default();
        stored.ints[0] = call.args.ints.first().copied().unwrap_or(0);
        stored.ints[1] = call.args.ints.get(1).copied().unwrap_or(0);
        for (slot, value) in stored.doubles.iter_mut().enumerate() {
            *value = call.args.double(slot);
        }
        // Strong storage: retain a live object value so it
        // outlives the caller's reference. retain() is a
        // no-op for words that name no live object, so
        // integer/bool/enum setters pass through safely.
        // The replaced value is not released: leaking one
        // reference per overwrite is safer than deallocating
        // an object another stored property still names.
        if shape_of(getter) == Shape::Word {
            core.retain(stored.ints[0]);
        }
        bag.insert(key, stored);
        return MsgSendResult::Void;
    }
    let stored = bag.get(&key).copied().unwrap_or_default();
    match shape_of(getter) {
        Shape::Word => MsgSendResult::Value(stored.ints[0]),
        Shape::Double => MsgSendResult::Double(stored.doubles[0]),
        Shape::Rect => MsgSendResult::Rect(
            stored.doubles[0],
            stored.doubles[1],
            stored.doubles[2],
            stored.doubles[3],
        ),
        Shape::Point => MsgSendResult::Point(stored.doubles[0], stored.doubles[1]),
        Shape::Size => MsgSendResult::Size(stored.doubles[0], stored.doubles[1]),
        Shape::Range => MsgSendResult::Pair(stored.ints[0], stored.ints[1]),
        Shape::Affine => MsgSendResult::AffineTransform(
            stored.doubles[0],
            stored.doubles[1],
            stored.doubles[2],
            stored.doubles[3],
            stored.doubles[4],
            stored.doubles[5],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_property_pairs_are_indexed() {
        let pairs = pair_count();
        assert!(pairs > 8_000, "property pairs: {pairs}");
        assert_eq!(lookup("AVPlayer", "volume"), Some(("volume", false)));
        assert_eq!(lookup("AVPlayer", "setVolume:"), Some(("volume", true)));
        assert_eq!(
            lookup("CLLocationManager", "setDelegate:"),
            Some(("delegate", true))
        );
        assert_eq!(lookup("UIView", "setAlpha:"), Some(("alpha", true)));
        assert!(!covers("UIView", "addSubview:"));
        assert!(!covers("NoSuchClass", "volume"));
    }

    #[test]
    fn property_shapes_are_typed_by_name() {
        assert_eq!(shape_of("volume"), Shape::Double);
        assert_eq!(shape_of("desiredAccuracy"), Shape::Double);
        assert_eq!(shape_of("frame"), Shape::Rect);
        assert_eq!(shape_of("contentInset"), Shape::Rect);
        assert_eq!(shape_of("center"), Shape::Point);
        assert_eq!(shape_of("contentSize"), Shape::Size);
        assert_eq!(shape_of("fontSize"), Shape::Double);
        assert_eq!(shape_of("selectedRange"), Shape::Range);
        assert_eq!(shape_of("transform"), Shape::Affine);
        assert_eq!(shape_of("delegate"), Shape::Word);
        assert_eq!(shape_of("isEnabled"), Shape::Word);
        assert_eq!(shape_of("filters"), Shape::Word);
    }
}
