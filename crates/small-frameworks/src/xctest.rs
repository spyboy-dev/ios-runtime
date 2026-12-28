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

/// A `XCTCPUMetric`: sample count and signpost flag held real as set. No CPU is sampled or measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTCPUMetric {
    sample_count: usize,
    is_signpost: bool,
}

impl XCTCPUMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_sample_count(&mut self, value: usize) {
        self.sample_count = value;
    }
    pub fn sample_count(&self) -> usize { self.sample_count }
    pub fn set_is_signpost(&mut self, value: bool) {
        self.is_signpost = value;
    }
    pub fn is_signpost(&self) -> bool { self.is_signpost }
    pub fn description(&self) -> String {
        format!("<XCTCPUMetric: sample_count={}>", self.sample_count)
    }
}

/// A `XCTContext`: activity count and attachment count held real as set. No test activity is run.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTContext {
    activity_count: usize,
    attachment_count: usize,
}

impl XCTContext {
    pub fn new() -> Self { Self::default() }
    pub fn set_activity_count(&mut self, value: usize) {
        self.activity_count = value;
    }
    pub fn activity_count(&self) -> usize { self.activity_count }
    pub fn set_attachment_count(&mut self, value: usize) {
        self.attachment_count = value;
    }
    pub fn attachment_count(&self) -> usize { self.attachment_count }
    pub fn description(&self) -> String {
        format!("<XCTContext: activity_count={}>", self.activity_count)
    }
}

/// A `XCTExpectedFailure`: match count and strict flag held real as set. No failure is matched or expected.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTExpectedFailure {
    match_count: usize,
    is_strict: bool,
}

impl XCTExpectedFailure {
    pub fn new() -> Self { Self::default() }
    pub fn set_match_count(&mut self, value: usize) {
        self.match_count = value;
    }
    pub fn match_count(&self) -> usize { self.match_count }
    pub fn set_is_strict(&mut self, value: bool) {
        self.is_strict = value;
    }
    pub fn is_strict(&self) -> bool { self.is_strict }
    pub fn description(&self) -> String {
        format!("<XCTExpectedFailure: match_count={}>", self.match_count)
    }
}

/// A `XCTHitchMetric`: hitch count and hitch ratio held real as set. No hitch is measured.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct XCTHitchMetric {
    hitch_count: usize,
    hitch_ratio: f64,
}

impl XCTHitchMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_hitch_count(&mut self, value: usize) {
        self.hitch_count = value;
    }
    pub fn hitch_count(&self) -> usize { self.hitch_count }
    pub fn set_hitch_ratio(&mut self, value: f64) {
        self.hitch_ratio = value;
    }
    pub fn hitch_ratio(&self) -> f64 { self.hitch_ratio }
    pub fn description(&self) -> String {
        format!("<XCTHitchMetric: hitch_count={}>", self.hitch_count)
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

    #[test]
    fn cpu_metric_and_context_hold_real_values() {
        let mut metric = XCTCPUMetric::new();
        assert_eq!(metric.sample_count(), 0);
        assert_eq!(metric.is_signpost(), false);
        metric.set_sample_count(8);
        assert_eq!(metric.sample_count(), 8);
        metric.set_is_signpost(true);
        assert_eq!(metric.is_signpost(), true);
        assert!(metric.description().contains("XCTCPUMetric"));

        let mut context = XCTContext::new();
        assert_eq!(context.activity_count(), 0);
        assert_eq!(context.attachment_count(), 0);
        context.set_activity_count(3);
        assert_eq!(context.activity_count(), 3);
        context.set_attachment_count(2);
        assert_eq!(context.attachment_count(), 2);
        assert!(context.description().contains("XCTContext"));
    }

    #[test]
    fn expected_failure_and_hitch_metric_hold_real_values() {
        let mut failure = XCTExpectedFailure::new();
        assert_eq!(failure.match_count(), 0);
        assert_eq!(failure.is_strict(), false);
        failure.set_match_count(2);
        assert_eq!(failure.match_count(), 2);
        failure.set_is_strict(true);
        assert_eq!(failure.is_strict(), true);
        assert!(failure.description().contains("XCTExpectedFailure"));

        let mut metric = XCTHitchMetric::new();
        assert_eq!(metric.hitch_count(), 0);
        assert_eq!(metric.hitch_ratio(), 0.0);
        metric.set_hitch_count(5);
        assert_eq!(metric.hitch_count(), 5);
        metric.set_hitch_ratio(0.25);
        assert_eq!(metric.hitch_ratio(), 0.25);
        assert!(metric.description().contains("XCTHitchMetric"));
    }
}
