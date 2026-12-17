// Utility sample: Todo checklist. Add task appends a row
// label and bumps the count; the gate taps Add task and
// expects "Tasks: 3" plus the appended row.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface TodoViewController : UIViewController {
    UILabel *_countLabel;
    NSMutableArray *_tasks;
    UIView *_hostView;
}
- (void)addTask:(UIButton *)sender;
@end

@implementation TodoViewController
- (void)addRow:(NSString *)text at:(NSInteger)index {
    UILabel *row = [[UILabel alloc]
        initWithFrame:CGRectMake(40, 220 + index * 44, 310, 36)];
    [row setText:text];
    [row setFont:[UIFont systemFontOfSize:20]];
    [_hostView addSubview:row];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    _hostView = [self view];
    [_hostView setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Todo"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [_hostView addSubview:title];
    _tasks = [[NSMutableArray alloc] init];
    [_tasks addObject:@"Wake up"];
    [_tasks addObject:@"Ship it"];
    _countLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 40)];
    [_countLabel setText:[NSString stringWithFormat:@"Tasks: %ld",
        (long)[_tasks count]]];
    [_countLabel setFont:[UIFont boldSystemFontOfSize:24]];
    [_countLabel setTextAlignment:NSTextAlignmentCenter];
    [_countLabel setTextColor:[UIColor systemBlueColor]];
    [_hostView addSubview:_countLabel];
    NSInteger i;
    for (i = 0; i < (NSInteger)[_tasks count]; i++) {
        [self addRow:[_tasks objectAtIndex:i] at:i];
    }
    UIButton *add = [UIButton buttonWithType:UIButtonTypeSystem];
    [add setFrame:CGRectMake(95, 560, 200, 50)];
    [add setTitle:@"Add task" forState:UIControlStateNormal];
    [add setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [add setBackgroundColor:[UIColor systemBlueColor]];
    [add addTarget:self action:@selector(addTask:)
        forControlEvents:UIControlEventTouchUpInside];
    [_hostView addSubview:add];
    check([_countLabel superview] == _hostView);
}
- (void)addTask:(UIButton *)sender {
    [_tasks addObject:@"Buy milk"];
    [self addRow:@"Buy milk" at:(NSInteger)[_tasks count] - 1];
    [_countLabel setText:[NSString stringWithFormat:@"Tasks: %ld",
        (long)[_tasks count]]];
}
@end

@interface TodoAppDelegate : NSObject {
    UIWindow *_window;
    TodoViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation TodoAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[TodoViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([TodoAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
