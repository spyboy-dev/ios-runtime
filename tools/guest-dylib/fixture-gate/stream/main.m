// App-gate fixture: NSStream, NSInputStream and
// NSOutputStream edges. Data input chunked reads with
// getBuffer and end status, memory output with the
// data-written key, buffer output short writes, file
// output truncating once at open with append writes and
// read back with offset seek, a bound pair bounded by
// its buffer size ending after the writer closes,
// scheduled delegate events, and a missing input file
// opening into the error status with
// NSCocoaErrorDomain 260. Labels plus swatch pixels
// (red ready, green run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)absoluteString;
@end

@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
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

static NSData *gateData(NSString *text) {
    return [text dataUsingEncoding:4];
}

static NSString *gateText(NSData *data) {
    return [[NSString alloc] initWithData:data encoding:4];
}

static NSString *gateBytes(const unsigned char *bytes,
    NSInteger length) {
    NSData *data = [NSData dataWithBytes:bytes
        length:(NSUInteger)length];
    return gateText(data);
}

@interface GateStreamViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSInteger _events;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
- (void)stream:(NSStream *)stream
    handleEvent:(NSStreamEvent)event;
@end

@implementation GateStreamViewController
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

- (void)stream:(NSStream *)stream
    handleEvent:(NSStreamEvent)event {
    _events |= (NSInteger)event;
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"NSStream"];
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
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    // Data input: not open, unopened read fails, open,
    // chunked reads, getBuffer remainder, end status.
    NSInputStream *input = [NSInputStream
        inputStreamWithData:gateData(@"hello stream")];
    check(input != nil);
    check([input isKindOfClass:[NSInputStream class]]);
    check([input isKindOfClass:[NSStream class]]);
    check([input isKindOfClass:[NSObject class]]);
    check([input streamStatus] == NSStreamStatusNotOpen);
    unsigned char buf[64];
    check([input read:buf maxLength:5] == -1);
    check([input streamError] != nil);
    check(![input hasBytesAvailable]);
    [input open];
    check([input streamStatus] == NSStreamStatusOpen);
    check([input streamError] == nil);
    check([input hasBytesAvailable]);
    unsigned char *direct = 0;
    NSUInteger directLength = 0;
    check([input getBuffer:&direct length:&directLength]);
    check(directLength == 12);
    check([gateBytes(direct, (NSInteger)directLength)
        isEqualToString:@"hello stream"]);
    check([input read:buf maxLength:5] == 5);
    check([gateBytes(buf, 5) isEqualToString:@"hello"]);
    check([input read:buf maxLength:64] == 7);
    check([gateBytes(buf, 7) isEqualToString:@" stream"]);
    check([input read:buf maxLength:64] == 0);
    check([input streamStatus] == NSStreamStatusAtEnd);
    check(![input hasBytesAvailable]);
    [input close];
    check([input streamStatus] == NSStreamStatusClosed);
    check([input read:buf maxLength:1] == -1);

    // Memory output accumulates; the data-written key
    // answers the copy and cannot be set.
    NSOutputStream *memory = [NSOutputStream outputStreamToMemory];
    check([memory isKindOfClass:[NSOutputStream class]]);
    check([memory write:(const unsigned char *)"early"
        maxLength:5] == -1);
    [memory open];
    check([memory hasSpaceAvailable]);
    check([memory write:(const unsigned char *)"hello "
        maxLength:6] == 6);
    check([memory write:(const unsigned char *)"memory"
        maxLength:6] == 6);
    NSData *written = [memory
        propertyForKey:NSStreamDataWrittenToMemoryStreamKey];
    check([gateText(written) isEqualToString:@"hello memory"]);
    check(![memory setProperty:@"junk"
        forKey:NSStreamDataWrittenToMemoryStreamKey]);
    check([memory setProperty:@"NSStreamNetworkServiceTypeVoIP"
        forKey:NSStreamNetworkServiceType]);
    check([[memory propertyForKey:NSStreamNetworkServiceType]
        isEqualToString:@"NSStreamNetworkServiceTypeVoIP"]);
    [memory close];
    check([memory write:(const unsigned char *)"late"
        maxLength:4] == -1);
    written = [memory
        propertyForKey:NSStreamDataWrittenToMemoryStreamKey];
    check([gateText(written) isEqualToString:@"hello memory"]);

    [_stateLabel setText:gateLabel(@"Stream Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Buffer output: bytes land in the caller buffer,
    // short write at capacity, then no space.
    unsigned char backing[5] = {0};
    NSOutputStream *buffer = [[NSOutputStream alloc]
        initToBuffer:backing capacity:5];
    [buffer open];
    check([buffer write:(const unsigned char *)"hello!"
        maxLength:6] == 5);
    check([gateBytes(backing, 5) isEqualToString:@"hello"]);
    check(![buffer hasSpaceAvailable]);
    check([buffer write:(const unsigned char *)"x"
        maxLength:1] == 0);
    [buffer close];

    // File output truncates once at open, appends each
    // write; read back with offset and seek.
    NSOutputStream *fileOut = [NSOutputStream
        outputStreamToFileAtPath:@"/docs/stream.txt"
        append:NO];
    check(fileOut != nil);
    [fileOut open];
    check([fileOut write:(const unsigned char *)"first "
        maxLength:6] == 6);
    check([fileOut write:(const unsigned char *)"second"
        maxLength:6] == 6);
    [fileOut close];
    NSOutputStream *appendOut = [NSOutputStream
        outputStreamWithURL:
            [NSURL fileURLWithPath:@"/docs/stream.txt"]
        append:YES];
    [appendOut open];
    check([appendOut write:(const unsigned char *)"!"
        maxLength:1] == 1);
    check([[appendOut
        propertyForKey:NSStreamFileCurrentOffsetKey]
        longLongValue] == 13);
    [appendOut close];
    NSInputStream *fileIn = [NSInputStream
        inputStreamWithFileAtPath:@"/docs/stream.txt"];
    [fileIn open];
    unsigned char buf[64];
    check([fileIn read:buf maxLength:5] == 5);
    check([gateBytes(buf, 5) isEqualToString:@"first"]);
    check([[fileIn propertyForKey:NSStreamFileCurrentOffsetKey]
        longLongValue] == 5);
    check([fileIn setProperty:[NSNumber numberWithLongLong:0]
        forKey:NSStreamFileCurrentOffsetKey]);
    check([fileIn read:buf maxLength:64] == 13);
    check([gateBytes(buf, 13) isEqualToString:@"first second!"]);
    [fileIn close];

    // Bound pair: capacity bounds unread bytes, reads
    // free space, closing the writer ends the reader
    // after the drain.
    NSStream *boundIn = nil;
    NSStream *boundOut = nil;
    [NSStream getBoundStreamsWithBufferSize:4
        inputStream:&boundIn outputStream:&boundOut];
    check(boundIn != nil && boundOut != nil);
    check([boundIn isKindOfClass:[NSInputStream class]]);
    check([boundOut isKindOfClass:[NSOutputStream class]]);
    [boundIn open];
    [boundOut open];
    check([(NSOutputStream *)boundOut
        write:(const unsigned char *)"abcdef"
        maxLength:6] == 4);
    check(![(NSOutputStream *)boundOut hasSpaceAvailable]);
    check([(NSInputStream *)boundIn hasBytesAvailable]);
    check([(NSInputStream *)boundIn read:buf maxLength:2] == 2);
    check([gateBytes(buf, 2) isEqualToString:@"ab"]);
    check([(NSOutputStream *)boundOut
        write:(const unsigned char *)"ef" maxLength:2] == 2);
    [boundOut close];
    check([(NSInputStream *)boundIn read:buf maxLength:64] == 4);
    check([gateBytes(buf, 4) isEqualToString:@"cdef"]);
    check([(NSInputStream *)boundIn read:buf maxLength:64] == 0);
    check([boundIn streamStatus] == NSStreamStatusAtEnd);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Scheduled delegate receives open completed, bytes
    // available and end encountered.
    _events = 0;
    NSInputStream *watched = [NSInputStream
        inputStreamWithData:gateData(@"xy")];
    [watched setDelegate:self];
    check([watched delegate] == self);
    [watched scheduleInRunLoop:[NSRunLoop currentRunLoop]
        forMode:@"kCFRunLoopDefaultMode"];
    [watched open];
    check((_events & NSStreamEventOpenCompleted) != 0);
    check((_events & NSStreamEventHasBytesAvailable) != 0);
    unsigned char buf[8];
    check([watched read:buf maxLength:8] == 2);
    check([watched read:buf maxLength:8] == 0);
    check((_events & NSStreamEventEndEncountered) != 0);
    [watched removeFromRunLoop:[NSRunLoop currentRunLoop]
        forMode:@"kCFRunLoopDefaultMode"];
    [watched close];

    // Missing input file: creation succeeds, open
    // errors with NSCocoaErrorDomain 260.
    NSInputStream *missing = [NSInputStream
        inputStreamWithFileAtPath:@"/docs/absent-stream.txt"];
    check(missing != nil);
    [missing open];
    check([missing streamStatus] == NSStreamStatusError);
    check([[[missing streamError] domain]
        isEqualToString:@"NSCocoaErrorDomain"]);
    check([[missing streamError] code] == 260);
    check([missing read:buf maxLength:1] == -1);

    // Non-file URL answers nil; plain init keeps the
    // allocated direction.
    check([NSInputStream inputStreamWithURL:
        [NSURL URLWithString:@"https://example.com/f.txt"]]
        == nil);
    NSInputStream *plainIn = [[NSInputStream alloc] init];
    [plainIn open];
    check([plainIn read:buf maxLength:1] == 0);
    check([plainIn streamStatus] == NSStreamStatusAtEnd);
    NSOutputStream *plainOut = [[NSOutputStream alloc] init];
    [plainOut open];
    check([plainOut write:(const unsigned char *)"m"
        maxLength:1] == 1);
    NSData *written = [plainOut
        propertyForKey:NSStreamDataWrittenToMemoryStreamKey];
    check([gateText(written) isEqualToString:@"m"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateStreamAppDelegate : NSObject {
    UIWindow *_window;
    GateStreamViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateStreamAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateStreamViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateStreamAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
