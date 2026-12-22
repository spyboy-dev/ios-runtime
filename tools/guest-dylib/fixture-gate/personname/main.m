// App-gate fixture: PersonName. The
// NSPersonNameComponentsFormatter shape contacts and
// share sheets use: default/medium given family, short
// nickname plus family initial, long with prefix,
// quoted nickname and suffix, abbreviated initials,
// family-first locales (ja no separator, ko space),
// phonetic representation, the localizedString class
// one-shot with the phonetic option, annotated string
// text, parsing prefix/nickname/middle/suffix back
// out, stringForObjectValue: components-only, nil
// answers, distinct independent copies. Host checks
// exact labels plus swatch pixels (red ready, green
// styles, blue edges). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSLocale (GatePersonName)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSAttributedString : NSObject
- (NSString *)string;
@end

enum {
    GateStyleDefault = 0,
    GateStyleShort = 1,
    GateStyleMedium = 2,
    GateStyleLong = 3,
    GateStyleAbbreviated = 4,
    GateOptionPhonetic = 2,
};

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

@interface GatePersonNameViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSPersonNameComponentsFormatter *_formatter;
    NSPersonNameComponents *_person;
}
- (void)stylesTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePersonNameViewController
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
    [title setText:@"PersonName"];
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

    [self buttonWithTitle:@"Styles" x:60
        action:@selector(stylesTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _person = [[NSPersonNameComponents alloc] init];
    [_person setNamePrefix:@"Dr."];
    [_person setGivenName:@"John"];
    [_person setMiddleName:@"Quincy"];
    [_person setFamilyName:@"Public"];
    [_person setNameSuffix:@"Jr."];
    [_person setNickname:@"Johnny"];

    _formatter = [[NSPersonNameComponentsFormatter alloc] init];
    // Defaults: style 0, not phonetic, en_US locale.
    check([_formatter style] == GateStyleDefault);
    check([_formatter isPhonetic] == NO);
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"en_US"]);
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"John Public"]);

    [_stateLabel setText:gateLabel(@"Person Ready")];
}

- (void)stylesTapped:(UIButton *)sender {
    // Every style over the same components.
    [_formatter setStyle:GateStyleMedium];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"John Public"]);
    [_formatter setStyle:GateStyleShort];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"Johnny P."]);
    [_formatter setStyle:GateStyleLong];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"Dr. John \"Johnny\" Quincy Public Jr."]);
    [_formatter setStyle:GateStyleAbbreviated];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"JQP"]);

    // Family-first locales reverse medium order; ja
    // joins with no separator, ko with a space.
    [_formatter setStyle:GateStyleMedium];
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"ja_JP"]];
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"ja_JP"]);
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"PublicJohn"]);
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"ko_KR"]];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"Public John"]);
    [_formatter setLocale:nil];
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"John Public"]);

    // Phonetic formatting reads the phonetic
    // representation; the class one-shot agrees, with
    // the phonetic option bit doing the same.
    NSPersonNameComponents *phonetic =
        [[NSPersonNameComponents alloc] init];
    [phonetic setGivenName:@"Jon"];
    [phonetic setFamilyName:@"Publik"];
    [_person setPhoneticRepresentation:phonetic];
    [_formatter setPhonetic:YES];
    check([_formatter isPhonetic] == YES);
    check([[_formatter stringFromPersonNameComponents:_person]
        isEqualToString:@"Jon Publik"]);
    [_formatter setPhonetic:NO];
    check([[NSPersonNameComponentsFormatter
        localizedStringFromPersonNameComponents:_person
        style:GateStyleShort options:0]
        isEqualToString:@"Johnny P."]);
    check([[NSPersonNameComponentsFormatter
        localizedStringFromPersonNameComponents:_person
        style:GateStyleMedium options:GateOptionPhonetic]
        isEqualToString:@"Jon Publik"]);

    // Annotated string carries the formatted text.
    NSAttributedString *annotated = [_formatter
        annotatedStringFromPersonNameComponents:_person];
    check([[annotated string] isEqualToString:@"John Public"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Styles Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Parsing splits prefix, quoted nickname, middle,
    // family and suffix back out.
    NSPersonNameComponents *parsed = [_formatter
        personNameComponentsFromString:
            @"Dr. John \"Johnny\" Quincy Public Jr."];
    check([[parsed namePrefix] isEqualToString:@"Dr."]);
    check([[parsed givenName] isEqualToString:@"John"]);
    check([[parsed nickname] isEqualToString:@"Johnny"]);
    check([[parsed middleName] isEqualToString:@"Quincy"]);
    check([[parsed familyName] isEqualToString:@"Public"]);
    check([[parsed nameSuffix] isEqualToString:@"Jr."]);
    NSPersonNameComponents *single = [_formatter
        personNameComponentsFromString:@"Madonna"];
    check([[single givenName] isEqualToString:@"Madonna"]);
    check([single familyName] == nil);
    check([_formatter personNameComponentsFromString:nil] == nil);
    check([_formatter personNameComponentsFromString:@"   "] == nil);

    // stringForObjectValue: takes components only; nil
    // and other classes answer nil.
    check([[_formatter stringForObjectValue:_person]
        isEqualToString:@"John Public"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"John"] == nil);
    check([_formatter stringFromPersonNameComponents:nil] == nil);
    check([_formatter
        annotatedStringFromPersonNameComponents:nil] == nil);
    check([NSPersonNameComponentsFormatter
        localizedStringFromPersonNameComponents:nil
        style:GateStyleMedium options:0] == nil);

    // Copies are distinct and edits do not leak back.
    [_formatter setStyle:GateStyleLong];
    NSPersonNameComponentsFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([copy style] == GateStyleLong);
    [copy setStyle:GateStyleShort];
    check([_formatter style] == GateStyleLong);
    NSPersonNameComponents *personCopy = [_person copy];
    check(personCopy != _person);
    [personCopy setGivenName:@"Jane"];
    check([[_person givenName] isEqualToString:@"John"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePersonNameAppDelegate : NSObject {
    UIWindow *_window;
    GatePersonNameViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePersonNameAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePersonNameViewController alloc] init];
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
                [GatePersonNameAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
