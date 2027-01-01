//! Accessibility: `AXBrailleMap` and `AXBrailleTable`.
//!
//! Handles are held real as set. No braille map is
//! presented, no braille table is loaded and no braille
//! hardware or session is activated.

/// `AXBrailleMap`: dimensions handle and image handle held real as set. No braille map is presented and no braille hardware is activated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXBrailleMap {
    dimensions: u64,
    image: u64,
}

impl AXBrailleMap {
    pub fn new() -> Self { Self::default() }
    pub fn set_dimensions(&mut self, value: u64) { self.dimensions = value; }
    pub fn dimensions(&self) -> u64 { self.dimensions }
    pub fn set_image(&mut self, value: u64) { self.image = value; }
    pub fn image(&self) -> u64 { self.image }
    pub fn description(&self) -> String {
        format!("<AXBrailleMap: dimensions={} image={}>", self.dimensions, self.image)
    }
}

/// `AXBrailleTable`: name handle and language handle held real as set. No braille table is loaded and no translation is performed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXBrailleTable {
    name: u64,
    language: u64,
}

impl AXBrailleTable {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_language(&mut self, value: u64) { self.language = value; }
    pub fn language(&self) -> u64 { self.language }
    pub fn description(&self) -> String {
        format!("<AXBrailleTable: name={} language={}>", self.name, self.language)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braille_map_and_braille_table_hold_real_values() {
        let mut subject = AXBrailleMap::new();
        assert_eq!(subject.dimensions(), 0);
        assert_eq!(subject.image(), 0);
        subject.set_dimensions(11);
        subject.set_image(22);
        assert_eq!(subject.dimensions(), 11);
        assert_eq!(subject.image(), 22);
        subject.set_dimensions(0);
        subject.set_image(0);
        assert_eq!(subject.dimensions(), 0);
        assert_eq!(subject.image(), 0);
        assert!(subject.description().contains("AXBrailleMap"));
        let mut other = AXBrailleTable::new();
        assert_eq!(other.name(), 0);
        assert_eq!(other.language(), 0);
        other.set_name(33);
        other.set_language(44);
        assert_eq!(other.name(), 33);
        assert_eq!(other.language(), 44);
        other.set_name(0);
        other.set_language(0);
        assert_eq!(other.name(), 0);
        assert_eq!(other.language(), 0);
        assert!(other.description().contains("AXBrailleTable"));
    }
}
