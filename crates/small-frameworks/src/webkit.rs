//! WebKit (gate widening).
//!
//! Values held real as set; no device service is
//! performed or faked.

/// A `WKContentRuleList`: rule count and enabled flag held real as set. No content rules are compiled or applied.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContentRuleList {
    rule_count: usize,
    is_enabled: bool,
}

impl WKContentRuleList {
    pub fn new() -> Self { Self::default() }
    pub fn set_rule_count(&mut self, value: usize) {
        self.rule_count = value;
    }
    pub fn rule_count(&self) -> usize { self.rule_count }
    pub fn set_is_enabled(&mut self, value: bool) {
        self.is_enabled = value;
    }
    pub fn is_enabled(&self) -> bool { self.is_enabled }
    pub fn description(&self) -> String {
        format!("<WKContentRuleList: rule_count={}>", self.rule_count)
    }
}

/// A `WKContentRuleListStore`: stored list count and lookup count held real as set/called. No rule list is stored or compiled.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContentRuleListStore {
    stored_count: usize,
    lookup_count: usize,
}

impl WKContentRuleListStore {
    pub fn new() -> Self { Self::default() }
    pub fn set_stored_count(&mut self, value: usize) {
        self.stored_count = value;
    }
    pub fn stored_count(&self) -> usize { self.stored_count }
    pub fn set_lookup_count(&mut self, value: usize) {
        self.lookup_count = value;
    }
    pub fn lookup_count(&self) -> usize { self.lookup_count }
    pub fn lookup(&mut self) -> bool {
        self.lookup_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!("<WKContentRuleListStore: stored_count={}>", self.stored_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_rule_list_and_store_hold_real_values() {
        let mut list = WKContentRuleList::new();
        assert_eq!(list.rule_count(), 0);
        assert_eq!(list.is_enabled(), false);
        list.set_rule_count(12);
        assert_eq!(list.rule_count(), 12);
        list.set_is_enabled(true);
        assert_eq!(list.is_enabled(), true);
        assert!(list.description().contains("WKContentRuleList"));

        let mut store = WKContentRuleListStore::new();
        assert_eq!(store.stored_count(), 0);
        assert_eq!(store.lookup_count(), 0);
        store.set_stored_count(2);
        assert_eq!(store.stored_count(), 2);
        assert!(!store.lookup());
        assert_eq!(store.lookup_count(), 1);
        assert!(store.description().contains("WKContentRuleListStore"));
    }
}
