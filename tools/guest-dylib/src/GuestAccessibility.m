#import "GuestAccessibility.h"

@implementation AXBrailleMap
// dimensions handle, image handle held real as set. No braille map is presented and no braille hardware is activated.
- (id)init {
    self = [super init];
    if (self) { _dimensions = nil; _image = nil; }
    return self;
}
- (id)dimensions { return _dimensions; }
- (void)setDimensions:(id)value { _dimensions = value; }
- (id)image { return _image; }
- (void)setImage:(id)value { _image = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXBrailleMap: dimensions=%p image=%p>", _dimensions, _image];
}
@end


@implementation AXBrailleTable
// name handle, language handle held real as set. No braille table is loaded and no translation is performed.
- (id)init {
    self = [super init];
    if (self) { _name = nil; _language = nil; }
    return self;
}
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)language { return _language; }
- (void)setLanguage:(id)value { _language = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXBrailleTable: name=%p language=%p>", _name, _language];
}
@end


@implementation AXBrailleTranslationResult
// translatedText handle, originalText handle held real as set. No translation is performed and no braille hardware is activated.
- (id)init {
    self = [super init];
    if (self) { _translatedText = nil; _originalText = nil; }
    return self;
}
- (id)translatedText { return _translatedText; }
- (void)setTranslatedText:(id)value { _translatedText = value; }
- (id)originalText { return _originalText; }
- (void)setOriginalText:(id)value { _originalText = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXBrailleTranslationResult: translatedText=%p originalText=%p>", _translatedText, _originalText];
}
@end


@implementation AXBrailleTranslator
// table handle, language handle held real as set. No translation service runs and no braille session is started.
- (id)init {
    self = [super init];
    if (self) { _table = nil; _language = nil; }
    return self;
}
- (id)table { return _table; }
- (void)setTable:(id)value { _table = value; }
- (id)language { return _language; }
- (void)setLanguage:(id)value { _language = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXBrailleTranslator: table=%p language=%p>", _table, _language];
}
@end


@implementation AXCategoricalDataAxisDescriptor
// title handle, categoryOrder handle held real as set. No chart axis is described to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _categoryOrder = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)categoryOrder { return _categoryOrder; }
- (void)setCategoryOrder:(id)value { _categoryOrder = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXCategoricalDataAxisDescriptor: title=%p categoryOrder=%p>", _title, _categoryOrder];
}
@end


@implementation AXChartDescriptor
// title handle, summary handle held real as set. No chart is described to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _summary = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)summary { return _summary; }
- (void)setSummary:(id)value { _summary = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXChartDescriptor: title=%p summary=%p>", _title, _summary];
}
@end


@implementation AXCustomContent
// label handle, value handle held real as set. No custom content is presented to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _label = nil; _value = nil; }
    return self;
}
- (id)label { return _label; }
- (void)setLabel:(id)value { _label = value; }
- (id)value { return _value; }
- (void)setValue:(id)value { _value = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXCustomContent: label=%p value=%p>", _label, _value];
}
@end


@implementation AXDataPoint
// label handle, additionalValues handle held real as set. No data point is described to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _label = nil; _additionalValues = nil; }
    return self;
}
- (id)label { return _label; }
- (void)setLabel:(id)value { _label = value; }
- (id)additionalValues { return _additionalValues; }
- (void)setAdditionalValues:(id)value { _additionalValues = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXDataPoint: label=%p additionalValues=%p>", _label, _additionalValues];
}
@end


@implementation AXDataPointValue
// category handle, number handle held real as set. No data point value is described to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _category = nil; _number = nil; }
    return self;
}
- (id)category { return _category; }
- (void)setCategory:(id)value { _category = value; }
- (id)number { return _number; }
- (void)setNumber:(id)value { _number = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXDataPointValue: category=%p number=%p>", _category, _number];
}
@end


@implementation AXDataSeriesDescriptor
// name handle, dataPoints handle held real as set. No data series is described to VoiceOver and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _name = nil; _dataPoints = nil; }
    return self;
}
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)dataPoints { return _dataPoints; }
- (void)setDataPoints:(id)value { _dataPoints = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXDataSeriesDescriptor: name=%p dataPoints=%p>", _name, _dataPoints];
}
@end


@implementation AXFeatureOverrideSession
// feature handle, options handle held real as set. No feature override session is started and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _feature = nil; _options = nil; }
    return self;
}
- (id)feature { return _feature; }
- (void)setFeature:(id)value { _feature = value; }
- (id)options { return _options; }
- (void)setOptions:(id)value { _options = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXFeatureOverrideSession: feature=%p options=%p>", _feature, _options];
}
@end


@implementation AXFeatureOverrideSessionManager
// sessions handle, delegate handle held real as set. No feature override session is started and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _sessions = nil; _delegate = nil; }
    return self;
}
- (id)sessions { return _sessions; }
- (void)setSessions:(id)value { _sessions = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXFeatureOverrideSessionManager: sessions=%p delegate=%p>", _sessions, _delegate];
}
@end


@implementation AXLiveAudioGraph
// configuration handle, delegate handle held real as set. No live audio graph is started and no audio is played.
- (id)init {
    self = [super init];
    if (self) { _configuration = nil; _delegate = nil; }
    return self;
}
- (id)configuration { return _configuration; }
- (void)setConfiguration:(id)value { _configuration = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXLiveAudioGraph: configuration=%p delegate=%p>", _configuration, _delegate];
}
@end


@implementation AXMathExpression
// children handle, label handle held real as set. No math expression is spoken and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _children = nil; _label = nil; }
    return self;
}
- (id)children { return _children; }
- (void)setChildren:(id)value { _children = value; }
- (id)label { return _label; }
- (void)setLabel:(id)value { _label = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXMathExpression: children=%p label=%p>", _children, _label];
}
@end


@implementation AXMathExpressionFenced
// opening handle, closing handle held real as set. No fenced expression is spoken and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _opening = nil; _closing = nil; }
    return self;
}
- (id)opening { return _opening; }
- (void)setOpening:(id)value { _opening = value; }
- (id)closing { return _closing; }
- (void)setClosing:(id)value { _closing = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXMathExpressionFenced: opening=%p closing=%p>", _opening, _closing];
}
@end


@implementation AXMathExpressionFraction
// numerator handle, denominator handle held real as set. No fraction is spoken and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _numerator = nil; _denominator = nil; }
    return self;
}
- (id)numerator { return _numerator; }
- (void)setNumerator:(id)value { _numerator = value; }
- (id)denominator { return _denominator; }
- (void)setDenominator:(id)value { _denominator = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXMathExpressionFraction: numerator=%p denominator=%p>", _numerator, _denominator];
}
@end


@implementation AXMathExpressionIdentifier
// name handle, kind handle held real as set. No identifier expression is spoken and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _name = nil; _kind = nil; }
    return self;
}
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)kind { return _kind; }
- (void)setKind:(id)value { _kind = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXMathExpressionIdentifier: name=%p kind=%p>", _name, _kind];
}
@end


@implementation AXMathExpressionMultiscript
// base handle, scripts handle held real as set. No multiscript expression is spoken and no accessibility session is started.
- (id)init {
    self = [super init];
    if (self) { _base = nil; _scripts = nil; }
    return self;
}
- (id)base { return _base; }
- (void)setBase:(id)value { _base = value; }
- (id)scripts { return _scripts; }
- (void)setScripts:(id)value { _scripts = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AXMathExpressionMultiscript: base=%p scripts=%p>", _base, _scripts];
}
@end
