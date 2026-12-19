// App-gate fixture: TextView. UITextView delegate and
// editing, the notes/compose shape nearly every real app
// has. gate-form and gate-search cover UITextField and
// UISearchBar editing, so UITextView begin/change/end was
// unproven end to end. The gate taps the text view (frame
// 20,120,350,160, programmatic text "Note"), types "s"
// (Notes), types "!" which shouldChange rejects with no
// didChange, deletes back to Note, taps Done to resign,
// then repeats begin/type/end once. Each delegate method
// checks sender identity and the synced text/range, and
// mirrors state plus begin/change/end counts into labels.
// Programmatic setup must stay silent: the delegate is set
// before setText:/setSelectedRange:, every count starts 0.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateTextViewViewController : UIViewController {
    UITextView *_textView;
    UILabel *_stateLabel;
    UILabel *_textLabel;
    NSInteger _beginEvents;
    NSInteger _changeEvents;
    NSInteger _endEvents;
}
- (void)done:(UIButton *)sender;
- (void)refreshState:(NSString *)state;
@end

@implementation GateTextViewViewController
- (void)refreshState:(NSString *)state {
    [_stateLabel setText:[NSString stringWithFormat:@"State: %@ (%ld/%ld/%ld)",
        state, (long)_beginEvents, (long)_changeEvents, (long)_endEvents]];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Notes"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _textView = [[UITextView alloc] initWithFrame:CGRectMake(20, 120, 350, 160)];
    [_textView setDelegate:self];
    [_textView setEditable:YES];
    [_textView setSelectable:YES];
    [_textView setFont:[UIFont systemFontOfSize:17]];
    [_textView setText:@"Note"];
    [_textView setSelectedRange:NSMakeRange(4, 0)];
    [view addSubview:_textView];

    _textLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 292, 350, 28)];
    [_textLabel setText:@"Text: Note"];
    [_textLabel setFont:[UIFont systemFontOfSize:16]];
    [_textLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_textLabel];

    UIButton *done = [UIButton buttonWithType:UIButtonTypeSystem];
    [done setFrame:CGRectMake(95, 332, 200, 50)];
    [done setTitle:@"Done" forState:UIControlStateNormal];
    [done setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [done setBackgroundColor:[UIColor systemBlueColor]];
    [done addTarget:self action:@selector(done:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:done];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 394, 350, 28)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self refreshState:@"idle"];

    check([_textView delegate] == self);
    check([_textView isEditable]);
    check([_textView isSelectable]);
    check([_textView hasText]);
    check([[_textView text] isEqualToString:@"Note"]);
    check([_textView selectedRange].location == 4);
    check([_textView selectedRange].length == 0);
}
- (void)done:(UIButton *)sender {
    check(sender != nil);
    [_textView resignFirstResponder];
}
- (BOOL)textViewShouldBeginEditing:(UITextView *)textView {
    check(textView == _textView);
    check([textView isEditable]);
    return YES;
}
- (void)textViewDidBeginEditing:(UITextView *)textView {
    check(textView == _textView);
    check([[textView text] length] > 0);
    _beginEvents++;
    [self refreshState:@"editing"];
}
- (BOOL)textViewShouldEndEditing:(UITextView *)textView {
    check(textView == _textView);
    return YES;
}
- (void)textViewDidEndEditing:(UITextView *)textView {
    check(textView == _textView);
    _endEvents++;
    [self refreshState:@"idle"];
}
- (BOOL)textView:(UITextView *)textView
    shouldChangeTextInRange:(NSRange)range
            replacementText:(NSString *)text {
    check(textView == _textView);
    check(text != nil);
    check(range.location + range.length <= [[textView text] length]);
    return ![text isEqualToString:@"!"];
}
- (void)textViewDidChange:(UITextView *)textView {
    check(textView == _textView);
    check([textView selectedRange].location == [[textView text] length]);
    check([textView selectedRange].length == 0);
    _changeEvents++;
    [_textLabel setText:[NSString stringWithFormat:@"Text: %@", [textView text]]];
    [self refreshState:@"editing"];
}
@end

@interface GateTextViewAppDelegate : NSObject {
    UIWindow *_window;
    GateTextViewViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTextViewAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTextViewViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateTextViewAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
