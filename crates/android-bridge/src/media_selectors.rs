//! Selector completion batch 6: AVFoundation, CoreMedia,
//! and CoreAudio method surface.
//!
//! Batch 2 wires the AVFoundation property pairs (getter
//! plus `setX:` setter) to per-object storage. Everything
//! else in these frameworks landed on typed
//! unknown-selector errors host-side: the AV classes are
//! placeholders in the host registries and only a guest
//! dylib IMP could answer. This module wires the remaining
//! registry selectors to typed host behavior:
//!
//! - `init...` stores its arguments and returns the
//!   receiver, so a configured object keeps its inputs.
//! - Class factories (`assetWithURL:`, `sharedInstance`,
//!   `defaultDevice...`) return a fresh host object of the
//!   receiving class.
//! - `add...:` / `remove...:` maintain a per-object
//!   collection, so additions and removals are observable
//!   in the recorded state; `removeAll...` clears it.
//! - Write-only `set...:` selectors store their value.
//! - Action verbs (`play`, `pause`, `startRunning`,
//!   `cancelLoading`, ...) record the last action and its
//!   arguments and return void.
//! - Queries answer typed defaults: bool questions in the
//!   integer lane, count questions zero, float questions
//!   0.0 in the double lane, object questions nil, and
//!   `...error:` methods report success (YES).
//!
//! Excluded, deliberately: property pairs (batch 2 owns
//! them), delegate/data-source protocol classes (guest
//! code owns those methods), completion-handler and block
//! selectors (answering without invoking the block would
//! strand the caller), and struct-valued selectors
//! (CMTime, ranges, rects, transforms travel in vector
//! registers or through stret; a scalar answer would
//! corrupt them). Guest IMPs still win dispatch for guest
//! receivers, so a guest dylib implementation of any of
//! these selectors is never shadowed.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use objc_runtime::bridge::{BridgeError, MsgSendResult};
use objc_runtime::direct::MsgCall;

/// Frameworks covered by this batch.
pub(crate) const MEDIA_FRAMEWORKS: [&str; 3] = ["AVFoundation", "CoreMedia", "CoreAudio"];

/// Per-object media state: init arguments, write-only
/// setter values, add/remove collections, and the last
/// action, keyed by (receiver address, declaring class).
#[derive(Default)]
pub(crate) struct MediaObjectState {
    pub(crate) init_args: Vec<u64>,
    pub(crate) values: HashMap<String, (u64, f64)>,
    pub(crate) collections: HashMap<String, Vec<u64>>,
    pub(crate) last_action: Option<(String, Vec<u64>)>,
}

/// Storage for every media object this batch has seen,
/// plus the factory handle counter.
#[derive(Default)]
pub(crate) struct MediaStorage {
    pub(crate) objects: HashMap<(u64, String), MediaObjectState>,
    pub(crate) next_handle: u64,
}

/// Every registry (class, selector) pair in the batch
/// frameworks, for pair detection and declaration checks.
fn registry_pairs() -> &'static HashSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<HashSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, _)| MEDIA_FRAMEWORKS.contains(framework))
            .map(|(_, class, selector, _)| (*class, *selector))
            .collect()
    })
}

/// Owner class to framework, from the selector registry:
/// many selector owners (categories, protocol-shaped
/// entries) have no CLASSES row, so class_framework alone
/// misses them.
fn owner_frameworks() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> =
        OnceLock::new();
    MAP.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .filter(|(framework, _, _, _)| {
                MEDIA_FRAMEWORKS.contains(framework)
            })
            .map(|(framework, class, _, _)| (*class, *framework))
            .collect()
    })
}

/// Whether the registry declares this class in a batch
/// framework.
fn in_media_framework(class: &str) -> bool {
    owner_frameworks().contains_key(class)
        || matches!(
            api_registry::class_framework(class),
            Some(framework) if MEDIA_FRAMEWORKS.contains(&framework)
        )
}

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// Whether this selector is one half of a property pair
/// (batch 2 territory): a no-argument getter with a
/// declared `setX:` setter, or that setter.
fn is_property_pair(class: &str, selector: &str) -> bool {
    let pairs = registry_pairs();
    if !selector.contains(':') && !selector.starts_with("init") {
        let mut chars = selector.chars();
        if let Some(first) = chars.next() {
            let setter = format!("set{}{}:", first.to_ascii_uppercase(), chars.as_str());
            if pairs.contains(&(class, setter.as_str())) {
                return true;
            }
        }
        if let Some(rest) = selector.strip_prefix("is") {
            if rest.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                let setter = format!("set{rest}:");
                if pairs.contains(&(class, setter.as_str())) {
                    return true;
                }
            }
        }
    }
    if let Some(rest) = selector
        .strip_prefix("set")
        .and_then(|s| s.strip_suffix(':'))
    {
        if !rest.contains(':') && !rest.is_empty() {
            let mut chars = rest.chars();
            if let Some(first) = chars.next() {
                if first.is_ascii_uppercase() {
                    let property = format!("{}{}", first.to_ascii_lowercase(), chars.as_str());
                    if pairs.contains(&(class, property.as_str())) {
                        return true;
                    }
                    let bool_getter = format!("is{rest}");
                    if pairs.contains(&(class, bool_getter.as_str())) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Struct-valued selector names: excluded, see module docs.
fn is_struct_selector(selector: &str) -> bool {
    let first = selector.split(':').next().unwrap_or(selector);
    let lower = first.to_ascii_lowercase();
    [
        "duration",
        "timerange",
        "currenttime",
        "rect",
        "bounds",
        "frame",
        "size",
        "point",
        "transform",
        "coordinate",
        "region",
        "insets",
        "matrix",
        "dimensions",
        "extent",
        "timescale",
        "presentationtimestamp",
        "decode timestamp",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
        || lower.ends_with("range")
        || lower == "time"
        || lower.ends_with("timestamp")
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

/// Whether this (class, selector) is a batch 6 media
/// selector with host behavior behind it.
pub(crate) fn media_covers(class: &str, selector: &str) -> bool {
    if !in_media_framework(class) || is_protocol_class(class) {
        return false;
    }
    if is_basic(selector)
        || selector.contains('_')
        || selector.contains("ompletion")
        || selector.contains("Block")
        || selector.contains("block:")
        || is_struct_selector(selector)
        || is_property_pair(class, selector)
    {
        return false;
    }
    registry_pairs().contains(&(class, selector))
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set.
pub(crate) fn media_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    let mut seen = HashSet::new();
    for (framework, class, selector, _) in api_registry::SELECTORS {
        if !MEDIA_FRAMEWORKS.contains(framework) {
            continue;
        }
        if media_covers(class, selector) && seen.insert((class.to_string(), selector.to_string())) {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

/// The collection key behind an `addX:` / `removeX:`
/// selector: the noun being added or removed.
fn collection_key(selector: &str) -> Option<String> {
    for prefix in ["add", "remove"] {
        if let Some(rest) = selector.strip_prefix(prefix) {
            let noun = rest.split(':').next().unwrap_or(rest);
            if noun.is_empty() {
                return Some("item".to_string());
            }
            if !noun.is_empty() && noun.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                return Some(noun.to_string());
            }
        }
    }
    None
}

/// Action verbs that return void and record state.
fn is_action(selector: &str) -> bool {
    let first = selector.split(':').next().unwrap_or(selector);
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
        "insert",
        "append",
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
    ]
    .iter()
    .any(|verb| {
        first == *verb
            || (first.starts_with(verb)
                && first[verb.len()..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase()))
    })
}

/// Float-lane query names.
fn is_float_query(selector: &str) -> bool {
    if selector.contains(':') {
        return false;
    }
    let lower = selector.to_ascii_lowercase();
    [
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
        "amplitude",
        "bitrate",
        "samplerate",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Dispatch one batch 6 media send. `None` when the
/// selector is not covered, so the caller keeps walking
/// the superclass chain.
pub(crate) fn media_dispatch(
    storage: &mut MediaStorage,
    class: &str,
    call: &MsgCall,
) -> Option<Result<MsgSendResult, BridgeError>> {
    if !media_covers(class, &call.selector) {
        return None;
    }
    let selector = call.selector.as_str();
    let args: Vec<u64> = call.args.ints.to_vec();

    // Init family: keep the arguments, return receiver.
    if selector.starts_with("init") {
        let state = storage
            .objects
            .entry((call.object_addr, class.to_string()))
            .or_default();
        state.init_args = args;
        return Some(Ok(MsgSendResult::Value(call.object_addr)));
    }

    // Class factories and shared instances: fresh object
    // of the receiving class.
    if call.is_class_method {
        storage.next_handle += 1;
        let handle = 0x6d65_6469_6100_0000 | storage.next_handle;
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

    // Add/remove collections.
    if let Some(noun) = collection_key(selector) {
        if selector.starts_with("add") {
            let entry = state.collections.entry(noun).or_default();
            if args[0] != 0 && !entry.contains(&args[0]) {
                entry.push(args[0]);
            }
        } else if noun.starts_with("All") {
            state.collections.clear();
        } else if let Some(entry) = state.collections.get_mut(&noun) {
            entry.retain(|item| *item != args[0]);
        }
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }

    // Write-only setters store their value.
    if selector.starts_with("set") && selector.ends_with(':') {
        state
            .values
            .insert(selector.to_string(), (args[0], call.args.double(0)));
        return Some(Ok(MsgSendResult::Void));
    }

    // Error-out methods report success.
    if selector.contains("error:") || selector.contains("Error:") {
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Value(1)));
    }

    // Bool queries.
    for prefix in ["is", "can", "has", "supports", "should"] {
        if let Some(rest) = selector.strip_prefix(prefix) {
            if !selector.contains(':')
                && rest.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                let lower = selector.to_ascii_lowercase();
                let yes = prefix == "can"
                    || [
                        "playable",
                        "readable",
                        "exportable",
                        "composable",
                        "ready",
                        "valid",
                        "available",
                    ]
                    .iter()
                    .any(|needle| lower.contains(needle));
                return Some(Ok(MsgSendResult::Value(u64::from(yes))));
            }
        }
    }

    // Count queries.
    if !selector.contains(':')
        && (selector.starts_with("count")
            || selector.starts_with("numberOf")
            || selector.starts_with("indexOf"))
    {
        return Some(Ok(MsgSendResult::Value(0)));
    }

    // Float queries answer in the double lane.
    if is_float_query(selector) {
        return Some(Ok(MsgSendResult::Double(0.0)));
    }

    // Action verbs record and return void.
    if is_action(selector) {
        state.last_action = Some((selector.to_string(), args));
        return Some(Ok(MsgSendResult::Void));
    }

    // Everything else is an object/integer query: nil/0.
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
    fn init_factory_action_and_query_semantics() {
        let mut storage = MediaStorage::default();
        // Init returns the receiver and keeps arguments.
        let init = call("AVAsset", 0x1000, "initWithURL:", false, 0x2000);
        match media_dispatch(&mut storage, "AVAsset", &init) {
            Some(Ok(MsgSendResult::Value(addr))) => assert_eq!(addr, 0x1000),
            other => panic!("expected receiver, got {other:?}"),
        }
        assert_eq!(
            storage.objects[&(0x1000, "AVAsset".to_string())].init_args[0],
            0x2000
        );
        // Class factory returns a fresh object of the class.
        let factory = call("AVAsset", 0x3000, "assetWithURL:", true, 0x2000);
        match media_dispatch(&mut storage, "AVAsset", &factory) {
            Some(Ok(MsgSendResult::Object { class, handle })) => {
                assert_eq!(class, "AVAsset");
                assert_ne!(handle, 0);
            }
            other => panic!("expected factory object, got {other:?}"),
        }
        // Bool and count queries answer typed defaults.
        let playable = call("AVAsset", 0x1000, "isPlayable", false, 0);
        match media_dispatch(&mut storage, "AVAsset", &playable) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 1),
            other => panic!("expected YES, got {other:?}"),
        }
        let protected = call("AVAsset", 0x1000, "hasProtectedContent", false, 0);
        match media_dispatch(&mut storage, "AVAsset", &protected) {
            Some(Ok(MsgSendResult::Value(value))) => assert_eq!(value, 0),
            other => panic!("expected NO, got {other:?}"),
        }
        // Action verbs record state and return void.
        let cancel = call("AVAsset", 0x1000, "cancelLoading", false, 0);
        assert!(matches!(
            media_dispatch(&mut storage, "AVAsset", &cancel),
            Some(Ok(MsgSendResult::Void))
        ));
        assert_eq!(
            storage.objects[&(0x1000, "AVAsset".to_string())]
                .last_action
                .as_ref()
                .map(|(name, _)| name.as_str()),
            Some("cancelLoading")
        );
    }

    #[test]
    fn add_remove_collection_roundtrip() {
        let mut storage = MediaStorage::default();
        // Find a real add/remove pair in the registry so
        // the test tracks the shipped surface.
        let covered = media_covered();
        let add = covered
            .iter()
            .find(|(_, selector)| {
                selector.starts_with("add")
                    && selector.len() > 4
                    && selector.ends_with(':')
                    && selector.matches(':').count() == 1
            })
            .expect("an add selector in the media surface")
            .clone();
        let (class, selector) = (&add.0, &add.1);
        let send = call(class, 0x4000, selector, false, 0x5000);
        assert!(media_dispatch(&mut storage, class, &send).is_some());
        let noun = collection_key(selector).unwrap();
        assert_eq!(
            storage.objects[&(0x4000, class.clone())].collections[&noun],
            vec![0x5000]
        );
    }

    #[test]
    fn exclusions_hold() {
        // Property pair: batch 2 owns it.
        assert!(!media_covers("AVPlayerItem", "preferredPeakBitRate"));
        assert!(!media_covers("AVPlayerItem", "setPreferredPeakBitRate:"));
        // Struct-valued: CMTime duration stays excluded.
        assert!(!media_covers("AVAsset", "duration"));
        // Completion handler: excluded, never stranded.
        assert!(!media_covers(
            "AVAsset",
            "loadMediaSelectionGroupFor:completionHandler:"
        ));
        // Outside the batch frameworks.
        assert!(!media_covers("UIView", "alpha"));
        assert!(!media_covers("MKMapView", "showsBuildings"));
    }

    #[test]
    fn covered_set_is_large() {
        let covered = media_covered();
        assert!(
            covered.len() > 2_500,
            "media batch covered only {} selectors",
            covered.len()
        );
        println!("media covered selectors: {}", covered.len());
    }
}
