//! ARKit classes: values held real as set. No AR session runs,
//! no camera is tracked and no body is detected.

/// An `ARAnchor`: name and identifier held real as set. No AR
/// session runs and nothing is tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARAnchor {
    name: String,
    identifier: String,
}

impl ARAnchor {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: &str) {
        self.name = value.to_string();
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn set_identifier(&mut self, value: &str) {
        self.identifier = value.to_string();
    }
    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn description(&self) -> String {
        format!("<ARAnchor: name={}>", self.name)
    }
}

/// An `ARBody2D`: skeleton joint count and tracked flag held real
/// as set. No body is detected and no skeleton is estimated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARBody2D {
    skeleton_joint_count: usize,
    tracked: bool,
}

impl ARBody2D {
    pub fn new() -> Self { Self::default() }
    pub fn set_skeleton_joint_count(&mut self, value: usize) {
        self.skeleton_joint_count = value;
    }
    pub fn skeleton_joint_count(&self) -> usize {
        self.skeleton_joint_count
    }
    pub fn set_tracked(&mut self, value: bool) {
        self.tracked = value;
    }
    pub fn tracked(&self) -> bool { self.tracked }
    pub fn description(&self) -> String {
        format!("<ARBody2D: skeleton_joint_count={}>",
            self.skeleton_joint_count)
    }
}


/// An `ARCamera`: tracking state and reason held real as set. No
/// camera is tracked and no frame is captured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARCamera {
    tracking_state: i64,
    tracking_state_reason: i64,
}

impl ARCamera {
    pub fn new() -> Self { Self::default() }
    pub fn set_tracking_state(&mut self, value: i64) {
        self.tracking_state = value;
    }
    pub fn tracking_state(&self) -> i64 { self.tracking_state }
    pub fn set_tracking_state_reason(&mut self, value: i64) {
        self.tracking_state_reason = value;
    }
    pub fn tracking_state_reason(&self) -> i64 {
        self.tracking_state_reason
    }
    pub fn description(&self) -> String {
        format!("<ARCamera: tracking_state={}>", self.tracking_state)
    }
}

/// An `ARCollaborationData`: priority held real as set. No
/// collaboration data is sent or received.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARCollaborationData {
    priority: i64,
}

impl ARCollaborationData {
    pub fn new() -> Self { Self::default() }
    pub fn set_priority(&mut self, value: i64) {
        self.priority = value;
    }
    pub fn priority(&self) -> i64 { self.priority }
    pub fn description(&self) -> String {
        format!("<ARCollaborationData: priority={}>", self.priority)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_and_body_hold_real_values() {
        let mut anchor = ARAnchor::new();
        assert_eq!(anchor.name(), "");
        assert_eq!(anchor.identifier(), "");
        anchor.set_name("gate-anchor");
        assert_eq!(anchor.name(), "gate-anchor");
        anchor.set_identifier("11111111-2222-3333-4444-555555555555");
        assert_eq!(anchor.identifier().len(), 36);
        assert!(anchor.description().contains("ARAnchor"));

        let mut body = ARBody2D::new();
        assert_eq!(body.skeleton_joint_count(), 0);
        assert!(!body.tracked());
        body.set_skeleton_joint_count(17);
        assert_eq!(body.skeleton_joint_count(), 17);
        body.set_tracked(true);
        assert!(body.tracked());
        assert!(body.description().contains("ARBody2D"));
    }

    #[test]
    fn camera_and_collaboration_hold_real_values() {
        let mut camera = ARCamera::new();
        assert_eq!(camera.tracking_state(), 0);
        assert_eq!(camera.tracking_state_reason(), 0);
        camera.set_tracking_state(2);
        assert_eq!(camera.tracking_state(), 2);
        camera.set_tracking_state_reason(3);
        assert_eq!(camera.tracking_state_reason(), 3);
        assert!(camera.description().contains("ARCamera"));

        let mut data = ARCollaborationData::new();
        assert_eq!(data.priority(), 0);
        data.set_priority(3);
        assert_eq!(data.priority(), 3);
        assert!(data.description().contains("ARCollaborationData"));
    }
}
