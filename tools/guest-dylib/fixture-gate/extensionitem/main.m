// App-gate fixture: NSExtensionItem edges. Attributed
// title/content text, attachments and userInfo are real
// values held in this guest process only; nil clears a
// property. No extension host or share-sheet service
// here, none faked, so items are only constructed
// in-process. Labels plus swatch pixels (red ready,
// green run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSAttributedString : NSObject
+ (NSAttributedString *)attributedStringWithString:
    (NSString *)string;
- (NSString *)string;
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

@interface GateExtensionItemViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSExtensionItem *_item;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateExtensionItemViewController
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
    [title setText:@"NSExtensionItem"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    _item = [[NSExtensionItem alloc] init];
    check(_item != nil);
    check([_item isKindOfClass:[NSExtensionItem class]]);
    check([_item isKindOfClass:[NSObject class]]);
    check([NSExtensionItem supportsSecureCoding]);
    check([_item attributedTitle] == nil);
    check([_item attributedContentText] == nil);
    check([_item attachments] == nil);
    check([_item userInfo] == nil);

    [_stateLabel setText:gateLabel(@"Item Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSAttributedString *title = [NSAttributedString
        attributedStringWithString:@"Gate Title"];
    [_item setAttributedTitle:title];
    check([_item attributedTitle] == title);
    check([[[_item attributedTitle] string]
        isEqualToString:@"Gate Title"]);
    NSAttributedString *content = [NSAttributedString
        attributedStringWithString:@"Gate Content"];
    [_item setAttributedContentText:content];
    check([_item attributedContentText] == content);
    NSItemProvider *provider = [[NSItemProvider alloc]
        initWithObject:@"Gate Attachment"];
    NSArray *attachments = [NSArray arrayWithObject:provider];
    [_item setAttachments:attachments];
    check([_item attachments] == attachments);
    check([[_item attachments] count] == 1);
    check([[_item attachments] objectAtIndex:0] == provider);
    NSDictionary *info = [NSDictionary
        dictionaryWithObject:@"gate" forKey:@"source"];
    [_item setUserInfo:info];
    check([_item userInfo] == info);
    check([[[_item userInfo] objectForKey:@"source"]
        isEqualToString:@"gate"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy carries the held values and compares equal.
    NSExtensionItem *copy = [_item copy];
    check(copy != nil && copy != _item);
    check([copy isEqual:_item]);
    check([copy attributedTitle] == [_item attributedTitle]);
    check([[copy attachments] count] == 1);
    // Nil clears each property on the copy only.
    [copy setAttributedTitle:nil];
    [copy setAttributedContentText:nil];
    [copy setAttachments:nil];
    [copy setUserInfo:nil];
    check([copy attributedTitle] == nil);
    check([copy attachments] == nil);
    check([copy userInfo] == nil);
    check(![copy isEqual:_item]);
    check([_item attributedTitle] != nil);
    // A fresh item is empty and unequal.
    NSExtensionItem *fresh = [[NSExtensionItem alloc] init];
    check([fresh attributedTitle] == nil);
    check(![fresh isEqual:_item]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateExtensionItemAppDelegate : NSObject {
    UIWindow *_window;
    GateExtensionItemViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateExtensionItemAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateExtensionItemViewController alloc] init];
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
                [GateExtensionItemAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
