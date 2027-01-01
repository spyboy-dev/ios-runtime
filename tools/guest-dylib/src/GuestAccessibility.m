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
