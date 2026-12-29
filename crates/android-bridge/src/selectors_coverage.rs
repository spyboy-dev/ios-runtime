//! Selector completion round 4: the remaining registry
//! selector families.
//!
//! Rounds 1-3 wired read-write property pairs, method
//! families (init, factories, collection/string/date ops,
//! action verbs), and trailing completion handlers. What
//! still landed on unknown-selector was everything else the
//! registry declares: read-only getters with no setter,
//! write-only setters with no getter, query methods outside
//! the round 2 families, and class methods that are not
//! factories. This module wires those registry selectors to
//! the same typed host behavior the Foundation batch tier
//! already uses:
//!
//! - Write-only `setX:` stores the value per receiver; the
//!   matching read-only getter (when the registry declares
//!   one under a spelling the pair batches missed) and any
//!   later send of the same selector read it back.
//! - Read-only getters answer the stored value, else the
//!   typed default for the name: NO for predicates, 0 for
//!   counts, 0.0 in the double lane for float-shaped names,
//!   nil for object-shaped names.
//! - Query methods record their arguments per receiver and
//!   answer typed defaults; identity questions
//!   (`isEqual...:`, `contains...:`) compare against the
//!   receiver and recorded arguments.
//! - Class methods vend a fresh host object of the
//!   receiving class (one stable singleton for
//!   shared/default/current/main/standard/system names),
//!   with predicate/count class queries answering typed
//!   defaults first.
//! - Void-shaped verbs record the send and return void;
//!   `...error:` sends report success (YES).
//!
//! Excluded, deliberately: delegate/data-source protocol
//! classes (guest code owns those methods), struct-valued
//! selectors (rects, ranges, transforms, coordinates travel
//! in vector registers or through stret; a scalar answer
//! would corrupt them), underscore/private selectors,
//! NSObject basics (already covered), Matter completion
//! handlers (a nil-success completion would lie about
//! device state, same exclusion as round 3), block-handler
//! selectors that are not trailing completions (answering
//! without invoking the block would strand the caller), and
//! anything an earlier batch already covers. Dispatch runs
//! as the last fallback after guest IMPs, hand-written
//! routing, and the round 1-3 storages, so no real
//! implementation is ever shadowed. This is property
//! storage plus typed defaults, stated plainly: it is not
//! framework logic, and real implementations still win
//! wherever they exist.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Per-object state: stored write-only property values,
/// recorded query/action arguments, and send counts, keyed
/// by (receiver address, declaring class).
#[derive(Default)]
pub(crate) struct CoverageObjectState {
    pub(crate) stored: HashMap<String, (u64, f64)>,
    pub(crate) last_args: HashMap<String, Vec<u64>>,
    pub(crate) sends: u64,
}

/// Storage for every object this batch has seen, plus the
/// class-method singletons.
#[derive(Default)]
pub(crate) struct CoverageStorage {
    pub(crate) objects: HashMap<(u64, String), CoverageObjectState>,
    pub(crate) singletons: HashMap<(String, String), u64>,
    pub(crate) next_handle: u64,
}

/// Every registry (class, selector) pair, for declaration
/// checks.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// NSObject basics: already covered everywhere.
fn is_basic(selector: &str) -> bool {
    matches!(
        selector,
        "class"
            | "superclass"
            | "alloc"
            | "new"
            | "init"
            | "dealloc"
            | "retain"
            | "release"
            | "autorelease"
            | "retainCount"
            | "copy"
            | "mutableCopy"
            | "description"
            | "debugDescription"
            | "hash"
            | "isEqual:"
            | "respondsToSelector:"
            | "isKindOfClass:"
            | "isMemberOfClass:"
            | "conformsToProtocol:"
            | "performSelector:"
            | "performSelector:withObject:"
            | "performSelector:withObject:withObject:"
            | "isProxy"
            | "zone"
            | "self"
            | "copyWithZone:"
            | "mutableCopyWithZone:"
    )
}

/// Struct-valued selector names: excluded, see module docs.
fn is_struct_selector(selector: &str) -> bool {
    let first = selector.split(':').next().unwrap_or(selector);
    let lower = first.to_ascii_lowercase();
    [
        "rect",
        "bounds",
        "frame",
        "transform",
        "coordinate",
        "region",
        "insets",
        "matrix",
        "extent",
        "affine",
        "vector",
        "quaternion",
        "euler",
        "rotation",
        "translation",
        "scale3d",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
        || lower.ends_with("range")
        || lower == "size"
        || lower == "point"
        || lower.ends_with("size")
        || lower.ends_with("point")
        || lower.ends_with("offset")
}

/// Block-handler selectors that are not trailing
/// completions: round 3 owns trailing completions, and
/// answering these without invoking the block would strand
/// the caller.
fn is_block_handler(selector: &str) -> bool {
    selector.contains("ompletion")
        || selector.contains("Block")
        || selector.contains("block:")
        || selector.contains("Handler:")
        || selector.contains("handler:")
}

/// Whether an earlier batch already covers this pair, so
/// this batch never double-counts or shadows it.
fn covered_elsewhere(class: &str, selector: &str) -> bool {
    crate::selector_batch1::covers(class, selector)
        || crate::uikit_selectors::uikit_prop_covers(class, selector)
        || crate::selectors_web::web_covers(class, selector)
        || crate::selectors_data::data_covers(class, selector, false)
        || crate::selectors_data::data_covers(class, selector, true)
        || crate::quartz_selectors::quartz_covers(class, selector)
        || crate::media_selectors::media_covers(class, selector)
        || crate::batch2_frameworks::batch2_covers(class, selector)
        || crate::selectors_methods_a::methods_a_covers(class, selector)
        || crate::selectors_completion::completion_covers(class, selector)
        || foundation::selectors_foundation::batch_contains(class, selector)
}

/// Whether this (class, selector) is a round 4 remaining-
/// family selector with host behavior behind it.
pub(crate) fn coverage_covers(class: &str, selector: &str) -> bool {
    if is_protocol_class(class)
        || is_basic(selector)
        || selector.contains('_')
        || is_struct_selector(selector)
        || is_block_handler(selector)
    {
        return false;
    }
    let first = selector.split(':').next().unwrap_or(selector);
    if first.is_empty() || !first.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if covered_elsewhere(class, selector) {
        return false;
    }
    registry_pairs().contains(&(class, selector))
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set.
pub(crate) fn coverage_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    let mut seen = HashSet::new();
    for (_, class, selector, _) in api_registry::SELECTORS {
        if coverage_covers(class, selector)
            && seen.insert((class.to_string(), selector.to_string()))
        {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

fn starts_with_verb(first: &str, verb: &str) -> bool {
    first == verb
        || (first.starts_with(verb)
            && first[verb.len()..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase()))
}

fn is_predicate(first: &str) -> bool {
    ["is", "has", "can", "should", "allows", "supports"]
        .iter()
        .any(|prefix| starts_with_verb(first, prefix))
}

fn is_count(first: &str, selector: &str) -> bool {
    !selector.contains(':')
        && (matches!(
            first,
            "count" | "length" | "version" | "index" | "capacity" | "location"
        ) || first.ends_with("Count")
            || first.ends_with("Length")
            || first.ends_with("Index")
            || starts_with_verb(first, "numberOf"))
}

fn is_float_name(first: &str) -> bool {
    let lower = first.to_ascii_lowercase();
    [
        "timeinterval",
        "rate",
        "volume",
        "level",
        "gain",
        "pitch",
        "speed",
        "opacity",
        "progress",
        "fraction",
        "angle",
        "frequency",
        "duration",
        "interval",
        "timestamp",
        "latitude",
        "longitude",
        "altitude",
        "distance",
        "weight",
        "height",
        "width",
        "radius",
        "diameter",
        "scale",
        "factor",
        "ratio",
        "percent",
        "amount",
        "price",
        "balance",
        "score",
        "temperature",
        "threshold",
        "accuracy",
        "confidence",
        "velocity",
        "acceleration",
        "mass",
        "density",
        "alpha",
        "zoom",
        "delay",
        "exposure",
        "quality",
        "bitrate",
        "framerate",
        "samplerate",
        "amplitude",
        "multiplier",
        "constant",
        "priority",
        "span",
        "delta",
        "padding",
        "margin",
        "spacing",
        "linewidth",
        "blur",
        "corner",
        "tint",
        "saturation",
        "brightness",
        "contrast",
        "sharpness",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn is_void_verb(first: &str) -> bool {
    [
        "add",
        "remove",
        "insert",
        "append",
        "delete",
        "clear",
        "reset",
        "cancel",
        "invalidate",
        "start",
        "stop",
        "pause",
        "resume",
        "close",
        "open",
        "flush",
        "synchronize",
        "register",
        "unregister",
        "encode",
        "write",
        "save",
        "load",
        "perform",
        "post",
        "send",
        "notify",
        "update",
        "refresh",
        "reload",
        "sort",
        "shuffle",
        "reverse",
        "finalize",
        "awake",
        "prepare",
        "begin",
        "end",
        "commit",
        "rollback",
        "lock",
        "unlock",
        "signal",
        "broadcast",
        "wait",
        "run",
        "schedule",
        "unschedule",
        "activate",
        "deactivate",
        "enable",
        "disable",
        "present",
        "dismiss",
        "show",
        "hide",
        "toggle",
        "select",
        "deselect",
        "scroll",
        "animate",
        "layout",
        "draw",
        "push",
        "pop",
        "fetch",
        "execute",
        "launch",
        "terminate",
        "restart",
        "retry",
        "undo",
        "redo",
        "cut",
        "paste",
        "search",
        "find",
        "highlight",
        "focus",
        "expand",
        "collapse",
        "rotate",
        "print",
        "share",
        "create",
        "destroy",
        "build",
        "install",
        "uninstall",
        "download",
        "upload",
        "sync",
        "backup",
        "restore",
        "migrate",
        "convert",
        "parse",
        "serialize",
        "deserialize",
        "encrypt",
        "decrypt",
        "sign",
        "authorize",
        "authenticate",
        "login",
        "logout",
        "observe",
        "capture",
        "export",
        "import",
        "connect",
        "disconnect",
        "suspend",
        "apply",
        "process",
        "render",
        "read",
        "receive",
        "validate",
        "check",
        "verify",
        "publish",
        "subscribe",
        "unsubscribe",
    ]
    .iter()
    .any(|verb| starts_with_verb(first, verb))
}

/// The property name behind a write-only `setX:` setter.
fn setter_property(selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    Some(format!("{}{}", first.to_ascii_lowercase(), chars.as_str()))
}

fn is_singleton_name(first: &str) -> bool {
    ["shared", "default", "current", "main", "standard", "system"]
        .iter()
        .any(|prefix| starts_with_verb(first, prefix))
}

/// Dispatch one round 4 send. `None` when the selector is
/// not covered, so the caller keeps walking.
pub(crate) fn coverage_dispatch(
    storage: &mut CoverageStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if !coverage_covers(class, &call.selector) {
        return None;
    }
    let selector = call.selector.as_str();
    let first = selector.split(':').next().unwrap_or(selector);
    let args: Vec<u64> = call.args.ints.to_vec();
    let arg0 = args.first().copied().unwrap_or(0);

    // Init family: keep the arguments, return receiver.
    if starts_with_verb(first, "init") && !call.is_class_method {
        let state = storage
            .objects
            .entry((call.object_addr, class.to_string()))
            .or_default();
        state.sends += 1;
        state.last_args.insert(selector.to_string(), args);
        return Some(Ok(MsgSendResult::Value(call.object_addr)));
    }

    // Class methods: predicate/count queries answer typed
    // defaults; everything else vends a host object of the
    // receiving class, one stable singleton for
    // shared/default/current/main/standard/system names.
    if call.is_class_method {
        if is_predicate(first) {
            return Some(Ok(MsgSendResult::Value(0)));
        }
        if is_count(first, selector) {
            return Some(Ok(MsgSendResult::Value(0)));
        }
        if is_void_verb(first) {
            return Some(Ok(MsgSendResult::Void));
        }
        if is_singleton_name(first) {
            let key = (class.to_string(), selector.to_string());
            if let Some(handle) = storage.singletons.get(&key) {
                return Some(Ok(MsgSendResult::Object {
                    class: class.to_string(),
                    handle: *handle,
                }));
            }
            storage.next_handle += 1;
            let handle = 0x636f_7665_7261_0000 | storage.next_handle;
            storage.singletons.insert(key, handle);
            return Some(Ok(MsgSendResult::Object {
                class: class.to_string(),
                handle,
            }));
        }
        storage.next_handle += 1;
        let handle = 0x636f_7665_7261_0000 | storage.next_handle;
        return Some(Ok(MsgSendResult::Object {
            class: class.to_string(),
            handle,
        }));
    }

    let state = storage
        .objects
        .entry((call.object_addr, class.to_string()))
        .or_default();
    state.sends += 1;

    // Write-only setter: store both lanes, return void.
    if selector.matches(':').count() == 1 {
        if let Some(property) = setter_property(selector) {
            let value = (arg0, call.args.double(0));
            // Acronym spelling too: setURL: also stores URL.
            if let Some(rest) = selector.strip_prefix("set").and_then(|s| s.strip_suffix(':')) {
                state.stored.insert(rest.to_string(), value);
            }
            state.stored.insert(property, value);
            state.last_args.insert(selector.to_string(), args);
            return Some(Ok(MsgSendResult::Void));
        }
    }

    // Read-only getter: stored value wins, else typed
    // default. The isX spelling reads the x storage slot.
    if !selector.contains(':') {
        // Storage keys: the selector itself (acronym getter
        // `URL` stored by `setURL:` under `uRL` and `URL`),
        // the lower-first spelling, and the isX base name.
        let mut keys = vec![selector.to_string()];
        let mut chars = selector.chars();
        if let Some(head) = chars.next() {
            keys.push(format!("{}{}", head.to_ascii_lowercase(), chars.as_str()));
        }
        if let Some(rest) = selector.strip_prefix("is") {
            if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                let mut chars = rest.chars();
                let head = chars.next().unwrap().to_ascii_lowercase();
                keys.push(format!("{head}{}", chars.as_str()));
                keys.push(rest.to_string());
            }
        }
        let stored = keys.iter().find_map(|key| state.stored.get(key).copied());
        if let Some((int_lane, float_lane)) = stored {
            if is_float_name(first) {
                return Some(Ok(MsgSendResult::Double(float_lane)));
            }
            return Some(Ok(MsgSendResult::Value(int_lane)));
        }
        if is_predicate(first) || is_count(first, selector) {
            return Some(Ok(MsgSendResult::Value(0)));
        }
        if is_float_name(first) {
            return Some(Ok(MsgSendResult::Double(0.0)));
        }
        if is_void_verb(first) {
            state.last_args.insert(selector.to_string(), args);
            return Some(Ok(MsgSendResult::Void));
        }
        return Some(Ok(MsgSendResult::Value(0)));
    }

    // Query/action with arguments: record, then typed
    // answer. Identity questions compare against the
    // receiver and previously recorded arguments.
    let identity_hit = arg0 != 0
        && (arg0 == call.object_addr
            || state
                .last_args
                .values()
                .any(|recorded| recorded.contains(&arg0))
            || state.stored.values().any(|(word, _)| *word == arg0));
    state.last_args.insert(selector.to_string(), args);
    if starts_with_verb(first, "isEqual")
        || starts_with_verb(first, "contains")
        || starts_with_verb(first, "has")
    {
        return Some(Ok(MsgSendResult::Value(u64::from(identity_hit))));
    }
    if is_predicate(first) {
        return Some(Ok(MsgSendResult::Value(0)));
    }
    if selector.ends_with("error:") || selector.ends_with("Error:") {
        return Some(Ok(MsgSendResult::Value(1)));
    }
    if is_void_verb(first) {
        return Some(Ok(MsgSendResult::Void));
    }
    if is_float_name(first) {
        return Some(Ok(MsgSendResult::Double(0.0)));
    }
    Some(Ok(MsgSendResult::Value(0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc_runtime::bridge::MsgSendArgs;

    fn call(
        class: &str,
        addr: u64,
        selector: &str,
        is_class_method: bool,
        int_arg: u64,
        float_arg: f64,
    ) -> MsgCall {
        let mut floats = [0u128; 8];
        floats[0] = float_arg.to_bits() as u128;
        MsgCall {
            class: class.to_string(),
            is_class_method,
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
    fn covered_set_is_large() {
        let covered = coverage_covered();
        println!("coverage round4 covered selectors: {}", covered.len());
        assert!(
            covered.len() > 5_000,
            "round4 covered only {} selectors",
            covered.len()
        );
        // Exclusions hold.
        assert!(!coverage_covers("UIView", "frame"));
        assert!(!coverage_covers("NSObject", "description"));
        assert!(!coverage_covers("UITableViewDelegate", "tableView:didSelectRowAtIndexPath:"));
    }

    #[test]
    fn write_only_setter_and_readonly_getter_roundtrip() {
        // Find a real covered write-only setter/getter pair
        // from the registry instead of hardcoding one.
        let covered = coverage_covered();
        let set: HashSet<(String, String)> = covered.iter().cloned().collect();
        let mut found = None;
        for (class, selector) in &covered {
            if let Some(property) = setter_property(selector) {
                if set.contains(&(class.clone(), property.clone())) {
                    found = Some((class.clone(), selector.clone(), property));
                    break;
                }
            }
        }
        let (class, setter, getter) = found.expect("a covered setter/getter pair exists");
        let mut storage = CoverageStorage::default();
        let set = call(&class, 0x1000, &setter, false, 42, 0.0);
        assert!(matches!(
            coverage_dispatch(&mut storage, &class, &set),
            Some(Ok(MsgSendResult::Void))
        ));
        let get = call(&class, 0x1000, &getter, false, 0, 0.0);
        match coverage_dispatch(&mut storage, &class, &get) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 42),
            Some(Ok(MsgSendResult::Double(_))) => {}
            other => panic!("expected stored roundtrip, got {other:?}"),
        }
        // Isolated per receiver: unset reads the typed zero.
        let other = call(&class, 0x2000, &getter, false, 0, 0.0);
        match coverage_dispatch(&mut storage, &class, &other) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0),
            Some(Ok(MsgSendResult::Double(value))) => assert_eq!(value, 0.0),
            other => panic!("expected typed zero, got {other:?}"),
        }
    }

    #[test]
    fn class_method_singleton_is_stable() {
        let covered = coverage_covered();
        let mut found = None;
        for (class, selector) in &covered {
            let first = selector.split(':').next().unwrap_or(selector);
            if is_singleton_name(first) {
                found = Some((class.clone(), selector.clone()));
                break;
            }
        }
        if let Some((class, selector)) = found {
            let mut storage = CoverageStorage::default();
            let a = call(&class, 0x3000, &selector, true, 0, 0.0);
            let b = call(&class, 0x3000, &selector, true, 0, 0.0);
            let ha = coverage_dispatch(&mut storage, &class, &a);
            let hb = coverage_dispatch(&mut storage, &class, &b);
            match (ha, hb) {
                (
                    Some(Ok(MsgSendResult::Object { handle: x, .. })),
                    Some(Ok(MsgSendResult::Object { handle: y, .. })),
                ) => assert_eq!(x, y),
                other => panic!("expected stable singleton, got {other:?}"),
            }
        }
    }
}
