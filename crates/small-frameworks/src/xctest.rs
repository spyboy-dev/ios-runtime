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

/// A `XCTIssueReference`: reference count and compact flag held real as set. No issue is recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTIssueReference {
    reference_count: usize,
    is_compact: bool,
}

impl XCTIssueReference {
    pub fn new() -> Self { Self::default() }
    pub fn set_reference_count(&mut self, value: usize) {
        self.reference_count = value;
    }
    pub fn reference_count(&self) -> usize { self.reference_count }
    pub fn set_is_compact(&mut self, value: bool) {
        self.is_compact = value;
    }
    pub fn is_compact(&self) -> bool { self.is_compact }
    pub fn description(&self) -> String {
        format!("<XCTIssueReference: reference_count={}>", self.reference_count)
    }
}

/// A `XCTMeasureOptions`: iteration count and measure count held real as set. No measurement is run.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTMeasureOptions {
    iteration_count: i64,
    measure_count: usize,
}

impl XCTMeasureOptions {
    pub fn new() -> Self { Self::default() }
    pub fn set_iteration_count(&mut self, value: i64) {
        self.iteration_count = value;
    }
    pub fn iteration_count(&self) -> i64 { self.iteration_count }
    pub fn set_measure_count(&mut self, value: usize) {
        self.measure_count = value;
    }
    pub fn measure_count(&self) -> usize { self.measure_count }
    pub fn description(&self) -> String {
        format!("<XCTMeasureOptions: iteration_count={}>", self.iteration_count)
    }
}

/// A `XCTMemoryMetric`: sample count and peak bytes held real as set. No memory is sampled or measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTMemoryMetric {
    sample_count: usize,
    peak_bytes: i64,
}

impl XCTMemoryMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_sample_count(&mut self, value: usize) {
        self.sample_count = value;
    }
    pub fn sample_count(&self) -> usize { self.sample_count }
    pub fn set_peak_bytes(&mut self, value: i64) {
        self.peak_bytes = value;
    }
    pub fn peak_bytes(&self) -> i64 { self.peak_bytes }
    pub fn description(&self) -> String {
        format!("<XCTMemoryMetric: sample_count={}>", self.sample_count)
    }
}

/// A `XCTOSSignpostMetric`: signpost count and subsystem count held real as set. No signpost is emitted or measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTOSSignpostMetric {
    signpost_count: usize,
    subsystem_count: usize,
}

impl XCTOSSignpostMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_signpost_count(&mut self, value: usize) {
        self.signpost_count = value;
    }
    pub fn signpost_count(&self) -> usize { self.signpost_count }
    pub fn set_subsystem_count(&mut self, value: usize) {
        self.subsystem_count = value;
    }
    pub fn subsystem_count(&self) -> usize { self.subsystem_count }
    pub fn description(&self) -> String {
        format!("<XCTOSSignpostMetric: signpost_count={}>", self.signpost_count)
    }
}

/// A `XCTPerformanceMeasurement`: measurement count and average held real as set. No performance is measured.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct XCTPerformanceMeasurement {
    measurement_count: usize,
    average: f64,
}

impl XCTPerformanceMeasurement {
    pub fn new() -> Self { Self::default() }
    pub fn set_measurement_count(&mut self, value: usize) {
        self.measurement_count = value;
    }
    pub fn measurement_count(&self) -> usize { self.measurement_count }
    pub fn set_average(&mut self, value: f64) {
        self.average = value;
    }
    pub fn average(&self) -> f64 { self.average }
    pub fn description(&self) -> String {
        format!("<XCTPerformanceMeasurement: measurement_count={}>", self.measurement_count)
    }
}

/// A `XCTPerformanceMeasurementTimestamp`: sequence and seconds held real as set. No timestamp is captured.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct XCTPerformanceMeasurementTimestamp {
    sequence: i64,
    seconds: f64,
}

impl XCTPerformanceMeasurementTimestamp {
    pub fn new() -> Self { Self::default() }
    pub fn set_sequence(&mut self, value: i64) {
        self.sequence = value;
    }
    pub fn sequence(&self) -> i64 { self.sequence }
    pub fn set_seconds(&mut self, value: f64) {
        self.seconds = value;
    }
    pub fn seconds(&self) -> f64 { self.seconds }
    pub fn description(&self) -> String {
        format!("<XCTPerformanceMeasurementTimestamp: sequence={}>", self.sequence)
    }
}

/// A `XCTSourceCodeContext`: call stack count and location count held real as set. No call stack is captured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTSourceCodeContext {
    call_stack_count: usize,
    location_count: usize,
}

impl XCTSourceCodeContext {
    pub fn new() -> Self { Self::default() }
    pub fn set_call_stack_count(&mut self, value: usize) {
        self.call_stack_count = value;
    }
    pub fn call_stack_count(&self) -> usize { self.call_stack_count }
    pub fn set_location_count(&mut self, value: usize) {
        self.location_count = value;
    }
    pub fn location_count(&self) -> usize { self.location_count }
    pub fn description(&self) -> String {
        format!("<XCTSourceCodeContext: call_stack_count={}>", self.call_stack_count)
    }
}

/// A `XCTSourceCodeFrame`: frame index and symbol count held real as set. No frame is captured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTSourceCodeFrame {
    frame_index: i64,
    symbol_count: usize,
}

impl XCTSourceCodeFrame {
    pub fn new() -> Self { Self::default() }
    pub fn set_frame_index(&mut self, value: i64) {
        self.frame_index = value;
    }
    pub fn frame_index(&self) -> i64 { self.frame_index }
    pub fn set_symbol_count(&mut self, value: usize) {
        self.symbol_count = value;
    }
    pub fn symbol_count(&self) -> usize { self.symbol_count }
    pub fn description(&self) -> String {
        format!("<XCTSourceCodeFrame: frame_index={}>", self.frame_index)
    }
}

/// A `XCTSourceCodeLocation`: line number and file count held real as set. No source location is captured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTSourceCodeLocation {
    line_number: i64,
    file_count: usize,
}

impl XCTSourceCodeLocation {
    pub fn new() -> Self { Self::default() }
    pub fn set_line_number(&mut self, value: i64) {
        self.line_number = value;
    }
    pub fn line_number(&self) -> i64 { self.line_number }
    pub fn set_file_count(&mut self, value: usize) {
        self.file_count = value;
    }
    pub fn file_count(&self) -> usize { self.file_count }
    pub fn description(&self) -> String {
        format!("<XCTSourceCodeLocation: line_number={}>", self.line_number)
    }
}

/// A `XCTSourceCodeSymbolInfo`: symbol count and image count held real as set. No symbol is resolved.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTSourceCodeSymbolInfo {
    symbol_count: usize,
    image_count: usize,
}

impl XCTSourceCodeSymbolInfo {
    pub fn new() -> Self { Self::default() }
    pub fn set_symbol_count(&mut self, value: usize) {
        self.symbol_count = value;
    }
    pub fn symbol_count(&self) -> usize { self.symbol_count }
    pub fn set_image_count(&mut self, value: usize) {
        self.image_count = value;
    }
    pub fn image_count(&self) -> usize { self.image_count }
    pub fn description(&self) -> String {
        format!("<XCTSourceCodeSymbolInfo: symbol_count={}>", self.symbol_count)
    }
}

/// A `XCTWaiter`: fulfilled count and timeout seconds held real as set. No expectation is waited on.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTWaiter {
    fulfilled_count: usize,
    timeout_seconds: i64,
}

impl XCTWaiter {
    pub fn new() -> Self { Self::default() }
    pub fn set_fulfilled_count(&mut self, value: usize) {
        self.fulfilled_count = value;
    }
    pub fn fulfilled_count(&self) -> usize { self.fulfilled_count }
    pub fn set_timeout_seconds(&mut self, value: i64) {
        self.timeout_seconds = value;
    }
    pub fn timeout_seconds(&self) -> i64 { self.timeout_seconds }
    pub fn description(&self) -> String {
        format!("<XCTWaiter: fulfilled_count={}>", self.fulfilled_count)
    }
}

/// A `XCTest`: test case count and run count held real as set. No test is run.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTest {
    test_case_count: usize,
    run_count: usize,
}

impl XCTest {
    pub fn new() -> Self { Self::default() }
    pub fn set_test_case_count(&mut self, value: usize) {
        self.test_case_count = value;
    }
    pub fn test_case_count(&self) -> usize { self.test_case_count }
    pub fn set_run_count(&mut self, value: usize) {
        self.run_count = value;
    }
    pub fn run_count(&self) -> usize { self.run_count }
    pub fn description(&self) -> String {
        format!("<XCTest: test_case_count={}>", self.test_case_count)
    }
}

/// A `XCTestExpectation`: expected fulfillment count (default 1) and inverted flag held real as set. No expectation is fulfilled or waited on.
#[derive(Debug, Clone, PartialEq, Eq, )]
pub struct XCTestExpectation {
    expected_fulfillment_count: usize,
    inverted: bool,
}

impl Default for XCTestExpectation {
    fn default() -> Self { Self { expected_fulfillment_count: 1, inverted: false } }
}

impl XCTestExpectation {
    pub fn new() -> Self { Self::default() }
    pub fn set_expected_fulfillment_count(&mut self, value: usize) {
        self.expected_fulfillment_count = value;
    }
    pub fn expected_fulfillment_count(&self) -> usize { self.expected_fulfillment_count }
    pub fn set_inverted(&mut self, value: bool) {
        self.inverted = value;
    }
    pub fn is_inverted(&self) -> bool { self.inverted }
    pub fn description(&self) -> String {
        format!("<XCTestExpectation: expected_fulfillment_count={}>", self.expected_fulfillment_count)
    }
}

/// A `XCTestObservationCenter`: observer count and shared count held real as set. No observer is notified.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTestObservationCenter {
    observer_count: usize,
    shared_count: usize,
}

impl XCTestObservationCenter {
    pub fn new() -> Self { Self::default() }
    pub fn set_observer_count(&mut self, value: usize) {
        self.observer_count = value;
    }
    pub fn observer_count(&self) -> usize { self.observer_count }
    pub fn set_shared_count(&mut self, value: usize) {
        self.shared_count = value;
    }
    pub fn shared_count(&self) -> usize { self.shared_count }
    pub fn description(&self) -> String {
        format!("<XCTestObservationCenter: observer_count={}>", self.observer_count)
    }
}

/// A `XCTestObserver`: observing flag and event count held real as set. No test is observed or notified.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTestObserver {
    observing: bool,
    event_count: usize,
}

impl XCTestObserver {
    pub fn new() -> Self { Self::default() }
    pub fn set_observing(&mut self, value: bool) {
        self.observing = value;
    }
    pub fn is_observing(&self) -> bool { self.observing }
    pub fn set_event_count(&mut self, value: usize) {
        self.event_count = value;
    }
    pub fn event_count(&self) -> usize { self.event_count }
    pub fn description(&self) -> String {
        format!("<XCTestObserver: event_count={}>", self.event_count)
    }
}

/// A `XCTestProbe`: testing flag and probe count held real as set. No test bundle is probed; the testing flag is held as set, not detected.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTestProbe {
    testing: bool,
    probe_count: usize,
}

impl XCTestProbe {
    pub fn new() -> Self { Self::default() }
    pub fn set_testing(&mut self, value: bool) {
        self.testing = value;
    }
    pub fn is_testing(&self) -> bool { self.testing }
    pub fn set_probe_count(&mut self, value: usize) {
        self.probe_count = value;
    }
    pub fn probe_count(&self) -> usize { self.probe_count }
    pub fn description(&self) -> String {
        format!("<XCTestProbe: probe_count={}>", self.probe_count)
    }
}

/// A `XCTStorageMetric`: sample count and peak bytes held real as set. No storage is measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTStorageMetric {
    sample_count: usize,
    peak_bytes: i64,
}

impl XCTStorageMetric {
    pub fn new() -> Self { Self::default() }
    pub fn set_sample_count(&mut self, value: usize) {
        self.sample_count = value;
    }
    pub fn sample_count(&self) -> usize { self.sample_count }
    pub fn set_peak_bytes(&mut self, value: i64) {
        self.peak_bytes = value;
    }
    pub fn peak_bytes(&self) -> i64 { self.peak_bytes }
    pub fn description(&self) -> String {
        format!("<XCTStorageMetric: sample_count={}>", self.sample_count)
    }
}

/// A `XCTestRun`: execution count and failure count held real as set. No test is run or recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct XCTestRun {
    execution_count: usize,
    failure_count: usize,
}

impl XCTestRun {
    pub fn new() -> Self { Self::default() }
    pub fn set_execution_count(&mut self, value: usize) {
        self.execution_count = value;
    }
    pub fn execution_count(&self) -> usize { self.execution_count }
    pub fn set_failure_count(&mut self, value: usize) {
        self.failure_count = value;
    }
    pub fn failure_count(&self) -> usize { self.failure_count }
    pub fn description(&self) -> String {
        format!("<XCTestRun: execution_count={}>", self.execution_count)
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

    #[test]
    fn issue_reference_and_measure_options_hold_real_values() {
        let mut reference = XCTIssueReference::new();
        assert_eq!(reference.reference_count(), 0);
        assert_eq!(reference.is_compact(), false);
        reference.set_reference_count(4);
        assert_eq!(reference.reference_count(), 4);
        reference.set_is_compact(true);
        assert_eq!(reference.is_compact(), true);
        assert!(reference.description().contains("XCTIssueReference"));

        let mut options = XCTMeasureOptions::new();
        assert_eq!(options.iteration_count(), 0);
        assert_eq!(options.measure_count(), 0);
        options.set_iteration_count(10);
        assert_eq!(options.iteration_count(), 10);
        options.set_measure_count(3);
        assert_eq!(options.measure_count(), 3);
        assert!(options.description().contains("XCTMeasureOptions"));
    }

    #[test]
    fn memory_metric_and_signpost_metric_hold_real_values() {
        let mut metric = XCTMemoryMetric::new();
        assert_eq!(metric.sample_count(), 0);
        assert_eq!(metric.peak_bytes(), 0);
        metric.set_sample_count(6);
        assert_eq!(metric.sample_count(), 6);
        metric.set_peak_bytes(1048576);
        assert_eq!(metric.peak_bytes(), 1048576);
        assert!(metric.description().contains("XCTMemoryMetric"));

        let mut signpost = XCTOSSignpostMetric::new();
        assert_eq!(signpost.signpost_count(), 0);
        assert_eq!(signpost.subsystem_count(), 0);
        signpost.set_signpost_count(7);
        assert_eq!(signpost.signpost_count(), 7);
        signpost.set_subsystem_count(2);
        assert_eq!(signpost.subsystem_count(), 2);
        assert!(signpost.description().contains("XCTOSSignpostMetric"));
    }

    #[test]
    fn performance_measurement_and_timestamp_hold_real_values() {
        let mut measurement = XCTPerformanceMeasurement::new();
        assert_eq!(measurement.measurement_count(), 0);
        assert_eq!(measurement.average(), 0.0);
        measurement.set_measurement_count(9);
        assert_eq!(measurement.measurement_count(), 9);
        measurement.set_average(1.5);
        assert_eq!(measurement.average(), 1.5);
        assert!(measurement.description().contains("XCTPerformanceMeasurement"));

        let mut timestamp = XCTPerformanceMeasurementTimestamp::new();
        assert_eq!(timestamp.sequence(), 0);
        assert_eq!(timestamp.seconds(), 0.0);
        timestamp.set_sequence(3);
        assert_eq!(timestamp.sequence(), 3);
        timestamp.set_seconds(2.5);
        assert_eq!(timestamp.seconds(), 2.5);
        assert!(timestamp.description().contains("XCTPerformanceMeasurementTimestamp"));
    }

    #[test]
    fn source_code_context_and_frame_hold_real_values() {
        let mut context = XCTSourceCodeContext::new();
        assert_eq!(context.call_stack_count(), 0);
        assert_eq!(context.location_count(), 0);
        context.set_call_stack_count(12);
        assert_eq!(context.call_stack_count(), 12);
        context.set_location_count(1);
        assert_eq!(context.location_count(), 1);
        assert!(context.description().contains("XCTSourceCodeContext"));

        let mut frame = XCTSourceCodeFrame::new();
        assert_eq!(frame.frame_index(), 0);
        assert_eq!(frame.symbol_count(), 0);
        frame.set_frame_index(2);
        assert_eq!(frame.frame_index(), 2);
        frame.set_symbol_count(1);
        assert_eq!(frame.symbol_count(), 1);
        assert!(frame.description().contains("XCTSourceCodeFrame"));
    }

    #[test]
    fn source_code_location_and_symbol_info_hold_real_values() {
        let mut location = XCTSourceCodeLocation::new();
        assert_eq!(location.line_number(), 0);
        assert_eq!(location.file_count(), 0);
        location.set_line_number(42);
        assert_eq!(location.line_number(), 42);
        location.set_file_count(1);
        assert_eq!(location.file_count(), 1);
        assert!(location.description().contains("XCTSourceCodeLocation"));

        let mut symbol = XCTSourceCodeSymbolInfo::new();
        assert_eq!(symbol.symbol_count(), 0);
        assert_eq!(symbol.image_count(), 0);
        symbol.set_symbol_count(3);
        assert_eq!(symbol.symbol_count(), 3);
        symbol.set_image_count(1);
        assert_eq!(symbol.image_count(), 1);
        assert!(symbol.description().contains("XCTSourceCodeSymbolInfo"));
    }

    #[test]
    fn waiter_and_test_hold_real_values() {
        let mut waiter = XCTWaiter::new();
        assert_eq!(waiter.fulfilled_count(), 0);
        assert_eq!(waiter.timeout_seconds(), 0);
        waiter.set_fulfilled_count(2);
        assert_eq!(waiter.fulfilled_count(), 2);
        waiter.set_timeout_seconds(5);
        assert_eq!(waiter.timeout_seconds(), 5);
        assert!(waiter.description().contains("XCTWaiter"));

        let mut test = XCTest::new();
        assert_eq!(test.test_case_count(), 0);
        assert_eq!(test.run_count(), 0);
        test.set_test_case_count(7);
        assert_eq!(test.test_case_count(), 7);
        test.set_run_count(1);
        assert_eq!(test.run_count(), 1);
        assert!(test.description().contains("XCTest"));
    }

    #[test]
    fn expectation_and_observation_center_hold_real_values() {
        let mut expectation = XCTestExpectation::new();
        assert_eq!(expectation.expected_fulfillment_count(), 1);
        assert!(!expectation.is_inverted());
        expectation.set_expected_fulfillment_count(3);
        assert_eq!(expectation.expected_fulfillment_count(), 3);
        expectation.set_inverted(true);
        assert!(expectation.is_inverted());
        assert!(expectation.description().contains("XCTestExpectation"));

        let mut center = XCTestObservationCenter::new();
        assert_eq!(center.observer_count(), 0);
        assert_eq!(center.shared_count(), 0);
        center.set_observer_count(2);
        assert_eq!(center.observer_count(), 2);
        center.set_shared_count(1);
        assert_eq!(center.shared_count(), 1);
        assert!(center.description().contains("XCTestObservationCenter"));
    }

    #[test]
    fn observer_and_probe_hold_real_values() {
        let mut observer = XCTestObserver::new();
        assert!(!observer.is_observing());
        assert_eq!(observer.event_count(), 0);
        observer.set_observing(true);
        assert!(observer.is_observing());
        observer.set_event_count(4);
        assert_eq!(observer.event_count(), 4);
        assert!(observer.description().contains("XCTestObserver"));

        let mut probe = XCTestProbe::new();
        assert!(!probe.is_testing());
        assert_eq!(probe.probe_count(), 0);
        probe.set_testing(true);
        assert!(probe.is_testing());
        probe.set_probe_count(2);
        assert_eq!(probe.probe_count(), 2);
        assert!(probe.description().contains("XCTestProbe"));
    }

    #[test]
    fn storage_metric_and_run_hold_real_values() {
        let mut metric = XCTStorageMetric::new();
        assert_eq!(metric.sample_count(), 0);
        assert_eq!(metric.peak_bytes(), 0);
        metric.set_sample_count(3);
        assert_eq!(metric.sample_count(), 3);
        metric.set_peak_bytes(4096);
        assert_eq!(metric.peak_bytes(), 4096);
        assert!(metric.description().contains("XCTStorageMetric"));

        let mut run = XCTestRun::new();
        assert_eq!(run.execution_count(), 0);
        assert_eq!(run.failure_count(), 0);
        run.set_execution_count(5);
        assert_eq!(run.execution_count(), 5);
        run.set_failure_count(1);
        assert_eq!(run.failure_count(), 1);
        assert!(run.description().contains("XCTestRun"));
    }
}
