// GuestFoundation: the P1 guest-dylib slice. These classes
// are implemented in guest code (GuestFoundation.m) and ship
// as a real arm64 Mach-O dylib in the guest system image at
// /System/Library/Frameworks/GuestFoundation.framework. The
// host loader binds app imports into the dylib and registers
// its classes from __objc_classlist; covered selectors run
// as guest IMPs and never reach host HLE routing.
#ifndef GUEST_FOUNDATION_H
#define GUEST_FOUNDATION_H

#include <objc/objc.h>

typedef long NSInteger;
typedef unsigned long NSUInteger;
typedef unsigned short unichar;

typedef struct _NSRange {
    NSUInteger location;
    NSUInteger length;
} NSRange;

#define NSNotFound ((NSUInteger)0x7fffffffffffffffL)

static inline NSRange NSMakeRange(NSUInteger location, NSUInteger length) {
    NSRange r = {location, length};
    return r;
}

@class NSString;

@interface NSObject {
    Class isa;
}
+ (id)alloc;
+ (Class)class;
+ (BOOL)respondsToSelector:(SEL)selector;
- (id)init;
- (Class)class;
- (Class)superclass;
- (id)self;
- (BOOL)isKindOfClass:(Class)aClass;
- (BOOL)isMemberOfClass:(Class)aClass;
- (BOOL)respondsToSelector:(SEL)selector;
- (id)retain;
- (void)release;
- (id)autorelease;
- (NSUInteger)retainCount;
- (id)copy;
- (id)copyWithZone:(void *)zone;
- (id)mutableCopy;
- (id)mutableCopyWithZone:(void *)zone;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
- (id)performSelector:(SEL)selector;
- (id)performSelector:(SEL)selector withObject:(id)object;
@end

// A concrete NSString. The object layout matches
// CFConstantString's tail (flags, cstr, len at offsets
// 8/16/24), so guest methods read constant-string receivers
// and guest-allocated instances through the same code path.
@class NSArray;
@class NSData;
@class NSError;
@class NSMutableArray;
@class NSDictionary;
@class NSMutableDictionary;

@interface NSString : NSObject
+ (NSString *)string;
+ (NSString *)stringWithUTF8String:(const char *)bytes;
+ (NSString *)stringWithString:(NSString *)string;
+ (NSString *)stringWithCharacters:(const unichar *)characters length:(NSUInteger)length;
+ (NSString *)stringWithFormat:(NSString *)format, ...;
- (id)initWithUTF8String:(const char *)bytes;
- (id)initWithString:(NSString *)string;
- (id)initWithCharacters:(const unichar *)characters length:(NSUInteger)length;
- (NSUInteger)length;
- (unichar)characterAtIndex:(NSUInteger)index;
- (void)getCharacters:(unichar *)buffer range:(NSRange)range;
- (const char *)UTF8String;
- (NSData *)dataUsingEncoding:(NSUInteger)encoding;
- (id)initWithData:(NSData *)data encoding:(NSUInteger)encoding;
- (NSUInteger)lengthOfBytesUsingEncoding:(NSUInteger)encoding;
- (BOOL)isEqualToString:(NSString *)string;
- (NSString *)stringByAppendingString:(NSString *)string;
- (NSString *)stringByAppendingFormat:(NSString *)format, ...;
- (NSRange)rangeOfString:(NSString *)string;
- (BOOL)hasPrefix:(NSString *)string;
- (BOOL)hasSuffix:(NSString *)string;
- (BOOL)containsString:(NSString *)string;
- (NSString *)uppercaseString;
- (NSString *)lowercaseString;
- (NSString *)substringFromIndex:(NSUInteger)index;
- (NSString *)substringToIndex:(NSUInteger)index;
- (NSString *)substringWithRange:(NSRange)range;
- (NSString *)stringByReplacingOccurrencesOfString:(NSString *)target
                                        withString:(NSString *)replacement;
- (NSArray *)componentsSeparatedByString:(NSString *)separator;
- (NSInteger)intValue;
- (NSInteger)integerValue;
- (long long)longLongValue;
- (double)doubleValue;
- (float)floatValue;
- (BOOL)boolValue;
@end

@interface NSMutableString : NSString
+ (NSMutableString *)stringWithString:(NSString *)string;
+ (NSMutableString *)stringWithFormat:(NSString *)format, ...;
+ (NSMutableString *)stringWithCapacity:(NSUInteger)capacity;
- (id)initWithCapacity:(NSUInteger)capacity;
- (id)initWithString:(NSString *)string;
- (void)appendString:(NSString *)string;
- (void)appendFormat:(NSString *)format, ...;
- (void)setString:(NSString *)string;
- (void)replaceCharactersInRange:(NSRange)range withString:(NSString *)string;
- (void)insertString:(NSString *)string atIndex:(NSUInteger)index;
- (void)deleteCharactersInRange:(NSRange)range;
@end

@interface NSNumber : NSObject
+ (NSNumber *)numberWithInt:(int)value;
+ (NSNumber *)numberWithDouble:(double)value;
+ (NSNumber *)numberWithBool:(BOOL)value;
+ (NSNumber *)numberWithLong:(long)value;
+ (NSNumber *)numberWithInteger:(NSInteger)value;
+ (NSNumber *)numberWithUnsignedLong:(unsigned long)value;
+ (NSNumber *)numberWithLongLong:(long long)value;
+ (NSNumber *)numberWithFloat:(float)value;
+ (NSNumber *)numberWithUnsignedInteger:(NSUInteger)value;
- (NSInteger)intValue;
- (NSUInteger)unsignedIntegerValue;
- (NSInteger)integerValue;
- (long)longValue;
- (unsigned long)unsignedLongValue;
- (long long)longLongValue;
- (double)doubleValue;
- (float)floatValue;
- (BOOL)boolValue;
- (NSString *)stringValue;
- (BOOL)isEqualToNumber:(NSNumber *)number;
- (NSInteger)compare:(NSNumber *)number;
- (const char *)objCType;
- (id)initWithBool:(BOOL)value;
- (id)initWithInt:(int)value;
- (id)initWithDouble:(double)value;
@end

@class NSIndexSet;

@interface NSArray : NSObject
+ (NSArray *)array;
+ (NSArray *)arrayWithObject:(id)object;
+ (NSArray *)arrayWithObjects:(const id *)objects count:(NSUInteger)count;
+ (NSArray *)arrayWithObjects:(id)firstObject, ...;
+ (NSArray *)arrayWithArray:(NSArray *)array;
- (id)initWithObjects:(const id *)objects count:(NSUInteger)count;
- (id)initWithArray:(NSArray *)array;
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
- (id)objectAtIndexedSubscript:(NSUInteger)index;
- (id)firstObject;
- (id)lastObject;
- (NSUInteger)indexOfObject:(id)object;
- (BOOL)containsObject:(id)object;
- (BOOL)isEqualToArray:(NSArray *)array;
- (NSArray *)subarrayWithRange:(NSRange)range;
- (NSString *)componentsJoinedByString:(NSString *)separator;
- (NSArray *)arrayByAddingObject:(id)object;
- (NSArray *)objectsAtIndexes:(NSIndexSet *)indexes;
- (NSUInteger)indexOfObjectPassingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate;
- (NSIndexSet *)indexesOfObjectsPassingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate;
- (NSIndexSet *)indexesOfObjectsWithOptions:(NSUInteger)options
                                passingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate;
- (void)enumerateObjectsAtIndexes:(NSIndexSet *)indexes
                          options:(NSUInteger)options
                       usingBlock:
    (void (^)(id object, NSUInteger index, BOOL *stop))block;
@end

@interface NSMutableArray : NSArray
+ (NSMutableArray *)array;
+ (NSMutableArray *)arrayWithArray:(NSArray *)array;
+ (NSMutableArray *)arrayWithCapacity:(NSUInteger)capacity;
- (id)initWithCapacity:(NSUInteger)capacity;
- (void)addObject:(id)object;
- (void)insertObject:(id)object atIndex:(NSUInteger)index;
- (void)removeObjectAtIndex:(NSUInteger)index;
- (void)removeLastObject;
- (void)removeAllObjects;
- (void)removeObject:(id)object;
- (void)replaceObjectAtIndex:(NSUInteger)index withObject:(id)object;
- (void)setObject:(id)object atIndexedSubscript:(NSUInteger)index;
- (void)addObjectsFromArray:(NSArray *)array;
- (void)insertObjects:(NSArray *)objects atIndexes:(NSIndexSet *)indexes;
- (void)removeObjectsAtIndexes:(NSIndexSet *)indexes;
- (void)replaceObjectsAtIndexes:(NSIndexSet *)indexes
                    withObjects:(NSArray *)objects;
@end

@interface NSDictionary : NSObject
+ (NSDictionary *)dictionary;
+ (NSDictionary *)dictionaryWithObject:(id)object forKey:(id)key;
+ (NSDictionary *)dictionaryWithObjects:(const id *)objects
                                forKeys:(const id *)keys
                                  count:(NSUInteger)count;
+ (NSDictionary *)dictionaryWithObjectsAndKeys:(id)firstObject, ...;
- (id)initWithObjects:(const id *)objects
              forKeys:(const id *)keys
                count:(NSUInteger)count;
- (NSUInteger)count;
- (id)objectForKey:(id)key;
- (id)objectForKeyedSubscript:(id)key;
- (NSArray *)allKeys;
- (NSArray *)allValues;
- (BOOL)isEqualToDictionary:(NSDictionary *)dictionary;
@end

@interface NSMutableDictionary : NSDictionary
+ (NSMutableDictionary *)dictionary;
+ (NSMutableDictionary *)dictionaryWithCapacity:(NSUInteger)capacity;
- (void)setObject:(id)object forKey:(id)key;
- (void)removeObjectForKey:(id)key;
- (void)removeAllObjects;
- (void)setObject:(id)object forKeyedSubscript:(id)key;
- (void)addEntriesFromDictionary:(NSDictionary *)dictionary;
@end

@interface NSUUID : NSObject
+ (NSUUID *)UUID;
- (id)initWithUUIDString:(NSString *)string;
- (id)initWithUUIDBytes:(const unsigned char *)bytes;
- (void)getUUIDBytes:(unsigned char *)buffer;
- (NSString *)UUIDString;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
@end

@interface NSNull : NSObject
+ (NSNull *)null;
@end

@interface NSIndexPath : NSObject
+ (NSIndexPath *)indexPathWithIndex:(NSUInteger)index;
+ (NSIndexPath *)indexPathWithIndexes:(const NSUInteger *)indexes
                               length:(NSUInteger)length;
+ (NSIndexPath *)indexPathForRow:(NSInteger)row inSection:(NSInteger)section;
+ (NSIndexPath *)indexPathForItem:(NSInteger)item inSection:(NSInteger)section;
- (id)initWithIndexes:(const NSUInteger *)indexes length:(NSUInteger)length;
- (id)initWithIndex:(NSUInteger)index;
- (NSUInteger)length;
- (NSUInteger)indexAtPosition:(NSUInteger)position;
- (void)getIndexes:(NSUInteger *)indexes;
- (void)getIndexes:(NSUInteger *)indexes range:(NSRange)range;
- (NSInteger)section;
- (NSInteger)row;
- (NSInteger)item;
- (NSIndexPath *)indexPathByAddingIndex:(NSUInteger)index;
- (NSIndexPath *)indexPathByRemovingLastIndex;
- (NSInteger)compare:(NSIndexPath *)other;
- (BOOL)isEqual:(id)object;
- (NSUInteger)hash;
@end

@protocol NSCacheDelegate
- (void)cache:(id)cache willEvictObject:(id)object;
@end

@interface NSCache : NSObject
- (id)objectForKey:(id)key;
- (void)setObject:(id)object forKey:(id)key;
- (void)setObject:(id)object forKey:(id)key cost:(NSUInteger)cost;
- (void)removeObjectForKey:(id)key;
- (void)removeAllObjects;
- (NSString *)name;
- (void)setName:(NSString *)name;
- (NSUInteger)countLimit;
- (void)setCountLimit:(NSUInteger)limit;
- (NSUInteger)totalCostLimit;
- (void)setTotalCostLimit:(NSUInteger)limit;
- (BOOL)evictsObjectsWithDiscardedContent;
- (void)setEvictsObjectsWithDiscardedContent:(BOOL)flag;
- (id)delegate;
- (void)setDelegate:(id)delegate;
@end

@interface NSCharacterSet : NSObject
+ (NSCharacterSet *)alphanumericCharacterSet;
+ (NSCharacterSet *)capitalizedLetterCharacterSet;
+ (NSCharacterSet *)controlCharacterSet;
+ (NSCharacterSet *)decimalDigitCharacterSet;
+ (NSCharacterSet *)decomposableCharacterSet;
+ (NSCharacterSet *)illegalCharacterSet;
+ (NSCharacterSet *)letterCharacterSet;
+ (NSCharacterSet *)lowercaseLetterCharacterSet;
+ (NSCharacterSet *)newlineCharacterSet;
+ (NSCharacterSet *)nonBaseCharacterSet;
+ (NSCharacterSet *)punctuationCharacterSet;
+ (NSCharacterSet *)symbolCharacterSet;
+ (NSCharacterSet *)uppercaseLetterCharacterSet;
+ (NSCharacterSet *)whitespaceAndNewlineCharacterSet;
+ (NSCharacterSet *)whitespaceCharacterSet;
+ (NSCharacterSet *)URLFragmentAllowedCharacterSet;
+ (NSCharacterSet *)URLHostAllowedCharacterSet;
+ (NSCharacterSet *)URLPasswordAllowedCharacterSet;
+ (NSCharacterSet *)URLPathAllowedCharacterSet;
+ (NSCharacterSet *)URLQueryAllowedCharacterSet;
+ (NSCharacterSet *)URLUserAllowedCharacterSet;
+ (NSCharacterSet *)characterSetWithBitmapRepresentation:(NSData *)data;
+ (NSCharacterSet *)characterSetWithCharactersInString:(NSString *)string;
+ (NSCharacterSet *)characterSetWithContentsOfFile:(NSString *)path;
+ (NSCharacterSet *)characterSetWithRange:(NSRange)range;
- (id)initWithBitmapRepresentation:(NSData *)data;
- (id)initWithCharactersInString:(NSString *)string;
- (id)initWithContentsOfFile:(NSString *)path;
- (id)initWithRange:(NSRange)range;
- (NSData *)bitmapRepresentation;
- (BOOL)characterIsMember:(unichar)character;
- (BOOL)hasMemberInPlane:(unsigned char)plane;
- (NSCharacterSet *)invertedSet;
- (BOOL)isSupersetOfSet:(NSCharacterSet *)set;
- (BOOL)longCharacterIsMember:(unsigned int)character;
- (BOOL)isEqual:(id)object;
- (NSUInteger)hash;
- (id)copy;
- (id)mutableCopy;
@end

@interface NSMutableCharacterSet : NSCharacterSet
- (void)addCharactersInRange:(NSRange)range;
- (void)addCharactersInString:(NSString *)string;
- (void)formIntersectionWithCharacterSet:(NSCharacterSet *)set;
- (void)formUnionWithCharacterSet:(NSCharacterSet *)set;
- (void)invert;
- (void)removeCharactersInRange:(NSRange)range;
- (void)removeCharactersInString:(NSString *)string;
@end

@class NSDate;
@class NSTimeZone;

// NSISO8601DateFormatOptions bits. withFullDate is
// year|month|day|dash (139), withFullTime is
// time|timeZone|colon|colonInTimeZone (816), and
// withInternetDateTime is both (955), the default.
typedef NSUInteger NSISO8601DateFormatOptions;
enum {
    NSISO8601DateFormatWithYear = 1,
    NSISO8601DateFormatWithMonth = 2,
    NSISO8601DateFormatWithWeekOfYear = 4,
    NSISO8601DateFormatWithDay = 8,
    NSISO8601DateFormatWithTime = 16,
    NSISO8601DateFormatWithTimeZone = 32,
    NSISO8601DateFormatWithSpaceBetweenDateAndTime = 64,
    NSISO8601DateFormatWithDashSeparatorInDate = 128,
    NSISO8601DateFormatWithColonSeparatorInTime = 256,
    NSISO8601DateFormatWithColonSeparatorInTimeZone = 512,
    NSISO8601DateFormatWithFractionalSeconds = 1024,
    NSISO8601DateFormatWithFullDate = 139,
    NSISO8601DateFormatWithFullTime = 816,
    NSISO8601DateFormatWithInternetDateTime = 955,
};

// Host Foundation class; the default time zone is GMT,
// not the system zone.
@interface NSISO8601DateFormatter : NSObject
+ (NSString *)stringFromDate:(NSDate *)date
                    timeZone:(NSTimeZone *)timeZone
               formatOptions:(NSISO8601DateFormatOptions)options;
- (NSString *)stringFromDate:(NSDate *)date;
- (NSDate *)dateFromString:(NSString *)string;
- (NSISO8601DateFormatOptions)formatOptions;
- (void)setFormatOptions:(NSISO8601DateFormatOptions)options;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
@end

// NSByteCountFormatterCountStyle: file and decimal scale
// by 1000 with KB labels, memory by 1024 with KB labels,
// binary by 1024 with KiB labels.
typedef NSInteger NSByteCountFormatterCountStyle;
enum {
    NSByteCountFormatterCountStyleFile = 0,
    NSByteCountFormatterCountStyleMemory = 1,
    NSByteCountFormatterCountStyleDecimal = 2,
    NSByteCountFormatterCountStyleBinary = 3,
};

// NSByteCountFormatterUnits bits; UseDefault allows all.
typedef NSUInteger NSByteCountFormatterUnits;
enum {
    NSByteCountFormatterUseDefault = 0,
    NSByteCountFormatterUseBytes = 1 << 0,
    NSByteCountFormatterUseKB = 1 << 1,
    NSByteCountFormatterUseMB = 1 << 2,
    NSByteCountFormatterUseGB = 1 << 3,
    NSByteCountFormatterUseTB = 1 << 4,
    NSByteCountFormatterUsePB = 1 << 5,
    NSByteCountFormatterUseEB = 1 << 6,
    NSByteCountFormatterUseZB = 1 << 7,
    NSByteCountFormatterUseYBOrHigher = 1 << 8,
    NSByteCountFormatterUseAll = 0xFFFF,
};

// Host Foundation class.
@interface NSByteCountFormatter : NSObject
+ (NSString *)stringFromByteCount:(long long)byteCount
                       countStyle:(NSByteCountFormatterCountStyle)countStyle;
- (NSString *)stringFromByteCount:(long long)byteCount;
- (NSString *)stringForObjectValue:(id)obj;
- (NSByteCountFormatterCountStyle)countStyle;
- (void)setCountStyle:(NSByteCountFormatterCountStyle)countStyle;
- (NSByteCountFormatterUnits)allowedUnits;
- (void)setAllowedUnits:(NSByteCountFormatterUnits)allowedUnits;
- (BOOL)includesUnit;
- (void)setIncludesUnit:(BOOL)includesUnit;
- (BOOL)includesCount;
- (void)setIncludesCount:(BOOL)includesCount;
- (BOOL)includesActualByteCount;
- (void)setIncludesActualByteCount:(BOOL)includesActualByteCount;
- (BOOL)isAdaptive;
- (void)setAdaptive:(BOOL)adaptive;
- (BOOL)zeroPadsFractionDigits;
- (void)setZeroPadsFractionDigits:(BOOL)zeroPadsFractionDigits;
- (BOOL)allowsNonnumericFormatting;
- (void)setAllowsNonnumericFormatting:(BOOL)allowsNonnumericFormatting;
@end

// Host Foundation class. Closed interval [startDate,
// endDate]; negative durations raise. The Swift-name
// selectors are aliases of the ObjC ones.
@interface NSDateInterval : NSObject
- (instancetype)initWithStartDate:(NSDate *)startDate
                         duration:(double)duration;
- (instancetype)initWithStartDate:(NSDate *)startDate
                          endDate:(NSDate *)endDate;
- (instancetype)initWithStart:(NSDate *)start
                     duration:(double)duration;
- (instancetype)initWithStart:(NSDate *)start
                          end:(NSDate *)end;
- (NSDate *)startDate;
- (NSDate *)endDate;
- (double)duration;
- (BOOL)containsDate:(NSDate *)date;
- (BOOL)contains:(NSDate *)date;
- (BOOL)intersectsDateInterval:(NSDateInterval *)dateInterval;
- (BOOL)intersects:(NSDateInterval *)dateInterval;
- (NSDateInterval *)intersectionWithDateInterval:
    (NSDateInterval *)dateInterval;
- (NSDateInterval *)intersectionWith:
    (NSDateInterval *)dateInterval;
- (BOOL)isEqualToDateInterval:(NSDateInterval *)dateInterval;
- (BOOL)isEqualTo:(NSDateInterval *)dateInterval;
- (NSInteger)compare:(NSDateInterval *)dateInterval;
@end

// Host Foundation class. Default styles are medium date
// and medium time. A set dateTemplate wins over the
// styles until cleared to nil; the set time zone (else
// the calendar zone, else the default zone) shifts both
// ends. Nil intervals and dates format to nil.
@class NSLocale;
@class NSCalendar;
typedef NSUInteger NSDateIntervalFormatterStyle;
enum {
    NSDateIntervalFormatterNoStyle = 0,
    NSDateIntervalFormatterShortStyle = 1,
    NSDateIntervalFormatterMediumStyle = 2,
    NSDateIntervalFormatterLongStyle = 3,
    NSDateIntervalFormatterFullStyle = 4,
};
@interface NSDateIntervalFormatter : NSObject
- (NSString *)stringFromDateInterval:
    (NSDateInterval *)dateInterval;
- (NSString *)stringFromDate:(NSDate *)fromDate
                      toDate:(NSDate *)toDate;
- (NSString *)stringForObjectValue:(id)obj;
- (NSDateIntervalFormatterStyle)dateStyle;
- (void)setDateStyle:(NSDateIntervalFormatterStyle)dateStyle;
- (NSDateIntervalFormatterStyle)timeStyle;
- (void)setTimeStyle:(NSDateIntervalFormatterStyle)timeStyle;
- (NSString *)dateTemplate;
- (void)setDateTemplate:(NSString *)dateTemplate;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
- (NSCalendar *)calendar;
- (void)setCalendar:(NSCalendar *)calendar;
@end

// Host Foundation class. Defaults are numeric date-time
// style and full units style. Positive intervals read
// future ("in 1 hour"), negative past ("1 hour ago"), zero
// is "in 0 seconds"; named style gives now/yesterday/
// tomorrow/last/next week/month/year. Nil dates and
// components format to nil; stringForObjectValue: takes
// an NSDate relative to now, other classes answer nil.
typedef NSInteger NSRelativeDateTimeFormatterStyle;
enum {
    NSRelativeDateTimeFormatterStyleNumeric = 0,
    NSRelativeDateTimeFormatterStyleNamed = 1,
};
typedef NSInteger NSRelativeDateTimeFormatterUnitsStyle;
enum {
    NSRelativeDateTimeFormatterUnitsStyleFull = 0,
    NSRelativeDateTimeFormatterUnitsStyleShort = 1,
    NSRelativeDateTimeFormatterUnitsStyleAbbreviated = 2,
    NSRelativeDateTimeFormatterUnitsStyleSpellOut = 3,
};
@class NSDateComponents;
@interface NSRelativeDateTimeFormatter : NSObject
- (NSString *)localizedStringForDate:(NSDate *)date
                      relativeToDate:(NSDate *)referenceDate;
- (NSString *)localizedStringFromDateComponents:
    (NSDateComponents *)dateComponents;
- (NSString *)localizedStringFromTimeInterval:
    (double)timeInterval;
- (NSString *)stringForObjectValue:(id)obj;
- (NSRelativeDateTimeFormatterStyle)dateTimeStyle;
- (void)setDateTimeStyle:
    (NSRelativeDateTimeFormatterStyle)dateTimeStyle;
- (NSRelativeDateTimeFormatterUnitsStyle)unitsStyle;
- (void)setUnitsStyle:
    (NSRelativeDateTimeFormatterUnitsStyle)unitsStyle;
- (NSInteger)formattingContext;
- (void)setFormattingContext:(NSInteger)formattingContext;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
- (NSCalendar *)calendar;
- (void)setCalendar:(NSCalendar *)calendar;
@end

// Host Foundation class. Default units style is
// positional ("1:02:03"); abbreviated, short, full,
// spell-out and brief reshape the same duration.
// Approximation reads "About ...", time-remaining
// appends " remaining". Nil dates and components format
// to nil; stringForObjectValue: takes NSDateComponents
// only, other classes answer nil.
typedef NSInteger NSDateComponentsFormatterUnitsStyle;
enum {
    NSDateComponentsFormatterUnitsStylePositional = 0,
    NSDateComponentsFormatterUnitsStyleAbbreviated = 1,
    NSDateComponentsFormatterUnitsStyleShort = 2,
    NSDateComponentsFormatterUnitsStyleFull = 3,
    NSDateComponentsFormatterUnitsStyleSpellOut = 4,
    NSDateComponentsFormatterUnitsStyleBrief = 5,
};
typedef NSUInteger NSDateComponentsFormatterZeroFormattingBehavior;
enum {
    NSDateComponentsFormatterZeroFormattingBehaviorNone = 0,
    NSDateComponentsFormatterZeroFormattingBehaviorDropLeading = 1,
    NSDateComponentsFormatterZeroFormattingBehaviorDropMiddle = 2,
    NSDateComponentsFormatterZeroFormattingBehaviorDropAll = 4,
    NSDateComponentsFormatterZeroFormattingBehaviorDropTrailing = 8,
    NSDateComponentsFormatterZeroFormattingBehaviorPad = 65536,
};
@interface NSDateComponentsFormatter : NSObject
+ (NSString *)localizedStringFromDateComponents:
    (NSDateComponents *)components
    unitsStyle:(NSDateComponentsFormatterUnitsStyle)unitsStyle;
- (NSString *)stringFromDateComponents:
    (NSDateComponents *)components;
- (NSString *)stringFromTimeInterval:(double)timeInterval;
- (NSString *)stringFromDate:(NSDate *)fromDate
                      toDate:(NSDate *)toDate;
- (NSString *)stringForObjectValue:(id)obj;
- (NSDateComponentsFormatterUnitsStyle)unitsStyle;
- (void)setUnitsStyle:
    (NSDateComponentsFormatterUnitsStyle)unitsStyle;
- (NSUInteger)allowedUnits;
- (void)setAllowedUnits:(NSUInteger)allowedUnits;
- (NSDateComponentsFormatterZeroFormattingBehavior)
    zeroFormattingBehavior;
- (void)setZeroFormattingBehavior:
    (NSDateComponentsFormatterZeroFormattingBehavior)behavior;
- (NSInteger)maximumUnitCount;
- (void)setMaximumUnitCount:(NSInteger)maximumUnitCount;
- (BOOL)allowsFractionalUnits;
- (void)setAllowsFractionalUnits:(BOOL)allowsFractionalUnits;
- (BOOL)collapsesLargestUnit;
- (void)setCollapsesLargestUnit:(BOOL)collapsesLargestUnit;
- (BOOL)includesApproximationPhrase;
- (void)setIncludesApproximationPhrase:(BOOL)includes;
- (BOOL)includesTimeRemainingPhrase;
- (void)setIncludesTimeRemainingPhrase:(BOOL)includes;
- (NSDate *)referenceDate;
- (void)setReferenceDate:(NSDate *)referenceDate;
- (NSCalendar *)calendar;
- (void)setCalendar:(NSCalendar *)calendar;
- (NSInteger)formattingContext;
- (void)setFormattingContext:(NSInteger)formattingContext;
@end

// Host Foundation class. English joins with the Oxford
// comma ("a, b, and c"); other locales reshape the
// conjunction and drop it. Items read through
// itemFormatter when set, else by description.
// stringForObjectValue: takes an NSArray only, nil and
// other classes answer nil; joining nil strings is "".
@class NSFormatter;
@interface NSListFormatter : NSObject
+ (NSString *)localizedStringByJoiningStrings:
    (NSArray *)strings;
- (NSString *)stringFromItems:(NSArray *)items;
- (NSString *)stringForObjectValue:(id)obj;
- (NSFormatter *)itemFormatter;
- (void)setItemFormatter:(NSFormatter *)itemFormatter;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
@end

// Host Foundation classes. Styles: 0 default and
// 2 medium read given then family (family first, no
// space, in ja/zh; family first with a space in
// ko/vi/hu), 1 short reads nickname or given plus the
// family initial, 3 long reads prefix, given, quoted
// nickname, middle, family, suffix, 4 abbreviated
// reads initials. Phonetic formatting reads the
// phonetic representation when present. Nil and
// non-components answers are nil; parsing an empty
// string is nil.
@class NSAttributedString;
@interface NSPersonNameComponents : NSObject
- (NSString *)givenName;
- (void)setGivenName:(NSString *)givenName;
- (NSString *)familyName;
- (void)setFamilyName:(NSString *)familyName;
- (NSString *)middleName;
- (void)setMiddleName:(NSString *)middleName;
- (NSString *)namePrefix;
- (void)setNamePrefix:(NSString *)namePrefix;
- (NSString *)nameSuffix;
- (void)setNameSuffix:(NSString *)nameSuffix;
- (NSString *)nickname;
- (void)setNickname:(NSString *)nickname;
- (NSPersonNameComponents *)phoneticRepresentation;
- (void)setPhoneticRepresentation:
    (NSPersonNameComponents *)phoneticRepresentation;
@end

@interface NSPersonNameComponentsFormatter : NSObject
+ (NSString *)localizedStringFromPersonNameComponents:
    (NSPersonNameComponents *)components
    style:(NSInteger)style options:(NSUInteger)options;
- (NSString *)stringFromPersonNameComponents:
    (NSPersonNameComponents *)components;
- (NSAttributedString *)annotatedStringFromPersonNameComponents:
    (NSPersonNameComponents *)components;
- (NSPersonNameComponents *)personNameComponentsFromString:
    (NSString *)string;
- (NSString *)stringForObjectValue:(id)obj;
- (NSInteger)style;
- (void)setStyle:(NSInteger)style;
- (BOOL)isPhonetic;
- (void)setPhonetic:(BOOL)phonetic;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
@end

// Host Foundation class. Units: 0 joule, 1 kilojoule,
// 2 calorie, 3 kilocalorie. Unit styles: 1 short and
// 2 medium (default) read the symbol, 3 long reads the
// word, singular at exactly one. Food energy always
// reads in Calories; other energy reads joules under a
// kilojoule and kilojoules at and above.
// stringForObjectValue: takes an NSNumber of joules
// only, nil and other classes answer nil; parsing via
// getObjectValue:forString:errorDescription: is
// unsupported and answers NO with an error description.
@class NSNumberFormatter;
@interface NSEnergyFormatter : NSObject
- (NSString *)stringFromJoules:(double)joules;
- (NSString *)stringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromJoules:(double)joules
    usedUnit:(NSInteger *)usedUnit;
- (NSString *)stringForObjectValue:(id)obj;
- (BOOL)getObjectValue:(id *)obj
    forString:(NSString *)string
    errorDescription:(NSString **)error;
- (NSNumberFormatter *)numberFormatter;
- (void)setNumberFormatter:(NSNumberFormatter *)formatter;
- (BOOL)isForFoodEnergyUse;
- (void)setForFoodEnergyUse:(BOOL)forFoodEnergyUse;
- (NSInteger)unitStyle;
- (void)setUnitStyle:(NSInteger)unitStyle;
@end

// Host Foundation class. Units: 0 gram, 1 kilogram,
// 2 ounce, 3 pound, 4 stone. Unit styles: 1 short and
// 2 medium (default) read the symbol, 3 long reads the
// word, singular at exactly one. Person mass reads in
// pounds; other mass reads grams under a kilogram and
// kilograms at and above. stringForObjectValue: takes
// an NSNumber of kilograms only, nil and other classes
// answer nil; parsing via
// getObjectValue:forString:errorDescription: is
// unsupported and answers NO with an error description.
@interface NSMassFormatter : NSObject
- (NSString *)stringFromKilograms:(double)kilograms;
- (NSString *)stringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromKilograms:(double)kilograms
    usedUnit:(NSInteger *)usedUnit;
- (NSString *)stringForObjectValue:(id)obj;
- (BOOL)getObjectValue:(id *)obj
    forString:(NSString *)string
    errorDescription:(NSString **)error;
- (NSNumberFormatter *)numberFormatter;
- (void)setNumberFormatter:(NSNumberFormatter *)formatter;
- (BOOL)isForPersonMassUse;
- (void)setForPersonMassUse:(BOOL)forPersonMassUse;
- (NSInteger)unitStyle;
- (void)setUnitStyle:(NSInteger)unitStyle;
@end

// Host Foundation class. Units: 0 millimeter,
// 1 centimeter, 2 meter, 3 kilometer, 4 inch, 5 foot,
// 6 yard, 7 mile. Unit styles: 1 short and 2 medium
// (default) read the symbol, 3 long reads the word,
// singular at exactly one. Person height reads feet and
// whole inches; other length reads millimeters under a
// centimeter, centimeters under a meter, meters under a
// kilometer, kilometers at and above. stringForObjectValue:
// takes an NSNumber of meters only, nil and other classes
// answer nil; parsing via
// getObjectValue:forString:errorDescription: is
// unsupported and answers NO with an error description.
@interface NSLengthFormatter : NSObject
- (NSString *)stringFromMeters:(double)meters;
- (NSString *)stringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromValue:(double)value
    unit:(NSInteger)unit;
- (NSString *)unitStringFromMeters:(double)meters
    usedUnit:(NSInteger *)usedUnit;
- (NSString *)stringForObjectValue:(id)obj;
- (BOOL)getObjectValue:(id *)obj
    forString:(NSString *)string
    errorDescription:(NSString **)error;
- (NSNumberFormatter *)numberFormatter;
- (void)setNumberFormatter:(NSNumberFormatter *)formatter;
- (BOOL)isForPersonHeightUse;
- (void)setForPersonHeightUse:(BOOL)forPersonHeightUse;
- (NSInteger)unitStyle;
- (void)setUnitStyle:(NSInteger)unitStyle;
@end

// Host Foundation class. The matrix maps a point as
// x' = m11*x + m21*y + tX, y' = m12*x + m22*y + tY.
// appendTransform: applies its argument after the
// receiver, prependTransform: before it. The
// translate/rotate/scale conveniences prepend, like
// AppKit context operations, so translate then rotate
// turns around the translated origin. invert leaves a
// singular matrix unchanged. transformSize: ignores
// translation and keeps the sign. concat and set fold
// into the current AppKit context; there is none here,
// so they change nothing.
typedef struct _NSPoint {
    double x;
    double y;
} NSPoint;

typedef struct _NSSize {
    double width;
    double height;
} NSSize;

typedef struct _NSAffineTransformStruct {
    double m11;
    double m12;
    double m21;
    double m22;
    double tX;
    double tY;
} NSAffineTransformStruct;

@interface NSAffineTransform : NSObject
+ (NSAffineTransform *)transform;
- (id)initWithTransform:(NSAffineTransform *)transform;
- (NSAffineTransformStruct)transformStruct;
- (void)setTransformStruct:(NSAffineTransformStruct)transformStruct;
- (void)translateXBy:(double)deltaX yBy:(double)deltaY;
- (void)rotateByDegrees:(double)angle;
- (void)rotateByRadians:(double)angle;
- (void)scaleBy:(double)scale;
- (void)scaleXBy:(double)scaleX yBy:(double)scaleY;
- (void)invert;
- (void)appendTransform:(NSAffineTransform *)transform;
- (void)prependTransform:(NSAffineTransform *)transform;
- (NSPoint)transformPoint:(NSPoint)point;
- (NSSize)transformSize:(NSSize)size;
- (void)concat;
- (void)set;
@end

// Host Foundation class. The registry hands out one
// shared instance per builtin name (negate boolean,
// is-nil, is-not-nil, unarchive, keyed unarchive,
// secure unarchive); a custom registration under a
// builtin name shadows it until a nil registration
// removes it and the builtin resurfaces. The base
// transformedValue: raises, and reverseTransformedValue:
// raises unless the transformer allows reverse
// transformation. Negate reads boolValue, so nil
// negates to YES; is-nil answers NO for NSNull. The
// unarchive family rides the keyed archiver both ways,
// nil staying nil. Builtins share the host class, so
// +allowsReverseTransformation and +transformedValueClass
// on NSValueTransformer answer the base values.
// Host Foundation classes. NSLock is non-recursive:
// tryLock on a held lock answers NO, lockBeforeDate:
// on a free lock acquires even past the deadline and
// on a held lock times out NO. NSRecursiveLock counts
// nested locks from the same thread, tryLock included.
// NSCondition wait/waitUntilDate: require holding the
// lock and keep it; with no signaler inside one send
// waitUntilDate: times out NO. NSConditionLock gates
// on its integer condition: tryLockWhenCondition: and
// lockWhenCondition:beforeDate: answer NO on mismatch
// without locking, unlockWithCondition: sets the next
// condition. name defaults nil on all four and
// setName:nil clears it. A nil or non-date deadline
// raises NSInvalidArgumentException on the host.
// Host Foundation classes. NSHashTable duplicate
// equal adds keep count and first instance, nil
// contains/member answer NO/nil, nil add/remove
// raise NSInvalidArgumentException on host, set
// algebra through ObjC and Swift spellings.
// NSMapTable overwrite keeps count, nil object
// removes, nil key raises. NSPointerArray NULL
// slots count, allObjects skips them, compact
// drops them, setCount: pads/truncates, range
// errors raise NSRangeException on host.
// Host Foundation classes. NSPipe queues bytes from
// its write handle to its read handle in order; one
// handle instance per end, distinct descriptors.
// Closing the writer drains then EOF; closing the
// reader makes writes fail. Wrong-direction and
// seek/truncate/offset on a pipe raise
// NSFileHandleOperationException on the host; the
// modern error spellings answer NO/nil. An empty
// queue with the writer open answers empty instead
// of blocking. nil/non-data writeData: raises
// NSInvalidArgumentException on the host.
@interface NSFileHandle : NSObject
+ (instancetype)fileHandleWithStandardInput;
+ (instancetype)fileHandleWithStandardOutput;
+ (instancetype)fileHandleWithStandardError;
+ (instancetype)fileHandleWithNullDevice;
- (int)fileDescriptor;
- (NSData *)readDataToEndOfFile;
- (NSData *)readDataOfLength:(NSUInteger)length;
- (NSData *)availableData;
- (void)writeData:(NSData *)data;
- (unsigned long long)offsetInFile;
- (void)seekToFileOffset:(unsigned long long)offset;
- (unsigned long long)seekToEndOfFile;
- (void)truncateFileAtOffset:(unsigned long long)offset;
- (void)closeFile;
- (void)synchronizeFile;
- (NSData *)readDataUpToLength:(NSUInteger)length
                         error:(NSError **)error;
- (NSData *)readDataToEndOfFileAndReturnError:(NSError **)error;
- (BOOL)writeData:(NSData *)data error:(NSError **)error;
- (BOOL)closeAndReturnError:(NSError **)error;
- (BOOL)seekToOffset:(unsigned long long)offset
               error:(NSError **)error;
- (BOOL)truncateAtOffset:(unsigned long long)offset
                   error:(NSError **)error;
@end
@interface NSPipe : NSObject
+ (instancetype)pipe;
- (NSFileHandle *)fileHandleForReading;
- (NSFileHandle *)fileHandleForWriting;
@end
// Host Foundation classes. NSDataDetector is an
// NSRegularExpression subclass: the inherited matching
// selectors answer NSTextCheckingResult values from a
// detector scan (link, phone number, date, address,
// transit) instead of a pattern. Unsupported checking
// type bits are masked out; a mask with no supported
// bit fails creation (nil, plus an NSCocoaErrorDomain
// error through error:). checkingTypes reports the
// supported subset. A nil or non-string match argument
// raises NSInvalidArgumentException on the host; a
// range past the end raises NSRangeException.
@class NSDate;
@class NSURL;
typedef unsigned long long NSTextCheckingTypes;
enum {
    NSTextCheckingTypeOrthography = 1 << 0,
    NSTextCheckingTypeSpelling = 1 << 1,
    NSTextCheckingTypeGrammar = 1 << 2,
    NSTextCheckingTypeDate = 1 << 3,
    NSTextCheckingTypeAddress = 1 << 4,
    NSTextCheckingTypeLink = 1 << 5,
    NSTextCheckingTypeQuote = 1 << 6,
    NSTextCheckingTypeDash = 1 << 7,
    NSTextCheckingTypeReplacement = 1 << 8,
    NSTextCheckingTypeCorrection = 1 << 9,
    NSTextCheckingTypeRegularExpression = 1 << 10,
    NSTextCheckingTypePhoneNumber = 1 << 11,
    NSTextCheckingTypeTransitInformation = 1 << 12,
};
#define NSTextCheckingAllSystemTypes \
    ((NSTextCheckingTypes)0xFFFFFFFFULL)
@interface NSTextCheckingResult : NSObject
- (NSRange)range;
- (NSUInteger)resultType;
- (NSUInteger)numberOfRanges;
- (NSRange)rangeAtIndex:(NSUInteger)index;
- (NSRange)rangeWithName:(NSString *)name;
- (id)regularExpression;
- (NSString *)replacementString;
- (NSDate *)date;
- (double)duration;
- (id)timeZone;
- (NSURL *)URL;
- (NSString *)phoneNumber;
- (NSDictionary *)addressComponents;
- (NSDictionary *)components;
@end
@interface NSRegularExpression : NSObject
+ (NSRegularExpression *)regularExpressionWithPattern:(NSString *)pattern
    options:(NSUInteger)options error:(NSError **)error;
+ (NSString *)escapedPatternForString:(NSString *)string;
+ (NSString *)escapedTemplateForString:(NSString *)string;
- (id)initWithPattern:(NSString *)pattern
    options:(NSUInteger)options error:(NSError **)error;
- (NSString *)pattern;
- (NSUInteger)options;
- (NSUInteger)numberOfCaptureGroups;
- (NSArray *)matchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSTextCheckingResult *)firstMatchInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSUInteger)numberOfMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSRange)rangeOfFirstMatchInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSString *)stringByReplacingMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range
    withTemplate:(NSString *)templateString;
- (NSUInteger)replaceMatchesInString:(NSMutableString *)string
    options:(NSUInteger)options range:(NSRange)range
    withTemplate:(NSString *)templateString;
- (void)enumerateMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range
    usingBlock:(id)block;
- (NSString *)replacementStringForResult:(NSTextCheckingResult *)result
    inString:(NSString *)string offset:(NSInteger)offset
    template:(NSString *)templateString;
@end
@interface NSDataDetector : NSRegularExpression
+ (instancetype)dataDetectorWithTypes:(NSTextCheckingTypes)types
    error:(NSError **)error;
- (id)initWithTypes:(NSTextCheckingTypes)types
    error:(NSError **)error;
- (id)initWithTypes:(NSTextCheckingTypes)types;
- (NSTextCheckingTypes)checkingTypes;
@end
// Host Foundation class. NSOrthography carries a
// dominant ISO 15924 script code plus a language map
// (script -> languages in prevalence order). Script
// codes canonicalize to title case, the dominant script
// leads allScripts/allLanguages, an unknown script
// answers nil from languagesForScript: and
// dominantLanguageForScript:, and a dominant script
// outside the map has no dominantLanguage.
// defaultOrthographyForLanguage: maps a language tag to
// its usual script (explicit script subtag wins,
// zh-Hant/zh-TW/zh-HK/zh-MO are Hant, unknown languages
// fall back to Latn). Nil or wrong-type arguments raise
// NSInvalidArgumentException on the host. Plain init is
// the English Latin orthography. Equality and hash
// follow dominant script plus language map; keyed
// archiving round-trips both.
@interface NSOrthography : NSObject
+ (instancetype)orthographyWithDominantScript:(NSString *)dominantScript
    languageMap:(NSDictionary *)languageMap;
+ (instancetype)defaultOrthographyForLanguage:(NSString *)language;
+ (BOOL)supportsSecureCoding;
- (id)initWithDominantScript:(NSString *)dominantScript
    languageMap:(NSDictionary *)languageMap;
- (NSString *)dominantScript;
- (NSDictionary *)languageMap;
- (NSString *)dominantLanguage;
- (NSArray *)allScripts;
- (NSArray *)allLanguages;
- (NSArray *)languagesForScript:(NSString *)script;
- (NSString *)dominantLanguageForScript:(NSString *)script;
@end
// Host Foundation class. NSLinguisticTagger tags text
// under the seven documented schemes (token type,
// lexical class, name type, name type or lexical class,
// lemma, language, script) at word, sentence, paragraph
// or document unit. The scheme must be one specified at
// initialization; omit options drop word, punctuation,
// whitespace or other tokens and JoinNames merges
// consecutive names. Dominant language reads script first
// (Cyrillic Russian unless Ukrainian letters, kana
// Japanese, Hangul Korean, Han Chinese), then Latin
// stopword evidence; nil when the text has no letters.
// Nil or wrong-type arguments and unknown schemes raise
// NSInvalidArgumentException on the host, an index or
// range past the string end NSRangeException. The
// orthography answers the set one, else the default
// orthography of the string's dominant language.
typedef NSUInteger NSLinguisticTaggerUnit;
enum {
    NSLinguisticTaggerUnitWord = 0,
    NSLinguisticTaggerUnitSentence = 1,
    NSLinguisticTaggerUnitParagraph = 2,
    NSLinguisticTaggerUnitDocument = 3,
};
typedef NSUInteger NSLinguisticTaggerOptions;
enum {
    NSLinguisticTaggerOmitWords = 1 << 0,
    NSLinguisticTaggerOmitPunctuation = 1 << 1,
    NSLinguisticTaggerOmitWhitespace = 1 << 2,
    NSLinguisticTaggerOmitOther = 1 << 3,
    NSLinguisticTaggerJoinNames = 1 << 4,
};
#define NSLinguisticTagSchemeTokenType @"NSLinguisticTagSchemeTokenType"
#define NSLinguisticTagSchemeLexicalClass @"NSLinguisticTagSchemeLexicalClass"
#define NSLinguisticTagSchemeNameType @"NSLinguisticTagSchemeNameType"
#define NSLinguisticTagSchemeNameTypeOrLexicalClass @"NSLinguisticTagSchemeNameTypeOrLexicalClass"
#define NSLinguisticTagSchemeLemma @"NSLinguisticTagSchemeLemma"
#define NSLinguisticTagSchemeLanguage @"NSLinguisticTagSchemeLanguage"
#define NSLinguisticTagSchemeScript @"NSLinguisticTagSchemeScript"
@interface NSLinguisticTagger : NSObject
+ (NSArray *)availableTagSchemesForLanguage:(NSString *)language;
+ (NSArray *)availableTagSchemesForUnit:(NSLinguisticTaggerUnit)unit
    language:(NSString *)language;
+ (NSString *)dominantLanguageForString:(NSString *)string;
+ (void)enumerateTagsForString:(NSString *)string
    range:(NSRange)range unit:(NSLinguisticTaggerUnit)unit
    scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    orthography:(NSOrthography *)orthography
    usingBlock:(id)block;
+ (NSString *)tagForString:(NSString *)string
    atIndex:(NSUInteger)index unit:(NSLinguisticTaggerUnit)unit
    scheme:(NSString *)scheme
    orthography:(NSOrthography *)orthography
    tokenRange:(NSRange *)tokenRange;
+ (NSArray *)tagsForString:(NSString *)string
    range:(NSRange)range unit:(NSLinguisticTaggerUnit)unit
    scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    orthography:(NSOrthography *)orthography
    tokenRanges:(NSArray **)tokenRanges;
- (id)initWithTagSchemes:(NSArray *)tagSchemes
    options:(NSLinguisticTaggerOptions)options;
- (NSArray *)tagSchemes;
- (NSString *)string;
- (void)setString:(NSString *)string;
- (NSOrthography *)orthography;
- (void)setOrthography:(NSOrthography *)orthography;
- (void)setOrthography:(NSOrthography *)orthography
    range:(NSRange)range;
- (NSString *)dominantLanguage;
- (NSString *)tagAtIndex:(NSUInteger)index
    scheme:(NSString *)scheme tokenRange:(NSRange *)tokenRange;
- (NSString *)tagAtIndex:(NSUInteger)index
    unit:(NSLinguisticTaggerUnit)unit scheme:(NSString *)scheme
    tokenRange:(NSRange *)tokenRange;
- (NSString *)tagAtIndex:(NSUInteger)index
    scheme:(NSString *)scheme tokenRange:(NSRange *)tokenRange
    sentenceRange:(NSRange *)sentenceRange;
- (NSArray *)tagsInRange:(NSRange)range scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    tokenRanges:(NSArray **)tokenRanges;
- (NSArray *)tagsInRange:(NSRange)range
    unit:(NSLinguisticTaggerUnit)unit scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    tokenRanges:(NSArray **)tokenRanges;
- (void)enumerateTagsInRange:(NSRange)range
    scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    usingBlock:(id)block;
- (void)enumerateTagsInRange:(NSRange)range
    unit:(NSLinguisticTaggerUnit)unit scheme:(NSString *)scheme
    options:(NSLinguisticTaggerOptions)options
    usingBlock:(id)block;
- (NSArray *)possibleTagsAtIndex:(NSUInteger)index
    scheme:(NSString *)scheme tokenRange:(NSRange *)tokenRange
    sentenceRange:(NSRange *)sentenceRange
    scores:(NSArray **)scores;
- (NSRange)sentenceRangeForRange:(NSRange)range;
- (NSRange)tokenRangeAtIndex:(NSUInteger)index
    unit:(NSLinguisticTaggerUnit)unit;
- (NSOrthography *)orthographyAtIndex:(NSUInteger)index
    effectiveRange:(NSRange *)effectiveRange;
- (void)stringEditedInRange:(NSRange)range
    changeInLength:(NSInteger)delta;
@end
// Host Foundation class. NSXMLParser is a SAX parser: the
// delegate receives document, element (with namespace
// processing and prefix-mapping reports when enabled),
// character, CDATA, comment, processing-instruction and
// DTD declaration events in document order, with the
// parser line/column and DOCTYPE public/system IDs set
// during each callback. Internal entities expand as
// content, DTD attribute defaults apply, external entities
// resolve through the delegate or load under the external
// entity policy and allowed URL set. Well-formedness
// errors stop the parse: parse answers NO, parserError is
// in NSXMLParserErrorDomain and the delegate receives
// parser:parseErrorOccurred:. abortParsing from a callback
// stops delivery with error 512. Nil or wrong-type
// initializer arguments raise NSInvalidArgumentException
// on the host; an unloadable contents URL answers nil.
#define NSXMLParserErrorDomain @"NSXMLParserErrorDomain"
typedef NSInteger NSXMLParserExternalEntityResolvingPolicy;
enum {
    NSXMLParserResolveExternalEntitiesNever = 0,
    NSXMLParserResolveExternalEntitiesNoNetwork = 1,
    NSXMLParserResolveExternalEntitiesSameOriginOnly = 2,
    NSXMLParserResolveExternalEntitiesAlways = 3,
};
typedef NSInteger NSXMLParserError;
enum {
    NSXMLParserInternalError = 1,
    NSXMLParserDocumentStartError = 3,
    NSXMLParserEmptyDocumentError = 4,
    NSXMLParserPrematureDocumentEndError = 5,
    NSXMLParserInvalidCharacterError = 9,
    NSXMLParserAttributeRedefinedError = 38,
    NSXMLParserTagNameMismatchError = 76,
    NSXMLParserUnfinishedTagError = 77,
    NSXMLParserDelegateAbortedParseError = 512,
};
@class NSXMLParser;
@protocol NSXMLParserDelegate
@optional
- (void)parserDidStartDocument:(NSXMLParser *)parser;
- (void)parserDidEndDocument:(NSXMLParser *)parser;
- (void)parser:(NSXMLParser *)parser
    didStartElement:(NSString *)elementName
    namespaceURI:(NSString *)namespaceURI
    qualifiedName:(NSString *)qName
    attributes:(NSDictionary *)attributeDict;
- (void)parser:(NSXMLParser *)parser
    didEndElement:(NSString *)elementName
    namespaceURI:(NSString *)namespaceURI
    qualifiedName:(NSString *)qName;
- (void)parser:(NSXMLParser *)parser
    didStartMappingPrefix:(NSString *)prefix
    toURI:(NSString *)namespaceURI;
- (void)parser:(NSXMLParser *)parser
    didEndMappingPrefix:(NSString *)prefix;
- (void)parser:(NSXMLParser *)parser
    foundCharacters:(NSString *)string;
- (void)parser:(NSXMLParser *)parser
    foundIgnorableWhitespace:(NSString *)whitespaceString;
- (void)parser:(NSXMLParser *)parser
    foundComment:(NSString *)comment;
- (void)parser:(NSXMLParser *)parser
    foundCDATA:(NSData *)CDATABlock;
- (void)parser:(NSXMLParser *)parser
    foundProcessingInstructionWithTarget:(NSString *)target
    data:(NSString *)data;
- (void)parser:(NSXMLParser *)parser
    foundElementDeclarationWithName:(NSString *)elementName
    model:(NSString *)model;
- (void)parser:(NSXMLParser *)parser
    foundAttributeDeclarationWithName:(NSString *)attributeName
    forElement:(NSString *)elementName
    type:(NSString *)type
    defaultValue:(NSString *)defaultValue;
- (void)parser:(NSXMLParser *)parser
    foundInternalEntityDeclarationWithName:(NSString *)name
    value:(NSString *)value;
- (void)parser:(NSXMLParser *)parser
    foundExternalEntityDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID;
- (void)parser:(NSXMLParser *)parser
    foundUnparsedEntityDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID
    notationName:(NSString *)notationName;
- (void)parser:(NSXMLParser *)parser
    foundNotationDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID;
- (NSData *)parser:(NSXMLParser *)parser
    resolveExternalEntityName:(NSString *)name
    systemID:(NSString *)systemID;
- (void)parser:(NSXMLParser *)parser
    parseErrorOccurred:(NSError *)parseError;
- (void)parser:(NSXMLParser *)parser
    validationErrorOccurred:(NSError *)validationError;
@end
@interface NSXMLParser : NSObject
- (id)initWithData:(NSData *)data;
- (id)initWithContentsOfURL:(id)url;
- (id)initWithStream:(id)stream;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)shouldProcessNamespaces;
- (void)setShouldProcessNamespaces:(BOOL)flag;
- (BOOL)shouldReportNamespacePrefixes;
- (void)setShouldReportNamespacePrefixes:(BOOL)flag;
- (BOOL)shouldResolveExternalEntities;
- (void)setShouldResolveExternalEntities:(BOOL)flag;
- (id)allowedExternalEntityURLs;
- (void)setAllowedExternalEntityURLs:(id)urls;
- (NSXMLParserExternalEntityResolvingPolicy)
    externalEntityResolvingPolicy;
- (void)setExternalEntityResolvingPolicy:
    (NSXMLParserExternalEntityResolvingPolicy)policy;
- (BOOL)parse;
- (void)abortParsing;
- (NSError *)parserError;
- (NSInteger)lineNumber;
- (NSInteger)columnNumber;
- (NSString *)publicID;
- (NSString *)systemID;
@end
// Host Foundation class. NSFileWrapper is a regular file,
// a directory of child wrappers keyed by filename, or a
// symbolic link. Plain init is an empty directory. Adding
// a child uniquifies its key ("note.txt", "note 2.txt")
// and answers the key used; adding to a non-directory or
// creating a cycle raises NSInvalidArgumentException on
// the host. fileAttributes carries the stored attributes
// plus NSFileType and, for regular files, NSFileSize.
// Writing honors the atomic and name-updating options
// inside the app sandbox; reading a missing URL answers
// nil with an NSCocoaErrorDomain 260 error. The
// serialized representation round-trips the whole tree
// with names and attributes; foreign data answers nil.
typedef NSUInteger NSFileWrapperReadingOptions;
enum {
    NSFileWrapperReadingImmediate = 1 << 0,
    NSFileWrapperReadingWithoutMapping = 1 << 1,
};
typedef NSUInteger NSFileWrapperWritingOptions;
enum {
    NSFileWrapperWritingAtomic = 1 << 0,
    NSFileWrapperWritingWithNameUpdating = 1 << 1,
};
@interface NSFileWrapper : NSObject
- (id)initRegularFileWithContents:(NSData *)contents;
- (id)initDirectoryWithFileWrappers:(NSDictionary *)children;
- (id)initSymbolicLinkWithDestination:(NSString *)destination;
- (id)initSymbolicLinkWithDestinationURL:(id)destinationURL;
- (id)initWithURL:(id)url
    options:(NSFileWrapperReadingOptions)options
    error:(NSError **)error;
- (id)initWithPath:(NSString *)path;
- (id)initWithSerializedRepresentation:(NSData *)data;
- (BOOL)isRegularFile;
- (BOOL)isDirectory;
- (BOOL)isSymbolicLink;
- (NSString *)preferredFilename;
- (void)setPreferredFilename:(NSString *)name;
- (NSString *)filename;
- (void)setFilename:(NSString *)name;
- (NSDictionary *)fileAttributes;
- (void)setFileAttributes:(NSDictionary *)attributes;
- (NSData *)regularFileContents;
- (NSDictionary *)fileWrappers;
- (NSString *)symbolicLinkDestination;
- (id)symbolicLinkDestinationURL;
- (NSString *)addFileWrapper:(NSFileWrapper *)child;
- (NSString *)addRegularFileWithContents:(NSData *)contents
    preferredFilename:(NSString *)name;
- (NSString *)addSymbolicLinkWithDestination:(NSString *)destination
    preferredFilename:(NSString *)name;
- (NSString *)addSymbolicLinkWithDestinationURL:(id)destinationURL
    preferredFilename:(NSString *)name;
- (NSString *)addFileWithPath:(NSString *)path;
- (void)removeFileWrapper:(NSFileWrapper *)child;
- (NSString *)keyForFileWrapper:(NSFileWrapper *)child;
- (BOOL)writeToURL:(id)url
    options:(NSFileWrapperWritingOptions)options
    originalContentsURL:(id)originalContentsURL
    error:(NSError **)error;
- (BOOL)readFromURL:(id)url
    options:(NSFileWrapperReadingOptions)options
    error:(NSError **)error;
- (BOOL)matchesContentsOfURL:(id)url;
- (BOOL)writeToFile:(NSString *)path
    atomically:(BOOL)atomic
    updateFilenames:(BOOL)updateFilenames;
- (BOOL)needsToBeUpdatedFromPath:(NSString *)path;
- (BOOL)updateFromPath:(NSString *)path;
- (NSData *)serializedRepresentation;
@end
// Host Foundation classes. NSStream is the abstract
// base of NSInputStream and NSOutputStream over data,
// sandbox files, memory, a caller buffer, a bound pair
// and a host connection. A stream starts not open; open
// creates and truncates a non-append file output once
// and errors (status error, NSCocoaErrorDomain) on a
// missing input file. Reads and writes on an unopened,
// closed or errored stream answer -1 with streamError
// set; end of input answers 0 and moves the status to
// at-end. Buffer and bound writes answer short counts
// at capacity. NSStreamDataWrittenToMemoryStreamKey
// answers the memory copy; NSStreamFileCurrentOffsetKey
// reads the file offset and seeks file and data input.
// Delegate stream:handleEvent: events queue only for a
// stream scheduled in a run loop. Nil or wrong-type
// initializer arguments raise
// NSInvalidArgumentException on the host; a non-file URL
// answers nil.
typedef NSUInteger NSStreamStatus;
enum {
    NSStreamStatusNotOpen = 0,
    NSStreamStatusOpening = 1,
    NSStreamStatusOpen = 2,
    NSStreamStatusReading = 3,
    NSStreamStatusWriting = 4,
    NSStreamStatusAtEnd = 5,
    NSStreamStatusClosed = 6,
    NSStreamStatusError = 7,
};
typedef NSUInteger NSStreamEvent;
enum {
    NSStreamEventNone = 0,
    NSStreamEventOpenCompleted = 1 << 0,
    NSStreamEventHasBytesAvailable = 1 << 1,
    NSStreamEventHasSpaceAvailable = 1 << 2,
    NSStreamEventErrorOccurred = 1 << 3,
    NSStreamEventEndEncountered = 1 << 4,
};
#define NSStreamDataWrittenToMemoryStreamKey \
    @"NSStreamDataWrittenToMemoryStreamKey"
#define NSStreamFileCurrentOffsetKey \
    @"NSStreamFileCurrentOffsetKey"
#define NSStreamNetworkServiceType @"NSStreamNetworkServiceType"
@class NSStream;
@protocol NSStreamDelegate
- (void)stream:(NSStream *)stream
    handleEvent:(NSStreamEvent)event;
@end
@interface NSStream : NSObject
+ (void)getStreamsToHostWithName:(NSString *)hostName
    port:(NSInteger)port
    inputStream:(NSStream **)inputStream
    outputStream:(NSStream **)outputStream;
+ (void)getBoundStreamsWithBufferSize:(NSUInteger)bufferSize
    inputStream:(NSStream **)inputStream
    outputStream:(NSStream **)outputStream;
- (void)open;
- (void)close;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)scheduleInRunLoop:(id)runLoop forMode:(NSString *)mode;
- (void)removeFromRunLoop:(id)runLoop forMode:(NSString *)mode;
- (id)propertyForKey:(NSString *)key;
- (BOOL)setProperty:(id)property forKey:(NSString *)key;
- (NSStreamStatus)streamStatus;
- (NSError *)streamError;
@end
@interface NSInputStream : NSStream
+ (id)inputStreamWithData:(NSData *)data;
+ (id)inputStreamWithFileAtPath:(NSString *)path;
+ (id)inputStreamWithURL:(id)url;
- (id)initWithData:(NSData *)data;
- (id)initWithFileAtPath:(NSString *)path;
- (id)initWithURL:(id)url;
- (NSInteger)read:(unsigned char *)buffer
    maxLength:(NSUInteger)length;
- (BOOL)getBuffer:(unsigned char **)buffer
    length:(NSUInteger *)length;
- (BOOL)hasBytesAvailable;
@end
@interface NSOutputStream : NSStream
+ (id)outputStreamToMemory;
+ (id)outputStreamToFileAtPath:(NSString *)path
    append:(BOOL)shouldAppend;
+ (id)outputStreamToURL:(id)url append:(BOOL)shouldAppend;
+ (id)outputStreamWithURL:(id)url append:(BOOL)shouldAppend;
+ (id)outputStreamToBuffer:(unsigned char *)buffer
    capacity:(NSUInteger)capacity;
- (id)initToMemory;
- (id)initToFileAtPath:(NSString *)path
    append:(BOOL)shouldAppend;
- (id)initToURL:(id)url append:(BOOL)shouldAppend;
- (id)initWithURL:(id)url append:(BOOL)shouldAppend;
- (id)initToBuffer:(unsigned char *)buffer
    capacity:(NSUInteger)capacity;
- (NSInteger)write:(const unsigned char *)buffer
    maxLength:(NSUInteger)length;
- (BOOL)hasSpaceAvailable;
@end
// Host Foundation classes. NSHTTPCookie is created from
// a properties dictionary (name, value and domain or an
// origin URL required; a leading-dot domain matches
// subdomains, otherwise the cookie is host-only) or
// parsed from a Set-Cookie response header, where a
// Domain attribute must domain-match the origin, Max-Age
// wins over Expires, and Secure, HttpOnly, SameSite,
// Comment, Port and Discard are kept. NSHTTPCookieStorage
// replaces and deletes by name/domain/path identity, an
// expired cookie deletes and is never stored, the accept
// policy (always, never, only-from-main-document) gates
// storing, cookiesForURL: matches domain, slash-boundary
// path, secure scheme, port and expiry longest-path
// first, and the shared and group-container storages
// persist non-session cookies in the sandbox. Nil or
// wrong-type arguments raise NSInvalidArgumentException
// on the host.
typedef NSUInteger NSHTTPCookieAcceptPolicy;
enum {
    NSHTTPCookieAcceptPolicyAlways = 0,
    NSHTTPCookieAcceptPolicyNever = 1,
    NSHTTPCookieAcceptPolicyOnlyFromMainDocumentDomain = 2,
};
#define NSHTTPCookieName @"NSHTTPCookieName"
#define NSHTTPCookieValue @"NSHTTPCookieValue"
#define NSHTTPCookieDomain @"NSHTTPCookieDomain"
#define NSHTTPCookiePath @"NSHTTPCookiePath"
#define NSHTTPCookieExpires @"NSHTTPCookieExpires"
#define NSHTTPCookieSecure @"NSHTTPCookieSecure"
#define NSHTTPCookieHTTPOnly @"NSHTTPCookieHTTPOnly"
#define NSHTTPCookieSameSitePolicy @"NSHTTPCookieSameSitePolicy"
#define NSHTTPCookieComment @"NSHTTPCookieComment"
#define NSHTTPCookieCommentURL @"NSHTTPCookieCommentURL"
#define NSHTTPCookiePort @"NSHTTPCookiePort"
#define NSHTTPCookieVersion @"NSHTTPCookieVersion"
#define NSHTTPCookieOriginURL @"NSHTTPCookieOriginURL"
#define NSHTTPCookieManagerCookiesChangedNotification \
    @"NSHTTPCookieManagerCookiesChangedNotification"
@class NSDate;
@class NSURL;
@interface NSHTTPCookie : NSObject
+ (id)cookieWithProperties:(NSDictionary *)properties;
+ (NSArray *)cookiesWithResponseHeaderFields:(NSDictionary *)fields
    forURL:(NSURL *)url;
+ (NSDictionary *)requestHeaderFieldsWithCookies:(NSArray *)cookies;
- (id)initWithProperties:(NSDictionary *)properties;
- (NSDictionary *)properties;
- (NSString *)name;
- (NSString *)value;
- (NSString *)domain;
- (NSString *)path;
- (NSDate *)expiresDate;
- (BOOL)isSecure;
- (BOOL)secure;
- (BOOL)isHTTPOnly;
- (BOOL)HTTPOnly;
- (BOOL)isSessionOnly;
- (BOOL)sessionOnly;
- (NSString *)sameSitePolicy;
- (NSUInteger)version;
- (NSString *)comment;
- (NSURL *)commentURL;
- (NSArray *)portList;
@end
@interface NSHTTPCookieStorage : NSObject
+ (id)sharedHTTPCookieStorage;
+ (id)sharedCookieStorageForGroupContainerIdentifier:(NSString *)identifier;
- (NSArray *)cookies;
- (NSArray *)cookiesForURL:(NSURL *)url;
- (void)setCookie:(NSHTTPCookie *)cookie;
- (void)setCookies:(NSArray *)cookies forURL:(NSURL *)url
    mainDocumentURL:(NSURL *)mainDocumentURL;
- (void)deleteCookie:(NSHTTPCookie *)cookie;
- (void)removeCookiesSinceDate:(NSDate *)date;
- (NSHTTPCookieAcceptPolicy)cookieAcceptPolicy;
- (void)setCookieAcceptPolicy:(NSHTTPCookieAcceptPolicy)policy;
- (NSArray *)sortedCookiesUsingDescriptors:(NSArray *)descriptors;
- (void)getCookiesForTask:(id)task
    completionHandler:(void (^)(NSArray *cookies))handler;
- (void)storeCookies:(NSArray *)cookies forTask:(id)task;
@end
// NSHost resolves sandbox-safe only: the current host
// (localhost / iphone on 127.0.0.1 and ::1), IP literals
// (inet_aton forms included, IPv6 zones dropped) and the
// local hosts table. An unknown name or an invalid
// address answers nil; a valid address with no local
// name answers a host with no names. Names are
// lowercased, addresses canonical. The host cache is on
// by default, so lookups by any name or address of a
// host answer the same object until flushHostCache or
// setHostCacheEnabled:NO. Nil or wrong-type arguments
// raise NSInvalidArgumentException on the host, except
// isEqualToHost:nil, which answers NO.
@interface NSHost : NSObject
+ (NSHost *)currentHost;
+ (NSHost *)hostWithName:(NSString *)name;
+ (NSHost *)hostWithAddress:(NSString *)address;
+ (void)flushHostCache;
+ (BOOL)isHostCacheEnabled;
+ (void)setHostCacheEnabled:(BOOL)enabled;
- (NSString *)name;
- (NSArray *)names;
- (NSString *)address;
- (NSArray *)addresses;
- (NSString *)localizedName;
- (BOOL)isEqualToHost:(NSHost *)host;
@end
// NSNetService and NSNetServiceBrowser are local-registry
// only: publish registers the service in the runtime,
// browse and resolve read that registry, and no mDNS
// traffic leaves the sandbox. A published service
// resolves to iphone.local. on both loopbacks with
// Darwin sockaddr address data. The empty domain is
// local., the empty name is the computer name, type and
// domain normalize lowercase with a trailing dot.
// Delegate events arrive only while scheduled in a run
// loop with a delegate that implements them. Error
// dictionaries key NSNetServicesErrorCode (collision
// -72002, not found -72003, activity in progress -72004)
// and NSNetServicesErrorDomain (10). Nil, wrong-type or
// invalid domain, type, name or port arguments raise
// NSInvalidArgumentException; malformed TXT data answers
// nil from dictionaryFromTXTRecordData: and NO from
// setTXTRecordData:. getInputStream:outputStream: answers
// NO: no listener sits behind the local registry.
@class NSNetService;
@class NSNetServiceBrowser;
@class NSRunLoop;
@protocol NSNetServiceDelegate
@optional
- (void)netServiceWillPublish:(NSNetService *)sender;
- (void)netServiceDidPublish:(NSNetService *)sender;
- (void)netService:(NSNetService *)sender
    didNotPublish:(NSDictionary *)errorDict;
- (void)netServiceWillResolve:(NSNetService *)sender;
- (void)netServiceDidResolveAddress:(NSNetService *)sender;
- (void)netService:(NSNetService *)sender
    didNotResolve:(NSDictionary *)errorDict;
- (void)netServiceDidStop:(NSNetService *)sender;
- (void)netService:(NSNetService *)sender
    didUpdateTXTRecordData:(NSData *)data;
@end
@protocol NSNetServiceBrowserDelegate
@optional
- (void)netServiceBrowserWillSearch:
    (NSNetServiceBrowser *)browser;
- (void)netServiceBrowserDidStopSearch:
    (NSNetServiceBrowser *)browser;
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didNotSearch:(NSDictionary *)errorDict;
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didFindDomain:(NSString *)domainString
    moreComing:(BOOL)moreDomainsComing;
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didRemoveDomain:(NSString *)domainString
    moreComing:(BOOL)moreDomainsComing;
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didFindService:(NSNetService *)service
    moreComing:(BOOL)moreServicesComing;
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didRemoveService:(NSNetService *)service
    moreComing:(BOOL)moreServicesComing;
@end
enum {
    NSNetServiceNoAutoRename = 1,
    NSNetServiceListenForConnections = 2
};
@interface NSNetService : NSObject
+ (NSData *)dataFromTXTRecordDictionary:
    (NSDictionary *)txtDictionary;
+ (NSDictionary *)dictionaryFromTXTRecordData:
    (NSData *)txtData;
- (instancetype)initWithDomain:(NSString *)domain
    type:(NSString *)type name:(NSString *)name;
- (instancetype)initWithDomain:(NSString *)domain
    type:(NSString *)type name:(NSString *)name
    port:(NSInteger)port;
- (NSString *)domain;
- (NSString *)type;
- (NSString *)name;
- (NSInteger)port;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)scheduleInRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)removeFromRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)publish;
- (void)publishWithOptions:(NSUInteger)options;
- (void)resolveWithTimeout:(double)timeout;
- (void)stop;
- (void)startMonitoring;
- (void)stopMonitoring;
- (BOOL)setTXTRecordData:(NSData *)recordData;
- (NSData *)TXTRecordData;
- (NSString *)hostName;
- (NSArray *)addresses;
- (BOOL)getInputStream:(id *)inputStream
    outputStream:(id *)outputStream;
@end
@interface NSNetServiceBrowser : NSObject
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)includesPeerToPeer;
- (void)setIncludesPeerToPeer:(BOOL)includesPeerToPeer;
- (void)scheduleInRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)removeFromRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)searchForServicesOfType:(NSString *)type
    inDomain:(NSString *)domain;
- (void)searchForBrowsableDomains;
- (void)searchForRegistrationDomains;
- (void)stop;
@end
// NSUbiquitousKeyValueStore is local sandbox persistence
// only: iCloud sync needs an Apple account and Apple
// servers, neither exists here, and none is faked. Values
// persist in the app sandbox on this device and never
// leave it. Quotas match iCloud: at most 1024 keys, keys
// at most 64 UTF-8 bytes, each value and the whole store
// at most 1 MB; a quota-breaking write stores nothing,
// keeps any old value, and posts the change notification
// with reason QuotaViolationChange. The first synchronize
// posts it with reason InitialSyncChange and every key;
// ServerChange and AccountChange never fire locally.
// Stored values are immutable deep copies and getters
// hand back copies. A nil value removes the key; a nil
// or wrong-type key or value raises
// NSInvalidArgumentException. Coercion mirrors
// NSUserDefaults: stringForKey: answers a number's string
// form, bool/longLong/double parse strings, and the
// array/dictionary/data getters answer only their exact
// type, else nil.
#define NSUbiquitousKeyValueStoreDidChangeExternallyNotification \
    @"NSUbiquitousKeyValueStoreDidChangeExternallyNotification"
#define NSUbiquitousKeyValueStoreChangeReasonKey \
    @"NSUbiquitousKeyValueStoreChangeReasonKey"
#define NSUbiquitousKeyValueStoreChangedKeysKey \
    @"NSUbiquitousKeyValueStoreChangedKeysKey"
enum {
    NSUbiquitousKeyValueStoreServerChange = 0,
    NSUbiquitousKeyValueStoreInitialSyncChange = 1,
    NSUbiquitousKeyValueStoreQuotaViolationChange = 2,
    NSUbiquitousKeyValueStoreAccountChange = 3
};
@interface NSUbiquitousKeyValueStore : NSObject
+ (NSUbiquitousKeyValueStore *)defaultStore;
- (id)objectForKey:(NSString *)key;
- (void)setObject:(id)value forKey:(NSString *)key;
- (void)removeObjectForKey:(NSString *)key;
- (NSString *)stringForKey:(NSString *)key;
- (NSArray *)arrayForKey:(NSString *)key;
- (NSDictionary *)dictionaryForKey:(NSString *)key;
- (NSData *)dataForKey:(NSString *)key;
- (BOOL)boolForKey:(NSString *)key;
- (long long)longLongForKey:(NSString *)key;
- (double)doubleForKey:(NSString *)key;
- (void)setString:(NSString *)value forKey:(NSString *)key;
- (void)setArray:(NSArray *)value forKey:(NSString *)key;
- (void)setDictionary:(NSDictionary *)value
    forKey:(NSString *)key;
- (void)setData:(NSData *)value forKey:(NSString *)key;
- (void)setBool:(BOOL)value forKey:(NSString *)key;
- (void)setLongLong:(long long)value forKey:(NSString *)key;
- (void)setDouble:(double)value forKey:(NSString *)key;
- (NSDictionary *)dictionaryRepresentation;
- (BOOL)synchronize;
@end
// NSFileCoordinator is single guest process only: no
// second process holds files and no file-provider daemon
// arbitrates, and none is faked. Access is granted at
// once and the accessor runs with the item URL: the
// resolved target for ResolvesSymbolicLink, a snapshot
// copy under tmp for ForUploading, the URL itself
// otherwise. The guest does the actual read, write, move,
// or delete inside the accessor. Registered presenters in
// this process hear presentedItemDidChange after a
// coordinated write (never the coordinator's own
// presenter) and presentedItemDidMoveToURL: after
// itemAtURL:didMoveToURL:; every registered presenter
// hears it, with no per-URL matching. Cross-process
// relinquish/accommodate arbitration does not exist here.
// cancel fails the next coordination with
// NSUserCancelledError (3072) and no accessor call; the
// coordinator then works again. Nil or wrong-type URLs,
// intents, queues, presenters, and accessor blocks raise
// NSInvalidArgumentException.
// prepareForReadingItemsAtURLs:... is not implemented.
enum {
    NSFileCoordinatorReadingWithoutChanges = 1,
    NSFileCoordinatorReadingResolvesSymbolicLink = 2,
    NSFileCoordinatorReadingImmediatelyAvailableMetadataOnly = 4,
    NSFileCoordinatorReadingForUploading = 8
};
enum {
    NSFileCoordinatorWritingForDeleting = 1,
    NSFileCoordinatorWritingForMoving = 2,
    NSFileCoordinatorWritingForMerging = 4,
    NSFileCoordinatorWritingForReplacing = 8,
    NSFileCoordinatorWritingContentIndependentMetadataOnly = 16
};
@class NSURL;
@class NSOperationQueue;
@class NSSet;
@protocol NSFilePresenter
- (NSURL *)presentedItemURL;
- (NSOperationQueue *)presentedItemOperationQueue;
@optional
- (void)presentedItemDidChange;
- (void)presentedItemDidMoveToURL:(NSURL *)newURL;
- (void)presentedItemDidChangeUbiquityAttributes:
    (NSSet *)attributes;
@end
@interface NSFileAccessIntent : NSObject
+ (NSFileAccessIntent *)readingIntentWithURL:(NSURL *)url
                                     options:(NSUInteger)options;
+ (NSFileAccessIntent *)writingIntentWithURL:(NSURL *)url
                                     options:(NSUInteger)options;
- (NSURL *)URL;
- (NSUInteger)options;
@end
@interface NSFileCoordinator : NSObject
+ (void)addFilePresenter:(id)presenter;
+ (void)removeFilePresenter:(id)presenter;
+ (NSArray *)filePresenters;
- (instancetype)initWithFilePresenter:(id)presenter;
- (NSString *)purposeIdentifier;
- (void)setPurposeIdentifier:(NSString *)identifier;
- (void)cancel;
- (void)coordinateReadingItemAtURL:(NSURL *)url
                           options:(NSUInteger)options
                             error:(id *)error
                        byAccessor:(void (^)(NSURL *newURL))reader;
- (void)coordinateWritingItemAtURL:(NSURL *)url
                           options:(NSUInteger)options
                             error:(id *)error
                        byAccessor:(void (^)(NSURL *newURL))writer;
- (void)coordinateReadingItemAtURL:(NSURL *)readingURL
                           options:(NSUInteger)readingOptions
                  writingItemAtURL:(NSURL *)writingURL
                           options:(NSUInteger)writingOptions
                             error:(id *)error
                        byAccessor:(void (^)(NSURL *newReadingURL,
                                             NSURL *newWritingURL))readerWriter;
- (void)coordinateWritingItemAtURL:(NSURL *)url1
                           options:(NSUInteger)options1
                  writingItemAtURL:(NSURL *)url2
                           options:(NSUInteger)options2
                             error:(id *)error
                        byAccessor:(void (^)(NSURL *newURL1,
                                             NSURL *newURL2))writer;
- (void)coordinateAccessWithIntents:(NSArray *)intents
                              queue:(NSOperationQueue *)queue
                         byAccessor:(void (^)(id error))accessor;
- (void)itemAtURL:(NSURL *)url willMoveToURL:(NSURL *)newURL;
- (void)itemAtURL:(NSURL *)url didMoveToURL:(NSURL *)newURL;
- (void)itemAtURL:(NSURL *)url
    didChangeUbiquityAttributes:(NSSet *)attributes;
@end
// NSItemProvider is single guest process only: there is
// no cross-process drag, drop, share sheet, or pasteboard
// daemon here and none is faked. Representations
// registered in this process load in this process:
// object, data, and file representations for real, with
// UTI conformance (plain-text loads as text or data,
// never the reverse), file copies under tmp for
// loadFileRepresentation, and the original URL with
// openInPlace YES for open-in-place file
// representations. Block load handlers (registerItem,
// registerData, registerFile) are listed and answer
// hasItem, but loading one answers
// NSItemProviderErrorDomain item-unavailable (-1000):
// the handler receives a completion block this bridge
// cannot mint. loadPreviewImage answers the same error;
// no preview image exists here. Nil or wrong-type items,
// type identifiers, classes, visibilities, and blocks
// raise NSInvalidArgumentException.
enum {
    NSItemProviderRepresentationVisibilityAll = 0,
    NSItemProviderRepresentationVisibilityTeam = 1,
    NSItemProviderRepresentationVisibilityGroup = 2,
    NSItemProviderRepresentationVisibilityOwnProcess = 3
};
enum {
    NSItemProviderFileOptionOpenInPlace = 1
};
@class NSURL;
@class NSProgress;
@protocol NSItemProviderReading
+ (NSArray *)readableTypeIdentifiersForItemProvider;
+ (id)objectWithItemProviderData:(NSData *)data
                  typeIdentifier:(NSString *)typeIdentifier
                           error:(id *)error;
@end
@protocol NSItemProviderWriting
+ (NSArray *)writableTypeIdentifiersForItemProvider;
- (NSProgress *)loadDataWithTypeIdentifier:(NSString *)typeIdentifier
    forItemProviderCompletionHandler:
        (void (^)(NSData *data, id error))completionHandler;
@end
@interface NSItemProvider : NSObject
+ (NSString *)errorDomain;
+ (NSItemProvider *)itemProviderWithItem:(id)item
                          typeIdentifier:(NSString *)typeIdentifier;
- (instancetype)initWithItem:(id)item
              typeIdentifier:(NSString *)typeIdentifier;
- (instancetype)initWithObject:(id)object;
- (instancetype)initWithContentsOfURL:(NSURL *)url;
- (void)registerObject:(id)object
            visibility:(NSInteger)visibility;
- (void)registerItemForTypeIdentifier:(NSString *)typeIdentifier
                          loadHandler:(id)loadHandler;
- (void)registerDataRepresentationForTypeIdentifier:
            (NSString *)typeIdentifier
        visibility:(NSInteger)visibility
        loadHandler:(id)loadHandler;
- (void)registerFileRepresentationForTypeIdentifier:
            (NSString *)typeIdentifier
        fileOptions:(NSUInteger)fileOptions
        visibility:(NSInteger)visibility
        loadHandler:(id)loadHandler;
- (NSArray *)registeredTypeIdentifiers;
- (NSArray *)registeredTypeIdentifiersWithFileOptions:
    (NSUInteger)fileOptions;
- (BOOL)hasItemConformingToTypeIdentifier:
    (NSString *)typeIdentifier;
- (BOOL)hasRepresentationConformingToTypeIdentifier:
    (NSString *)typeIdentifier
    fileOptions:(NSUInteger)fileOptions;
- (BOOL)canLoadObjectOfClass:(Class)aClass;
- (NSProgress *)loadItemForTypeIdentifier:
            (NSString *)typeIdentifier
        options:(NSDictionary *)options
        completionHandler:
            (void (^)(id item, id error))completionHandler;
- (NSProgress *)loadObjectOfClass:(Class)aClass
        completionHandler:
            (void (^)(id object, id error))completionHandler;
- (NSProgress *)loadDataRepresentationForTypeIdentifier:
            (NSString *)typeIdentifier
        completionHandler:
            (void (^)(NSData *data, id error))completionHandler;
- (NSProgress *)loadFileRepresentationForTypeIdentifier:
            (NSString *)typeIdentifier
        completionHandler:
            (void (^)(NSURL *url, BOOL openInPlace,
                       id error))completionHandler;
- (NSProgress *)loadInPlaceFileRepresentationForTypeIdentifier:
            (NSString *)typeIdentifier
        completionHandler:
            (void (^)(NSURL *url, BOOL openInPlace,
                       id error))completionHandler;
- (NSProgress *)loadPreviewImageWithOptions:
            (NSDictionary *)options
        completionHandler:
            (void (^)(id image, id error))completionHandler;
- (NSString *)suggestedName;
- (void)setSuggestedName:(NSString *)suggestedName;
- (id)previewImageHandler;
- (void)setPreviewImageHandler:(id)previewImageHandler;
@end
// NSFilePromiseProvider: an NSItemProvider subclass whose
// one promised file type is listed and answers hasItem.
// Fulfilling the promise needs the delegate's
// writePromiseToURL:completionHandler:, whose completion
// block this bridge cannot mint, so loading the promised
// type answers NSItemProviderErrorDomain
// item-unavailable (-1000) and no file is faked; there is
// no cross-process drag, drop, or file-provider daemon
// here. Representations registered normally on the
// provider still load in this process. Nil or empty file
// type, nil delegate, and wrong-type userInfo raise
// NSInvalidArgumentException.
@class NSOperationQueue;
@protocol NSFilePromiseProviderDelegate
- (NSString *)filePromiseProvider:(id)filePromiseProvider
                  fileNameForType:(NSString *)fileType;
- (void)filePromiseProvider:(id)filePromiseProvider
          writePromiseToURL:(NSURL *)url
          completionHandler:(void (^)(id error))completionHandler;
@optional
- (NSOperationQueue *)operationQueueForFilePromiseProvider:
    (id)filePromiseProvider;
@end
@interface NSFilePromiseProvider : NSItemProvider
- (instancetype)initWithFileType:(NSString *)fileType
                        delegate:(id)delegate;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSDictionary *)userInfo;
- (void)setUserInfo:(NSDictionary *)userInfo;
- (NSString *)fileType;
@end
// NSFileProviderManager / NSFileProviderDomain: the
// domain registry lives in this guest process only.
// There is no file-provider daemon, extension host, or
// Files app here and none is faked: add, remove, and
// list are real registry operations, documentStorageURL
// is a real per-domain directory under
// /tmp/fileprovider, and signaling an enumerator
// answers NSFileProviderErrorDomain
// server-unreachable (-1003) instead of fake success.
// Removing an unregistered domain answers noSuchItem
// (-1000). Nil or empty identifier or displayName, a
// nil or wrong-type domain, and nil completion blocks
// raise NSInvalidArgumentException.
@interface NSFileProviderDomain : NSObject
- (instancetype)initWithIdentifier:(NSString *)identifier
                       displayName:(NSString *)displayName;
- (instancetype)initWithIdentifier:(NSString *)identifier
                       displayName:(NSString *)displayName
    pathRelativeToDocumentStorage:(NSString *)path;
- (NSString *)identifier;
- (NSString *)displayName;
- (NSString *)pathRelativeToDocumentStorage;
@end
@interface NSFileProviderManager : NSObject
+ (instancetype)defaultManager;
+ (instancetype)managerForDomain:(NSFileProviderDomain *)domain;
+ (void)addDomain:(NSFileProviderDomain *)domain
    completionHandler:(void (^)(id error))completionHandler;
+ (void)removeDomain:(NSFileProviderDomain *)domain
    completionHandler:(void (^)(id error))completionHandler;
+ (void)getDomainsWithCompletionHandler:
    (void (^)(NSArray *domains, id error))completionHandler;
- (NSFileProviderDomain *)domain;
- (NSURL *)documentStorageURL;
- (void)signalEnumeratorForContainerItemIdentifier:
        (NSString *)containerItemIdentifier
    completionHandler:(void (^)(id error))completionHandler;
@end
// NSFileProviderService: a named service handle in this
// guest process only. There is no file-provider daemon
// or extension host here to vend an NSXPCConnection and
// none is faked: asking for the connection answers a
// nil connection plus NSFileProviderErrorDomain
// server-unreachable (-1003). Nil or empty name and a
// nil completion block raise
// NSInvalidArgumentException.
@interface NSFileProviderService : NSObject
- (instancetype)initWithName:(NSString *)name;
- (NSString *)name;
- (void)getFileProviderConnectionWithCompletionHandler:
    (void (^)(id connection, id error))completionHandler;
@end
// NSMetadataItem: one file URL in this guest process
// only. Attributes are read from the real file at
// access time (path, name, size, dates, content type
// from the extension). There is no Spotlight index or
// metadata daemon here and none is faked: indexed
// attributes (authors, keywords, EXIF) and unknown
// keys answer nil, and nil or non-file URLs and nil
// or wrong-type attribute arguments raise
// NSInvalidArgumentException.
#define kMDItemPath @"kMDItemPath"
#define kMDItemFSName @"kMDItemFSName"
#define kMDItemDisplayName @"kMDItemDisplayName"
#define kMDItemFSSize @"kMDItemFSSize"
#define kMDItemFSCreationDate @"kMDItemFSCreationDate"
#define kMDItemFSContentChangeDate \
    @"kMDItemFSContentChangeDate"
#define kMDItemContentCreationDate \
    @"kMDItemContentCreationDate"
#define kMDItemContentModificationDate \
    @"kMDItemContentModificationDate"
#define kMDItemContentType @"kMDItemContentType"
#define kMDItemContentTypeTree @"kMDItemContentTypeTree"
@interface NSMetadataItem : NSObject
- (instancetype)initWithURL:(id)url;
- (NSArray *)attributes;
- (id)valueForAttribute:(NSString *)attribute;
- (NSDictionary *)valuesForAttributes:(NSArray *)attributes;
@end
// NSMetadataQueryResultGroup and
// NSMetadataQueryAttributeValueTuple: grouping bucket
// and value-list row in this guest process only. There
// is no Spotlight index or metadata daemon here and
// none is faked, so NSMetadataQuery never vends either
// (groupedResults/valueLists stay empty). Apple vends
// these from a query and publishes no value
// initializer; initWithAttribute:... below is a
// runtime extension. Plain init answers nil
// attribute/value, empty results/subgroups, zero
// counts. Wrong-type results/subgroups and a negative
// tuple count raise NSInvalidArgumentException;
// resultAtIndex: out of bounds raises NSRangeException.
@interface NSMetadataQueryResultGroup : NSObject
- (instancetype)initWithAttribute:(NSString *)attribute
                            value:(id)value
                          results:(NSArray *)results
                        subgroups:(NSArray *)subgroups;
- (NSString *)attribute;
- (id)value;
- (NSArray *)results;
- (NSArray *)subgroups;
- (NSUInteger)resultCount;
- (id)resultAtIndex:(NSUInteger)index;
@end
@interface NSMetadataQueryAttributeValueTuple : NSObject
- (instancetype)initWithAttribute:(NSString *)attribute
                            value:(id)value
                            count:(NSUInteger)count;
- (NSString *)attribute;
- (id)value;
- (NSUInteger)count;
@end
// NSMetadataQuery: query state in this guest process
// only. There is no Spotlight index or metadata daemon
// here and none is faked: starting posts the gathering
// notifications and finishes with no results, result
// access raises NSRangeException, and wrong-type
// property values, a negative batching interval, and
// nil enumerate blocks raise
// NSInvalidArgumentException.
@class NSPredicate;
#define NSMetadataQueryDidStartGatheringNotification \
    @"NSMetadataQueryDidStartGatheringNotification"
#define NSMetadataQueryDidFinishGatheringNotification \
    @"NSMetadataQueryDidFinishGatheringNotification"
#define NSMetadataQueryDidUpdateNotification \
    @"NSMetadataQueryDidUpdateNotification"
@interface NSMetadataQuery : NSObject
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSPredicate *)predicate;
- (void)setPredicate:(NSPredicate *)predicate;
- (NSArray *)searchScopes;
- (void)setSearchScopes:(NSArray *)scopes;
- (NSArray *)searchItems;
- (void)setSearchItems:(NSArray *)items;
- (NSArray *)sortDescriptors;
- (void)setSortDescriptors:(NSArray *)descriptors;
- (NSArray *)groupingAttributes;
- (void)setGroupingAttributes:(NSArray *)attributes;
- (NSArray *)valueListAttributes;
- (void)setValueListAttributes:(NSArray *)attributes;
- (id)operationQueue;
- (void)setOperationQueue:(id)queue;
- (double)notificationBatchingInterval;
- (void)setNotificationBatchingInterval:(double)interval;
- (BOOL)startQuery;
- (void)stopQuery;
- (BOOL)isStarted;
- (BOOL)isGathering;
- (BOOL)isStopped;
- (void)disableUpdates;
- (void)enableUpdates;
- (NSUInteger)resultCount;
- (NSArray *)results;
- (NSArray *)groupedResults;
- (NSDictionary *)valueLists;
- (id)resultAtIndex:(NSUInteger)index;
- (NSUInteger)indexOfResult:(id)result;
- (id)valueOfAttribute:(NSString *)attribute
    forResultAtIndex:(NSUInteger)index;
- (void)enumerateResultsUsingBlock:
    (void (^)(id result, NSUInteger index, BOOL *stop))block;
@end
@interface NSPointerFunctions : NSObject
+ (instancetype)pointerFunctionsWithOptions:(NSUInteger)options;
- (NSUInteger)memoryType;
- (NSUInteger)personality;
- (BOOL)usesWeakReadAndWriteBarriers;
- (void)setUsesWeakReadAndWriteBarriers:(BOOL)flag;
- (BOOL)usesStrongWriteBarrier;
- (void)setUsesStrongWriteBarrier:(BOOL)flag;
@end
@interface NSHashTable : NSObject
+ (instancetype)weakObjects;
+ (instancetype)strongObjects;
+ (instancetype)hashTableWithOptions:(NSUInteger)options;
- (instancetype)initWithOptions:(NSUInteger)options;
- (instancetype)initWithPointerFunctions:(NSPointerFunctions *)functions
                                capacity:(NSUInteger)capacity;
- (NSUInteger)count;
- (id)anyObject;
- (id)member:(id)object;
- (BOOL)containsObject:(id)object;
- (BOOL)contains:(id)object;
- (void)addObject:(id)object;
- (void)add:(id)object;
- (void)removeObject:(id)object;
- (void)remove:(id)object;
- (NSArray *)allObjects;
- (id)setRepresentation;
- (NSPointerFunctions *)pointerFunctions;
- (BOOL)isSubsetOfHashTable:(NSHashTable *)other;
- (BOOL)isEqualTo:(id)other;
- (BOOL)intersects:(NSHashTable *)other;
- (void)unionHashTable:(NSHashTable *)other;
- (void)minus:(NSHashTable *)other;
- (void)intersect:(NSHashTable *)other;
@end
@interface NSMapTable : NSObject
+ (instancetype)weakToStrongObjects;
- (instancetype)initWithKeyOptions:(NSUInteger)keyOptions
                      valueOptions:(NSUInteger)valueOptions;
- (instancetype)initWithKeyPointerFunctions:(NSPointerFunctions *)keyFunctions
                    valuePointerFunctions:(NSPointerFunctions *)valueFunctions
                                 capacity:(NSUInteger)capacity;
- (NSUInteger)count;
- (id)objectForKey:(id)key;
- (void)setObject:(id)object forKey:(id)key;
- (void)removeObjectForKey:(id)key;
- (NSDictionary *)dictionaryRepresentation;
- (id)keyEnumerator;
- (NSPointerFunctions *)keyPointerFunctions;
- (NSPointerFunctions *)valuePointerFunctions;
@end
@interface NSPointerArray : NSObject
+ (instancetype)weakObjects;
+ (instancetype)strongObjects;
- (instancetype)initWithPointerFunctions:(NSPointerFunctions *)functions;
- (NSUInteger)count;
- (void)setCount:(NSUInteger)count;
- (void *)pointerAtIndex:(NSUInteger)index;
- (void *)pointerAt:(NSUInteger)index;
- (void)addPointer:(void *)pointer;
- (void)insertPointer:(void *)pointer at:(NSUInteger)index;
- (void)removePointerAtIndex:(NSUInteger)index;
- (void)replacePointerAt:(NSUInteger)index
             withPointer:(void *)pointer;
- (NSArray *)allObjects;
- (void)compact;
- (NSPointerFunctions *)pointerFunctions;
@end

@interface NSLock : NSObject
- (void)lock;
- (void)unlock;
- (BOOL)tryLock;
- (BOOL)lockBeforeDate:(NSDate *)limit;
- (NSString *)name;
- (void)setName:(NSString *)name;
@end
@interface NSRecursiveLock : NSObject
- (void)lock;
- (void)unlock;
- (BOOL)tryLock;
- (BOOL)lockBeforeDate:(NSDate *)limit;
- (NSString *)name;
- (void)setName:(NSString *)name;
@end
@interface NSCondition : NSObject
- (void)lock;
- (void)unlock;
- (void)wait;
- (BOOL)waitUntilDate:(NSDate *)limit;
- (void)signal;
- (void)broadcast;
- (NSString *)name;
- (void)setName:(NSString *)name;
@end
@interface NSConditionLock : NSObject
- (instancetype)initWithCondition:(NSInteger)condition;
- (NSInteger)condition;
- (void)lock;
- (void)lockWhenCondition:(NSInteger)condition;
- (BOOL)tryLock;
- (BOOL)tryLockWhenCondition:(NSInteger)condition;
- (void)unlock;
- (void)unlockWithCondition:(NSInteger)condition;
- (BOOL)lockBeforeDate:(NSDate *)limit;
- (BOOL)lockWhenCondition:(NSInteger)condition
               beforeDate:(NSDate *)limit;
- (NSString *)name;
- (void)setName:(NSString *)name;
@end

@interface NSValueTransformer : NSObject
+ (void)setValueTransformer:(NSValueTransformer *)transformer
                    forName:(NSString *)name;
+ (NSValueTransformer *)valueTransformerForName:(NSString *)name;
+ (NSArray *)valueTransformerNames;
+ (BOOL)allowsReverseTransformation;
+ (Class)transformedValueClass;
- (id)transformedValue:(id)value;
- (id)reverseTransformedValue:(id)value;
@end

// NSProgress tree: progressWithTotalUnitCount: made
// while a progress is current becomes its implicit
// child contributing the pending count;
// discreteProgressWithTotalUnitCount: never attaches.
// fractionCompleted rolls children up clamped 0..1,
// finished children add their pending count to the
// parent completedUnitCount. Defaults cancellable,
// not pausable, total -1 indeterminate. Cancel, pause
// and resume propagate to children, handlers once per
// transition. File/throughput properties are views
// onto the NSProgress*Key userInfo entries.
@interface NSProgress : NSObject
+ (NSProgress *)progressWithTotalUnitCount:(long long)total;
+ (NSProgress *)discreteProgressWithTotalUnitCount:(long long)total;
+ (NSProgress *)progressWithTotalUnitCount:(long long)total
    parent:(NSProgress *)parent
    pendingUnitCount:(long long)pending;
+ (NSProgress *)currentProgress;
+ (id)addSubscriberForFileURL:(id)url
    withPublishingHandler:(void (^)(NSProgress *progress))handler;
+ (void)removeSubscriber:(id)subscriber;
- (id)initWithParent:(NSProgress *)parent
    userInfo:(NSDictionary *)userInfo;
- (void)becomeCurrentWithPendingUnitCount:(long long)pending;
- (void)resignCurrent;
- (void)performAsCurrentWithPendingUnitCount:(long long)pending
    usingBlock:(void (^)(void))block;
- (void)addChild:(NSProgress *)child
    withPendingUnitCount:(long long)pending;
- (long long)totalUnitCount;
- (void)setTotalUnitCount:(long long)total;
- (long long)completedUnitCount;
- (void)setCompletedUnitCount:(long long)completed;
- (double)fractionCompleted;
- (BOOL)isIndeterminate;
- (BOOL)indeterminate;
- (BOOL)isFinished;
- (BOOL)finished;
- (BOOL)isCancellable;
- (BOOL)cancellable;
- (void)setCancellable:(BOOL)cancellable;
- (BOOL)isCancelled;
- (BOOL)cancelled;
- (void)cancel;
- (BOOL)isPausable;
- (BOOL)pausable;
- (void)setPausable:(BOOL)pausable;
- (BOOL)isPaused;
- (BOOL)paused;
- (void)pause;
- (void)resume;
- (BOOL)isOld;
- (BOOL)old;
- (BOOL)isVoid;
- (BOOL)void;
- (void)setVoid:(BOOL)isVoid;
- (void)setCancellationHandler:(void (^)(void))handler;
- (void)setPausingHandler:(void (^)(void))handler;
- (void)setResumingHandler:(void (^)(void))handler;
- (NSString *)kind;
- (void)setKind:(NSString *)kind;
- (NSDictionary *)userInfo;
- (void)setUserInfoObject:(id)object forKey:(NSString *)key;
- (NSString *)localizedDescription;
- (void)setLocalizedDescription:(NSString *)description;
- (NSString *)localizedAdditionalDescription;
- (void)setLocalizedAdditionalDescription:(NSString *)description;
- (long long)fileTotalCount;
- (void)setFileTotalCount:(long long)count;
- (long long)fileCompletedCount;
- (void)setFileCompletedCount:(long long)count;
- (NSString *)fileOperationKind;
- (void)setFileOperationKind:(NSString *)kind;
- (id)fileURL;
- (void)setFileURL:(id)url;
- (NSNumber *)throughput;
- (void)setThroughput:(NSNumber *)throughput;
- (NSNumber *)estimatedTimeRemaining;
- (void)setEstimatedTimeRemaining:(NSNumber *)remaining;
- (void)publish;
- (void)unpublish;
@end

// Host Foundation classes. Ready operations run
// highest queuePriority first; dependencies and
// barriers order the rest (a barrier waits for every
// earlier operation, later operations wait for it).
// Suspended queues and maxConcurrentOperationCount 0
// hold operations; finished operations leave
// -operations. A cancelled operation finishes without
// running its blocks, completion block still runs, and
// cancelling a finished operation does nothing.
// +currentQueue is the queue inside its operation
// blocks and nil outside; +mainQueue is serial.
// -progress counts lifetime added/finished operations.
@interface NSOperation : NSObject
- (void)start;
- (void)main;
- (void)cancel;
- (BOOL)isCancelled;
- (BOOL)cancelled;
- (BOOL)isExecuting;
- (BOOL)executing;
- (BOOL)isFinished;
- (BOOL)finished;
- (BOOL)isReady;
- (BOOL)ready;
- (BOOL)isConcurrent;
- (BOOL)concurrent;
- (BOOL)isAsynchronous;
- (BOOL)asynchronous;
- (void)addDependency:(NSOperation *)operation;
- (void)removeDependency:(NSOperation *)operation;
- (NSArray *)dependencies;
- (void (^)(void))completionBlock;
- (void)setCompletionBlock:(void (^)(void))block;
- (NSInteger)queuePriority;
- (void)setQueuePriority:(NSInteger)priority;
- (NSInteger)qualityOfService;
- (void)setQualityOfService:(NSInteger)qualityOfService;
- (NSString *)name;
- (void)setName:(NSString *)name;
- (double)threadPriority;
- (void)setThreadPriority:(double)priority;
- (void)waitUntilFinished;
@end

@interface NSBlockOperation : NSOperation
+ (NSBlockOperation *)blockOperationWithBlock:(void (^)(void))block;
- (void)addExecutionBlock:(void (^)(void))block;
- (NSArray *)executionBlocks;
@end

// Host Foundation classes. An invocation operation
// invokes its NSInvocation when it runs (directly or on
// a queue); -result is nil before it runs and the
// invoked method's return value after. A cancelled
// operation never invokes. initWithInvocation: keeps
// the exact invocation and retains its arguments.
@interface NSMethodSignature : NSObject
+ (NSMethodSignature *)signatureWithObjCTypes:(const char *)types;
- (NSUInteger)numberOfArguments;
@end

@interface NSInvocation : NSObject
+ (NSInvocation *)invocationWithMethodSignature:
    (NSMethodSignature *)signature;
- (NSMethodSignature *)methodSignature;
- (id)target;
- (void)setTarget:(id)target;
- (SEL)selector;
- (void)setSelector:(SEL)selector;
- (void)setArgument:(void *)argument atIndex:(NSInteger)index;
- (void)getArgument:(void *)argument atIndex:(NSInteger)index;
- (void)retainArguments;
- (BOOL)argumentsRetained;
- (void)invoke;
- (void)invokeWithTarget:(id)target;
@end

@interface NSInvocationOperation : NSOperation
- (id)initWithTarget:(id)target selector:(SEL)selector
    object:(id)object;
- (id)initWithInvocation:(NSInvocation *)invocation;
- (NSInvocation *)invocation;
- (id)result;
@end

@interface NSOperationQueue : NSObject
+ (NSOperationQueue *)mainQueue;
+ (NSOperationQueue *)currentQueue;
- (void)addOperation:(NSOperation *)operation;
- (void)addOperations:(NSArray *)operations
    waitUntilFinished:(BOOL)wait;
- (void)addOperationWithBlock:(void (^)(void))block;
- (void)addBarrierBlock:(void (^)(void))block;
- (NSArray *)operations;
- (NSUInteger)operationCount;
- (NSInteger)maxConcurrentOperationCount;
- (void)setMaxConcurrentOperationCount:(NSInteger)count;
- (BOOL)isSuspended;
- (BOOL)suspended;
- (void)setSuspended:(BOOL)suspended;
- (void)cancelAllOperations;
- (void)waitUntilAllOperationsAreFinished;
- (NSString *)name;
- (void)setName:(NSString *)name;
- (NSInteger)qualityOfService;
- (void)setQualityOfService:(NSInteger)qualityOfService;
- (id)underlyingQueue;
- (void)setUnderlyingQueue:(id)queue;
- (NSProgress *)progress;
@end

// Host Foundation class. Selector and handler actions
// run in reverse registration order; registrations made
// while undoing become the redo group (and vice versa),
// keeping the action name and discardable flag. Groups
// nest: ending an inner group folds it into its parent,
// undo closes every open group first, undoNestedGroup
// runs only the innermost. levelsOfUndo 0 is unlimited
// and trims the oldest groups at once when set.
// disableUndoRegistration nests and needs as many
// enables. undoActionName/redoActionName answer the
// empty string when there is no name. Will/Did undo and
// redo change and group open/close notifications post
// to the default center with the manager as object.
@interface NSUndoManager : NSObject
- (id)prepareWithInvocationTarget:(id)target;
- (void)registerUndoWithTarget:(id)target
    selector:(SEL)selector object:(id)object;
- (void)registerUndoWithTarget:(id)target
    handler:(void (^)(id target))handler;
- (void)undo;
- (void)redo;
- (BOOL)canUndo;
- (BOOL)canRedo;
- (BOOL)isUndoing;
- (BOOL)isRedoing;
- (BOOL)undoing;
- (BOOL)redoing;
- (void)beginUndoGrouping;
- (void)endUndoGrouping;
- (NSInteger)groupingLevel;
- (void)setActionName:(NSString *)name;
- (NSString *)undoActionName;
- (NSString *)redoActionName;
- (NSString *)undoMenuItemTitle;
- (NSString *)redoMenuItemTitle;
- (NSString *)undoMenuTitleForUndoActionName:(NSString *)name;
- (NSString *)redoMenuTitleForUndoActionName:(NSString *)name;
- (void)removeAllActions;
- (void)removeAllActionsWithTarget:(id)target;
- (NSUInteger)levelsOfUndo;
- (void)setLevelsOfUndo:(NSUInteger)levels;
- (BOOL)groupsByEvent;
- (void)setGroupsByEvent:(BOOL)groupsByEvent;
- (NSArray *)runLoopModes;
- (void)setRunLoopModes:(NSArray *)modes;
- (BOOL)isUndoRegistrationEnabled;
- (BOOL)undoRegistrationEnabled;
- (void)enableUndoRegistration;
- (void)disableUndoRegistration;
- (void)undoNestedGroup;
- (void)setActionIsDiscardable:(BOOL)discardable;
- (BOOL)undoActionIsDiscardable;
- (BOOL)redoActionIsDiscardable;
@end

@interface NSValue : NSObject
+ (NSValue *)valueWithBytes:(const void *)value objCType:(const char *)type;
- (void)getValue:(void *)value;
- (const char *)objCType;
@end

@interface GuestFoundationInfo : NSObject
+ (NSInteger)version;
+ (BOOL)initializerRan;
+ (NSUInteger)arenaUsed;
@end

// C entry points exported by the dylib: direct guest-to-guest
// calls through the dyld bind, no message dispatch at all.
NSInteger guest_foundation_version(void);
NSUInteger guest_string_checksum(const char *bytes);

// ---- NSXPC slice ----
//
// NSXPCConnection/NSXPCListener over the host XPC bridge
// (IOSGuestXPCBridge, host index 668). The service runs in
// a helper process; proxy messages cross a Mach-shaped
// channel and the reply returns as the message result (or
// invokes the trailing reply block). Slice limits: integer
// arguments, integer/string results, synchronous reply.

long IOSGuestXPCBridge(long op, long a1, long a2, long a3, long a4,
                       long a5, long a6, long a7, long a8);

@class NSXPCInterface;

@interface IOSXPCProxy : NSObject {
    long _conn;
}
- (id)initWithConnection:(long)conn;
@end

@interface NSXPCInterface : NSObject {
    void *_protocol;
}
+ (NSXPCInterface *)interfaceWithProtocol:(void *)protocol;
@end

@interface NSXPCConnection : NSObject {
    NSString *_serviceName;
    long _conn;
    NSXPCInterface *_remoteInterface;
    id _exportedObject;
    NSXPCInterface *_exportedInterface;
    IOSXPCProxy *_proxy;
}
- (id)initWithServiceName:(NSString *)serviceName;
- (void)setRemoteObjectInterface:(NSXPCInterface *)interface;
- (void)setExportedObject:(id)object;
- (void)setExportedInterface:(NSXPCInterface *)interface;
- (void)resume;
- (void)invalidate;
- (id)remoteObjectProxyWithErrorHandler:(void (^)(id error))handler;
- (id)synchronousRemoteObjectProxyWithErrorHandler:(void (^)(id error))handler;
// Runtime extension: spawn the service helper now so its
// launch overlaps the caller's remaining startup work.
+ (void)prewarmServiceNamed:(NSString *)serviceName;
// Runtime extension: this process's pid (service evidence).
+ (long)processIdentifier;
@end

@interface NSXPCListener : NSObject {
    NSString *_serviceName;
    id _exportedObject;
    NSXPCInterface *_exportedInterface;
}
- (id)initWithMachServiceName:(NSString *)serviceName;
- (void)setExportedObject:(id)object;
- (void)setExportedInterface:(NSXPCInterface *)interface;
// Blocks serving requests until the channel closes.
- (void)resume;
@end

@interface NSData : NSObject
+ (NSData *)data;
+ (NSData *)dataWithBytes:(const void *)bytes length:(NSUInteger)length;
- (id)initWithBytes:(const void *)bytes length:(NSUInteger)length;
- (const void *)bytes;
- (NSUInteger)length;
@end

@interface NSIndexSet : NSObject {
@public
    NSMutableArray *_indexes;
    NSMutableArray *_boxed;
}
+ (NSIndexSet *)indexSet;
+ (NSIndexSet *)indexSetWithIndex:(NSUInteger)index;
+ (NSIndexSet *)indexSetWithIndexesInRange:(NSRange)range;
- (id)init;
- (id)initWithIndex:(NSUInteger)index;
- (id)initWithIndexesInRange:(NSRange)range;
- (id)initWithIndexSet:(NSIndexSet *)indexSet;
- (NSUInteger)count;
- (BOOL)containsIndex:(NSUInteger)index;
- (BOOL)containsIndexesInRange:(NSRange)range;
- (BOOL)containsIndexes:(NSIndexSet *)indexSet;
- (BOOL)intersectsIndexesInRange:(NSRange)range;
- (NSUInteger)countOfIndexesInRange:(NSRange)range;
- (NSUInteger)firstIndex;
- (NSUInteger)lastIndex;
- (NSUInteger)indexGreaterThanIndex:(NSUInteger)index;
- (NSUInteger)indexGreaterThanOrEqualToIndex:(NSUInteger)index;
- (NSUInteger)indexLessThanIndex:(NSUInteger)index;
- (NSUInteger)indexLessThanOrEqualToIndex:(NSUInteger)index;
- (BOOL)isEqualToIndexSet:(NSIndexSet *)indexSet;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
- (id)copy;
- (id)copyWithZone:(void *)zone;
- (id)mutableCopy;
- (id)mutableCopyWithZone:(void *)zone;
- (NSUInteger)getIndexes:(NSUInteger *)buffer
                maxCount:(NSUInteger)maxCount
            inIndexRange:(NSRange *)range;
- (void)enumerateIndexesUsingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block;
- (void)enumerateIndexesWithOptions:(NSUInteger)options
                         usingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block;
- (void)enumerateIndexesInRange:(NSRange)range
                        options:(NSUInteger)options
                     usingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block;
- (void)enumerateRangesUsingBlock:
    (void (^)(NSRange range, BOOL *stop))block;
- (void)enumerateRangesWithOptions:(NSUInteger)options
                        usingBlock:
    (void (^)(NSRange range, BOOL *stop))block;
- (void)enumerateRangesInRange:(NSRange)range
                       options:(NSUInteger)options
                    usingBlock:
    (void (^)(NSRange range, BOOL *stop))block;
- (NSUInteger)indexPassingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSIndexSet *)indexesPassingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSUInteger)indexWithOptions:(NSUInteger)options
                   passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSIndexSet *)indexesWithOptions:(NSUInteger)options
                       passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSUInteger)indexInRange:(NSRange)range
                   options:(NSUInteger)options
               passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSIndexSet *)indexesInRange:(NSRange)range
                       options:(NSUInteger)options
                   passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate;
- (NSUInteger)countByEnumeratingWithState:(void *)state
                                  objects:(id *)buffer
                                    count:(NSUInteger)len;
- (void)gu_addIndex:(NSUInteger)index;
- (NSUInteger)gu_indexAt:(NSUInteger)position;
@end

@interface NSMutableIndexSet : NSIndexSet
+ (NSMutableIndexSet *)indexSet;
+ (NSMutableIndexSet *)indexSetWithIndex:(NSUInteger)index;
+ (NSMutableIndexSet *)indexSetWithIndexesInRange:(NSRange)range;
- (void)addIndex:(NSUInteger)index;
- (void)addIndexes:(NSIndexSet *)indexSet;
- (void)addIndexesInRange:(NSRange)range;
- (void)removeIndex:(NSUInteger)index;
- (void)removeIndexes:(NSIndexSet *)indexSet;
- (void)removeIndexesInRange:(NSRange)range;
- (void)removeAllIndexes;
- (void)shiftIndexesStartingAtIndex:(NSUInteger)index
                                 by:(NSInteger)delta;
@end

typedef NSString *NSNotificationName;

@interface NSNotification : NSObject {
    NSNotificationName _name;
    id _object;
    NSDictionary *_userInfo;
}
+ (NSNotification *)notificationWithName:(NSNotificationName)name
                                  object:(id)object;
+ (NSNotification *)notificationWithName:(NSNotificationName)name
                                  object:(id)object
                                userInfo:(NSDictionary *)userInfo;
- (id)initWithName:(NSNotificationName)name
            object:(id)object
          userInfo:(NSDictionary *)userInfo;
- (NSNotificationName)name;
- (id)object;
- (NSDictionary *)userInfo;
@end

// Synchronous delivery on the posting thread. A nil name
// matches every notification, a nil object filter matches
// every sender, and an object filter matches by identity.
// Selector observers are not retained; block observers are
// held by the center until the returned token is removed.
@interface NSNotificationCenter : NSObject {
    NSMutableArray *_observers;
}
+ (NSNotificationCenter *)defaultCenter;
- (void)addObserver:(id)observer
           selector:(SEL)selector
               name:(NSNotificationName)name
             object:(id)object;
- (id)addObserverForName:(NSNotificationName)name
                  object:(id)object
                   queue:(id)queue
              usingBlock:(void (^)(NSNotification *note))block;
- (void)postNotification:(NSNotification *)notification;
- (void)postNotificationName:(NSNotificationName)name object:(id)object;
- (void)postNotificationName:(NSNotificationName)name
                      object:(id)object
                    userInfo:(NSDictionary *)userInfo;
- (void)removeObserver:(id)observer;
- (void)removeObserver:(id)observer
                  name:(NSNotificationName)name
                object:(id)object;
@end

// NSNotificationQueue: queued notifications in this
// guest process only, posted through its center (the
// default center for defaultQueue and plain init).
// NSPostNow posts at once after queued entries for
// the current mode; NSPostASAP and NSPostWhenIdle
// wait and post on the next run-loop pass, ASAP
// before idle, honoring run-loop modes (nil modes
// means the default mode). The two-argument enqueue
// coalesces on name and sender. Coalescing and
// dequeue match by name and/or sender per the mask;
// mask 0 matches only the identical notification.
// Nil or wrong-type notifications, unknown posting
// styles or mask bits, and empty mode lists raise
// NSInvalidArgumentException. No cross-process or
// distributed notification service exists here and
// none is faked.
typedef NSInteger NSPostingStyle;
enum {
    NSPostWhenIdle = 1,
    NSPostASAP = 2,
    NSPostNow = 3,
};
typedef NSUInteger NSNotificationCoalescing;
enum {
    NSNotificationNoCoalescing = 0,
    NSNotificationCoalescingOnName = 1,
    NSNotificationCoalescingOnSender = 2,
};
@interface NSNotificationQueue : NSObject
+ (NSNotificationQueue *)defaultQueue;
- (instancetype)initWithNotificationCenter:
    (NSNotificationCenter *)notificationCenter;
- (void)enqueueNotification:(NSNotification *)notification
               postingStyle:(NSPostingStyle)postingStyle;
- (void)enqueueNotification:(NSNotification *)notification
               postingStyle:(NSPostingStyle)postingStyle
               coalesceMask:(NSNotificationCoalescing)coalesceMask
                   forModes:(NSArray *)modes;
- (void)dequeueNotificationsMatching:
    (NSNotification *)notification
    coalesceMask:(NSNotificationCoalescing)coalesceMask;
@end

// NSExtensionItem: one extension item in this guest
// process only. Attributed title/content text,
// attachments and userInfo are real values held here;
// nil clears a property. Wrong types (plain string
// title, non-NSItemProvider attachments, non-dictionary
// userInfo, non-NSCoder coder) raise
// NSInvalidArgumentException. There is no extension
// host or share-sheet service here and none is faked,
// so items are only constructed in-process and never
// delivered to a host.
@class NSAttributedString;
@class NSItemProvider;
@class NSCoder;
@interface NSExtensionItem : NSObject
+ (BOOL)supportsSecureCoding;
- (instancetype)initWithCoder:(NSCoder *)coder;
- (void)encodeWithCoder:(NSCoder *)coder;
- (NSAttributedString *)attributedTitle;
- (void)setAttributedTitle:(NSAttributedString *)title;
- (NSAttributedString *)attributedContentText;
- (void)setAttributedContentText:
    (NSAttributedString *)contentText;
- (NSArray *)attachments;
- (void)setAttachments:(NSArray *)attachments;
- (NSDictionary *)userInfo;
- (void)setUserInfo:(NSDictionary *)userInfo;
@end

// NSBackgroundActivityScheduler: identifier and
// scheduling values are real values held in this guest
// process only. There is no background-activity daemon
// here and none is faked, so scheduleWithBlock: records
// the block in-process and it is never invoked (no
// daemon ever grants the activity); shouldDefer is YES
// while a block is pending. Invalidate drops the
// pending block. Invalid identifier, interval,
// tolerance, qualityOfService or a nil block raise
// NSInvalidArgumentException.
typedef NSInteger NSBackgroundActivityResult;
enum {
    NSBackgroundActivityResultFinished = 0,
    NSBackgroundActivityResultDeferred = 1
};
typedef void (^NSBackgroundActivityCompletionHandler)(
    NSBackgroundActivityResult result);
@interface NSBackgroundActivityScheduler : NSObject
- (instancetype)initWithIdentifier:(NSString *)identifier;
- (NSString *)identifier;
- (BOOL)repeats;
- (void)setRepeats:(BOOL)repeats;
- (double)interval;
- (void)setInterval:(double)interval;
- (double)tolerance;
- (void)setTolerance:(double)tolerance;
- (NSInteger)qualityOfService;
- (void)setQualityOfService:(NSInteger)qualityOfService;
- (BOOL)shouldDefer;
- (void)scheduleWithBlock:
    (void (^)(NSBackgroundActivityCompletionHandler
        completionHandler))block;
- (void)invalidate;
@end

// NSAttributedStringMarkdownSourcePosition: one-based
// line/column span held as real values. rangeInString:
// walks the given string (UTF-16 offsets) and answers
// the span, or {NSNotFound, 0} outside it. No markdown
// parser service here, none faked. Negative
// coordinates, end before start, and a nil or
// non-string argument raise NSInvalidArgumentException.
@interface NSAttributedStringMarkdownSourcePosition : NSObject
- (instancetype)initWithStartLine:(int)startLine
    startColumn:(int)startColumn
    endLine:(int)endLine endColumn:(int)endColumn;
- (int)startLine;
- (int)startColumn;
- (int)endLine;
- (int)endColumn;
- (NSRange)rangeInString:(NSString *)string;
@end

// NSDecimalNumberHandler: rounding mode, scale and
// raise-on-error flags held as real values;
// NSDecimalNumber arithmetic rounds through them.
// Plain init and defaultDecimalNumberHandler hold
// plain rounding, NSDecimalNoScale, raise on
// overflow, underflow and divide by zero, not
// exactness. Unknown rounding mode or calculation
// error raises NSInvalidArgumentException.
// exceptionDuringOperation: answers the left
// operand when the matching raise flag is off.
typedef NSUInteger NSRoundingMode;
enum {
    NSRoundPlain = 0,
    NSRoundDown = 1,
    NSRoundUp = 2,
    NSRoundBankers = 3
};
#define NSDecimalNoScale ((short)32767)
typedef NSUInteger NSCalculationError;
enum {
    NSCalculationNoError = 0,
    NSCalculationLossOfPrecision = 1,
    NSCalculationOverflow = 2,
    NSCalculationUnderflow = 3,
    NSCalculationDivideByZero = 4
};
@class NSDecimalNumber;
@interface NSDecimalNumberHandler : NSObject
+ (NSDecimalNumberHandler *)defaultDecimalNumberHandler;
+ (NSDecimalNumberHandler *)
    decimalNumberHandlerWithRoundingMode:(NSRoundingMode)roundingMode
    scale:(short)scale
    raiseOnExactness:(BOOL)exactness
    raiseOnOverflow:(BOOL)overflow
    raiseOnUnderflow:(BOOL)underflow
    raiseOnDivideByZero:(BOOL)divideByZero;
- (instancetype)initWithRoundingMode:(NSRoundingMode)roundingMode
    scale:(short)scale
    raiseOnExactness:(BOOL)exactness
    raiseOnOverflow:(BOOL)overflow
    raiseOnUnderflow:(BOOL)underflow
    raiseOnDivideByZero:(BOOL)divideByZero;
- (NSRoundingMode)roundingMode;
- (short)scale;
- (NSDecimalNumber *)exceptionDuringOperation:(SEL)operation
    error:(NSCalculationError)error
    leftOperand:(NSDecimalNumber *)leftOperand
    rightOperand:(NSDecimalNumber *)rightOperand;
@end

// NSException: name, reason and userInfo held as real
// values in-process. raise and raise:format: raise
// the named exception on the host (bridge vararg and
// va_list expansion included); no guest @try
// unwinding is faked, so an uncaught raise ends the
// guest call. No guest call stack is captured at
// creation, so callStackReturnAddresses and
// callStackSymbols answer empty arrays rather than
// fabricated frames. Nil or empty or non-string
// name, non-string reason, and non-dictionary
// userInfo raise NSInvalidArgumentException. Plain
// init holds an empty name and nil reason/userInfo.
typedef NSString *NSExceptionName;
@interface NSException : NSObject
+ (NSException *)exceptionWithName:(NSExceptionName)name
    reason:(NSString *)reason
    userInfo:(NSDictionary *)userInfo;
+ (void)raise:(NSExceptionName)name
    format:(NSString *)format, ...;
+ (void)raise:(NSExceptionName)name
    format:(NSString *)format
    arguments:(__builtin_va_list)arguments;
- (instancetype)initWithName:(NSExceptionName)name
    reason:(NSString *)reason
    userInfo:(NSDictionary *)userInfo;
- (NSExceptionName)name;
- (NSString *)reason;
- (NSDictionary *)userInfo;
- (void)raise;
- (NSArray *)callStackReturnAddresses;
- (NSArray *)callStackSymbols;
@end

// NSAssertionHandler: +currentHandler is the handler
// held in the current thread's threadDictionary under
// NSAssertionHandlerKey (@"NSAssertionHandler"),
// created and stored there on first use; a custom
// handler installed under that key is returned as-is.
// handleFailure... raises
// NSInternalInconsistencyException on the host with a
// composed reason (method or function, file, line and
// the bridge-expanded description format); no guest
// @try unwinding is faked, so an uncaught failure ends
// the guest call. Empty method or function, nil or
// non-string file, negative line, and nil or
// non-string description raise
// NSInvalidArgumentException.
@interface NSThread : NSObject
+ (NSThread *)currentThread;
- (NSMutableDictionary *)threadDictionary;
@end

@interface NSAssertionHandler : NSObject
+ (NSAssertionHandler *)currentHandler;
- (void)handleFailureInMethod:(SEL)selector
    object:(id)object
    file:(NSString *)fileName
    lineNumber:(NSInteger)line
    description:(NSString *)format, ...;
- (void)handleFailureInFunction:(NSString *)functionName
    file:(NSString *)fileName
    lineNumber:(NSInteger)line
    description:(NSString *)format, ...;
@end

// NSProcessInfo: +processInfo is the singleton for this
// guest process; a plain init is a distinct instance
// sharing the same process state. processName answers
// the setProcessName: value once set, else the basename
// of argv[0]; arguments and environment are fresh copies
// of the installed process values on every call.
// processIdentifier is the host pid, hostName and
// physicalMemory and systemUptime read the host kernel
// (/proc) with fallbacks, processorCount is the host
// parallelism, userName comes from the installed
// environment (USER/LOGNAME, else "mobile"). The guest
// OS version is held at 18.0.0 and operatingSystem is
// NSMACHOperatingSystem (5); this is neither a Mac
// Catalyst app nor an iOS app on a Mac. thermalState is
// nominal (0) and low power mode is off: no host sensor
// reaches this layer, so those are standing answers, not
// sampled readings. beginActivity... holds a live token
// until endActivity: ends it exactly once; ending a nil,
// non-token, or already-ended token raises
// NSInvalidArgumentException, as do a nil, empty, or
// non-string process name or reason, a nil block, and a
// missing or negative-component version struct.
typedef struct {
    NSInteger majorVersion;
    NSInteger minorVersion;
    NSInteger patchVersion;
} NSOperatingSystemVersion;
typedef NSUInteger NSActivityOptions;
typedef NSInteger NSProcessInfoThermalState;
@interface NSProcessInfo : NSObject
+ (NSProcessInfo *)processInfo;
- (NSArray *)arguments;
- (NSDictionary *)environment;
- (int)processIdentifier;
- (NSString *)processName;
- (void)setProcessName:(NSString *)processName;
- (NSString *)hostName;
- (NSString *)operatingSystemVersionString;
- (NSOperatingSystemVersion)operatingSystemVersion;
- (BOOL)isOperatingSystemAtLeastVersion:
    (NSOperatingSystemVersion)version;
- (NSUInteger)operatingSystem;
- (NSString *)operatingSystemName;
- (BOOL)isMacCatalystApp;
- (BOOL)isiOSAppOnMac;
- (double)systemUptime;
- (NSString *)globallyUniqueString;
- (NSString *)userName;
- (NSString *)fullUserName;
- (NSProcessInfoThermalState)thermalState;
- (BOOL)isLowPowerModeEnabled;
- (NSUInteger)physicalMemory;
- (NSUInteger)processorCount;
- (NSUInteger)activeProcessorCount;
- (id)beginActivityWithOptions:(NSActivityOptions)options
    reason:(NSString *)reason;
- (void)endActivity:(id)activity;
- (void)performActivityWithOptions:(NSActivityOptions)options
    reason:(NSString *)reason
    usingBlock:(void (^)(void))block;
- (void)performExpiringActivityWithReason:(NSString *)reason
    usingBlock:(void (^)(BOOL expired))block;
- (void)disableSuddenTermination;
- (void)enableSuddenTermination;
- (void)disableAutomaticTermination:(NSString *)reason;
- (void)enableAutomaticTermination:(NSString *)reason;
- (BOOL)automaticTerminationSupportEnabled;
- (void)setAutomaticTerminationSupportEnabled:(BOOL)enabled;
@end

// NSURLResponse: URL, MIME type, expected length and
// text encoding held as real values in-process.
// suggestedFilename derives from Content-Disposition,
// else the URL's last path component percent-decoded
// with a MIME extension appended when it has none,
// else "Unknown". A non-NSURL URL, empty or non-string
// MIME type or text encoding, and an expected length
// below NSURLResponseUnknownLength raise
// NSInvalidArgumentException. Plain init holds nil
// URL/MIME/encoding and the unknown length.
#define NSURLResponseUnknownLength ((NSInteger)-1)
@interface NSURLResponse : NSObject
- (id)initWithURL:(NSURL *)url
         MIMEType:(NSString *)mimeType
expectedContentLength:(NSInteger)length
 textEncodingName:(NSString *)name;
- (NSURL *)URL;
- (NSString *)MIMEType;
- (NSInteger)expectedContentLength;
- (NSString *)textEncodingName;
- (NSString *)suggestedFilename;
@end

// NSHTTPURLResponse: status code and header fields
// held as real values in-process. MIMEType,
// textEncodingName and expectedContentLength derive
// from the Content-Type (with charset) and
// Content-Length headers; a bad or missing length is
// NSURLResponseUnknownLength. Header lookup is
// case-insensitive with nil when absent, and
// allHeaderFields is a fresh dictionary each call.
// A non-NSURL URL, non-string HTTP version,
// non-dictionary headerFields, or non-string header
// name or value raises NSInvalidArgumentException.
@interface NSHTTPURLResponse : NSURLResponse
+ (NSString *)localizedStringForStatusCode:(NSInteger)statusCode;
- (id)initWithURL:(NSURL *)url
       statusCode:(NSInteger)statusCode
      HTTPVersion:(NSString *)httpVersion
     headerFields:(NSDictionary *)headerFields;
- (NSInteger)statusCode;
- (NSDictionary *)allHeaderFields;
- (NSString *)valueForHTTPHeaderField:(NSString *)field;
@end

// NSCachedURLResponse: response, data, userInfo and
// storagePolicy held as real values in-process. A
// non-NSURLResponse response, non-NSData data,
// non-dictionary userInfo, or a storagePolicy outside
// 0-2 raises NSInvalidArgumentException. The
// two-argument init holds nil userInfo with policy
// Allowed; plain init holds nil response, data and
// userInfo with policy Allowed.
typedef NSUInteger NSURLCacheStoragePolicy;
enum {
    NSURLCacheStorageAllowed = 0,
    NSURLCacheStorageAllowedInMemoryOnly = 1,
    NSURLCacheStorageNotAllowed = 2
};
@interface NSCachedURLResponse : NSObject
- (id)initWithResponse:(NSURLResponse *)response
                  data:(NSData *)data;
- (id)initWithResponse:(NSURLResponse *)response
                  data:(NSData *)data
              userInfo:(NSDictionary *)userInfo
         storagePolicy:(NSURLCacheStoragePolicy)storagePolicy;
- (NSURLResponse *)response;
- (NSData *)data;
- (NSDictionary *)userInfo;
- (NSURLCacheStoragePolicy)storagePolicy;
@end

// NSURLCache: capacities, disk path and cached
// responses held as real values in-process keyed
// by request URL. A negative capacity, a
// non-string disk path, a non-NSURL directory URL,
// a nil or non-NSURLRequest request, or a nil or
// non-NSCachedURLResponse cached response raises
// NSInvalidArgumentException; nothing is coerced.
// Nil disk path and directory URL are held as
// none. Plain init holds the default capacities
// and no entries.
@class NSURLRequest;
@interface NSURLCache : NSObject
+ (NSURLCache *)sharedURLCache;
+ (void)setSharedURLCache:(NSURLCache *)cache;
- (id)initWithMemoryCapacity:(NSUInteger)memoryCapacity
                diskCapacity:(NSUInteger)diskCapacity
                    diskPath:(NSString *)path;
- (id)initWithMemoryCapacity:(NSUInteger)memoryCapacity
                diskCapacity:(NSUInteger)diskCapacity
                directoryURL:(NSURL *)url;
- (NSUInteger)memoryCapacity;
- (void)setMemoryCapacity:(NSUInteger)memoryCapacity;
- (NSUInteger)diskCapacity;
- (void)setDiskCapacity:(NSUInteger)diskCapacity;
- (NSUInteger)currentMemoryUsage;
- (NSUInteger)currentDiskUsage;
- (NSCachedURLResponse *)cachedResponseForRequest:
    (NSURLRequest *)request;
- (void)storeCachedResponse:(NSCachedURLResponse *)cachedResponse
                 forRequest:(NSURLRequest *)request;
- (void)removeCachedResponseForRequest:
    (NSURLRequest *)request;
- (void)removeAllCachedResponses;
@end

// NSURLSessionConfiguration: identifier, flags,
// timeouts, connection limit, headers, storages,
// policies, service and multipath types, TLS
// bounds, shared container, proxy dictionary and
// protocol classes held as real values in-process.
// A nil or non-string background identifier, a
// negative or NaN timeout, a negative connection
// limit, an out-of-range policy, service,
// multipath or TLS value, a non-dictionary
// headers or proxy value, a non-string header
// name or shared container, a wrong-type storage,
// or a non-array protocol classes value raises
// NSInvalidArgumentException; nothing is coerced.
// Nil headers, storages, shared container, proxy
// dictionary and protocol classes are held as
// none or empty. Plain init holds the default
// configuration.
@class NSHTTPCookieStorage;
@class NSURLCache;
@class NSURLCredentialStorage;
typedef NSUInteger NSURLRequestCachePolicy;
enum {
    NSURLRequestUseProtocolCachePolicy = 0,
    NSURLRequestReloadIgnoringLocalCacheData = 1,
    NSURLRequestReturnCacheDataElseLoad = 2,
    NSURLRequestReturnCacheDataDontLoad = 3,
    NSURLRequestReloadIgnoringLocalAndRemoteCacheData = 4,
    NSURLRequestReloadRevalidatingCacheData = 5
};
typedef NSUInteger NSURLRequestNetworkServiceType;
enum {
    NSURLNetworkServiceTypeDefault = 0,
    NSURLNetworkServiceTypeVoIP = 1,
    NSURLNetworkServiceTypeVideo = 2,
    NSURLNetworkServiceTypeBackground = 3,
    NSURLNetworkServiceTypeVoice = 4,
    NSURLNetworkServiceTypeResponsiveData = 5,
    NSURLNetworkServiceTypeAVStreaming = 6,
    NSURLNetworkServiceTypeResponsiveAV = 7,
    NSURLNetworkServiceTypeCallSignaling = 8
};
typedef NSInteger NSURLSessionMultipathServiceType;
enum {
    NSURLSessionMultipathServiceTypeNone = 0,
    NSURLSessionMultipathServiceTypeHandover = 1,
    NSURLSessionMultipathServiceTypeInteractive = 2,
    NSURLSessionMultipathServiceTypeAggregate = 3
};
typedef unsigned short tls_protocol_version_t;
enum {
    tls_protocol_version_TLSv10 = 769,
    tls_protocol_version_TLSv11 = 770,
    tls_protocol_version_TLSv12 = 771,
    tls_protocol_version_TLSv13 = 772
};
@interface NSURLSessionConfiguration : NSObject
+ (NSURLSessionConfiguration *)defaultSessionConfiguration;
+ (NSURLSessionConfiguration *)ephemeralSessionConfiguration;
+ (NSURLSessionConfiguration *)
    backgroundSessionConfigurationWithIdentifier:
        (NSString *)identifier;
- (NSString *)identifier;
- (BOOL)allowsCellularAccess;
- (void)setAllowsCellularAccess:(BOOL)allows;
- (BOOL)waitsForConnectivity;
- (void)setWaitsForConnectivity:(BOOL)waits;
- (double)timeoutIntervalForRequest;
- (void)setTimeoutIntervalForRequest:(double)timeout;
- (double)timeoutIntervalForResource;
- (void)setTimeoutIntervalForResource:(double)timeout;
- (NSInteger)HTTPMaximumConnectionsPerHost;
- (void)setHTTPMaximumConnectionsPerHost:(NSInteger)maximum;
- (NSDictionary *)HTTPAdditionalHeaders;
- (void)setHTTPAdditionalHeaders:(NSDictionary *)headers;
- (NSHTTPCookieStorage *)HTTPCookieStorage;
- (void)setHTTPCookieStorage:(NSHTTPCookieStorage *)storage;
- (NSURLCache *)URLCache;
- (void)setURLCache:(NSURLCache *)cache;
- (NSURLCredentialStorage *)URLCredentialStorage;
- (void)setURLCredentialStorage:
    (NSURLCredentialStorage *)storage;
- (NSHTTPCookieAcceptPolicy)HTTPCookieAcceptPolicy;
- (void)setHTTPCookieAcceptPolicy:
    (NSHTTPCookieAcceptPolicy)policy;
- (NSURLRequestCachePolicy)requestCachePolicy;
- (void)setRequestCachePolicy:
    (NSURLRequestCachePolicy)policy;
- (NSURLRequestNetworkServiceType)networkServiceType;
- (void)setNetworkServiceType:
    (NSURLRequestNetworkServiceType)type;
- (BOOL)sessionSendsLaunchEvents;
- (void)setSessionSendsLaunchEvents:(BOOL)sends;
- (BOOL)discretionary;
- (void)setDiscretionary:(BOOL)discretionary;
- (NSURLSessionMultipathServiceType)multipathServiceType;
- (void)setMultipathServiceType:
    (NSURLSessionMultipathServiceType)type;
- (tls_protocol_version_t)TLSMinimumSupportedProtocolVersion;
- (void)setTLSMinimumSupportedProtocolVersion:
    (tls_protocol_version_t)version;
- (tls_protocol_version_t)TLSMaximumSupportedProtocolVersion;
- (void)setTLSMaximumSupportedProtocolVersion:
    (tls_protocol_version_t)version;
- (BOOL)HTTPShouldSetCookies;
- (void)setHTTPShouldSetCookies:(BOOL)should;
- (NSString *)sharedContainerIdentifier;
- (void)setSharedContainerIdentifier:(NSString *)identifier;
- (NSDictionary *)connectionProxyDictionary;
- (void)setConnectionProxyDictionary:
    (NSDictionary *)dictionary;
- (NSArray *)protocolClasses;
- (void)setProtocolClasses:(NSArray *)classes;
- (BOOL)shouldUseExtendedBackgroundIdleMode;
- (void)setShouldUseExtendedBackgroundIdleMode:(BOOL)should;
@end

// NSBundleResourceRequest: tags, bundle,
// loading priority, accessing state and
// progress held as real values in-process.
// Plain init holds no tags, no bundle,
// priority 0.5 and not accessing; tags init
// deduplicates by name; bundle init holds
// the real bundle, with the main bundle
// when none held. There is no on-demand
// pack download in-process, so begin and
// conditionally-begin only move accessing
// state and answer completion at once, and
// end clears it. A nil or non-NSSet tags
// argument, a non-string or empty tag, a
// non-NSBundle bundle, or a non-finite or
// out-of-range loading priority raises
// NSInvalidArgumentException; nothing is
// coerced or stored and old values stay.
// Equality and hash are by identity; there
// is no copy.
@class NSSet;
@class NSBundle;
@class NSProgress;
@interface NSBundleResourceRequest : NSObject
- (id)initWithTags:(NSSet *)tags;
- (id)initWithTags:(NSSet *)tags
    bundle:(NSBundle *)bundle;
- (NSSet *)tags;
- (double)loadingPriority;
- (void)setLoadingPriority:(double)priority;
- (void)beginAccessingResourcesWithCompletionHandler:
    (void (^)(NSError *error))handler;
- (void)conditionallyBeginAccessingResourcesWithCompletionHandler:
    (void (^)(BOOL resourcesAvailable))handler;
- (void)endAccessingResources;
- (NSProgress *)progress;
- (NSBundle *)bundle;
@end

// NSFileVersion: URL, resolved, discardable
// and removed state held as real values
// in-process. Plain init holds no item,
// unresolved, not discardable and not
// removed; the current version holds the
// real item URL, resolved, with the
// localized name from its path. There is
// no version store in-process, so other
// and conflict versions list empty,
// nonlocal versions answer empty,
// persistent identifiers are never minted
// and answer nil, and saving computer,
// modification date and persistent
// identifier are nil with no conflict.
// Replace copies the held item contents
// for real and remove marks removed
// idempotently. A nil, non-URL or
// non-file URL, a nil persistent
// identifier, replace options other than
// 0 or 1, or a non-BOOL resolved or
// discardable raises
// NSInvalidArgumentException; nothing is
// coerced or stored and old values stay.
// Equality and hash are by identity;
// there is no copy.
@class NSURL;
@class NSDate;
@interface NSFileVersion : NSObject
+ (NSArray *)otherVersionsOfItemAtURL:(NSURL *)url;
+ (NSArray *)unresolvedConflictVersionsOfItemAtURL:
    (NSURL *)url;
+ (NSFileVersion *)currentVersionOfItemAtURL:
    (NSURL *)url;
+ (NSFileVersion *)versionOfItemAtURL:(NSURL *)url
    forPersistentIdentifier:(id)identifier;
+ (BOOL)removeOtherVersionsOfItemAtURL:(NSURL *)url
    error:(NSError **)error;
- (NSURL *)URL;
- (NSString *)localizedName;
- (NSString *)localizedNameOfSavingComputer;
- (NSDate *)modificationDate;
- (id)persistentIdentifier;
- (BOOL)isResolved;
- (void)setResolved:(BOOL)resolved;
- (BOOL)isConflict;
- (BOOL)isDiscardable;
- (void)setDiscardable:(BOOL)discardable;
- (BOOL)replaceItemAtURL:(NSURL *)url
    options:(NSUInteger)options
    error:(NSError **)error;
- (BOOL)removeAndReturnError:(NSError **)error;
@end

// NSPort: validity, delegate and scheduled
// run-loop modes held as real values
// in-process. Plain init and the port factory
// hold a valid port with no delegate and no
// scheduled modes; scheduling is deduplicated
// and removing clears the run-loop entry;
// invalidate is idempotent. There is no port
// transport in-process, so sendBeforeDate
// delivers nothing, fires no delegate callback
// and answers NO, and reserved space is zero.
// A nil or non-NSRunLoop run loop, a nil,
// non-string or empty mode, a nil or
// non-NSDate date, non-array components, a
// non-NSPort sender, or a negative reserved
// length raises NSInvalidArgumentException;
// nothing is coerced or stored and old values
// stay. Equality and hash are by identity;
// there is no copy.
@class NSRunLoop;
@class NSDate;
@protocol NSPortDelegate
@end
@interface NSPort : NSObject
+ (NSPort *)port;
- (BOOL)isValid;
- (void)invalidate;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)scheduleInRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)removeFromRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (BOOL)sendBeforeDate:(NSDate *)limitDate
    msgid:(NSUInteger)msgID
    components:(NSArray *)components
    from:(NSPort *)receivePort
    reserved:(NSUInteger)headerSpaceReserved;
- (NSUInteger)reservedSpaceLength;
@end

// NSMachPort: mach port name, validity,
// delegate and scheduled run-loop modes
// held as real values in-process. Plain
// init holds valid with no mach name;
// initWithMachPort and the factories hold
// the real mach_port_t name, name 0 holds
// invalid, deallocate options 0 to 3. No
// kernel port is minted or looked up and
// there is no port transport in-process,
// so sendBeforeDate delivers nothing and
// reserved space is zero. Invalidate is
// idempotent and keeps the name. A
// negative or over-mach_port_t name, a
// non-integer name, or options outside
// 0 to 3 raises NSInvalidArgumentException;
// nothing is coerced or stored and old
// values stay. Equality and hash are by
// identity; there is no copy.
@interface NSMachPort : NSPort
+ (NSMachPort *)portWithMachPort:(unsigned int)machPort;
+ (NSMachPort *)portWithMachPort:(unsigned int)machPort
    options:(NSUInteger)options;
- (id)initWithMachPort:(unsigned int)machPort;
- (id)initWithMachPort:(unsigned int)machPort
    options:(NSUInteger)options;
- (unsigned int)machPort;
@end

// NSMessagePort: validity, delegate and
// scheduled run-loop modes held as real
// values in-process. Plain init and the
// port factory hold a valid port with no
// delegate and no scheduled modes;
// scheduling is deduplicated, removing
// clears the entry, and invalidate is
// idempotent. There is no port transport
// in-process, so sendBeforeDate delivers
// nothing, fires no delegate callback and
// answers NO, and reserved space is zero.
// A nil or non-NSRunLoop run loop, a nil,
// non-string or empty mode, a nil or
// non-NSDate date, non-array components, a
// non-NSPort sender, or a negative reserved
// length raises NSInvalidArgumentException;
// nothing is coerced or stored and old
// values stay. machPort and the name-server
// selectors are not NSMessagePort selectors.
// Equality and hash are by identity; there
// is no copy.
@interface NSMessagePort : NSPort
+ (NSMessagePort *)port;
@end

// NSPortNameServer: abstract base for the
// port name servers. Registered names are
// held as real values in-process: a
// registered name answers its port, a
// duplicate name is refused with the old
// port staying, removing an absent name
// answers NO, and names lists the held
// names. There is no name-server service
// or remote host in-process, so a non-nil
// host lookup answers nil. A nil,
// non-string or empty name, a non-string
// host, or a nil or non-NSPort port raises
// NSInvalidArgumentException; nothing is
// coerced or stored and the registry
// stays. Equality and hash are by
// identity; there is no copy.
@interface NSPortNameServer : NSObject
+ (NSPortNameServer *)systemDefaultPortNameServer;
- (NSPort *)portForName:(NSString *)name;
- (NSPort *)portForName:(NSString *)name
    host:(NSString *)host;
- (BOOL)registerPort:(NSPort *)port
    name:(NSString *)name;
- (BOOL)removePortForName:(NSString *)name;
- (NSArray *)names;
@end

// NSMachBootstrapServer: one shared
// registry in-process; sharedInstance
// always answers the same server and
// registered names are held as real
// values. There is no bootstrap service
// or remote host in-process, so a non-nil
// host lookup answers nil.
// systemDefaultPortNameServer is an
// NSPortNameServer selector, not a
// bootstrap-server selector, and the port
// selectors do not leak onto the name
// server. Invalid names, hosts and ports
// raise NSInvalidArgumentException with
// the registry staying. Equality and hash
// are by identity; there is no copy.
@interface NSMachBootstrapServer : NSPortNameServer
+ (NSMachBootstrapServer *)sharedInstance;
@end

// NSMessagePortNameServer: one shared
// registry in-process, and the system
// default name server in-process because
// no other name service exists here. Its
// registry is its own, apart from the
// bootstrap server. Registered names are
// held as real values; a non-nil host
// lookup answers nil with no name service
// or remote host in-process. Invalid
// names, hosts and ports (including a
// name-server port) raise
// NSInvalidArgumentException with the
// registry staying. The port selectors
// do not leak onto the name server.
// Equality and hash are by identity;
// there is no copy.
@interface NSMessagePortNameServer : NSPortNameServer
+ (NSMessagePortNameServer *)sharedInstance;
@end

// NSDistributedLock: path, held state and
// lock date held as real values in-process
// with contention by path across lock
// objects in this process; no lock
// directory is created on disk and no
// other process is arbitrated with. Plain
// init holds no path and no lock, and
// lock operations with no path held
// raise. initWithPath: and lockWithPath:
// hold the validated non-empty path
// unlocked. tryLock holds the lock and
// its date only when no lock object at
// the same path holds it, answering false
// otherwise; unlock releases this object
// hold and breakLock breaks every hold at
// the path. lockDate answers the held
// date at the path or nil when unlocked.
// Nil, non-string or empty paths raise
// NSInvalidArgumentException with old
// values staying. Lock selectors do not
// leak onto ports and port selectors do
// not leak onto the lock. Equality and
// hash are by identity; there is no copy.
@interface NSDistributedLock : NSObject
+ (NSDistributedLock *)lockWithPath:(NSString *)path;
- (id)initWithPath:(NSString *)path;
- (BOOL)tryLock;
- (void)unlock;
- (void)breakLock;
- (NSDate *)lockDate;
@end

// NSPortCoder: receive port, send port,
// components and encoded port objects held
// as real values in-process. Plain init
// holds no ports and no components;
// initWithReceivePort:sendPort:components:
// and the factory hold the validated ports
// and a copy of the components.
// encodePortObject: holds the port in
// order and decodePortObject answers held
// ports back FIFO, nil when none. isBycopy
// and isByref answer false, connection
// answers nil with no NSConnection created,
// and dispatch clears the components and
// encoded ports with no port message sent
// or received in-process. A non-NSPort
// port, non-array components, or a
// component neither NSData nor NSPort
// raises NSInvalidArgumentException with
// old values staying. Coder selectors do
// not leak onto ports and port selectors
// do not leak onto the coder. Equality and
// hash are by identity; there is no copy.
@class NSConnection;
@interface NSPortCoder : NSObject
+ (NSPortCoder *)portCoderWithReceivePort:(NSPort *)receivePort
    sendPort:(NSPort *)sendPort
    components:(NSArray *)components;
- (id)initWithReceivePort:(NSPort *)receivePort
    sendPort:(NSPort *)sendPort
    components:(NSArray *)components;
- (NSConnection *)connection;
- (void)encodePortObject:(NSPort *)port;
- (NSPort *)decodePortObject;
- (BOOL)isBycopy;
- (BOOL)isByref;
- (void)dispatch;
@end

// NSDistantObject: target or local object
// and proxy protocol held as real values
// in-process. Plain init and initWithCoder:
// hold no target; initWithTarget:connection:,
// initWithLocal:connection: and the proxy
// factories hold the validated object.
// setProtocolForProxy: holds or clears the
// protocol. connectionForProxy answers nil
// with no NSConnection created and no
// message forwarded anywhere. A nil target,
// a non-nil connection, or a non-object
// value raises NSInvalidArgumentException
// with old values staying. Proxy selectors
// do not leak onto other objects and their
// selectors do not leak onto the proxy.
// Equality and hash are by identity; there
// is no copy.
@interface NSDistantObject : NSObject
+ (NSDistantObject *)proxyWithTarget:(id)target
    connection:(NSConnection *)connection;
+ (NSDistantObject *)proxyWithLocal:(id)local
    connection:(NSConnection *)connection;
- (id)initWithTarget:(id)target
    connection:(NSConnection *)connection;
- (id)initWithLocal:(id)local
    connection:(NSConnection *)connection;
- (id)initWithCoder:(NSCoder *)coder;
- (void)setProtocolForProxy:(void *)protocol;
- (NSConnection *)connectionForProxy;
@end

// NSConnection: receive and send ports,
// root object, delegate, request modes
// and timeouts held as real values
// in-process. Plain init holds no ports,
// no root object and no delegate, with
// the default request mode and zero
// timeouts, and is valid.
// initWithReceivePort:sendPort: and the
// factory hold the validated ports.
// setRootObject: and setDelegate: hold
// or clear, addRequestMode: and
// removeRequestMode: hold modes without
// duplicates, and setRequestTimeout: and
// setReplyTimeout: hold finite
// non-negative seconds. invalidate makes
// isValid false and re-init restores
// validity. No port message is sent or
// received and no distant object is
// vended. A non-NSPort port, a non-object
// root or delegate, a bad timeout, or a
// bad request mode raises
// NSInvalidArgumentException with old
// values staying. Connection selectors
// do not leak onto ports and port
// selectors do not leak onto the
// connection. Equality and hash are by
// identity; there is no copy.
@interface NSConnection : NSObject
+ (NSConnection *)connectionWithReceivePort:(NSPort *)receivePort
    sendPort:(NSPort *)sendPort;
- (id)initWithReceivePort:(NSPort *)receivePort
    sendPort:(NSPort *)sendPort;
- (NSPort *)receivePort;
- (NSPort *)sendPort;
- (id)rootObject;
- (void)setRootObject:(id)rootObject;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSArray *)requestModes;
- (void)addRequestMode:(NSString *)mode;
- (void)removeRequestMode:(NSString *)mode;
- (double)requestTimeout;
- (void)setRequestTimeout:(double)timeout;
- (double)replyTimeout;
- (void)setReplyTimeout:(double)timeout;
- (BOOL)isValid;
- (void)invalidate;
@end

// NSProtocolChecker: target and protocol
// held as real values in-process. Plain
// init holds no target and no protocol.
// initWithTarget:protocol: and the factory
// hold the validated target and protocol,
// answered back by target and protocol.
// No message is checked against the
// protocol or forwarded to the target.
// A nil or non-object target or protocol
// raises NSInvalidArgumentException with
// old values staying. Checker selectors
// do not leak onto other objects and
// their selectors do not leak onto the
// checker. Equality and hash are by
// identity; there is no copy.
@interface NSProtocolChecker : NSObject
+ (NSProtocolChecker *)protocolCheckerWithTarget:(id)target
    protocol:(void *)protocol;
- (id)initWithTarget:(id)target
    protocol:(void *)protocol;
- (id)target;
- (void *)protocol;
@end

// NSDistantObjectRequest: reply exception
// held as a real value in-process. Plain
// init holds no reply exception and has
// not replied; connection, conversation
// and invocation answer nil with no
// connection or invocation created.
// replyWithException: holds a nil or
// object exception and marks the request
// replied, with no reply sent anywhere.
// A non-object exception raises
// NSInvalidArgumentException with old
// values staying. Request selectors do
// not leak onto other objects and their
// selectors do not leak onto the request.
// Equality and hash are by identity;
// there is no copy.
@interface NSDistantObjectRequest : NSObject
- (id)connection;
- (id)conversation;
- (id)invocation;
- (void)replyWithException:(NSException *)exception;
@end

// NSAttributedStringMarkdownParsingOptions:
// flags, failure policy, interpreted syntax
// and language code held as real values
// in-process; no markdown is parsed
// anywhere. Plain init holds Apple
// defaults: extended attributes and
// source-position attributes off, failure
// policy 0, interpreted syntax 0, no
// language code. Setters hold validated
// flags, policy, syntax and an NSString-
// or-nil language code. Out-of-range
// policy or syntax, a non-boolean flag,
// or a non-string or empty language code
// raises NSInvalidArgumentException with
// old values staying. Re-init restores
// defaults. Option selectors do not leak
// onto other objects and their selectors
// do not leak onto the options. Equality
// and hash are by identity; no copy.
@interface NSAttributedStringMarkdownParsingOptions : NSObject
- (BOOL)allowsExtendedAttributes;
- (void)setAllowsExtendedAttributes:(BOOL)flag;
- (BOOL)appliesSourcePositionAttributes;
- (void)setAppliesSourcePositionAttributes:(BOOL)flag;
- (NSInteger)failurePolicy;
- (void)setFailurePolicy:(NSInteger)policy;
- (NSInteger)interpretedSyntax;
- (void)setInterpretedSyntax:(NSInteger)syntax;
- (NSString *)languageCode;
- (void)setLanguageCode:(NSString *)code;
@end

// NSClassDescription: described class and
// registered description/class pair held
// as real values in-process; no scripting
// suite is loaded and no class is
// introspected anywhere. Plain init holds
// no described class and no registration.
// initWithFor: and initWithForClass: hold
// the validated described class.
// attributeKeys, toOneRelationshipKeys
// and toManyRelationshipKeys answer real
// empty arrays. inverseForRelationshipKey:
// answers nil for a valid key, as no
// inverse is held. register:for: holds
// the validated pair;
// invalidateClassDescriptionCache clears
// the held registration. Nil or non-object
// class or description, or a non-string
// or empty key, raises
// NSInvalidArgumentException with old
// values staying. Re-init clears described
// and registration. Description selectors
// do not leak onto other objects and their
// selectors do not leak onto the
// description. Equality and hash are by
// identity; no copy.
@interface NSClassDescription : NSObject
- (id)initWithFor:(id)describedClass;
- (id)initWithForClass:(id)describedClass;
- (NSArray *)attributeKeys;
- (NSArray *)toOneRelationshipKeys;
- (NSArray *)toManyRelationshipKeys;
- (NSString *)inverseForRelationshipKey:(NSString *)key;
- (void)register:(NSClassDescription *)description for:(id)describedClass;
- (void)invalidateClassDescriptionCache;
@end

// NSScriptClassDescription: suite name,
// class name and the suite dictionary held
// as real values in-process; key,
// Apple-event-code and command queries
// read the held dictionary when it is
// host-readable, a guest dictionary is
// held opaque answering empty, false or
// nil. No scripting suite is loaded from
// disk and no Apple Event is sent. Plain
// init holds no names or dictionary.
// initWithFor: holds the validated
// described class;
// initWithSuiteName:className:dictionary:
// holds the validated names and
// dictionary. Nil, non-string or empty
// names or keys, a nil or non-object
// dictionary or described class, or a
// non-integer event code raises
// NSInvalidArgumentException with old
// values staying. Re-init clears all held
// values. Script description selectors do
// not leak onto other objects and their
// selectors do not leak onto the
// description. Equality and hash are by
// identity; no copy.
@interface NSScriptClassDescription : NSObject
- (id)initWithFor:(id)describedClass;
- (id)initWithSuiteName:(NSString *)suiteName
    className:(NSString *)className
    dictionary:(NSDictionary *)dictionary;
- (NSString *)suiteName;
- (NSString *)className;
- (NSString *)implementationClassName;
- (unsigned int)appleEventCode;
- (BOOL)matchesAppleEventCode:(unsigned int)code;
- (NSString *)keyWithAppleEventCode:(unsigned int)code;
- (unsigned int)appleEventCodeForKey:(NSString *)key;
- (NSString *)defaultSubcontainerAttributeKey;
- (NSArray *)attributeKeys;
- (NSArray *)toOneRelationshipKeys;
- (NSArray *)toManyRelationshipKeys;
- (NSString *)inverseForRelationshipKey:(NSString *)key;
- (id)forKey:(NSString *)key;
- (BOOL)hasPropertyForKey:(NSString *)key;
- (BOOL)hasReadablePropertyForKey:(NSString *)key;
- (BOOL)hasWritablePropertyForKey:(NSString *)key;
- (BOOL)isReadOnlyKey:(NSString *)key;
- (BOOL)hasOrderedToManyRelationshipForKey:(NSString *)key;
- (BOOL)isLocationRequiredToCreateForKey:(NSString *)key;
- (NSString *)typeForKey:(NSString *)key;
- (BOOL)supportsCommand:(NSString *)commandName;
- (SEL)selectorForCommand:(NSString *)commandName;
@end

// NSScriptCoercionHandler: registered
// coercers held as real (from class, to
// class, coercer, selector) values
// in-process; re-registering a pair
// replaces it. Plain init holds none.
// The shared handler is one singleton.
// coerceValue:toClass: runs built-in
// NSString, NSNumber, NSURL, NSArray and
// NSSet coercions for real and dispatches
// a registered host-readable coercer its
// selector with the value; a guest
// coercer is held opaque and the value
// returns unchanged, as it does when no
// coercion is known. No Apple Event is
// sent. A nil or non-object coercer or
// class, an empty selector, or a nil to
// class raises NSInvalidArgumentException
// with old registrations staying. Re-init
// clears all coercers. Coercion selectors
// do not leak onto other objects and
// their selectors do not leak onto the
// handler. Equality and hash are by
// identity; no copy.
@interface NSScriptCoercionHandler : NSObject
+ (NSScriptCoercionHandler *)sharedCoercionHandler;
- (void)registerCoercer:(id)coercer
    selector:(SEL)selector
    toConvertFromClass:(Class)fromClass
    toClass:(Class)toClass;
- (id)coerceValue:(id)value toClass:(Class)toClass;
@end

// NSScriptCommand: command description,
// arguments, direct parameter, receivers
// specifier, Apple event and script error
// state held as real values in-process.
// Plain init holds none and is not well
// formed; initWithCommandDescription:
// holds the validated description.
// evaluatedArguments answers the held
// dictionary or an empty one;
// evaluatedReceivers the held specifier
// in an array or an empty array. The base
// command has no verb implementation
// in-process, so executeCommand and
// performDefaultImplementation answer nil
// and no Apple Event is sent or received.
// suspendExecution marks suspended and
// resumeExecutionWithResult: holds the
// result and clears it. The current
// command is nil outside execute. A nil
// or non-object description or coder, a
// non-object held value, a non-integer
// error number or a non-string error
// string raises NSInvalidArgumentException
// with old values staying; nil clears the
// object setters. Re-init clears all held
// values. Command selectors do not leak
// onto other objects and their selectors
// do not leak onto the command. Equality
// and hash are by identity; no copy.
@interface NSScriptCommand : NSObject
+ (NSScriptCommand *)currentCommand;
- (id)initWithCommandDescription:(id)description;
- (id)commandDescription;
- (id)appleEvent;
- (void)setAppleEvent:(id)event;
- (NSDictionary *)arguments;
- (void)setArguments:(NSDictionary *)arguments;
- (id)directParameter;
- (void)setDirectParameter:(id)parameter;
- (id)receiversSpecifier;
- (void)setReceiversSpecifier:(id)specifier;
- (NSDictionary *)evaluatedArguments;
- (NSArray *)evaluatedReceivers;
- (BOOL)isWellFormed;
- (id)executeCommand;
- (id)performDefaultImplementation;
- (BOOL)suspendExecution;
- (void)resumeExecutionWithResult:(id)result;
- (NSInteger)scriptErrorNumber;
- (void)setScriptErrorNumber:(NSInteger)number;
- (NSString *)scriptErrorString;
- (void)setScriptErrorString:(NSString *)string;
- (id)scriptErrorOffendingObjectDescriptor;
- (void)setScriptErrorOffendingObjectDescriptor:(id)descriptor;
- (id)scriptErrorExpectedTypeDescriptor;
- (void)setScriptErrorExpectedTypeDescriptor:(id)descriptor;
@end

// NSCountCommand: subclass of
// NSScriptCommand with no extra
// selectors of its own. Held
// command description, arguments,
// direct parameter, receivers
// specifier, Apple event, error
// and suspension state as real
// values in-process; a guest
// receivers specifier is held
// opaque by address. Plain init
// holds none and counts 0.
// executeCommand, execute and
// performDefaultImplementation
// count the held receivers
// specifier entry as
// evaluatedReceivers answers it
// (1 held, 0 none) as an
// NSNumber; no object graph is
// evaluated and no Apple Event
// is built or sent. Nil or
// non-object command description
// or coder, non-object setters
// or non-integer error number
// raise NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Key, save-options and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
@interface NSCountCommand : NSScriptCommand
@end

// NSExistsCommand: subclass of
// NSScriptCommand with no extra
// selectors of its own. Held
// command description, arguments,
// direct parameter, receivers
// specifier, Apple event, error
// and suspension state as real
// values in-process; a guest
// receivers specifier is held
// opaque by address. Plain init
// holds none and exists false.
// executeCommand, execute and
// performDefaultImplementation
// answer whether the held
// receivers specifier entry
// exists as evaluatedReceivers
// answers it (true held, false
// none) as an NSNumber bool; no
// object graph is evaluated and
// no Apple Event is built or
// sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Key, save-options and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
@interface NSExistsCommand : NSScriptCommand
@end

// NSGetCommand: subclass of
// NSScriptCommand with no extra
// selectors of its own. Held
// command description, arguments,
// direct parameter, receivers
// specifier, Apple event, error
// and suspension state as real
// values in-process; a guest
// receivers specifier is held
// opaque by address. Plain init
// holds none and get answers an
// empty array. executeCommand,
// execute and
// performDefaultImplementation
// answer the held receivers
// specifier entry as
// evaluatedReceivers answers it
// (one-entry array held host,
// empty none or guest opaque);
// no object graph is evaluated
// and no Apple Event is built or
// sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Key, save-options and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
@interface NSGetCommand : NSScriptCommand
@end

// NSCloneCommand: subclass of
// NSScriptCommand with its own
// keySpecifier. Held command
// description, arguments, direct
// parameter, receivers and key
// specifiers, Apple event, error
// and suspension state as real
// values in-process.
// setReceiversSpecifier: splits a
// host specifier for real: its
// container specifier becomes the
// receivers specifier and the
// passed specifier itself becomes
// the key specifier; a guest or
// non-specifier value cannot be
// split in-process and is held as
// both, nil clears both. Plain
// init holds none. executeCommand,
// execute and
// performDefaultImplementation
// answer nil and nothing is
// cloned: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Save-options and other objects'
// selectors do not leak onto it.
// Equality and hash are by
// identity; no copy.
@interface NSCloneCommand : NSScriptCommand
- (id)keySpecifier;
@end

// NSDeleteCommand: subclass of
// NSScriptCommand with its own
// keySpecifier. Held command
// description, arguments, direct
// parameter, receivers and key
// specifiers, Apple event, error
// and suspension state as real
// values in-process.
// setReceiversSpecifier: splits a
// host specifier for real: its
// container specifier becomes the
// receivers specifier and the
// passed specifier itself becomes
// the key specifier; a guest or
// non-specifier value cannot be
// split in-process and is held as
// both, nil clears both. Plain
// init holds none. executeCommand,
// execute and
// performDefaultImplementation
// answer nil and nothing is
// deleted: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Save-options and other objects'
// selectors do not leak onto it.
// Equality and hash are by
// identity; no copy.
@interface NSDeleteCommand : NSScriptCommand
- (id)keySpecifier;
@end

// NSMoveCommand: subclass of
// NSScriptCommand with its own
// keySpecifier. Held command
// description, arguments, direct
// parameter, receivers and key
// specifiers, Apple event, error
// and suspension state as real
// values in-process.
// setReceiversSpecifier: splits a
// host specifier for real: its
// container specifier becomes the
// receivers specifier and the
// passed specifier itself becomes
// the key specifier; a guest or
// non-specifier value cannot be
// split in-process and is held as
// both, nil clears both. Plain
// init holds none. executeCommand,
// execute and
// performDefaultImplementation
// answer nil and nothing is
// moved: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Save-options and other objects'
// selectors do not leak onto it.
// Equality and hash are by
// identity; no copy.
@interface NSMoveCommand : NSScriptCommand
- (id)keySpecifier;
@end

// NSSetCommand: subclass of
// NSScriptCommand with its own
// keySpecifier. Held command
// description, arguments, direct
// parameter, receivers and key
// specifiers, Apple event, error
// and suspension state as real
// values in-process.
// setReceiversSpecifier: splits a
// host specifier for real: its
// container specifier becomes the
// receivers specifier and the
// passed specifier itself becomes
// the key specifier; a guest or
// non-specifier value cannot be
// split in-process and is held as
// both, nil clears both. Plain
// init holds none. executeCommand,
// execute and
// performDefaultImplementation
// answer nil and nothing is
// set: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Save-options and other objects'
// selectors do not leak onto it.
// Equality and hash are by
// identity; no copy.
@interface NSSetCommand : NSScriptCommand
- (id)keySpecifier;
@end

// NSCloseCommand: subclass of
// NSScriptCommand with its own
// saveOptions. Held command
// description, arguments, direct
// parameter, receivers specifier,
// Apple event, error and
// suspension state as real values
// in-process. saveOptions derives
// for real from the held
// arguments SaveOptions entry
// (NSSaveOptionsYes 0, No 1, Ask
// 2; Ask default when absent or
// guest arguments held opaque).
// Plain init holds none.
// executeCommand, execute and
// performDefaultImplementation
// answer nil and nothing is
// closed: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-dictionary arguments,
// non-integer or out-of-range
// SaveOptions, non-object setters
// or non-integer error number
// raise NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// KeySpecifier, create and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
@interface NSCloseCommand : NSScriptCommand
- (NSUInteger)saveOptions;
@end

// NSCreateCommand: subclass of
// NSScriptCommand with its own
// createClassDescription and
// resolvedKeyDictionary. Held
// command description, arguments,
// direct parameter, receivers
// specifier, Apple event, error
// and suspension state as real
// values in-process. The two own
// values derive for real from the
// held arguments
// CreateClassDescription and
// KeyDictionary entries; absent
// or guest arguments held opaque
// answer nil and an empty
// dictionary. Plain init holds
// none. executeCommand, execute
// and performDefaultImplementation
// answer nil and nothing is
// created: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-dictionary arguments,
// non-NSScriptClassDescription
// CreateClassDescription,
// non-dictionary KeyDictionary,
// non-object setters or
// non-integer error number raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. KeySpecifier,
// saveOptions and other objects'
// selectors do not leak onto it.
// Equality and hash are by
// identity; no copy.
@interface NSCreateCommand : NSScriptCommand
- (id)createClassDescription;
- (NSDictionary *)resolvedKeyDictionary;
@end

// NSQuitCommand: subclass of
// NSScriptCommand with its own
// saveOptions. Held command
// description, arguments, direct
// parameter, receivers specifier,
// Apple event, error and
// suspension state as real values
// in-process. saveOptions derives
// for real from the held
// arguments SaveOptions entry
// (NSSaveOptionsYes 0, No 1, Ask
// 2; Ask default when absent or
// guest arguments held opaque).
// Plain init holds none.
// executeCommand, execute and
// performDefaultImplementation
// answer nil and nothing is
// quit: no scriptable object
// graph in-process, no Apple Event
// built or sent. Nil or non-object
// command description or coder,
// non-dictionary arguments,
// non-integer or out-of-range
// SaveOptions, non-object setters
// or non-integer error number
// raise NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// KeySpecifier, create and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
@interface NSQuitCommand : NSScriptCommand
- (NSUInteger)saveOptions;
@end

// NSScriptCommandDescription: suite
// name, command name and suite
// dictionary held as real values
// in-process. Plain init holds none;
// initWithSuiteName:commandName:
// dictionary: holds the validated names
// and dictionary. Command class, Apple
// event codes, argument and return
// queries read the held dictionary for
// real; a guest dictionary is held
// opaque and queries answer empty,
// zero, false or nil.
// createCommandInstance makes a real
// NSScriptCommand holding this
// description. No scripting suite is
// loaded and no Apple Event is sent.
// Nil, non-string or empty names or
// argument names, a nil or non-object
// dictionary or coder, or a non-object
// zone raises NSInvalidArgumentException
// with old values staying. Re-init
// clears all held values. Description
// selectors do not leak onto other
// objects and their selectors do not
// leak onto the description. Equality
// and hash are by identity; no copy.
@interface NSScriptCommandDescription : NSObject
- (id)initWithSuiteName:(NSString *)suiteName
    commandName:(NSString *)commandName
    dictionary:(NSDictionary *)dictionary;
- (NSString *)suiteName;
- (NSString *)commandName;
- (NSString *)commandClassName;
- (unsigned int)appleEventClassCode;
- (unsigned int)appleEventCode;
- (NSArray *)argumentNames;
- (unsigned int)appleEventCodeForArgumentWithName:
    (NSString *)name;
- (NSString *)typeForArgumentWithName:(NSString *)name;
- (BOOL)isOptionalArgumentWithName:(NSString *)name;
- (NSString *)returnType;
- (unsigned int)appleEventCodeForReturnType;
- (NSScriptCommand *)createCommandInstance;
- (NSScriptCommand *)createCommandInstanceWithZone:
    (id)zone;
@end

// NSScriptExecutionContext: top level
// object, object being tested and range
// container object held as real values
// in-process. The shared context is one
// singleton. Plain init holds none; the
// setters hold validated values and nil
// clears. No script is executed and no
// Apple Event is sent. A nil or
// non-object coder or a non-object held
// value raises NSInvalidArgumentException
// with old values staying. Re-init
// clears all held values. Context
// selectors do not leak onto other
// objects and their selectors do not
// leak onto the context. Equality and
// hash are by identity; no copy.
@interface NSScriptExecutionContext : NSObject
+ (NSScriptExecutionContext *)
    sharedScriptExecutionContext;
- (id)topLevelObject;
- (void)setTopLevelObject:(id)object;
- (id)objectBeingTested;
- (void)setObjectBeingTested:(id)object;
- (id)rangeContainerObject;
- (void)setRangeContainerObject:(id)object;
@end

// NSScriptObjectSpecifier: container
// class description, container
// specifier, key, descriptor and child
// held as real values in-process.
// Plain init holds none;
// initWithContainerClassDescription:
// containerSpecifier:key: and
// initWithContainerSpecifier:key: hold
// the validated values and link this
// specifier as the container
// specifier's child;
// initWithDescriptor: holds the
// descriptor opaque. container answers
// the container specifier;
// containerIsObjectBeingTested and
// containerIsRangeContainerObject read
// the held execution-context values.
// keyClassDescription and an unheld
// descriptor answer nil: no scripting
// suite registry resolves the key and
// no Apple Event descriptor is
// synthesized. Evaluation answers nil
// and holds an evaluation error text
// (error number stays 0): there is no
// container object graph to evaluate
// in-process, no script is executed
// and no Apple Event is sent. Nil or
// non-object class description,
// descriptor, coder or containers, a
// non-object container, or a nil,
// non-string or empty key raises
// NSInvalidArgumentException with old
// values staying. Re-init clears all
// held values. Specifier selectors do
// not leak onto other objects and
// their selectors do not leak onto
// the specifier. Equality and hash
// are by identity; no copy.
@interface NSScriptObjectSpecifier : NSObject
- (id)initWithContainerClassDescription:
    (id)containerClassDescription
    containerSpecifier:
    (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key;
- (id)initWithContainerSpecifier:
    (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key;
- (id)initWithDescriptor:(id)descriptor;
- (id)containerClassDescription;
- (NSScriptObjectSpecifier *)container;
- (NSScriptObjectSpecifier *)child;
- (NSString *)key;
- (id)keyClassDescription;
- (id)descriptor;
- (BOOL)containerIsObjectBeingTested;
- (BOOL)containerIsRangeContainerObject;
- (NSString *)evaluationError;
- (NSInteger)evaluationErrorNumber;
- (id)objectsByEvaluatingSpecifier;
- (id)objectsByEvaluatingWithContainers:
    (NSArray *)containers;
- (id)indicesOfObjectsByEvaluatingWithContainer:
    (id)container count:(NSUInteger *)count;
@end

// NSScriptSuiteRegistry: loaded suites,
// registered descriptions and loaded
// bundles held as real values
// in-process. Plain init holds none.
// The shared registry is one singleton;
// setShared: replaces it with a
// validated registry. loadSuiteWith:
// from: parses a host-readable suite
// dictionary for real (Name,
// AppleEventCode, Classes and Commands
// entries with their codes); a guest
// dictionary is held opaque with no
// suite name claimed. Reloading a named
// suite replaces it. loadSuitesFrom:
// holds the bundle; no scriptSuite
// resource is read from disk, so it
// adds no suites by itself. register:
// folds a host script class or command
// description into its named suite for
// real; any other object is held
// registered with no suite invented.
// suiteNames, appleEventCodeForSuite:,
// suiteForAppleEventCode: and
// bundleForSuite: read held values.
// classDescriptionsInSuite: and
// commandDescriptionsInSuite: answer
// real cached description objects for a
// known suite and nil for an unknown
// one; class and command descriptions
// are also found by Apple event codes.
// aeteResource: answers nil: no aete
// resource is synthesized or loaded
// in-process. No Apple Event is sent.
// Nil or non-object dictionary, bundle,
// coder or registered description, a
// suite dictionary with no non-empty
// Name, a non-dictionary Classes or
// Commands section, a nil, non-string
// or empty suite name, a non-integer
// Apple event code, or a non-registry
// shared value raises
// NSInvalidArgumentException with old
// values staying. Re-init clears all
// held values. Registry selectors do
// not leak onto other objects and their
// selectors do not leak onto the
// registry. Equality and hash are by
// identity; no copy.
@interface NSScriptSuiteRegistry : NSObject
+ (NSScriptSuiteRegistry *)sharedScriptSuiteRegistry;
+ (NSScriptSuiteRegistry *)shared;
+ (void)setShared:(NSScriptSuiteRegistry *)registry;
- (void)loadSuitesFrom:(NSBundle *)bundle;
- (void)loadSuiteWith:(NSDictionary *)suiteDictionary
    from:(NSBundle *)bundle;
- (void)register:(id)description;
- (NSArray *)suiteNames;
- (unsigned int)appleEventCodeForSuite:
    (NSString *)suiteName;
- (NSString *)suiteForAppleEventCode:
    (unsigned int)code;
- (NSBundle *)bundleForSuite:(NSString *)suiteName;
- (id)aeteResource:(NSString *)suiteName;
- (NSArray *)classDescriptionsInSuite:
    (NSString *)suiteName;
- (NSArray *)commandDescriptionsInSuite:
    (NSString *)suiteName;
- (id)classDescriptionWithAppleEventCode:
    (unsigned int)code;
- (id)commandDescriptionWithAppleEventClass:
    (unsigned int)classCode
    andAppleEventCode:(unsigned int)code;
@end

// NSScriptWhoseTest: evaluation count
// and last result held as real values
// in-process. Plain init holds no
// evaluations. The base whose test
// holds no criteria of its own, so
// isTrue answers false whether or not
// the shared execution context holds an
// object being tested (read for real);
// each evaluation is counted and its
// result held. No script is executed
// and no Apple Event is sent. A nil or
// non-object coder raises
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values. Whose-test selectors do not
// leak onto other objects and their
// selectors do not leak onto the test.
// Equality and hash are by identity; no
// copy.
@interface NSScriptWhoseTest : NSObject
- (BOOL)isTrue;
@end

// NSLogicalTest: operator and held
// subtests as real values in-process.
// Plain init holds no operator and no
// subtests, so isTrue is false. And/or/
// not inits hold validated subtests
// (host whose tests, or opaque guest
// addresses never claimed true); isTrue
// evaluates held host subtests for
// real, counting each evaluation. No
// script is executed and no Apple Event
// is sent. Nil, non-test or non-array
// values raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values. Logical-test selectors do not
// leak onto other objects and their
// selectors do not leak onto the test.
// Equality and hash are by identity; no
// copy.
@interface NSLogicalTest : NSScriptWhoseTest
- (instancetype)initWithAndTestWith:
    (NSScriptWhoseTest *)test;
- (instancetype)initWithAndTestWithTests:
    (NSArray *)tests;
- (instancetype)initWithNotTestWith:
    (NSScriptWhoseTest *)test;
- (instancetype)initWithNotTestWithTest:
    (NSScriptWhoseTest *)test;
- (instancetype)initWithOrTestWith:
    (NSScriptWhoseTest *)test;
- (instancetype)initWithOrTestWithTests:
    (NSArray *)tests;
@end

// NSSpecifierTest: held object
// specifier, comparison operator and
// test object as real values
// in-process. Plain init holds no
// specifier, no operator and no test
// object. The specifier inits hold a
// validated NSScriptObjectSpecifier
// (or an opaque guest address), an
// operator in 0-7
// (NSTestComparisonOperation) and any
// held test object. Specifier
// evaluation yields no objects in this
// runtime, so there is no value to
// compare and isTrue is false, counted
// each time; no comparison result is
// invented, no script is executed and
// no Apple Event is sent. Nil,
// non-specifier, out-of-range operator
// or nil test object raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values. Specifier-test selectors do
// not leak onto other objects and their
// selectors do not leak onto the test.
// Equality and hash are by identity; no
// copy.
@interface NSSpecifierTest : NSScriptWhoseTest
- (instancetype)
    initWithObjectSpecifier:
        (NSScriptObjectSpecifier *)specifier
    comparisonOperator:(NSUInteger)op
    test:(id)test;
- (instancetype)
    initWithObjectSpecifier:
        (NSScriptObjectSpecifier *)specifier
    comparisonOperator:(NSUInteger)op
    testObject:(id)testObject;
@end

// NSIndexSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key and integer
// index as real values in-process.
// Plain init holds no index (index
// answers 0, description index: none).
// The index init holds the validated
// values, negative index as given, and
// links as the container specifier's
// child. No object graph is evaluated,
// so evaluation answers nil with an
// error text and error number 0; no
// Apple Event is built or sent. Nil
// class description, non-object
// container, nil, non-string or empty
// key, or nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and index. Index selectors do
// not leak onto the base specifier or
// other objects and their selectors do
// not leak onto it. Equality and hash
// are by identity; no copy. Usable as
// an NSSpecifierTest specifier.
@interface NSIndexSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    index:(NSInteger)index;
- (NSInteger)index;
@end

// NSNameSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key and
// non-empty name as real values
// in-process; a guest name is held
// opaque by address. Plain init holds
// no name. The name init holds the
// validated values and links as the
// container specifier's child. No
// object graph is evaluated, so
// evaluation answers nil with an error
// text and error number 0; no Apple
// Event is built or sent. Nil class
// description, non-object container,
// nil, non-string or empty key or
// name, or nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and name. Name selectors do
// not leak onto the base or index
// specifier or other objects and their
// selectors do not leak onto it.
// Equality and hash are by identity;
// no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSNameSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    name:(NSString *)name;
- (NSString *)name;
@end

// NSPropertySpecifier: subclass of
// NSScriptObjectSpecifier with no
// extra selectors of its own; the
// held key is the property. Container
// class description, container
// specifier and non-empty property
// key held as real values in-process;
// a guest key is held opaque by
// address. Plain init holds no
// property. The container init holds
// the validated values and links as
// the container specifier's child. No
// object graph is evaluated, so
// evaluation answers nil with an
// error text and error number 0; no
// Apple Event is built or sent. Nil
// class description, non-object
// container, nil, non-string or empty
// key, or nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and property. Index, name
// and other objects' selectors do not
// leak onto it. Equality and hash are
// by identity; no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSPropertySpecifier
    : NSScriptObjectSpecifier
@end

// NSRangeSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key and start
// and end specifiers as real values
// in-process; guest specifiers held
// opaque by address. Plain init holds
// no start or end. Both range init
// forms hold the validated values and
// link as the container specifier's
// child. No object graph is
// evaluated, so evaluation answers
// nil with an error text and error
// number 0; no Apple Event is built
// or sent. Nil class description,
// non-object container, nil,
// non-string or empty key, nil or
// non-object start or end, or nil
// coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and start and end. Range
// selectors do not leak onto the base,
// index, name or property specifier or
// other objects and their selectors do
// not leak onto it. Equality and hash
// are by identity; no copy. Usable as
// an NSSpecifierTest specifier.
@interface NSRangeSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    start:(NSScriptObjectSpecifier *)start
    end:(NSScriptObjectSpecifier *)end;
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    startSpecifier:
        (NSScriptObjectSpecifier *)startSpecifier
    endSpecifier:
        (NSScriptObjectSpecifier *)endSpecifier;
- (NSScriptObjectSpecifier *)startSpecifier;
- (NSScriptObjectSpecifier *)endSpecifier;
@end

// NSUniqueIDSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key and unique
// ID as real values in-process; a
// guest unique ID is held opaque by
// address. Plain init holds no unique
// ID. The unique ID init holds the
// validated values and links as the
// container specifier's child. No
// object graph is evaluated, so
// evaluation answers nil with an
// error text and error number 0; no
// Apple Event is built or sent. Nil
// class description, non-object
// container, nil, non-string or empty
// key, nil or non-object unique ID,
// or nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and unique ID. The uniqueID
// selector does not leak onto the
// base, index, name, property or
// range specifier or other objects
// and their selectors do not leak
// onto it. Equality and hash are by
// identity; no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSUniqueIDSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    uniqueID:(id)uniqueID;
- (id)uniqueID;
@end

// NSRelativeSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key, relative
// position and base specifier as real
// values in-process; a guest base
// specifier is held opaque by
// address. Plain init holds no
// relative position or base. The
// relative init holds the validated
// values and links as the container
// specifier's child. No object graph
// is evaluated, so evaluation answers
// nil with an error text and error
// number 0; no Apple Event is built
// or sent. Nil class description,
// non-object container, nil,
// non-string or empty key,
// non-integer relative position, nil
// or non-object base specifier, or
// nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values, relative position and base.
// Relative selectors do not leak onto
// the base, index, name, property,
// range or unique ID specifier or
// other objects and their selectors
// do not leak onto it. Equality and
// hash are by identity; no copy.
// Usable as an NSSpecifierTest
// specifier.
@interface NSRelativeSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    relativePosition:(NSInteger)relativePosition
    baseSpecifier:
        (NSScriptObjectSpecifier *)baseSpecifier;
- (NSInteger)relativePosition;
- (NSScriptObjectSpecifier *)baseSpecifier;
@end

// NSWhoseSpecifier: subclass of
// NSScriptObjectSpecifier holding the
// container class description,
// container specifier, key and whose
// test as real values in-process; a
// guest test is held opaque by
// address. Plain init holds no test
// and zero start and end subelement
// identifier and index. The whose
// init holds the validated values
// and links as the container
// specifier's child. No object graph
// is evaluated, so evaluation answers
// nil with an error text and error
// number 0; no Apple Event is built
// or sent. Nil class description,
// non-object container, nil,
// non-string or empty key, nil,
// non-object or non-whose-test test,
// or nil coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values, test and subelement values.
// Whose selectors do not leak onto
// the base, index, name, property,
// range, unique ID or relative
// specifier or other objects and
// their selectors do not leak onto
// it. Equality and hash are by
// identity; no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSWhoseSpecifier
    : NSScriptObjectSpecifier
- (instancetype)
    initWithContainerClassDescription:
        (id)containerClassDescription
    containerSpecifier:
        (NSScriptObjectSpecifier *)containerSpecifier
    key:(NSString *)key
    test:(NSScriptWhoseTest *)test;
- (NSScriptWhoseTest *)test;
- (NSInteger)startSubelementIdentifier;
- (NSInteger)startSubelementIndex;
- (NSInteger)endSubelementIdentifier;
- (NSInteger)endSubelementIndex;
@end

// NSMiddleSpecifier: subclass of
// NSScriptObjectSpecifier with no
// extra selectors of its own; the
// held key names the middle element
// collection. Container class
// description, container specifier
// and non-empty key held as real
// values in-process; a guest key is
// held opaque by address. Plain init
// holds no key. The container init
// holds the validated values and
// links as the container specifier's
// child. No object graph is
// evaluated, so evaluation answers
// nil with an error text and error
// number 0; no Apple Event is built
// or sent. Nil class description,
// non-object container, nil,
// non-string or empty key, or nil
// coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and key. Index, name,
// property, range, unique ID,
// relative, whose and other objects'
// selectors do not leak onto it.
// Equality and hash are by identity;
// no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSMiddleSpecifier
    : NSScriptObjectSpecifier
@end

// NSRandomSpecifier: subclass of
// NSScriptObjectSpecifier with no
// extra selectors of its own; the
// held key names the random element
// collection. Container class
// description, container specifier
// and non-empty key held as real
// values in-process; a guest key is
// held opaque by address. Plain init
// holds no key. The container init
// holds the validated values and
// links as the container specifier's
// child. No object graph is
// evaluated, so evaluation answers
// nil with an error text and error
// number 0; no Apple Event is built
// or sent. Nil class description,
// non-object container, nil,
// non-string or empty key, or nil
// coder raise
// NSInvalidArgumentException with old
// values staying. Re-init clears held
// values and key. Index, name,
// property, range, unique ID,
// relative, whose and other objects'
// selectors do not leak onto it.
// Equality and hash are by identity;
// no copy. Usable as an
// NSSpecifierTest specifier.
@interface NSRandomSpecifier
    : NSScriptObjectSpecifier
@end

// NSAppleEventDescriptor: NSObject
// subclass holding descriptor type
// FourCC, data bytes and
// list/record/event items and
// attributes as real values
// in-process; a guest descriptor is
// held opaque by address. Plain
// init is the null descriptor.
// String data is UTF-16BE, numbers
// and codes big-endian, dates
// seconds since 1904. Item indexes
// are 1-based; insert at 0 appends.
// aeDesc answers NULL and sending
// answers nil: no AEDesc is built
// and no Apple Event is sent to any
// process. Nil or wrong-type
// values, zero codes or keywords,
// or out-of-range indexes raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. Equality and
// hash are by identity; no copy.
typedef unsigned int AEDescType;
typedef unsigned int AEKeyword;
@interface NSAppleEventDescriptor : NSObject
+ (NSAppleEventDescriptor *)null;
+ (NSAppleEventDescriptor *)list;
+ (NSAppleEventDescriptor *)record;
+ (NSAppleEventDescriptor *)currentProcess;
+ (NSAppleEventDescriptor *)
    descriptorWithDescriptorType:(AEDescType)type
    bytes:(const void *)bytes
    length:(NSUInteger)length;
+ (NSAppleEventDescriptor *)
    descriptorWithDescriptorType:(AEDescType)type
    data:(NSData *)data;
+ (NSAppleEventDescriptor *)
    appleEventWithEventClass:(AEDescType)eventClass
    eventID:(AEDescType)eventID
    targetDescriptor:(NSAppleEventDescriptor *)target
    returnID:(NSInteger)returnID
    transactionID:(NSInteger)transactionID;
- (instancetype)initWithString:(NSString *)string;
- (instancetype)initWithInt32:(int)value;
- (instancetype)initWithBoolean:(BOOL)value;
- (instancetype)initWithDouble:(double)value;
- (instancetype)initWithEnumCode:(AEDescType)code;
- (instancetype)initWithTypeCode:(AEDescType)code;
- (instancetype)initWithDate:(NSDate *)date;
- (instancetype)initWithFileURL:(NSURL *)url;
- (instancetype)initWithApplicationURL:(NSURL *)url;
- (instancetype)
    initWithBundleIdentifier:(NSString *)identifier;
- (instancetype)initWithProcessIdentifier:(int)pid;
- (instancetype)
    initWithDescriptorType:(AEDescType)type
    bytes:(const void *)bytes
    length:(NSUInteger)length;
- (instancetype)
    initWithDescriptorType:(AEDescType)type
    data:(NSData *)data;
- (instancetype)
    initWithEventClass:(AEDescType)eventClass
    eventID:(AEDescType)eventID
    targetDescriptor:(NSAppleEventDescriptor *)target
    returnID:(NSInteger)returnID
    transactionID:(NSInteger)transactionID;
- (AEDescType)descriptorType;
- (NSData *)data;
- (const void *)aeDesc;
- (BOOL)booleanValue;
- (int)int32Value;
- (double)doubleValue;
- (AEDescType)enumCodeValue;
- (AEDescType)typeCodeValue;
- (NSString *)stringValue;
- (NSDate *)dateValue;
- (NSURL *)fileURLValue;
- (BOOL)isRecordDescriptor;
- (NSInteger)numberOfItems;
- (AEDescType)eventClass;
- (AEDescType)eventID;
- (NSInteger)returnID;
- (NSInteger)transactionID;
- (NSAppleEventDescriptor *)atIndex:(NSInteger)index;
- (AEKeyword)keywordForDescriptorAt:(NSInteger)index;
- (NSAppleEventDescriptor *)
    forKeyword:(AEKeyword)keyword;
- (NSAppleEventDescriptor *)
    paramDescriptorForKeyword:(AEKeyword)keyword;
- (NSAppleEventDescriptor *)
    attributeDescriptorForKeyword:(AEKeyword)keyword;
- (void)insert:(NSAppleEventDescriptor *)descriptor
    at:(NSInteger)index;
- (void)removeAt:(NSInteger)index;
- (void)setDescriptor:(NSAppleEventDescriptor *)descriptor
    forKeyword:(AEKeyword)keyword;
- (void)setParam:(NSAppleEventDescriptor *)descriptor
    forKeyword:(AEKeyword)keyword;
- (void)setAttribute:(NSAppleEventDescriptor *)descriptor
    forKeyword:(AEKeyword)keyword;
- (void)removeWithKeyword:(AEKeyword)keyword;
- (void)removeParamDescriptorWithKeyword:(AEKeyword)keyword;
- (NSAppleEventDescriptor *)
    coerceToDescriptorType:(AEDescType)type;
- (NSAppleEventDescriptor *)
    sendEventOptions:(NSUInteger)options
    timeout:(double)timeout;
@end

// NSAppleEventManager: NSObject
// subclass holding event handlers
// by event class/id FourCC (guest
// handler opaque by address,
// selector held as text), current
// and reply Apple Events, and
// suspended events by suspension
// ID as real values in-process.
// shared vends one singleton.
// Suspending holds current/reply
// under a fresh positive ID and
// clears current; resuming
// restores them. dispatchRaw
// answers NO: a raw AEDesc is not
// readable here, no handler is
// invoked, and no Apple Event is
// received or sent. Nil handler,
// empty selector, zero event
// class/id, NULL raw event, or
// unknown suspension ID raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. Equality
// and hash are by identity; no
// copy.
typedef NSInteger
    NSAppleEventManagerSuspensionID;
@interface NSAppleEventManager : NSObject
+ (NSAppleEventManager *)shared;
+ (NSAppleEventManager *)
    sharedAppleEventManager;
- (NSAppleEventDescriptor *)
    currentAppleEvent;
- (NSAppleEventDescriptor *)
    currentReplyAppleEvent;
- (void)setEventHandler:(id)handler
    andSelector:(SEL)selector
    forEventClass:(AEDescType)eventClass
    andEventID:(AEDescType)eventID;
- (void)removeEventHandlerForEventClass:
        (AEDescType)eventClass
    andEventID:(AEDescType)eventID;
- (BOOL)dispatchRawAppleEvent:
        (const void *)event
    withRawReply:(void *)reply
    handlerRefCon:(NSInteger)handlerRefCon;
- (NSAppleEventManagerSuspensionID)
    suspendCurrentAppleEvent;
- (void)resumeWithSuspensionID:
    (NSAppleEventManagerSuspensionID)suspensionID;
- (NSAppleEventDescriptor *)
    appleEventForSuspensionID:
    (NSAppleEventManagerSuspensionID)suspensionID;
- (NSAppleEventDescriptor *)
    replyAppleEventForSuspensionID:
    (NSAppleEventManagerSuspensionID)suspensionID;
- (void)
    setCurrentAppleEventAndReplyEventWithSuspensionID:
    (NSAppleEventManagerSuspensionID)suspensionID;
@end

typedef double NSTimeInterval;
typedef NSInteger NSComparisonResult;

// NSDate: host Foundation class;
// only the selectors guest
// surfaces need are declared
// here. NSCalendarDate below
// subclasses it.
@interface NSDate : NSObject
+ (NSDate *)date;
+ (NSDate *)dateWithTimeIntervalSince1970:
    (NSTimeInterval)interval;
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:
    (NSTimeInterval)interval;
+ (NSDate *)distantPast;
+ (NSDate *)distantFuture;
- (NSTimeInterval)timeIntervalSince1970;
- (NSTimeInterval)timeIntervalSinceReferenceDate;
- (NSTimeInterval)timeIntervalSinceDate:
    (NSDate *)anotherDate;
- (NSDate *)dateByAddingTimeInterval:
    (NSTimeInterval)interval;
- (NSComparisonResult)compare:(NSDate *)other;
- (BOOL)isEqualToDate:(NSDate *)otherDate;
@end

// NSCalendarDate: NSDate subclass
// holding reference-date seconds,
// calendar format text and a time
// zone name as real values
// in-process; a guest format or
// time zone is held opaque by
// address, rendering uses the
// default format and components
// are computed at GMT for a guest
// zone. Components, adding,
// parsing and formatting with the
// classic percent tokens are
// computed for real in the held
// zone. A string that does not
// parse answers nil with old
// values staying. Nil or
// wrong-type string, format, time
// zone, locale or coder, and
// out-of-range components, raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. Equality
// and hash are by seconds.
@interface NSCalendarDate : NSDate
+ (NSCalendarDate *)calendarDate;
+ (NSCalendarDate *)dateWithString:
        (NSString *)description
    calendarFormat:(NSString *)format;
+ (NSCalendarDate *)dateWithString:
        (NSString *)description
    calendarFormat:(NSString *)format
    locale:(NSLocale *)locale;
+ (NSCalendarDate *)dateWithYear:(NSInteger)year
    month:(NSUInteger)month
    day:(NSUInteger)day
    hour:(NSUInteger)hour
    minute:(NSUInteger)minute
    second:(NSUInteger)second
    timeZone:(NSTimeZone *)aTimeZone;
- (instancetype)initWithString:
    (NSString *)description;
- (instancetype)initWithString:
        (NSString *)description
    calendarFormat:(NSString *)format;
- (instancetype)initWithString:
        (NSString *)description
    calendarFormat:(NSString *)format
    locale:(NSLocale *)locale;
- (instancetype)initWithYear:(NSInteger)year
    month:(NSUInteger)month
    day:(NSUInteger)day
    hour:(NSUInteger)hour
    minute:(NSUInteger)minute
    second:(NSUInteger)second
    timeZone:(NSTimeZone *)aTimeZone;
- (NSString *)calendarFormat;
- (void)setCalendarFormat:(NSString *)format;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)aTimeZone;
- (NSInteger)yearOfCommonEra;
- (NSInteger)monthOfYear;
- (NSInteger)dayOfMonth;
- (NSInteger)dayOfWeek;
- (NSInteger)dayOfYear;
- (NSInteger)dayOfCommonEra;
- (NSInteger)hourOfDay;
- (NSInteger)minuteOfHour;
- (NSInteger)secondOfMinute;
- (NSCalendarDate *)dateByAddingYears:
        (NSInteger)years
    months:(NSInteger)months
    days:(NSInteger)days
    hours:(NSInteger)hours
    minutes:(NSInteger)minutes
    seconds:(NSInteger)seconds;
- (void)years:(NSInteger *)years
    months:(NSInteger *)months
    days:(NSInteger *)days
    hours:(NSInteger *)hours
    minutes:(NSInteger *)minutes
    seconds:(NSInteger *)seconds
    sinceDate:(NSCalendarDate *)date;
- (NSString *)descriptionWithCalendarFormat:
    (NSString *)format;
- (NSString *)descriptionWithCalendarFormat:
        (NSString *)format
    locale:(NSLocale *)locale;
@end

// NSMorphology: NSObject
// subclass holding grammatical
// gender, number and part of
// speech as real enum values
// in-process, plus one custom
// pronoun held by language
// (guest pronoun and language
// opaque by address).
// Definiteness, determination,
// grammatical case, grammatical
// person and pronoun type
// answer notSet: no pronoun or
// user profile here derives
// them, and userMorphology is a
// fresh unspecified instance.
// Enum values outside the known
// cases, a nil or wrong-type
// language or pronoun, and a
// nil or wrong-type coder raise
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Value equality and hash; copy
// makes an equal instance.
typedef NSInteger NSGrammaticalGender;
typedef NSInteger NSGrammaticalNumber;
typedef NSInteger NSGrammaticalPartOfSpeech;
typedef NSInteger NSGrammaticalDefiniteness;
typedef NSInteger NSGrammaticalDetermination;
typedef NSInteger NSGrammaticalCase;
typedef NSInteger NSGrammaticalPerson;
typedef NSInteger NSGrammaticalPronounType;
@interface NSMorphology : NSObject
+ (NSMorphology *)userMorphology;
- (NSGrammaticalGender)grammaticalGender;
- (void)setGrammaticalGender:
    (NSGrammaticalGender)gender;
- (NSGrammaticalNumber)number;
- (void)setNumber:(NSGrammaticalNumber)number;
- (NSGrammaticalPartOfSpeech)partOfSpeech;
- (void)setPartOfSpeech:
    (NSGrammaticalPartOfSpeech)partOfSpeech;
- (NSGrammaticalDefiniteness)definiteness;
- (NSGrammaticalDetermination)determination;
- (NSGrammaticalCase)grammaticalCase;
- (NSGrammaticalPerson)grammaticalPerson;
- (NSGrammaticalPronounType)pronounType;
- (BOOL)isUnspecified;
- (id)customPronounForLanguage:(NSString *)language;
- (BOOL)setCustomPronoun:(id)pronoun
    forLanguage:(NSString *)language
    error:(NSError **)error;
@end

// NSMorphologyCustomPronoun:
// NSObject subclass holding the
// five pronoun forms as real
// strings in-process (guest
// forms opaque by address), nil
// unset, a nil setter clears.
// Supported languages are the
// grammatical-agreement ones
// modelled here (en, es, fr,
// it, pt, de); required keys
// are the five form names for a
// supported language, an empty
// set otherwise. Empty or
// wrong-type form, language or
// coder raises
// NSInvalidArgumentException
// with old values staying.
// Re-init clears. Value
// equality and hash; copy makes
// an equal instance.
@interface NSMorphologyCustomPronoun : NSObject
+ (BOOL)isSupportedForLanguage:(NSString *)language;
+ (NSSet *)requiredKeysForLanguage:
    (NSString *)language;
- (NSString *)subjectForm;
- (void)setSubjectForm:(NSString *)form;
- (NSString *)objectForm;
- (void)setObjectForm:(NSString *)form;
- (NSString *)possessiveForm;
- (void)setPossessiveForm:(NSString *)form;
- (NSString *)possessiveAdjectiveForm;
- (void)setPossessiveAdjectiveForm:(NSString *)form;
- (NSString *)reflexiveForm;
- (void)setReflexiveForm:(NSString *)form;
@end

// NSMorphologyPronoun: NSObject
// subclass holding pronoun
// string plus morphology and
// dependent morphology as real
// values in-process (guest
// values opaque by address).
// Plain and coder init hold
// nils; the designated init
// holds what it was given, the
// dependent may be nil. Empty
// or wrong-type pronoun, a
// non-NSMorphology host
// morphology, or a nil or
// wrong-type coder raises
// NSInvalidArgumentException
// with old values staying.
// Value equality and hash; copy
// makes an equal instance.
@interface NSMorphologyPronoun : NSObject
- (id)initWithPronoun:(NSString *)pronoun
    morphology:(NSMorphology *)morphology
    dependentMorphology:(NSMorphology *)dependent;
- (NSString *)pronoun;
- (NSMorphology *)morphology;
- (NSMorphology *)dependentMorphology;
@end

// NSPresentationIntent: NSObject
// subclass holding kind, identity,
// parent and the kind parameters
// as real values in-process
// (guest parent, language hint
// and alignments opaque by
// address). Plain and coder init
// are a paragraph, identity 0, no
// parent. Indentation level is
// the parent chain depth. Header
// level 1-6, ordinal at least 1,
// column count at least 1 with
// nil alignments all left or one
// alignment 0-2 per column, row
// and column at least 0, language
// hint nil or non-empty; bad
// values raise
// NSInvalidArgumentException.
// Equivalence compares kind and
// kind parameters only; equality
// also identity and parent. Copy
// makes an equal instance.
@interface NSPresentationIntent : NSObject
+ (NSPresentationIntent *)
    paragraphIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    headerIntentWithIdentity:(NSInteger)identity
    level:(NSInteger)level
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    orderedListIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    unorderedListIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    listItemIntentWithIdentity:(NSInteger)identity
    ordinal:(NSInteger)ordinal
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    codeBlockIntentWithIdentity:(NSInteger)identity
    languageHint:(NSString *)languageHint
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    blockQuoteIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    tableIntentWithIdentity:(NSInteger)identity
    columnCount:(NSInteger)columnCount
    alignments:(NSArray *)alignments
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    tableHeaderRowIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    tableRowIntentWithIdentity:(NSInteger)identity
    row:(NSInteger)row
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    tableCellIntentWithIdentity:(NSInteger)identity
    column:(NSInteger)column
    nestedInsideIntent:(NSPresentationIntent *)parent;
+ (NSPresentationIntent *)
    thematicBreakIntentWithIdentity:(NSInteger)identity
    nestedInsideIntent:(NSPresentationIntent *)parent;
- (NSInteger)identity;
- (NSInteger)intentKind;
- (NSPresentationIntent *)parentIntent;
- (NSInteger)indentationLevel;
- (NSInteger)headerLevel;
- (NSInteger)ordinal;
- (NSString *)languageHint;
- (NSInteger)columnCount;
- (NSArray *)columnAlignments;
- (NSInteger)row;
- (NSInteger)column;
- (BOOL)isEquivalentToPresentationIntent:
    (NSPresentationIntent *)other;
@end

// NSProxy: a root class, not an
// NSObject subclass, so its
// superclass is nil. Identity
// equality and hash, no copy.
// The base proxy forwards
// nothing: forwardInvocation
// counts the attempt and raises,
// and methodSignatureForSelector
// counts the query and answers
// nil instead of inventing a
// signature. Weak references are
// allowed and isProxy is YES.
@interface NSProxy {
    Class isa;
}
+ (id)alloc;
+ (Class)class;
- (id)init;
- (Class)class;
- (Class)superclass;
- (id)self;
- (BOOL)isKindOfClass:(Class)aClass;
- (BOOL)isMemberOfClass:(Class)aClass;
- (BOOL)respondsToSelector:(SEL)selector;
- (id)retain;
- (void)release;
- (id)autorelease;
- (NSUInteger)retainCount;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
- (NSString *)debugDescription;
- (BOOL)isProxy;
- (BOOL)allowsWeakReference;
- (BOOL)retainWeakReference;
- (void)forwardInvocation:(id)invocation;
- (id)methodSignatureForSelector:(SEL)selector;
- (void)dealloc;
- (void)finalize;
@end

// NSURLHandle: NSObject subclass
// holding URL, cache flag, load
// status, loaded bytes,
// properties and clients as real
// values in-process (guest URL,
// property values and clients
// opaque by address). Loading is
// real for file and data URLs in
// the sandbox; other schemes fail
// honestly, no network load is
// faked. Status: notLoaded 0,
// loadSucceeded 1, loadInProgress
// 2, loadFailed 3. Identity
// equality and hash, no copy.
// Wrong-type URL, key, data,
// client or class raises
// NSInvalidArgumentException.
@interface NSURLHandle : NSObject
+ (BOOL)canInitWithURL:(NSURL *)url;
+ (NSURLHandle *)cachedHandleForURL:(NSURL *)url;
+ (void)registerURLHandleClass:(Class)handleClass;
- (id)initWithURL:(NSURL *)url cached:(BOOL)cached;
- (NSInteger)status;
- (NSString *)failureReason;
- (NSData *)resourceData;
- (NSData *)availableResourceData;
- (NSInteger)expectedResourceDataSize;
- (BOOL)loadInForeground;
- (void)loadInBackground;
- (void)beginLoadInBackground;
- (void)cancelLoadInBackground;
- (void)endLoadInBackground;
- (void)flushCachedData;
- (void)didLoadBytes:(NSData *)data
    loadComplete:(BOOL)loadComplete;
- (void)backgroundLoadDidFailWithReason:
    (NSString *)reason;
- (void)addClient:(id)client;
- (void)removeClient:(id)client;
- (id)propertyForKey:(NSString *)key;
- (id)propertyForKeyIfAvailable:(NSString *)key;
- (BOOL)writeProperty:(id)property
    forKey:(NSString *)key;
- (BOOL)writeData:(NSData *)data;
@end

// NSUserNotification: NSObject
// subclass holding the writable
// notification fields as real
// values in-process (guest
// strings and objects opaque by
// address). Nil setters clear a
// field; wrong-type host values
// raise NSInvalidArgumentException
// with old values staying.
// Delivery facts are read-only
// and stay undelivered: there is
// no notification daemon here and
// none is faked. Identity
// equality and hash; copy makes
// an equal-fields instance.
@interface NSUserNotification : NSObject
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)identifier;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (NSString *)subtitle;
- (void)setSubtitle:(NSString *)subtitle;
- (NSString *)informativeText;
- (void)setInformativeText:(NSString *)text;
- (id)contentImage;
- (void)setContentImage:(id)image;
- (NSString *)soundName;
- (void)setSoundName:(NSString *)soundName;
- (NSDate *)deliveryDate;
- (void)setDeliveryDate:(NSDate *)date;
- (NSDateComponents *)deliveryRepeatInterval;
- (void)setDeliveryRepeatInterval:
    (NSDateComponents *)interval;
- (NSTimeZone *)deliveryTimeZone;
- (void)setDeliveryTimeZone:(NSTimeZone *)zone;
- (NSDate *)actualDeliveryDate;
- (BOOL)isPresented;
- (BOOL)isRemote;
- (NSDictionary *)userInfo;
- (void)setUserInfo:(NSDictionary *)userInfo;
- (NSString *)actionButtonTitle;
- (void)setActionButtonTitle:(NSString *)title;
- (NSString *)otherButtonTitle;
- (void)setOtherButtonTitle:(NSString *)title;
- (BOOL)hasActionButton;
- (void)setHasActionButton:(BOOL)has;
- (BOOL)hasReplyButton;
- (void)setHasReplyButton:(BOOL)has;
- (NSString *)responsePlaceholder;
- (void)setResponsePlaceholder:(NSString *)text;
- (id)response;
- (NSInteger)activationType;
- (NSArray *)additionalActions;
- (void)setAdditionalActions:(NSArray *)actions;
- (id)additionalActivationAction;
@end

// NSUserNotificationAction:
// NSObject subclass holding
// identifier and title as
// read-only real values after
// init (guest strings opaque
// by address). Plain init
// leaves both nil; the
// designated init requires two
// strings. Identity equality
// and hash; copy makes an
// equal-fields instance.
@interface NSUserNotificationAction : NSObject
- (id)initWithIdentifier:(NSString *)identifier
                   title:(NSString *)title;
- (NSString *)identifier;
- (NSString *)title;
@end

// NSUserNotificationCenter:
// NSObject subclass holding
// the delegate and scheduled
// and delivered notifications
// as real values in this
// process (guest objects
// opaque by address). The
// default center is one shared
// instance. No notification
// daemon exists here:
// scheduling records without
// firing at the delivery date,
// delivering moves to the
// delivered list and marks
// presented in-process, and no
// delegate callback is faked.
// Identity equality and hash,
// no copy.
@interface NSUserNotificationCenter : NSObject
+ (NSUserNotificationCenter *)
    defaultUserNotificationCenter;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)deliverNotification:
    (NSUserNotification *)notification;
- (void)scheduleNotification:
    (NSUserNotification *)notification;
- (NSArray *)scheduledNotifications;
- (NSArray *)deliveredNotifications;
- (void)removeScheduledNotification:
    (NSUserNotification *)notification;
- (void)removeDeliveredNotification:
    (NSUserNotification *)notification;
- (void)removeAllDeliveredNotifications;
@end

// NSCoder: NSObject subclass,
// keyed coding surface used by
// NSXPCCoder below.
@interface NSCoder : NSObject
- (void)encodeObject:(id)object
              forKey:(NSString *)key;
- (id)decodeObjectForKey:(NSString *)key;
- (void)encodeBool:(BOOL)value
            forKey:(NSString *)key;
- (BOOL)decodeBoolForKey:(NSString *)key;
- (void)encodeInteger:(NSInteger)value
               forKey:(NSString *)key;
- (NSInteger)decodeIntegerForKey:
    (NSString *)key;
- (void)encodeDouble:(double)value
              forKey:(NSString *)key;
- (double)decodeDoubleForKey:
    (NSString *)key;
- (BOOL)containsValueForKey:
    (NSString *)key;
- (NSArray *)allKeys;
- (BOOL)allowsKeyedCoding;
- (BOOL)requiresSecureCoding;
- (void)setRequiresSecureCoding:
    (BOOL)secure;
@end

// NSXPCCoder: NSCoder subclass
// holding userInfo, keyed fields
// and XPC objects by key as real
// values in this process (guest
// objects, keys and XPC objects
// opaque by address). No XPC
// service vends a coder here, so
// connection stays nil and no
// message is sent or received.
// Identity equality and hash, no
// copy.
@interface NSXPCCoder : NSCoder
- (id)connection;
- (NSDictionary *)userInfo;
- (void)setUserInfo:
    (NSDictionary *)userInfo;
- (void)encodeXPCObject:(void *)object
                 forKey:(NSString *)key;
- (void *)decodeXPCObjectOfType:(void *)type
                         forKey:(NSString *)key;
@end

// NSUserScriptTask: NSObject
// subclass holding scriptURL as a
// real value (guest URL opaque by
// address). No user script task
// service exists here: execute
// records the attempt and the
// completion handler, it does not
// run the script and does not
// call the handler with an
// invented result. Identity
// equality and hash, no copy.
@interface NSUserScriptTask : NSObject
- (id)initWithURL:(NSURL *)url;
- (NSURL *)scriptURL;
- (void)executeWithCompletionHandler:
    (void (^)(NSError *error))handler;
@end

// NSUserUnixTask: NSUserScriptTask
// subclass holding scriptURL, the
// standard input/output/error file
// handles and the last execute
// arguments as real values (guest
// objects opaque by address). No
// user script task service exists
// here: execute records the
// attempt, arguments and handler,
// it does not run the script, read
// or write the handles, or call
// the handler with an invented
// result. Nil handles clear; a
// wrong-type handle, arguments,
// URL or handler raises
// NSInvalidArgumentException with
// old values staying. Identity
// equality and hash, no copy.
@interface NSUserUnixTask : NSUserScriptTask
- (NSFileHandle *)standardInput;
- (void)setStandardInput:
    (NSFileHandle *)standardInput;
- (NSFileHandle *)standardOutput;
- (void)setStandardOutput:
    (NSFileHandle *)standardOutput;
- (NSFileHandle *)standardError;
- (void)setStandardError:
    (NSFileHandle *)standardError;
- (void)executeWithArguments:
    (NSArray *)arguments
    completionHandler:
    (void (^)(NSError *error))handler;
@end

// NSUserAppleScriptTask:
// NSUserScriptTask subclass
// holding scriptURL and the last
// execute Apple event as real
// values (guest objects opaque by
// address). No user script task
// service exists here: execute
// records the attempt, event and
// handler, it does not run the
// script or call the handler with
// an invented result. A nil event
// is allowed; a wrong-type event,
// URL or handler raises
// NSInvalidArgumentException with
// old values staying. Identity
// equality and hash, no copy.
@interface NSUserAppleScriptTask : NSUserScriptTask
- (void)executeWithAppleEvent:
    (NSAppleEventDescriptor *)event
    completionHandler:
    (void (^)(NSError *error))handler;
@end

// NSUserAutomatorTask:
// NSUserScriptTask subclass
// holding scriptURL, the
// variables dictionary and the
// last execute input as real
// values (guest objects opaque
// by address). No Automator
// service exists here: the
// workflow is not read, variables
// start empty, execute records
// the attempt, input and handler,
// it does not run the workflow
// or call the handler with an
// invented result. A nil input
// is allowed; a wrong-type input,
// URL or handler raises
// NSInvalidArgumentException with
// old values staying. Identity
// equality and hash, no copy.
@interface NSUserAutomatorTask : NSUserScriptTask
- (NSDictionary *)variables;
- (void)executeWithInput:(id)input
    completionHandler:
    (void (^)(id result, NSError *error))handler;
@end

// NSSpellServer: NSObject
// subclass holding delegate,
// registered language and vendor
// and the last user-dictionary
// check as real values (guest
// objects opaque by address).
// No spell server or user
// dictionary exists here:
// registerLanguage records the
// attempt and answers NO, the
// word check answers NO, run
// records only and does not
// serve or block, and no
// delegate callback is faked.
// A nil delegate clears; a nil
// or wrong-type language,
// vendor or word raises
// NSInvalidArgumentException
// with old values staying.
// Identity equality and hash,
// no copy.
@interface NSSpellServer : NSObject
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)registerLanguage:(NSString *)language
    byVendor:(NSString *)vendor;
- (BOOL)isWordInUserDictionaries:(NSString *)word
    caseSensitive:(BOOL)caseSensitive;
- (void)run;
@end

// NSInflectionRule: NSObject
// subclass holding automatic
// flag and the last can-inflect
// check as real values (guest
// language opaque by address).
// No inflection engine exists
// here: automaticRule is a
// fresh automatic instance,
// canInflectLanguage records
// the check and answers NO, and
// canInflectPreferredLocalization
// answers NO; no inflection is
// faked. A nil, empty or
// wrong-type language raises
// NSInvalidArgumentException
// with old values staying.
// Identity equality and hash,
// no copy.
@interface NSInflectionRule : NSObject
+ (NSInflectionRule *)automaticRule;
- (BOOL)canInflectLanguage:(NSString *)language;
- (BOOL)canInflectPreferredLocalization;
@end

// NSInflectionRuleExplicit:
// NSInflectionRule subclass
// holding morphology as a real
// value (guest morphology
// opaque by address). No
// inflection engine exists
// here: the morphology is held,
// never applied, and
// can-inflect checks record and
// answer NO. A nil or
// wrong-type morphology or
// language raises
// NSInvalidArgumentException
// with old values staying.
// Identity equality and hash,
// no copy.
@interface NSInflectionRuleExplicit : NSInflectionRule
- (id)initWithMorphology:(NSMorphology *)morphology;
- (NSMorphology *)morphology;
@end

// NSTermOfAddress: NSObject
// subclass holding kind,
// language identifier and
// pronouns as real values
// (guest language and pronouns
// opaque by address). Plain
// and coder init clear. The
// class kinds are fresh
// instances with nil language
// and pronouns; there is no
// user profile here, so
// currentUser invents none, and
// no localization engine
// applies the localized factory
// values. A nil, empty or
// wrong-type language,
// pronouns or coder raises
// NSInvalidArgumentException
// with old values staying.
// Identity equality and hash,
// no copy.
@interface NSTermOfAddress : NSObject
+ (NSTermOfAddress *)feminine;
+ (NSTermOfAddress *)masculine;
+ (NSTermOfAddress *)neutral;
+ (NSTermOfAddress *)currentUser;
+ (NSTermOfAddress *)
    localizedForLanguageIdentifier:(NSString *)language
    withPronouns:(NSMorphologyPronoun *)pronouns;
- (NSString *)languageIdentifier;
- (NSMorphologyPronoun *)pronouns;
@end

// NSLocalizedNumberFormatRule:
// NSObject subclass holding the
// automatic flag as a real
// value. Plain and coder init
// clear; automatic is a fresh
// automatic instance. A nil or
// wrong-type coder raises
// NSInvalidArgumentException
// with old values staying.
// There is no localized
// number-format engine here, so
// no localized format is faked.
// Identity equality and hash,
// no copy.
@interface NSLocalizedNumberFormatRule : NSObject
+ (NSLocalizedNumberFormatRule *)automatic;
@end

// NSFileSecurity: NSObject
// subclass, opaque file
// security descriptor holding
// the initialized flag as a
// real value. Apple exposes no
// public accessors for its ACL
// contents and none is invented
// here. Plain and coder init
// set the flag, copy makes a
// fresh instance carrying it,
// supportsSecureCoding answers
// true. A nil or wrong-type
// coder raises
// NSInvalidArgumentException
// with old values staying.
// Identity equality and hash.
@interface NSFileSecurity : NSObject
- (id)copyWithZone:(void *)zone;
+ (BOOL)supportsSecureCoding;
- (BOOL)supportsSecureCoding;
@end

// NSKeyValueObservation:
// NSObject subclass holding the
// valid flag and invalidation
// count as real values. Plain
// init resets to valid;
// invalidate is idempotent,
// flipping valid once and
// counting once. No observed
// object is held here, so no
// KVO callback is faked.
// Identity equality and hash,
// no copy.
@interface NSKeyValueObservation : NSObject
- (void)invalidate;
@end

// NSKeyValueSharedObserversSnapshot:
// NSObject subclass, opaque snapshot
// of shared KVO observers holding
// the initialized flag and observer
// count as real values. Apple
// exposes no public accessors for
// its contents and no observer is
// invented here; plain init holds
// an empty snapshot. Identity
// equality and hash, no copy.
@interface NSKeyValueSharedObserversSnapshot : NSObject
@end

// NSPurgeableData: NSMutableData
// subclass in real Foundation
// adopting NSDiscardableContent,
// holding real bytes, access count
// and discarded flag as real
// values. The guest header declares
// no NSMutableData interface, so
// NSData is the nearest declared
// ancestor here; the host
// superclass is NSMutableData.
// Fresh init starts accessed at
// count one; beginContentAccess
// counts up or answers NO once
// discarded, endContentAccess
// counts down to zero, and
// discardContentIfPossible drops
// the bytes only at zero access.
// Byte access while not accessed
// raises NSInvalidArgumentException
// with old values staying.
@interface NSPurgeableData : NSData
+ (NSPurgeableData *)data;
+ (NSPurgeableData *)dataWithLength:(NSUInteger)length;
+ (NSPurgeableData *)dataWithData:(NSData *)data;
- (id)initWithLength:(NSUInteger)length;
- (id)initWithCapacity:(NSUInteger)capacity;
- (id)initWithData:(NSData *)data;
- (void)appendData:(NSData *)data;
- (void)setData:(NSData *)data;
- (void)setLength:(NSUInteger)length;
- (void)increaseLengthBy:(NSUInteger)extraLength;
- (BOOL)isEqualToData:(NSData *)data;
- (BOOL)beginContentAccess;
- (void)endContentAccess;
- (void)discardContentIfPossible;
- (BOOL)isContentDiscarded;
- (id)copyWithZone:(void *)zone;
@end

// NSXPCListenerEndpoint:
// NSObject subclass, opaque
// endpoint token holding the
// initialized flag as a real
// value. Apple exposes no
// public accessors for its
// contents and no listener or
// connection is invented here;
// plain and coder init set the
// flag, supportsSecureCoding
// answers YES. Identity
// equality and hash, no copy.
@interface NSXPCListenerEndpoint : NSObject
+ (BOOL)supportsSecureCoding;
- (BOOL)supportsSecureCoding;
- (id)initWithCoder:(id)coder;
@end

// NSGarbageCollector: NSObject
// subclass holding the enabled
// flag, collect counts and the
// pointers with collection
// disabled as real values
// in-process. There is no
// garbage collector here (ARC
// and manual retain and release
// only): nothing is collected,
// isCollecting is always NO and
// the zone is nil. The default
// collector is one shared
// instance. A nil pointer or a
// nil or wrong-type coder raises
// NSInvalidArgumentException
// with old values staying.
// Re-init clears held values.
// Equality and hash are by
// identity; no copy.
@interface NSGarbageCollector : NSObject
+ (NSGarbageCollector *)defaultCollector;
- (BOOL)isEnabled;
- (void)enable;
- (void)disable;
- (BOOL)isCollecting;
- (void)collectIfNeeded;
- (void)collectExhaustively;
- (void)disableCollectorForPointer:(void *)ptr;
- (void)enableCollectorForPointer:(void *)ptr;
- (void *)zone;
@end

// NSExtensionContext: NSObject
// subclass holding input items,
// completed items, cancel error,
// last open URL, largest widget
// display mode and notification
// actions as real values
// in-process; guest values and
// completion handlers are held
// opaque by address. There is no
// extension host here: nothing
// is presented, dismissed,
// opened or broadcast, no
// completion handler is called
// and no notification action
// runs. Hosted view and widget
// maximum sizes answer zero, the
// active widget mode compact,
// intent and interface
// parameters nil. Nil or
// wrong-type items, error, URL,
// broadcast value or coder, and
// a widget mode outside 0-1,
// raise NSInvalidArgument
// Exception with old values
// staying. Re-init clears held
// values. Equality and hash are
// by identity; no copy. Sizes
// use a two-double struct with
// the CGSize layout.
typedef struct NSExtensionContextSize {
    double width;
    double height;
} NSExtensionContextSize;
typedef NSInteger NCWidgetDisplayMode;
@interface NSExtensionContext : NSObject
- (instancetype)initWithInputItems:
    (NSArray *)inputItems;
- (NSArray *)inputItems;
- (void)completeRequestReturningItems:
        (NSArray *)items
    completionHandler:
        (void (^)(BOOL expired))completionHandler;
- (void)cancelRequestWithError:(NSError *)error;
- (void)openURL:(NSURL *)URL
    completionHandler:
        (void (^)(BOOL success))completionHandler;
- (id)intent;
- (NSString *)interfaceParametersDescription;
- (NSExtensionContextSize)
    hostedViewMinimumAllowedSize;
- (NSExtensionContextSize)
    hostedViewMaximumAllowedSize;
- (NCWidgetDisplayMode)widgetActiveDisplayMode;
- (NCWidgetDisplayMode)
    widgetLargestAvailableDisplayMode;
- (void)setWidgetLargestAvailableDisplayMode:
    (NCWidgetDisplayMode)mode;
- (NSExtensionContextSize)
    widgetMaximumSizeForDisplayMode:
        (NCWidgetDisplayMode)mode;
- (NSArray *)notificationActions;
- (void)setNotificationActions:(NSArray *)actions;
- (void)performNotificationDefaultAction;
- (void)dismissNotificationContentExtension;
- (void)mediaPlayingStarted;
- (void)mediaPlayingPaused;
@end

// NSAppleScript: NSObject subclass
// holding source text (guest
// source opaque by address) and
// contents URL text as real values
// in-process. initWithContentsOf
// URL reads a readable file URL's
// contents as the held source;
// unreadable, non-file or guest
// URL answers nil with old values
// staying and no error dictionary
// written. richTextSource is an
// NSAttributedString of the held
// host source. No OSA component:
// isCompiled stays NO, compile
// answers NO, execute answers
// nil, nothing is compiled or
// executed and no Apple Event is
// built or sent. Error info holds
// no error. Nil or wrong-type
// source, URL, coder or event
// descriptor raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. Equality
// and hash are by identity; no
// copy.
@interface NSAppleScript : NSObject
- (instancetype)initWithSource:
    (NSString *)source;
- (instancetype)initWithContentsOfURL:
        (NSURL *)url
    error:(NSDictionary **)error;
- (instancetype)initWithContentsOf:
        (NSURL *)url
    error:(NSDictionary **)error;
- (NSString *)source;
- (NSAttributedString *)richTextSource;
- (BOOL)isCompiled;
- (BOOL)compileAndReturnError:
    (NSDictionary **)error;
- (NSAppleEventDescriptor *)
    executeAndReturnError:
    (NSDictionary **)error;
- (NSAppleEventDescriptor *)
    executeAppleEvent:
        (NSAppleEventDescriptor *)event
    error:(NSDictionary **)error;
- (NSString *)errorAppName;
- (NSString *)errorBriefMessage;
- (NSString *)errorMessage;
- (NSInteger)errorNumber;
- (NSRange)errorRange;
@end

// NSPositionalSpecifier: NSObject
// subclass, not an
// NSScriptObjectSpecifier. Held
// insertion position
// (NSInsertionPosition 0 beginning,
// 1 end, 2 before, 3 after,
// 4 replace), held object specifier
// and held insertion class
// description as real values
// in-process; a guest specifier or
// class description is held opaque
// by address. Plain init holds
// position 0 and no specifier.
// insertionReplaces is position
// replace; insertionContainer and
// insertionKey derive from the held
// host specifier's container and
// key; insertionIndex is 0 at the
// beginning, the held index before
// or replacing, index plus one
// after, NSNotFound at the end or
// when no index is known. evaluate
// answers nil: no object graph is
// evaluated and no Apple Event is
// built or sent. Position outside
// 0-4, nil, non-object or
// non-specifier object specifier,
// nil, non-object or
// non-description insertion class
// description, or nil coder raise
// NSInvalidArgumentException with
// old values staying. Re-init
// clears held values. Script
// object specifier and other
// objects' selectors do not leak
// onto it. Equality and hash are
// by identity; no copy.
typedef NSUInteger NSInsertionPosition;
enum {
    NSPositionBeginning = 0,
    NSPositionEnd = 1,
    NSPositionBefore = 2,
    NSPositionAfter = 3,
    NSPositionReplace = 4,
};
@interface NSPositionalSpecifier : NSObject
- (instancetype)
    initWithPosition:
        (NSInsertionPosition)position
    objectSpecifier:
        (NSScriptObjectSpecifier *)specifier;
- (NSInsertionPosition)position;
- (NSScriptObjectSpecifier *)objectSpecifier;
- (id)insertionContainer;
- (NSString *)insertionKey;
- (NSInteger)insertionIndex;
- (BOOL)insertionReplaces;
- (void)setInsertionClassDescription:
    (id)classDescription;
- (id)evaluate;
@end

// NSSocketPort: protocol family, socket
// type, protocol, socket descriptor and
// address bytes held as real values
// in-process; no socket is created, bound,
// connected or closed. Plain init and the
// port factory hold valid TCP-shaped
// defaults with no descriptor and no
// address. initWithTCPPort: and
// initRemoteWithTCPPort:host: hold the
// sockaddr_in bytes for the validated
// uint16 port, the remote form needing a
// non-empty host. The family, socket-type
// and protocol inits hold the validated
// values with address bytes copied or nil
// holding none, and the socket form holds
// the descriptor as a value only. Invalid
// family, type, protocol, address, host,
// port or descriptor values raise
// NSInvalidArgumentException with nothing
// coerced or stored and old values
// staying. Socket selectors do not leak
// onto other ports, and machPort and the
// name-server selectors do not leak onto
// the socket port. Equality and hash are
// by identity; there is no copy.
@interface NSSocketPort : NSPort
+ (NSSocketPort *)port;
- (id)initWithTCPPort:(unsigned short)port;
- (id)initRemoteWithTCPPort:(unsigned short)port
    host:(NSString *)host;
- (id)initWithProtocolFamily:(int)family
    socketType:(int)type
    protocol:(int)protocol
    address:(NSData *)address;
- (id)initRemoteWithProtocolFamily:(int)family
    socketType:(int)type
    protocol:(int)protocol
    address:(NSData *)address;
- (id)initWithProtocolFamily:(int)family
    socketType:(int)type
    protocol:(int)protocol
    socket:(int)socket;
- (int)protocolFamily;
- (int)socketType;
- (int)protocol;
- (int)socket;
- (NSData *)address;
@end

// NSSocketPortNameServer: one shared
// registry in-process, its own apart from
// the bootstrap and message servers.
// Registered names are held as real
// values; a non-nil host lookup answers
// nil with no socket name service or
// remote host in-process. The name-server
// port number is validated as uint16 then
// ignored, as Apple documents, and
// defaultNameServerPortNumber is held as
// a real uint16 value. Invalid names,
// hosts, ports (including a name-server
// port) and out-of-range port numbers
// raise NSInvalidArgumentException with
// the registry staying.
// systemDefaultPortNameServer is not a
// socket selector, socket selectors do
// not leak onto the other name servers,
// and the port selectors do not leak onto
// the name server. Equality and hash are
// by identity; there is no copy.
@interface NSSocketPortNameServer : NSPortNameServer
+ (NSSocketPortNameServer *)sharedInstance;
- (NSPort *)portForName:(NSString *)name
    host:(NSString *)host
    nameServerPortNumber:(unsigned short)portNumber;
- (BOOL)registerPort:(NSPort *)port
    name:(NSString *)name
    nameServerPortNumber:(unsigned short)portNumber;
- (unsigned short)defaultNameServerPortNumber;
- (void)setDefaultNameServerPortNumber:
    (unsigned short)portNumber;
@end

// NSURLDownload: request, delegate, resume
// data, destination, allow-overwrite,
// deletes-file-upon-failure and cancel state
// held as real values in-process, with no
// download and no delegate callbacks. Plain
// init holds no request, resume data or
// destination and deletes file upon failure;
// resume init holds data and path with no
// request. No encoding MIME type can resume
// decoded in-process. A nil or
// non-NSURLRequest request, nil or non-NSData
// resume data, or a nil, non-string or empty
// path raises NSInvalidArgumentException;
// nothing is coerced or stored and old values
// stay. Equality and hash are by identity;
// there is no copy.
@class NSURLRequest;
@protocol NSURLDownloadDelegate
@end
@interface NSURLDownload : NSObject
+ (BOOL)canResumeDownloadDecodedWithEncodingMIMEType:
        (NSString *)MIMEType;
- (id)initWithRequest:(NSURLRequest *)request
    delegate:(id)delegate;
- (id)initWithResumeData:(NSData *)resumeData
    delegate:(id)delegate
    path:(NSString *)path;
- (NSURLRequest *)request;
- (NSData *)resumeData;
- (void)setDestination:(NSString *)path
    allowOverwrite:(BOOL)allowOverwrite;
- (BOOL)deletesFileUponFailure;
- (void)setDeletesFileUponFailure:(BOOL)deletes;
- (void)cancel;
@end

// NSURLConnection: request, delegate,
// delegate queue, start/cancel state and
// scheduled run-loop modes held as real
// values in-process, with no loading and no
// delegate callbacks. Plain init holds no
// request and is not started; initWithRequest
// starts unless startImmediately is false;
// the factory starts. canHandleRequest is by
// http or https scheme, current request is
// the original request, and synchronous send
// loads nothing and returns no data. A nil
// or non-NSURLRequest request, a nil or
// non-NSOperationQueue queue, a nil run loop,
// or a nil or non-string mode raises
// NSInvalidArgumentException; nothing is
// coerced or stored and old values stay. Nil
// delegate queue is held as none. Equality
// and hash are by identity; there is no copy.
@class NSURLRequest;
@class NSRunLoop;
@class NSOperationQueue;
@protocol NSURLConnectionDelegate
@end
@interface NSURLConnection : NSObject
+ (BOOL)canHandleRequest:(NSURLRequest *)request;
+ (NSURLConnection *)connectionWithRequest:
        (NSURLRequest *)request
    delegate:(id)delegate;
+ (NSData *)sendSynchronousRequest:
        (NSURLRequest *)request
    returningResponse:(NSURLResponse **)response
    error:(NSError **)error;
+ (void)sendAsynchronousRequest:
        (NSURLRequest *)request
    queue:(NSOperationQueue *)queue
    completionHandler:(id)handler;
- (id)initWithRequest:(NSURLRequest *)request
    delegate:(id)delegate;
- (id)initWithRequest:(NSURLRequest *)request
    delegate:(id)delegate
    startImmediately:(BOOL)startImmediately;
- (NSURLRequest *)originalRequest;
- (NSURLRequest *)currentRequest;
- (void)start;
- (void)cancel;
- (void)scheduleInRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)unscheduleFromRunLoop:(NSRunLoop *)runLoop
    forMode:(NSString *)mode;
- (void)setDelegateQueue:(NSOperationQueue *)queue;
@end

// NSURLProtocol: request, cached response,
// client and task held as real values
// in-process. Plain init holds none. The base
// class claims no request or task, canonical
// request is the request itself, cache
// equivalence is by held URL, registered guest
// subclasses are recorded by address, and
// properties are real per request and key. A
// nil or non-NSURLRequest request, a nil or
// non-NSURLSessionTask task, a nil or
// non-string key, a nil property value, or a
// non-NSCachedURLResponse cached response
// raises NSInvalidArgumentException; nothing
// is coerced or stored and old values stay.
// Nil cached response is held as none.
// Equality and hash are by identity; there is
// no copy.
@class NSURLRequest;
@class NSCachedURLResponse;
@class NSURLSessionTask;
@protocol NSURLProtocolClient
@end
@interface NSURLProtocol : NSObject
+ (BOOL)canInitWithRequest:(NSURLRequest *)request;
+ (NSURLRequest *)canonicalRequestForRequest:
    (NSURLRequest *)request;
+ (BOOL)requestIsCacheEquivalent:
        (NSURLRequest *)aRequest
    toRequest:(NSURLRequest *)bRequest;
+ (BOOL)registerClass:(Class)protocolClass;
+ (void)unregisterClass:(Class)protocolClass;
+ (id)propertyForKey:(NSString *)key
    inRequest:(NSURLRequest *)request;
+ (void)setProperty:(id)value forKey:(NSString *)key
    inRequest:(NSURLRequest *)request;
+ (void)removePropertyForKey:(NSString *)key
    inRequest:(NSURLRequest *)request;
+ (BOOL)canInitWithTask:(NSURLSessionTask *)task;
- (id)initWithRequest:(NSURLRequest *)request
    cachedResponse:(NSCachedURLResponse *)cachedResponse
    client:(id)client;
- (id)initWithTask:(NSURLSessionTask *)task
    cachedResponse:(NSCachedURLResponse *)cachedResponse
    client:(id)client;
- (NSURLRequest *)request;
- (NSCachedURLResponse *)cachedResponse;
- (id)client;
- (NSURLSessionTask *)task;
- (void)startLoading;
- (void)stopLoading;
@end

// NSURLSession: configuration, delegate,
// delegate queue, session description and the
// task list held as real values in-process,
// tasks recorded as the factories make them.
// Plain init and a nil configuration hold the
// default configuration, the same object each
// call. A non-string session description, a
// nil or non-NSURL URL, a nil or
// non-NSURLRequest request, nil or non-NSData
// resume or upload data, a nil or non-NSURL
// file URL, a non-string stream host, a stream
// port outside 0-65535, non-array-of-strings
// protocols, or a non-NSURLSessionConfiguration
// configuration raises
// NSInvalidArgumentException; nothing is
// coerced and no task is recorded. Nil session
// description is held as none. Equality and
// hash are by identity; there is no copy.
@class NSURL;
@class NSURLRequest;
@class NSURLSessionTask;
@class NSURLSessionDataTask;
@class NSURLSessionDownloadTask;
@class NSURLSessionUploadTask;
@class NSURLSessionStreamTask;
@class NSURLSessionWebSocketTask;
@interface NSURLSession : NSObject
+ (NSURLSession *)sharedSession;
+ (NSURLSession *)sessionWithConfiguration:
    (NSURLSessionConfiguration *)configuration;
+ (NSURLSession *)sessionWithConfiguration:
        (NSURLSessionConfiguration *)configuration
    delegate:(id)delegate delegateQueue:(id)queue;
- (NSURLSessionConfiguration *)configuration;
- (id)delegate;
- (id)delegateQueue;
- (NSString *)sessionDescription;
- (void)setSessionDescription:(NSString *)description;
- (NSURLSessionDataTask *)dataTaskWithURL:(NSURL *)url;
- (NSURLSessionDataTask *)dataTaskWithURL:(NSURL *)url
    completionHandler:(id)completionHandler;
- (NSURLSessionDataTask *)dataTaskWithRequest:
    (NSURLRequest *)request;
- (NSURLSessionDataTask *)dataTaskWithRequest:
        (NSURLRequest *)request
    completionHandler:(id)completionHandler;
- (NSURLSessionDownloadTask *)downloadTaskWithURL:
    (NSURL *)url;
- (NSURLSessionDownloadTask *)downloadTaskWithURL:
        (NSURL *)url
    completionHandler:(id)completionHandler;
- (NSURLSessionDownloadTask *)downloadTaskWithRequest:
    (NSURLRequest *)request;
- (NSURLSessionDownloadTask *)downloadTaskWithRequest:
        (NSURLRequest *)request
    completionHandler:(id)completionHandler;
- (NSURLSessionDownloadTask *)downloadTaskWithResumeData:
    (NSData *)resumeData;
- (NSURLSessionDownloadTask *)downloadTaskWithResumeData:
        (NSData *)resumeData
    completionHandler:(id)completionHandler;
- (NSURLSessionUploadTask *)uploadTaskWithRequest:
        (NSURLRequest *)request
    fromData:(NSData *)bodyData;
- (NSURLSessionUploadTask *)uploadTaskWithRequest:
        (NSURLRequest *)request
    fromData:(NSData *)bodyData
    completionHandler:(id)completionHandler;
- (NSURLSessionUploadTask *)uploadTaskWithRequest:
        (NSURLRequest *)request
    fromFile:(NSURL *)fileURL;
- (NSURLSessionUploadTask *)uploadTaskWithRequest:
        (NSURLRequest *)request
    fromFile:(NSURL *)fileURL
    completionHandler:(id)completionHandler;
- (NSURLSessionUploadTask *)uploadTaskWithStreamedRequest:
    (NSURLRequest *)request;
- (NSURLSessionStreamTask *)streamTaskWithHostName:
        (NSString *)hostname
    port:(NSInteger)port;
- (NSURLSessionWebSocketTask *)webSocketTaskWithURL:
    (NSURL *)url;
- (NSURLSessionWebSocketTask *)webSocketTaskWithURL:
        (NSURL *)url
    protocols:(NSArray *)protocols;
- (NSURLSessionWebSocketTask *)webSocketTaskWithRequest:
    (NSURLRequest *)request;
- (void)getTasksWithCompletionHandler:(id)completionHandler;
- (void)getAllTasksWithCompletionHandler:(id)completionHandler;
- (void)finishTasksAndInvalidate;
- (void)invalidateAndCancel;
- (void)resetWithCompletionHandler:(id)completionHandler;
- (void)flushWithCompletionHandler:(id)completionHandler;
@end

// NSURLSessionTask: identifier, request,
// response, error, state, byte counts,
// description, priority, earliest begin date,
// progress and delegate held as real values
// in-process, recorded by the session. A
// non-string task description, a priority
// outside 0.0-1.0 or NaN, a non-NSDate begin
// date, a negative maximum message size, a
// close code outside 1000-4999, a non-NSData
// close reason, or a nil or
// non-NSURLSessionWebSocketMessage message
// raises NSInvalidArgumentException; nothing
// is coerced. Nil description, begin date and
// close reason are held as none. Plain init
// is suspended with no request, response or
// error, zero counts, unknown expected counts
// and priority 0.5. Equality and hash are by
// identity; there is no copy.
@class NSURLSessionWebSocketMessage;
typedef NSInteger NSURLSessionTaskState;
enum {
    NSURLSessionTaskStateRunning = 0,
    NSURLSessionTaskStateSuspended = 1,
    NSURLSessionTaskStateCanceling = 2,
    NSURLSessionTaskStateCompleted = 3
};
@interface NSURLSessionTask : NSObject
- (NSUInteger)taskIdentifier;
- (NSURLRequest *)originalRequest;
- (NSURLRequest *)currentRequest;
- (NSURLResponse *)response;
- (NSError *)error;
- (NSURLSessionTaskState)state;
- (long long)countOfBytesSent;
- (long long)countOfBytesReceived;
- (long long)countOfBytesExpectedToSend;
- (long long)countOfBytesExpectedToReceive;
- (NSString *)taskDescription;
- (void)setTaskDescription:(NSString *)description;
- (float)priority;
- (void)setPriority:(float)priority;
- (NSDate *)earliestBeginDate;
- (void)setEarliestBeginDate:(NSDate *)date;
- (NSProgress *)progress;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)resume;
- (void)suspend;
- (void)cancel;
@end
@interface NSURLSessionDataTask : NSURLSessionTask
@end
@interface NSURLSessionDownloadTask : NSURLSessionTask
- (void)cancelByProducingResumeData:(id)completionHandler;
@end
@interface NSURLSessionUploadTask : NSURLSessionDataTask
@end
@interface NSURLSessionStreamTask : NSURLSessionTask
- (void)captureStreams;
- (void)startSecureConnection;
- (void)stopSecureConnection;
- (void)closeRead;
- (void)closeWrite;
- (void)readDataOfMinLength:(NSUInteger)minLength
                  maxLength:(NSUInteger)maxLength
                    timeout:(double)timeout
          completionHandler:(id)completionHandler;
- (void)writeData:(NSData *)data
          timeout:(double)timeout
completionHandler:(id)completionHandler;
@end
@interface NSURLSessionWebSocketTask : NSURLSessionTask
- (NSInteger)maximumMessageSize;
- (void)setMaximumMessageSize:(NSInteger)size;
- (void)sendMessage:(NSURLSessionWebSocketMessage *)message
  completionHandler:(id)completionHandler;
- (void)receiveMessageWithCompletionHandler:(id)handler;
- (void)cancelWithCloseCode:(NSInteger)code
                     reason:(NSData *)reason;
- (NSInteger)closeCode;
- (NSData *)closeReason;
@end

// NSURLSessionTaskTransactionMetrics: request,
// response, protocol name, phase dates, fetch
// type, connection flags and byte counts held
// as real values in-process, recorded by the
// session for one transaction. There is no
// public initializer or setter taking values,
// so no argument is accepted or coerced; plain
// init holds no request or response, no
// protocol name, no phase dates, fetch type 0,
// all flags false and zero byte counts. Phase
// dates are fresh objects each call over the
// held values.
typedef NSInteger NSURLSessionTaskMetricsResourceFetchType;
enum {
    NSURLSessionTaskMetricsResourceFetchTypeUnknown = 0,
    NSURLSessionTaskMetricsResourceFetchTypeNetworkLoad = 1,
    NSURLSessionTaskMetricsResourceFetchTypeServerPush = 2,
    NSURLSessionTaskMetricsResourceFetchTypeLocalCache = 3
};
@interface NSURLSessionTaskTransactionMetrics : NSObject
- (NSURLRequest *)request;
- (NSURLResponse *)response;
- (NSString *)networkProtocolName;
- (NSDate *)fetchStartDate;
- (NSDate *)domainLookupStartDate;
- (NSDate *)domainLookupEndDate;
- (NSDate *)connectStartDate;
- (NSDate *)connectEndDate;
- (NSDate *)secureConnectionStartDate;
- (NSDate *)secureConnectionEndDate;
- (NSDate *)requestStartDate;
- (NSDate *)requestEndDate;
- (NSDate *)responseStartDate;
- (NSDate *)responseEndDate;
- (NSURLSessionTaskMetricsResourceFetchType)resourceFetchType;
- (BOOL)isProxyConnection;
- (BOOL)isReusedConnection;
- (BOOL)isMultipath;
- (BOOL)isCellular;
- (BOOL)isExpensive;
- (BOOL)isConstrained;
- (long long)requestHeaderBytesSent;
- (long long)requestBodyBytesSent;
- (long long)requestBodyBytesBeforeEncoding;
- (long long)responseHeaderBytesReceived;
- (long long)responseBodyBytesReceived;
- (long long)responseBodyBytesAfterDecoding;
@end

// NSURLSessionTaskMetrics: task interval,
// redirect count and transaction metrics held
// as real values in-process, recorded by the
// session when a task finishes. There is no
// public initializer or setter taking values,
// so no argument is accepted or coerced; plain
// init holds a zero interval, zero redirects
// and no transactions. The interval and the
// transaction array are fresh objects each
// call over the held values.
@interface NSURLSessionTaskMetrics : NSObject
- (NSDateInterval *)taskInterval;
- (NSUInteger)redirectCount;
- (NSArray *)transactionMetrics;
@end

// NSURLSessionWebSocketMessage: type and payload
// held as real values in-process, data kind 0
// holding NSData and string kind 1 holding the
// string, the other payload nil. Nil or
// non-NSData data and nil or non-string string
// raise NSInvalidArgumentException; nothing is
// coerced. Plain init is a data message with no
// payload.
typedef NSInteger NSURLSessionWebSocketMessageType;
enum {
    NSURLSessionWebSocketMessageTypeData = 0,
    NSURLSessionWebSocketMessageTypeString = 1
};
@interface NSURLSessionWebSocketMessage : NSObject
- (id)initWithData:(NSData *)data;
- (id)initWithString:(NSString *)string;
- (NSURLSessionWebSocketMessageType)type;
- (NSData *)data;
- (NSString *)string;
@end

// NSURLCredential: user, password and persistence
// held as real values in-process. A nil password is
// no password; an empty password is a password. A
// nil or non-string user, a non-string password, or
// persistence outside 0-3 raises
// NSInvalidArgumentException. The identity form
// holds certificates in a fresh array each call;
// there is no SecIdentity or SecTrust model, so
// identity is nil and the trust form is the plain
// default. Plain init holds an empty user, no
// password and persistence None. The password never
// appears in description.
typedef NSUInteger NSURLCredentialPersistence;
enum {
    NSURLCredentialPersistenceNone = 0,
    NSURLCredentialPersistenceForSession = 1,
    NSURLCredentialPersistencePermanent = 2,
    NSURLCredentialPersistenceSynchronizable = 3
};
@interface NSURLCredential : NSObject
+ (NSURLCredential *)credentialWithUser:(NSString *)user
                               password:(NSString *)password
                            persistence:(NSURLCredentialPersistence)persistence;
+ (NSURLCredential *)credentialWithIdentity:(id)identity
                               certificates:(NSArray *)certificates
                                persistence:(NSURLCredentialPersistence)persistence;
+ (NSURLCredential *)credentialForTrust:(id)trust;
- (id)initWithUser:(NSString *)user
          password:(NSString *)password
       persistence:(NSURLCredentialPersistence)persistence;
- (id)initWithIdentity:(id)identity
          certificates:(NSArray *)certificates
           persistence:(NSURLCredentialPersistence)persistence;
- (id)initWithTrust:(id)trust;
- (NSString *)user;
- (NSString *)password;
- (BOOL)hasPassword;
- (NSURLCredentialPersistence)persistence;
- (NSArray *)certificates;
- (id)identity;
@end

// NSURLProtectionSpace: host, port, protocol or
// proxy type, realm and authenticationMethod held
// as real values in-process. A nil or non-string
// host, protocol, proxy type or authentication
// method, a non-string realm, or a port outside
// 0-65535 raises NSInvalidArgumentException; a nil
// realm is no realm. The proxy form holds protocol
// nil with proxyType set and isProxy YES.
// receivesCredentialSecurely only for https, direct
// or proxy. No SecTrust model: serverTrust is nil
// and distinguishedNames a fresh empty array. Plain
// init holds empty host, protocol and method, port
// 0. Authentication method and proxy type constants
// are the usual string values.
#define NSURLAuthenticationMethodDefault \
    @"NSURLAuthenticationMethodDefault"
#define NSURLAuthenticationMethodHTTPBasic \
    @"NSURLAuthenticationMethodHTTPBasic"
#define NSURLAuthenticationMethodHTTPDigest \
    @"NSURLAuthenticationMethodHTTPDigest"
#define NSURLAuthenticationMethodHTMLForm \
    @"NSURLAuthenticationMethodHTMLForm"
#define NSURLAuthenticationMethodNegotiate \
    @"NSURLAuthenticationMethodNegotiate"
#define NSURLAuthenticationMethodNTLM \
    @"NSURLAuthenticationMethodNTLM"
#define NSURLAuthenticationMethodClientCertificate \
    @"NSURLAuthenticationMethodClientCertificate"
#define NSURLAuthenticationMethodServerTrust \
    @"NSURLAuthenticationMethodServerTrust"
#define NSURLProtectionSpaceHTTP @"http"
#define NSURLProtectionSpaceHTTPS @"https"
#define NSURLProtectionSpaceFTP @"ftp"
#define NSURLProtectionSpaceHTTPProxy @"http"
#define NSURLProtectionSpaceHTTPSProxy @"https"
#define NSURLProtectionSpaceFTPProxy @"ftp"
#define NSURLProtectionSpaceSOCKSProxy @"socks"
@interface NSURLProtectionSpace : NSObject
- (id)initWithHost:(NSString *)host
              port:(NSInteger)port
          protocol:(NSString *)protocol
             realm:(NSString *)realm
authenticationMethod:(NSString *)authenticationMethod;
- (id)initWithProxyHost:(NSString *)host
                   port:(NSInteger)port
                   type:(NSString *)type
                  realm:(NSString *)realm
   authenticationMethod:(NSString *)authenticationMethod;
- (NSString *)host;
- (NSInteger)port;
- (NSString *)protocol;
- (NSString *)realm;
- (NSString *)authenticationMethod;
- (BOOL)isProxy;
- (NSString *)proxyType;
- (BOOL)receivesCredentialSecurely;
- (id)serverTrust;
- (NSArray *)distinguishedNames;
@end

// NSURLAuthenticationChallenge: protectionSpace,
// proposedCredential, previousFailureCount,
// failureResponse and error held as real values
// in-process. A nil or non-NSURLProtectionSpace
// space, a non-NSURLCredential proposed credential,
// a negative failure count, a non-NSURLResponse
// failure response or a non-NSError error raises
// NSInvalidArgumentException; nothing is coerced.
// Nil proposed credential, failure response and
// error are held as none. The sender argument is
// not retained; sender answers a fresh sender
// object. Plain init holds no space, credential,
// response or error and zero failures.
@class NSURLAuthenticationChallenge;
@protocol NSURLAuthenticationChallengeSender
- (void)useCredential:(NSURLCredential *)credential
    forAuthenticationChallenge:
        (NSURLAuthenticationChallenge *)challenge;
- (void)continueWithoutCredentialForAuthenticationChallenge:
    (NSURLAuthenticationChallenge *)challenge;
- (void)cancelAuthenticationChallenge:
    (NSURLAuthenticationChallenge *)challenge;
- (void)performDefaultHandlingForAuthenticationChallenge:
    (NSURLAuthenticationChallenge *)challenge;
- (void)rejectProtectionSpaceAndContinueWithChallenge:
    (NSURLAuthenticationChallenge *)challenge;
@end
@interface NSURLAuthenticationChallenge : NSObject
- (id)initWithProtectionSpace:
        (NSURLProtectionSpace *)space
          proposedCredential:
        (NSURLCredential *)proposedCredential
        previousFailureCount:(NSInteger)previousFailureCount
             failureResponse:(NSURLResponse *)failureResponse
                       error:(NSError *)error
                      sender:(id)sender;
- (NSURLProtectionSpace *)protectionSpace;
- (NSURLCredential *)proposedCredential;
- (NSInteger)previousFailureCount;
- (NSURLResponse *)failureResponse;
- (NSError *)error;
- (id)sender;
@end

// NSURLCredentialStorage: credentials and defaults
// held as real values in-process keyed by
// protection space equality and credential user.
// A nil or non-NSURLProtectionSpace space, a nil
// or non-NSURLCredential credential, or
// non-dictionary remove options raises
// NSInvalidArgumentException; nothing is coerced.
// A nil default credential clears the default.
// Plain init is empty storage.
@interface NSURLCredentialStorage : NSObject
+ (NSURLCredentialStorage *)sharedCredentialStorage;
- (NSDictionary *)credentialsForProtectionSpace:
    (NSURLProtectionSpace *)space;
- (void)setCredential:(NSURLCredential *)credential
    forProtectionSpace:(NSURLProtectionSpace *)space;
- (void)removeCredential:(NSURLCredential *)credential
    forProtectionSpace:(NSURLProtectionSpace *)space;
- (void)removeCredential:(NSURLCredential *)credential
    forProtectionSpace:(NSURLProtectionSpace *)space
                 options:(NSDictionary *)options;
- (NSURLCredential *)defaultCredentialForProtectionSpace:
    (NSURLProtectionSpace *)space;
- (void)setDefaultCredential:(NSURLCredential *)credential
    forProtectionSpace:(NSURLProtectionSpace *)space;
- (NSDictionary *)allCredentials;
@end

@interface NSError : NSObject {
    NSString *_domain;
    NSInteger _code;
    NSDictionary *_userInfo;
}
+ (NSError *)errorWithDomain:(NSString *)domain
                        code:(NSInteger)code
                    userInfo:(NSDictionary *)userInfo;
- (id)initWithDomain:(NSString *)domain
                code:(NSInteger)code
            userInfo:(NSDictionary *)userInfo;
- (NSString *)domain;
- (NSInteger)code;
- (NSDictionary *)userInfo;
- (NSString *)localizedDescription;
@end

// Reading options: MutableContainers 1, MutableLeaves 2,
// AllowFragments 4. Writing options: PrettyPrinted 1,
// SortedKeys 2, FragmentsAllowed 4, WithoutEscapingSlashes 8.
@interface NSJSONSerialization : NSObject
+ (id)JSONObjectWithData:(NSData *)data options:(NSUInteger)opt error:(id *)error;
+ (NSData *)dataWithJSONObject:(id)obj options:(NSUInteger)opt error:(id *)error;
+ (BOOL)isValidJSONObject:(id)obj;
@end

#endif
