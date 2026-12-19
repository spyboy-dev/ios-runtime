// App-gate fixture: ImageView. A UIImageView, the shape
// every real app shows photos and icons through. A solid
// red 10x10 PNG (imageWithData:) in a 350x100 frame at
// 20,140: aspectFit centers a 100x100 square (white
// sides), scaleToFill stretches red edge to edge, center
// draws the image at natural size, and highlighted swaps
// in a solid blue PNG until cleared. Guest side checks
// defaults, image/highlighted identity, intrinsic size,
// contentMode and animation state round-trips, and sender
// identity; the host checks the exact label plus the
// red/blue/white pixels each mode must produce.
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

// Solid 10x10 RGBA PNGs.
static const unsigned char kRedPNG[] = {
    137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,10,
    0,0,0,10,8,6,0,0,0,141,50,207,189,0,0,0,20,73,68,65,84,
    120,156,99,248,207,192,240,159,24,204,48,170,144,190,10,1,
    146,195,199,57,171,58,252,177,0,0,0,0,73,69,78,68,174,66,
    96,130
};
static const unsigned char kBluePNG[] = {
    137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,10,
    0,0,0,10,8,6,0,0,0,141,50,207,189,0,0,0,19,73,68,65,84,
    120,156,99,96,96,248,255,159,56,60,170,144,174,10,1,203,
    124,199,57,87,3,133,235,0,0,0,0,73,69,78,68,174,66,96,130
};

@interface GateImageViewController : UIViewController {
    UIImageView *_imageView;
    UIImage *_red;
    UIImage *_blue;
    UILabel *_stateLabel;
    UIButton *_fillButton;
    UIButton *_centerButton;
    UIButton *_highButton;
    UIButton *_fitButton;
}
- (void)fillTapped:(UIButton *)sender;
- (void)centerTapped:(UIButton *)sender;
- (void)highTapped:(UIButton *)sender;
- (void)fitTapped:(UIButton *)sender;
- (void)updateLabel:(NSString *)mode;
@end

@implementation GateImageViewController
- (void)updateLabel:(NSString *)mode {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Image: %@ %@ F:%ld@%ld", mode,
        [_imageView isHighlighted] ? @"blue" : @"red",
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
    [title setText:@"ImageView"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _red = [UIImage imageWithData:
        [NSData dataWithBytes:kRedPNG length:sizeof(kRedPNG)]];
    _blue = [UIImage imageWithData:
        [NSData dataWithBytes:kBluePNG length:sizeof(kBluePNG)]];
    check(_red != nil && _blue != nil);
    check([_red size].width == 10 && [_red size].height == 10);
    check([_blue size].width == 10 && [_blue size].height == 10);
    check([_red scale] == 1);

    // initWithImage: sizes the frame to the image.
    UIImageView *sized = [[UIImageView alloc] initWithImage:_red];
    CGRect sizedFrame = [sized frame];
    check(sizedFrame.origin.x == 0 && sizedFrame.origin.y == 0 &&
          sizedFrame.size.width == 10 && sizedFrame.size.height == 10);
    check([sized image] == _red);
    check(![sized isUserInteractionEnabled]);
    check(![sized isHighlighted]);
    check([sized highlightedImage] == nil);
    check([sized animationImages] == nil);
    check([sized animationDuration] == 0);
    check([sized animationRepeatCount] == 0);
    check(![sized isAnimating]);
    check([sized contentMode] == UIViewContentModeScaleToFill);
    CGSize intrinsic = [sized intrinsicContentSize];
    check(intrinsic.width == 10 && intrinsic.height == 10);
    CGSize fits = [sized sizeThatFits:CGSizeMake(100, 100)];
    check(fits.width == 10 && fits.height == 10);

    // initWithImage:highlightedImage: keeps both identities.
    UIImageView *pair = [[UIImageView alloc] initWithImage:_red
        highlightedImage:_blue];
    check([pair image] == _red);
    check([pair highlightedImage] == _blue);
    check(![pair isHighlighted]);

    _imageView = [[UIImageView alloc]
        initWithFrame:CGRectMake(20, 140, 350, 100)];
    [_imageView setImage:_red];
    check([_imageView image] == _red);
    [_imageView setHighlightedImage:_blue];
    check([_imageView highlightedImage] == _blue);
    // Clearing and restoring the image round-trips.
    [_imageView setImage:nil];
    check([_imageView image] == nil);
    [_imageView setImage:_red];
    check([_imageView image] == _red);
    // Animation state round-trips on the guest side.
    [_imageView setAnimationImages:
        [NSArray arrayWithObjects:_red, _blue, nil]];
    check([[_imageView animationImages] count] == 2);
    check([[_imageView animationImages] objectAtIndex:0] == _red);
    check([[_imageView animationImages] objectAtIndex:1] == _blue);
    [_imageView setAnimationDuration:2];
    check([_imageView animationDuration] == 2);
    [_imageView setAnimationRepeatCount:3];
    check([_imageView animationRepeatCount] == 3);
    [_imageView startAnimating];
    check([_imageView isAnimating]);
    [_imageView stopAnimating];
    check(![_imageView isAnimating]);
    [_imageView setAnimationImages:nil];
    check([_imageView animationImages] == nil);

    [_imageView setContentMode:UIViewContentModeScaleAspectFit];
    check([_imageView contentMode] == UIViewContentModeScaleAspectFit);
    [view addSubview:_imageView];

    _fillButton = [self buttonWithTitle:@"Fill" x:20
        action:@selector(fillTapped:) inView:view];
    _centerButton = [self buttonWithTitle:@"Center" x:110
        action:@selector(centerTapped:) inView:view];
    _highButton = [self buttonWithTitle:@"High" x:200
        action:@selector(highTapped:) inView:view];
    _fitButton = [self buttonWithTitle:@"Fit" x:290
        action:@selector(fitTapped:) inView:view];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 640, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel:@"fit"];
}
- (void)fillTapped:(UIButton *)sender {
    check(sender == _fillButton);
    [_imageView setContentMode:UIViewContentModeScaleToFill];
    check([_imageView contentMode] == UIViewContentModeScaleToFill);
    check(![_imageView isHighlighted]);
    [self updateLabel:@"fill"];
}
- (void)centerTapped:(UIButton *)sender {
    check(sender == _centerButton);
    [_imageView setContentMode:UIViewContentModeCenter];
    check([_imageView contentMode] == UIViewContentModeCenter);
    [self updateLabel:@"center"];
}
- (void)highTapped:(UIButton *)sender {
    check(sender == _highButton);
    [_imageView setContentMode:UIViewContentModeScaleAspectFit];
    [_imageView setHighlighted:YES];
    check([_imageView isHighlighted]);
    check([_imageView image] == _red);
    check([_imageView highlightedImage] == _blue);
    [self updateLabel:@"fit"];
}
- (void)fitTapped:(UIButton *)sender {
    check(sender == _fitButton);
    [_imageView setHighlighted:NO];
    check(![_imageView isHighlighted]);
    [_imageView setContentMode:UIViewContentModeScaleAspectFit];
    check([_imageView contentMode] == UIViewContentModeScaleAspectFit);
    [self updateLabel:@"fit"];
}
@end

@interface GateImageAppDelegate : NSObject {
    UIWindow *_window;
    GateImageViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateImageAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateImageViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateImageAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
