// App-gate fixture: DataUuid. The NSData/NSMutableData
// and NSUUID shape nearly every real app uses for payloads,
// caches and identifiers: bytes/length/getBytes, equality
// and hash by content, hex description, subdata ranges,
// rangeOfData search options, base64 encode/decode with
// padding, line-length and line-ending options, strict
// invalid-input nil, mutable append/replace/reset/setLength,
// copy snapshots, write/read file round-trips, and NSUUID
// parsing with case normalization, strict invalid nil,
// UUID bytes round-trip and random version-4 generation.
// Host checks exact labels plus swatch pixels (red
// ready/uuid, green base64, blue mutate). Every value is
// fixed except the random UUID shape checks.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSData (GateDataUuid)
+ (NSData *)dataWithData:(NSData *)data;
+ (NSData *)dataWithContentsOfFile:(NSString *)path;
+ (NSData *)dataWithContentsOfURL:(id)url;
- (id)initWithData:(NSData *)data;
- (id)initWithContentsOfFile:(NSString *)path;
- (id)initWithBase64EncodedString:(NSString *)string
                          options:(NSUInteger)options;
- (id)initWithBase64EncodedData:(NSData *)data
                        options:(NSUInteger)options;
- (BOOL)isEqualToData:(NSData *)data;
- (NSData *)subdataWithRange:(NSRange)range;
- (NSRange)rangeOfData:(NSData *)data
               options:(NSUInteger)options
                 range:(NSRange)range;
- (void)getBytes:(void *)buffer length:(NSUInteger)length;
- (void)getBytes:(void *)buffer range:(NSRange)range;
- (NSString *)base64EncodedStringWithOptions:(NSUInteger)options;
- (NSData *)base64EncodedDataWithOptions:(NSUInteger)options;
- (BOOL)writeToFile:(NSString *)path atomically:(BOOL)atomically;
- (BOOL)writeToURL:(id)url atomically:(BOOL)atomically;
@end

@interface NSMutableData : NSData
+ (NSMutableData *)dataWithCapacity:(NSUInteger)capacity;
+ (NSMutableData *)dataWithLength:(NSUInteger)length;
- (id)initWithCapacity:(NSUInteger)capacity;
- (void *)mutableBytes;
- (void)appendData:(NSData *)data;
- (void)appendBytes:(const void *)bytes length:(NSUInteger)length;
- (void)increaseLengthBy:(NSUInteger)extraLength;
- (void)setLength:(NSUInteger)length;
- (void)replaceBytesInRange:(NSRange)range
                  withBytes:(const void *)bytes;
- (void)replaceBytesInRange:(NSRange)range
                  withBytes:(const void *)bytes
                     length:(NSUInteger)length;
- (void)resetBytesInRange:(NSRange)range;
- (void)setData:(NSData *)data;
@end

@interface NSUUID (GateDataUuid)
- (id)initWithUUIDBytes:(const unsigned char *)bytes;
- (void)getUUIDBytes:(unsigned char *)buffer;
@end

@interface NSURL : NSObject
- (NSURL *)URLByAppendingPathComponent:(NSString *)component;
- (NSString *)path;
@end

@interface NSFileManager : NSObject
+ (NSFileManager *)defaultManager;
- (NSURL *)temporaryDirectory;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSData *gateData(const char *bytes, NSUInteger length) {
    return [NSData dataWithBytes:bytes length:length];
}

static NSData *gateText(NSString *text) {
    return [text dataUsingEncoding:4];
}

static BOOL gateBytesEqual(NSData *data, const char *bytes,
                           NSUInteger length) {
    if (!data || [data length] != length) return NO;
    const unsigned char *actual =
        (const unsigned char *)[data bytes];
    for (NSUInteger i = 0; i < length; i++) {
        if (actual[i] != (unsigned char)bytes[i]) return NO;
    }
    return YES;
}

static NSUInteger gateCStringLength(const char *text) {
    NSUInteger length = 0;
    while (text && text[length]) length++;
    return length;
}

@interface GateDataUuidViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_base64Button;
    UIButton *_mutateButton;
    UIButton *_uuidButton;
}
- (void)base64Tapped:(UIButton *)sender;
- (void)mutateTapped:(UIButton *)sender;
- (void)uuidTapped:(UIButton *)sender;
@end

@implementation GateDataUuidViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 80, 50)];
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
    [title setText:@"DataUuid"];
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

    // Content identity: bytes, length, equality and hash
    // by content, hex description in 4-byte groups.
    NSData *hello = gateData("Hello", 5);
    check([hello length] == 5);
    check(gateBytesEqual(hello, "Hello", 5));
    NSData *helloCopy = [NSData dataWithData:hello];
    check([hello isEqualToData:helloCopy]);
    check([hello isEqual:helloCopy]);
    check([hello hash] == [helloCopy hash]);
    check(![hello isEqualToData:gateData("Hellp", 5)]);
    check(![hello isEqual:gateData("Hell", 4)]);
    check(![hello isEqual:nil]);
    check(![hello isEqualToData:nil]);
    check([[hello description]
        isEqualToString:@"<48656c6c 6f>"]);
    NSData *empty = [NSData data];
    check([empty length] == 0);
    check([[empty description] isEqualToString:@"<>"]);
    check([empty isEqual:gateData("", 0)]);

    // Subdata and byte extraction honour the range.
    check(gateBytesEqual(
        [hello subdataWithRange:NSMakeRange(1, 3)], "ell", 3));
    check([[hello subdataWithRange:NSMakeRange(5, 0)]
        length] == 0);
    check(gateBytesEqual(
        [hello subdataWithRange:NSMakeRange(0, 5)], "Hello", 5));
    unsigned char buffer[8] = {0};
    [hello getBytes:buffer length:3];
    check(buffer[0] == 'H' && buffer[1] == 'e' &&
          buffer[2] == 'l' && buffer[3] == 0);
    [hello getBytes:buffer range:NSMakeRange(2, 2)];
    check(buffer[0] == 'l' && buffer[1] == 'l');

    // String round-trip through UTF-8 data.
    NSData *utf8 = gateText(@"caf\u00e9");
    check([utf8 length] == 5);
    check([[[NSString alloc] initWithData:utf8 encoding:4]
        isEqualToString:@"caf\u00e9"]);

    // rangeOfData: forward, backwards, anchored, and a
    // restricted search range. NSNotFound is NSIntegerMax.
    NSData *haystack = gateText(@"hello hello");
    NSData *needle = gateText(@"llo");
    NSRange found = [haystack rangeOfData:needle options:0
        range:NSMakeRange(0, 11)];
    check(found.location == 2 && found.length == 3);
    found = [haystack rangeOfData:needle options:1
        range:NSMakeRange(0, 11)];
    check(found.location == 8 && found.length == 3);
    found = [haystack rangeOfData:needle options:2
        range:NSMakeRange(0, 11)];
    check(found.location == (NSUInteger)0x7fffffffffffffffULL &&
          found.length == 0);
    found = [haystack rangeOfData:needle options:3
        range:NSMakeRange(0, 11)];
    check(found.location == 8 && found.length == 3);
    found = [haystack rangeOfData:needle options:1
        range:NSMakeRange(0, 5)];
    check(found.location == 2 && found.length == 3);
    found = [haystack rangeOfData:gateText(@"xyz") options:0
        range:NSMakeRange(0, 11)];
    check(found.location == (NSUInteger)0x7fffffffffffffffULL);

    _base64Button = [self buttonWithTitle:@"Base64" x:65
        action:@selector(base64Tapped:) inView:view];
    _mutateButton = [self buttonWithTitle:@"Mutate" x:155
        action:@selector(mutateTapped:) inView:view];
    _uuidButton = [self buttonWithTitle:@"UUID" x:245
        action:@selector(uuidTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Data Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)base64Tapped:(UIButton *)sender {
    check(sender == _base64Button);
    // Padding shapes for 1, 2 and 3 byte remainders.
    check([[gateText(@"Hello") base64EncodedStringWithOptions:0]
        isEqualToString:@"SGVsbG8="]);
    check([[gateText(@"Hello, World!")
        base64EncodedStringWithOptions:0]
        isEqualToString:@"SGVsbG8sIFdvcmxkIQ=="]);
    check([[gateText(@"f") base64EncodedStringWithOptions:0]
        isEqualToString:@"Zg=="]);
    check([[gateText(@"fo") base64EncodedStringWithOptions:0]
        isEqualToString:@"Zm8="]);
    check([[gateText(@"foo") base64EncodedStringWithOptions:0]
        isEqualToString:@"Zm9v"]);
    check([[gateText(@"foob") base64EncodedStringWithOptions:0]
        isEqualToString:@"Zm9vYg=="]);
    check([[[NSData data] base64EncodedStringWithOptions:0]
        isEqualToString:@""]);
    check(gateBytesEqual(
        [gateText(@"Hello") base64EncodedDataWithOptions:0],
        "SGVsbG8=", 8));

    // Decode round-trips, from string and from data.
    check(gateBytesEqual([[NSData alloc]
        initWithBase64EncodedString:@"SGVsbG8sIFdvcmxkIQ=="
        options:0], "Hello, World!", 13));
    check(gateBytesEqual([[NSData alloc]
        initWithBase64EncodedData:gateText(@"Zm9vYg==")
        options:0], "foob", 4));
    check([[[NSData alloc] initWithBase64EncodedString:@""
        options:0] length] == 0);

    // Line-length options wrap at 64 and 76 characters;
    // the line-ending options pick CR, LF or CRLF.
    NSMutableData *sixty = [NSMutableData dataWithLength:60];
    unsigned char *fill = (unsigned char *)[sixty mutableBytes];
    for (NSUInteger i = 0; i < 60; i++) fill[i] = 'A';
    const char *wrapped = [[sixty
        base64EncodedStringWithOptions:1] UTF8String];
    check(gateCStringLength(wrapped) == 81);
    check(wrapped[0] == 'Q' && wrapped[1] == 'U' &&
          wrapped[2] == 'F' && wrapped[3] == 'B');
    check(wrapped[64] == '\n' && wrapped[65] == 'Q');
    const char *wrapped76 = [[sixty
        base64EncodedStringWithOptions:2] UTF8String];
    check(gateCStringLength(wrapped76) == 81);
    check(wrapped76[76] == '\n' && wrapped76[77] == 'Q');
    const char *wrappedCR = [[sixty
        base64EncodedStringWithOptions:(1 | 16)] UTF8String];
    check(gateCStringLength(wrappedCR) == 81);
    check(wrappedCR[64] == '\r' && wrappedCR[65] == 'Q');
    const char *wrappedCRLF = [[sixty
        base64EncodedStringWithOptions:(1 | 16 | 32)] UTF8String];
    check(gateCStringLength(wrappedCRLF) == 82);
    check(wrappedCRLF[64] == '\r' && wrappedCRLF[65] == '\n' &&
          wrappedCRLF[66] == 'Q');

    // Wrapped text decodes only with ignore-unknown set;
    // unknown characters are skipped there, not elsewhere.
    NSString *wrappedText = [sixty
        base64EncodedStringWithOptions:1];
    check([[[NSData alloc]
        initWithBase64EncodedString:wrappedText options:1]
        isEqualToData:sixty]);
    check([[NSData alloc]
        initWithBase64EncodedString:wrappedText options:0] == nil);
    check(gateBytesEqual([[NSData alloc]
        initWithBase64EncodedString:@"SGVs bG8=\n" options:1],
        "Hello", 5));

    // Invalid input is nil: bad characters, missing or
    // misplaced padding, data after padding.
    check([[NSData alloc]
        initWithBase64EncodedString:@"!!!" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"QQ" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"QQ==QQ==" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"Q===" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"=QQ=" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"QQ=Q" options:0] == nil);
    check([[NSData alloc]
        initWithBase64EncodedString:@"SGVsbG8" options:0] == nil);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"B64 SGVsbG8= F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)mutateTapped:(UIButton *)sender {
    check(sender == _mutateButton);
    // Zero-filled length, writable bytes, append shapes.
    NSMutableData *data = [NSMutableData dataWithLength:4];
    check([data length] == 4);
    check(gateBytesEqual(data, "\0\0\0\0", 4));
    unsigned char *bytes = (unsigned char *)[data mutableBytes];
    bytes[0] = 'A';
    bytes[1] = 'B';
    check(gateBytesEqual(data, "AB\0\0", 4));
    [data appendData:gateText(@"CD")];
    [data appendBytes:"E" length:1];
    check(gateBytesEqual(data, "AB\0\0CDE", 7));
    [data increaseLengthBy:2];
    check([data length] == 9);
    check(gateBytesEqual([data subdataWithRange:NSMakeRange(7, 2)],
        "\0\0", 2));
    [data setLength:5];
    check(gateBytesEqual(data, "AB\0\0C", 5));
    [data setLength:7];
    check(gateBytesEqual(data, "AB\0\0C\0\0", 7));

    // Replace grows and shrinks; reset zeroes in place.
    [data setLength:5];
    [data replaceBytesInRange:NSMakeRange(2, 1)
        withBytes:"XYZ" length:3];
    check(gateBytesEqual(data, "ABXYZ\0C", 7));
    [data replaceBytesInRange:NSMakeRange(0, 2) withBytes:"hi"];
    check(gateBytesEqual(data, "hiXYZ\0C", 7));
    [data replaceBytesInRange:NSMakeRange(2, 3)
        withBytes:"Q" length:1];
    check(gateBytesEqual(data, "hiQ\0C", 5));
    [data resetBytesInRange:NSMakeRange(0, 2)];
    check(gateBytesEqual(data, "\0\0Q\0C", 5));
    [data setData:gateText(@"final!")];
    check(gateBytesEqual(data, "final!", 6));

    // Copy is a snapshot; mutableCopy appends on its own.
    NSData *snapshot = [data copy];
    [data appendData:gateText(@"?")];
    check([data length] == 7);
    check(gateBytesEqual(snapshot, "final!", 6));
    NSMutableData *mutableCopy = [snapshot mutableCopy];
    [mutableCopy appendData:gateText(@"!")];
    check(gateBytesEqual(mutableCopy, "final!!", 7));
    check(gateBytesEqual(snapshot, "final!", 6));

    // Capacity construction starts empty and grows.
    NSMutableData *capacity =
        [[NSMutableData alloc] initWithCapacity:16];
    check([capacity length] == 0);
    [capacity appendData:gateText(@"cap")];
    check(gateBytesEqual(capacity, "cap", 3));
    check([[NSMutableData dataWithCapacity:16] length] == 0);

    // File round-trip through the temporary directory,
    // by URL and by path; missing reads are nil and a
    // write into a missing directory fails.
    NSURL *fileURL = [[[NSFileManager defaultManager]
        temporaryDirectory]
        URLByAppendingPathComponent:@"gate-datauuid.bin"];
    check([data writeToURL:fileURL atomically:YES]);
    check([[NSData dataWithContentsOfURL:fileURL]
        isEqualToData:data]);
    check([data writeToFile:[fileURL path] atomically:NO]);
    check([[[NSData alloc]
        initWithContentsOfFile:[fileURL path]]
        isEqualToData:data]);
    check([NSData dataWithContentsOfFile:
        @"/tmp/gate-datauuid-missing.bin"] == nil);
    check(![data writeToFile:
        @"/tmp/gate-datauuid-no-dir/f.bin" atomically:YES]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Mut Len:%ld F:%ld@%ld",
        (long)[data length],
        (long)g_failures, (long)g_first_fail]];
}
- (void)uuidTapped:(UIButton *)sender {
    check(sender == _uuidButton);
    // Lowercase and mixed case parse and normalize to the
    // uppercase canonical string; equality and hash agree.
    NSUUID *uuid = [[NSUUID alloc] initWithUUIDString:
        @"e621e1f8-c36c-495a-93fc-0c247a3e6e5f"];
    check(uuid != nil);
    check([[uuid UUIDString] isEqualToString:
        @"E621E1F8-C36C-495A-93FC-0C247A3E6E5F"]);
    NSUUID *same = [[NSUUID alloc] initWithUUIDString:
        @"E621e1F8-c36C-495a-93FC-0c247A3e6E5f"];
    check([uuid isEqual:same]);
    check([uuid hash] == [same hash]);
    check([[uuid description] isEqualToString:[uuid UUIDString]]);
    NSUUID *other = [[NSUUID alloc] initWithUUIDString:
        @"E621E1F8-C36C-495A-93FC-0C247A3E6E60"];
    check(![uuid isEqual:other]);
    check(![uuid isEqual:nil]);

    // UUID bytes round-trip exactly.
    unsigned char raw[16] = {0};
    [uuid getUUIDBytes:raw];
    check(raw[0] == 0xE6 && raw[1] == 0x21 && raw[2] == 0xE1 &&
          raw[3] == 0xF8 && raw[15] == 0x5F);
    NSUUID *fromBytes = [[NSUUID alloc] initWithUUIDBytes:raw];
    check([fromBytes isEqual:uuid]);
    check([[fromBytes UUIDString]
        isEqualToString:[uuid UUIDString]]);

    // Invalid strings are nil: no hyphens, misplaced
    // hyphens, braces, short, non-hex and empty.
    check([[NSUUID alloc] initWithUUIDString:
        @"E621E1F8C36C495A93FC0C247A3E6E5F"] == nil);
    check([[NSUUID alloc] initWithUUIDString:
        @"E621E1F-8C36C-495A-93FC-0C247A3E6E5F"] == nil);
    check([[NSUUID alloc] initWithUUIDString:
        @"{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}"] == nil);
    check([[NSUUID alloc] initWithUUIDString:
        @"E621E1F8-C36C-495A-93FC"] == nil);
    check([[NSUUID alloc] initWithUUIDString:
        @"E621E1F8-C36C-495A-93FC-0C247A3E6E5G"] == nil);
    check([[NSUUID alloc] initWithUUIDString:@""] == nil);
    check([[NSUUID alloc] initWithUUIDString:
        @"E621E1F8-C36C-495A-93FC-0C247A3E6E5F0"] == nil);

    // Random UUIDs are version 4, variant 10xx, distinct.
    NSUUID *randomA = [NSUUID UUID];
    NSUUID *randomB = [NSUUID UUID];
    check(randomA != nil && randomB != nil);
    check(![randomA isEqual:randomB]);
    NSString *randomText = [randomA UUIDString];
    check([randomText length] == 36);
    check([randomText characterAtIndex:14] == '4');
    unichar variant = [randomText characterAtIndex:19];
    check(variant == '8' || variant == '9' ||
          variant == 'A' || variant == 'B');
    check([[[NSUUID alloc] initWithUUIDString:randomText]
        isEqual:randomA]);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"UUID E621E1F8 F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateDataUuidAppDelegate : NSObject {
    UIWindow *_window;
    GateDataUuidViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDataUuidAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDataUuidViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass(
                [GateDataUuidAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
