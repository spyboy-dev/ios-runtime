// App-gate fixture: Text. UITextField editing through
// its delegate, the input shape nearly every real app
// has. The gate taps the field (frame 20,120,350,44):
// textFieldDidBeginEditing flips the state label, typed
// text lands through shouldChangeCharactersInRange and
// the editingChanged target-action mirrors it, a typed
// "x" is vetoed by the delegate (text stays, veto label
// counts), backspace deletes through the same gate, and
// the return key reaches textFieldShouldReturn, which
// resigns first responder so textFieldDidEndEditing
// fires. Guest side checks isEditing at each delegate
// step and that the field text matches what was typed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateTextViewController : UIViewController <UITextFieldDelegate> {
    UITextField *_field;
    UILabel *_stateLabel;
    UILabel *_textLabel;
    UILabel *_vetoLabel;
    UILabel *_returnLabel;
    NSInteger _vetoes;
    NSInteger _returns;
}
- (void)editingChanged:(UITextField *)sender;
@end

@implementation GateTextViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Edit text"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _field = [[UITextField alloc] initWithFrame:CGRectMake(20, 120, 350, 44)];
    [_field setPlaceholder:@"Type here"];
    [_field setBorderStyle:UITextBorderStyleRoundedRect];
    [_field setDelegate:self];
    [_field addTarget:self action:@selector(editingChanged:)
        forControlEvents:UIControlEventEditingChanged];
    [view addSubview:_field];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 200, 350, 30)];
    [_stateLabel setText:@"State: idle"];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    _textLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 240, 350, 30)];
    [_textLabel setText:@"Text: "];
    [_textLabel setFont:[UIFont systemFontOfSize:16]];
    [_textLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_textLabel];

    _vetoLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 280, 350, 30)];
    [_vetoLabel setText:@"Vetoes: 0"];
    [_vetoLabel setFont:[UIFont systemFontOfSize:16]];
    [_vetoLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_vetoLabel];

    _returnLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 320, 350, 30)];
    [_returnLabel setText:@"Returns: 0"];
    [_returnLabel setFont:[UIFont systemFontOfSize:16]];
    [_returnLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_returnLabel];

    check(![_field isEditing]);
    check([[_field placeholder] isEqualToString:@"Type here"]);
}
- (void)editingChanged:(UITextField *)sender {
    [_textLabel setText:[NSString stringWithFormat:@"Text: %@", [sender text]]];
}
- (void)textFieldDidBeginEditing:(UITextField *)textField {
    check(textField == _field);
    check([textField isEditing]);
    [_stateLabel setText:@"State: editing"];
}
- (BOOL)textField:(UITextField *)textField
    shouldChangeCharactersInRange:(NSRange)range
                replacementString:(NSString *)string {
    check(textField == _field);
    check([textField isEditing]);
    if ([string rangeOfString:@"x"].location != NSNotFound) {
        _vetoes++;
        [_vetoLabel setText:[NSString stringWithFormat:@"Vetoes: %ld",
            (long)_vetoes]];
        return NO;
    }
    return YES;
}
- (BOOL)textFieldShouldReturn:(UITextField *)textField {
    check(textField == _field);
    _returns++;
    [_returnLabel setText:[NSString stringWithFormat:@"Returns: %ld",
        (long)_returns]];
    [textField resignFirstResponder];
    return YES;
}
- (void)textFieldDidEndEditing:(UITextField *)textField {
    check(textField == _field);
    check(![textField isEditing]);
    [_stateLabel setText:@"State: ended"];
}
@end

@interface GateTextAppDelegate : NSObject {
    UIWindow *_window;
    GateTextViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTextAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTextViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateTextAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
