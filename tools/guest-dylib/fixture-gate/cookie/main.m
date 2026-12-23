// App-gate fixture: NSHTTPCookie and
// NSHTTPCookieStorage edges. Properties creation with
// validation and origin defaults, Set-Cookie parsing
// with foreign-domain rejection and Max-Age over
// Expires, request header fields, storage replace and
// delete by identity, expired-set deletion,
// cookiesForURL domain host-only path-boundary secure
// and expiry matching, sorted descriptors, accept
// policies, and shared/group storage identity. Labels
// plus swatch pixels (red ready, green run, blue
// edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end

@interface NSDate (GateCookie)
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
- (double)timeIntervalSinceNow;
@end

@interface NSSortDescriptor : NSObject
+ (NSSortDescriptor *)sortDescriptorWithKey:(NSString *)key
    ascending:(BOOL)ascending;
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

static NSHTTPCookie *gateCookie(NSString *name,
    NSString *value, NSString *domain, NSString *path) {
    return [NSHTTPCookie cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            name, NSHTTPCookieName,
            value, NSHTTPCookieValue,
            domain, NSHTTPCookieDomain,
            path, NSHTTPCookiePath, nil]];
}

static BOOL gateHasCookie(NSArray *cookies, NSString *name) {
    for (NSUInteger i = 0; i < [cookies count]; i++) {
        if ([[[cookies objectAtIndex:i] name]
                isEqualToString:name]) {
            return YES;
        }
    }
    return NO;
}

@interface GateCookieViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCookieViewController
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
    [title setText:@"NSHTTPCookie"];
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

    // Properties: leading-dot domain, secure, HTTPOnly,
    // SameSite, future expiry, getters and aliases.
    NSHTTPCookie *cookie = [NSHTTPCookie
        cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"sid", NSHTTPCookieName,
            @"abc=1", NSHTTPCookieValue,
            @".Example.COM", NSHTTPCookieDomain,
            @"/app", NSHTTPCookiePath,
            @"TRUE", NSHTTPCookieSecure,
            [NSNumber numberWithBool:YES],
                NSHTTPCookieHTTPOnly,
            @"lax", NSHTTPCookieSameSitePolicy,
            [NSDate dateWithTimeIntervalSinceNow:3600],
                NSHTTPCookieExpires, nil]];
    check(cookie != nil);
    check([cookie isKindOfClass:[NSHTTPCookie class]]);
    check([[cookie name] isEqualToString:@"sid"]);
    check([[cookie value] isEqualToString:@"abc=1"]);
    check([[cookie domain] isEqualToString:@"example.com"]);
    check([[cookie path] isEqualToString:@"/app"]);
    check([cookie isSecure]);
    check([cookie secure]);
    check([cookie isHTTPOnly]);
    check([cookie HTTPOnly]);
    check(![cookie isSessionOnly]);
    check(![cookie sessionOnly]);
    check([[cookie sameSitePolicy] isEqualToString:@"Lax"]);
    check([cookie expiresDate] != nil);
    check([[cookie expiresDate] timeIntervalSinceNow] > 3000);
    check([[[cookie properties]
        objectForKey:NSHTTPCookieName]
        isEqualToString:@"sid"]);

    // Invalid properties answer nil: no domain, bad
    // name, relative path, string expiry.
    check(gateCookie(@"a", @"1", nil, @"/") == nil);
    check([NSHTTPCookie cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"a", NSHTTPCookieName,
            @"1", NSHTTPCookieValue, nil]] == nil);
    check(gateCookie(@"bad name", @"1",
        @"example.com", @"/") == nil);
    check(gateCookie(@"a", @"1",
        @"example.com", @"app") == nil);
    check([NSHTTPCookie cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"a", NSHTTPCookieName,
            @"1", NSHTTPCookieValue,
            @"example.com", NSHTTPCookieDomain,
            @"tomorrow", NSHTTPCookieExpires, nil]] == nil);

    // Origin URL supplies domain and default path.
    NSHTTPCookie *origin = [NSHTTPCookie
        cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"o", NSHTTPCookieName,
            @"2", NSHTTPCookieValue,
            [NSURL URLWithString:
                @"https://sub.example.com/app/page"],
                NSHTTPCookieOriginURL, nil]];
    check(origin != nil);
    check([[origin domain]
        isEqualToString:@"sub.example.com"]);
    check([[origin path] isEqualToString:@"/app"]);
    check([origin isSessionOnly]);

    // Set-Cookie: Domain attribute, Max-Age beats a past
    // Expires, Secure/HttpOnly/SameSite kept; a foreign
    // Domain is rejected; no Domain means host-only.
    NSArray *parsed = [NSHTTPCookie
        cookiesWithResponseHeaderFields:
        [NSDictionary dictionaryWithObject:
            @"id=9; Domain=.example.com; Path=/app; "
            @"Expires=Wed, 01 Jan 2020 00:00:00 GMT; "
            @"Max-Age=3600; Secure; HttpOnly; "
            @"SameSite=Strict"
            forKey:@"Set-Cookie"]
        forURL:[NSURL URLWithString:
            @"https://sub.example.com/app/page"]];
    check([parsed count] == 1);
    NSHTTPCookie *fromHeader = [parsed objectAtIndex:0];
    check([[fromHeader name] isEqualToString:@"id"]);
    check([[fromHeader domain]
        isEqualToString:@"example.com"]);
    check([fromHeader isSecure]);
    check([fromHeader isHTTPOnly]);
    check([[fromHeader sameSitePolicy]
        isEqualToString:@"Strict"]);
    check([[fromHeader expiresDate]
        timeIntervalSinceNow] > 3000);
    NSArray *foreign = [NSHTTPCookie
        cookiesWithResponseHeaderFields:
        [NSDictionary dictionaryWithObject:
            @"x=1; Domain=.other.com; Path=/"
            forKey:@"Set-Cookie"]
        forURL:[NSURL URLWithString:
            @"https://sub.example.com/"]];
    check([foreign count] == 0);

    // Request header fields join pairs; empty is empty.
    NSDictionary *fields = [NSHTTPCookie
        requestHeaderFieldsWithCookies:
        [NSArray arrayWithObjects:cookie, origin, nil]];
    check([[fields objectForKey:@"Cookie"]
        isEqualToString:@"sid=abc=1; o=2"]);
    check([[NSHTTPCookie requestHeaderFieldsWithCookies:
        [NSArray array]] count] == 0);

    [_stateLabel setText:gateLabel(@"Cookie Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSHTTPCookieStorage *storage =
        [[NSHTTPCookieStorage alloc] init];
    check(storage != nil);
    check([storage isKindOfClass:
        [NSHTTPCookieStorage class]]);
    check([storage cookieAcceptPolicy] ==
        NSHTTPCookieAcceptPolicyAlways);
    check([[storage cookies] count] == 0);

    // Domain cookie reaches subdomains; host-only does
    // not; path is slash-boundary; secure needs https.
    [storage setCookie:gateCookie(@"wide", @"1",
        @".example.com", @"/app")];
    [storage setCookie:gateCookie(@"host", @"2",
        @"example.com", @"/")];
    NSHTTPCookie *secureCookie = [NSHTTPCookie
        cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"sec", NSHTTPCookieName,
            @"3", NSHTTPCookieValue,
            @".example.com", NSHTTPCookieDomain,
            @"/", NSHTTPCookiePath,
            @"TRUE", NSHTTPCookieSecure, nil]];
    [storage setCookie:secureCookie];
    check([[storage cookies] count] == 3);
    NSArray *sub = [storage cookiesForURL:
        [NSURL URLWithString:
            @"https://sub.example.com/app/page"]];
    check(gateHasCookie(sub, @"wide"));
    check(!gateHasCookie(sub, @"host"));
    check(gateHasCookie(sub, @"sec"));
    NSArray *boundary = [storage cookiesForURL:
        [NSURL URLWithString:
            @"https://example.com/apple"]];
    check(!gateHasCookie(boundary, @"wide"));
    check(gateHasCookie(boundary, @"host"));
    NSArray *plain = [storage cookiesForURL:
        [NSURL URLWithString:@"http://example.com/app"]];
    check(gateHasCookie(plain, @"wide"));
    check(!gateHasCookie(plain, @"sec"));

    // Replace by identity, then an expired set deletes.
    [storage setCookie:gateCookie(@"wide", @"new",
        @".example.com", @"/app")];
    check([[storage cookies] count] == 3);
    NSArray *replaced = [storage cookiesForURL:
        [NSURL URLWithString:
            @"https://example.com/app"]];
    BOOL sawNew = NO;
    for (NSUInteger i = 0; i < [replaced count]; i++) {
        NSHTTPCookie *c = [replaced objectAtIndex:i];
        if ([[c name] isEqualToString:@"wide"]) {
            sawNew = [[c value] isEqualToString:@"new"];
        }
    }
    check(sawNew);
    NSHTTPCookie *expired = [NSHTTPCookie
        cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"wide", NSHTTPCookieName,
            @"gone", NSHTTPCookieValue,
            @".example.com", NSHTTPCookieDomain,
            @"/app", NSHTTPCookiePath,
            [NSDate dateWithTimeIntervalSinceNow:-60],
                NSHTTPCookieExpires, nil]];
    [storage setCookie:expired];
    check([[storage cookies] count] == 2);
    check(!gateHasCookie([storage cookies], @"wide"));

    // Delete by identity through a different object.
    [storage deleteCookie:gateCookie(@"host", @"other",
        @"example.com", @"/")];
    check([[storage cookies] count] == 1);

    // Sorted by name; nil descriptors keep order.
    [storage setCookie:gateCookie(@"aaa", @"1",
        @"example.com", @"/")];
    NSArray *sorted = [storage
        sortedCookiesUsingDescriptors:
        [NSArray arrayWithObject:
            [NSSortDescriptor sortDescriptorWithKey:@"name"
                ascending:YES]]];
    check([sorted count] == 2);
    check([[[sorted objectAtIndex:0] name]
        isEqualToString:@"aaa"]);
    check([[storage sortedCookiesUsingDescriptors:nil]
        count] == 2);

    // Remove since a past date clears what was created.
    [storage removeCookiesSinceDate:
        [NSDate dateWithTimeIntervalSinceNow:-3600]];
    check([[storage cookies] count] == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSHTTPCookieStorage *storage =
        [[NSHTTPCookieStorage alloc] init];

    // Never policy rejects everything.
    [storage setCookieAcceptPolicy:
        NSHTTPCookieAcceptPolicyNever];
    check([storage cookieAcceptPolicy] ==
        NSHTTPCookieAcceptPolicyNever);
    [storage setCookie:gateCookie(@"n", @"1",
        @"example.com", @"/")];
    check([[storage cookies] count] == 0);

    // Only-from-main: third-party and nil-main rejected,
    // same-site accepted; foreign domain always rejected.
    [storage setCookieAcceptPolicy:
        NSHTTPCookieAcceptPolicyOnlyFromMainDocumentDomain];
    [storage setCookies:
        [NSArray arrayWithObject:
            gateCookie(@"tp", @"1", @".tracker.com", @"/")]
        forURL:[NSURL URLWithString:
            @"https://ads.tracker.com/"]
        mainDocumentURL:[NSURL URLWithString:
            @"https://example.com/"]];
    check([[storage cookies] count] == 0);
    [storage setCookies:
        [NSArray arrayWithObject:
            gateCookie(@"fp", @"1", @".example.com", @"/")]
        forURL:[NSURL URLWithString:
            @"https://sub.example.com/"]
        mainDocumentURL:[NSURL URLWithString:
            @"https://example.com/"]];
    check([[storage cookies] count] == 1);
    [storage setCookies:
        [NSArray arrayWithObject:
            gateCookie(@"nm", @"1", @".example.com", @"/")]
        forURL:[NSURL URLWithString:
            @"https://sub.example.com/"]
        mainDocumentURL:nil];
    check([[storage cookies] count] == 1);
    [storage setCookieAcceptPolicy:
        NSHTTPCookieAcceptPolicyAlways];
    [storage setCookies:
        [NSArray arrayWithObject:
            gateCookie(@"fd", @"1", @".other.com", @"/")]
        forURL:[NSURL URLWithString:
            @"https://example.com/"]
        mainDocumentURL:[NSURL URLWithString:
            @"https://example.com/"]];
    check([[storage cookies] count] == 1);

    // Shared is one instance; group storages are
    // distinct per identifier and stable per identifier.
    NSHTTPCookieStorage *shared =
        [NSHTTPCookieStorage sharedHTTPCookieStorage];
    check(shared != nil);
    check(shared ==
        [NSHTTPCookieStorage sharedHTTPCookieStorage]);
    NSHTTPCookieStorage *groupA = [NSHTTPCookieStorage
        sharedCookieStorageForGroupContainerIdentifier:
            @"group.gate.a"];
    NSHTTPCookieStorage *groupB = [NSHTTPCookieStorage
        sharedCookieStorageForGroupContainerIdentifier:
            @"group.gate.b"];
    check(groupA != nil);
    check(groupA != groupB);
    check(groupA != shared);
    check(groupA == [NSHTTPCookieStorage
        sharedCookieStorageForGroupContainerIdentifier:
            @"group.gate.a"]);

    // A persistent cookie in the shared storage is
    // visible through cookiesForURL:, then cleaned up.
    NSHTTPCookie *kept = [NSHTTPCookie
        cookieWithProperties:
        [NSDictionary dictionaryWithObjectsAndKeys:
            @"gatekeep", NSHTTPCookieName,
            @"1", NSHTTPCookieValue,
            @"gate.example.com", NSHTTPCookieDomain,
            @"/", NSHTTPCookiePath,
            [NSDate dateWithTimeIntervalSinceNow:86400],
                NSHTTPCookieExpires, nil]];
    [shared setCookie:kept];
    check(gateHasCookie([shared cookiesForURL:
        [NSURL URLWithString:@"https://gate.example.com/"]],
        @"gatekeep"));
    [shared deleteCookie:kept];
    check(!gateHasCookie([shared cookies], @"gatekeep"));

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCookieAppDelegate : NSObject {
    UIWindow *_window;
    GateCookieViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCookieAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCookieViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateCookieAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
