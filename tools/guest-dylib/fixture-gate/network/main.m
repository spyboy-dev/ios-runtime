// App-gate fixture: Network. Fetch button runs a real
// loopback TCP round trip (listen/connect/accept/send/
// recv through guest sockets), parses the JSON body with
// NSJSONSerialization, and shows the status field.
#import "GuestUIKit.h"

@class UIApplication;
@class NSError;
@class NSData;
NSString *NSStringFromClass(Class aClass);

@interface NSJSONSerialization : NSObject
+ (id)JSONObjectWithData:(NSData *)data options:(NSUInteger)opt error:(NSError **)error;
@end

typedef unsigned int socklen_t;
typedef unsigned short uint16_t;
typedef unsigned int uint32_t;
typedef unsigned char uint8_t;
typedef long ssize_t;

struct sockaddr_in {
    uint8_t sin_len;
    uint8_t sin_family;
    uint16_t sin_port;
    uint32_t sin_addr;
    char sin_zero[8];
};
struct sockaddr {
    uint8_t sa_len;
    uint8_t sa_family;
    char sa_data[14];
};

extern int socket(int domain, int type, int protocol);
extern int bind(int fd, const struct sockaddr *addr, socklen_t len);
extern int listen(int fd, int backlog);
extern int accept(int fd, struct sockaddr *addr, socklen_t *len);
extern int connect(int fd, const struct sockaddr *addr, socklen_t len);
extern int getsockname(int fd, struct sockaddr *addr, socklen_t *len);
extern ssize_t send(int fd, const void *buf, unsigned long n, int flags);
extern ssize_t recv(int fd, void *buf, unsigned long n, int flags);
extern int close(int fd);
extern void *memset(void *dst, int v, unsigned long n);
extern unsigned long strlen(const char *s);
extern int snprintf(char *buf, unsigned long n, const char *fmt, ...);
extern char *strstr(const char *haystack, const char *needle);

@interface NSString (GateNetwork)
- (NSData *)dataUsingEncoding:(NSUInteger)encoding;
@end
#define NSUTF8StringEncoding 4

#define AF_INET 2
#define SOCK_STREAM 1

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

// One blocking loopback round trip. Returns the response
// body as a string, or nil on any socket failure.
static NSString *fetch_loopback_json(void) {
    int listener = socket(AF_INET, SOCK_STREAM, 0);
    if (listener < 0) return nil;
    struct sockaddr_in any;
    memset(&any, 0, sizeof(any));
    any.sin_len = sizeof(any);
    any.sin_family = AF_INET;
    any.sin_port = 0;
    any.sin_addr = 0x0100007f; // 127.0.0.1 network order
    if (bind(listener, (struct sockaddr *)&any, sizeof(any)) != 0) return nil;
    if (listen(listener, 4) != 0) return nil;
    struct sockaddr_in bound;
    socklen_t blen = sizeof(bound);
    memset(&bound, 0, sizeof(bound));
    if (getsockname(listener, (struct sockaddr *)&bound, &blen) != 0) return nil;

    int client = socket(AF_INET, SOCK_STREAM, 0);
    if (client < 0) return nil;
    struct sockaddr_in dst;
    memset(&dst, 0, sizeof(dst));
    dst.sin_len = sizeof(dst);
    dst.sin_family = AF_INET;
    dst.sin_port = bound.sin_port;
    dst.sin_addr = 0x0100007f;
    if (connect(client, (struct sockaddr *)&dst, sizeof(dst)) != 0) return nil;

    int server = accept(listener, (struct sockaddr *)0, (socklen_t *)0);
    if (server < 0) return nil;

    const char *request = "GET /status HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
    if (send(client, request, strlen(request), 0) < 0) return nil;
    char reqbuf[256];
    if (recv(server, reqbuf, sizeof(reqbuf) - 1, 0) <= 0) return nil;

    const char *body = "{\"status\":\"gate-ok\",\"count\":3}";
    char response[512];
    int written = snprintf(response, sizeof(response),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n"
        "Content-Length: %lu\r\n\r\n%s",
        strlen(body), body);
    if (written <= 0) return nil;
    if (send(server, response, (unsigned long)written, 0) < 0) return nil;

    char buf[1024];
    ssize_t n = recv(client, buf, sizeof(buf) - 1, 0);
    close(server);
    close(client);
    close(listener);
    if (n <= 0) return nil;
    buf[n] = 0;

    // Body follows the blank line.
    const char *sep = strstr(buf, "\r\n\r\n");
    if (!sep) return nil;
    return [NSString stringWithUTF8String:sep + 4];
}

@interface GateNetworkViewController : UIViewController {
    UILabel *_statusLabel;
}
- (void)fetch:(UIButton *)sender;
@end

@implementation GateNetworkViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Network"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    UIButton *fetch = [UIButton buttonWithType:UIButtonTypeSystem];
    [fetch setFrame:CGRectMake(95, 200, 200, 50)];
    [fetch setTitle:@"Fetch" forState:UIControlStateNormal];
    [fetch setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [fetch setBackgroundColor:[UIColor systemBlueColor]];
    [fetch addTarget:self action:@selector(fetch:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:fetch];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 300, 350, 30)];
    [_statusLabel setText:@"Not fetched"];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];
}
- (void)fetch:(UIButton *)sender {
    NSString *body = fetch_loopback_json();
    check(body != nil);
    if (!body) {
        [_statusLabel setText:@"Fetch failed"];
        return;
    }
    NSData *data = [body dataUsingEncoding:NSUTF8StringEncoding];
    NSError *error = nil;
    id parsed = [NSJSONSerialization JSONObjectWithData:data options:0 error:&error];
    check([parsed isKindOfClass:[NSDictionary class]]);
    NSString *status = [parsed objectForKey:@"status"];
    check([status isEqualToString:@"gate-ok"]);
    [_statusLabel setText:[NSString stringWithFormat:@"Fetched: %@", status]];
}
@end

@interface GateNetworkAppDelegate : NSObject {
    UIWindow *_window;
    GateNetworkViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNetworkAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateNetworkViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateNetworkAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
