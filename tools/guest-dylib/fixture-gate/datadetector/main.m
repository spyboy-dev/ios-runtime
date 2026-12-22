// App-gate fixture: NSDataDetector edges. Link and
// phone matches with exact ranges and payloads, date
// address and transit results, unsupported type masks
// failing nil with an error, unsupported bits masked,
// email/www links, anchored and range-restricted
// matching, template replacement. Labels plus swatch
// pixels (red ready, green run, blue edges). Fixed
// values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
- (NSString *)absoluteString;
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

static NSRange gateFull(NSString *text) {
    return NSMakeRange(0, [text length]);
}

@interface GateDataDetectorViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSInteger _enumerated;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDataDetectorViewController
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
    [title setText:@"NSDataDetector"];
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

    NSError *error = nil;
    NSDataDetector *detector = [NSDataDetector
        dataDetectorWithTypes:
            NSTextCheckingTypeLink | NSTextCheckingTypePhoneNumber
        error:&error];
    check(detector != nil);
    check(error == nil);
    check([detector isKindOfClass:[NSDataDetector class]]);
    check([detector isKindOfClass:[NSRegularExpression class]]);
    check([detector isKindOfClass:[NSObject class]]);
    check([detector checkingTypes] ==
        (NSTextCheckingTypeLink | NSTextCheckingTypePhoneNumber));
    check([detector numberOfCaptureGroups] == 0);

    NSString *text =
        @"Call 415-555-0132 or visit https://example.com/path.";
    NSArray *found = [detector matchesInString:text
        options:0 range:gateFull(text)];
    check([found count] == 2);
    NSTextCheckingResult *phone = [found objectAtIndex:0];
    check([phone resultType] == NSTextCheckingTypePhoneNumber);
    check([phone range].location == 5);
    check([phone range].length == 12);
    check([[phone phoneNumber] isEqualToString:@"415-555-0132"]);
    check([phone numberOfRanges] == 1);
    NSTextCheckingResult *link = [found objectAtIndex:1];
    check([link resultType] == NSTextCheckingTypeLink);
    check([link range].location == 27);
    check([link range].length == 24);
    check([[[link URL] absoluteString]
        isEqualToString:@"https://example.com/path"]);
    check([detector numberOfMatchesInString:text
        options:0 range:gateFull(text)] == 2);
    check([[detector firstMatchInString:text
        options:0 range:gateFull(text)] resultType] ==
        NSTextCheckingTypePhoneNumber);
    NSRange first = [detector rangeOfFirstMatchInString:text
        options:0 range:gateFull(text)];
    check(first.location == 5 && first.length == 12);

    [_stateLabel setText:gateLabel(@"Detector Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSError *error = nil;
    NSDataDetector *detector = [[NSDataDetector alloc]
        initWithTypes:NSTextCheckingTypeDate |
            NSTextCheckingTypeAddress |
            NSTextCheckingTypeTransitInformation
        error:&error];
    check(detector != nil && error == nil);
    NSString *text = @"Meet December 31, 2026 at 1 Infinite Loop, "
        @"Cupertino, CA 95014 then UA 123";
    NSArray *found = [detector matchesInString:text
        options:0 range:gateFull(text)];
    check([found count] == 3);
    NSTextCheckingResult *date = [found objectAtIndex:0];
    check([date resultType] == NSTextCheckingTypeDate);
    check([date range].location == 5 && [date range].length == 17);
    check([[date date] timeIntervalSince1970] == 1798675200.0);
    NSTextCheckingResult *address = [found objectAtIndex:1];
    check([address resultType] == NSTextCheckingTypeAddress);
    NSDictionary *parts = [address addressComponents];
    check([[parts objectForKey:@"Street"]
        isEqualToString:@"1 Infinite Loop"]);
    check([[parts objectForKey:@"City"]
        isEqualToString:@"Cupertino"]);
    check([[parts objectForKey:@"State"] isEqualToString:@"CA"]);
    check([[parts objectForKey:@"ZIP"] isEqualToString:@"95014"]);
    NSTextCheckingResult *transit = [found objectAtIndex:2];
    check([transit resultType] ==
        NSTextCheckingTypeTransitInformation);
    check([[[transit components] objectForKey:@"Airline"]
        isEqualToString:@"UA"]);
    check([[[transit components] objectForKey:@"Flight"]
        isEqualToString:@"123"]);

    _enumerated = 0;
    [detector enumerateMatchesInString:text options:0
        range:gateFull(text)
        usingBlock:^(NSTextCheckingResult *result,
                     NSUInteger flags, BOOL *stop) {
            if (result != nil) _enumerated++;
        }];
    check(_enumerated == 3);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // No supported bit: nil plus an error. Unsupported
    // bits beside a supported one are masked out.
    NSError *error = nil;
    check([NSDataDetector dataDetectorWithTypes:0
        error:&error] == nil);
    check(error != nil);
    error = nil;
    check([NSDataDetector
        dataDetectorWithTypes:NSTextCheckingTypeSpelling
        error:&error] == nil);
    check(error != nil);
    error = nil;
    NSDataDetector *masked = [NSDataDetector
        dataDetectorWithTypes:
            NSTextCheckingTypeLink | NSTextCheckingTypeSpelling
        error:&error];
    check(masked != nil && error == nil);
    check([masked checkingTypes] == NSTextCheckingTypeLink);
    NSDataDetector *all = [NSDataDetector
        dataDetectorWithTypes:NSTextCheckingAllSystemTypes
        error:&error];
    check([all checkingTypes] == (NSTextCheckingTypeDate |
        NSTextCheckingTypeAddress | NSTextCheckingTypeLink |
        NSTextCheckingTypePhoneNumber |
        NSTextCheckingTypeTransitInformation));

    // Email and www. links, template replacement.
    NSString *text = @"mail bob@example.com or www.example.com";
    NSArray *found = [masked matchesInString:text
        options:0 range:gateFull(text)];
    check([found count] == 2);
    check([[[[found objectAtIndex:0] URL] absoluteString]
        isEqualToString:@"mailto:bob@example.com"]);
    check([[[[found objectAtIndex:1] URL] absoluteString]
        isEqualToString:@"http://www.example.com"]);
    check([[masked stringByReplacingMatchesInString:text
        options:0 range:gateFull(text) withTemplate:@"[$0]"]
        isEqualToString:
            @"mail [bob@example.com] or [www.example.com]"]);

    // Range restriction and the anchored option.
    NSString *two =
        @"https://a.example.com https://b.example.com";
    check([masked numberOfMatchesInString:two options:0
        range:NSMakeRange(22, 21)] == 1);
    check([masked numberOfMatchesInString:two options:4
        range:NSMakeRange(1, 42)] == 0);
    check([masked firstMatchInString:@"nothing here" options:0
        range:NSMakeRange(0, 12)] == nil);

    // Plain init detects nothing; re-init replaces types.
    NSDataDetector *plain = [[NSDataDetector alloc] init];
    check([plain checkingTypes] == 0);
    check([plain numberOfMatchesInString:two options:0
        range:gateFull(two)] == 0);
    plain = [plain initWithTypes:NSTextCheckingTypePhoneNumber
        error:&error];
    check([plain checkingTypes] == NSTextCheckingTypePhoneNumber);
    check([plain initWithTypes:0] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDataDetectorAppDelegate : NSObject {
    UIWindow *_window;
    GateDataDetectorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDataDetectorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDataDetectorViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateDataDetectorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
