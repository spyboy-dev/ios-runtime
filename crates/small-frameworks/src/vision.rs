//! Vision (gate widening 421).
//!
//! `VNCircle` holds center and diameter real as
//! supplied and answers point containment from that
//! geometry. No image analysis is performed.

/// A `VNCircle`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNCircle {
    center_x: f64,
    center_y: f64,
    diameter: f64,
}

impl VNCircle {
    pub fn new() -> Self { Self::default() }

    pub fn with_center_diameter(
        center_x: f64, center_y: f64, diameter: f64,
    ) -> Self {
        Self { center_x, center_y, diameter }
    }

    pub fn center_x(&self) -> f64 { self.center_x }
    pub fn center_y(&self) -> f64 { self.center_y }
    pub fn diameter(&self) -> f64 { self.diameter }

    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        let dx = x - self.center_x;
        let dy = y - self.center_y;
        let radius = self.diameter / 2.0;
        dx * dx + dy * dy <= radius * radius
    }

    pub fn description(&self) -> String {
        format!(
            "<VNCircle: center=({}, {}) diameter={}>",
            self.center_x, self.center_y, self.diameter
        )
    }
}


/// A `VNContour`: point count, child count and aspect
/// ratio held real as set. No contour is detected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNContour {
    point_count: usize,
    child_contour_count: usize,
    aspect_ratio: f64,
}

impl VNContour {
    pub fn new() -> Self { Self::default() }
    pub fn set_point_count(&mut self, count: usize) {
        self.point_count = count;
    }
    pub fn point_count(&self) -> usize { self.point_count }
    pub fn set_child_contour_count(&mut self, count: usize) {
        self.child_contour_count = count;
    }
    pub fn child_contour_count(&self) -> usize {
        self.child_contour_count
    }
    pub fn set_aspect_ratio(&mut self, ratio: f64) {
        self.aspect_ratio = ratio;
    }
    pub fn aspect_ratio(&self) -> f64 { self.aspect_ratio }
    pub fn description(&self) -> String {
        format!(
            "<VNContour: points={} children={}>",
            self.point_count, self.child_contour_count
        )
    }
}

/// A `VNCoreMLModel`: input feature name held real as
/// set and feature-provider presence; no model is
/// loaded or run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VNCoreMLModel {
    input_image_feature_name: String,
    has_feature_provider: bool,
}

impl VNCoreMLModel {
    pub fn new() -> Self { Self::default() }
    pub fn set_input_image_feature_name(&mut self, name: &str) {
        self.input_image_feature_name = name.to_string();
    }
    pub fn input_image_feature_name(&self) -> &str {
        &self.input_image_feature_name
    }
    pub fn set_has_feature_provider(&mut self, has: bool) {
        self.has_feature_provider = has;
    }
    pub fn has_feature_provider(&self) -> bool {
        self.has_feature_provider
    }
    pub fn description(&self) -> String {
        format!(
            "<VNCoreMLModel: input={}>",
            self.input_image_feature_name
        )
    }
}


/// A `VNFaceLandmarkRegion`: point count held real as
/// set; no face landmark is detected.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VNFaceLandmarkRegion {
    point_count: usize,
}

impl VNFaceLandmarkRegion {
    pub fn new() -> Self { Self::default() }
    pub fn set_point_count(&mut self, count: usize) {
        self.point_count = count;
    }
    pub fn point_count(&self) -> usize { self.point_count }
    pub fn description(&self) -> String {
        format!(
            "<VNFaceLandmarkRegion: points={}>",
            self.point_count
        )
    }
}

/// A `VNFaceLandmarks`: confidence held real as set;
/// no face is detected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNFaceLandmarks {
    confidence: f64,
}

impl VNFaceLandmarks {
    pub fn new() -> Self { Self::default() }
    pub fn set_confidence(&mut self, confidence: f64) {
        self.confidence = confidence;
    }
    pub fn confidence(&self) -> f64 { self.confidence }
    pub fn description(&self) -> String {
        format!(
            "<VNFaceLandmarks: confidence={}>",
            self.confidence
        )
    }
}


/// A `VNGeometryUtils`: width and height held real as
/// set; area and perimeter computed from them. No
/// contour geometry is analysed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNGeometryUtils {
    width: f64,
    height: f64,
}

impl VNGeometryUtils {
    pub fn new() -> Self { Self::default() }
    pub fn set_width(&mut self, width: f64) {
        self.width = width;
    }
    pub fn width(&self) -> f64 { self.width }
    pub fn set_height(&mut self, height: f64) {
        self.height = height;
    }
    pub fn height(&self) -> f64 { self.height }
    pub fn area(&self) -> f64 { self.width * self.height }
    pub fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
    pub fn description(&self) -> String {
        format!(
            "<VNGeometryUtils: area={}>",
            self.area()
        )
    }
}

/// A `VNImageRequestHandler`: orientation and perform
/// count held real as set/called; no image request is
/// performed and no analysis is faked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VNImageRequestHandler {
    orientation: i64,
    perform_count: usize,
}

impl VNImageRequestHandler {
    pub fn new() -> Self { Self::default() }
    pub fn set_orientation(&mut self, orientation: i64) {
        self.orientation = orientation;
    }
    pub fn orientation(&self) -> i64 { self.orientation }
    pub fn perform_count(&self) -> usize {
        self.perform_count
    }
    pub fn perform_requests(&mut self) -> bool {
        self.perform_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!(
            "<VNImageRequestHandler: orientation={}>",
            self.orientation
        )
    }
}


/// A `VNObservation`: confidence and revision held
/// real as set. No observation is produced or faked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNObservation {
    confidence: f64,
    revision: i64,
}

impl VNObservation {
    pub fn new() -> Self { Self::default() }
    pub fn set_confidence(&mut self, confidence: f64) {
        self.confidence = confidence;
    }
    pub fn confidence(&self) -> f64 { self.confidence }
    pub fn set_revision(&mut self, revision: i64) {
        self.revision = revision;
    }
    pub fn revision(&self) -> i64 { self.revision }
    pub fn description(&self) -> String {
        format!(
            "<VNObservation: confidence={}>",
            self.confidence
        )
    }
}

/// A `VNPoint`: x and y held real as set; squared
/// magnitude computed from them. No point is detected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNPoint {
    x: f64,
    y: f64,
}

impl VNPoint {
    pub fn new() -> Self { Self::default() }
    pub fn set_x(&mut self, x: f64) { self.x = x; }
    pub fn x(&self) -> f64 { self.x }
    pub fn set_y(&mut self, y: f64) { self.y = y; }
    pub fn y(&self) -> f64 { self.y }
    pub fn magnitude_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn description(&self) -> String {
        format!("<VNPoint: x={} y={}>", self.x, self.y)
    }
}


/// A `VNRecognizedText`: confidence and candidate
/// count held real as set. No text is recognized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNRecognizedText {
    confidence: f64,
    candidate_count: usize,
}

impl VNRecognizedText {
    pub fn new() -> Self { Self::default() }
    pub fn set_confidence(&mut self, confidence: f64) {
        self.confidence = confidence;
    }
    pub fn confidence(&self) -> f64 { self.confidence }
    pub fn set_candidate_count(&mut self, count: usize) {
        self.candidate_count = count;
    }
    pub fn candidate_count(&self) -> usize {
        self.candidate_count
    }
    pub fn description(&self) -> String {
        format!(
            "<VNRecognizedText: confidence={}>",
            self.confidence
        )
    }
}

/// A `VNRequest`: revision and cancel count held
/// real as set/called. No request is performed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VNRequest {
    revision: i64,
    cancel_count: usize,
}

impl VNRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_revision(&mut self, revision: i64) {
        self.revision = revision;
    }
    pub fn revision(&self) -> i64 { self.revision }
    pub fn cancel_count(&self) -> usize {
        self.cancel_count
    }
    pub fn cancel(&mut self) {
        self.cancel_count += 1;
    }
    pub fn description(&self) -> String {
        format!(
            "<VNRequest: revision={}>",
            self.revision
        )
    }
}


/// A `VNSequenceRequestHandler`: frame index and
/// perform count held real as set/called. No sequence
/// request is performed and no tracking is faked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VNSequenceRequestHandler {
    frame_index: i64,
    perform_count: usize,
}

impl VNSequenceRequestHandler {
    pub fn new() -> Self { Self::default() }
    pub fn set_frame_index(&mut self, index: i64) {
        self.frame_index = index;
    }
    pub fn frame_index(&self) -> i64 { self.frame_index }
    pub fn perform_count(&self) -> usize {
        self.perform_count
    }
    pub fn perform_requests(&mut self) -> bool {
        self.perform_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!(
            "<VNSequenceRequestHandler: frame={}>",
            self.frame_index
        )
    }
}

/// A `VNVector`: x and y held real as set; squared
/// magnitude computed from them. Nothing is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VNVector {
    x: f64,
    y: f64,
}

impl VNVector {
    pub fn new() -> Self { Self::default() }
    pub fn set_x(&mut self, x: f64) { self.x = x; }
    pub fn x(&self) -> f64 { self.x }
    pub fn set_y(&mut self, y: f64) { self.y = y; }
    pub fn y(&self) -> f64 { self.y }
    pub fn magnitude_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn description(&self) -> String {
        format!("<VNVector: x={} y={}>", self.x, self.y)
    }
}

/// A `VNVideoProcessor`: request and analyze counts held real as set/called. No video is analyzed and no result is faked.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct VNVideoProcessor {
    request_count: usize,
    analyze_count: usize,
}

impl VNVideoProcessor {
    pub fn new() -> Self { Self::default() }
    pub fn set_request_count(&mut self, value: usize) {
        self.request_count = value;
    }
    pub fn request_count(&self) -> usize { self.request_count }
    pub fn set_analyze_count(&mut self, value: usize) {
        self.analyze_count = value;
    }
    pub fn analyze_count(&self) -> usize { self.analyze_count }
    pub fn analyze(&mut self) -> bool {
        self.analyze_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!("<VNVideoProcessor: request_count={}>", self.request_count)
    }
}

/// A `VNVideoProcessorCadence`: interval and enabled flag held real as set; frequency computed as its reciprocal. No frames are scheduled.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct VNVideoProcessorCadence {
    interval: f64,
    enabled: bool,
}

impl VNVideoProcessorCadence {
    pub fn new() -> Self { Self::default() }
    pub fn set_interval(&mut self, value: f64) {
        self.interval = value;
    }
    pub fn interval(&self) -> f64 { self.interval }
    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
    }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn frequency(&self) -> f64 {
        if self.interval == 0.0 { 0.0 } else { 1.0 / self.interval }
    }
    pub fn description(&self) -> String {
        format!("<VNVideoProcessorCadence: interval={}>", self.interval)
    }
}

/// A `VNVideoProcessorRequestProcessingOptions`: cadence interval and request limit held real as set. No request is processed.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct VNVideoProcessorRequestProcessingOptions {
    cadence_interval: f64,
    request_limit: usize,
}

impl VNVideoProcessorRequestProcessingOptions {
    pub fn new() -> Self { Self::default() }
    pub fn set_cadence_interval(&mut self, value: f64) {
        self.cadence_interval = value;
    }
    pub fn cadence_interval(&self) -> f64 { self.cadence_interval }
    pub fn set_request_limit(&mut self, value: usize) {
        self.request_limit = value;
    }
    pub fn request_limit(&self) -> usize { self.request_limit }
    pub fn description(&self) -> String {
        format!("<VNVideoProcessorRequestProcessingOptions: cadence_interval={}>", self.cadence_interval)
    }
}

/// A `VNPoint3D`: x, y and z held real as set; squared magnitude computed from them. No point is detected.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct VNPoint3D {
    x: f64,
    y: f64,
    z: f64,
}

impl VNPoint3D {
    pub fn new() -> Self { Self::default() }
    pub fn set_x(&mut self, value: f64) {
        self.x = value;
    }
    pub fn x(&self) -> f64 { self.x }
    pub fn set_y(&mut self, value: f64) {
        self.y = value;
    }
    pub fn y(&self) -> f64 { self.y }
    pub fn set_z(&mut self, value: f64) {
        self.z = value;
    }
    pub fn z(&self) -> f64 { self.z }
    pub fn magnitude_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn description(&self) -> String {
        format!("<VNPoint3D: x={}>", self.x)
    }
}

/// A `VNRecognizedPoint3D`: confidence and identifier length held real as set. No point is recognized.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct VNRecognizedPoint3D {
    confidence: f64,
    identifier_length: usize,
}

impl VNRecognizedPoint3D {
    pub fn new() -> Self { Self::default() }
    pub fn set_confidence(&mut self, value: f64) {
        self.confidence = value;
    }
    pub fn confidence(&self) -> f64 { self.confidence }
    pub fn set_identifier_length(&mut self, value: usize) {
        self.identifier_length = value;
    }
    pub fn identifier_length(&self) -> usize { self.identifier_length }
    pub fn description(&self) -> String {
        format!("<VNRecognizedPoint3D: confidence={}>", self.confidence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_holds_real_values() {
        let fresh = VNCircle::new();
        assert_eq!(fresh.diameter(), 0.0);
        assert!(fresh.contains_point(0.0, 0.0));
        assert!(!fresh.contains_point(1.0, 0.0));

        let circle =
            VNCircle::with_center_diameter(0.5, 0.5, 0.4);
        assert_eq!(circle.center_x(), 0.5);
        assert_eq!(circle.center_y(), 0.5);
        assert_eq!(circle.diameter(), 0.4);
        assert!(circle.contains_point(0.5, 0.5));
        assert!(circle.contains_point(0.69, 0.5));
        assert!(!circle.contains_point(0.9, 0.5));
        assert!(circle.description().contains("VNCircle"));
    }

    #[test]
    fn contour_and_coreml_model_hold_real_values() {
        let mut contour = VNContour::new();
        assert_eq!(contour.point_count(), 0);
        contour.set_point_count(12);
        contour.set_child_contour_count(2);
        contour.set_aspect_ratio(1.5);
        assert_eq!(contour.point_count(), 12);
        assert_eq!(contour.child_contour_count(), 2);
        assert_eq!(contour.aspect_ratio(), 1.5);
        assert!(contour.description().contains("VNContour"));

        let mut model = VNCoreMLModel::new();
        assert_eq!(model.input_image_feature_name(), "");
        assert!(!model.has_feature_provider());
        model.set_input_image_feature_name("image");
        model.set_has_feature_provider(true);
        assert_eq!(model.input_image_feature_name(), "image");
        assert!(model.has_feature_provider());
        assert!(model.description().contains("VNCoreMLModel"));
    }

    #[test]
    fn face_landmark_region_and_landmarks_hold_real_values() {
        let mut region = VNFaceLandmarkRegion::new();
        assert_eq!(region.point_count(), 0);
        region.set_point_count(6);
        assert_eq!(region.point_count(), 6);
        assert!(region
            .description()
            .contains("VNFaceLandmarkRegion"));

        let mut landmarks = VNFaceLandmarks::new();
        assert_eq!(landmarks.confidence(), 0.0);
        landmarks.set_confidence(0.75);
        assert_eq!(landmarks.confidence(), 0.75);
        assert!(landmarks
            .description()
            .contains("VNFaceLandmarks"));
    }

    #[test]
    fn geometry_utils_and_image_request_handler_hold_real_values() {
        let mut utils = VNGeometryUtils::new();
        assert_eq!(utils.area(), 0.0);
        utils.set_width(3.0);
        utils.set_height(4.0);
        assert_eq!(utils.width(), 3.0);
        assert_eq!(utils.height(), 4.0);
        assert_eq!(utils.area(), 12.0);
        assert_eq!(utils.perimeter(), 14.0);
        assert!(utils.description().contains("VNGeometryUtils"));

        let mut handler = VNImageRequestHandler::new();
        assert_eq!(handler.orientation(), 0);
        assert_eq!(handler.perform_count(), 0);
        handler.set_orientation(6);
        assert_eq!(handler.orientation(), 6);
        assert!(!handler.perform_requests());
        assert_eq!(handler.perform_count(), 1);
        assert!(handler
            .description()
            .contains("VNImageRequestHandler"));
    }

    #[test]
    fn observation_and_point_hold_real_values() {
        let mut obs = VNObservation::new();
        assert_eq!(obs.confidence(), 0.0);
        assert_eq!(obs.revision(), 0);
        obs.set_confidence(0.75);
        obs.set_revision(2);
        assert_eq!(obs.confidence(), 0.75);
        assert_eq!(obs.revision(), 2);
        assert!(obs.description().contains("VNObservation"));

        let mut point = VNPoint::new();
        assert_eq!(point.magnitude_squared(), 0.0);
        point.set_x(3.0);
        point.set_y(4.0);
        assert_eq!(point.x(), 3.0);
        assert_eq!(point.y(), 4.0);
        assert_eq!(point.magnitude_squared(), 25.0);
        assert!(point.description().contains("VNPoint"));
    }

    #[test]
    fn recognized_text_and_request_hold_real_values() {
        let mut text = VNRecognizedText::new();
        assert_eq!(text.confidence(), 0.0);
        assert_eq!(text.candidate_count(), 0);
        text.set_confidence(0.5);
        text.set_candidate_count(3);
        assert_eq!(text.confidence(), 0.5);
        assert_eq!(text.candidate_count(), 3);
        assert!(text
            .description()
            .contains("VNRecognizedText"));

        let mut request = VNRequest::new();
        assert_eq!(request.revision(), 0);
        assert_eq!(request.cancel_count(), 0);
        request.set_revision(1);
        assert_eq!(request.revision(), 1);
        request.cancel();
        assert_eq!(request.cancel_count(), 1);
        assert!(request.description().contains("VNRequest"));
    }

    #[test]
    fn sequence_handler_and_vector_hold_real_values() {
        let mut handler = VNSequenceRequestHandler::new();
        assert_eq!(handler.frame_index(), 0);
        assert_eq!(handler.perform_count(), 0);
        handler.set_frame_index(7);
        assert_eq!(handler.frame_index(), 7);
        assert!(!handler.perform_requests());
        assert_eq!(handler.perform_count(), 1);
        assert!(handler
            .description()
            .contains("VNSequenceRequestHandler"));

        let mut vector = VNVector::new();
        assert_eq!(vector.magnitude_squared(), 0.0);
        vector.set_x(6.0);
        vector.set_y(8.0);
        assert_eq!(vector.x(), 6.0);
        assert_eq!(vector.y(), 8.0);
        assert_eq!(vector.magnitude_squared(), 100.0);
        assert!(vector.description().contains("VNVector"));
    }

    #[test]
    fn video_processor_and_cadence_hold_real_values() {
        let mut processor = VNVideoProcessor::new();
        assert_eq!(processor.request_count(), 0);
        assert_eq!(processor.analyze_count(), 0);
        processor.set_request_count(3);
        assert_eq!(processor.request_count(), 3);
        assert!(!processor.analyze());
        assert_eq!(processor.analyze_count(), 1);
        assert!(processor.description().contains("VNVideoProcessor"));

        let mut cadence = VNVideoProcessorCadence::new();
        assert_eq!(cadence.interval(), 0.0);
        assert_eq!(cadence.enabled(), false);
        cadence.set_interval(0.5);
        assert_eq!(cadence.interval(), 0.5);
        cadence.set_enabled(true);
        assert_eq!(cadence.enabled(), true);
        assert_eq!(cadence.frequency(), 2.0);
        assert!(cadence.description().contains("VNVideoProcessorCadence"));
    }

    #[test]
    fn request_processing_options_hold_real_values() {
        let mut options = VNVideoProcessorRequestProcessingOptions::new();
        assert_eq!(options.cadence_interval(), 0.0);
        assert_eq!(options.request_limit(), 0);
        options.set_cadence_interval(0.25);
        assert_eq!(options.cadence_interval(), 0.25);
        options.set_request_limit(10);
        assert_eq!(options.request_limit(), 10);
        assert!(options.description().contains("VNVideoProcessorRequestProcessingOptions"));
    }

    #[test]
    fn point3d_and_recognized_point3d_hold_real_values() {
        let mut point = VNPoint3D::new();
        assert_eq!(point.x(), 0.0);
        assert_eq!(point.y(), 0.0);
        assert_eq!(point.z(), 0.0);
        point.set_x(1.0);
        assert_eq!(point.x(), 1.0);
        point.set_y(2.0);
        assert_eq!(point.y(), 2.0);
        point.set_z(2.0);
        assert_eq!(point.z(), 2.0);
        assert_eq!(point.magnitude_squared(), 9.0);
        assert!(point.description().contains("VNPoint3D"));

        let mut recognized = VNRecognizedPoint3D::new();
        assert_eq!(recognized.confidence(), 0.0);
        assert_eq!(recognized.identifier_length(), 0);
        recognized.set_confidence(0.5);
        assert_eq!(recognized.confidence(), 0.5);
        recognized.set_identifier_length(8);
        assert_eq!(recognized.identifier_length(), 8);
        assert!(recognized.description().contains("VNRecognizedPoint3D"));
    }
}
