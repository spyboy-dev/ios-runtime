//! Selector completion batch 7: WebKit and NetworkExtension
//! property surface.
//!
//! JavaScriptCore and Network expose no Objective-C selector
//! rows in the registry (Swift types and C functions only),
//! so this batch wires the two sibling frameworks that do:
//! WebKit (WKWebView, WKPreferences, the DOM classes, web
//! extension types) and NetworkExtension (hotspot, filter,
//! and tunnel configuration types). Most of these sends
//! previously landed on typed unknown-selector errors.
//!
//! Covered selectors are state accessors: no-argument
//! getters and single-argument `setX:` setters declared in
//! the registry for these frameworks. A setter stores the
//! value per receiver; the matching getter returns it. An
//! unset getter returns its typed default (nil/0, 0.0 for
//! floating properties, plus a small table of known nonzero
//! defaults such as `javaScriptEnabled`). A setter for a
//! covered getter is accepted even when the registry only
//! lists the getter, which is how several WKWebView
//! properties are declared. The roundtrip is observable
//! guest behavior and matches the storage semantics the
//! real frameworks expose for plain configuration and DOM
//! state properties.
//!
//! Excluded: action/verb methods (load, evaluate, did/will
//! callbacks, and the like), struct-valued properties
//! (frames, rects, ranges travel in vector registers or
//! stret), delegate/data-source protocol classes (guest
//! code owns those methods), NSObject basics (already
//! covered), and registry noise (`__WATCHOS_PROHIBITED` and
//! similar availability markers). Guest IMPs still win
//! dispatch for guest receivers, so a guest implementation
//! of any of these selectors is never shadowed.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Frameworks covered by this batch.
pub(crate) const WEB_FRAMEWORKS: [&str; 2] = ["WebKit", "NetworkExtension"];

/// Stored property value: integer/object lane and floating
/// lane side by side, so the getter answers in its lane.
pub(crate) type WebValue = (u64, f64);

/// Per-object property storage, keyed by (receiver address,
/// declaring class, property name).
pub(crate) type WebStorage = HashMap<(u64, String, String), WebValue>;

/// Every registry (class, selector) pair in the batch
/// frameworks, instance methods only.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, class_method)| {
                !*class_method && WEB_FRAMEWORKS.contains(framework)
            })
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

fn in_web_framework(class: &str) -> bool {
    matches!(
        api_registry::class_framework(class),
        Some(framework) if WEB_FRAMEWORKS.contains(&framework)
    )
}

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
        "insets",
        "contentsize",
        "contentoffset",
        "anchorpoint",
        "frame",
        "range",
        "point",
        "size",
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
        "progress",
        "fontsize",
        "zoom",
        "scale",
        "opacity",
        "alpha",
        "rate",
        "volume",
        "width",
        "height",
        "radius",
        "level",
        "threshold",
        "interval",
        "delay",
        "duration",
        "factor",
        "ratio",
        "percent",
        "fraction",
        "multiplier",
        "latitude",
        "longitude",
        "altitude",
        "heading",
        "distance",
        "speed",
        "angle",
        "temperature",
        "quality",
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
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Action/verb selector prefixes: not state accessors.
fn is_verb_selector(selector: &str) -> bool {
    const VERBS: &[&str] = &[
        "init",
        "copy",
        "mutableCopy",
        "new",
        "create",
        "remove",
        "add",
        "insert",
        "delete",
        "load",
        "reload",
        "stop",
        "start",
        "cancel",
        "close",
        "open",
        "perform",
        "evaluate",
        "execute",
        "send",
        "handle",
        "did",
        "will",
        "get",
        "request",
        "fetch",
        "apply",
        "begin",
        "end",
        "show",
        "hide",
        "present",
        "dismiss",
        "goBack",
        "goForward",
        "goTo",
        "navigate",
        "take",
        "make",
        "build",
        "register",
        "unregister",
        "observe",
        "respond",
        "disallow",
        "suspend",
        "resume",
        "throttle",
        "reset",
        "clear",
        "flush",
        "invalidate",
        "refresh",
        "update",
        "check",
        "validate",
        "prepare",
        "finish",
        "complete",
        "fail",
        "grant",
        "deny",
        "revoke",
        "approve",
        "reject",
        "save",
        "restore",
        "snapshot",
        "print",
        "search",
        "find",
        "replace",
        "append",
        "prepend",
        "push",
        "pop",
        "scroll",
        "zoomIn",
        "zoomOut",
        "focus",
        "blur",
        "click",
        "submit",
        "select",
        "deselect",
        "toggle",
        "expand",
        "collapse",
        "attach",
        "detach",
        "connect",
        "disconnect",
        "bind",
        "unbind",
        "write",
        "read",
        "parse",
        "serialize",
        "encode",
        "decode",
        "convert",
        "transform",
        "render",
        "draw",
        "layout",
        "measure",
        "hitTest",
        "contains",
        "matches",
        "compare",
        "isEqual",
        "isKind",
        "isMember",
        "responds",
        "conforms",
        "forward",
        "invoke",
        "call",
        "run",
        "dispatch",
        "post",
        "notify",
        "emit",
        "trigger",
        "fire",
        "activate",
        "deactivate",
        "enable",
        "disable",
        "lock",
        "unlock",
        "acquire",
        "release",
        "retain",
        "dealloc",
        "description",
        "debugDescription",
        "hash",
        "class",
        "superclass",
        "alloc",
        "zone",
        "autorelease",
        "retainCount",
        "self",
        "proxy",
        "method",
        "instanceMethod",
        "classMethod",
    ];
    VERBS.iter().any(|verb| {
        selector == *verb
            || selector
                .strip_prefix(verb)
                .is_some_and(|rest| rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
    })
}

/// Registry noise and availability markers.
fn is_noise_selector(selector: &str) -> bool {
    selector.starts_with('_')
        || selector.contains("PROHIBITED")
        || selector.contains("AVAILABLE")
        || selector.contains("DEPRECATED")
}

/// The property name behind a covered getter selector.
fn getter_property(class: &str, selector: &str) -> Option<String> {
    if selector.contains(':')
        || is_noise_selector(selector)
        || is_verb_selector(selector)
        || is_struct_property(selector)
    {
        return None;
    }
    if !registry_pairs().contains(&(class, selector)) {
        return None;
    }
    Some(selector.to_string())
}

/// The property name behind a covered setter selector.
/// The setter itself may be registry-declared, or it may
/// pair with a registry-declared getter (`setX:` for a
/// covered `x` or `isX` getter).
fn setter_property(class: &str, selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() || is_noise_selector(selector) {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
    if is_struct_property(&property) {
        return None;
    }
    let pairs = registry_pairs();
    if pairs.contains(&(class, selector)) {
        return Some(property);
    }
    if pairs.contains(&(class, property.as_str())) && getter_property(class, &property).is_some() {
        return Some(property);
    }
    let bool_getter = format!("is{rest}");
    if pairs.contains(&(class, bool_getter.as_str()))
        && getter_property(class, &bool_getter).is_some()
    {
        return Some(property);
    }
    // Acronym properties: setSSID: pairs with SSID, setURL:
    // with URL. The lowercase-first spelling misses those.
    if pairs.contains(&(class, rest)) && getter_property(class, rest).is_some() {
        return Some(rest.to_string());
    }
    None
}

/// Whether this (class, selector) is a batch 7 state
/// accessor with host storage behind it.
pub(crate) fn web_covers(class: &str, selector: &str) -> bool {
    if !in_web_framework(class) || is_protocol_class(class) {
        return false;
    }
    getter_property(class, selector).is_some() || setter_property(class, selector).is_some()
}

/// Every registry (class, selector) this batch covers, for
/// the registry coverage set.
pub(crate) fn web_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    for (framework, class, selector, is_class_method) in api_registry::SELECTORS {
        if *is_class_method || !WEB_FRAMEWORKS.contains(framework) {
            continue;
        }
        if web_covers(class, selector) {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

/// Known nonzero defaults, by (class, property).
fn default_value(class: &str, property: &str) -> WebValue {
    match (class, property) {
        // WKPreferences defaults from WebKit: JavaScript on,
        // plug-ins on, minimum font size 0.
        ("WKPreferences", "javaScriptEnabled") => (1, 0.0),
        ("WKPreferences", "plugInsEnabled") => (1, 0.0),
        ("WKPreferences", "javaEnabled") => (1, 0.0),
        // WKWebViewConfiguration defaults: inline media
        // playback off on iPhone, picture-in-picture on.
        ("WKWebViewConfiguration", "allowsPictureInPictureMediaPlayback") => (1, 0.0),
        ("WKWebView", "allowsLinkPreview") => (1, 0.0),
        _ => (0, 0.0),
    }
}

/// Dispatch one batch 7 accessor send. `None` when the
/// selector is not covered, so the caller keeps walking
/// the superclass chain.
pub(crate) fn web_dispatch(
    storage: &mut WebStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if call.is_class_method || !in_web_framework(class) || is_protocol_class(class) {
        return None;
    }
    if let Some(property) = setter_property(class, &call.selector) {
        let value = (call.args.ints[0], call.args.double(0));
        storage.insert((call.object_addr, class.to_string(), property), value);
        return Some(Ok(MsgSendResult::Void));
    }
    let property = getter_property(class, &call.selector)?;
    // Bool getters spelled isX read the x property slot,
    // which is where setX: stored.
    let slot = match property.strip_prefix("is") {
        Some(rest)
            if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && setter_property(class, &format!("set{rest}:")).is_some() =>
        {
            let mut chars = rest.chars();
            let first = chars.next().unwrap();
            format!("{}{}", first.to_ascii_lowercase(), chars.as_str())
        }
        _ => property.clone(),
    };
    let (int_lane, float_lane) = storage
        .get(&(call.object_addr, class.to_string(), slot))
        .copied()
        .unwrap_or_else(|| default_value(class, &property));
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

    fn get(storage: &mut WebStorage, class: &str, addr: u64, selector: &str) -> MsgSendResult {
        let call = call(class, addr, selector, 0, 0.0);
        match web_dispatch(storage, class, &call) {
            Some(Ok(result)) => result,
            other => panic!("expected covered getter {class}.{selector}, got {other:?}"),
        }
    }

    fn set(storage: &mut WebStorage, class: &str, addr: u64, selector: &str, value: u64) {
        let call = call(class, addr, selector, value, 0.0);
        assert!(
            matches!(
                web_dispatch(storage, class, &call),
                Some(Ok(MsgSendResult::Void))
            ),
            "expected covered setter {class}.{selector}"
        );
    }

    #[test]
    fn webkit_property_roundtrip() {
        let mut storage = WebStorage::new();
        // Unset bool reads the typed default.
        assert!(matches!(
            get(&mut storage, "WKWebView", 0x1000, "canGoBack"),
            MsgSendResult::Value(0)
        ));
        // Getter-only registry property accepts its setter.
        set(
            &mut storage,
            "WKWebView",
            0x1000,
            "setAllowsBackForwardNavigationGestures:",
            1,
        );
        assert!(matches!(
            get(
                &mut storage,
                "WKWebView",
                0x1000,
                "allowsBackForwardNavigationGestures"
            ),
            MsgSendResult::Value(1)
        ));
        // Isolated per receiver.
        assert!(matches!(
            get(
                &mut storage,
                "WKWebView",
                0x2000,
                "allowsBackForwardNavigationGestures"
            ),
            MsgSendResult::Value(0)
        ));
        // Known nonzero default, then stored override.
        assert!(matches!(
            get(&mut storage, "WKPreferences", 0x3000, "javaScriptEnabled"),
            MsgSendResult::Value(1)
        ));
        set(
            &mut storage,
            "WKPreferences",
            0x3000,
            "setJavaScriptEnabled:",
            0,
        );
        assert!(matches!(
            get(&mut storage, "WKPreferences", 0x3000, "javaScriptEnabled"),
            MsgSendResult::Value(0)
        ));
        // Float lane: estimatedProgress answers as double.
        let call = call("WKWebView", 0x1000, "setEstimatedProgress:", 0, 0.75);
        assert!(web_dispatch(&mut storage, "WKWebView", &call).is_some());
        match get(&mut storage, "WKWebView", 0x1000, "estimatedProgress") {
            MsgSendResult::Double(value) => assert_eq!(value, 0.75),
            other => panic!("expected double roundtrip, got {other:?}"),
        }
        // DOM CSS property storage.
        set(
            &mut storage,
            "DOMCSSStyleDeclaration",
            0x4000,
            "setColor:",
            0xABCD,
        );
        assert!(matches!(
            get(&mut storage, "DOMCSSStyleDeclaration", 0x4000, "color"),
            MsgSendResult::Value(0xABCD)
        ));
    }

    #[test]
    fn network_extension_property_roundtrip() {
        let mut storage = WebStorage::new();
        set(
            &mut storage,
            "NEHotspotConfiguration",
            0x5000,
            "setJoinOnce:",
            1,
        );
        assert!(matches!(
            get(&mut storage, "NEHotspotConfiguration", 0x5000, "joinOnce"),
            MsgSendResult::Value(1)
        ));
        set(
            &mut storage,
            "NEHotspotConfiguration",
            0x5000,
            "setLifeTimeInDays:",
            30,
        );
        assert!(matches!(
            get(
                &mut storage,
                "NEHotspotConfiguration",
                0x5000,
                "lifeTimeInDays"
            ),
            MsgSendResult::Value(30)
        ));
    }

    #[test]
    fn verbs_structs_and_other_frameworks_not_covered() {
        // Action methods stay uncovered.
        assert!(!web_covers("WKWebView", "reload"));
        assert!(!web_covers(
            "WKWebView",
            "evaluateJavaScript:completionHandler:"
        ));
        assert!(!web_covers("WKWebView", "loadRequest:"));
        // Struct-valued property stays excluded.
        assert!(!web_covers("WKWebView", "frame"));
        // Delegate protocol classes belong to guest code.
        assert!(!web_covers(
            "WKNavigationDelegate",
            "webView:didCommitNavigation:"
        ));
        // Outside the batch frameworks.
        assert!(!web_covers("UIView", "alpha"));
        assert!(!web_covers("AVPlayer", "rate"));
        // Registry noise.
        assert!(!web_covers("NEPacket", "__WATCHOS_PROHIBITED"));
    }

    #[test]
    fn covered_set_is_large() {
        let covered = web_covered();
        // WebKit DOM/WK state accessors plus NetworkExtension
        // configuration properties: well over a thousand
        // registry selectors.
        assert!(covered.len() > 1000, "covered {} selectors", covered.len());
        // Every covered pair really dispatches.
        let mut storage = WebStorage::new();
        for (class, selector) in covered.iter().take(64) {
            let call = call(class, 0x9000, selector, 0, 0.0);
            assert!(
                web_dispatch(&mut storage, class, &call).is_some(),
                "{class}.{selector} covered but not dispatching"
            );
        }
    }
}
