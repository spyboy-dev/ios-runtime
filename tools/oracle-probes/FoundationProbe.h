// Minimal Foundation declarations for the oracle probes.
//
// These are our own declarations of the public Foundation API
// surface the probes exercise, written from the documented API.
// The same probe binary links against the real Foundation under
// ipswrun and against this runtime's HLE + guest dylibs here, so
// both sides must see identical declarations.
#ifndef ORACLE_FOUNDATION_PROBE_H
#define ORACLE_FOUNDATION_PROBE_H

#include <objc/objc.h>

typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef unsigned short unichar;
typedef double NSTimeInterval;

typedef struct _NSRange {
    NSUInteger location;
    NSUInteger length;
} NSRange;

#define NSNotFound ((NSUInteger)0x7fffffffffffffffL)

static inline NSRange NSMakeRange(NSUInteger location, NSUInteger length) {
    NSRange r = {location, length};
    return r;
}

// NSCalendarUnit (documented values).
enum {
    NSCalendarUnitEra = (1UL << 1),
    NSCalendarUnitYear = (1UL << 2),
    NSCalendarUnitMonth = (1UL << 3),
    NSCalendarUnitDay = (1UL << 4),
    NSCalendarUnitHour = (1UL << 5),
    NSCalendarUnitMinute = (1UL << 6),
    NSCalendarUnitSecond = (1UL << 7),
    NSCalendarUnitWeekday = (1UL << 9),
};

// NSNumberFormatterStyle (documented values).
enum {
    NSNumberFormatterNoStyle = 0,
    NSNumberFormatterDecimalStyle = 1,
    NSNumberFormatterPercentStyle = 3,
};

@class NSString, NSArray, NSDictionary, NSNumber, NSDate, NSURL, NSLocale;

@interface NSObject {
    Class isa;
}
+ (id)alloc;
- (id)init;
- (id)retain;
- (void)release;
- (id)autorelease;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
@end

@interface NSString : NSObject
+ (NSString *)stringWithUTF8String:(const char *)bytes;
+ (NSString *)stringWithCharacters:(const unichar *)characters length:(NSUInteger)length;
+ (NSString *)stringWithFormat:(NSString *)format, ...;
- (NSUInteger)length;
- (unichar)characterAtIndex:(NSUInteger)index;
- (const char *)UTF8String;
- (BOOL)isEqualToString:(NSString *)string;
- (NSRange)rangeOfString:(NSString *)string;
- (BOOL)hasPrefix:(NSString *)string;
- (NSString *)uppercaseString;
- (NSString *)substringFromIndex:(NSUInteger)index;
- (NSString *)stringByReplacingOccurrencesOfString:(NSString *)target
                                        withString:(NSString *)replacement;
- (NSArray *)componentsSeparatedByString:(NSString *)separator;
- (NSInteger)caseInsensitiveCompare:(NSString *)string;
- (NSInteger)intValue;
- (double)doubleValue;
- (BOOL)boolValue;
@end

@interface NSNumber : NSObject
+ (NSNumber *)numberWithInt:(int)value;
+ (NSNumber *)numberWithDouble:(double)value;
+ (NSNumber *)numberWithFloat:(float)value;
+ (NSNumber *)numberWithBool:(BOOL)value;
- (NSString *)stringValue;
- (NSInteger)compare:(NSNumber *)number;
@end

@interface NSArray : NSObject
+ (NSArray *)array;
+ (NSArray *)arrayWithObjects:(const id *)objects count:(NSUInteger)count;
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
- (id)firstObject;
- (NSUInteger)indexOfObject:(id)object;
- (NSString *)componentsJoinedByString:(NSString *)separator;
@end

@interface NSDictionary : NSObject
+ (NSDictionary *)dictionaryWithObjects:(const id *)objects
                                forKeys:(const id *)keys
                                  count:(NSUInteger)count;
- (NSUInteger)count;
- (id)objectForKey:(id)key;
@end

@interface NSDate : NSObject
+ (NSDate *)dateWithTimeIntervalSince1970:(NSTimeInterval)seconds;
- (NSTimeInterval)timeIntervalSince1970;
@end

@interface NSDateComponents : NSObject
- (NSInteger)year;
- (NSInteger)month;
- (NSInteger)day;
- (NSInteger)hour;
- (NSInteger)minute;
- (NSInteger)second;
- (NSInteger)weekday;
@end

@interface NSCalendar : NSObject
+ (NSCalendar *)calendarWithIdentifier:(NSString *)identifier;
- (NSDateComponents *)components:(NSUInteger)unitFlags fromDate:(NSDate *)date;
- (NSDate *)dateByAddingUnit:(NSUInteger)unit
                       value:(NSInteger)value
                      toDate:(NSDate *)date
                     options:(NSUInteger)options;
- (void)setTimeZone:(id)timeZone;
@end

@interface NSTimeZone : NSObject
+ (NSTimeZone *)timeZoneWithName:(NSString *)name;
@end

@interface NSLocale : NSObject
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
@end

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
+ (NSURL *)URLWithString:(NSString *)string relativeToURL:(NSURL *)baseURL;
- (NSString *)absoluteString;
- (NSString *)scheme;
- (NSString *)host;
- (NSNumber *)port;
- (NSString *)path;
- (NSString *)query;
- (NSString *)fragment;
@end

@interface NSCharacterSet : NSObject
+ (NSCharacterSet *)decimalDigitCharacterSet;
+ (NSCharacterSet *)letterCharacterSet;
+ (NSCharacterSet *)alphanumericCharacterSet;
- (BOOL)characterIsMember:(unichar)character;
@end

@interface NSNumberFormatter : NSObject
- (void)setNumberStyle:(NSUInteger)style;
- (void)setLocale:(NSLocale *)locale;
- (NSString *)stringFromNumber:(NSNumber *)number;
@end

@interface NSDateFormatter : NSObject
- (void)setDateFormat:(NSString *)format;
- (void)setLocale:(NSLocale *)locale;
- (void)setTimeZone:(NSTimeZone *)timeZone;
- (NSString *)stringFromDate:(NSDate *)date;
@end

extern NSString *const NSCalendarIdentifierGregorian;

// libSystem / libobjc entry points used by the probes.
long write(int fd, const void *buf, unsigned long count);
void *objc_autoreleasePoolPush(void);
void objc_autoreleasePoolPop(void *pool);

#endif
