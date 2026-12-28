// Guest UniformTypeIdentifiers implementation. See
// GuestUniformTypeIdentifiers.h.
#import "GuestUniformTypeIdentifiers.h"

static NSString *gu_parentIdentifier(NSString *identifier) {
    if ([identifier isEqualToString:@"public.data"] ||
        [identifier isEqualToString:@"public.content"] ||
        [identifier isEqualToString:@"public.folder"] ||
        [identifier isEqualToString:@"public.directory"]) {
        return @"public.item";
    }
    if ([identifier isEqualToString:@"public.image"] ||
        [identifier isEqualToString:@"public.text"] ||
        [identifier isEqualToString:@"public.audio"] ||
        [identifier isEqualToString:@"public.movie"] ||
        [identifier isEqualToString:@"public.archive"] ||
        [identifier isEqualToString:@"public.url"]) {
        return @"public.data";
    }
    if ([identifier isEqualToString:@"public.jpeg"] ||
        [identifier isEqualToString:@"public.png"] ||
        [identifier isEqualToString:@"public.heic"] ||
        [identifier isEqualToString:@"public.tiff"] ||
        [identifier isEqualToString:@"public.gif"]) {
        return @"public.image";
    }
    if ([identifier isEqualToString:@"public.plain-text"] ||
        [identifier isEqualToString:@"public.json"] ||
        [identifier isEqualToString:@"public.xml"] ||
        [identifier isEqualToString:@"public.html"]) {
        return @"public.text";
    }
    if ([identifier isEqualToString:@"public.mpeg-4"] ||
        [identifier isEqualToString:@"com.apple.quicktime-movie"]) {
        return @"public.movie";
    }
    if ([identifier isEqualToString:@"public.zip-archive"]) {
        return @"public.archive";
    }
    if ([identifier isEqualToString:@"public.mp3"] ||
        [identifier isEqualToString:@"public.mpeg-4-audio"]) {
        return @"public.audio";
    }
    return nil;
}

@implementation UTType
// Identifier and declared
// supertype held real; no
// system type database faked.
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _supertype = nil;
        _declared = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
+ (UTType *)typeWithIdentifier:(NSString *)identifier {
    UTType *type = [[UTType alloc] init];
    type->_identifier = identifier ? identifier : @"";
    type->_declared =
        gu_parentIdentifier(type->_identifier) != nil ||
        [type->_identifier isEqualToString:@"public.item"];
    return type;
}
+ (UTType *)exportedTypeWithIdentifier:(NSString *)identifier {
    return [self exportedTypeWithIdentifier:identifier
                           conformingToType:nil];
}
+ (UTType *)exportedTypeWithIdentifier:(NSString *)identifier
                      conformingToType:(UTType *)supertype {
    UTType *type = [[UTType alloc] init];
    type->_identifier = identifier ? identifier : @"";
    type->_supertype = supertype;
    type->_declared = YES;
    return type;
}
+ (UTType *)importedTypeWithIdentifier:(NSString *)identifier {
    return [self exportedTypeWithIdentifier:identifier
                           conformingToType:nil];
}
+ (UTType *)importedTypeWithIdentifier:(NSString *)identifier
                      conformingToType:(UTType *)supertype {
    return [self exportedTypeWithIdentifier:identifier
                           conformingToType:supertype];
}
- (NSString *)identifier {
    return _identifier;
}
- (BOOL)declared {
    return _declared;
}
- (BOOL)dynamic {
    return [_identifier hasPrefix:@"dyn."];
}
- (BOOL)publicType {
    return [_identifier hasPrefix:@"public."];
}
- (BOOL)conformsToType:(UTType *)type {
    if (!type || [_identifier length] == 0) {
        return NO;
    }
    if ([_identifier isEqualToString:[type identifier]]) {
        return YES;
    }
    if (_supertype && [_supertype conformsToType:type]) {
        return YES;
    }
    NSString *current = _identifier;
    while ((current = gu_parentIdentifier(current)) != nil) {
        if ([current isEqualToString:[type identifier]]) {
            return YES;
        }
    }
    return NO;
}
- (BOOL)isSubtypeOfType:(UTType *)type {
    return type &&
        ![_identifier isEqualToString:[type identifier]] &&
        [self conformsToType:type];
}
- (BOOL)isSupertypeOfType:(UTType *)type {
    return type && [type isSubtypeOfType:self];
}
- (NSString *)preferredFilenameExtension {
    if ([_identifier isEqualToString:@"public.jpeg"]) return @"jpg";
    if ([_identifier isEqualToString:@"public.png"]) return @"png";
    if ([_identifier isEqualToString:@"public.heic"]) return @"heic";
    if ([_identifier isEqualToString:@"public.gif"]) return @"gif";
    if ([_identifier isEqualToString:@"public.plain-text"]) return @"txt";
    if ([_identifier isEqualToString:@"public.json"]) return @"json";
    if ([_identifier isEqualToString:@"public.xml"]) return @"xml";
    if ([_identifier isEqualToString:@"public.html"]) return @"html";
    if ([_identifier isEqualToString:@"public.zip-archive"]) return @"zip";
    if ([_identifier isEqualToString:@"public.mp3"]) return @"mp3";
    if ([_identifier isEqualToString:@"public.mpeg-4"]) return @"mp4";
    return nil;
}
- (NSString *)preferredMIMEType {
    if ([_identifier isEqualToString:@"public.jpeg"]) return @"image/jpeg";
    if ([_identifier isEqualToString:@"public.png"]) return @"image/png";
    if ([_identifier isEqualToString:@"public.heic"]) return @"image/heic";
    if ([_identifier isEqualToString:@"public.gif"]) return @"image/gif";
    if ([_identifier isEqualToString:@"public.plain-text"]) return @"text/plain";
    if ([_identifier isEqualToString:@"public.json"]) return @"application/json";
    if ([_identifier isEqualToString:@"public.xml"]) return @"application/xml";
    if ([_identifier isEqualToString:@"public.html"]) return @"text/html";
    if ([_identifier isEqualToString:@"public.zip-archive"]) return @"application/zip";
    if ([_identifier isEqualToString:@"public.mp3"]) return @"audio/mpeg";
    if ([_identifier isEqualToString:@"public.mpeg-4"]) return @"video/mp4";
    return nil;
}
- (NSString *)localizedDescription {
    return _identifier;
}
- (NSString *)description {
    return [NSString stringWithFormat:@"<UTType: %@>", _identifier];
}
@end
