//! Accessibility: `AXBrailleMap`, `AXBrailleTable`,
//! `AXBrailleTranslationResult`, `AXBrailleTranslator`,
//! `AXCategoricalDataAxisDescriptor` and `AXChartDescriptor`.
//!
//! Handles are held real as set. No braille map is
//! presented, no braille table is loaded, no translation
//! service runs, no chart is described to VoiceOver and no
//! braille hardware or session is activated.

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

/// `AXBrailleTranslationResult`: translatedText handle and originalText handle held real as set. No translation is performed and no braille hardware is activated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXBrailleTranslationResult {
    translated_text: u64,
    original_text: u64,
}

impl AXBrailleTranslationResult {
    pub fn new() -> Self { Self::default() }
    pub fn set_translated_text(&mut self, value: u64) { self.translated_text = value; }
    pub fn translated_text(&self) -> u64 { self.translated_text }
    pub fn set_original_text(&mut self, value: u64) { self.original_text = value; }
    pub fn original_text(&self) -> u64 { self.original_text }
    pub fn description(&self) -> String {
        format!("<AXBrailleTranslationResult: translatedText={} originalText={}>", self.translated_text, self.original_text)
    }
}

/// `AXBrailleTranslator`: table handle and language handle held real as set. No translation service runs and no braille session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXBrailleTranslator {
    table: u64,
    language: u64,
}

impl AXBrailleTranslator {
    pub fn new() -> Self { Self::default() }
    pub fn set_table(&mut self, value: u64) { self.table = value; }
    pub fn table(&self) -> u64 { self.table }
    pub fn set_language(&mut self, value: u64) { self.language = value; }
    pub fn language(&self) -> u64 { self.language }
    pub fn description(&self) -> String {
        format!("<AXBrailleTranslator: table={} language={}>", self.table, self.language)
    }
}

/// `AXCategoricalDataAxisDescriptor`: title handle and categoryOrder handle held real as set. No chart axis is described to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXCategoricalDataAxisDescriptor {
    title: u64,
    category_order: u64,
}

impl AXCategoricalDataAxisDescriptor {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_category_order(&mut self, value: u64) { self.category_order = value; }
    pub fn category_order(&self) -> u64 { self.category_order }
    pub fn description(&self) -> String {
        format!("<AXCategoricalDataAxisDescriptor: title={} categoryOrder={}>", self.title, self.category_order)
    }
}

/// `AXChartDescriptor`: title handle and summary handle held real as set. No chart is described to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXChartDescriptor {
    title: u64,
    summary: u64,
}

impl AXChartDescriptor {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_summary(&mut self, value: u64) { self.summary = value; }
    pub fn summary(&self) -> u64 { self.summary }
    pub fn description(&self) -> String {
        format!("<AXChartDescriptor: title={} summary={}>", self.title, self.summary)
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
    #[test]
    fn braille_translation_result_and_braille_translator_hold_real_values() {
        let mut subject = AXBrailleTranslationResult::new();
        assert_eq!(subject.translated_text(), 0);
        assert_eq!(subject.original_text(), 0);
        subject.set_translated_text(11);
        subject.set_original_text(22);
        assert_eq!(subject.translated_text(), 11);
        assert_eq!(subject.original_text(), 22);
        subject.set_translated_text(0);
        subject.set_original_text(0);
        assert_eq!(subject.translated_text(), 0);
        assert_eq!(subject.original_text(), 0);
        assert!(subject.description().contains("AXBrailleTranslationResult"));
        let mut other = AXBrailleTranslator::new();
        assert_eq!(other.table(), 0);
        assert_eq!(other.language(), 0);
        other.set_table(33);
        other.set_language(44);
        assert_eq!(other.table(), 33);
        assert_eq!(other.language(), 44);
        other.set_table(0);
        other.set_language(0);
        assert_eq!(other.table(), 0);
        assert_eq!(other.language(), 0);
        assert!(other.description().contains("AXBrailleTranslator"));
    }

    #[test]
    fn categorical_data_axis_descriptor_and_chart_descriptor_hold_real_values() {
        let mut subject = AXCategoricalDataAxisDescriptor::new();
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.category_order(), 0);
        subject.set_title(11);
        subject.set_category_order(22);
        assert_eq!(subject.title(), 11);
        assert_eq!(subject.category_order(), 22);
        subject.set_title(0);
        subject.set_category_order(0);
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.category_order(), 0);
        assert!(subject.description().contains("AXCategoricalDataAxisDescriptor"));
        let mut other = AXChartDescriptor::new();
        assert_eq!(other.title(), 0);
        assert_eq!(other.summary(), 0);
        other.set_title(33);
        other.set_summary(44);
        assert_eq!(other.title(), 33);
        assert_eq!(other.summary(), 44);
        other.set_title(0);
        other.set_summary(0);
        assert_eq!(other.title(), 0);
        assert_eq!(other.summary(), 0);
        assert!(other.description().contains("AXChartDescriptor"));
    }
}
