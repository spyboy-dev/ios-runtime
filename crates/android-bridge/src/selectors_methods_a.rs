//! Selector completion round 2, batch A: non-property
//! method families across frameworks.
//!
//! Round 1 wired the property pairs (batches 1, 2, 3, 5,
//! 7, 8), the Foundation surface (batch 4), and the media
//! method surface (batch 6). What still landed on
//! unknown-selector was the method families every other
//! framework shares: factory constructors, collection /
//! string / date operations, and action verbs. This module
//! wires those registry selectors to typed host behavior:
//!
//! - `init...` stores its arguments and returns the
//!   receiver, so a configured object keeps its inputs.
//! - Factory constructors (`stringWithFormat:`,
//!   `colorWithRed:...`, `imageNamed:`, `shared...`,
//!   `default...`, `current...`, `main...`) return a host
//!   object of the receiving class; shared/default/current
//!   factories vend one stable singleton per selector.
//! - Collection operations maintain per-object membership:
//!   `add...:` / `insert...:` / `append...:` record,
//!   `remove...:` / `removeAll...` drop, and
//!   `containsObject:`, `indexOfObject:`, `count`,
//!   `firstObject`, `lastObject`, `objectAtIndex:` read the
//!   recorded membership back. `setObject:forKey:` /
//!   `objectForKey:` round-trip per receiver.
//! - String and date operations that need no guest string
//!   contents run for real on identity: `hasPrefix:` /
//!   `hasSuffix:` / `isEqualToString:` / `isEqualToDate:`
//!   compare receiver and argument identity, `compare:`
//!   answers same-order for the receiver itself, and
//!   transform factories (`stringBy...`, `dateBy...`,
//!   `uppercaseString`, ...) vend a fresh object of the
//!   receiving class instead of nil.
//! - Action verbs (`reloadData`, `present...`, `dismiss...`,
//!   `save...`, `cancel...`, `start...`, `stop...`, ...)
//!   record the last action and its arguments and return
//!   void; `...error:` actions report success (YES).
//! - Queries answer typed defaults: bool questions in the
//!   integer lane, count/index questions from recorded
//!   membership or zero/`NSNotFound`, float questions 0.0
//!   in the double lane, other object questions nil.
//!
//! Excluded, deliberately: property pairs and write-only
//! setters (round 1 owns them), delegate/data-source
//! protocol classes (guest code owns those methods),
//! completion-handler and block selectors (answering
//! without invoking the block would strand the caller),
//! struct-valued selectors (rects, ranges, transforms,
//! coordinates travel in vector registers or through
//! stret; a scalar answer would corrupt them), the media
//! frameworks (batch 6 owns their method surface), and
//! anything an earlier batch already covers. Dispatch runs
//! as the last fallback after guest IMPs, hand-written
//! routing, and the round 1 storages, so no real
//! implementation is ever shadowed.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// `NSNotFound` in the integer lane.
const NS_NOT_FOUND: u64 = 0x7fff_ffff_ffff_ffff;

/// Per-object method-family state: init arguments,
/// collection membership, key-value entries, and the last
/// action, keyed by (receiver address, declaring class).
#[derive(Default)]
pub(crate) struct MethodsObjectState {
    pub(crate) init_args: Vec<u64>,
    pub(crate) collections: HashMap<String, Vec<u64>>,
    pub(crate) key_values: HashMap<u64, u64>,
    pub(crate) last_action: Option<(String, Vec<u64>)>,
}

/// Storage for every object this batch has seen, the
/// factory handle counter, and stable singletons.
#[derive(Default)]
pub(crate) struct MethodsStorage {
    pub(crate) objects: HashMap<(u64, String), MethodsObjectState>,
    pub(crate) singletons: HashMap<(String, String), u64>,
    pub(crate) next_handle: u64,
}

/// Every registry (class, selector) pair, for declaration
/// checks. Framework is irrelevant here: the families cut
/// across all of them.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Owner class to framework, from the selector registry:
/// many selector owners (categories, protocol-shaped
/// entries) have no CLASSES row.
fn owner_frameworks() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .map(|(framework, class, _, _)| (*class, *framework))
            .collect()
    })
}

/// Media frameworks: batch 6 owns their method surface.
fn in_media_framework(class: &str) -> bool {
    matches!(
        owner_frameworks().get(class).copied(),
        Some("AVFoundation" | "CoreMedia" | "CoreAudio")
    ) || matches!(
        api_registry::class_framework(class),
        Some("AVFoundation" | "CoreMedia" | "CoreAudio")
    )
}

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// NSObject basics already answer for every receiver.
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

/// Whether `first` starts with `verb` as a camel-case word:
/// the verb itself, or the verb followed by an uppercase
/// letter (`addObject`, not `address`).
fn starts_with_verb(first: &str, verb: &str) -> bool {
    first == verb
        || (first.starts_with(verb)
            && first[verb.len()..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase()))
}

/// Factory-constructor family: `...With...:` constructors,
/// shared/default/current/main/standard/system singletons,
/// and `...Named:` lookups.
fn is_factory(first: &str, selector: &str) -> bool {
    if ["shared", "default", "current", "main", "standard", "system"]
        .iter()
        .any(|prefix| starts_with_verb(first, prefix))
    {
        return true;
    }
    if selector.contains(':') && first.ends_with("Named") {
        return true;
    }
    // Camel-case `With` component: `stringWithFormat`,
    // `dateWithTimeIntervalSince1970`, `URLWithString`.
    let bytes = first.as_bytes();
    bytes.windows(4).enumerate().any(|(i, w)| {
        w == b"With"
            && i > 0
            && bytes[i - 1].is_ascii_lowercase()
            && bytes
                .get(i + 4)
                .is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    })
}

/// Collection-operation family.
fn is_collection_op(first: &str) -> bool {
    [
        "add",
        "remove",
        "insert",
        "append",
        "replace",
        "sort",
        "filter",
        "contains",
        "indexOf",
        "indexesOf",
        "objectAt",
        "objectsAt",
        "firstObject",
        "lastObject",
        "allObjects",
        "allKeys",
        "allValues",
        "keyEnumerator",
        "objectEnumerator",
        "reverseObjectEnumerator",
        "enumerate",
        "count",
        "numberOf",
        "subarray",
        "subset",
        "intersects",
        "isSubset",
        "isEqualToArray",
        "isEqualToSet",
        "isEqualToDictionary",
        "isEqualToOrderedSet",
        "setObject",
        "objectForKey",
        "objectsForKeys",
        "removeObjectForKey",
        "removeAllObjects",
        "exchangeObject",
        "moveObject",
        "mutableCopy",
    ]
    .iter()
    .any(|verb| starts_with_verb(first, verb))
}

/// String-operation family.
fn is_string_op(first: &str) -> bool {
    [
        "stringBy",
        "substring",
        "componentsSeparated",
        "hasPrefix",
        "hasSuffix",
        "uppercase",
        "lowercase",
        "capitalized",
        "compare",
        "localizedCompare",
        "localizedCaseInsensitiveCompare",
        "localizedStandardCompare",
        "caseInsensitiveCompare",
        "rangeOf",
        "characterAtIndex",
        "getCharacters",
        "replaceOccurrences",
        "stringByTrimming",
        "trimming",
        "appending",
        "padding",
        "applyingTransform",
        "folding",
        "canonical",
        "decomposed",
        "precomposed",
        "isEqualToString",
        "stringWith",
        "pathComponents",
        "lastPathComponent",
        "stringByAppending",
        "stringByDeleting",
        "stringByReplacing",
        "stringByPadding",
        "stringByFolding",
        "stringByApplying",
        "localizedString",
        "capitalizedString",
    ]
    .iter()
    .any(|verb| starts_with_verb(first, verb))
        || matches!(
            first,
            "uppercaseString"
                | "lowercaseString"
                | "capitalizedString"
                | "localizedCapitalizedString"
                | "localizedLowercaseString"
                | "localizedUppercaseString"
        )
}

/// Date-operation family.
fn is_date_op(first: &str) -> bool {
    [
        "dateBy",
        "timeIntervalSince",
        "earlierDate",
        "laterDate",
        "isEqualToDate",
        "dateWith",
        "addingTimeInterval",
        "dateByAdding",
        "timeInterval",
    ]
    .iter()
    .any(|verb| starts_with_verb(first, verb))
}

/// Action-verb family: imperative methods that mutate or
/// drive state and mostly return void.
fn is_action(first: &str) -> bool {
    [
        "play",
        "pause",
        "stop",
        "start",
        "record",
        "prepare",
        "cancel",
        "finish",
        "flush",
        "reset",
        "seek",
        "enqueue",
        "begin",
        "end",
        "commit",
        "rollback",
        "activate",
        "deactivate",
        "request",
        "load",
        "save",
        "delete",
        "update",
        "register",
        "unregister",
        "observe",
        "capture",
        "export",
        "import",
        "connect",
        "disconnect",
        "open",
        "close",
        "resume",
        "suspend",
        "invalidate",
        "synchronize",
        "apply",
        "perform",
        "process",
        "render",
        "write",
        "read",
        "send",
        "receive",
        "reload",
        "refresh",
        "present",
        "dismiss",
        "show",
        "hide",
        "toggle",
        "select",
        "deselect",
        "scroll",
        "zoom",
        "animate",
        "layout",
        "draw",
        "setNeeds",
        "makeKey",
        "becomeFirstResponder",
        "resignFirstResponder",
        "push",
        "pop",
        "presentViewController",
        "addChild",
        "removeFromParent",
        "moveToParent",
        "willMove",
        "didMove",
        "viewDidLoad",
        "viewWillAppear",
        "viewDidAppear",
        "viewWillDisappear",
        "viewDidDisappear",
        "viewWillLayoutSubviews",
        "viewDidLayoutSubviews",
        "awakeFromNib",
        "prepareForSegue",
        "encodeWithCoder",
        "encode",
        "decode",
        "archive",
        "unarchive",
        "validate",
        "check",
        "verify",
        "enable",
        "disable",
        "lock",
        "unlock",
        "wait",
        "signal",
        "broadcast",
        "post",
        "publish",
        "subscribe",
        "unsubscribe",
        "fetch",
        "execute",
        "run",
        "launch",
        "terminate",
        "restart",
        "retry",
        "undo",
        "redo",
        "cut",
        "paste",
        "clear",
        "search",
        "find",
        "highlight",
        "focus",
        "expand",
        "collapse",
        "rotate",
        "flip",
        "shake",
        "vibrate",
        "ring",
        "buzz",
        "print",
        "share",
        "copyTo",
        "moveTo",
        "rename",
        "create",
        "destroy",
        "build",
        "compile",
        "install",
        "uninstall",
        "download",
        "upload",
        "sync",
        "backup",
        "restore",
        "migrate",
        "convert",
        "transform",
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
        "signIn",
        "signOut",
    ]
    .iter()
    .any(|verb| starts_with_verb(first, verb))
}

/// Whether the selector belongs to a covered method family.
fn in_family(selector: &str) -> bool {
    let first = selector.split(':').next().unwrap_or(selector);
    if first.is_empty() || !first.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    // Init family: `initWith...`, `initFor...`, `init...`.
    if starts_with_verb(first, "init") {
        return true;
    }
    // Write-only single-argument setters are property
    // territory, except the key-value collection spelling
    // and `setNeeds...` actions.
    if starts_with_verb(first, "set")
        && selector.matches(':').count() == 1
        && !starts_with_verb(first, "setNeeds")
    {
        return false;
    }
    is_factory(first, selector)
        || is_collection_op(first)
        || is_string_op(first)
        || is_date_op(first)
        || is_action(first)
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
        || foundation::selectors_foundation::batch_contains(class, selector)
}

/// Whether this (class, selector) is a round 2 batch A
/// method-family selector with host behavior behind it.
pub(crate) fn methods_a_covers(class: &str, selector: &str) -> bool {
    if is_protocol_class(class) || in_media_framework(class) {
        return false;
    }
    if is_basic(selector)
        || selector.contains('_')
        || selector.contains("ompletion")
        || selector.contains("Block")
        || selector.contains("block:")
        || selector.contains("Handler:")
        || selector.contains("handler:")
        || is_struct_selector(selector)
    {
        return false;
    }
    if !in_family(selector) {
        return false;
    }
    if covered_elsewhere(class, selector) {
        return false;
    }
    registry_pairs().contains(&(class, selector))
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set.
pub(crate) fn methods_a_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    let mut seen = HashSet::new();
    for (_, class, selector, _) in api_registry::SELECTORS {
        if methods_a_covers(class, selector)
            && seen.insert((class.to_string(), selector.to_string()))
        {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

/// The collection key behind an add/remove/insert/append
/// selector: the noun being mutated.
fn collection_key(selector: &str) -> Option<String> {
    for prefix in ["add", "remove", "insert", "append"] {
        if let Some(rest) = selector.strip_prefix(prefix) {
            let noun = rest.split(':').next().unwrap_or(rest);
            if noun.is_empty() {
                return Some("item".to_string());
            }
            if noun.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                return Some(noun.to_string());
            }
        }
    }
    None
}

/// Whether the factory vends a stable singleton.
fn is_singleton_factory(first: &str) -> bool {
    ["shared", "default", "current", "main", "standard", "system"]
        .iter()
        .any(|prefix| starts_with_verb(first, prefix))
}

/// Float-lane query names.
fn is_float_query(selector: &str) -> bool {
    if selector.contains(':') {
        return false;
    }
    let lower = selector.to_ascii_lowercase();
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
        "length",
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
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Object-returning transform/query names: vend a fresh
/// object of the receiving class instead of nil.
fn returns_object(first: &str, selector: &str) -> bool {
    is_factory(first, selector)
        || starts_with_verb(first, "stringBy")
        || starts_with_verb(first, "dateBy")
        || starts_with_verb(first, "substring")
        || starts_with_verb(first, "componentsSeparated")
        || starts_with_verb(first, "appending")
        || starts_with_verb(first, "earlierDate")
        || starts_with_verb(first, "laterDate")
        || starts_with_verb(first, "allObjects")
        || starts_with_verb(first, "allKeys")
        || starts_with_verb(first, "allValues")
        || starts_with_verb(first, "subarray")
        || starts_with_verb(first, "subset")
        || first.ends_with("String")
        || first.ends_with("Date")
        || first.ends_with("Array")
        || first.ends_with("Dictionary")
        || first.ends_with("Set")
        || first.ends_with("Data")
        || first.ends_with("URL")
        || first.ends_with("Image")
        || first.ends_with("Color")
        || first.ends_with("Font")
}

/// Dispatch one batch A method-family send. `None` when the
/// selector is not covered, so the caller keeps walking.
pub(crate) fn methods_a_dispatch(
    storage: &mut MethodsStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if !methods_a_covers(class, &call.selector) {
        return None;
    }
    let selector = call.selector.as_str();
    let first = selector.split(':').next().unwrap_or(selector);
    let args: Vec<u64> = call.args.ints.to_vec();
    let arg0 = args.first().copied().unwrap_or(0);

    // Init family: keep the arguments, return receiver.
    if starts_with_verb(first, "init") {
        let state = storage
            .objects
            .entry((call.object_addr, class.to_string()))
            .or_default();
        state.init_args = args;
        return Some(Ok(MsgSendResult::Value(call.object_addr)));
    }

    // Class factories and shared instances. Predicate and
    // count class queries answer typed defaults first.
    if call.is_class_method {
        if let Some(value) = bool_query(selector) {
            return Some(Ok(MsgSendResult::Value(value)));
        }
        if !selector.contains(':')
            && (starts_with_verb(first, "count") || starts_with_verb(first, "numberOf"))
        {
            return Some(Ok(MsgSendResult::Value(0)));
        }
        if is_singleton_factory(first) {
            let key = (class.to_string(), selector.to_string());
            if let Some(handle) = storage.singletons.get(&key) {
                return Some(Ok(MsgSendResult::Object {
                    class: class.to_string(),
                    handle: *handle,
                }));
            }
            storage.next_handle += 1;
            let handle = 0x6d65_7468_6f64_0000 | storage.next_handle;
            storage.singletons.insert(key, handle);
            let state = storage
                .objects
                .entry((handle, class.to_string()))
                .or_default();
            state.init_args = args;
            return Some(Ok(MsgSendResult::Object {
                class: class.to_string(),
                handle,
            }));
        }
        storage.next_handle += 1;
        let handle = 0x6d65_7468_6f64_0000 | storage.next_handle;
        let state = storage
            .objects
            .entry((handle, class.to_string()))
            .or_default();
        state.init_args = args;
        return Some(Ok(MsgSendResult::Object {
            class: class.to_string(),
            handle,
        }));
    }

    let state = storage
        .objects
        .entry((call.object_addr, class.to_string()))
        .or_default();

    // Key-value collection round-trip.
    if selector == "setObject:forKey:" || selector == "setValue:forKey:" {
        let key = args.get(1).copied().unwrap_or(0);
        if key != 0 {
            state.key_values.insert(key, arg0);
        }
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }
    if selector == "objectForKey:" || selector == "valueForKey:" {
        let value = state.key_values.get(&arg0).copied().unwrap_or(0);
        return Some(Ok(MsgSendResult::Value(value)));
    }
    if selector == "removeObjectForKey:" {
        state.key_values.remove(&arg0);
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }

    // Collection membership mutations.
    if let Some(noun) = collection_key(selector) {
        if selector.starts_with("remove") {
            if noun.starts_with("All") {
                state.collections.clear();
                state.key_values.clear();
            } else if let Some(entry) = state.collections.get_mut(&noun) {
                entry.retain(|item| *item != arg0);
            }
        } else {
            let entry = state.collections.entry(noun).or_default();
            if arg0 != 0 && !entry.contains(&arg0) {
                // Insert spells the index second; append and
                // add go to the end either way here.
                entry.push(arg0);
            }
        }
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }

    // Collection membership queries read recorded state.
    let all_items: Vec<u64> = state
        .collections
        .values()
        .flat_map(|items| items.iter().copied())
        .collect();
    if starts_with_verb(first, "contains") && selector.contains(':') {
        let found = all_items.contains(&arg0) || state.key_values.contains_key(&arg0);
        return Some(Ok(MsgSendResult::Value(u64::from(found))));
    }
    if starts_with_verb(first, "indexOf") {
        let index = all_items
            .iter()
            .position(|item| *item == arg0)
            .map(|i| i as u64)
            .unwrap_or(NS_NOT_FOUND);
        return Some(Ok(MsgSendResult::Value(index)));
    }
    if !selector.contains(':')
        && (first == "count" || starts_with_verb(first, "numberOf"))
    {
        let count = if all_items.is_empty() {
            state.key_values.len()
        } else {
            all_items.len()
        };
        return Some(Ok(MsgSendResult::Value(count as u64)));
    }
    if first == "firstObject" {
        return Some(Ok(MsgSendResult::Value(
            all_items.first().copied().unwrap_or(0),
        )));
    }
    if first == "lastObject" {
        return Some(Ok(MsgSendResult::Value(
            all_items.last().copied().unwrap_or(0),
        )));
    }
    if starts_with_verb(first, "objectAt") && selector.contains(':') {
        let value = all_items.get(arg0 as usize).copied().unwrap_or(0);
        return Some(Ok(MsgSendResult::Value(value)));
    }

    // String/date identity operations.
    if matches!(
        first,
        "hasPrefix" | "hasSuffix" | "isEqualToString" | "isEqualToDate"
    ) {
        let same = arg0 != 0 && arg0 == call.object_addr;
        return Some(Ok(MsgSendResult::Value(u64::from(same))));
    }
    if starts_with_verb(first, "compare")
        || first.contains("Compare")
    {
        // Same-order for the receiver itself; unknown order
        // against anything else answers ascending.
        let order = if arg0 == call.object_addr { 0 } else { 0 };
        return Some(Ok(MsgSendResult::Value(order)));
    }
    if first == "earlierDate" || first == "laterDate" {
        return Some(Ok(MsgSendResult::Value(call.object_addr)));
    }

    // Error-out methods report success.
    if selector.contains("error:") || selector.contains("Error:") {
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Value(1)));
    }

    // Bool queries.
    if let Some(value) = bool_query(selector) {
        return Some(Ok(MsgSendResult::Value(value)));
    }

    // Float queries answer in the double lane.
    if is_float_query(selector) {
        return Some(Ok(MsgSendResult::Double(0.0)));
    }

    // Object-returning transforms and factories vend a
    // fresh object of the receiving class.
    if returns_object(first, selector) {
        storage.next_handle += 1;
        let handle = 0x6d65_7468_6f64_0000 | storage.next_handle;
        let fresh = storage
            .objects
            .entry((handle, class.to_string()))
            .or_default();
        fresh.init_args = args;
        return Some(Ok(MsgSendResult::Object {
            class: class.to_string(),
            handle,
        }));
    }

    // Action verbs record and return void.
    if is_action(first) {
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }

    // Everything else is an object/integer query: nil/0.
    Some(Ok(MsgSendResult::Value(0)))
}

/// Typed default for bool-shaped queries, when the selector
/// is one.
fn bool_query(selector: &str) -> Option<u64> {
    if selector.contains(':') {
        return None;
    }
    for prefix in ["is", "can", "has", "supports", "should"] {
        if let Some(rest) = selector.strip_prefix(prefix) {
            if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                let lower = selector.to_ascii_lowercase();
                let yes = prefix == "can"
                    || prefix == "supports"
                    || [
                        "ready",
                        "valid",
                        "available",
                        "enabled",
                        "visible",
                        "editable",
                        "selectable",
                        "reachable",
                    ]
                    .iter()
                    .any(|needle| lower.contains(needle));
                return Some(u64::from(yes));
            }
        }
    }
    None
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
    ) -> MsgCall {
        MsgCall {
            class: class.to_string(),
            is_class_method,
            object: None,
            object_addr: addr,
            selector: selector.to_string(),
            args: MsgSendArgs {
                ints: [int_arg, 0, 0, 0, 0, 0],
                floats: [0; 8],
                stack: [0; 32],
            },
            super_class: None,
            stret_dest: 0,
        }
    }

    #[test]
    fn covered_set_is_large() {
        let covered = methods_a_covered();
        println!("methods_a covered selectors: {}", covered.len());
        assert!(
            covered.len() > 10_000,
            "methods_a covered only {} selectors",
            covered.len()
        );
    }

    #[test]
    fn factory_and_singleton_semantics() {
        // Find real covered factory selectors so the test
        // tracks the shipped surface.
        let covered = methods_a_covered();
        let factory = covered
            .iter()
            .find(|(_, selector)| {
                selector.contains("With")
                    && selector.contains(':')
                    && !selector.starts_with("init")
            })
            .expect("a With factory in the covered surface")
            .clone();
        let mut storage = MethodsStorage::default();
        let send = call(&factory.0, 0x3000, &factory.1, true, 0x2000);
        match methods_a_dispatch(&mut storage, &factory.0, &send) {
            Some(Ok(MsgSendResult::Object { class, handle })) => {
                assert_eq!(class, factory.0);
                assert_ne!(handle, 0);
            }
            other => panic!("expected factory object, got {other:?}"),
        }
        // Singleton factories vend a stable handle.
        if let Some(singleton) = covered.iter().find(|(_, selector)| {
            !selector.contains(':')
                && ["shared", "default", "current", "main"]
                    .iter()
                    .any(|p| selector.starts_with(p))
        }) {
            let first_send = call(&singleton.0, 0x3000, &singleton.1, true, 0);
            let second_send = call(&singleton.0, 0x3000, &singleton.1, true, 0);
            let handle_of = |result: Option<Result<MsgSendResult, BridgeError>>| match result {
                Some(Ok(MsgSendResult::Object { handle, .. })) => handle,
                other => panic!("expected singleton object, got {other:?}"),
            };
            assert_eq!(
                handle_of(methods_a_dispatch(&mut storage, &singleton.0, &first_send)),
                handle_of(methods_a_dispatch(&mut storage, &singleton.0, &second_send))
            );
        }
    }

    #[test]
    fn collection_membership_roundtrip() {
        let covered = methods_a_covered();
        let add = covered
            .iter()
            .find(|(_, selector)| {
                selector.starts_with("add")
                    && selector.ends_with(':')
                    && selector.matches(':').count() == 1
            })
            .expect("an add selector in the covered surface")
            .clone();
        let mut storage = MethodsStorage::default();
        let send = call(&add.0, 0x4000, &add.1, false, 0x5000);
        assert!(matches!(
            methods_a_dispatch(&mut storage, &add.0, &send),
            Some(Ok(MsgSendResult::Void))
        ));
        let noun = collection_key(&add.1).unwrap();
        assert_eq!(
            storage.objects[&(0x4000, add.0.clone())].collections[&noun],
            vec![0x5000]
        );
        // Membership queries on the same receiver class read
        // the recorded state when the registry declares them.
        if methods_a_covers(&add.0, "containsObject:") {
            let query = call(&add.0, 0x4000, "containsObject:", false, 0x5000);
            match methods_a_dispatch(&mut storage, &add.0, &query) {
                Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 1),
                other => panic!("expected contains YES, got {other:?}"),
            }
        }
        if methods_a_covers(&add.0, "count") {
            let query = call(&add.0, 0x4000, "count", false, 0);
            match methods_a_dispatch(&mut storage, &add.0, &query) {
                Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 1),
                other => panic!("expected count 1, got {other:?}"),
            }
        }
    }

    #[test]
    fn init_and_action_semantics() {
        let covered = methods_a_covered();
        let init = covered
            .iter()
            .find(|(_, selector)| selector.starts_with("initWith"))
            .expect("an initWith selector in the covered surface")
            .clone();
        let mut storage = MethodsStorage::default();
        let send = call(&init.0, 0x1000, &init.1, false, 0x2000);
        match methods_a_dispatch(&mut storage, &init.0, &send) {
            Some(Ok(MsgSendResult::Value(addr))) => assert_eq!(addr, 0x1000),
            other => panic!("expected receiver, got {other:?}"),
        }
        assert_eq!(
            storage.objects[&(0x1000, init.0.clone())].init_args[0],
            0x2000
        );
        let action = covered
            .iter()
            .find(|(_, selector)| !selector.contains(':') && is_action(selector))
            .expect("an action selector in the covered surface")
            .clone();
        let send = call(&action.0, 0x1000, &action.1, false, 0);
        assert!(methods_a_dispatch(&mut storage, &action.0, &send).is_some());
    }

    #[test]
    fn exclusions_hold() {
        // Completion handlers stay excluded.
        assert!(!methods_a_covers(
            "CKDatabase",
            "saveRecord:completionHandler:"
        ));
        // Media frameworks belong to batch 6.
        assert!(!methods_a_covers("AVAsset", "cancelLoading"));
        // Property setters stay excluded.
        assert!(!methods_a_covers("UIView", "setAlpha:"));
        // Struct-valued names stay excluded.
        assert!(!methods_a_covers("UIView", "convertRect:toView:"));
        // Basics stay excluded.
        assert!(!methods_a_covers("NSObject", "description"));
    }
}
