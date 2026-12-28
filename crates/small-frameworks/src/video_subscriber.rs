//! VideoSubscriberAccount (gate widening 410+411).
//!
//! `VSAccountApplicationProvider` holds its localized
//! display name and identifier real as supplied.
//! `VSAccountManager` holds delegate presence and the
//! count of enqueued metadata requests real; access
//! status stays honestly not-determined and no account
//! authentication or metadata fetch is faked.

/// A `VSAccountApplicationProvider`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountApplicationProvider {
    localized_display_name: String,
    identifier: String,
}

impl VSAccountApplicationProvider {
    pub fn new() -> Self { Self::default() }

    pub fn with_localized_display_name_identifier(
        localized_display_name: &str,
        identifier: &str,
    ) -> Self {
        Self {
            localized_display_name:
                localized_display_name.to_string(),
            identifier: identifier.to_string(),
        }
    }

    pub fn localized_display_name(&self) -> &str {
        &self.localized_display_name
    }
    pub fn identifier(&self) -> &str { &self.identifier }

    pub fn description(&self) -> String {
        format!(
            "<VSAccountApplicationProvider: identifier={} \
             name={}>",
            self.identifier, self.localized_display_name
        )
    }
}

/// A `VSAccountManager`: delegate presence and enqueued
/// request count held real. No sign-in is presented, no
/// access is granted and no metadata is fetched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountManager {
    delegate_present: bool,
    enqueued_requests: usize,
}

impl VSAccountManager {
    pub fn new() -> Self { Self::default() }

    pub fn set_delegate_present(&mut self, present: bool) {
        self.delegate_present = present;
    }
    pub fn delegate_present(&self) -> bool {
        self.delegate_present
    }

    /// 0 = not determined; no provider account is signed
    /// in here, so no other status is invented.
    pub fn access_status(&self) -> i64 { 0 }

    pub fn enqueue_metadata_request(&mut self) {
        self.enqueued_requests += 1;
    }
    pub fn enqueued_requests(&self) -> usize {
        self.enqueued_requests
    }

    pub fn description(&self) -> String {
        format!(
            "<VSAccountManager: enqueued={}>",
            self.enqueued_requests
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_provider_and_manager_hold_real_values() {
        let provider =
            VSAccountApplicationProvider::with_localized_display_name_identifier(
                "Example TV", "com.example.tv",
            );
        assert_eq!(provider.localized_display_name(), "Example TV");
        assert_eq!(provider.identifier(), "com.example.tv");
        assert!(provider
            .description()
            .contains("VSAccountApplicationProvider"));
        let fresh = VSAccountApplicationProvider::new();
        assert_eq!(fresh.localized_display_name(), "");
        assert_eq!(fresh.identifier(), "");

        let mut manager = VSAccountManager::new();
        assert!(!manager.delegate_present());
        assert_eq!(manager.access_status(), 0);
        assert_eq!(manager.enqueued_requests(), 0);
        manager.set_delegate_present(true);
        manager.enqueue_metadata_request();
        manager.enqueue_metadata_request();
        assert!(manager.delegate_present());
        assert_eq!(manager.enqueued_requests(), 2);
        assert_eq!(manager.access_status(), 0);
        assert!(manager.description().contains("VSAccountManager"));
    }
}
