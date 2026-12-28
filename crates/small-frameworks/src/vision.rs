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
}
