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


/// A `VSAccountMetadataRequest`: channel, title and
/// option flags held real as set. The request is never
/// sent and no authentication is presented.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountMetadataRequest {
    channel_identifier: String,
    localized_video_title: String,
    force_authentication: bool,
    interruption_allowed: bool,
    include_account_provider_identifier: bool,
    include_authentication_expiration_date: bool,
}

impl VSAccountMetadataRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_channel_identifier(&mut self, id: &str) {
        self.channel_identifier = id.to_string();
    }
    pub fn channel_identifier(&self) -> &str {
        &self.channel_identifier
    }
    pub fn set_localized_video_title(&mut self, title: &str) {
        self.localized_video_title = title.to_string();
    }
    pub fn localized_video_title(&self) -> &str {
        &self.localized_video_title
    }
    pub fn set_force_authentication(&mut self, force: bool) {
        self.force_authentication = force;
    }
    pub fn force_authentication(&self) -> bool {
        self.force_authentication
    }
    pub fn set_interruption_allowed(&mut self, allowed: bool) {
        self.interruption_allowed = allowed;
    }
    pub fn interruption_allowed(&self) -> bool {
        self.interruption_allowed
    }
    pub fn set_include_account_provider_identifier(
        &mut self, include: bool,
    ) {
        self.include_account_provider_identifier = include;
    }
    pub fn include_account_provider_identifier(&self) -> bool {
        self.include_account_provider_identifier
    }
    pub fn set_include_authentication_expiration_date(
        &mut self, include: bool,
    ) {
        self.include_authentication_expiration_date = include;
    }
    pub fn include_authentication_expiration_date(&self) -> bool {
        self.include_authentication_expiration_date
    }
    pub fn description(&self) -> String {
        format!(
            "<VSAccountMetadataRequest: channel={}>",
            self.channel_identifier
        )
    }
}

/// A `VSAccountProviderResponse`: scheme, body and
/// status held real as supplied; no provider response
/// is fetched or authenticated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAccountProviderResponse {
    authentication_scheme: String,
    body: String,
    status: i64,
}

impl VSAccountProviderResponse {
    pub fn new() -> Self { Self::default() }
    pub fn set_authentication_scheme(&mut self, scheme: &str) {
        self.authentication_scheme = scheme.to_string();
    }
    pub fn authentication_scheme(&self) -> &str {
        &self.authentication_scheme
    }
    pub fn set_body(&mut self, body: &str) {
        self.body = body.to_string();
    }
    pub fn body(&self) -> &str { &self.body }
    pub fn set_status(&mut self, status: i64) {
        self.status = status;
    }
    pub fn status(&self) -> i64 { self.status }
    pub fn description(&self) -> String {
        format!(
            "<VSAccountProviderResponse: status={}>",
            self.status
        )
    }
}


/// A `VSAppleSubscription`: customer ID and product
/// codes held real as supplied; no subscription is
/// purchased or verified.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSAppleSubscription {
    customer_id: String,
    product_codes: Vec<String>,
}

impl VSAppleSubscription {
    pub fn new() -> Self { Self::default() }
    pub fn with_customer_id_product_codes(
        customer_id: &str, product_codes: &[&str],
    ) -> Self {
        Self {
            customer_id: customer_id.to_string(),
            product_codes: product_codes
                .iter().map(|s| s.to_string()).collect(),
        }
    }
    pub fn customer_id(&self) -> &str { &self.customer_id }
    pub fn product_codes(&self) -> &[String] {
        &self.product_codes
    }
    pub fn description(&self) -> String {
        format!(
            "<VSAppleSubscription: customer={}>",
            self.customer_id
        )
    }
}

/// A `VSSubscription`: billing identifier, access level
/// and tier identifiers held real as set; no
/// entitlement is granted or checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSSubscription {
    billing_identifier: String,
    access_level: i64,
    tier_identifiers: Vec<String>,
}

impl VSSubscription {
    pub fn new() -> Self { Self::default() }
    pub fn set_billing_identifier(&mut self, id: &str) {
        self.billing_identifier = id.to_string();
    }
    pub fn billing_identifier(&self) -> &str {
        &self.billing_identifier
    }
    pub fn set_access_level(&mut self, level: i64) {
        self.access_level = level;
    }
    pub fn access_level(&self) -> i64 { self.access_level }
    pub fn set_tier_identifiers(&mut self, tiers: &[&str]) {
        self.tier_identifiers =
            tiers.iter().map(|s| s.to_string()).collect();
    }
    pub fn tier_identifiers(&self) -> &[String] {
        &self.tier_identifiers
    }
    pub fn description(&self) -> String {
        format!(
            "<VSSubscription: billing={} level={}>",
            self.billing_identifier, self.access_level
        )
    }
}


/// A `VSSubscriptionRegistrationCenter`: whether a
/// current subscription is registered, held real.
/// Registering grants no entitlement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSSubscriptionRegistrationCenter {
    has_current_subscription: bool,
}

impl VSSubscriptionRegistrationCenter {
    pub fn new() -> Self { Self::default() }
    pub fn set_has_current_subscription(&mut self, has: bool) {
        self.has_current_subscription = has;
    }
    pub fn has_current_subscription(&self) -> bool {
        self.has_current_subscription
    }
    pub fn description(&self) -> String {
        format!(
            "<VSSubscriptionRegistrationCenter: current={}>",
            if self.has_current_subscription {
                "set"
            } else {
                "none"
            }
        )
    }
}

/// A `VSUserAccount`: identifiers, account type and
/// flags held real as set; no account is signed in
/// or trusted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSUserAccount {
    identifier: String,
    account_provider_identifier: String,
    billing_identifier: String,
    account_type: i64,
    signed_out: bool,
    requires_system_trust: bool,
}

impl VSUserAccount {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, id: &str) {
        self.identifier = id.to_string();
    }
    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn set_account_provider_identifier(&mut self, id: &str) {
        self.account_provider_identifier = id.to_string();
    }
    pub fn account_provider_identifier(&self) -> &str {
        &self.account_provider_identifier
    }
    pub fn set_billing_identifier(&mut self, id: &str) {
        self.billing_identifier = id.to_string();
    }
    pub fn billing_identifier(&self) -> &str {
        &self.billing_identifier
    }
    pub fn set_account_type(&mut self, account_type: i64) {
        self.account_type = account_type;
    }
    pub fn account_type(&self) -> i64 { self.account_type }
    pub fn set_signed_out(&mut self, signed_out: bool) {
        self.signed_out = signed_out;
    }
    pub fn is_signed_out(&self) -> bool { self.signed_out }
    pub fn set_requires_system_trust(&mut self, trust: bool) {
        self.requires_system_trust = trust;
    }
    pub fn requires_system_trust(&self) -> bool {
        self.requires_system_trust
    }
    pub fn description(&self) -> String {
        format!(
            "<VSUserAccount: identifier={} type={}>",
            self.identifier, self.account_type
        )
    }
}


/// A `VSUserAccountManager`: query and update counts
/// held real. Queries answer no accounts; no account
/// service is contacted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VSUserAccountManager {
    query_count: usize,
    update_count: usize,
}

impl VSUserAccountManager {
    pub fn new() -> Self { Self::default() }
    pub fn query_user_accounts(&mut self) {
        self.query_count += 1;
    }
    pub fn query_count(&self) -> usize { self.query_count }
    pub fn update_user_account(&mut self) {
        self.update_count += 1;
    }
    pub fn update_count(&self) -> usize { self.update_count }
    pub fn description(&self) -> String {
        format!(
            "<VSUserAccountManager: queries={} updates={}>",
            self.query_count, self.update_count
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

    #[test]
    fn metadata_request_and_provider_response_hold_real_values() {
        let mut request = VSAccountMetadataRequest::new();
        assert_eq!(request.channel_identifier(), "");
        assert!(!request.force_authentication());
        request.set_channel_identifier("chan.1");
        request.set_localized_video_title("Example Show");
        request.set_force_authentication(true);
        request.set_include_account_provider_identifier(true);
        assert_eq!(request.channel_identifier(), "chan.1");
        assert_eq!(request.localized_video_title(), "Example Show");
        assert!(request.force_authentication());
        assert!(request.include_account_provider_identifier());
        assert!(!request.include_authentication_expiration_date());
        assert!(request
            .description()
            .contains("VSAccountMetadataRequest"));

        let mut response = VSAccountProviderResponse::new();
        assert_eq!(response.status(), 0);
        response.set_authentication_scheme("saml");
        response.set_body("<response/>");
        response.set_status(200);
        assert_eq!(response.authentication_scheme(), "saml");
        assert_eq!(response.body(), "<response/>");
        assert_eq!(response.status(), 200);
        assert!(response
            .description()
            .contains("VSAccountProviderResponse"));
    }

    #[test]
    fn apple_subscription_and_subscription_hold_real_values() {
        let fresh = VSAppleSubscription::new();
        assert_eq!(fresh.customer_id(), "");
        assert!(fresh.product_codes().is_empty());
        let made = VSAppleSubscription::with_customer_id_product_codes(
            "cust.1", &["prod.monthly", "prod.yearly"],
        );
        assert_eq!(made.customer_id(), "cust.1");
        assert_eq!(made.product_codes().len(), 2);
        assert_eq!(made.product_codes()[0], "prod.monthly");
        assert!(made.description().contains("VSAppleSubscription"));

        let mut sub = VSSubscription::new();
        assert_eq!(sub.access_level(), 0);
        sub.set_billing_identifier("bill.1");
        sub.set_access_level(2);
        sub.set_tier_identifiers(&["tier.basic"]);
        assert_eq!(sub.billing_identifier(), "bill.1");
        assert_eq!(sub.access_level(), 2);
        assert_eq!(sub.tier_identifiers().len(), 1);
        assert!(sub.description().contains("VSSubscription"));
    }

    #[test]
    fn registration_center_and_user_account_hold_real_values() {
        let mut center = VSSubscriptionRegistrationCenter::new();
        assert!(!center.has_current_subscription());
        center.set_has_current_subscription(true);
        assert!(center.has_current_subscription());
        center.set_has_current_subscription(false);
        assert!(!center.has_current_subscription());
        assert!(center
            .description()
            .contains("VSSubscriptionRegistrationCenter"));

        let mut account = VSUserAccount::new();
        assert_eq!(account.identifier(), "");
        assert!(!account.is_signed_out());
        account.set_identifier("user.1");
        account.set_account_provider_identifier("com.example.tv");
        account.set_billing_identifier("bill.1");
        account.set_account_type(1);
        account.set_signed_out(true);
        assert_eq!(account.identifier(), "user.1");
        assert_eq!(
            account.account_provider_identifier(),
            "com.example.tv"
        );
        assert_eq!(account.billing_identifier(), "bill.1");
        assert_eq!(account.account_type(), 1);
        assert!(account.is_signed_out());
        assert!(!account.requires_system_trust());
        assert!(account.description().contains("VSUserAccount"));
    }

    #[test]
    fn user_account_manager_and_circle_hold_real_values() {
        let mut manager = VSUserAccountManager::new();
        assert_eq!(manager.query_count(), 0);
        assert_eq!(manager.update_count(), 0);
        manager.query_user_accounts();
        manager.update_user_account();
        assert_eq!(manager.query_count(), 1);
        assert_eq!(manager.update_count(), 1);
        assert!(manager
            .description()
            .contains("VSUserAccountManager"));
    }
}
