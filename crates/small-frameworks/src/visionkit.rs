//! VisionKit (gate widening).
//!
//! Values held real as set; no device service is
//! performed or faked.

/// A `VNDocumentCameraScan`: page count and complete flag held real as set. No document is scanned and no page image is faked.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct VNDocumentCameraScan {
    page_count: usize,
    is_complete: bool,
}

impl VNDocumentCameraScan {
    pub fn new() -> Self { Self::default() }
    pub fn set_page_count(&mut self, value: usize) {
        self.page_count = value;
    }
    pub fn page_count(&self) -> usize { self.page_count }
    pub fn set_is_complete(&mut self, value: bool) {
        self.is_complete = value;
    }
    pub fn is_complete(&self) -> bool { self.is_complete }
    pub fn description(&self) -> String {
        format!("<VNDocumentCameraScan: page_count={}>", self.page_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_camera_scan_hold_real_values() {
        let mut scan = VNDocumentCameraScan::new();
        assert_eq!(scan.page_count(), 0);
        assert_eq!(scan.is_complete(), false);
        scan.set_page_count(4);
        assert_eq!(scan.page_count(), 4);
        scan.set_is_complete(true);
        assert_eq!(scan.is_complete(), true);
        assert!(scan.description().contains("VNDocumentCameraScan"));
    }
}
