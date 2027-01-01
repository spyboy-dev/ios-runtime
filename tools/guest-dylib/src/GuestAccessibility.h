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

#endif
