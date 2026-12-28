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
}
