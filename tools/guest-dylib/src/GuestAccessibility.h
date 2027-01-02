#ifndef GUESTACCESSIBILITY_H
#define GUESTACCESSIBILITY_H
#import "GuestFoundation.h"

@interface AXBrailleMap : NSObject {
@public
    id _dimensions;
    id _image;
}
- (id)init;
- (id)dimensions;
- (void)setDimensions:(id)value;
- (id)image;
- (void)setImage:(id)value;
- (NSString *)description;
@end

@interface AXBrailleTable : NSObject {
@public
    id _name;
    id _language;
}
- (id)init;
- (id)name;
- (void)setName:(id)value;
- (id)language;
- (void)setLanguage:(id)value;
- (NSString *)description;
@end

@interface AXBrailleTranslationResult : NSObject {
@public
    id _translatedText;
    id _originalText;
}
- (id)init;
- (id)translatedText;
- (void)setTranslatedText:(id)value;
- (id)originalText;
- (void)setOriginalText:(id)value;
- (NSString *)description;
@end

@interface AXBrailleTranslator : NSObject {
@public
    id _table;
    id _language;
}
- (id)init;
- (id)table;
- (void)setTable:(id)value;
- (id)language;
- (void)setLanguage:(id)value;
- (NSString *)description;
@end

@interface AXCategoricalDataAxisDescriptor : NSObject {
@public
    id _title;
    id _categoryOrder;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)categoryOrder;
- (void)setCategoryOrder:(id)value;
- (NSString *)description;
@end

@interface AXChartDescriptor : NSObject {
@public
    id _title;
    id _summary;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)summary;
- (void)setSummary:(id)value;
- (NSString *)description;
@end

@interface AXCustomContent : NSObject {
@public
    id _label;
    id _value;
}
- (id)init;
- (id)label;
- (void)setLabel:(id)value;
- (id)value;
- (void)setValue:(id)value;
- (NSString *)description;
@end

@interface AXDataPoint : NSObject {
@public
    id _label;
    id _additionalValues;
}
- (id)init;
- (id)label;
- (void)setLabel:(id)value;
- (id)additionalValues;
- (void)setAdditionalValues:(id)value;
- (NSString *)description;
@end

@interface AXDataPointValue : NSObject {
@public
    id _category;
    id _number;
}
- (id)init;
- (id)category;
- (void)setCategory:(id)value;
- (id)number;
- (void)setNumber:(id)value;
- (NSString *)description;
@end

@interface AXDataSeriesDescriptor : NSObject {
@public
    id _name;
    id _dataPoints;
}
- (id)init;
- (id)name;
- (void)setName:(id)value;
- (id)dataPoints;
- (void)setDataPoints:(id)value;
- (NSString *)description;
@end

@interface AXFeatureOverrideSession : NSObject {
@public
    id _feature;
    id _options;
}
- (id)init;
- (id)feature;
- (void)setFeature:(id)value;
- (id)options;
- (void)setOptions:(id)value;
- (NSString *)description;
@end

@interface AXFeatureOverrideSessionManager : NSObject {
@public
    id _sessions;
    id _delegate;
}
- (id)init;
- (id)sessions;
- (void)setSessions:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (NSString *)description;
@end

@interface AXLiveAudioGraph : NSObject {
@public
    id _configuration;
    id _delegate;
}
- (id)init;
- (id)configuration;
- (void)setConfiguration:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (NSString *)description;
@end

@interface AXMathExpression : NSObject {
@public
    id _children;
    id _label;
}
- (id)init;
- (id)children;
- (void)setChildren:(id)value;
- (id)label;
- (void)setLabel:(id)value;
- (NSString *)description;
@end

@interface AXMathExpressionFenced : AXMathExpression {
@public
    id _opening;
    id _closing;
}
- (id)init;
- (id)opening;
- (void)setOpening:(id)value;
- (id)closing;
- (void)setClosing:(id)value;
- (NSString *)description;
@end

@interface AXMathExpressionFraction : AXMathExpression {
@public
    id _numerator;
    id _denominator;
}
- (id)init;
- (id)numerator;
- (void)setNumerator:(id)value;
- (id)denominator;
- (void)setDenominator:(id)value;
- (NSString *)description;
@end

@interface AXMathExpressionIdentifier : AXMathExpression {
@public
    id _name;
    id _kind;
}
- (id)init;
- (id)name;
- (void)setName:(id)value;
- (id)kind;
- (void)setKind:(id)value;
- (NSString *)description;
@end

@interface AXMathExpressionMultiscript : AXMathExpression {
@public
    id _base;
    id _scripts;
}
- (id)init;
- (id)base;
- (void)setBase:(id)value;
- (id)scripts;
- (void)setScripts:(id)value;
- (NSString *)description;
@end

#endif
