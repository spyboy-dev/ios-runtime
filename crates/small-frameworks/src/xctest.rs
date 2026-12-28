//! XCTest (gate widening).
//!
//! Values held real as set; no test is
//! run, measured or faked.

/// A `XCTApplicationLaunchMetric`: launch count and animation wait count held real as set. No app is launched or measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTApplicationLaunchMetric {
    launch_count: usize,
    animation_wait_count: usize,
}

impl XCTApplicationLaunchMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_launch_count(&mut self, value: usize) {
        self.launch_count = value;
    }
    pub fn launch_count(&self) -> usize { self.launch_count }
    pub fn set_animation_wait_count(&mut self, value: usize) {
        self.animation_wait_count = value;
    }
    pub fn animation_wait_count(&self) -> usize { self.animation_wait_count }
    pub fn description(&self) -> String {
        format!("<XCTApplicationLaunchMetric: launch_count={}>", self.launch_count)
    }
}

/// A `XCTAttachment`: lifetime and payload size held real as set. No attachment data is stored.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTAttachment {
    lifetime: i64,
    payload_size: i64,
}

impl XCTAttachment {
    pub fn new() -> Self { Self::default() }
    pub fn set_lifetime(&mut self, value: i64) {
        self.lifetime = value;
    }
    pub fn lifetime(&self) -> i64 { self.lifetime }
    pub fn set_payload_size(&mut self, value: i64) {
        self.payload_size = value;
    }
    pub fn payload_size(&self) -> i64 { self.payload_size }
    pub fn description(&self) -> String {
        format!("<XCTAttachment: lifetime={}>", self.lifetime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_launch_metric_and_attachment_hold_real_values() {
        let mut metric = XCTApplicationLaunchMetric::new();
        assert_eq!(metric.launch_count(), 0);
        assert_eq!(metric.animation_wait_count(), 0);
        metric.set_launch_count(2);
        assert_eq!(metric.launch_count(), 2);
        metric.set_animation_wait_count(1);
        assert_eq!(metric.animation_wait_count(), 1);
        assert!(metric.description().contains("XCTApplicationLaunchMetric"));

        let mut attachment = XCTAttachment::new();
        assert_eq!(attachment.lifetime(), 0);
        assert_eq!(attachment.payload_size(), 0);
        attachment.set_lifetime(1);
        assert_eq!(attachment.lifetime(), 1);
        attachment.set_payload_size(4096);
        assert_eq!(attachment.payload_size(), 4096);
        assert!(attachment.description().contains("XCTAttachment"));
    }
}
