// GuestUniformTypeIdentifiers: the guest
// UniformTypeIdentifiers dylib. UTType implemented in
// guest code (GuestUniformTypeIdentifiers.m), shipping
// as a real arm64 Mach-O dylib in the guest system
// image at
// /System/Library/Frameworks/UniformTypeIdentifiers.framework,
// so guest apps bind their UTType imports into guest
// code under its true framework origin, never UIKit.
//
// Identifier and declared supertype held real;
// conformance walks a small built-in hierarchy for the
// well-known public types plus the declared chain. No
// system type database is faked.
#ifndef GUEST_UNIFORM_TYPE_IDENTIFIERS_H
#define GUEST_UNIFORM_TYPE_IDENTIFIERS_H

#import "GuestFoundation.h"

@interface UTType : NSObject {
@public
    NSString *_identifier;
    UTType *_supertype;
    BOOL _declared;
}
+ (UTType *)typeWithIdentifier:(NSString *)identifier;
+ (UTType *)exportedTypeWithIdentifier:(NSString *)identifier;
+ (UTType *)exportedTypeWithIdentifier:(NSString *)identifier
                      conformingToType:(UTType *)supertype;
+ (UTType *)importedTypeWithIdentifier:(NSString *)identifier;
+ (UTType *)importedTypeWithIdentifier:(NSString *)identifier
                      conformingToType:(UTType *)supertype;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)identifier;
- (BOOL)declared;
- (BOOL)dynamic;
- (BOOL)publicType;
- (BOOL)conformsToType:(UTType *)type;
- (BOOL)isSubtypeOfType:(UTType *)type;
- (BOOL)isSupertypeOfType:(UTType *)type;
- (NSString *)preferredFilenameExtension;
- (NSString *)preferredMIMEType;
- (NSString *)localizedDescription;
- (NSString *)description;
@end

#endif
