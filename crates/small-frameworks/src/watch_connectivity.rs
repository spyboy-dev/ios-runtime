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

/// A `WCSessionFileTransfer`: progress fraction and cancel count held real as set/called. No file is transferred.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct WCSessionFileTransfer {
    progress: f64,
    cancel_count: usize,
}

impl WCSessionFileTransfer {
    pub fn new() -> Self { Self::default() }
    pub fn set_progress(&mut self, value: f64) {
        self.progress = value;
    }
    pub fn progress(&self) -> f64 { self.progress }
    pub fn set_cancel_count(&mut self, value: usize) {
        self.cancel_count = value;
    }
    pub fn cancel_count(&self) -> usize { self.cancel_count }
    pub fn cancel(&mut self) {
        self.cancel_count += 1;
    }
    pub fn description(&self) -> String {
        format!("<WCSessionFileTransfer: progress={}>", self.progress)
    }
}

/// A `WCSessionUserInfoTransfer`: user info count and transferring flag held real as set. No user info is sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WCSessionUserInfoTransfer {
    user_info_count: usize,
    is_transferring: bool,
}

impl WCSessionUserInfoTransfer {
    pub fn new() -> Self { Self::default() }
    pub fn set_user_info_count(&mut self, value: usize) {
        self.user_info_count = value;
    }
    pub fn user_info_count(&self) -> usize { self.user_info_count }
    pub fn set_is_transferring(&mut self, value: bool) {
        self.is_transferring = value;
    }
    pub fn is_transferring(&self) -> bool { self.is_transferring }
    pub fn description(&self) -> String {
        format!("<WCSessionUserInfoTransfer: user_info_count={}>", self.user_info_count)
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

    #[test]
    fn file_transfer_and_user_info_transfer_hold_real_values() {
        let mut transfer = WCSessionFileTransfer::new();
        assert_eq!(transfer.progress(), 0.0);
        assert_eq!(transfer.cancel_count(), 0);
        transfer.set_progress(0.5);
        assert_eq!(transfer.progress(), 0.5);
        transfer.cancel();
        assert_eq!(transfer.cancel_count(), 1);
        assert!(transfer.description().contains("WCSessionFileTransfer"));

        let mut info = WCSessionUserInfoTransfer::new();
        assert_eq!(info.user_info_count(), 0);
        assert_eq!(info.is_transferring(), false);
        info.set_user_info_count(5);
        assert_eq!(info.user_info_count(), 5);
        info.set_is_transferring(true);
        assert_eq!(info.is_transferring(), true);
        assert!(info.description().contains("WCSessionUserInfoTransfer"));
    }
}
