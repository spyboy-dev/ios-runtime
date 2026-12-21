//! Selector completion batch 3: remaining UIKit property
//! surface.
//!
//! UIKit has 11,404 registry selectors; the hand-written
//! UIKit registry declares a subset, and every other
//! property send from guest code landed on a typed
//! unknown-selector error (or a zero return through the
//! bulk stub path). This module wires every registry
//! property pair in UIKit (a no-argument getter plus its
//! `setX:` setter, including the `isX` bool spelling) to
//! per-object storage: a setter stores the value, the
//! getter returns it, and an unset property returns its
//! typed default (nil/0 for object, integer, and bool
//! properties, 0.0 for floating properties). The
//! roundtrip is observable guest behavior, and it is the
//! same storage semantics UIKit itself exposes for plain
//! configuration properties (appearance flags, control
//! options, presentation settings, and the like).
//!
//! Placement is the safety property: dispatch reaches this
//! module only after guest IMPs and the hand-written UIKit
//! registry have both declined the selector, so no real
//! implementation is ever shadowed. Struct-valued
//! properties (frames, bounds, transforms, insets, sizes,
//! ranges, offsets) are excluded: they travel in vector
//! registers or through stret, and a scalar store would
//! corrupt them. Protocol-shaped classes are excluded:
//! their methods belong to guest code. NSObject-category
//! pairs are excluded: the NSObject step routes to
//! Foundation dispatch and never reaches this fallback, so
//! counting them would overstate coverage.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Stored property value: the integer/object lane and the
/// floating lane of the setter argument, kept side by side
/// so the getter can answer in whichever lane its type
/// uses.
pub(crate) type UikitPropValue = (u64, f64);

/// Per-object property storage, keyed by (receiver
/// address, declaring class, property name).
pub(crate) type UikitPropStorage = HashMap<(u64, String, String), UikitPropValue>;

/// Every registry (class, selector) instance pair declared
/// by UIKit, for pair detection.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, class_method)| *framework == "UIKit" && !class_method)
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// Header-parse junk and categories that never reach the
/// fallback: not real UIKit properties.
fn is_excluded_class(class: &str) -> bool {
    class == "NSObject" || is_protocol_class(class)
}

/// Struct-valued property names: excluded, see module
/// docs. Matched as substrings of the lowercased name, so
/// `contentInset`, `layoutMargins`, `shadowOffset`, and
/// `selectedRange` all stay out. The cost is a few scalar
/// properties whose names collide (`minimumFontSize`,
/// `maximumContentSizeCategory`); excluding them is the
/// conservative side.
fn is_struct_property(property: &str) -> bool {
    let lower = property.to_ascii_lowercase();
    [
        "transform",
        "rect",
        "bounds",
        "frame",
        "center",
        "inset",
        "margin",
        "size",
        "point",
        "range",
        "offset",
        "adjustment",
        "anchorpoint",
        "coordinate",
        "region",
        "matrix",
        "vector",
        "affine",
        "edgespacing",
        "gravitydirection",
        "snap",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Floating-point property names: the getter answers in
/// the double lane. Everything else answers in the
/// integer/object lane, which also carries bool and enum
/// properties exactly. Suffix matching keeps bool names
/// like `heightTracksTextView` out of the float lane.
fn is_float_property(property: &str) -> bool {
    const EXACT: &[&str] = &[
        "alpha",
        "value",
        "progress",
        "constant",
        "priority",
        "spacing",
        "angle",
        "scale",
        "width",
        "length",
        "brightness",
        "damping",
        "elasticity",
        "friction",
        "resistance",
        "strength",
        "magnitude",
        "charge",
        "density",
        "frequency",
        "flatness",
        "smoothness",
        "falloff",
        "decelerationRate",
        "animationRepeatCount",
        "allowableMovement",
        "aspectRatio",
        "defaultDocumentAspectRatio",
        "gapBetweenPages",
        "pageLength",
        "miterLimit",
        "strokeOutset",
        "lineHeightMultiple",
        "hyphenationFactor",
        "fractionComplete",
        "loadingProgress",
        "transitionProgress",
        "completionSpeed",
        "windowLevel",
        "zoomScale",
        "minimumZoomScale",
        "maximumZoomScale",
    ];
    if EXACT.contains(&property) {
        return true;
    }
    // String-valued names that end in a float suffix.
    if matches!(property, "badgeValue" | "accessibilityValue") {
        return false;
    }
    [
        "Alpha", "Radius", "Factor", "Scale", "Opacity", "Progress", "Duration", "Interval",
        "Constant", "Priority", "Width", "Height", "Spacing", "Padding", "Indent", "Length",
        "Angle", "Speed", "Rate", "Value", "Ratio", "Fraction",
    ]
    .iter()
    .any(|suffix| property.ends_with(suffix))
}

/// The property name behind a getter selector, when the
/// registry also declares its setter on the same class.
/// Handles the `isX` bool getter spelling.
fn getter_property(class: &str, selector: &str) -> Option<String> {
    if selector.contains(':') || selector.starts_with("init") {
        return None;
    }
    // Header-parse junk (`BOOL`, `void`, `_Nullable`, ...)
    // is not a property; real getters start lowercase or
    // are the URL/UTI object names.
    let first = selector.chars().next()?;
    if !first.is_ascii_lowercase() && !matches!(selector, "URL" | "URLs" | "UTI") {
        return None;
    }
    let pairs = registry_pairs();
    if !pairs.contains(&(class, selector)) {
        return None;
    }
    // Plain getter: `tintColor` pairs with `setTintColor:`.
    let setter = format!(
        "set{}{}:",
        first.to_ascii_uppercase(),
        &selector[first.len_utf8()..]
    );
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
    let bool_getter = format!("is{rest}");
    if pairs.contains(&(class, bool_getter.as_str())) {
        return Some(property);
    }
    // URL/UTI spellings: `setURL:` pairs with `URL`.
    if pairs.contains(&(class, rest)) {
        return Some(rest.to_string());
    }
    None
}

/// The property behind a selector on a class, when this
/// module serves it.
fn covered_property(class: &str, selector: &str) -> Option<String> {
    if is_excluded_class(class) {
        return None;
    }
    if api_registry::class_framework(class) != Some("UIKit") {
        return None;
    }
    let property = getter_property(class, selector).or_else(|| setter_property(class, selector))?;
    if is_struct_property(&property) {
        return None;
    }
    Some(property)
}

/// Whether this (class, selector) is a UIKit property
/// getter or setter with host storage behind it.
pub(crate) fn uikit_prop_covers(class: &str, selector: &str) -> bool {
    covered_property(class, selector).is_some()
}

/// Every (class, selector) pair this module serves, for
/// registry coverage counting. Pairs the hand-written
/// registry already declares insert as duplicates there
/// and do not double-count.
pub(crate) fn uikit_prop_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    for (class, selector) in registry_pairs() {
        if uikit_prop_covers(class, selector) {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered.sort();
    covered
}

/// Dispatch a covered property send against per-object
/// storage. `None` when the selector is not covered, so
/// the caller keeps its unknown-selector error.
pub(crate) fn uikit_prop_dispatch(
    storage: &mut UikitPropStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if call.is_class_method {
        return None;
    }
    let property = covered_property(class, &call.selector)?;
    let key = (call.object_addr, class.to_string(), property.clone());
    if call.selector.starts_with("set") && call.selector.ends_with(':') {
        // Store both lanes: the integer/object argument in
        // x2, the floating argument in v0. The getter picks
        // the lane its type uses.
        let value = (call.args.ints[0], call.args.double(0));
        storage.insert(key, value);
        return Some(Ok(MsgSendResult::Value(0)));
    }
    let (int_lane, float_lane) = storage.get(&key).copied().unwrap_or((0, 0.0));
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

    fn call(class: &str, selector: &str, int_arg: u64, float_arg: f64) -> MsgCall {
        let mut floats = [0u128; 8];
        floats[0] = f64::to_bits(float_arg) as u128;
        MsgCall {
            class: class.to_string(),
            is_class_method: false,
            object: None,
            object_addr: 0x1_0000_1000,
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
    fn uikit_property_pairs_roundtrip() {
        let mut storage = UikitPropStorage::new();
        // Object property on a class the hand-written
        // registry does not declare this pair for.
        let set = call("UINavigationItem", "setPrompt:", 0x1234, 0.0);
        assert!(matches!(
            uikit_prop_dispatch(&mut storage, "UINavigationItem", &set),
            Some(Ok(MsgSendResult::Value(0)))
        ));
        let get = call("UINavigationItem", "prompt", 0, 0.0);
        assert!(matches!(
            uikit_prop_dispatch(&mut storage, "UINavigationItem", &get),
            Some(Ok(MsgSendResult::Value(0x1234)))
        ));
        // Unset integer property answers the typed default.
        let get = call("UITableView", "sectionIndexMinimumDisplayRowCount", 0, 0.0);
        assert!(matches!(
            uikit_prop_dispatch(&mut storage, "UITableView", &get),
            Some(Ok(MsgSendResult::Value(0)))
        ));
        // Bool pair through the isX spelling.
        let set = call("UIScrollView", "setPagingEnabled:", 1, 0.0);
        assert!(uikit_prop_dispatch(&mut storage, "UIScrollView", &set).is_some());
        let get = call("UIScrollView", "isPagingEnabled", 0, 0.0);
        assert!(matches!(
            uikit_prop_dispatch(&mut storage, "UIScrollView", &get),
            Some(Ok(MsgSendResult::Value(1)))
        ));
        // Floating property answers in the double lane.
        let set = call("UIScrollView", "setDecelerationRate:", 0, 0.998);
        assert!(uikit_prop_dispatch(&mut storage, "UIScrollView", &set).is_some());
        let get = call("UIScrollView", "decelerationRate", 0, 0.0);
        match uikit_prop_dispatch(&mut storage, "UIScrollView", &get) {
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 0.998),
            other => panic!("decelerationRate: {other:?}"),
        }
    }

    #[test]
    fn uikit_struct_and_unknown_selectors_stay_uncovered() {
        // Struct-valued properties never enter scalar
        // storage.
        for (class, selector) in [
            ("UIView", "frame"),
            ("UIView", "setFrame:"),
            ("UIView", "bounds"),
            ("UIScrollView", "contentOffset"),
            ("UIScrollView", "setContentInset:"),
            ("UITextView", "selectedRange"),
            ("UIView", "transform"),
        ] {
            assert!(
                !uikit_prop_covers(class, selector),
                "{class} {selector} must stay uncovered"
            );
        }
        // Non-property and non-UIKit selectors stay out.
        assert!(!uikit_prop_covers("UIView", "addSubview:"));
        assert!(!uikit_prop_covers("NSString", "length"));
        assert!(!uikit_prop_covers("NSObject", "accessibilityLabel"));
        let mut storage = UikitPropStorage::new();
        let unknown = call("UIView", "noSuchSelectorXYZ", 0, 0.0);
        assert!(uikit_prop_dispatch(&mut storage, "UIView", &unknown).is_none());
    }

    #[test]
    fn uikit_covered_count_is_batch_sized() {
        let covered = uikit_prop_covered();
        println!("uikit_selectors covered pairs: {}", covered.len());
        // 1,449 registry property pairs (2,898 selectors)
        // minus struct-valued, NSObject-category, and
        // protocol-class exclusions.
        assert!(
            covered.len() > 2_000,
            "covered {} selectors, expected a batch-sized set",
            covered.len()
        );
        assert!(covered
            .iter()
            .any(|(c, s)| c == "UINavigationItem" && s == "setPrompt:"));
    }
}
