// App-gate fixture: Json. The NSJSONSerialization shape
// nearly every real network app uses: parse an object
// graph (string/integer/double/bool/null/array/nested/
// big/negative/exponent), immutable containers and leaves
// by default, mutable containers/leaves on request,
// fragments only with AllowFragments, invalid input
// failing with an NSCocoaErrorDomain 3840 NSError,
// surrogate-pair and escape decoding, deep
// isValidJSONObject (nested custom object, non-string
// key, NaN all invalid), and writing with sorted keys,
// pretty printing, slash escaping, bool true/false
// round-trip, and fragment gating. Parse shows the parsed
// values, Write shows exact sorted/pretty output lengths
// (full strings checked guest-side), Bad shows the error
// code/domain. Host checks exact labels plus swatch
// pixels (red ready/bad, green parsed, blue written).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSData *jsonData(NSString *text) {
    return [text dataUsingEncoding:4];
}

static NSString *dataText(NSData *data) {
    return [[NSString alloc] initWithData:data encoding:4];
}

static BOOL typeIs(NSNumber *number, const char *want) {
    const char *type = [number objCType];
    return type && type[0] == want[0] && type[1] == 0;
}

@interface GateJsonViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_parseButton;
    UIButton *_writeButton;
    UIButton *_badButton;
}
- (void)parseTapped:(UIButton *)sender;
- (void)writeTapped:(UIButton *)sender;
- (void)badTapped:(UIButton *)sender;
@end

@implementation GateJsonViewController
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
    [title setText:@"Json"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    // NSError carries domain/code/userInfo through.
    NSDictionary *info = [NSDictionary dictionaryWithObject:@"Boom"
        forKey:@"NSLocalizedDescription"];
    NSError *direct = [NSError errorWithDomain:@"GateDomain"
                                          code:7
                                      userInfo:info];
    check(direct != nil);
    check([[direct domain] isEqualToString:@"GateDomain"]);
    check([direct code] == 7);
    check([direct userInfo] == info);
    check([[direct localizedDescription] isEqualToString:@"Boom"]);

    // Bool numbers remember their type; plain numbers do not.
    NSNumber *yes = [[NSNumber alloc] initWithBool:YES];
    check([yes boolValue] == YES);
    check(typeIs(yes, "c"));
    check([[yes stringValue] isEqualToString:@"1"]);
    NSNumber *plain = [[NSNumber alloc] initWithInt:1];
    check(typeIs(plain, "q"));
    NSNumber *real = [[NSNumber alloc] initWithDouble:2.5];
    check(typeIs(real, "d"));

    // NSString data round-trip and bad encoding.
    NSString *round = dataText(jsonData(@"gate-json"));
    check([round isEqualToString:@"gate-json"]);
    check([[NSString alloc] initWithData:jsonData(@"x")
                                 encoding:999] == nil);

    // Deep validity: nested junk invalidates the graph.
    NSDictionary *valid = [NSDictionary dictionaryWithObjectsAndKeys:
        @"Ada", @"name",
        [NSArray arrayWithObjects:[NSNumber numberWithBool:YES],
                                  [NSNull null], nil], @"flags",
        nil];
    check([NSJSONSerialization isValidJSONObject:valid] == YES);
    check([NSJSONSerialization isValidJSONObject:@"hi"] == NO);
    check([NSJSONSerialization isValidJSONObject:nil] == NO);
    NSDictionary *nestedBad = [NSDictionary dictionaryWithObject:
        [NSArray arrayWithObject:[[NSObject alloc] init]]
        forKey:@"items"];
    check([NSJSONSerialization isValidJSONObject:nestedBad] == NO);
    NSDictionary *keyBad = [NSDictionary dictionaryWithObject:@"v"
        forKey:[NSNumber numberWithInteger:3]];
    check([NSJSONSerialization isValidJSONObject:keyBad] == NO);
    unsigned long long nanBits = 0x7FF8000000000000ULL;
    double nanValue = *(double *)&nanBits;
    NSDictionary *nanBad = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithDouble:nanValue] forKey:@"n"];
    check([NSJSONSerialization isValidJSONObject:nanBad] == NO);

    _parseButton = [self buttonWithTitle:@"Parse" x:65
                                  action:@selector(parseTapped:) inView:view];
    _writeButton = [self buttonWithTitle:@"Write" x:155
                                  action:@selector(writeTapped:) inView:view];
    _badButton = [self buttonWithTitle:@"Bad" x:245
                                action:@selector(badTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Json Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)parseTapped:(UIButton *)sender {
    check(sender == _parseButton);
    NSString *text =
        @"{\"name\":\"Ada\",\"age\":41,\"score\":2.5,\"on\":true,"
        @"\"off\":false,\"nil\":null,\"tags\":[\"red\",\"blue\"],"
        @"\"nested\":{\"depth\":3},\"big\":3000000000,\"neg\":-7,"
        @"\"exp\":1.5e2}";
    id error = nil;
    NSDictionary *root = [NSJSONSerialization
        JSONObjectWithData:jsonData(text) options:0 error:&error];
    check(root != nil);
    check(error == nil);
    check([root isKindOfClass:[NSDictionary class]]);
    check(![root isKindOfClass:[NSMutableDictionary class]]);
    check([[root objectForKey:@"name"] isEqualToString:@"Ada"]);
    check(![[root objectForKey:@"name"]
        isKindOfClass:[NSMutableString class]]);
    check([[root objectForKey:@"age"] integerValue] == 41);
    check(typeIs([root objectForKey:@"age"], "q"));
    check([[root objectForKey:@"score"] doubleValue] == 2.5);
    check(typeIs([root objectForKey:@"score"], "d"));
    check([[root objectForKey:@"on"] boolValue] == YES);
    check(typeIs([root objectForKey:@"on"], "c"));
    check([[root objectForKey:@"off"] boolValue] == NO);
    check(typeIs([root objectForKey:@"off"], "c"));
    check([root objectForKey:@"nil"] == [NSNull null]);
    NSArray *tags = [root objectForKey:@"tags"];
    check([tags count] == 2);
    check(![tags isKindOfClass:[NSMutableArray class]]);
    check([[tags objectAtIndex:0] isEqualToString:@"red"]);
    check([[tags objectAtIndex:1] isEqualToString:@"blue"]);
    check([[[root objectForKey:@"nested"] objectForKey:@"depth"]
        integerValue] == 3);
    check([[root objectForKey:@"big"] longLongValue] == 3000000000LL);
    check([[root objectForKey:@"neg"] integerValue] == -7);
    check([[root objectForKey:@"exp"] doubleValue] == 150.0);

    // Mutable containers/leaves only when requested.
    NSMutableDictionary *mutable = [NSJSONSerialization
        JSONObjectWithData:jsonData(text) options:1 | 2 error:&error];
    check([mutable isKindOfClass:[NSMutableDictionary class]]);
    check([[mutable objectForKey:@"tags"]
        isKindOfClass:[NSMutableArray class]]);
    check([[mutable objectForKey:@"name"]
        isKindOfClass:[NSMutableString class]]);
    [mutable setObject:@"Grace" forKey:@"name"];
    [[mutable objectForKey:@"tags"] addObject:@"green"];
    check([[mutable objectForKey:@"name"] isEqualToString:@"Grace"]);
    check([[mutable objectForKey:@"tags"] count] == 3);

    // Fragments need AllowFragments (4).
    error = nil;
    check([NSJSONSerialization JSONObjectWithData:jsonData(@"\"hi\"")
        options:0 error:&error] == nil);
    check(error != nil);
    check([[error domain] isEqualToString:@"NSCocoaErrorDomain"]);
    check([error code] == 3840);
    error = nil;
    NSString *fragment = [NSJSONSerialization
        JSONObjectWithData:jsonData(@"\"hi\"") options:4 error:&error];
    check([fragment isEqualToString:@"hi"]);
    check(error == nil);
    NSNumber *numberFragment = [NSJSONSerialization
        JSONObjectWithData:jsonData(@"42") options:4 error:&error];
    check([numberFragment integerValue] == 42);
    NSNumber *boolFragment = [NSJSONSerialization
        JSONObjectWithData:jsonData(@"true") options:4 error:&error];
    check([boolFragment boolValue] == YES);
    check(typeIs(boolFragment, "c"));

    // Escapes and surrogate pairs decode to real UTF-8.
    NSDictionary *esc = [NSJSONSerialization JSONObjectWithData:
        jsonData(@"{\"s\":\"a\\nb\\t\\\"q\\\"\\\\\\/A\\u00e9\"}")
        options:0 error:&error];
    check([[esc objectForKey:@"s"]
        isEqualToString:@"a\nb\t\"q\"\\/A\xc3\xa9"]);
    NSString *emoji = [NSJSONSerialization JSONObjectWithData:
        jsonData(@"\"\\ud83d\\ude00\"") options:4 error:&error];
    const unsigned char *utf8 =
        (const unsigned char *)[emoji UTF8String];
    check(utf8[0] == 0xF0 && utf8[1] == 0x9F &&
          utf8[2] == 0x98 && utf8[3] == 0x80 && utf8[4] == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Json %@ %ld %.1f On:%d Tags:%lu F:%ld@%ld",
        [root objectForKey:@"name"],
        (long)[[root objectForKey:@"age"] integerValue],
        [[root objectForKey:@"score"] doubleValue],
        [[root objectForKey:@"on"] boolValue] ? 1 : 0,
        (unsigned long)[tags count],
        (long)g_failures, (long)g_first_fail]];
}
- (void)writeTapped:(UIButton *)sender {
    check(sender == _writeButton);
    id error = nil;

    // Sorted keys give exact canonical bytes.
    NSDictionary *pair = [NSDictionary dictionaryWithObjectsAndKeys:
        [NSNumber numberWithInteger:2], @"b",
        [NSNumber numberWithInteger:1], @"a", nil];
    NSString *sorted = dataText([NSJSONSerialization
        dataWithJSONObject:pair options:2 error:&error]);
    check([sorted isEqualToString:@"{\"a\":1,\"b\":2}"]);
    check(error == nil);

    // Bools write as true/false, plain 1 stays 1.
    NSDictionary *bools = [NSDictionary dictionaryWithObjectsAndKeys:
        [NSNumber numberWithBool:YES], @"on",
        [NSNumber numberWithBool:NO], @"off",
        [NSNumber numberWithInteger:1], @"n", nil];
    NSString *boolText = dataText([NSJSONSerialization
        dataWithJSONObject:bools options:2 error:&error]);
    check([boolText isEqualToString:
        @"{\"n\":1,\"off\":false,\"on\":true}"]);

    // Slash escaping is on by default, off with option 8;
    // newline and quote always escape.
    NSDictionary *esc = [NSDictionary dictionaryWithObject:
        @"a/b\n\"q\"" forKey:@"s"];
    NSString *escText = dataText([NSJSONSerialization
        dataWithJSONObject:esc options:0 error:&error]);
    check([escText isEqualToString:
        @"{\"s\":\"a\\/b\\n\\\"q\\\"\"}"]);
    NSString *rawText = dataText([NSJSONSerialization
        dataWithJSONObject:esc options:8 error:&error]);
    check([rawText isEqualToString:
        @"{\"s\":\"a/b\\n\\\"q\\\"\"}"]);

    // Pretty printing with sorted keys, exact layout.
    NSDictionary *prettyDict = [NSDictionary dictionaryWithObjectsAndKeys:
        [NSArray arrayWithObjects:[NSNumber numberWithInteger:1],
                                  [NSNumber numberWithInteger:2], nil],
        @"b",
        [NSNumber numberWithInteger:1], @"a", nil];
    NSString *pretty = dataText([NSJSONSerialization
        dataWithJSONObject:prettyDict options:1 | 2 error:&error]);
    check([pretty isEqualToString:
        @"{\n  \"a\" : 1,\n  \"b\" : [\n    1,\n    2\n  ]\n}"]);

    // Fragments need FragmentsAllowed (4) on write too.
    error = nil;
    check([NSJSONSerialization dataWithJSONObject:@"hi"
        options:0 error:&error] == nil);
    check(error != nil && [error code] == 3840);
    error = nil;
    NSString *fragment = dataText([NSJSONSerialization
        dataWithJSONObject:@"hi" options:4 error:&error]);
    check([fragment isEqualToString:@"\"hi\""]);
    NSString *boolFragment = dataText([NSJSONSerialization
        dataWithJSONObject:[NSNumber numberWithBool:YES]
                   options:4 error:&error]);
    check([boolFragment isEqualToString:@"true"]);

    // Invalid graphs fail with an error, never partial data.
    NSDictionary *bad = [NSDictionary dictionaryWithObject:
        [[NSObject alloc] init] forKey:@"x"];
    error = nil;
    check([NSJSONSerialization dataWithJSONObject:bad
        options:0 error:&error] == nil);
    check(error != nil && [error code] == 3840);
    unsigned long long infBits = 0x7FF0000000000000ULL;
    double infValue = *(double *)&infBits;
    NSDictionary *inf = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithDouble:infValue] forKey:@"n"];
    error = nil;
    check([NSJSONSerialization dataWithJSONObject:inf
        options:0 error:&error] == nil);
    check(error != nil);

    // Parse -> sorted write -> parse round-trips exactly.
    NSString *canonical =
        @"{\"age\":41,\"name\":\"Ada\",\"on\":true,"
        @"\"tags\":[\"red\",\"blue\"]}";
    NSDictionary *parsed = [NSJSONSerialization
        JSONObjectWithData:jsonData(canonical) options:0 error:&error];
    NSString *rewritten = dataText([NSJSONSerialization
        dataWithJSONObject:parsed options:2 error:&error]);
    check([rewritten isEqualToString:canonical]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Write Sorted:%lu Pretty:%lu F:%ld@%ld",
        (unsigned long)[sorted length],
        (unsigned long)[pretty length],
        (long)g_failures, (long)g_first_fail]];
}
- (void)badTapped:(UIButton *)sender {
    check(sender == _badButton);
    // Every malformed input fails nil with code 3840.
    NSArray *inputs = [NSArray arrayWithObjects:
        @"{bad", @"[1,]", @"[1] x", @"{\"a\":}", @"",
        @"\"\\ud83d x\"", @"01", nil];
    NSError *last = nil;
    for (NSUInteger i = 0; i < [inputs count]; i++) {
        id error = nil;
        id value = [NSJSONSerialization JSONObjectWithData:
            jsonData([inputs objectAtIndex:i])
            options:4 error:&error];
        check(value == nil);
        check(error != nil);
        check([[error domain] isEqualToString:@"NSCocoaErrorDomain"]);
        check([error code] == 3840);
        check([[error localizedDescription] length] > 0);
        last = error;
    }
    // Raw control character inside a string is invalid.
    const char raw[] = "\"a\nb\"";
    id error = nil;
    check([NSJSONSerialization JSONObjectWithData:
        [NSData dataWithBytes:raw length:5]
        options:4 error:&error] == nil);
    check(error != nil && [error code] == 3840);
    // Nil data fails with an error too.
    error = nil;
    check([NSJSONSerialization JSONObjectWithData:nil
        options:0 error:&error] == nil);
    check(error != nil && [error code] == 3840);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Bad Err:%ld Dom:%@ F:%ld@%ld",
        (long)[last code], [last domain],
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateJsonAppDelegate : NSObject {
    UIWindow *_window;
    GateJsonViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateJsonAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateJsonViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateJsonAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
