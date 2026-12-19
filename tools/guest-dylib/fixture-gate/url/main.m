// App-gate fixture: Url. The NSURLComponents/
// NSURLQueryItem shape nearly every real app uses for
// API endpoints and deep links: parse a full URL into
// decoded parts with percent-encoded twins, read query
// items (flag without value, empty value, plus stays
// plus), build a URL from scheme/host/path/queryItems/
// fragment with real percent-encoding, resolve a relative
// reference against a base, and reject invalid input and
// invalid component shapes (relative path with a host,
// port without a host) with nil. No query means nil
// queryItems; empty items mean an empty query. Parse
// shows host/port/item count, Build shows the built host
// and item count, Bad shows nil counts. Host checks
// exact labels plus swatch pixels (red ready/bad, green
// parsed, blue built). Full strings checked guest-side.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
- (NSString *)absoluteString;
- (NSString *)scheme;
- (NSString *)host;
- (NSString *)path;
@end

@interface NSURLQueryItem : NSObject
+ (NSURLQueryItem *)queryItemWithName:(NSString *)name
                                value:(NSString *)value;
- (id)initWithName:(NSString *)name value:(NSString *)value;
- (NSString *)name;
- (NSString *)value;
@end

@interface NSURLComponents : NSObject
+ (NSURLComponents *)componentsWithString:(NSString *)string;
+ (NSURLComponents *)componentsWithString:(NSString *)string
              encodingInvalidCharacters:(BOOL)encode;
+ (NSURLComponents *)componentsWithURL:(NSURL *)url
              resolvingAgainstBaseURL:(BOOL)resolve;
- (id)initWithString:(NSString *)string;
- (NSString *)scheme;
- (void)setScheme:(NSString *)scheme;
- (NSString *)user;
- (void)setUser:(NSString *)user;
- (NSString *)password;
- (void)setPassword:(NSString *)password;
- (NSString *)host;
- (void)setHost:(NSString *)host;
- (NSNumber *)port;
- (void)setPort:(NSNumber *)port;
- (NSString *)path;
- (void)setPath:(NSString *)path;
- (NSString *)query;
- (void)setQuery:(NSString *)query;
- (NSString *)fragment;
- (void)setFragment:(NSString *)fragment;
- (NSArray *)queryItems;
- (void)setQueryItems:(NSArray *)queryItems;
- (NSString *)percentEncodedUser;
- (NSString *)percentEncodedPassword;
- (NSString *)percentEncodedHost;
- (NSString *)encodedHost;
- (void)setPercentEncodedHost:(NSString *)host;
- (NSString *)percentEncodedPath;
- (void)setPercentEncodedPath:(NSString *)path;
- (NSString *)percentEncodedQuery;
- (void)setPercentEncodedQuery:(NSString *)query;
- (NSString *)percentEncodedFragment;
- (NSArray *)percentEncodedQueryItems;
- (void)setPercentEncodedQueryItems:(NSArray *)queryItems;
- (NSString *)string;
- (NSURL *)URL;
- (NSURL *)URLRelativeToURL:(NSURL *)baseURL;
- (NSRange)rangeOfScheme;
- (NSRange)rangeOfHost;
- (NSRange)rangeOfPort;
- (NSRange)rangeOfPath;
- (NSRange)rangeOfQuery;
- (NSRange)rangeOfFragment;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateUrlViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_parseButton;
    UIButton *_buildButton;
    UIButton *_badButton;
}
- (void)parseTapped:(UIButton *)sender;
- (void)buildTapped:(UIButton *)sender;
- (void)badTapped:(UIButton *)sender;
@end

@implementation GateUrlViewController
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
    [title setText:@"Url"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    // Query items compare and hash by value; a flag item
    // describes as its bare name.
    NSURLQueryItem *item = [NSURLQueryItem queryItemWithName:@"q"
                                                       value:@"a&b=c"];
    NSURLQueryItem *same = [[NSURLQueryItem alloc] initWithName:@"q"
                                                          value:@"a&b=c"];
    NSURLQueryItem *flag = [NSURLQueryItem queryItemWithName:@"flag"
                                                       value:nil];
    check([[item name] isEqualToString:@"q"]);
    check([[item value] isEqualToString:@"a&b=c"]);
    check([flag value] == nil);
    check([item isEqual:same]);
    check([item hash] == [same hash]);
    check(![item isEqual:flag]);
    check([[item description] isEqualToString:@"q=a&b=c"]);
    check([[flag description] isEqualToString:@"flag"]);
    NSURLQueryItem *copied = [item copy];
    check(copied != item);
    check([copied isEqual:item]);

    // IPv6 literal round-trips with brackets in the string.
    NSURLComponents *v6 = [NSURLComponents
        componentsWithString:@"http://[::1]:8080/p"];
    check(v6 != nil);
    check([[v6 host] isEqualToString:@"::1"]);
    check([[v6 port] integerValue] == 8080);
    check([[v6 string] isEqualToString:@"http://[::1]:8080/p"]);

    // Relative reference resolves against a base URL, and
    // componentsWithURL reads an NSURL back.
    NSURLComponents *rel = [NSURLComponents
        componentsWithString:@"/p?q=1"];
    check([rel scheme] == nil);
    check([rel host] == nil);
    check([[rel path] isEqualToString:@"/p"]);
    NSURL *base = [NSURL URLWithString:@"https://example.com/a/b"];
    NSURL *resolved = [rel URLRelativeToURL:base];
    check([[resolved absoluteString]
        isEqualToString:@"https://example.com/p?q=1"]);
    NSURLComponents *fromURL = [NSURLComponents
        componentsWithURL:resolved resolvingAgainstBaseURL:NO];
    check([[fromURL host] isEqualToString:@"example.com"]);
    check([[fromURL query] isEqualToString:@"q=1"]);
    check([[fromURL queryItems] count] == 1);

    // User/password encode on the way out, decode on the
    // way in; percent-encoded setters never double-encode.
    NSURLComponents *auth = [[NSURLComponents alloc] init];
    [auth setScheme:@"https"];
    [auth setUser:@"u@x"];
    [auth setPassword:@"p@ss word"];
    [auth setHost:@"example.com"];
    [auth setPath:@"/p"];
    check([[auth percentEncodedUser] isEqualToString:@"u%40x"]);
    check([[auth percentEncodedPassword]
        isEqualToString:@"p%40ss%20word"]);
    check([[auth string] isEqualToString:
        @"https://u%40x:p%40ss%20word@example.com/p"]);
    [auth setPercentEncodedPath:@"/a%20b"];
    check([[auth path] isEqualToString:@"/a b"]);
    check([[auth percentEncodedPath] isEqualToString:@"/a%20b"]);
    [auth setPercentEncodedQuery:@"q=a%26b"];
    check([[auth query] isEqualToString:@"q=a&b"]);
    check([[auth queryItems] count] == 1);
    check([[(NSURLQueryItem *)[[auth queryItems] objectAtIndex:0] value]
        isEqualToString:@"a&b"]);
    // setQuery encodes spaces but keeps the separators.
    [auth setQuery:@"a=hello world&b=2"];
    check([[auth percentEncodedQuery]
        isEqualToString:@"a=hello%20world&b=2"]);
    check([[auth query] isEqualToString:@"a=hello world&b=2"]);

    // Components copy independently and compare by value.
    NSURLComponents *authCopy = [auth copy];
    check(authCopy != auth);
    check([authCopy isEqual:auth]);
    check([authCopy hash] == [auth hash]);
    check([[auth description] isEqualToString:[auth string]]);
    [authCopy setHost:@"other.example.com"];
    check([[auth host] isEqualToString:@"example.com"]);
    check(![authCopy isEqual:auth]);

    // encodingInvalidCharacters encodes spaces instead of
    // failing; without it the same string is nil.
    NSURLComponents *loose = [NSURLComponents
        componentsWithString:@"https://example.com/a b?q=hello world"
        encodingInvalidCharacters:YES];
    check(loose != nil);
    check([[loose path] isEqualToString:@"/a b"]);
    check([[loose query] isEqualToString:@"q=hello world"]);
    check([[loose string] isEqualToString:
        @"https://example.com/a%20b?q=hello%20world"]);
    check([[loose encodedHost] isEqualToString:@"example.com"]);
    check([NSURLComponents
        componentsWithString:@"https://example.com/a b"
        encodingInvalidCharacters:NO] == nil);

    _parseButton = [self buttonWithTitle:@"Parse" x:65
                                  action:@selector(parseTapped:) inView:view];
    _buildButton = [self buttonWithTitle:@"Build" x:155
                                  action:@selector(buildTapped:) inView:view];
    _badButton = [self buttonWithTitle:@"Bad" x:245
                                action:@selector(badTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Url Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)parseTapped:(UIButton *)sender {
    check(sender == _parseButton);
    NSString *source =
        @"https://user:p%40ss@example.com:8443/a%20b/c"
        @"?q=hello%20world&flag&empty=&plus=a+b#sec%20tion";
    NSURLComponents *c = [NSURLComponents componentsWithString:source];
    check(c != nil);
    check([[c scheme] isEqualToString:@"https"]);
    check([[c user] isEqualToString:@"user"]);
    check([[c password] isEqualToString:@"p@ss"]);
    check([[c percentEncodedPassword] isEqualToString:@"p%40ss"]);
    check([[c host] isEqualToString:@"example.com"]);
    check([[c percentEncodedHost] isEqualToString:@"example.com"]);
    check([[c port] integerValue] == 8443);
    check([[c path] isEqualToString:@"/a b/c"]);
    check([[c percentEncodedPath] isEqualToString:@"/a%20b/c"]);
    check([[c query] isEqualToString:
        @"q=hello world&flag&empty=&plus=a+b"]);
    check([[c percentEncodedQuery] isEqualToString:
        @"q=hello%20world&flag&empty=&plus=a+b"]);
    check([[c fragment] isEqualToString:@"sec tion"]);
    check([[c percentEncodedFragment] isEqualToString:@"sec%20tion"]);
    check([[c string] isEqualToString:source]);
    check([[[c URL] absoluteString] isEqualToString:source]);

    NSArray *items = [c queryItems];
    check([items count] == 4);
    check([[(NSURLQueryItem *)[items objectAtIndex:0] name] isEqualToString:@"q"]);
    check([[(NSURLQueryItem *)[items objectAtIndex:0] value]
        isEqualToString:@"hello world"]);
    check([[(NSURLQueryItem *)[items objectAtIndex:1] name] isEqualToString:@"flag"]);
    check([(NSURLQueryItem *)[items objectAtIndex:1] value] == nil);
    check([[(NSURLQueryItem *)[items objectAtIndex:2] name] isEqualToString:@"empty"]);
    check([[(NSURLQueryItem *)[items objectAtIndex:2] value] isEqualToString:@""]);
    // Plus is literal in a query, never a space.
    check([[(NSURLQueryItem *)[items objectAtIndex:3] value] isEqualToString:@"a+b"]);

    NSArray *encoded = [c percentEncodedQueryItems];
    check([encoded count] == 4);
    check([[(NSURLQueryItem *)[encoded objectAtIndex:0] value]
        isEqualToString:@"hello%20world"]);

    NSRange scheme = [c rangeOfScheme];
    check(scheme.location == 0 && scheme.length == 5);
    NSRange host = [c rangeOfHost];
    check(host.location == 20 && host.length == 11);
    NSRange port = [c rangeOfPort];
    check(port.location == 32 && port.length == 4);
    NSRange path = [c rangeOfPath];
    check(path.location == 36 && path.length == 8);
    NSRange query = [c rangeOfQuery];
    check(query.location == 45 && query.length == 36);
    NSRange fragment = [c rangeOfFragment];
    check(fragment.location == 82 && fragment.length == 10);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Url %@ %ld Items:%lu F:%ld@%ld",
        [c host], (long)[[c port] integerValue],
        (unsigned long)[items count],
        (long)g_failures, (long)g_first_fail]];
}
- (void)buildTapped:(UIButton *)sender {
    check(sender == _buildButton);
    NSURLComponents *c = [[NSURLComponents alloc] init];
    [c setScheme:@"HTTPS"];
    [c setHost:@"api.example.com"];
    [c setPath:@"/v1/search items"];
    [c setFragment:@"sec tion"];
    check([[c scheme] isEqualToString:@"https"]);
    NSArray *items = [NSArray arrayWithObjects:
        [NSURLQueryItem queryItemWithName:@"q" value:@"a&b=c"],
        [NSURLQueryItem queryItemWithName:@"page" value:@"2"],
        [NSURLQueryItem queryItemWithName:@"flag" value:nil],
        [NSURLQueryItem queryItemWithName:@"sym" value:@"a+b"],
        nil];
    [c setQueryItems:items];
    // Query items encode & and = but leave + alone.
    NSString *want =
        @"https://api.example.com/v1/search%20items"
        @"?q=a%26b%3Dc&page=2&flag&sym=a+b#sec%20tion";
    check([[c string] isEqualToString:want]);
    check([[[c URL] absoluteString] isEqualToString:want]);
    check([[c query] isEqualToString:@"q=a&b=c&page=2&flag&sym=a+b"]);
    check([[c percentEncodedQuery]
        isEqualToString:@"q=a%26b%3Dc&page=2&flag&sym=a+b"]);
    check([[c queryItems] count] == 4);
    check([[(NSURLQueryItem *)[[c queryItems] objectAtIndex:0] value]
        isEqualToString:@"a&b=c"]);

    // Percent-encoded items go in verbatim, no double pass.
    [c setPercentEncodedQueryItems:[NSArray arrayWithObject:
        [NSURLQueryItem queryItemWithName:@"q" value:@"a%26b"]]];
    check([[c percentEncodedQuery] isEqualToString:@"q=a%26b"]);
    check([[c query] isEqualToString:@"q=a&b"]);
    check([[c queryItems] count] == 1);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Build %@ Items:%lu F:%ld@%ld",
        [c host], (unsigned long)[items count],
        (long)g_failures, (long)g_first_fail]];
}
- (void)badTapped:(UIButton *)sender {
    check(sender == _badButton);
    NSInteger nils = 0;
    // A space makes the whole string invalid.
    check([NSURLComponents
        componentsWithString:@"http://exa mple.com/"] == nil);
    nils++;
    check([[NSURLComponents alloc]
        initWithString:@"http://exa mple.com/"] == nil);
    nils++;
    // Relative path with a host has no URL.
    NSURLComponents *relpath = [[NSURLComponents alloc] init];
    [relpath setScheme:@"https"];
    [relpath setHost:@"example.com"];
    [relpath setPath:@"relative"];
    check([relpath string] == nil);
    check([relpath URL] == nil);
    nils++;
    // Port without a host has no URL.
    NSURLComponents *nohost = [[NSURLComponents alloc] init];
    [nohost setScheme:@"https"];
    [nohost setPort:[NSNumber numberWithInteger:8080]];
    check([nohost string] == nil);
    check([nohost URL] == nil);
    nils++;

    // No query: nil query, nil items, nil port/fragment.
    NSURLComponents *plain = [NSURLComponents
        componentsWithString:@"https://example.com/p"];
    check([plain query] == nil);
    check([plain queryItems] == nil);
    check([plain percentEncodedQueryItems] == nil);
    check([plain port] == nil);
    check([plain fragment] == nil);
    check([plain rangeOfQuery].location == NSNotFound);
    check([plain rangeOfFragment].location == NSNotFound);
    // Empty items: empty query string, trailing "?".
    [plain setQueryItems:[NSArray array]];
    check([[plain query] isEqualToString:@""]);
    check([[plain queryItems] count] == 0);
    check([[plain string] isEqualToString:@"https://example.com/p?"]);
    // Nil items: back to no query at all.
    [plain setQueryItems:nil];
    check([plain query] == nil);
    check([[plain string] isEqualToString:@"https://example.com/p"]);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Bad Nil:%ld Empty:%lu F:%ld@%ld",
        (long)nils, (unsigned long)[[plain string] length],
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateUrlAppDelegate : NSObject {
    UIWindow *_window;
    GateUrlViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUrlAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUrlViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateUrlAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
