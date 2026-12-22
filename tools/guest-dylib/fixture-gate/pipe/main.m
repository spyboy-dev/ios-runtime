// App-gate fixture: NSPipe and NSFileHandle edges.
// Bytes queue write-to-read in order, closing the
// writer drains then EOF, closing the reader fails
// writes, modern error spellings answer NO/nil.
// Labels plus swatch pixels (red ready, green run,
// blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);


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

static BOOL dataEquals(NSData *data, const char *text) {
    NSUInteger length = 0;
    while (text[length]) length++;
    if (data == nil || [data length] != length) return NO;
    const unsigned char *bytes = [data bytes];
    for (NSUInteger i = 0; i < length; i++) {
        if (bytes[i] != (unsigned char)text[i]) return NO;
    }
    return YES;
}

@interface GatePipeViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePipeViewController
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
    [title setText:@"NSPipe"];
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

    NSPipe *pipe = [NSPipe pipe];
    check(pipe != nil);
    check([pipe isKindOfClass:[NSObject class]]);
    NSFileHandle *read = [pipe fileHandleForReading];
    NSFileHandle *write = [pipe fileHandleForWriting];
    check(read != nil && write != nil && read != write);
    check([pipe fileHandleForReading] == read);
    check([pipe fileHandleForWriting] == write);
    check([read isKindOfClass:[NSObject class]]);
    check([read fileDescriptor] >= 0);
    check([write fileDescriptor] >= 0);
    check([read fileDescriptor] != [write fileDescriptor]);
    [write writeData:[@"hello" dataUsingEncoding:4]];
    check([write writeData:[@" world" dataUsingEncoding:4]
                     error:(NSError **)0] == YES);
    check(dataEquals([read readDataOfLength:5], "hello"));
    check(dataEquals([read availableData], " world"));
    check(dataEquals([read availableData], ""));

    check([[NSFileHandle fileHandleWithStandardInput]
        fileDescriptor] == 0);
    check([[NSFileHandle fileHandleWithStandardOutput]
        fileDescriptor] == 1);
    check([[NSFileHandle fileHandleWithStandardError]
        fileDescriptor] == 2);
    check(dataEquals([[NSFileHandle fileHandleWithNullDevice]
        readDataToEndOfFile], ""));

    [_stateLabel setText:gateLabel(@"Pipe Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSPipe *pipe = [NSPipe pipe];
    NSFileHandle *read = [pipe fileHandleForReading];
    NSFileHandle *write = [pipe fileHandleForWriting];
    [write writeData:[@"alpha" dataUsingEncoding:4]];
    check([write closeAndReturnError:(NSError **)0] == YES);
    check([write closeAndReturnError:(NSError **)0] == NO);
    check([write writeData:[@"x" dataUsingEncoding:4]
                     error:(NSError **)0] == NO);
    check(dataEquals(
        [read readDataToEndOfFileAndReturnError:(NSError **)0], "alpha"));
    check(dataEquals([read readDataToEndOfFile], ""));

    NSPipe *pipe2 = [NSPipe pipe];
    NSFileHandle *read2 = [pipe2 fileHandleForReading];
    NSFileHandle *write2 = [pipe2 fileHandleForWriting];
    [read2 closeFile];
    check([write2 writeData:[@"x" dataUsingEncoding:4]
                      error:(NSError **)0] == NO);
    check([read2 readDataUpToLength:1 error:(NSError **)0] == nil);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSPipe *pipe = [[NSPipe alloc] init];
    NSFileHandle *read = [pipe fileHandleForReading];
    NSFileHandle *write = [pipe fileHandleForWriting];
    check([read readDataUpToLength:1 error:(NSError **)0] != nil);
    check(dataEquals([read readDataUpToLength:1 error:(NSError **)0], ""));
    check([write readDataUpToLength:1 error:(NSError **)0] == nil);
    check([read writeData:[@"x" dataUsingEncoding:4]
                    error:(NSError **)0] == NO);
    check([write writeData:nil error:(NSError **)0] == NO);
    check([read seekToOffset:0 error:(NSError **)0] == NO);
    check([write truncateAtOffset:0 error:(NSError **)0] == NO);
    [write writeData:[@"beta" dataUsingEncoding:4]];
    check(dataEquals([read readDataOfLength:2], "be"));
    pipe = [pipe init];
    NSFileHandle *read2 = [pipe fileHandleForReading];
    NSFileHandle *write2 = [pipe fileHandleForWriting];
    check(read2 != read && write2 != write);
    [write2 writeData:[@"gamma" dataUsingEncoding:4]];
    check(dataEquals([read2 availableData], "gamma"));

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePipeAppDelegate : NSObject {
    UIWindow *_window;
    GatePipeViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePipeAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePipeViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GatePipeAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
