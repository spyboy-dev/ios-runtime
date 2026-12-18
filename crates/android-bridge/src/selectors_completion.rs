//! Selector completion round 3: completion-handler
//! selectors across frameworks.
//!
//! Rounds 1 and 2 wired the property pairs and the
//! non-property method families, but every batch excluded
//! completion-handler selectors: answering without invoking
//! the block would strand the caller waiting on an async
//! result that never arrives, so those sends still landed
//! on unknown-selector. This module wires them to typed
//! host behavior instead: the send records its arguments
//! per receiver, then the dispatcher copies the trailing
//! completion block and invokes it synchronously with
//! zeroed arguments (nil result, nil error, NO for
//! bool-first handlers), so guest code waiting on the
//! completion actually runs and its state advances.
//! Synchronous delivery matches how the hand-routed
//! completion sites in this crate already behave.
//!
//! Covered shape: a registry selector whose last argument
//! is the completion handler (`...:completion:`,
//! `...:completionHandler:`, `...WithCompletionHandler:`),
//! with at most six arguments so the block travels in the
//! integer argument registers.
//!
//! Excluded, deliberately: delegate/data-source protocol
//! classes (guest code owns those methods), handler
//! property setters (`set...Handler:` stores a block for
//! later; the property batches own it), update/streaming
//! handlers (invoking once with nil would fake a stream
//! event), underscore/private selectors, the Matter
//! framework (generated cluster surface with no controller
//! or device behind it in this runtime; a nil-success
//! completion would lie about device state), and anything
//! an earlier batch or hand-written route already covers.
//! Dispatch runs as the last fallback after guest IMPs,
//! hand-written routing, and the round 1/2 storages, so no
//! real implementation is ever shadowed.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Per-object completion state: the last send's arguments
/// and how many completions this receiver has had invoked,
/// keyed by (receiver address, declaring class).
#[derive(Default)]
pub(crate) struct CompletionObjectState {
    pub(crate) last_args: Vec<u64>,
    pub(crate) invoked: u64,
}

/// Storage for every object this batch has seen.
#[derive(Default)]
pub(crate) struct CompletionStorage {
    pub(crate) objects: HashMap<(u64, String), CompletionObjectState>,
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

/// Owner class to framework, from the selector registry.
fn owner_frameworks() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        api_registry::SELECTORS
            .iter()
            .map(|(framework, class, _, _)| (*class, *framework))
            .collect()
    })
}

/// Protocol-shaped classes whose methods guest code owns.
fn is_protocol_class(class: &str) -> bool {
    class.ends_with("Delegate") || class.ends_with("DataSource") || class.ends_with("Protocol")
}

/// Whether the selector's last argument is a completion
/// handler this batch can invoke: `completion:`,
/// `completionHandler:`, or a `...CompletionHandler:` /
/// `...WithCompletion:` final component. Handler property
/// setters and update/streaming handlers are excluded.
fn last_arg_is_completion(selector: &str) -> bool {
    let Some(last) = selector
        .strip_suffix(':')
        .and_then(|s| s.rsplit(':').next())
    else {
        return false;
    };
    if last == "completion" || last == "completionHandler" {
        return true;
    }
    if last.contains("UpdateHandler") || last.contains("updateHandler") {
        return false;
    }
    // A single-argument `set...Handler:` is a property
    // setter storing the block, not an async operation.
    if selector.matches(':').count() == 1 && selector.starts_with("set") {
        return false;
    }
    (last.ends_with("CompletionHandler") && last.len() > "CompletionHandler".len())
        || (last.ends_with("WithCompletion") && last.len() > "WithCompletion".len())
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
        || foundation::selectors_foundation::batch_contains(class, selector)
}

/// Whether this (class, selector) is a completion-handler
/// selector with host behavior behind it.
pub(crate) fn completion_covers(class: &str, selector: &str) -> bool {
    if is_protocol_class(class) || selector.contains('_') {
        return false;
    }
    // The block must travel in the integer argument
    // registers (six slots); stack-argument completions
    // stay uncovered rather than guessed at.
    let arg_count = selector.matches(':').count();
    if arg_count == 0 || arg_count > 6 {
        return false;
    }
    if !last_arg_is_completion(selector) {
        return false;
    }
    if owner_frameworks().get(class).copied() == Some("Matter")
        || api_registry::class_framework(class) == Some("Matter")
    {
        return false;
    }
    if covered_elsewhere(class, selector) {
        return false;
    }
    registry_pairs().contains(&(class, selector))
}

/// Every (class, selector) this batch covers, for the
/// registry coverage set.
pub(crate) fn completion_covered() -> Vec<(String, String)> {
    let mut covered = Vec::new();
    let mut seen = HashSet::new();
    for (_, class, selector, _) in api_registry::SELECTORS {
        if completion_covers(class, selector)
            && seen.insert((class.to_string(), selector.to_string()))
        {
            covered.push((class.to_string(), selector.to_string()));
        }
    }
    covered
}

/// Record one completion-handler send and return the block
/// address the caller must invoke (the last integer
/// argument), or `None` when the selector is not covered.
/// Invocation itself needs the bridge core, so it stays
/// with the dispatcher; this records the send first so the
/// state is consistent even if the block re-enters.
pub(crate) fn completion_record(
    storage: &mut CompletionStorage,
    class: &str,
    object_addr: u64,
    selector: &str,
    int_args: &[u64],
) -> Option<u64> {
    if !completion_covers(class, selector) {
        return None;
    }
    let arg_count = selector.matches(':').count();
    let block = int_args.get(arg_count - 1).copied().unwrap_or(0);
    let state = storage
        .objects
        .entry((object_addr, class.to_string()))
        .or_default();
    state.last_args = int_args[..arg_count.min(int_args.len())].to_vec();
    state.invoked += 1;
    Some(block)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covered_set_is_large_and_excludes_matter() {
        let covered = completion_covered();
        println!("completion covered selectors: {}", covered.len());
        assert!(
            covered.len() > 1_000,
            "completion covered only {} selectors",
            covered.len()
        );
        // No Matter cluster selectors, no protocol owners,
        // no handler property setters.
        for (class, selector) in &covered {
            assert_ne!(
                owner_frameworks().get(class.as_str()).copied(),
                Some("Matter"),
                "{class} {selector}"
            );
            assert!(!is_protocol_class(class), "{class} {selector}");
            assert!(
                !(selector.matches(':').count() == 1 && selector.starts_with("set")),
                "{class} {selector}"
            );
            assert!(last_arg_is_completion(selector), "{class} {selector}");
        }
    }

    #[test]
    fn known_completion_selectors_cover() {
        // CloudKit save, the pair the round 2 probe used to
        // assert uncovered.
        assert!(completion_covers(
            "CKDatabase",
            "saveRecord:completionHandler:"
        ));
        // Handler property setters stay with the property
        // batches; update handlers stay uncovered.
        assert!(!completion_covers("CKDatabase", "setCompletionHandler:"));
        assert!(!last_arg_is_completion("startWithUpdateHandler:"));
        assert!(!last_arg_is_completion(
            "loadDataWithCompletionHandler:queue:"
        ));
        assert!(last_arg_is_completion("loadDataWithCompletionHandler:"));
        assert!(last_arg_is_completion("fetchWithCompletion:"));
    }

    #[test]
    fn record_returns_trailing_block_and_counts() {
        let covered = completion_covered();
        let (class, selector) = covered
            .iter()
            .find(|(_, selector)| selector.matches(':').count() == 2)
            .expect("a two-argument completion selector")
            .clone();
        let mut storage = CompletionStorage::default();
        let block = completion_record(&mut storage, &class, 0x4000, &selector, &[0x5000, 0x6000]);
        assert_eq!(block, Some(0x6000));
        let state = &storage.objects[&(0x4000, class.clone())];
        assert_eq!(state.last_args, vec![0x5000, 0x6000]);
        assert_eq!(state.invoked, 1);
        // Uncovered selectors record nothing.
        assert_eq!(
            completion_record(&mut storage, &class, 0x4000, "description", &[]),
            None
        );
    }
}
