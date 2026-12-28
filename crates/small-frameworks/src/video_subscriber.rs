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


/// A `VSAccountManagerResult`: cancellation held real.
/// No account request is run or completed here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountManagerResult {
    cancelled: bool,
}

impl VSAccountManagerResult {
    pub fn new() -> Self { Self::default() }
    pub fn cancel(&mut self) { self.cancelled = true; }
    pub fn is_cancelled(&self) -> bool { self.cancelled }
    pub fn description(&self) -> String {
        format!(
            "<VSAccountManagerResult: cancelled={}>",
            self.cancelled
        )
    }
}

/// A `VSAccountMetadata`: provider identifier held real
/// as supplied. No SAML answer, expiration date or
/// verification data is invented.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountMetadata {
    account_provider_identifier: String,
    has_provider_response: bool,
}

impl VSAccountMetadata {
    pub fn new() -> Self { Self::default() }
    pub fn set_account_provider_identifier(
        &mut self, identifier: &str,
    ) {
        self.account_provider_identifier =
            identifier.to_string();
    }
    pub fn account_provider_identifier(&self) -> &str {
        &self.account_provider_identifier
    }
    pub fn set_has_provider_response(&mut self, has: bool) {
        self.has_provider_response = has;
    }
    pub fn has_provider_response(&self) -> bool {
        self.has_provider_response
    }
    pub fn description(&self) -> String {
        format!(
            "<VSAccountMetadata: provider={}>",
            self.account_provider_identifier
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

    #[test]
    fn manager_result_and_metadata_hold_real_values() {
        let mut result = VSAccountManagerResult::new();
        assert!(!result.is_cancelled());
        result.cancel();
        assert!(result.is_cancelled());
        assert!(result
            .description()
            .contains("VSAccountManagerResult"));

        let mut metadata = VSAccountMetadata::new();
        assert_eq!(metadata.account_provider_identifier(), "");
        assert!(!metadata.has_provider_response());
        metadata.set_account_provider_identifier("com.example.tv");
        metadata.set_has_provider_response(true);
        assert_eq!(
            metadata.account_provider_identifier(),
            "com.example.tv"
        );
        assert!(metadata.has_provider_response());
        assert!(metadata
            .description()
            .contains("VSAccountMetadata"));
    }
}
