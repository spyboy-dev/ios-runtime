//! iAd and os classes: values held real as set. No ad attribution
//! is fetched and no log is emitted to the system.

/// An `ADClient`: segment count and replace-existing flag held real
/// as set. No ad attribution is fetched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ADClient {
    segment_count: usize,
    replace_existing: bool,
}

impl ADClient {
    pub fn new() -> Self { Self::default() }
    pub fn set_segment_count(&mut self, value: usize) {
        self.segment_count = value;
    }
    pub fn segment_count(&self) -> usize { self.segment_count }
    pub fn set_replace_existing(&mut self, value: bool) {
        self.replace_existing = value;
    }
    pub fn replace_existing(&self) -> bool { self.replace_existing }
    pub fn description(&self) -> String {
        format!("<ADClient: segment_count={}>", self.segment_count)
    }
}

/// An `OSLog`: enabled and signposts-enabled flags held real as
/// set. No log is emitted to the system.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OSLog {
    enabled: bool,
    signposts_enabled: bool,
}

impl OSLog {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
    }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_signposts_enabled(&mut self, value: bool) {
        self.signposts_enabled = value;
    }
    pub fn signposts_enabled(&self) -> bool { self.signposts_enabled }
    pub fn description(&self) -> String {
        format!("<OSLog: enabled={}>", self.enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_and_log_hold_real_values() {
        let mut client = ADClient::new();
        assert_eq!(client.segment_count(), 0);
        assert!(!client.replace_existing());
        client.set_segment_count(3);
        assert_eq!(client.segment_count(), 3);
        client.set_replace_existing(true);
        assert!(client.replace_existing());
        assert!(client.description().contains("ADClient"));

        let mut log = OSLog::new();
        assert!(!log.enabled());
        assert!(!log.signposts_enabled());
        log.set_enabled(true);
        assert!(log.enabled());
        log.set_signposts_enabled(true);
        assert!(log.signposts_enabled());
        assert!(log.description().contains("OSLog"));
    }
}
