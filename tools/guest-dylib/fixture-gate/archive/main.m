// App-gate fixture: Archive. The NSKeyedArchiver,
// NSKeyedUnarchiver and NSPropertyListSerialization shape
// real apps use for saved state and plist files: keyed
// archive round-trips of nested containers with shared
// references keeping identity, secure-coding class checks
// (a wrong root class is nil + NSCocoaErrorDomain 4864,
// garbage data likewise), class-name substitution, archive
// to file and back, instance coder fields, and plist
// binary/XML/OpenStep round-trips with the format
// out-parameter, mutability options (containers, leaves),
// invalid format and non-plist types rejected with 3840.
// Host checks exact labels plus swatch pixels (red ready,
// green file, blue plist). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateArchive)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:(double)seconds;
- (double)timeIntervalSinceReferenceDate;
@end

@interface NSData (GateArchive)
- (BOOL)isEqualToData:(NSData *)data;
@end

@interface NSMutableData : NSData
+ (NSMutableData *)data;
- (void)appendData:(NSData *)data;
@end

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
@end

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
@end

@interface NSKeyedArchiver : NSObject
+ (NSData *)archivedDataWithRootObject:(id)root;
+ (NSData *)archivedDataWithRootObject:(id)root
              requiringSecureCoding:(BOOL)secure
                              error:(id *)error;
+ (BOOL)archiveRootObject:(id)root toFile:(NSString *)path;
+ (NSString *)classNameForClass:(Class)aClass;
+ (void)setClassName:(NSString *)name forClass:(Class)aClass;
- (id)initForWritingWithMutableData:(NSMutableData *)data;
- (id)initRequiringSecureCoding:(BOOL)secure;
- (void)encodeRootObject:(id)root;
- (void)encodeObject:(id)object forKey:(NSString *)key;
- (void)encodeInteger:(NSInteger)value forKey:(NSString *)key;
- (void)encodeBool:(BOOL)value forKey:(NSString *)key;
- (void)encodeDouble:(double)value forKey:(NSString *)key;
- (void)finishEncoding;
- (NSData *)encodedData;
- (BOOL)allowsKeyedCoding;
@end

@interface NSKeyedUnarchiver : NSObject
+ (id)unarchiveObjectWithData:(NSData *)data;
+ (id)unarchiveObjectWithFile:(NSString *)path;
+ (id)unarchivedObjectOfClass:(Class)aClass
                     fromData:(NSData *)data
                        error:(id *)error;
+ (id)unarchivedObjectOfClasses:(NSSet *)classes
                       fromData:(NSData *)data
                          error:(id *)error;
+ (void)setClass:(Class)aClass forClassName:(NSString *)name;
- (id)initForReadingFromData:(NSData *)data error:(id *)error;
- (id)decodeObjectForKey:(NSString *)key;
- (NSInteger)decodeIntegerForKey:(NSString *)key;
- (BOOL)decodeBoolForKey:(NSString *)key;
- (double)decodeDoubleForKey:(NSString *)key;
- (BOOL)containsValueForKey:(NSString *)key;
- (void)finishDecoding;
@end

@interface NSPropertyListSerialization : NSObject
+ (NSData *)dataWithPropertyList:(id)plist
                          format:(NSUInteger)format
                         options:(NSUInteger)options
                           error:(id *)error;
+ (id)propertyListWithData:(NSData *)data
                   options:(NSUInteger)options
                    format:(NSUInteger *)format
                     error:(id *)error;
+ (BOOL)propertyList:(id)plist isValidForFormat:(NSUInteger)format;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
#define check(...) do { \
    if (!(__VA_ARGS__)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSString *gateLabel(NSString *prefix) {
    NSString *label = [NSString stringWithFormat:
        @"%@ F:%ld@%ld", prefix,
        (long)g_failures, (long)g_first_fail];
    for (NSInteger i = 0; i < g_failures && i < 8; i++) {
        label = [label stringByAppendingFormat:
            @",%ld", (long)g_fail_lines[i]];
    }
    return label;
}

static BOOL gateError(id error, NSInteger code) {
    return error != nil &&
        [[error domain] isEqualToString:@"NSCocoaErrorDomain"] &&
        [error code] == code;
}

static BOOL gateHasPrefix(NSData *data, const char *prefix) {
    NSUInteger length = 0;
    while (prefix[length]) {
        length++;
    }
    if ([data length] < length) {
        return NO;
    }
    const unsigned char *bytes = [data bytes];
    for (NSUInteger i = 0; i < length; i++) {
        if (bytes[i] != (unsigned char)prefix[i]) {
            return NO;
        }
    }
    return YES;
}

static NSDictionary *gateRoot(void) {
    NSArray *shared = [NSArray arrayWithObjects:
        @"one", [NSNumber numberWithInt:2], [NSNull null], nil];
    NSDictionary *nested = [NSDictionary dictionaryWithObjectsAndKeys:
        @"deep", @"level", [NSNumber numberWithBool:YES], @"flag", nil];
    return [NSDictionary dictionaryWithObjectsAndKeys:
        @"Spy", @"name",
        [NSNumber numberWithInt:42], @"count",
        [NSNumber numberWithDouble:2.5], @"ratio",
        shared, @"a",
        shared, @"b",
        nested, @"nested",
        [NSDate dateWithTimeIntervalSinceReferenceDate:1000], @"when",
        [@"abc" dataUsingEncoding:4], @"blob",
        nil];
}

static void gateCheckRoot(NSDictionary *root) {
    check(root != nil);
    check([root isKindOfClass:[NSDictionary class]]);
    check(![root isKindOfClass:[NSMutableDictionary class]]);
    check([[root objectForKey:@"name"] isEqualToString:@"Spy"]);
    check([[root objectForKey:@"count"] intValue] == 42);
    check([[root objectForKey:@"ratio"] doubleValue] == 2.5);
    NSArray *a = [root objectForKey:@"a"];
    NSArray *b = [root objectForKey:@"b"];
    check([a count] == 3);
    check([[a objectAtIndex:0] isEqualToString:@"one"]);
    check([[a objectAtIndex:1] intValue] == 2);
    check([a objectAtIndex:2] == [NSNull null]);
    // A shared reference keeps identity through the archive.
    check(a == b);
    NSDictionary *nested = [root objectForKey:@"nested"];
    check([[nested objectForKey:@"level"] isEqualToString:@"deep"]);
    check([[nested objectForKey:@"flag"] boolValue] == YES);
    check([[root objectForKey:@"when"]
        timeIntervalSinceReferenceDate] == 1000);
    check([[root objectForKey:@"blob"]
        isEqualToData:[@"abc" dataUsingEncoding:4]]);
}

@interface GateArchiveViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_fileButton;
    UIButton *_plistButton;
}
- (void)fileTapped:(UIButton *)sender;
- (void)plistTapped:(UIButton *)sender;
@end

@implementation GateArchiveViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 110, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Archive"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc]
        initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    _fileButton = [self buttonWithTitle:@"File" x:60
        action:@selector(fileTapped:) inView:view];
    _plistButton = [self buttonWithTitle:@"Plist" x:220
        action:@selector(plistTapped:) inView:view];

    NSDictionary *root = gateRoot();
    NSData *data = [NSKeyedArchiver archivedDataWithRootObject:root];
    check(data != nil);
    check(gateHasPrefix(data, "bplist00"));
    gateCheckRoot([NSKeyedUnarchiver unarchiveObjectWithData:data]);

    // Secure-coding entry points and class checks.
    id error = nil;
    NSData *secure = [NSKeyedArchiver
        archivedDataWithRootObject:root
           requiringSecureCoding:YES
                           error:&error];
    check(secure != nil);
    check(error == nil);
    gateCheckRoot([NSKeyedUnarchiver
        unarchivedObjectOfClass:[NSDictionary class]
                       fromData:secure
                          error:&error]);
    check(error == nil);
    error = nil;
    check([NSKeyedUnarchiver
        unarchivedObjectOfClass:[NSArray class]
                       fromData:secure
                          error:&error] == nil);
    check(gateError(error, 4864));
    error = nil;
    NSSet *both = [NSSet setWithObjects:
        [NSArray class], [NSDictionary class], nil];
    check([both count] == 2);
    gateCheckRoot([NSKeyedUnarchiver
        unarchivedObjectOfClasses:both
                         fromData:secure
                            error:&error]);
    check(error == nil);
    error = nil;
    check([NSKeyedUnarchiver
        unarchivedObjectOfClasses:
            [NSSet setWithObjects:[NSArray class], nil]
                         fromData:secure
                            error:&error] == nil);
    check(gateError(error, 4864));
    error = nil;
    check([NSKeyedUnarchiver
        unarchivedObjectOfClass:[NSDictionary class]
                       fromData:[@"garbage!" dataUsingEncoding:4]
                          error:&error] == nil);
    check(gateError(error, 4864));

    // Instance archiver with a root object.
    NSKeyedArchiver *archiver = [[NSKeyedArchiver alloc]
        initRequiringSecureCoding:NO];
    check([archiver allowsKeyedCoding]);
    [archiver encodeRootObject:root];
    [archiver finishEncoding];
    gateCheckRoot([NSKeyedUnarchiver
        unarchiveObjectWithData:[archiver encodedData]]);

    [_stateLabel setText:gateLabel(@"Archive Ready")];
}
- (void)fileTapped:(UIButton *)sender {
    NSString *path = @"/tmp/gate-archive.bin";
    check([NSKeyedArchiver archiveRootObject:gateRoot() toFile:path]);
    gateCheckRoot([NSKeyedUnarchiver unarchiveObjectWithFile:path]);
    // Overwriting replaces the archive.
    NSArray *list = [NSArray arrayWithObjects:@"x", @"y", nil];
    check([NSKeyedArchiver archiveRootObject:list toFile:path]);
    check([[NSKeyedUnarchiver unarchiveObjectWithFile:path]
        isEqualToArray:list]);
    // A missing parent directory is NO, nothing is created.
    check(![NSKeyedArchiver archiveRootObject:list
        toFile:@"/tmp/gate-no-dir/archive.bin"]);
    check([NSKeyedUnarchiver
        unarchiveObjectWithFile:@"/tmp/gate-missing.bin"] == nil);

    // Instance coder fields at the top level.
    NSMutableData *mutable = [NSMutableData data];
    NSKeyedArchiver *archiver = [[NSKeyedArchiver alloc]
        initForWritingWithMutableData:mutable];
    [archiver encodeObject:@"Spy" forKey:@"name"];
    [archiver encodeInteger:7 forKey:@"count"];
    [archiver encodeBool:YES forKey:@"flag"];
    [archiver encodeDouble:1.5 forKey:@"ratio"];
    [archiver finishEncoding];
    check([mutable length] > 0);
    id error = nil;
    NSKeyedUnarchiver *unarchiver = [[NSKeyedUnarchiver alloc]
        initForReadingFromData:mutable error:&error];
    check(unarchiver != nil);
    check(error == nil);
    check([unarchiver containsValueForKey:@"name"]);
    check(![unarchiver containsValueForKey:@"missing"]);
    check([[unarchiver decodeObjectForKey:@"name"]
        isEqualToString:@"Spy"]);
    check([unarchiver decodeIntegerForKey:@"count"] == 7);
    check([unarchiver decodeBoolForKey:@"flag"] == YES);
    check([unarchiver decodeDoubleForKey:@"ratio"] == 1.5);
    [unarchiver finishDecoding];

    // Class-name substitution round-trips, then restores.
    check([NSKeyedArchiver classNameForClass:
        [NSDictionary class]] == nil);
    [NSKeyedArchiver setClassName:@"GateDict"
                        forClass:[NSDictionary class]];
    check([[NSKeyedArchiver classNameForClass:[NSDictionary class]]
        isEqualToString:@"GateDict"]);
    NSData *renamed = [NSKeyedArchiver
        archivedDataWithRootObject:gateRoot()];
    [NSKeyedUnarchiver setClass:[NSDictionary class]
                  forClassName:@"GateDict"];
    gateCheckRoot([NSKeyedUnarchiver unarchiveObjectWithData:renamed]);
    [NSKeyedArchiver setClassName:@"NSDictionary"
                        forClass:[NSDictionary class]];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"File Done")];
}
- (void)plistTapped:(UIButton *)sender {
    NSDictionary *root = gateRoot();
    id error = nil;
    NSUInteger format = 0;

    // Binary plist.
    NSData *binary = [NSPropertyListSerialization
        dataWithPropertyList:root format:200 options:0 error:&error];
    check(binary != nil);
    check(error == nil);
    check(gateHasPrefix(binary, "bplist00"));
    NSDictionary *parsed = [NSPropertyListSerialization
        propertyListWithData:binary options:0
                      format:&format error:&error];
    check(format == 200);
    check(error == nil);
    check([[parsed objectForKey:@"name"] isEqualToString:@"Spy"]);
    check([[parsed objectForKey:@"count"] intValue] == 42);
    check([[parsed objectForKey:@"ratio"] doubleValue] == 2.5);
    check([[[parsed objectForKey:@"a"] objectAtIndex:0]
        isEqualToString:@"one"]);
    check([[parsed objectForKey:@"when"]
        timeIntervalSinceReferenceDate] == 1000);
    check([[parsed objectForKey:@"blob"]
        isEqualToData:[@"abc" dataUsingEncoding:4]]);
    check(![parsed isKindOfClass:[NSMutableDictionary class]]);
    check(![[parsed objectForKey:@"name"]
        isKindOfClass:[NSMutableString class]]);

    // XML plist.
    NSData *xml = [NSPropertyListSerialization
        dataWithPropertyList:root format:100 options:0 error:&error];
    check(xml != nil);
    check(gateHasPrefix(xml, "<?xml"));
    format = 0;
    parsed = [NSPropertyListSerialization
        propertyListWithData:xml options:0 format:&format error:&error];
    check(format == 100);
    check([[parsed objectForKey:@"name"] isEqualToString:@"Spy"]);

    // OpenStep plist.
    NSData *openstep = [NSPropertyListSerialization
        dataWithPropertyList:root format:1 options:0 error:&error];
    check(openstep != nil);
    format = 0;
    parsed = [NSPropertyListSerialization
        propertyListWithData:openstep options:0
                      format:&format error:&error];
    check(format == 1);
    check([[parsed objectForKey:@"name"] isEqualToString:@"Spy"]);
    check([[parsed objectForKey:@"count"] intValue] == 42);

    // Mutable containers: containers mutate, leaves do not.
    NSMutableDictionary *mutable = [NSPropertyListSerialization
        propertyListWithData:binary options:1
                      format:&format error:&error];
    check([mutable isKindOfClass:[NSMutableDictionary class]]);
    [mutable setObject:@"new" forKey:@"extra"];
    check([[mutable objectForKey:@"extra"] isEqualToString:@"new"]);
    NSMutableArray *mutableList = [mutable objectForKey:@"a"];
    check([mutableList isKindOfClass:[NSMutableArray class]]);
    [mutableList addObject:@"three"];
    check([mutableList count] == 4);
    check(![[mutable objectForKey:@"name"]
        isKindOfClass:[NSMutableString class]]);

    // Mutable leaves: strings mutate too.
    NSMutableDictionary *leaves = [NSPropertyListSerialization
        propertyListWithData:binary options:2
                      format:&format error:&error];
    NSMutableString *leaf = [leaves objectForKey:@"name"];
    check([leaf isKindOfClass:[NSMutableString class]]);
    [leaf appendString:@"boy"];
    check([leaf isEqualToString:@"Spyboy"]);

    // Invalid data, invalid format, non-plist types.
    error = nil;
    check([NSPropertyListSerialization
        propertyListWithData:[@"not a plist" dataUsingEncoding:4]
                     options:0 format:&format error:&error] == nil);
    check(gateError(error, 3840));
    error = nil;
    check([NSPropertyListSerialization
        dataWithPropertyList:root format:999 options:0
                       error:&error] == nil);
    check(gateError(error, 3840));
    check([NSPropertyListSerialization
        propertyList:root isValidForFormat:200]);
    check(![NSPropertyListSerialization
        propertyList:root isValidForFormat:999]);
    NSDictionary *withURL = [NSDictionary dictionaryWithObject:
        [NSURL fileURLWithPath:@"/tmp/x"] forKey:@"url"];
    check(![NSPropertyListSerialization
        propertyList:withURL isValidForFormat:200]);
    error = nil;
    check([NSPropertyListSerialization
        dataWithPropertyList:withURL format:200 options:0
                       error:&error] == nil);
    check(gateError(error, 3840));
    NSSet *set = [NSSet setWithObjects:@"a", nil];
    check(![NSPropertyListSerialization
        propertyList:set isValidForFormat:200]);

    // A top-level fragment round-trips.
    NSData *fragment = [NSPropertyListSerialization
        dataWithPropertyList:@"hello" format:200 options:0 error:&error];
    check(fragment != nil);
    check([[NSPropertyListSerialization
        propertyListWithData:fragment options:0
                      format:&format error:&error]
        isEqualToString:@"hello"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Plist Done")];
}
@end

@interface GateArchiveAppDelegate : NSObject {
    UIWindow *_window;
    GateArchiveViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateArchiveAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateArchiveViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateArchiveAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
