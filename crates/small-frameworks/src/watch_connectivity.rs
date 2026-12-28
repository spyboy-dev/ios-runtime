//! WatchConnectivity (gate widening).
//!
//! Values held real as set; no device service is
//! performed or faked.

/// A `WCSession`: activation state and reachable flag held real as set; activate count held. No watch is paired or messaged.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WCSession {
    activation_state: i64,
    is_reachable: bool,
    activate_count: usize,
}

impl WCSession {
    pub fn new() -> Self { Self::default() }
    pub fn set_activation_state(&mut self, value: i64) {
        self.activation_state = value;
    }
    pub fn activation_state(&self) -> i64 { self.activation_state }
    pub fn set_is_reachable(&mut self, value: bool) {
        self.is_reachable = value;
    }
    pub fn is_reachable(&self) -> bool { self.is_reachable }
    pub fn set_activate_count(&mut self, value: usize) {
        self.activate_count = value;
    }
    pub fn activate_count(&self) -> usize { self.activate_count }
    pub fn activate(&mut self) -> bool {
        self.activate_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!("<WCSession: activation_state={}>", self.activation_state)
    }
}

/// A `WCSessionFile`: file size and metadata count held real as set. No file is transferred.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WCSessionFile {
    file_size: i64,
    metadata_count: usize,
}

impl WCSessionFile {
    pub fn new() -> Self { Self::default() }
    pub fn set_file_size(&mut self, value: i64) {
        self.file_size = value;
    }
    pub fn file_size(&self) -> i64 { self.file_size }
    pub fn set_metadata_count(&mut self, value: usize) {
        self.metadata_count = value;
    }
    pub fn metadata_count(&self) -> usize { self.metadata_count }
    pub fn description(&self) -> String {
        format!("<WCSessionFile: file_size={}>", self.file_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_and_session_file_hold_real_values() {
        let mut session = WCSession::new();
        assert_eq!(session.activation_state(), 0);
        assert_eq!(session.is_reachable(), false);
        assert_eq!(session.activate_count(), 0);
        session.set_activation_state(2);
        assert_eq!(session.activation_state(), 2);
        session.set_is_reachable(true);
        assert_eq!(session.is_reachable(), true);
        assert!(!session.activate());
        assert_eq!(session.activate_count(), 1);
        assert!(session.description().contains("WCSession"));

        let mut file = WCSessionFile::new();
        assert_eq!(file.file_size(), 0);
        assert_eq!(file.metadata_count(), 0);
        file.set_file_size(4096);
        assert_eq!(file.file_size(), 4096);
        file.set_metadata_count(3);
        assert_eq!(file.metadata_count(), 3);
        assert!(file.description().contains("WCSessionFile"));
    }
}
