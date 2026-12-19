// App-gate fixture: Pasteboard. UIPasteboard, the copy /
// paste surface every real app touches. The general
// pasteboard starts empty (red swatch); Copy puts
// "gate-clip" on it as public.utf8-plain-text (green);
// Paste reads it back without bumping changeCount; Multi
// replaces it with typed items plus an addItems append
// (blue); Clear round-trips an image, then setString:nil
// empties it (red). Guest side checks singleton identity,
// named/unique pasteboards, typed data/value access,
// item sets, strings/images, exact changeCount deltas,
// and sender identity; the host checks the exact label
// plus the swatch pixel.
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

static BOOL dataEquals(NSData *data, const char *bytes, NSUInteger length) {
    if (!data || [data length] != length) {
        return NO;
    }
    const char *actual = (const char *)[data bytes];
    for (NSUInteger i = 0; i < length; i++) {
        if (actual[i] != bytes[i]) {
            return NO;
        }
    }
    return YES;
}

@interface GatePasteboardViewController : UIViewController {
    UIPasteboard *_board;
    NSInteger _baseChangeCount;
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_copyButton;
    UIButton *_pasteButton;
    UIButton *_multiButton;
    UIButton *_clearButton;
}
- (void)copyTapped:(UIButton *)sender;
- (void)pasteTapped:(UIButton *)sender;
- (void)multiTapped:(UIButton *)sender;
- (void)clearTapped:(UIButton *)sender;
- (void)updateLabel:(NSString *)state color:(UIColor *)color;
@end

@implementation GatePasteboardViewController
- (void)updateLabel:(NSString *)state color:(UIColor *)color {
    [_swatch setBackgroundColor:color];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Paste: %@ CC:%ld F:%ld@%ld", state,
        (long)([_board changeCount] - _baseChangeCount),
        (long)g_failures, (long)g_first_fail]];
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 560, 80, 50)];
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
    [title setText:@"Pasteboard"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 140, 350, 80)];
    [view addSubview:_swatch];
    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 240, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    _board = [UIPasteboard generalPasteboard];
    check(_board != nil);
    check([UIPasteboard generalPasteboard] == _board);
    check([[_board name] isEqualToString:UIPasteboardNameGeneral]);
    check([_board isPersistent]);
    check([_board string] == nil);
    check(![_board hasStrings]);
    check(![_board hasImages]);
    check(![_board hasURLs]);
    check([_board numberOfItems] == 0);
    check([[_board pasteboardTypes] count] == 0);
    check([[_board items] count] == 0);
    _baseChangeCount = [_board changeCount];

    // Named pasteboards are independent of the general one.
    check([UIPasteboard pasteboardWithName:@"com.example.gate.board"
                                    create:NO] == nil);
    UIPasteboard *named =
        [UIPasteboard pasteboardWithName:@"com.example.gate.board"
                                  create:YES];
    check(named != nil && named != _board);
    check([UIPasteboard pasteboardWithName:@"com.example.gate.board"
                                    create:NO] == named);
    check(![named isPersistent]);
    [named setPersistent:YES];
    check([named isPersistent]);
    [named setString:@"named-only"];
    check([[named string] isEqualToString:@"named-only"]);
    check([named changeCount] == 1);
    check([_board string] == nil);
    [UIPasteboard removePasteboardWithName:@"com.example.gate.board"];
    check([UIPasteboard pasteboardWithName:@"com.example.gate.board"
                                    create:NO] == nil);

    UIPasteboard *unique1 = [UIPasteboard pasteboardWithUniqueName];
    UIPasteboard *unique2 = [UIPasteboard pasteboardWithUniqueName];
    check(unique1 != nil && unique2 != nil && unique1 != unique2);
    check(![[unique1 name] isEqualToString:[unique2 name]]);
    [UIPasteboard removePasteboardWithName:[unique1 name]];
    [UIPasteboard removePasteboardWithName:[unique2 name]];

    // NSIndexSet, the itemSet currency.
    NSIndexSet *single = [NSIndexSet indexSetWithIndex:2];
    check([single count] == 1);
    check([single containsIndex:2] && ![single containsIndex:0]);
    check([single firstIndex] == 2 && [single lastIndex] == 2);
    NSMutableIndexSet *mutable = [NSMutableIndexSet indexSet];
    [mutable addIndex:5];
    [mutable addIndex:0];
    [mutable addIndex:5];
    check([mutable count] == 2);
    check([mutable firstIndex] == 0 && [mutable lastIndex] == 5);
    check([mutable indexGreaterThanIndex:0] == 5);
    check([mutable indexGreaterThanIndex:5] == NSNotFound);
    [mutable removeIndex:0];
    check([mutable count] == 1 && [mutable firstIndex] == 5);

    _copyButton = [self buttonWithTitle:@"Copy" x:20
        action:@selector(copyTapped:) inView:view];
    _pasteButton = [self buttonWithTitle:@"Paste" x:110
        action:@selector(pasteTapped:) inView:view];
    _multiButton = [self buttonWithTitle:@"Multi" x:200
        action:@selector(multiTapped:) inView:view];
    _clearButton = [self buttonWithTitle:@"Clear" x:290
        action:@selector(clearTapped:) inView:view];
    [self updateLabel:@"empty" color:[UIColor redColor]];
}
- (void)copyTapped:(UIButton *)sender {
    check(sender == _copyButton);
    [_board setString:@"gate-clip"];
    check([[_board string] isEqualToString:@"gate-clip"]);
    check([_board hasStrings]);
    check(![_board hasImages]);
    check([_board containsPasteboardTypes:
        [NSArray arrayWithObject:@"public.utf8-plain-text"]]);
    check(![_board containsPasteboardTypes:
        [NSArray arrayWithObject:@"public.png"]]);
    check(dataEquals([_board dataForPasteboardType:
        @"public.utf8-plain-text"], "gate-clip", 9));
    check([[_board valueForPasteboardType:@"public.utf8-plain-text"]
        isEqualToString:@"gate-clip"]);
    check([_board numberOfItems] == 1);
    check([[_board items] count] == 1);
    check([[_board strings] count] == 1);
    check([[[_board strings] objectAtIndex:0]
        isEqualToString:@"gate-clip"]);
    check([_board changeCount] == _baseChangeCount + 1);
    [self updateLabel:@"copied" color:[UIColor greenColor]];
}
- (void)pasteTapped:(UIButton *)sender {
    check(sender == _pasteButton);
    NSString *pasted = [_board string];
    check([pasted isEqualToString:@"gate-clip"]);
    check([_board changeCount] == _baseChangeCount + 1);
    [self updateLabel:pasted color:[UIColor greenColor]];
}
- (void)multiTapped:(UIButton *)sender {
    check(sender == _multiButton);
    NSData *custom = [NSData dataWithBytes:"xy" length:2];
    NSDictionary *first = [NSDictionary dictionaryWithObjectsAndKeys:
        @"one", @"public.utf8-plain-text",
        custom, @"com.example.gate", nil];
    NSDictionary *second = [NSDictionary dictionaryWithObject:@"two"
        forKey:@"public.utf8-plain-text"];
    [_board setItems:[NSArray arrayWithObjects:first, second, nil]];
    check([_board numberOfItems] == 2);
    check([[_board string] isEqualToString:@"one"]);
    check([[_board strings] count] == 2);
    check([[[_board strings] objectAtIndex:1] isEqualToString:@"two"]);
    check([_board containsPasteboardTypes:
        [NSArray arrayWithObject:@"com.example.gate"]]);
    check(dataEquals([_board dataForPasteboardType:@"com.example.gate"],
        "xy", 2));
    NSIndexSet *customSet = [_board itemSetWithPasteboardTypes:
        [NSArray arrayWithObject:@"com.example.gate"]];
    check([customSet count] == 1 && [customSet firstIndex] == 0);
    NSIndexSet *stringSet = [_board itemSetWithPasteboardTypes:
        [NSArray arrayWithObject:@"public.utf8-plain-text"]];
    check([stringSet count] == 2);
    NSArray *values = [_board valuesForPasteboardType:
        @"public.utf8-plain-text" inItemSet:stringSet];
    check([values count] == 2);
    check([[values objectAtIndex:0] isEqualToString:@"one"]);
    check([[values objectAtIndex:1] isEqualToString:@"two"]);
    NSArray *datas = [_board dataForPasteboardType:
        @"public.utf8-plain-text" inItemSet:stringSet];
    check([datas count] == 2);
    check(dataEquals([datas objectAtIndex:1], "two", 3));
    [_board addItems:[NSArray arrayWithObject:
        [NSDictionary dictionaryWithObject:@"three"
            forKey:@"public.utf8-plain-text"]]];
    check([_board numberOfItems] == 3);
    check([[_board strings] count] == 3);
    check([_board changeCount] == _baseChangeCount + 3);
    [self updateLabel:@"3 items" color:[UIColor blueColor]];
}
- (void)clearTapped:(UIButton *)sender {
    check(sender == _clearButton);
    UIImage *image = [UIImage systemImageNamed:@"star.fill"];
    check(image != nil);
    [_board setImage:image];
    check([_board hasImages]);
    check(![_board hasStrings]);
    check([_board image] == image);
    check([[_board images] count] == 1);
    check([_board string] == nil);
    [_board setString:nil];
    check([_board numberOfItems] == 0);
    check(![_board hasImages] && ![_board hasStrings]);
    check([_board image] == nil);
    check([_board changeCount] == _baseChangeCount + 5);
    [self updateLabel:@"empty" color:[UIColor redColor]];
}
@end

@interface GatePasteboardAppDelegate : NSObject {
    UIWindow *_window;
    GatePasteboardViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePasteboardAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePasteboardViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GatePasteboardAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
