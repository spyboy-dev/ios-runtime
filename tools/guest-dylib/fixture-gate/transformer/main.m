// App-gate fixture: NSValueTransformer. The shape apps
// use: builtin transformers by name (negate boolean,
// is-nil, is-not-nil, keyed/secure unarchive), a custom
// subclass registered under its own name and shadowing
// a builtin name, removal resurfacing the builtin.
// Host checks exact labels plus swatch pixels (red
// ready, green run, blue edges). Every value is fixed.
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

// A custom transformer subclass, the shape real apps
// register: uppercase forward, lowercase reverse.
@interface GateUpperTransformer : NSValueTransformer
@end

@implementation GateUpperTransformer
+ (BOOL)allowsReverseTransformation {
    return YES;
}
+ (Class)transformedValueClass {
    return [NSString class];
}
- (id)transformedValue:(id)value {
    if (value == nil) return nil;
    return [(NSString *)value uppercaseString];
}
- (id)reverseTransformedValue:(id)value {
    if (value == nil) return nil;
    return [(NSString *)value lowercaseString];
}
@end

@interface GateTransformerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateTransformerViewController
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
    [title setText:@"NSValueTransformer"];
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

    // The registry starts with the six builtin names.
    NSArray *names = [NSValueTransformer valueTransformerNames];
    check([names count] == 6);
    check([names containsObject:@"NSNegateBooleanTransformer"]);
    check([names containsObject:@"NSIsNilTransformer"]);
    check([names containsObject:@"NSIsNotNilTransformer"]);
    check([names containsObject:@"NSUnarchiveFromDataTransformer"]);
    check([names containsObject:
        @"NSKeyedUnarchiveFromDataTransformer"]);
    check([names containsObject:
        @"NSSecureUnarchiveFromDataTransformer"]);

    // Unknown and nil names answer nil; the base class
    // allows no reverse and transforms to NSObject.
    check([NSValueTransformer
        valueTransformerForName:@"GateNoSuchTransformer"] == nil);
    check([NSValueTransformer valueTransformerForName:nil] == nil);
    check([NSValueTransformer allowsReverseTransformation] == NO);
    check([NSStringFromClass(
        [NSValueTransformer transformedValueClass])
        isEqualToString:@"NSObject"]);

    // One shared instance per builtin name.
    NSValueTransformer *negate = [NSValueTransformer
        valueTransformerForName:@"NSNegateBooleanTransformer"];
    check(negate != nil);
    check([NSValueTransformer
        valueTransformerForName:@"NSNegateBooleanTransformer"]
        == negate);
    check([negate isKindOfClass:[NSValueTransformer class]]);
    check([[negate description] length] > 0);

    [_stateLabel setText:gateLabel(@"Transformer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Negate reads boolValue both ways; nil is NO, so
    // nil negates to YES; strings parse like NSString.
    NSValueTransformer *negate = [NSValueTransformer
        valueTransformerForName:@"NSNegateBooleanTransformer"];
    check([[negate transformedValue:
        [NSNumber numberWithBool:YES]] boolValue] == NO);
    check([[negate transformedValue:
        [NSNumber numberWithBool:NO]] boolValue] == YES);
    check([[negate transformedValue:
        [NSNumber numberWithInt:2]] boolValue] == NO);
    check([[negate transformedValue:nil] boolValue] == YES);
    check([[negate reverseTransformedValue:
        [NSNumber numberWithBool:NO]] boolValue] == YES);
    check([[negate transformedValue:@"true"] boolValue] == NO);
    check([[negate transformedValue:@"0"] boolValue] == YES);

    // Is-nil distinguishes nil from NSNull and values.
    NSValueTransformer *isNil = [NSValueTransformer
        valueTransformerForName:@"NSIsNilTransformer"];
    NSValueTransformer *isNotNil = [NSValueTransformer
        valueTransformerForName:@"NSIsNotNilTransformer"];
    check(isNil != isNotNil);
    check([[isNil transformedValue:nil] boolValue] == YES);
    check([[isNil transformedValue:[NSNull null]] boolValue] == NO);
    check([[isNil transformedValue:@""] boolValue] == NO);
    check([[isNotNil transformedValue:nil] boolValue] == NO);
    check([[isNotNil transformedValue:[NSNull null]] boolValue]
        == YES);

    // The unarchive family round-trips through data;
    // nil stays nil and corrupt data reads nil.
    NSValueTransformer *keyed = [NSValueTransformer
        valueTransformerForName:
            @"NSKeyedUnarchiveFromDataTransformer"];
    NSData *data = [keyed reverseTransformedValue:@"gate-word"];
    check(data != nil);
    check([data length] > 0);
    check([[keyed transformedValue:data]
        isEqualToString:@"gate-word"]);
    check([keyed transformedValue:nil] == nil);
    check([keyed reverseTransformedValue:nil] == nil);
    unsigned char corrupt[3] = {1, 2, 3};
    check([keyed transformedValue:
        [NSData dataWithBytes:corrupt length:3]] == nil);
    NSValueTransformer *secure = [NSValueTransformer
        valueTransformerForName:
            @"NSSecureUnarchiveFromDataTransformer"];
    NSData *secureData = [secure
        reverseTransformedValue:[NSNumber numberWithInt:42]];
    check([[secure transformedValue:secureData] intValue] == 42);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A custom subclass registers under its own name:
    // lookup answers the exact instance, names grow
    // once, its own transform runs both ways.
    GateUpperTransformer *upper =
        [[GateUpperTransformer alloc] init];
    check(upper != nil);
    check([GateUpperTransformer allowsReverseTransformation]
        == YES);
    check([NSStringFromClass(
        [GateUpperTransformer transformedValueClass])
        isEqualToString:@"NSString"]);
    [NSValueTransformer setValueTransformer:upper
        forName:@"GateUpperTransformer"];
    check([NSValueTransformer
        valueTransformerForName:@"GateUpperTransformer"] == upper);
    check([[NSValueTransformer valueTransformerNames] count] == 7);
    check([[upper transformedValue:@"gate"] isEqualToString:@"GATE"]);
    check([[upper reverseTransformedValue:@"GATE"]
        isEqualToString:@"gate"]);
    check([upper transformedValue:nil] == nil);

    // Registering under a builtin name shadows it;
    // removing the registration resurfaces the builtin.
    [NSValueTransformer setValueTransformer:upper
        forName:@"NSNegateBooleanTransformer"];
    check([NSValueTransformer
        valueTransformerForName:@"NSNegateBooleanTransformer"]
        == upper);
    check([[NSValueTransformer valueTransformerNames] count] == 7);
    [NSValueTransformer setValueTransformer:nil
        forName:@"NSNegateBooleanTransformer"];
    NSValueTransformer *negate = [NSValueTransformer
        valueTransformerForName:@"NSNegateBooleanTransformer"];
    check(negate != nil);
    check(negate != upper);
    check([[negate transformedValue:
        [NSNumber numberWithBool:YES]] boolValue] == NO);

    // Removing the custom name drops it from lookup
    // and names, back to the six builtins.
    [NSValueTransformer setValueTransformer:nil
        forName:@"GateUpperTransformer"];
    check([NSValueTransformer
        valueTransformerForName:@"GateUpperTransformer"] == nil);
    check([[NSValueTransformer valueTransformerNames] count] == 6);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateTransformerAppDelegate : NSObject {
    UIWindow *_window;
    GateTransformerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTransformerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTransformerViewController alloc] init];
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
                [GateTransformerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
