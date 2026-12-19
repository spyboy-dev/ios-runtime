// App-gate fixture: Defaults. The NSUserDefaults shape
// nearly every real utility app uses for settings:
// registerDefaults fallbacks, typed getters/setters
// (string/integer/bool/double/float/array/stringArray/
// dictionary/data), missing-key zero values, suite
// isolation, dictionaryRepresentation, removeObjectForKey
// falling back to the registered value, setObject:nil
// removal, and synchronize. Save writes every type and
// reads it back, Bump increments the stored counter,
// Clear removes the keys so registered values resurface.
// The fixture is relaunch-aware: a persisted launch
// counter distinguishes a fresh sandbox (full checks,
// registered fallbacks visible) from a relaunch, where
// the host must hand back the saved name/count/flag/
// ratio/tags from the sandbox preferences file. Host
// side checks the exact label plus swatch pixels (red
// fresh, green after Save, blue after Clear, green on
// relaunch with persisted values).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSUserDefaults : NSObject
+ (NSUserDefaults *)standardUserDefaults;
- (id)initWithSuiteName:(NSString *)suiteName;
- (id)objectForKey:(NSString *)key;
- (void)setObject:(id)object forKey:(NSString *)key;
- (void)removeObjectForKey:(NSString *)key;
- (NSString *)stringForKey:(NSString *)key;
- (NSArray *)arrayForKey:(NSString *)key;
- (NSDictionary *)dictionaryForKey:(NSString *)key;
- (NSData *)dataForKey:(NSString *)key;
- (NSArray *)stringArrayForKey:(NSString *)key;
- (NSInteger)integerForKey:(NSString *)key;
- (double)doubleForKey:(NSString *)key;
- (float)floatForKey:(NSString *)key;
- (BOOL)boolForKey:(NSString *)key;
- (void)setInteger:(NSInteger)value forKey:(NSString *)key;
- (void)setDouble:(double)value forKey:(NSString *)key;
- (void)setFloat:(float)value forKey:(NSString *)key;
- (void)setBool:(BOOL)value forKey:(NSString *)key;
- (void)registerDefaults:(NSDictionary *)dictionary;
- (BOOL)synchronize;
- (NSDictionary *)dictionaryRepresentation;
- (NSArray *)persistentDomainNames;
- (NSArray *)volatileDomainNames;
- (BOOL)objectIsForcedForKey:(NSString *)key;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateDefaultsViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_saveButton;
    UIButton *_bumpButton;
    UIButton *_clearButton;
    NSInteger _launches;
}
- (void)saveTapped:(UIButton *)sender;
- (void)bumpTapped:(UIButton *)sender;
- (void)clearTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateDefaultsViewController
- (void)updateLabel {
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    NSString *name = [defaults stringForKey:@"gate-name"];
    NSArray *tags = [defaults arrayForKey:@"gate-tags"];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Name:%@ Count:%ld Flag:%d Ratio:%.1f Tags:%lu L:%ld F:%ld@%ld",
        name ? name : @"(nil)",
        (long)[defaults integerForKey:@"gate-count"],
        [defaults boolForKey:@"gate-flag"] ? 1 : 0,
        [defaults doubleForKey:@"gate-ratio"],
        (unsigned long)(tags ? [tags count] : 0),
        (long)_launches,
        (long)g_failures, (long)g_first_fail]];
}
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Defaults"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    check(defaults != nil);
    check(defaults == [NSUserDefaults standardUserDefaults]);

    // Registered fallbacks: visible until a real value is
    // stored, and again after removal.
    [defaults registerDefaults:[NSDictionary dictionaryWithObjectsAndKeys:
        @"Reg", @"gate-name",
        [NSNumber numberWithInteger:7], @"gate-count",
        [NSNumber numberWithBool:YES], @"gate-flag",
        nil]];

    _launches = [defaults integerForKey:@"gate-launches"] + 1;
    [defaults setInteger:_launches forKey:@"gate-launches"];

    if (_launches == 1) {
        // Fresh sandbox: registered values show through,
        // untouched keys read as zero/nil.
        check([[defaults stringForKey:@"gate-name"] isEqualToString:@"Reg"]);
        check([defaults integerForKey:@"gate-count"] == 7);
        check([defaults boolForKey:@"gate-flag"] == YES);
        check([defaults objectForKey:@"gate-missing"] == nil);
        check([defaults stringForKey:@"gate-missing"] == nil);
        check([defaults arrayForKey:@"gate-missing"] == nil);
        check([defaults integerForKey:@"gate-missing"] == 0);
        check([defaults doubleForKey:@"gate-missing"] == 0.0);
        check([defaults floatForKey:@"gate-missing"] == 0.0f);
        check([defaults boolForKey:@"gate-missing"] == NO);
        check([defaults objectIsForcedForKey:@"gate-name"] == NO);

        // Suite isolation: a named suite stores separately
        // and never leaks into the standard defaults.
        NSUserDefaults *suite =
            [[NSUserDefaults alloc] initWithSuiteName:@"gate.suite"];
        check(suite != nil && suite != defaults);
        [suite setObject:@"SuiteOnly" forKey:@"gate-name"];
        check([[suite stringForKey:@"gate-name"] isEqualToString:@"SuiteOnly"]);
        check([[defaults stringForKey:@"gate-name"] isEqualToString:@"Reg"]);
        [suite setInteger:5 forKey:@"gate-suite-count"];
        check([suite integerForKey:@"gate-suite-count"] == 5);
        check([defaults integerForKey:@"gate-suite-count"] == 0);
        NSArray *domains = [defaults persistentDomainNames];
        check(domains != nil);
        BOOL sawSuite = NO;
        for (NSUInteger i = 0; i < [domains count]; i++) {
            if ([[domains objectAtIndex:i] isEqualToString:@"gate.suite"]) {
                sawSuite = YES;
            }
        }
        check(sawSuite);
        NSArray *volatileNames = [defaults volatileDomainNames];
        check([volatileNames count] == 2);
        check([[volatileNames objectAtIndex:0]
            isEqualToString:@"NSRegistrationDomain"]);
    } else {
        // Relaunch: Save+Bump values persisted in the
        // sandbox preferences file come back typed.
        check(_launches == 2);
        check([[defaults stringForKey:@"gate-name"] isEqualToString:@"Ada"]);
        check([defaults integerForKey:@"gate-count"] == 42);
        check([defaults boolForKey:@"gate-flag"] == NO);
        check([defaults doubleForKey:@"gate-ratio"] == 2.5);
        NSArray *tags = [defaults stringArrayForKey:@"gate-tags"];
        check([tags count] == 2);
        check([[tags objectAtIndex:0] isEqualToString:@"red"]);
        check([[tags objectAtIndex:1] isEqualToString:@"blue"]);
        [_swatch setBackgroundColor:[UIColor greenColor]];
    }

    _saveButton = [self buttonWithTitle:@"Save" x:65
                                 action:@selector(saveTapped:) inView:view];
    _bumpButton = [self buttonWithTitle:@"Bump" x:155
                                 action:@selector(bumpTapped:) inView:view];
    _clearButton = [self buttonWithTitle:@"Clear" x:245
                                  action:@selector(clearTapped:) inView:view];
    [self updateLabel];
}
- (void)saveTapped:(UIButton *)sender {
    check(sender == _saveButton);
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    [defaults setObject:@"Ada" forKey:@"gate-name"];
    [defaults setInteger:41 forKey:@"gate-count"];
    [defaults setBool:NO forKey:@"gate-flag"];
    [defaults setDouble:2.5 forKey:@"gate-ratio"];
    [defaults setFloat:1.5f forKey:@"gate-scale"];
    [defaults setObject:[NSArray arrayWithObjects:@"red", @"blue", nil]
                 forKey:@"gate-tags"];
    [defaults setObject:[NSDictionary dictionaryWithObject:
                             [NSNumber numberWithInteger:3] forKey:@"depth"]
                 forKey:@"gate-meta"];
    [defaults setObject:[NSNumber numberWithInteger:99] forKey:@"gate-num"];
    const char bytes[4] = {1, 2, 3, 4};
    [defaults setObject:[NSData dataWithBytes:bytes length:4]
                 forKey:@"gate-blob"];
    check([defaults synchronize] == YES);

    // Typed read-back of everything just written.
    check([[defaults stringForKey:@"gate-name"] isEqualToString:@"Ada"]);
    check([[defaults objectForKey:@"gate-name"] isEqualToString:@"Ada"]);
    check([defaults integerForKey:@"gate-count"] == 41);
    check([[defaults stringForKey:@"gate-count"] isEqualToString:@"41"]);
    check([defaults boolForKey:@"gate-flag"] == NO);
    check([defaults doubleForKey:@"gate-ratio"] == 2.5);
    check([defaults floatForKey:@"gate-scale"] == 1.5f);
    check([defaults doubleForKey:@"gate-scale"] == 1.5);
    NSArray *tags = [defaults arrayForKey:@"gate-tags"];
    check([tags count] == 2);
    check([[tags objectAtIndex:0] isEqualToString:@"red"]);
    check([[tags objectAtIndex:1] isEqualToString:@"blue"]);
    NSArray *stringTags = [defaults stringArrayForKey:@"gate-tags"];
    check([stringTags count] == 2);
    check([[stringTags objectAtIndex:1] isEqualToString:@"blue"]);
    NSDictionary *meta = [defaults dictionaryForKey:@"gate-meta"];
    check(meta != nil);
    check([[meta objectForKey:@"depth"] integerValue] == 3);
    check([[defaults objectForKey:@"gate-num"] integerValue] == 99);
    check([defaults integerForKey:@"gate-num"] == 99);
    NSData *blob = [defaults dataForKey:@"gate-blob"];
    check(blob != nil);
    check([blob length] == 4);
    // Wrong-type getters answer nil, not a crash.
    check([defaults arrayForKey:@"gate-name"] == nil);
    check([defaults dictionaryForKey:@"gate-tags"] == nil);
    check([defaults dataForKey:@"gate-name"] == nil);
    check([defaults stringArrayForKey:@"gate-meta"] == nil);

    NSDictionary *all = [defaults dictionaryRepresentation];
    check([[all objectForKey:@"gate-name"] isEqualToString:@"Ada"]);
    check([[all objectForKey:@"gate-count"] integerValue] == 41);
    check([all objectForKey:@"gate-tags"] != nil);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [self updateLabel];
}
- (void)bumpTapped:(UIButton *)sender {
    check(sender == _bumpButton);
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    [defaults setInteger:[defaults integerForKey:@"gate-count"] + 1
                  forKey:@"gate-count"];
    check([defaults synchronize] == YES);
    [self updateLabel];
}
- (void)clearTapped:(UIButton *)sender {
    check(sender == _clearButton);
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    [defaults removeObjectForKey:@"gate-name"];
    [defaults removeObjectForKey:@"gate-count"];
    [defaults removeObjectForKey:@"gate-flag"];
    [defaults removeObjectForKey:@"gate-tags"];
    // setObject:nil removes too.
    [defaults setObject:nil forKey:@"gate-ratio"];
    check([defaults synchronize] == YES);
    // Registered fallbacks resurface after removal.
    check([[defaults stringForKey:@"gate-name"] isEqualToString:@"Reg"]);
    check([defaults integerForKey:@"gate-count"] == 7);
    check([defaults boolForKey:@"gate-flag"] == YES);
    check([defaults arrayForKey:@"gate-tags"] == nil);
    check([defaults doubleForKey:@"gate-ratio"] == 0.0);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [self updateLabel];
}
@end

@interface GateDefaultsAppDelegate : NSObject {
    UIWindow *_window;
    GateDefaultsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDefaultsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDefaultsViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateDefaultsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
