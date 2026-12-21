// App-gate fixture: Charset. The NSCharacterSet shape
// nearly every real app uses for validation, trimming and
// percent-encoding: predefined set membership, URL allowed
// sets (percent itself is never a member, path and query
// differ on ?), construction from string/range/init,
// order-insensitive equality and hash, inverted and
// superset relations, immutable copy identity, bitmap
// round-trip including a plane-1 member, mutable set
// algebra, and NSString trimming/splitting/percent-encoding
// driven by a set. Host checks exact labels plus swatch
// pixels (red ready, green mutate, blue encode). Every
// value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSString (GateCharset)
- (NSString *)stringByAddingPercentEncodingWithAllowedCharacters:
    (NSCharacterSet *)set;
- (NSString *)stringByTrimmingCharactersInSet:(NSCharacterSet *)set;
- (NSArray *)componentsSeparatedByCharactersInSet:(NSCharacterSet *)set;
- (NSRange)rangeOfCharacterFromSet:(NSCharacterSet *)set;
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

@interface GateCharsetViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)mutateTapped:(UIButton *)sender;
- (void)encodeTapped:(UIButton *)sender;
@end

@implementation GateCharsetViewController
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
    [title setText:@"Charset"];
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

    [self buttonWithTitle:@"Mutate" x:60
        action:@selector(mutateTapped:) inView:view];
    [self buttonWithTitle:@"Encode" x:220
        action:@selector(encodeTapped:) inView:view];

    // Predefined membership.
    NSCharacterSet *letters = [NSCharacterSet letterCharacterSet];
    check([letters characterIsMember:'a']);
    check([letters characterIsMember:'Z']);
    check(![letters characterIsMember:'5']);
    check(![letters characterIsMember:' ']);
    check([[NSCharacterSet lowercaseLetterCharacterSet]
        characterIsMember:'a']);
    check(![[NSCharacterSet lowercaseLetterCharacterSet]
        characterIsMember:'A']);
    check([[NSCharacterSet uppercaseLetterCharacterSet]
        characterIsMember:'A']);
    check([[NSCharacterSet decimalDigitCharacterSet]
        characterIsMember:'7']);
    check(![[NSCharacterSet decimalDigitCharacterSet]
        characterIsMember:'a']);
    check([[NSCharacterSet alphanumericCharacterSet]
        characterIsMember:'7']);
    check([[NSCharacterSet alphanumericCharacterSet]
        characterIsMember:0x0301]);
    check(![letters characterIsMember:0x0301]);
    check([[NSCharacterSet whitespaceCharacterSet]
        characterIsMember:' ']);
    check([[NSCharacterSet whitespaceCharacterSet]
        characterIsMember:'\t']);
    check(![[NSCharacterSet whitespaceCharacterSet]
        characterIsMember:'\n']);
    check([[NSCharacterSet whitespaceAndNewlineCharacterSet]
        characterIsMember:'\n']);
    check([[NSCharacterSet newlineCharacterSet]
        characterIsMember:'\n']);
    check(![[NSCharacterSet newlineCharacterSet]
        characterIsMember:' ']);
    check([[NSCharacterSet controlCharacterSet]
        characterIsMember:0x01]);
    check([[NSCharacterSet punctuationCharacterSet]
        characterIsMember:'!']);
    check([[NSCharacterSet symbolCharacterSet]
        characterIsMember:'$']);
    check([[NSCharacterSet capitalizedLetterCharacterSet]
        characterIsMember:0x01C5]);
    check([[NSCharacterSet nonBaseCharacterSet]
        characterIsMember:0x0301]);
    check([[NSCharacterSet illegalCharacterSet]
        characterIsMember:0xFFFE]);
    check([[NSCharacterSet decomposableCharacterSet]
        characterIsMember:0x00E9]);

    // URL allowed sets: percent is never a member, so it
    // percent-encodes to %25; path excludes ?, query and
    // fragment keep it, user excludes @, host keeps [].
    NSCharacterSet *query =
        [NSCharacterSet URLQueryAllowedCharacterSet];
    check([query characterIsMember:'?']);
    check([query characterIsMember:'&']);
    check([query characterIsMember:'=']);
    check([query characterIsMember:'/']);
    check(![query characterIsMember:'%']);
    check(![query characterIsMember:' ']);
    check(![query characterIsMember:'#']);
    NSCharacterSet *path =
        [NSCharacterSet URLPathAllowedCharacterSet];
    check([path characterIsMember:'/']);
    check(![path characterIsMember:'?']);
    check(![path characterIsMember:'%']);
    NSCharacterSet *host =
        [NSCharacterSet URLHostAllowedCharacterSet];
    check([host characterIsMember:'[']);
    check([host characterIsMember:']']);
    check(![host characterIsMember:'/']);
    check(![host characterIsMember:'%']);
    NSCharacterSet *user =
        [NSCharacterSet URLUserAllowedCharacterSet];
    check(![user characterIsMember:'@']);
    check(![user characterIsMember:'%']);
    check([[NSCharacterSet URLFragmentAllowedCharacterSet]
        characterIsMember:'?']);
    check([[NSCharacterSet URLPasswordAllowedCharacterSet]
        characterIsMember:':']);
    check(![[NSCharacterSet URLPasswordAllowedCharacterSet]
        characterIsMember:'@']);

    // Construction: string order does not matter for
    // equality or hash; range and init forms agree.
    NSCharacterSet *abc =
        [NSCharacterSet characterSetWithCharactersInString:@"abc"];
    NSCharacterSet *cba =
        [NSCharacterSet characterSetWithCharactersInString:@"cba"];
    check([abc isEqual:cba]);
    check([abc hash] == [cba hash]);
    check([abc characterIsMember:'b']);
    check(![abc characterIsMember:'d']);
    NSCharacterSet *range =
        [NSCharacterSet characterSetWithRange:NSMakeRange('a', 3)];
    check([range isEqual:abc]);
    NSCharacterSet *inited = [[NSCharacterSet alloc]
        initWithCharactersInString:@"abc"];
    check([inited isEqual:abc]);
    NSCharacterSet *rangeInited = [[NSCharacterSet alloc]
        initWithRange:NSMakeRange('a', 3)];
    check([rangeInited isEqual:abc]);
    check([NSCharacterSet
        characterSetWithContentsOfFile:@"/no/such/file.bitmap"] == nil);
    NSCharacterSet *missingInited = [[NSCharacterSet alloc]
        initWithContentsOfFile:@"/no/such/file.bitmap"];
    check(missingInited == nil);

    // Empty set, inverted relations, superset.
    NSCharacterSet *empty = [[NSCharacterSet alloc] init];
    check(![empty characterIsMember:'a']);
    check([abc isSupersetOfSet:empty]);
    check(![empty isSupersetOfSet:abc]);
    check([abc isSupersetOfSet:abc]);
    NSCharacterSet *notAbc = [abc invertedSet];
    check(![notAbc characterIsMember:'a']);
    check([notAbc characterIsMember:'d']);
    NSCharacterSet *all = [empty invertedSet];
    check([all longCharacterIsMember:0x10FFFF]);
    check(![all longCharacterIsMember:0x110000]);

    // Immutable copy is the set itself; mutableCopy is a
    // distinct equal set.
    check([abc copy] == abc);
    NSMutableCharacterSet *mutableCopy = [abc mutableCopy];
    check(mutableCopy != (NSMutableCharacterSet *)abc);
    check([mutableCopy isEqual:abc]);

    // Bitmap round-trip: BMP-only set is 8192 bytes; a
    // plane-1 member appends a plane byte plus its bitmap.
    NSData *bitmap = [abc bitmapRepresentation];
    check([bitmap length] == 8192);
    NSCharacterSet *restored = [NSCharacterSet
        characterSetWithBitmapRepresentation:bitmap];
    check([restored isEqual:abc]);
    NSCharacterSet *emoji = [NSCharacterSet
        characterSetWithRange:NSMakeRange(0x1F600, 1)];
    check([emoji longCharacterIsMember:0x1F600]);
    check(![emoji longCharacterIsMember:0x1F601]);
    check([emoji hasMemberInPlane:1]);
    check(![emoji hasMemberInPlane:0]);
    check(![emoji hasMemberInPlane:2]);
    NSData *emojiBitmap = [emoji bitmapRepresentation];
    check([emojiBitmap length] == 8192 + 1 + 8192);
    check(((const unsigned char *)[emojiBitmap bytes])[8192] == 1);
    NSCharacterSet *emojiRestored = [NSCharacterSet
        characterSetWithBitmapRepresentation:emojiBitmap];
    check([emojiRestored isEqual:emoji]);
    NSCharacterSet *bitmapInited = [[NSCharacterSet alloc]
        initWithBitmapRepresentation:bitmap];
    check([bitmapInited isEqual:abc]);

    [_stateLabel setText:gateLabel(@"Charset Ready")];
}

- (void)mutateTapped:(UIButton *)sender {
    // A mutable predefined set can be edited in place.
    NSMutableCharacterSet *set =
        (NSMutableCharacterSet *)[NSMutableCharacterSet
            characterSetWithCharactersInString:@"abc"];
    [set addCharactersInString:@"d"];
    check([set characterIsMember:'d']);
    [set removeCharactersInString:@"a"];
    check(![set characterIsMember:'a']);
    [set addCharactersInRange:NSMakeRange('x', 3)];
    check([set characterIsMember:'y']);
    [set removeCharactersInRange:NSMakeRange('x', 2)];
    check(![set characterIsMember:'x']);
    check([set characterIsMember:'z']);

    // Union and intersection algebra.
    NSMutableCharacterSet *algebra =
        (NSMutableCharacterSet *)[NSMutableCharacterSet
            characterSetWithCharactersInString:@"abc"];
    [algebra formIntersectionWithCharacterSet:
        [NSCharacterSet characterSetWithCharactersInString:@"bcd"]];
    check([algebra isEqual:
        [NSCharacterSet characterSetWithCharactersInString:@"bc"]]);
    [algebra formUnionWithCharacterSet:
        [NSCharacterSet characterSetWithCharactersInString:@"de"]];
    check([algebra isEqual:
        [NSCharacterSet characterSetWithCharactersInString:@"bcde"]]);

    // Invert flips membership in place; twice restores.
    [algebra invert];
    check(![algebra characterIsMember:'b']);
    check([algebra characterIsMember:'a']);
    [algebra invert];
    check([algebra characterIsMember:'b']);

    // Editing a mutableCopy never touches the original;
    // copying a mutable set gives a distinct equal set.
    NSCharacterSet *abc =
        [NSCharacterSet characterSetWithCharactersInString:@"abc"];
    NSMutableCharacterSet *copy = [abc mutableCopy];
    [copy addCharactersInString:@"z"];
    check([copy characterIsMember:'z']);
    check(![abc characterIsMember:'z']);
    NSCharacterSet *frozen = [copy copy];
    check(frozen != (NSCharacterSet *)copy);
    check([frozen isEqual:copy]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Mutate Done")];
}

- (void)encodeTapped:(UIButton *)sender {
    // Percent-encoding driven by the URL allowed sets.
    NSString *queryEncoded = [@"a b%c#d?e=f&g"
        stringByAddingPercentEncodingWithAllowedCharacters:
            [NSCharacterSet URLQueryAllowedCharacterSet]];
    check([queryEncoded isEqualToString:@"a%20b%25c%23d?e=f&g"]);
    NSString *pathEncoded = [@"a/b?c d"
        stringByAddingPercentEncodingWithAllowedCharacters:
            [NSCharacterSet URLPathAllowedCharacterSet]];
    check([pathEncoded isEqualToString:@"a/b%3Fc%20d"]);

    // Trimming and splitting by a set.
    NSString *trimmed = [@" \n hello \t"
        stringByTrimmingCharactersInSet:
            [NSCharacterSet whitespaceAndNewlineCharacterSet]];
    check([trimmed isEqualToString:@"hello"]);
    NSArray *parts = [@"a,b;c"
        componentsSeparatedByCharactersInSet:
            [NSCharacterSet characterSetWithCharactersInString:@",;"]];
    check([parts count] == 3);
    check([[parts objectAtIndex:0] isEqualToString:@"a"]);
    check([[parts objectAtIndex:1] isEqualToString:@"b"]);
    check([[parts objectAtIndex:2] isEqualToString:@"c"]);
    NSRange found = [@"abc123" rangeOfCharacterFromSet:
        [NSCharacterSet decimalDigitCharacterSet]];
    check(found.location == 3);
    check(found.length == 1);
    NSRange missing = [@"abc" rangeOfCharacterFromSet:
        [NSCharacterSet decimalDigitCharacterSet]];
    check(missing.location == NSNotFound);
    check(missing.length == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Encode Done")];
}
@end

@interface GateCharsetAppDelegate : NSObject {
    UIWindow *_window;
    GateCharsetViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCharsetAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCharsetViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateCharsetAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
