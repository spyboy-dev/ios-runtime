//! Accessibility: `AXBrailleMap`, `AXBrailleTable`,
//! `AXBrailleTranslationResult`, `AXBrailleTranslator`,
//! `AXCategoricalDataAxisDescriptor`, `AXChartDescriptor`,
//! `AXCustomContent`, `AXDataPoint`,
//! `AXDataPointValue`, `AXDataSeriesDescriptor`,
//! `AXFeatureOverrideSession`,
//! `AXFeatureOverrideSessionManager`, `AXLiveAudioGraph`,
//! `AXMathExpression`, `AXMathExpressionFenced`,
//! `AXMathExpressionFraction`,
//! `AXMathExpressionIdentifier`
//! and `AXMathExpressionMultiscript`.
//!
//! Handles are held real as set. No braille map is
//! presented, no braille table is loaded, no translation
//! service runs, no chart is described to VoiceOver, no
//! custom content is presented, no data series is
//! described, no feature override session is started,
//! no live audio graph is started, no math expression
//! is spoken, no fenced expression is spoken, no
//! fraction is spoken, no identifier expression is
//! spoken, no multiscript expression is spoken and
//! no braille hardware or
//! session is activated.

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

/// `AXCustomContent`: label handle and value handle held real as set. No custom content is presented to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXCustomContent {
    label: u64,
    value: u64,
}

impl AXCustomContent {
    pub fn new() -> Self { Self::default() }
    pub fn set_label(&mut self, value: u64) { self.label = value; }
    pub fn label(&self) -> u64 { self.label }
    pub fn set_value(&mut self, value: u64) { self.value = value; }
    pub fn value(&self) -> u64 { self.value }
    pub fn description(&self) -> String {
        format!("<AXCustomContent: label={} value={}>", self.label, self.value)
    }
}

/// `AXDataPoint`: label handle and additionalValues handle held real as set. No data point is described to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXDataPoint {
    label: u64,
    additional_values: u64,
}

impl AXDataPoint {
    pub fn new() -> Self { Self::default() }
    pub fn set_label(&mut self, value: u64) { self.label = value; }
    pub fn label(&self) -> u64 { self.label }
    pub fn set_additional_values(&mut self, value: u64) { self.additional_values = value; }
    pub fn additional_values(&self) -> u64 { self.additional_values }
    pub fn description(&self) -> String {
        format!("<AXDataPoint: label={} additionalValues={}>", self.label, self.additional_values)
    }
}

/// `AXDataPointValue`: category handle and number handle held real as set. No data point value is described to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXDataPointValue {
    category: u64,
    number: u64,
}

impl AXDataPointValue {
    pub fn new() -> Self { Self::default() }
    pub fn set_category(&mut self, value: u64) { self.category = value; }
    pub fn category(&self) -> u64 { self.category }
    pub fn set_number(&mut self, value: u64) { self.number = value; }
    pub fn number(&self) -> u64 { self.number }
    pub fn description(&self) -> String {
        format!("<AXDataPointValue: category={} number={}>", self.category, self.number)
    }
}

/// `AXDataSeriesDescriptor`: name handle and dataPoints handle held real as set. No data series is described to VoiceOver and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXDataSeriesDescriptor {
    name: u64,
    data_points: u64,
}

impl AXDataSeriesDescriptor {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_data_points(&mut self, value: u64) { self.data_points = value; }
    pub fn data_points(&self) -> u64 { self.data_points }
    pub fn description(&self) -> String {
        format!("<AXDataSeriesDescriptor: name={} dataPoints={}>", self.name, self.data_points)
    }
}

/// `AXFeatureOverrideSession`: feature handle and options handle held real as set. No feature override session is started and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXFeatureOverrideSession {
    feature: u64,
    options: u64,
}

impl AXFeatureOverrideSession {
    pub fn new() -> Self { Self::default() }
    pub fn set_feature(&mut self, value: u64) { self.feature = value; }
    pub fn feature(&self) -> u64 { self.feature }
    pub fn set_options(&mut self, value: u64) { self.options = value; }
    pub fn options(&self) -> u64 { self.options }
    pub fn description(&self) -> String {
        format!("<AXFeatureOverrideSession: feature={} options={}>", self.feature, self.options)
    }
}

/// `AXFeatureOverrideSessionManager`: sessions handle and delegate handle held real as set. No feature override session is started and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXFeatureOverrideSessionManager {
    sessions: u64,
    delegate: u64,
}

impl AXFeatureOverrideSessionManager {
    pub fn new() -> Self { Self::default() }
    pub fn set_sessions(&mut self, value: u64) { self.sessions = value; }
    pub fn sessions(&self) -> u64 { self.sessions }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn description(&self) -> String {
        format!("<AXFeatureOverrideSessionManager: sessions={} delegate={}>", self.sessions, self.delegate)
    }
}

/// `AXLiveAudioGraph`: configuration handle and delegate handle held real as set. No live audio graph is started and no audio is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXLiveAudioGraph {
    configuration: u64,
    delegate: u64,
}

impl AXLiveAudioGraph {
    pub fn new() -> Self { Self::default() }
    pub fn set_configuration(&mut self, value: u64) { self.configuration = value; }
    pub fn configuration(&self) -> u64 { self.configuration }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn description(&self) -> String {
        format!("<AXLiveAudioGraph: configuration={} delegate={}>", self.configuration, self.delegate)
    }
}

/// `AXMathExpression`: children handle and label handle held real as set. No math expression is spoken and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXMathExpression {
    children: u64,
    label: u64,
}

impl AXMathExpression {
    pub fn new() -> Self { Self::default() }
    pub fn set_children(&mut self, value: u64) { self.children = value; }
    pub fn children(&self) -> u64 { self.children }
    pub fn set_label(&mut self, value: u64) { self.label = value; }
    pub fn label(&self) -> u64 { self.label }
    pub fn description(&self) -> String {
        format!("<AXMathExpression: children={} label={}>", self.children, self.label)
    }
}

/// `AXMathExpressionFenced`: opening handle and closing handle held real as set. No fenced expression is spoken and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXMathExpressionFenced {
    opening: u64,
    closing: u64,
}

impl AXMathExpressionFenced {
    pub fn new() -> Self { Self::default() }
    pub fn set_opening(&mut self, value: u64) { self.opening = value; }
    pub fn opening(&self) -> u64 { self.opening }
    pub fn set_closing(&mut self, value: u64) { self.closing = value; }
    pub fn closing(&self) -> u64 { self.closing }
    pub fn description(&self) -> String {
        format!("<AXMathExpressionFenced: opening={} closing={}>", self.opening, self.closing)
    }
}

/// `AXMathExpressionFraction`: numerator handle and denominator handle held real as set. No fraction is spoken and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXMathExpressionFraction {
    numerator: u64,
    denominator: u64,
}

impl AXMathExpressionFraction {
    pub fn new() -> Self { Self::default() }
    pub fn set_numerator(&mut self, value: u64) { self.numerator = value; }
    pub fn numerator(&self) -> u64 { self.numerator }
    pub fn set_denominator(&mut self, value: u64) { self.denominator = value; }
    pub fn denominator(&self) -> u64 { self.denominator }
    pub fn description(&self) -> String {
        format!("<AXMathExpressionFraction: numerator={} denominator={}>", self.numerator, self.denominator)
    }
}

/// `AXMathExpressionIdentifier`: name handle and kind handle held real as set. No identifier expression is spoken and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXMathExpressionIdentifier {
    name: u64,
    kind: u64,
}

impl AXMathExpressionIdentifier {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_kind(&mut self, value: u64) { self.kind = value; }
    pub fn kind(&self) -> u64 { self.kind }
    pub fn description(&self) -> String {
        format!("<AXMathExpressionIdentifier: name={} kind={}>", self.name, self.kind)
    }
}

/// `AXMathExpressionMultiscript`: base handle and scripts handle held real as set. No multiscript expression is spoken and no accessibility session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AXMathExpressionMultiscript {
    base: u64,
    scripts: u64,
}

impl AXMathExpressionMultiscript {
    pub fn new() -> Self { Self::default() }
    pub fn set_base(&mut self, value: u64) { self.base = value; }
    pub fn base(&self) -> u64 { self.base }
    pub fn set_scripts(&mut self, value: u64) { self.scripts = value; }
    pub fn scripts(&self) -> u64 { self.scripts }
    pub fn description(&self) -> String {
        format!("<AXMathExpressionMultiscript: base={} scripts={}>", self.base, self.scripts)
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

    #[test]
    fn custom_content_and_data_point_hold_real_values() {
        let mut subject = AXCustomContent::new();
        assert_eq!(subject.label(), 0);
        assert_eq!(subject.value(), 0);
        subject.set_label(11);
        subject.set_value(22);
        assert_eq!(subject.label(), 11);
        assert_eq!(subject.value(), 22);
        subject.set_label(0);
        subject.set_value(0);
        assert_eq!(subject.label(), 0);
        assert_eq!(subject.value(), 0);
        assert!(subject.description().contains("AXCustomContent"));
        let mut other = AXDataPoint::new();
        assert_eq!(other.label(), 0);
        assert_eq!(other.additional_values(), 0);
        other.set_label(33);
        other.set_additional_values(44);
        assert_eq!(other.label(), 33);
        assert_eq!(other.additional_values(), 44);
        other.set_label(0);
        other.set_additional_values(0);
        assert_eq!(other.label(), 0);
        assert_eq!(other.additional_values(), 0);
        assert!(other.description().contains("AXDataPoint"));
    }

    #[test]
    fn data_point_value_and_data_series_descriptor_hold_real_values() {
        let mut subject = AXDataPointValue::new();
        assert_eq!(subject.category(), 0);
        assert_eq!(subject.number(), 0);
        subject.set_category(11);
        subject.set_number(22);
        assert_eq!(subject.category(), 11);
        assert_eq!(subject.number(), 22);
        subject.set_category(0);
        subject.set_number(0);
        assert_eq!(subject.category(), 0);
        assert_eq!(subject.number(), 0);
        assert!(subject.description().contains("AXDataPointValue"));
        let mut other = AXDataSeriesDescriptor::new();
        assert_eq!(other.name(), 0);
        assert_eq!(other.data_points(), 0);
        other.set_name(33);
        other.set_data_points(44);
        assert_eq!(other.name(), 33);
        assert_eq!(other.data_points(), 44);
        other.set_name(0);
        other.set_data_points(0);
        assert_eq!(other.name(), 0);
        assert_eq!(other.data_points(), 0);
        assert!(other.description().contains("AXDataSeriesDescriptor"));
    }

    #[test]
    fn feature_override_session_and_feature_override_session_manager_hold_real_values() {
        let mut subject = AXFeatureOverrideSession::new();
        assert_eq!(subject.feature(), 0);
        assert_eq!(subject.options(), 0);
        subject.set_feature(11);
        subject.set_options(22);
        assert_eq!(subject.feature(), 11);
        assert_eq!(subject.options(), 22);
        subject.set_feature(0);
        subject.set_options(0);
        assert_eq!(subject.feature(), 0);
        assert_eq!(subject.options(), 0);
        assert!(subject.description().contains("AXFeatureOverrideSession"));
        let mut other = AXFeatureOverrideSessionManager::new();
        assert_eq!(other.sessions(), 0);
        assert_eq!(other.delegate(), 0);
        other.set_sessions(33);
        other.set_delegate(44);
        assert_eq!(other.sessions(), 33);
        assert_eq!(other.delegate(), 44);
        other.set_sessions(0);
        other.set_delegate(0);
        assert_eq!(other.sessions(), 0);
        assert_eq!(other.delegate(), 0);
        assert!(other.description().contains("AXFeatureOverrideSessionManager"));
    }

    #[test]
    fn live_audio_graph_and_math_expression_hold_real_values() {
        let mut subject = AXLiveAudioGraph::new();
        assert_eq!(subject.configuration(), 0);
        assert_eq!(subject.delegate(), 0);
        subject.set_configuration(11);
        subject.set_delegate(22);
        assert_eq!(subject.configuration(), 11);
        assert_eq!(subject.delegate(), 22);
        subject.set_configuration(0);
        subject.set_delegate(0);
        assert_eq!(subject.configuration(), 0);
        assert_eq!(subject.delegate(), 0);
        assert!(subject.description().contains("AXLiveAudioGraph"));
        let mut other = AXMathExpression::new();
        assert_eq!(other.children(), 0);
        assert_eq!(other.label(), 0);
        other.set_children(33);
        other.set_label(44);
        assert_eq!(other.children(), 33);
        assert_eq!(other.label(), 44);
        other.set_children(0);
        other.set_label(0);
        assert_eq!(other.children(), 0);
        assert_eq!(other.label(), 0);
        assert!(other.description().contains("AXMathExpression"));
    }

    #[test]
    fn math_expression_fenced_and_math_expression_fraction_hold_real_values() {
        let mut subject = AXMathExpressionFenced::new();
        assert_eq!(subject.opening(), 0);
        assert_eq!(subject.closing(), 0);
        subject.set_opening(11);
        subject.set_closing(22);
        assert_eq!(subject.opening(), 11);
        assert_eq!(subject.closing(), 22);
        subject.set_opening(0);
        subject.set_closing(0);
        assert_eq!(subject.opening(), 0);
        assert_eq!(subject.closing(), 0);
        assert!(subject.description().contains("AXMathExpressionFenced"));
        let mut other = AXMathExpressionFraction::new();
        assert_eq!(other.numerator(), 0);
        assert_eq!(other.denominator(), 0);
        other.set_numerator(33);
        other.set_denominator(44);
        assert_eq!(other.numerator(), 33);
        assert_eq!(other.denominator(), 44);
        other.set_numerator(0);
        other.set_denominator(0);
        assert_eq!(other.numerator(), 0);
        assert_eq!(other.denominator(), 0);
        assert!(other.description().contains("AXMathExpressionFraction"));
    }

    #[test]
    fn math_expression_identifier_and_math_expression_multiscript_hold_real_values() {
        let mut subject = AXMathExpressionIdentifier::new();
        assert_eq!(subject.name(), 0);
        assert_eq!(subject.kind(), 0);
        subject.set_name(11);
        subject.set_kind(22);
        assert_eq!(subject.name(), 11);
        assert_eq!(subject.kind(), 22);
        subject.set_name(0);
        subject.set_kind(0);
        assert_eq!(subject.name(), 0);
        assert_eq!(subject.kind(), 0);
        assert!(subject.description().contains("AXMathExpressionIdentifier"));
        let mut other = AXMathExpressionMultiscript::new();
        assert_eq!(other.base(), 0);
        assert_eq!(other.scripts(), 0);
        other.set_base(33);
        other.set_scripts(44);
        assert_eq!(other.base(), 33);
        assert_eq!(other.scripts(), 44);
        other.set_base(0);
        other.set_scripts(0);
        assert_eq!(other.base(), 0);
        assert_eq!(other.scripts(), 0);
        assert!(other.description().contains("AXMathExpressionMultiscript"));
    }
}
