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
}
