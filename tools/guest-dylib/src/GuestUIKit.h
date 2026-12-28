// GuestUIKit: slice 1 of the guest UIKit dylib. These
// classes are implemented in guest code (GuestUIKit.m) and
// ship as a real arm64 Mach-O dylib in the guest system
// image at /System/Library/Frameworks/UIKit.framework, so
// guest apps bind their UIKit imports into guest code and
// covered selectors run as guest IMPs.
//
// State lives in the guest objects. Presentation (rendering,
// hit-testing, touch delivery) stays host-side on a mirror
// tree: every guest mutation calls an IOSGuest* bridge
// function that applies the same change to the mirror view.
// The bridge calls are C functions, not message dispatches,
// so the covered selectors count as guest-served.
#ifndef GUEST_UIKIT_H
#define GUEST_UIKIT_H

#import "GuestFoundation.h"
#include <CoreGraphics/CGGeometry.h>

typedef struct UIEdgeInsets {
    CGFloat top;
    CGFloat left;
    CGFloat bottom;
    CGFloat right;
} UIEdgeInsets;

static inline UIEdgeInsets UIEdgeInsetsMake(CGFloat top, CGFloat left,
                                            CGFloat bottom, CGFloat right) {
    UIEdgeInsets insets = {top, left, bottom, right};
    return insets;
}

typedef struct NSDirectionalEdgeInsets {
    CGFloat top;
    CGFloat leading;
    CGFloat bottom;
    CGFloat trailing;
} NSDirectionalEdgeInsets;

static inline NSDirectionalEdgeInsets NSDirectionalEdgeInsetsMake(
    CGFloat top, CGFloat leading, CGFloat bottom, CGFloat trailing) {
    NSDirectionalEdgeInsets insets = {top, leading, bottom, trailing};
    return insets;
}

typedef struct CGAffineTransform {
    CGFloat a;
    CGFloat b;
    CGFloat c;
    CGFloat d;
    CGFloat tx;
    CGFloat ty;
} CGAffineTransform;

static inline CGAffineTransform CGAffineTransformMake(CGFloat a, CGFloat b,
                                                      CGFloat c, CGFloat d,
                                                      CGFloat tx, CGFloat ty) {
    CGAffineTransform transform = {a, b, c, d, tx, ty};
    return transform;
}

#define CGAffineTransformIdentity CGAffineTransformMake(1, 0, 0, 1, 0, 0)

typedef NSInteger NSTextAlignment;
enum {
    NSTextAlignmentLeft = 0,
    NSTextAlignmentCenter = 1,
    NSTextAlignmentRight = 2,
    NSTextAlignmentJustified = 3,
    NSTextAlignmentNatural = 4,
};

typedef NSInteger NSLineBreakMode;
enum {
    NSLineBreakByWordWrapping = 0,
    NSLineBreakByCharWrapping = 1,
    NSLineBreakByClipping = 2,
    NSLineBreakByTruncatingHead = 3,
    NSLineBreakByTruncatingTail = 4,
    NSLineBreakByTruncatingMiddle = 5,
};

typedef NSUInteger UIControlState;
enum {
    UIControlStateNormal = 0,
    UIControlStateHighlighted = 1,
    UIControlStateDisabled = 2,
    UIControlStateSelected = 4,
    UIControlStateFocused = 8,
};

typedef NSUInteger UIControlEvents;
enum {
    UIControlEventTouchDown = 1 << 0,
    UIControlEventTouchDownRepeat = 1 << 1,
    UIControlEventTouchDragInside = 1 << 2,
    UIControlEventTouchDragOutside = 1 << 3,
    UIControlEventTouchDragEnter = 1 << 4,
    UIControlEventTouchDragExit = 1 << 5,
    UIControlEventTouchUpInside = 1 << 6,
    UIControlEventTouchUpOutside = 1 << 7,
    UIControlEventTouchCancel = 1 << 8,
    UIControlEventValueChanged = 1 << 12,
    UIControlEventEditingDidBegin = 1 << 16,
    UIControlEventEditingChanged = 1 << 17,
    UIControlEventEditingDidEnd = 1 << 18,
    UIControlEventEditingDidEndOnExit = 1 << 19,
    UIControlEventAllTouchEvents = 0x00000fff,
    UIControlEventAllEditingEvents = 0x000f0000,
    UIControlEventAllEvents = 0xffffffff,
};

typedef NSInteger UIControlContentHorizontalAlignment;
enum {
    UIControlContentHorizontalAlignmentCenter = 0,
    UIControlContentHorizontalAlignmentLeft = 1,
    UIControlContentHorizontalAlignmentRight = 2,
    UIControlContentHorizontalAlignmentFill = 3,
    UIControlContentHorizontalAlignmentLeading = 4,
    UIControlContentHorizontalAlignmentTrailing = 5,
};

typedef NSInteger UIControlContentVerticalAlignment;
enum {
    UIControlContentVerticalAlignmentCenter = 0,
    UIControlContentVerticalAlignmentTop = 1,
    UIControlContentVerticalAlignmentBottom = 2,
    UIControlContentVerticalAlignmentFill = 3,
};

typedef NSInteger UIButtonType;
enum {
    UIButtonTypeCustom = 0,
    UIButtonTypeSystem = 1,
    UIButtonTypeDetailDisclosure = 2,
    UIButtonTypeInfoLight = 3,
    UIButtonTypeInfoDark = 4,
    UIButtonTypeContactAdd = 5,
    UIButtonTypeRoundedRect = 1,
};

typedef NSInteger UIButtonConfigurationCornerStyle;
enum {
    UIButtonConfigurationCornerStyleDynamic = 0,
    UIButtonConfigurationCornerStyleFixed = 1,
    UIButtonConfigurationCornerStyleSmall = 2,
    UIButtonConfigurationCornerStyleMedium = 3,
    UIButtonConfigurationCornerStyleLarge = 4,
    UIButtonConfigurationCornerStyleCapsule = 5,
};

typedef NSInteger UIButtonConfigurationSize;
enum {
    UIButtonConfigurationSizeMini = 0,
    UIButtonConfigurationSizeSmall = 1,
    UIButtonConfigurationSizeMedium = 2,
    UIButtonConfigurationSizeLarge = 3,
};

typedef NSInteger UIViewContentMode;
enum {
    UIViewContentModeScaleToFill = 0,
    UIViewContentModeScaleAspectFit = 1,
    UIViewContentModeScaleAspectFill = 2,
    UIViewContentModeRedraw = 3,
    UIViewContentModeCenter = 4,
    UIViewContentModeTop = 5,
    UIViewContentModeBottom = 6,
    UIViewContentModeLeft = 7,
    UIViewContentModeRight = 8,
    UIViewContentModeTopLeft = 9,
    UIViewContentModeTopRight = 10,
    UIViewContentModeBottomLeft = 11,
    UIViewContentModeBottomRight = 12,
};

enum {
    UISegmentedControlNoSegment = -1,
};
enum {
    UIProgressViewStyleDefault = 0,
    UIProgressViewStyleBar = 1,
};
enum {
    UIActivityIndicatorViewStyleLarge = 101,
    UIActivityIndicatorViewStyleWhiteLarge = 0,
    UIActivityIndicatorViewStyleWhite = 1,
    UIActivityIndicatorViewStyleGray = 2,
    UIActivityIndicatorViewStyleMedium = 100,
};
enum {
    UITextBorderStyleNone = 0,
    UITextBorderStyleLine = 1,
    UITextBorderStyleBezel = 2,
    UITextBorderStyleRoundedRect = 3,
};
enum {
    UITextFieldViewModeNever = 0,
    UITextFieldViewModeWhileEditing = 1,
    UITextFieldViewModeUnlessEditing = 2,
    UITextFieldViewModeAlways = 3,
};
enum {
    UIKeyboardTypeDefault = 0,
    UIKeyboardTypeASCIICapable = 1,
    UIKeyboardTypeNumbersAndPunctuation = 2,
    UIKeyboardTypeURL = 3,
    UIKeyboardTypeNumberPad = 4,
    UIKeyboardTypePhonePad = 5,
    UIKeyboardTypeNamePhonePad = 6,
    UIKeyboardTypeEmailAddress = 7,
    UIKeyboardTypeDecimalPad = 8,
    UIKeyboardTypeTwitter = 9,
    UIKeyboardTypeWebSearch = 10,
};
enum {
    UIReturnKeyDefault = 0,
    UIReturnKeyGo = 1,
    UIReturnKeyGoogle = 2,
    UIReturnKeyJoin = 3,
    UIReturnKeyNext = 4,
    UIReturnKeyRoute = 5,
    UIReturnKeySearch = 6,
    UIReturnKeySend = 7,
    UIReturnKeyYahoo = 8,
    UIReturnKeyDone = 9,
    UIReturnKeyEmergencyCall = 10,
    UIReturnKeyContinue = 11,
};
enum {
    UITextAutocapitalizationTypeNone = 0,
    UITextAutocapitalizationTypeWords = 1,
    UITextAutocapitalizationTypeSentences = 2,
    UITextAutocapitalizationTypeAllCharacters = 3,
};
enum {
    UITextAutocorrectionTypeDefault = 0,
    UITextAutocorrectionTypeNo = 1,
    UITextAutocorrectionTypeYes = 2,
};
enum {
    UITextSpellCheckingTypeDefault = 0,
    UITextSpellCheckingTypeNo = 1,
    UITextSpellCheckingTypeYes = 2,
};
enum {
    UIKeyboardAppearanceDefault = 0,
    UIKeyboardAppearanceDark = 1,
    UIKeyboardAppearanceLight = 2,
};
enum {
    UIDataDetectorTypeNone = 0,
    UIDataDetectorTypePhoneNumber = 1 << 0,
    UIDataDetectorTypeLink = 1 << 1,
    UIDataDetectorTypeAddress = 1 << 2,
    UIDataDetectorTypeCalendarEvent = 1 << 3,
    UIDataDetectorTypeAll = 0xFFFFFFFF,
};
enum {
    UISwitchStyleAutomatic = 0,
    UISwitchStyleCheckbox = 1,
    UISwitchStyleSliding = 2,
};
enum {
    UIStackViewDistributionFill = 0,
    UIStackViewDistributionFillEqually = 1,
    UIStackViewDistributionFillProportionally = 2,
    UIStackViewDistributionEqualSpacing = 3,
    UIStackViewDistributionEqualCentering = 4,
};
enum {
    UIStackViewAlignmentFill = 0,
    UIStackViewAlignmentLeading = 1,
    UIStackViewAlignmentTop = 1,
    UIStackViewAlignmentCenter = 2,
    UIStackViewAlignmentTrailing = 3,
    UIStackViewAlignmentBottom = 3,
    UIStackViewAlignmentFirstBaseline = 4,
    UIStackViewAlignmentLastBaseline = 5,
};
enum {
    UILayoutConstraintAxisHorizontal = 0,
    UILayoutConstraintAxisVertical = 1,
};
enum {
    UIScrollViewIndicatorStyleDefault = 0,
    UIScrollViewIndicatorStyleBlack = 1,
    UIScrollViewIndicatorStyleWhite = 2,
};
enum {
    UIScrollViewKeyboardDismissModeNone = 0,
    UIScrollViewKeyboardDismissModeOnDrag = 1,
    UIScrollViewKeyboardDismissModeInteractive = 2,
};
enum {
    UIScrollViewContentInsetAdjustmentAutomatic = 0,
    UIScrollViewContentInsetAdjustmentScrollableAxes = 1,
    UIScrollViewContentInsetAdjustmentNever = 2,
    UIScrollViewContentInsetAdjustmentAlways = 3,
};

typedef NSUInteger UIViewAutoresizing;
enum {
    UIViewAutoresizingNone = 0,
    UIViewAutoresizingFlexibleLeftMargin = 1 << 0,
    UIViewAutoresizingFlexibleWidth = 1 << 1,
    UIViewAutoresizingFlexibleRightMargin = 1 << 2,
    UIViewAutoresizingFlexibleTopMargin = 1 << 3,
    UIViewAutoresizingFlexibleHeight = 1 << 4,
    UIViewAutoresizingFlexibleBottomMargin = 1 << 5,
};

typedef NSInteger UIImageRenderingMode;
enum {
    UIImageRenderingModeAutomatic = 0,
    UIImageRenderingModeAlwaysOriginal = 1,
    UIImageRenderingModeAlwaysTemplate = 2,
};

typedef NSInteger UIImageResizingMode;
enum {
    UIImageResizingModeTile = 0,
    UIImageResizingModeStretch = 1,
};

typedef NSInteger UIImageSymbolScale;
enum {
    UIImageSymbolScaleUnspecified = 0,
    UIImageSymbolScaleSmall = 1,
    UIImageSymbolScaleMedium = 2,
    UIImageSymbolScaleLarge = 3,
};

typedef double UIFontWeight;
#define UIFontWeightUltraLight (-0.8)
#define UIFontWeightThin (-0.6)
#define UIFontWeightLight (-0.4)
#define UIFontWeightRegular (0.0)
#define UIFontWeightMedium (0.23)
#define UIFontWeightSemibold (0.3)
#define UIFontWeightBold (0.4)
#define UIFontWeightHeavy (0.56)
#define UIFontWeightBlack (0.62)

typedef NSInteger UIUserInterfaceIdiom;
enum {
    UIUserInterfaceIdiomUnspecified = -1,
    UIUserInterfaceIdiomPhone = 0,
    UIUserInterfaceIdiomPad = 1,
};

typedef NSInteger UIDeviceOrientation;
enum {
    UIDeviceOrientationUnknown = 0,
    UIDeviceOrientationPortrait = 1,
    UIDeviceOrientationPortraitUpsideDown = 2,
    UIDeviceOrientationLandscapeLeft = 3,
    UIDeviceOrientationLandscapeRight = 4,
    UIDeviceOrientationFaceUp = 5,
    UIDeviceOrientationFaceDown = 6,
};

typedef NSInteger UIDeviceBatteryState;
enum {
    UIDeviceBatteryStateUnknown = 0,
    UIDeviceBatteryStateUnplugged = 1,
    UIDeviceBatteryStateCharging = 2,
    UIDeviceBatteryStateFull = 3,
};

typedef double UIWindowLevel;
#define UIWindowLevelNormal (0.0)
#define UIWindowLevelAlert (2000.0)
#define UIWindowLevelStatusBar (1000.0)

typedef NSUInteger UIAccessibilityTraits;
enum {
    UIAccessibilityTraitNone = 0,
    UIAccessibilityTraitButton = 1 << 0,
    UIAccessibilityTraitLink = 1 << 1,
    UIAccessibilityTraitImage = 1 << 2,
    UIAccessibilityTraitSelected = 1 << 3,
    UIAccessibilityTraitStaticText = 1 << 6,
    UIAccessibilityTraitHeader = 1 << 16,
};

@class UIColor;
@class UIFont;
@class UIFontDescriptor;
@class UIImage;
@class UIImageConfiguration;
@class UIImageSymbolConfiguration;
@class UIView;
@class UILabel;
@class UIControl;
@class UIButton;
@class UIButtonConfiguration;
@class UIImageView;
@class UIScreen;
@class UIDevice;
@class UIWindow;
@class UIViewController;
@class UINavigationItem;
@class UITabBarItem;
@class UIBarItem;
@class UIBarButtonItem;
@class UIGestureRecognizer;
@class UIEvent;
@class UITouch;
@class UIPress;
@class NSLayoutConstraint;
@class NSLayoutAnchor;
@class NSAttributedString;
@class NSData;
@class NSSet;
@class NSBundle;
@class UITraitCollection;
@class UIWindowScene;
@class UIScrollView;
@class UIRefreshControl;
@class UINavigationBar;
@class UIToolbar;
@class UITabBar;
@class UINavigationController;
@class UITabBarController;
@class UITableView;
@class UITableViewCell;
@class UICollectionView;
@class UICollectionViewCell;
@class UICollectionReusableView;
@class UICollectionViewLayout;
@class UICollectionViewFlowLayout;
@class UICollectionViewLayoutAttributes;
@class UILayoutGuide;
@class UINib;
@class UIStoryboard;
@class UIStoryboardSegue;
@class NSIndexSet;

// --- Host presentation bridge ---------------------------------
//
// Implemented host-side in crates/android-bridge/src/
// guest_uikit.rs. View kinds: 0 UIView, 1 UILabel,
// 2 UIButton, 3 UIImageView, 4 UIWindow, 5 UIControl.
// Image kinds: 0 none, 1 symbol, 2 named, 3 data token.

void IOSGuestViewCreated(id view, NSInteger kind, double x, double y,
                         double width, double height);
void IOSGuestViewSetFrame(id view, double x, double y, double width, double height);
void IOSGuestViewAddSubview(id parent, id child);
void IOSGuestViewInsertSubview(id parent, id child, NSInteger index);
void IOSGuestViewRemoveFromSuperview(id view);
void IOSGuestViewSetBackgroundColor(id view, double r, double g, double b,
                                    double a, NSInteger has);
void IOSGuestViewSetAlpha(id view, double alpha);
void IOSGuestViewSetHidden(id view, NSInteger hidden);
void IOSGuestViewSetTag(id view, NSInteger tag);
void IOSGuestViewSetNeedsDisplay(id view);
void IOSGuestViewSetNeedsLayout(id view);
void IOSGuestViewSetTintColor(id view, double r, double g, double b,
                              double a, NSInteger has);
void IOSGuestViewSetTransform(id view, double a, double b, double c,
                              double d, double tx, double ty);
// QuartzCore slice: the view's layer bounds origin syncs
// through the layer bridge (host layer bounds origin
// offsets sublayer rendering).
void IOSGuestLayerSetBounds(id layer, double x, double y, double width,
                            double height);
UIEdgeInsets IOSGuestViewSafeAreaInsets(id view);
void IOSGuestLabelSetText(id view, const char *utf8);
void IOSGuestLabelSetFont(id view, double size, double weight,
                          NSInteger italic, NSInteger mono);
void IOSGuestLabelSetTextColor(id view, double r, double g, double b,
                               double a, NSInteger has);
void IOSGuestLabelSetAlignment(id view, NSInteger alignment);
void IOSGuestLabelSetNumberOfLines(id view, NSInteger lines);
void IOSGuestButtonSetTitle(id view, const char *utf8, NSInteger state);
void IOSGuestButtonSetTitleColor(id view, double r, double g, double b,
                                 double a, NSInteger has, NSInteger state);
void IOSGuestButtonSetImage(id view, const char *name, double pointSize,
                            double weight, NSInteger scale, NSInteger kind,
                            NSInteger state, unsigned long token);
void IOSGuestButtonAddTarget(id view, id target, const char *selector,
                             NSInteger events);
void IOSGuestButtonRemoveTarget(id view, id target, const char *selector,
                                NSInteger events);
void IOSGuestImageViewSetImage(id view, const char *name, double pointSize,
                               double weight, NSInteger scale, NSInteger kind,
                               unsigned long token);
void IOSGuestControlSetEnabled(id view, NSInteger enabled);
void IOSGuestViewControllerSetView(id viewController, id view);
// Nib/storyboard bridge (host: crates/android-bridge/src/
// guest_nib.rs). Ops: 1 instantiate by name, 2 instantiate
// from data, 3 top-level object at index, 4 storyboard
// initial view controller, 5 storyboard scene by id,
// 6 perform segue. Returns count or object address.
long IOSGuestNibBridge(long op, long a, long b, long c);
void IOSGuestWindowSetRoot(id window, id viewController);
void IOSGuestWindowMakeKeyAndVisible(id window);
void IOSGuestWindowMakeKey(id window);

// Slice 2: containers. View kinds 6 UIScrollView,
// 7 UITableView, 8 UITableViewCell, 9 UICollectionView,
// 10 UICollectionViewCell, 11 UICollectionReusableView,
// 12 UINavigationBar, 13 UITabBar, 14 UIToolbar.
void IOSGuestDrainPending(void);
void IOSGuestNavPush(id nav, id viewController, NSInteger animated);
void IOSGuestNavPop(id nav, NSInteger animated);
void IOSGuestNavPopTo(id nav, id viewController, NSInteger animated);
void IOSGuestNavPopToRoot(id nav, NSInteger animated);
void IOSGuestNavSetStack(id nav, const id *viewControllers, NSInteger count,
                         NSInteger animated);
void IOSGuestNavSetBarHidden(id nav, NSInteger hidden, NSInteger animated);
void IOSGuestNavSetToolbarHidden(id nav, NSInteger hidden, NSInteger animated);
void IOSGuestNavLinkBar(id nav, id bar, id toolbar);
void IOSGuestTabSetControllers(id tab, const id *viewControllers,
                               NSInteger count, NSInteger animated);
void IOSGuestTabSelect(id tab, NSInteger index);
void IOSGuestTabLinkBar(id tab, id bar);
void IOSGuestViewControllerSetTitle(id viewController, const char *utf8);
void IOSGuestViewControllerSetTabItem(id viewController, const char *title,
                                      const char *badge, NSInteger hasBadge);
void IOSGuestViewControllerSetTabItemImage(id viewController, NSInteger selected,
                                           const char *name, double pointSize,
                                           double weight, NSInteger scale,
                                           NSInteger kind, unsigned long token);
void IOSGuestNavItemSetTitle(id viewController, const char *utf8,
                             NSInteger hasTitle);
void IOSGuestNavItemSetBackTitle(id viewController, const char *utf8,
                                 NSInteger hasItem);
void IOSGuestNavItemSetHidesBack(id viewController, NSInteger hides);
void IOSGuestNavItemSetBarItem(id viewController, NSInteger side,
                               const char *title, NSInteger systemItem,
                               NSInteger style, id target, const char *action);
void IOSGuestNavItemSetBarItemImage(id viewController, NSInteger side,
                                    const char *name, double pointSize,
                                    double weight, NSInteger scale,
                                    NSInteger kind, unsigned long token);
void IOSGuestNavItemClearBarItem(id viewController, NSInteger side);
void IOSGuestTableCellRegister(id cell, id table, NSInteger section,
                               NSInteger row);
void IOSGuestTableCellUnregister(id cell);
void IOSGuestCollectionCellRegister(id cell, id collection, NSInteger section,
                                    NSInteger item);
void IOSGuestCollectionCellUnregister(id cell);
void IOSGuestScrollSetContentSize(id view, double width, double height);
void IOSGuestScrollSetContentOffset(id view, double x, double y,
                                    NSInteger animated);
CGRect IOSGuestViewSyncFrame(id view);
void IOSGuestBarSetBarTintColor(id bar, double r, double g, double b,
                                double a, NSInteger has);
// Color travels packed (0xRRGGBBAA): the bridge gate carries
// eight FP registers, so the draw call keeps six FP args.
void IOSGuestStringDraw(const char *utf8, double x, double y, double width,
                        double height, NSInteger inRect, double size,
                        double weight, NSInteger italic, NSInteger mono,
                        unsigned int rgba, NSInteger alignment);
CGSize IOSGuestStringSize(const char *utf8, double size, double weight,
                          NSInteger italic, NSInteger mono);
// Slice 3: controls, text input, stack, scroll depth, picker.
// Image arguments pack like the button image bridge: name,
// point size, weight, symbol scale, image kind, state, token.
void IOSGuestControlSetState(id view, NSInteger selected, NSInteger highlighted);
void IOSGuestSwitchSetOn(id view, NSInteger on);
void IOSGuestSwitchSetTint(id view, NSInteger which, double r, double g,
                           double b, double a, NSInteger has);
void IOSGuestSwitchSetImage(id view, NSInteger which, const char *name,
                            double pointSize, double weight, NSInteger scale,
                            NSInteger kind, unsigned long token);
void IOSGuestSwitchSetStyle(id view, NSInteger style);
void IOSGuestSliderSetValue(id view, double value);
void IOSGuestSliderSetRange(id view, double minimum, double maximum);
void IOSGuestSliderSetContinuous(id view, NSInteger continuous);
void IOSGuestSliderSetTint(id view, NSInteger which, double r, double g,
                           double b, double a, NSInteger has);
void IOSGuestSliderSetImage(id view, NSInteger which, const char *name,
                            double pointSize, double weight, NSInteger scale,
                            NSInteger kind, NSInteger state,
                            unsigned long token);
void IOSGuestStepperSetValue(id view, double value);
void IOSGuestStepperSetProps(id view, double minimum, double maximum,
                             double step, NSInteger wraps,
                             NSInteger autorepeat, NSInteger continuous);
void IOSGuestStepperSetImage(id view, NSInteger which, const char *name,
                             double pointSize, double weight, NSInteger scale,
                             NSInteger kind, NSInteger state,
                             unsigned long token);
void IOSGuestSegmentedSetCount(id view, NSInteger count);
void IOSGuestSegmentedSetTitle(id view, NSInteger index, const char *utf8,
                               NSInteger has);
void IOSGuestSegmentedSetImage(id view, NSInteger index, const char *name,
                               double pointSize, double weight,
                               NSInteger scale, NSInteger kind,
                               unsigned long token);
void IOSGuestSegmentedSetWidth(id view, NSInteger index, double width);
void IOSGuestSegmentedSetEnabled(id view, NSInteger index, NSInteger enabled);
void IOSGuestSegmentedSetSelected(id view, NSInteger index);
void IOSGuestSegmentedSetProps(id view, NSInteger momentary,
                               NSInteger apportions);
void IOSGuestSegmentedSetTint(id view, NSInteger which, double r, double g,
                              double b, double a, NSInteger has);
void IOSGuestPageSetProps(id view, NSInteger numberOfPages,
                          NSInteger currentPage, NSInteger hidesForSingle,
                          NSInteger defers);
void IOSGuestPageSetTint(id view, NSInteger which, double r, double g,
                         double b, double a, NSInteger has);
void IOSGuestProgressSet(id view, double progress);
void IOSGuestProgressSetStyle(id view, NSInteger style);
void IOSGuestProgressSetTint(id view, NSInteger which, double r, double g,
                             double b, double a, NSInteger has);
void IOSGuestProgressSetImage(id view, NSInteger which, const char *name,
                              double pointSize, double weight,
                              NSInteger scale, NSInteger kind,
                              unsigned long token);
void IOSGuestIndicatorSet(id view, NSInteger style, NSInteger animating,
                          NSInteger hidesWhenStopped);
void IOSGuestIndicatorSetColor(id view, double r, double g, double b,
                               double a, NSInteger has);
void IOSGuestTextFieldSetText(id view, const char *utf8);
void IOSGuestTextFieldSetPlaceholder(id view, const char *utf8,
                                     NSInteger has);
void IOSGuestTextFieldSetFont(id view, double size, double weight,
                              NSInteger italic, NSInteger mono);
void IOSGuestTextFieldSetTextColor(id view, double r, double g, double b,
                                   double a, NSInteger has);
void IOSGuestTextFieldSetPropsA(id view, NSInteger alignment,
                                NSInteger borderStyle, NSInteger secure,
                                NSInteger keyboardType, NSInteger returnKey,
                                NSInteger clearButtonMode,
                                NSInteger clearsOnBegin);
void IOSGuestTextFieldSetPropsB(id view, NSInteger autocapitalization,
                                NSInteger autocorrection, NSInteger spellChecking,
                                NSInteger adjustsFont, NSInteger enablesReturnKey,
                                NSInteger keyboardAppearance,
                                double minimumFontSize);
void IOSGuestTextFieldSetSideView(id view, NSInteger side, id child,
                                  NSInteger mode);
void IOSGuestTextViewSetText(id view, const char *utf8);
void IOSGuestTextViewSetFont(id view, double size, double weight,
                             NSInteger italic, NSInteger mono);
void IOSGuestTextViewSetTextColor(id view, double r, double g, double b,
                                  double a, NSInteger has);
void IOSGuestTextViewSetProps(id view, NSInteger alignment, NSInteger editable,
                              NSInteger selectable, NSInteger dataDetector,
                              NSInteger clearsOnInsertion,
                              NSInteger allowsEditingAttrs, double insetTop,
                              double insetLeft, double insetBottom,
                              double insetRight);
void IOSGuestTextViewSetKeyboardProps(id view, NSInteger keyboardType,
                                      NSInteger returnKey,
                                      NSInteger autocapitalization,
                                      NSInteger autocorrection,
                                      NSInteger spellChecking, NSInteger secure,
                                      NSInteger enablesReturnKey);
void IOSGuestTextSetDelegate(id view, id delegate, NSInteger isTextView);
void IOSGuestTextSetSelectedRange(id view, NSInteger location,
                                  NSInteger length, NSInteger isTextView);
NSInteger IOSGuestTextBecomeFirstResponder(id view);
NSInteger IOSGuestTextResignFirstResponder(id view);
void IOSGuestStackSetProps(id view, NSInteger axis, double spacing,
                           NSInteger distribution, NSInteger alignment,
                           NSInteger baselineRelative,
                           NSInteger marginsRelative);
void IOSGuestStackAddArranged(id view, id child, NSInteger index);
void IOSGuestStackRemoveArranged(id view, id child);
void IOSGuestStackSetCustomSpacing(id view, id child, double spacing);
void IOSGuestScrollSetDelegate(id view, id delegate);
void IOSGuestScrollSetPropsA(id view, NSInteger paging, NSInteger bounces,
                             NSInteger alwaysVertical, NSInteger alwaysHorizontal,
                             NSInteger scrollEnabled, NSInteger showsVertical,
                             NSInteger showsHorizontal);
void IOSGuestScrollSetPropsB(id view, NSInteger indicatorStyle,
                             double decelerationRate, NSInteger keyboardDismissMode,
                             NSInteger adjustmentBehavior,
                             NSInteger directionalLock, NSInteger delaysTouches,
                             NSInteger canCancelTouches);
void IOSGuestScrollSetInset(id view, double top, double left, double bottom,
                            double right);
void IOSGuestScrollSetZoom(id view, double scale, NSInteger animated);
void IOSGuestScrollSetZoomRange(id view, double minimum, double maximum,
                                NSInteger bouncesZoom);
void IOSGuestScrollSetRefresh(id view, id refreshControl);
void IOSGuestRefreshSetState(id view, NSInteger refreshing);
void IOSGuestRefreshSetTitle(id view, const char *utf8, NSInteger has);
// One call per toolbar item on setItems: (and on title /
// enabled / width / target / action mutation of an item
// already in a toolbar). packed: index | count<<8 |
// enabled<<16 | style<<17 | (systemItem+1)<<20; count 0
// clears the bar. width is the fixed-space / explicit
// item width (0 = measured from the title).
void IOSGuestToolbarSetItem(id toolbar, NSInteger packed,
                            const char *title, id target,
                            const char *action, id item, double width);
// Image view slice: contentMode rides its own call (any
// UIView); the highlighted call carries the highlighted
// image fields (same layout as IOSGuestImageViewSetImage)
// plus the highlighted flag, pushed on either mutation.
void IOSGuestViewSetContentMode(id view, NSInteger mode);
void IOSGuestImageViewSetHighlighted(id view, const char *name,
                                     double pointSize, double weight,
                                     NSInteger scale, NSInteger kind,
                                     unsigned long token,
                                     NSInteger highlighted);
void IOSGuestPickerSetRefs(id view, id dataSource, id delegate);
// titles points at a guest array of `count` UTF-8 C strings
// (empty entries mean no title for that row).
void IOSGuestPickerSetComponent(id view, NSInteger component, NSInteger count,
                                const char *const *titles, double width,
                                double rowHeight);
void IOSGuestPickerSetSelected(id view, NSInteger row, NSInteger component);
void IOSGuestPickerSetShows(id view, NSInteger shows);
void IOSGuestSearchBarSetText(id view, const char *utf8);
void IOSGuestSearchBarSetPlaceholder(id view, const char *utf8, NSInteger has);
void IOSGuestSearchBarSetDelegate(id view, id delegate);
void IOSGuestSearchBarSetProps(id view, NSInteger showsCancel,
                               NSInteger showsScopeBar, NSInteger style,
                               NSInteger showsBookmark);
void IOSGuestSearchBarSetScopeTitles(id view, NSInteger count,
                                     const char *const *titles);
void IOSGuestSearchBarSetSelectedScope(id view, NSInteger index);
// Date picker props in one call: mode/hasMinimum/hasMaximum/
// minuteInterval/style ride the integer registers, the four
// intervals (date, minimum, maximum, countDownDuration, all
// seconds since 1970 except countDown) the FP registers.
void IOSGuestDatePickerSetProps(id view, NSInteger mode,
                                NSInteger hasMinimum,
                                NSInteger hasMaximum,
                                NSInteger minuteInterval,
                                NSInteger style, double date,
                                double minimum, double maximum,
                                double countDownDuration);
// Visual effect slice: kind 0 none, 1 blur, 2 vibrancy;
// style is the UIBlurEffectStyle under the effect.
void IOSGuestEffectSetEffect(id view, NSInteger kind, NSInteger style);
void IOSGuestEffectSetContentView(id view, id contentView);
// Gestures + text depth slice. Gesture kinds: 0 tap,
// 1 longPress, 2 pan, 3 swipe, 4 pinch, 5 rotation,
// 6 screenEdgePan, 7 hover.
// Gesture/text-depth bridge: one multiplexed C function
// (host C-function index 256; the stub table caps at
// 1024 slots and the ranges above are taken). Ops:
// 0 created, 1 addTarget, 2 removeTarget, 3 propsA
// (bit-packed bools + delegate), 4 propsB, 5 propsC,
// 6 propsD, 7 setName, 8 viewAddGesture,
// 9 viewRemoveGesture, 10 requireFail, 11 setTranslation,
// 12 setScaleRotation, 13 reset, 14 textSetAccessory,
// 15 textScrollToSelection.
void IOSGuestGestureBridge(long op, void *a, void *b,
                           const char *c, long d, long e,
                           long f, long g, double v0, double v1);

static inline void IOSGuestGestureCreated(void *self, long kind) {
    IOSGuestGestureBridge(0, self, 0, 0, kind, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureAddTarget(void *self, void *target,
                                            const char *action) {
    IOSGuestGestureBridge(1, self, target, action, 0, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureRemoveTarget(void *self, void *target,
                                               const char *action,
                                               long hasSelector) {
    IOSGuestGestureBridge(2, self, target, action, hasSelector, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureSetPropsA(void *self, long enabled,
                                            long cancels, long delaysBegan,
                                            long delaysEnded,
                                            long requiresExclusive,
                                            void *delegate) {
    long bits = (enabled ? 1 : 0) | (cancels ? 2 : 0) |
                (delaysBegan ? 4 : 0) | (delaysEnded ? 8 : 0) |
                (requiresExclusive ? 16 : 0);
    IOSGuestGestureBridge(3, self, delegate, 0, bits, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureSetPropsB(void *self, long tapsRequired,
                                            long touchesRequired,
                                            long minimumTouches,
                                            long maximumTouches) {
    IOSGuestGestureBridge(4, self, 0, 0, tapsRequired, touchesRequired,
                          minimumTouches, maximumTouches, 0.0, 0.0);
}
static inline void IOSGuestGestureSetPropsC(void *self, double duration,
                                            double allowableMovement) {
    IOSGuestGestureBridge(5, self, 0, 0, 0, 0, 0, 0, duration,
                          allowableMovement);
}
static inline void IOSGuestGestureSetPropsD(void *self, long direction,
                                            long edges, long buttonMask) {
    IOSGuestGestureBridge(6, self, 0, 0, direction, edges, buttonMask, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureSetName(void *self, const char *name,
                                          long has) {
    IOSGuestGestureBridge(7, self, 0, name, has, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestViewAddGesture(void *view, void *recognizer) {
    IOSGuestGestureBridge(8, view, recognizer, 0, 0, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestViewRemoveGesture(void *view, void *recognizer) {
    IOSGuestGestureBridge(9, view, recognizer, 0, 0, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureRequireFail(void *self, void *other) {
    IOSGuestGestureBridge(10, self, other, 0, 0, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestGestureSetTranslation(void *self, double x,
                                                 double y) {
    IOSGuestGestureBridge(11, self, 0, 0, 0, 0, 0, 0, x, y);
}
static inline void IOSGuestGestureSetScaleRotation(void *self, double scale,
                                                   double rotation) {
    IOSGuestGestureBridge(12, self, 0, 0, 0, 0, 0, 0, scale, rotation);
}
static inline void IOSGuestGestureReset(void *self) {
    IOSGuestGestureBridge(13, self, 0, 0, 0, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestTextSetAccessory(void *self, void *accessory,
                                            long isTextView) {
    IOSGuestGestureBridge(14, self, accessory, 0, isTextView, 0, 0, 0, 0.0, 0.0);
}
static inline void IOSGuestTextScrollToSelection(void *self) {
    IOSGuestGestureBridge(15, self, 0, 0, 0, 0, 0, 0, 0.0, 0.0);
}
NSInteger IOSGuestNamedImageSize(const char *name, double *width, double *height);
unsigned long IOSGuestImageFromNSData(id data, double scale,
                                      double *width, double *height);
int IOSGuestApplicationMain(int argc, char **argv, id principalClassName,
                            id delegateClassName);

int UIApplicationMain(int argc, char **argv, NSString *principalClassName,
                      NSString *delegateClassName);

// --- UIResponder ----------------------------------------------

@interface UIResponder : NSObject
- (UIResponder *)nextResponder;
- (BOOL)canBecomeFirstResponder;
- (BOOL)becomeFirstResponder;
- (BOOL)canResignFirstResponder;
- (BOOL)resignFirstResponder;
- (BOOL)isFirstResponder;
- (id)targetForAction:(SEL)action withSender:(id)sender;
- (void)touchesBegan:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesMoved:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesEnded:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesCancelled:(NSSet *)touches withEvent:(UIEvent *)event;
- (UIView *)inputView;
- (UIView *)inputAccessoryView;
@end

// --- UIView ---------------------------------------------------

@class CALayer;

@interface UIView : UIResponder {
@public
    CGRect _frame;
    CGPoint _boundsOrigin;
    CGFloat _alpha;
    BOOL _hidden;
    NSInteger _tag;
    UIColor *_backgroundColor;
    UIView *_superview;
    NSMutableArray *_subviews;
    BOOL _clipsToBounds;
    BOOL _userInteractionEnabled;
    NSInteger _contentMode;
    CGFloat _huggingHorizontal;
    CGFloat _huggingVertical;
    CGFloat _compressionHorizontal;
    CGFloat _compressionVertical;
    BOOL _opaque;
    NSUInteger _autoresizingMask;
    BOOL _autoresizesSubviews;
    BOOL _translatesAutoresizingMaskIntoConstraints;
    UIColor *_tintColor;
    NSInteger _tintAdjustmentMode;
    CGAffineTransform _transform;
    UIEdgeInsets _layoutMargins;
    BOOL _preservesSuperviewLayoutMargins;
    NSMutableArray *_gestureRecognizers;
    NSMutableArray *_constraints;
    BOOL _multipleTouchEnabled;
    BOOL _exclusiveTouch;
    NSInteger _semanticContentAttribute;
    BOOL _needsDisplay;
    NSString *_accessibilityLabel;
    NSString *_accessibilityHint;
    NSString *_accessibilityValue;
    NSString *_accessibilityIdentifier;
    UIAccessibilityTraits _accessibilityTraits;
    BOOL _isAccessibilityElement;
    BOOL _accessibilityElementsHidden;
    NSInteger _restorationIdentifierSet;
    NSString *_restorationIdentifier;
    CALayer *_layer;
}
- (id)initWithFrame:(CGRect)frame;
- (CGRect)frame;
- (void)setFrame:(CGRect)frame;
- (CGRect)bounds;
- (void)setBounds:(CGRect)bounds;
- (CGPoint)center;
- (void)setCenter:(CGPoint)center;
- (CGAffineTransform)transform;
- (void)setTransform:(CGAffineTransform)transform;
- (CGFloat)alpha;
- (void)setAlpha:(CGFloat)alpha;
- (BOOL)isHidden;
- (void)setHidden:(BOOL)hidden;
- (NSInteger)tag;
- (void)setTag:(NSInteger)tag;
- (UIColor *)backgroundColor;
- (void)setBackgroundColor:(UIColor *)color;
- (UIView *)superview;
- (NSArray *)subviews;
- (UIWindow *)window;
- (void)addSubview:(UIView *)view;
- (void)insertSubview:(UIView *)view atIndex:(NSInteger)index;
- (void)insertSubview:(UIView *)view belowSubview:(UIView *)siblingSubview;
- (void)insertSubview:(UIView *)view aboveSubview:(UIView *)siblingSubview;
- (void)bringSubviewToFront:(UIView *)view;
- (void)sendSubviewToBack:(UIView *)view;
- (void)exchangeSubviewAtIndex:(NSInteger)index1 withSubviewAtIndex:(NSInteger)index2;
- (void)removeFromSuperview;
- (BOOL)isDescendantOfView:(UIView *)view;
- (UIView *)viewWithTag:(NSInteger)tag;
- (void)didAddSubview:(UIView *)subview;
- (void)willRemoveSubview:(UIView *)subview;
- (void)willMoveToSuperview:(UIView *)newSuperview;
- (void)didMoveToSuperview;
- (void)willMoveToWindow:(UIWindow *)newWindow;
- (void)didMoveToWindow;
- (CGPoint)convertPoint:(CGPoint)point toView:(UIView *)view;
- (CGPoint)convertPoint:(CGPoint)point fromView:(UIView *)view;
- (CGRect)convertRect:(CGRect)rect toView:(UIView *)view;
- (CGRect)convertRect:(CGRect)rect fromView:(UIView *)view;
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event;
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event;
- (CGSize)sizeThatFits:(CGSize)size;
- (void)sizeToFit;
- (CGFloat)contentHuggingPriorityForAxis:(NSInteger)axis;
- (void)setContentHuggingPriority:(CGFloat)priority forAxis:(NSInteger)axis;
- (CGFloat)contentCompressionResistancePriorityForAxis:(NSInteger)axis;
- (void)setContentCompressionResistancePriority:(CGFloat)priority forAxis:(NSInteger)axis;
- (CGSize)intrinsicContentSize;
- (CGSize)systemLayoutSizeFittingSize:(CGSize)targetSize;
- (void)invalidateIntrinsicContentSize;
- (void)setNeedsLayout;
- (void)layoutIfNeeded;
- (void)layoutSubviews;
- (void)setNeedsDisplay;
- (void)setNeedsDisplayInRect:(CGRect)rect;
- (void)drawRect:(CGRect)rect;
- (BOOL)clipsToBounds;
- (void)setClipsToBounds:(BOOL)clips;
- (BOOL)isUserInteractionEnabled;
- (void)setUserInteractionEnabled:(BOOL)enabled;
- (BOOL)isMultipleTouchEnabled;
- (void)setMultipleTouchEnabled:(BOOL)enabled;
- (BOOL)isExclusiveTouch;
- (void)setExclusiveTouch:(BOOL)exclusive;
- (UIViewContentMode)contentMode;
- (void)setContentMode:(UIViewContentMode)mode;
- (BOOL)isOpaque;
- (void)setOpaque:(BOOL)opaque;
- (UIViewAutoresizing)autoresizingMask;
- (void)setAutoresizingMask:(UIViewAutoresizing)mask;
- (BOOL)autoresizesSubviews;
- (void)setAutoresizesSubviews:(BOOL)autoresizes;
- (BOOL)translatesAutoresizingMaskIntoConstraints;
- (void)setTranslatesAutoresizingMaskIntoConstraints:(BOOL)translates;
- (UIColor *)tintColor;
- (void)setTintColor:(UIColor *)color;
- (NSInteger)tintAdjustmentMode;
- (void)setTintAdjustmentMode:(NSInteger)mode;
- (void)tintColorDidChange;
- (UIEdgeInsets)layoutMargins;
- (void)setLayoutMargins:(UIEdgeInsets)margins;
- (UIEdgeInsets)directionalLayoutMargins;
- (void)setDirectionalLayoutMargins:(UIEdgeInsets)margins;
- (UIEdgeInsets)safeAreaInsets;
- (BOOL)preservesSuperviewLayoutMargins;
- (void)setPreservesSuperviewLayoutMargins:(BOOL)preserves;
- (NSArray *)gestureRecognizers;
- (void)addGestureRecognizer:(UIGestureRecognizer *)recognizer;
- (void)removeGestureRecognizer:(UIGestureRecognizer *)recognizer;
- (NSArray *)constraints;
- (void)addConstraint:(NSLayoutConstraint *)constraint;
- (void)addConstraints:(NSArray *)constraints;
- (void)removeConstraint:(NSLayoutConstraint *)constraint;
- (void)removeConstraints:(NSArray *)constraints;
- (BOOL)endEditing:(BOOL)force;
- (NSString *)accessibilityLabel;
- (void)setAccessibilityLabel:(NSString *)label;
- (NSString *)accessibilityHint;
- (void)setAccessibilityHint:(NSString *)hint;
- (NSString *)accessibilityValue;
- (void)setAccessibilityValue:(NSString *)value;
- (NSString *)accessibilityIdentifier;
- (void)setAccessibilityIdentifier:(NSString *)identifier;
- (UIAccessibilityTraits)accessibilityTraits;
- (void)setAccessibilityTraits:(UIAccessibilityTraits)traits;
- (BOOL)isAccessibilityElement;
- (void)setIsAccessibilityElement:(BOOL)element;
- (BOOL)accessibilityElementsHidden;
- (void)setAccessibilityElementsHidden:(BOOL)hidden;
- (NSString *)restorationIdentifier;
- (void)setRestorationIdentifier:(NSString *)identifier;
- (NSInteger)semanticContentAttribute;
- (void)setSemanticContentAttribute:(NSInteger)attribute;
- (CALayer *)layer;
+ (Class)layerClass;
@end

// --- UILabel --------------------------------------------------

@interface UILabel : UIView {
@public
    NSString *_text;
    UIFont *_font;
    UIColor *_textColor;
    NSTextAlignment _textAlignment;
    NSInteger _numberOfLines;
    NSLineBreakMode _lineBreakMode;
    BOOL _adjustsFontSizeToFitWidth;
    CGFloat _minimumScaleFactor;
    NSInteger _baselineAdjustment;
    UIColor *_highlightedTextColor;
    UIColor *_shadowColor;
    CGSize _shadowOffset;
    BOOL _highlighted;
    BOOL _enabled;
    CGFloat _preferredMaxLayoutWidth;
}
- (NSString *)text;
- (void)setText:(NSString *)text;
- (UIFont *)font;
- (void)setFont:(UIFont *)font;
- (UIColor *)textColor;
- (void)setTextColor:(UIColor *)color;
- (NSTextAlignment)textAlignment;
- (void)setTextAlignment:(NSTextAlignment)alignment;
- (NSInteger)numberOfLines;
- (void)setNumberOfLines:(NSInteger)lines;
- (NSLineBreakMode)lineBreakMode;
- (void)setLineBreakMode:(NSLineBreakMode)mode;
- (BOOL)adjustsFontSizeToFitWidth;
- (void)setAdjustsFontSizeToFitWidth:(BOOL)adjusts;
- (CGFloat)minimumScaleFactor;
- (void)setMinimumScaleFactor:(CGFloat)factor;
- (NSInteger)baselineAdjustment;
- (void)setBaselineAdjustment:(NSInteger)adjustment;
- (UIColor *)highlightedTextColor;
- (void)setHighlightedTextColor:(UIColor *)color;
- (UIColor *)shadowColor;
- (void)setShadowColor:(UIColor *)color;
- (CGSize)shadowOffset;
- (void)setShadowOffset:(CGSize)offset;
- (BOOL)isHighlighted;
- (void)setHighlighted:(BOOL)highlighted;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (CGFloat)preferredMaxLayoutWidth;
- (void)setPreferredMaxLayoutWidth:(CGFloat)width;
- (NSAttributedString *)attributedText;
- (void)setAttributedText:(NSAttributedString *)text;
- (CGRect)textRectForBounds:(CGRect)bounds limitedToNumberOfLines:(NSInteger)lines;
- (void)drawTextInRect:(CGRect)rect;
@end

// --- UIControl ------------------------------------------------

@interface UIControl : UIView {
@public
    BOOL _enabled;
    BOOL _selected;
    BOOL _highlighted;
    NSInteger _contentHorizontalAlignment;
    NSInteger _contentVerticalAlignment;
    NSMutableArray *_targetActions;
    BOOL _tracking;
    BOOL _touchInside;
}
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (BOOL)isSelected;
- (void)setSelected:(BOOL)selected;
- (BOOL)isHighlighted;
- (void)setHighlighted:(BOOL)highlighted;
- (UIControlState)state;
- (BOOL)isTracking;
- (BOOL)isTouchInside;
- (NSInteger)contentHorizontalAlignment;
- (void)setContentHorizontalAlignment:(NSInteger)alignment;
- (NSInteger)contentVerticalAlignment;
- (void)setContentVerticalAlignment:(NSInteger)alignment;
- (void)addTarget:(id)target action:(SEL)action forControlEvents:(UIControlEvents)events;
- (void)removeTarget:(id)target action:(SEL)action forControlEvents:(UIControlEvents)events;
- (NSArray *)allTargets;
- (UIControlEvents)allControlEvents;
- (NSArray *)actionsForTarget:(id)target forControlEvent:(UIControlEvents)event;
- (void)sendActionsForControlEvents:(UIControlEvents)events;
- (void)sendAction:(SEL)action to:(id)target forEvent:(UIEvent *)event;
- (BOOL)beginTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event;
- (BOOL)continueTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event;
- (void)endTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event;
- (void)cancelTrackingWithEvent:(UIEvent *)event;
@end

// --- UIButton -------------------------------------------------

@interface UIButton : UIControl {
@public
    UIButtonType _buttonType;
    NSString *_titleNormal;
    NSString *_titleHighlighted;
    NSString *_titleSelected;
    NSString *_titleDisabled;
    UIColor *_titleColorNormal;
    UIColor *_titleColorHighlighted;
    UIColor *_titleColorSelected;
    UIColor *_titleColorDisabled;
    UIColor *_titleShadowColorNormal;
    UIImage *_imageNormal;
    UIImage *_imageHighlighted;
    UIImage *_imageSelected;
    UIImage *_imageDisabled;
    UIImage *_backgroundImageNormal;
    UILabel *_titleLabel;
    UIImageView *_imageView;
    UIEdgeInsets _contentEdgeInsets;
    UIEdgeInsets _titleEdgeInsets;
    UIEdgeInsets _imageEdgeInsets;
    BOOL _adjustsImageWhenHighlighted;
    BOOL _adjustsImageWhenDisabled;
    BOOL _showsTouchWhenHighlighted;
    BOOL _reversesTitleShadowWhenHighlighted;
    UIButtonConfiguration *_configuration;
    void *_configurationUpdateHandler;
}
+ (UIButton *)buttonWithType:(UIButtonType)type;
- (UIButtonType)buttonType;
- (void)setTitle:(NSString *)title forState:(UIControlState)state;
- (NSString *)titleForState:(UIControlState)state;
- (void)setTitleColor:(UIColor *)color forState:(UIControlState)state;
- (UIColor *)titleColorForState:(UIControlState)state;
- (void)setTitleShadowColor:(UIColor *)color forState:(UIControlState)state;
- (UIColor *)titleShadowColorForState:(UIControlState)state;
- (void)setImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)imageForState:(UIControlState)state;
- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)backgroundImageForState:(UIControlState)state;
- (void)setAttributedTitle:(NSAttributedString *)title forState:(UIControlState)state;
- (NSAttributedString *)attributedTitleForState:(UIControlState)state;
- (UILabel *)titleLabel;
- (UIImageView *)imageView;
- (NSString *)currentTitle;
- (UIColor *)currentTitleColor;
- (UIImage *)currentImage;
- (UIEdgeInsets)contentEdgeInsets;
- (void)setContentEdgeInsets:(UIEdgeInsets)insets;
- (UIEdgeInsets)titleEdgeInsets;
- (void)setTitleEdgeInsets:(UIEdgeInsets)insets;
- (UIEdgeInsets)imageEdgeInsets;
- (void)setImageEdgeInsets:(UIEdgeInsets)insets;
- (BOOL)adjustsImageWhenHighlighted;
- (void)setAdjustsImageWhenHighlighted:(BOOL)adjusts;
- (BOOL)adjustsImageWhenDisabled;
- (void)setAdjustsImageWhenDisabled:(BOOL)adjusts;
- (BOOL)showsTouchWhenHighlighted;
- (void)setShowsTouchWhenHighlighted:(BOOL)shows;
- (BOOL)reversesTitleShadowWhenHighlighted;
- (void)setReversesTitleShadowWhenHighlighted:(BOOL)reverses;
- (UIButtonConfiguration *)configuration;
- (void)setConfiguration:(UIButtonConfiguration *)configuration;
- (void)updateConfiguration;
- (void (^)(UIButton *button))configurationUpdateHandler;
- (void)setConfigurationUpdateHandler:(void (^)(UIButton *button))handler;
- (void)press;
@end

// --- UIButtonConfiguration ------------------------------------
// The iOS 15 button shape: a style factory (plain, gray,
// tinted, filled, bordered, borderedTinted,
// borderedProminent, borderless) plus title/subtitle/image
// and base colors. Applying a configuration drives the
// button's title, title color, background, image, and
// content insets through the existing bridges; reading
// -configuration returns a copy, so mutating it does not
// change the button until it is set back.

@interface UIButtonConfiguration : NSObject {
@public
    NSInteger _style;
    NSString *_title;
    NSString *_subtitle;
    UIImage *_image;
    UIColor *_baseBackgroundColor;
    UIColor *_baseForegroundColor;
    NSInteger _cornerStyle;
    NSInteger _buttonSize;
    CGFloat _imagePadding;
    CGFloat _titlePadding;
    NSDirectionalEdgeInsets _contentInsets;
    BOOL _showsActivityIndicator;
}
+ (UIButtonConfiguration *)plainButtonConfiguration;
+ (UIButtonConfiguration *)grayButtonConfiguration;
+ (UIButtonConfiguration *)tintedButtonConfiguration;
+ (UIButtonConfiguration *)filledButtonConfiguration;
+ (UIButtonConfiguration *)borderedButtonConfiguration;
+ (UIButtonConfiguration *)borderedTintedButtonConfiguration;
+ (UIButtonConfiguration *)borderedProminentButtonConfiguration;
+ (UIButtonConfiguration *)borderlessButtonConfiguration;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (NSString *)subtitle;
- (void)setSubtitle:(NSString *)subtitle;
- (UIImage *)image;
- (void)setImage:(UIImage *)image;
- (UIColor *)baseBackgroundColor;
- (void)setBaseBackgroundColor:(UIColor *)color;
- (UIColor *)baseForegroundColor;
- (void)setBaseForegroundColor:(UIColor *)color;
- (NSInteger)cornerStyle;
- (void)setCornerStyle:(NSInteger)style;
- (NSInteger)buttonSize;
- (void)setButtonSize:(NSInteger)size;
- (CGFloat)imagePadding;
- (void)setImagePadding:(CGFloat)padding;
- (CGFloat)titlePadding;
- (void)setTitlePadding:(CGFloat)padding;
- (NSDirectionalEdgeInsets)contentInsets;
- (void)setContentInsets:(NSDirectionalEdgeInsets)insets;
- (BOOL)showsActivityIndicator;
- (void)setShowsActivityIndicator:(BOOL)shows;
- (UIButtonConfiguration *)gu_copy;
@end

// --- UISwitch -------------------------------------------------

@interface UISwitch : UIControl {
@public
    BOOL _on;
    UIColor *_onTintColor;
    UIColor *_thumbTintColor;
    UIImage *_onImage;
    UIImage *_offImage;
    NSInteger _preferredStyle;
}
- (BOOL)isOn;
- (void)setOn:(BOOL)on;
- (void)setOn:(BOOL)on animated:(BOOL)animated;
- (UIColor *)onTintColor;
- (void)setOnTintColor:(UIColor *)color;
- (UIColor *)thumbTintColor;
- (void)setThumbTintColor:(UIColor *)color;
- (UIImage *)onImage;
- (void)setOnImage:(UIImage *)image;
- (UIImage *)offImage;
- (void)setOffImage:(UIImage *)image;
- (NSInteger)preferredStyle;
- (void)setPreferredStyle:(NSInteger)style;
@end

// --- UISlider -------------------------------------------------

@interface UISlider : UIControl {
@public
    float _value;
    float _minimumValue;
    float _maximumValue;
    BOOL _continuous;
    UIColor *_minimumTrackTintColor;
    UIColor *_maximumTrackTintColor;
    UIColor *_thumbTintColor;
    UIImage *_minimumValueImage;
    UIImage *_maximumValueImage;
    NSMutableDictionary *_thumbImages;
    NSMutableDictionary *_minTrackImages;
    NSMutableDictionary *_maxTrackImages;
}
- (float)value;
- (void)setValue:(float)value;
- (void)setValue:(float)value animated:(BOOL)animated;
- (float)minimumValue;
- (void)setMinimumValue:(float)value;
- (float)maximumValue;
- (void)setMaximumValue:(float)value;
- (BOOL)isContinuous;
- (void)setContinuous:(BOOL)continuous;
- (UIColor *)minimumTrackTintColor;
- (void)setMinimumTrackTintColor:(UIColor *)color;
- (UIColor *)maximumTrackTintColor;
- (void)setMaximumTrackTintColor:(UIColor *)color;
- (UIColor *)thumbTintColor;
- (void)setThumbTintColor:(UIColor *)color;
- (UIImage *)minimumValueImage;
- (void)setMinimumValueImage:(UIImage *)image;
- (UIImage *)maximumValueImage;
- (void)setMaximumValueImage:(UIImage *)image;
- (UIImage *)currentThumbImage;
- (UIImage *)currentMinimumTrackImage;
- (UIImage *)currentMaximumTrackImage;
- (void)setThumbImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)thumbImageForState:(UIControlState)state;
- (void)setMinimumTrackImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)minimumTrackImageForState:(UIControlState)state;
- (void)setMaximumTrackImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)maximumTrackImageForState:(UIControlState)state;
- (CGRect)trackRectForBounds:(CGRect)bounds;
- (CGRect)thumbRectForBounds:(CGRect)bounds trackRect:(CGRect)rect value:(float)value;
- (CGRect)minimumValueImageRectForBounds:(CGRect)bounds;
- (CGRect)maximumValueImageRectForBounds:(CGRect)bounds;
@end

// --- UIStepper ------------------------------------------------

@interface UIStepper : UIControl {
@public
    CGFloat _value;
    CGFloat _minimumValue;
    CGFloat _maximumValue;
    CGFloat _stepValue;
    BOOL _wraps;
    BOOL _autorepeat;
    BOOL _continuous;
    NSMutableDictionary *_incrementImages;
    NSMutableDictionary *_decrementImages;
    NSMutableDictionary *_backgroundImages;
    NSMutableDictionary *_dividerImages;
}
- (CGFloat)value;
- (void)setValue:(CGFloat)value;
- (CGFloat)minimumValue;
- (void)setMinimumValue:(CGFloat)value;
- (CGFloat)maximumValue;
- (void)setMaximumValue:(CGFloat)value;
- (CGFloat)stepValue;
- (void)setStepValue:(CGFloat)value;
- (BOOL)wraps;
- (void)setWraps:(BOOL)wraps;
- (BOOL)autorepeat;
- (void)setAutorepeat:(BOOL)autorepeat;
- (BOOL)isContinuous;
- (void)setContinuous:(BOOL)continuous;
- (void)setIncrementImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)incrementImageForState:(UIControlState)state;
- (void)setDecrementImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)decrementImageForState:(UIControlState)state;
- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state;
- (UIImage *)backgroundImageForState:(UIControlState)state;
- (void)setDividerImage:(UIImage *)image forLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState;
- (UIImage *)dividerImageForLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState;
@end

// --- UISegmentedControl ---------------------------------------

@interface UISegmentedControl : UIControl {
@public
    NSMutableArray *_segments;
    NSInteger _selectedSegmentIndex;
    BOOL _momentary;
    BOOL _apportionsSegmentWidthsByContent;
    UIColor *_selectedSegmentTintColor;
    NSMutableDictionary *_backgroundImages;
    NSMutableDictionary *_dividerImages;
    NSMutableDictionary *_titleTextAttributes;
}
- (id)initWithItems:(NSArray *)items;
- (void)insertSegmentWithTitle:(NSString *)title atIndex:(NSUInteger)segment animated:(BOOL)animated;
- (void)insertSegmentWithImage:(UIImage *)image atIndex:(NSUInteger)segment animated:(BOOL)animated;
- (void)removeSegmentAtIndex:(NSUInteger)segment animated:(BOOL)animated;
- (void)removeAllSegments;
- (void)setTitle:(NSString *)title forSegmentAtIndex:(NSUInteger)segment;
- (NSString *)titleForSegmentAtIndex:(NSUInteger)segment;
- (void)setImage:(UIImage *)image forSegmentAtIndex:(NSUInteger)segment;
- (UIImage *)imageForSegmentAtIndex:(NSUInteger)segment;
- (void)setWidth:(CGFloat)width forSegmentAtIndex:(NSUInteger)segment;
- (CGFloat)widthForSegmentAtIndex:(NSUInteger)segment;
- (void)setContentOffset:(CGSize)offset forSegmentAtIndex:(NSUInteger)segment;
- (CGSize)contentOffsetForSegmentAtIndex:(NSUInteger)segment;
- (void)setEnabled:(BOOL)enabled forSegmentAtIndex:(NSUInteger)segment;
- (BOOL)isEnabledForSegmentAtIndex:(NSUInteger)segment;
- (NSUInteger)numberOfSegments;
- (NSInteger)selectedSegmentIndex;
- (void)setSelectedSegmentIndex:(NSInteger)index;
- (BOOL)isMomentary;
- (void)setMomentary:(BOOL)momentary;
- (BOOL)apportionsSegmentWidthsByContent;
- (void)setApportionsSegmentWidthsByContent:(BOOL)apportions;
- (UIColor *)selectedSegmentTintColor;
- (void)setSelectedSegmentTintColor:(UIColor *)color;
- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state barMetrics:(NSInteger)metrics;
- (UIImage *)backgroundImageForState:(UIControlState)state barMetrics:(NSInteger)metrics;
- (void)setDividerImage:(UIImage *)image forLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState barMetrics:(NSInteger)metrics;
- (UIImage *)dividerImageForLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState barMetrics:(NSInteger)metrics;
- (void)setTitleTextAttributes:(NSDictionary *)attributes forState:(UIControlState)state;
- (NSDictionary *)titleTextAttributesForState:(UIControlState)state;
@end

// --- UIPageControl --------------------------------------------

@interface UIPageControl : UIControl {
@public
    NSInteger _numberOfPages;
    NSInteger _currentPage;
    BOOL _hidesForSinglePage;
    BOOL _defersCurrentPageDisplay;
    UIColor *_pageIndicatorTintColor;
    UIColor *_currentPageIndicatorTintColor;
    NSInteger _backgroundStyle;
    BOOL _allowsContinuousInteraction;
}
- (NSInteger)numberOfPages;
- (void)setNumberOfPages:(NSInteger)numberOfPages;
- (NSInteger)currentPage;
- (void)setCurrentPage:(NSInteger)currentPage;
- (BOOL)hidesForSinglePage;
- (void)setHidesForSinglePage:(BOOL)hides;
- (BOOL)defersCurrentPageDisplay;
- (void)setDefersCurrentPageDisplay:(BOOL)defers;
- (void)updateCurrentPageDisplay;
- (UIColor *)pageIndicatorTintColor;
- (void)setPageIndicatorTintColor:(UIColor *)color;
- (UIColor *)currentPageIndicatorTintColor;
- (void)setCurrentPageIndicatorTintColor:(UIColor *)color;
- (CGSize)sizeForNumberOfPages:(NSInteger)pageCount;
- (NSInteger)backgroundStyle;
- (void)setBackgroundStyle:(NSInteger)style;
- (BOOL)allowsContinuousInteraction;
- (void)setAllowsContinuousInteraction:(BOOL)allows;
- (void)gu_syncCurrentPage:(NSInteger)page;
@end

// --- UIRefreshControl -----------------------------------------

@interface UIRefreshControl : UIControl {
@public
    BOOL _refreshing;
    NSAttributedString *_attributedTitle;
}
- (void)beginRefreshing;
- (void)endRefreshing;
- (BOOL)isRefreshing;
- (NSAttributedString *)attributedTitle;
- (void)setAttributedTitle:(NSAttributedString *)title;
- (void)gu_syncRefreshing:(NSInteger)refreshing;
@end

// --- UIVisualEffectView ---------------------------------------

typedef NSInteger UIBlurEffectStyle;
enum {
    UIBlurEffectStyleExtraLight = 0,
    UIBlurEffectStyleLight = 1,
    UIBlurEffectStyleDark = 2,
    UIBlurEffectStyleRegular = 3,
    UIBlurEffectStyleProminent = 4,
    UIBlurEffectStyleSystemUltraThinMaterial = 5,
    UIBlurEffectStyleSystemThinMaterial = 6,
    UIBlurEffectStyleSystemMaterial = 7,
    UIBlurEffectStyleSystemThickMaterial = 8,
    UIBlurEffectStyleSystemChromeMaterial = 9
};

typedef NSInteger UIVibrancyEffectStyle;
enum {
    UIVibrancyEffectStyleLabel = 0,
    UIVibrancyEffectStyleSecondaryLabel = 1,
    UIVibrancyEffectStyleTertiaryLabel = 2,
    UIVibrancyEffectStyleQuaternaryLabel = 3,
    UIVibrancyEffectStyleFill = 4,
    UIVibrancyEffectStyleSecondaryFill = 5,
    UIVibrancyEffectStyleTertiaryFill = 6,
    UIVibrancyEffectStyleSeparator = 7
};

@interface UIVisualEffect : NSObject
@end

@interface UIBlurEffect : UIVisualEffect {
@public
    NSInteger _style;
}
+ (UIBlurEffect *)effectWithStyle:(UIBlurEffectStyle)style;
@end

@interface UIVibrancyEffect : UIVisualEffect {
@public
    UIBlurEffect *_blurEffect;
    NSInteger _vibrancyStyle;
}
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect;
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect
                                    style:(UIVibrancyEffectStyle)style;
@end

@interface UIVisualEffectView : UIView {
@public
    UIVisualEffect *_effect;
    UIView *_contentView;
}
- (id)initWithEffect:(UIVisualEffect *)effect;
- (UIVisualEffect *)effect;
- (void)setEffect:(UIVisualEffect *)effect;
- (UIView *)contentView;
@end

// --- UIProgressView -------------------------------------------

@interface UIProgressView : UIView {
@public
    float _progress;
    NSInteger _progressViewStyle;
    UIColor *_progressTintColor;
    UIColor *_trackTintColor;
    UIImage *_progressImage;
    UIImage *_trackImage;
    id _observedProgress;
}
- (id)initWithProgressViewStyle:(NSInteger)style;
- (float)progress;
- (void)setProgress:(float)progress;
- (void)setProgress:(float)progress animated:(BOOL)animated;
- (NSInteger)progressViewStyle;
- (void)setProgressViewStyle:(NSInteger)style;
- (UIColor *)progressTintColor;
- (void)setProgressTintColor:(UIColor *)color;
- (UIColor *)trackTintColor;
- (void)setTrackTintColor:(UIColor *)color;
- (UIImage *)progressImage;
- (void)setProgressImage:(UIImage *)image;
- (UIImage *)trackImage;
- (void)setTrackImage:(UIImage *)image;
- (id)observedProgress;
- (void)setObservedProgress:(id)progress;
@end

// --- UIActivityIndicatorView ----------------------------------

@interface UIActivityIndicatorView : UIView {
@public
    NSInteger _activityIndicatorViewStyle;
    BOOL _animating;
    BOOL _hidesWhenStopped;
    UIColor *_color;
}
- (id)initWithActivityIndicatorStyle:(NSInteger)style;
- (id)initWithStyle:(NSInteger)style;
- (void)startAnimating;
- (void)stopAnimating;
- (BOOL)isAnimating;
- (BOOL)animating;
- (void)setAnimating:(BOOL)animating;
- (void)setHidesWhenStopped:(BOOL)hides;
- (BOOL)hidesWhenStopped;
- (void)setActivityIndicatorViewStyle:(NSInteger)style;
- (NSInteger)activityIndicatorViewStyle;
- (void)setStyle:(NSInteger)style;
- (NSInteger)style;
- (void)setColor:(UIColor *)color;
- (UIColor *)color;
@end

// --- UITextPosition / UITextRange -----------------------------

// --- Gesture recognizers --------------------------------------
//
// Guest recognizers own the API surface; the host mirror
// recognizer runs the touch state machine and the drain
// path syncs state back through gu_syncGesture before
// target delivery, so handlers read current values.

typedef enum {
    UIGestureRecognizerStatePossible = 0,
    UIGestureRecognizerStateBegan = 1,
    UIGestureRecognizerStateChanged = 2,
    UIGestureRecognizerStateEnded = 3,
    UIGestureRecognizerStateCancelled = 4,
    UIGestureRecognizerStateFailed = 5,
    UIGestureRecognizerStateRecognized = 3
} UIGestureRecognizerState;

typedef enum {
    UISwipeGestureRecognizerDirectionRight = 1 << 0,
    UISwipeGestureRecognizerDirectionLeft = 1 << 1,
    UISwipeGestureRecognizerDirectionUp = 1 << 2,
    UISwipeGestureRecognizerDirectionDown = 1 << 3
} UISwipeGestureRecognizerDirection;

typedef enum {
    UIRectEdgeNone = 0,
    UIRectEdgeTop = 1 << 0,
    UIRectEdgeLeft = 1 << 1,
    UIRectEdgeBottom = 1 << 2,
    UIRectEdgeRight = 1 << 3,
    UIRectEdgeAll = UIRectEdgeTop | UIRectEdgeLeft | UIRectEdgeBottom |
                    UIRectEdgeRight
} UIRectEdge;

@protocol UIGestureRecognizerDelegate
@optional
- (BOOL)gestureRecognizerShouldBegin:(UIGestureRecognizer *)gestureRecognizer;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldRecognizeSimultaneouslyWithGestureRecognizer:
        (UIGestureRecognizer *)otherGestureRecognizer;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldRequireFailureOfGestureRecognizer:
        (UIGestureRecognizer *)otherGestureRecognizer;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldBeRequiredToFailByGestureRecognizer:
        (UIGestureRecognizer *)otherGestureRecognizer;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldReceiveTouch:(UITouch *)touch;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldReceivePress:(UIPress *)press;
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer
    shouldReceiveEvent:(UIEvent *)event;
@end

@interface UIGestureRecognizer : NSObject {
@public
    NSInteger _state;
    BOOL _enabled;
    UIView *_view;
    id _delegate;
    NSMutableArray *_targets;
    BOOL _cancelsTouchesInView;
    BOOL _delaysTouchesBegan;
    BOOL _delaysTouchesEnded;
    BOOL _requiresExclusiveTouchType;
    NSString *_name;
    NSMutableArray *_failRequirements;
    CGPoint _location;
    NSInteger _numberOfTouches;
    NSInteger _kind;
    BOOL _bridgeCreated;
    NSArray *_allowedPressTypes;
}
- (id)initWithTarget:(id)target action:(SEL)action;
- (void)addTarget:(id)target action:(SEL)action;
- (void)removeTarget:(id)target action:(SEL)action;
- (NSInteger)state;
- (UIView *)view;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (BOOL)cancelsTouchesInView;
- (void)setCancelsTouchesInView:(BOOL)cancels;
- (BOOL)delaysTouchesBegan;
- (void)setDelaysTouchesBegan:(BOOL)delays;
- (BOOL)delaysTouchesEnded;
- (void)setDelaysTouchesEnded:(BOOL)delays;
- (BOOL)requiresExclusiveTouchType;
- (void)setRequiresExclusiveTouchType:(BOOL)requires;
- (NSArray *)allowedPressTypes;
- (void)setAllowedPressTypes:(NSArray *)pressTypes;
- (NSString *)name;
- (void)setName:(NSString *)name;
- (void)requireGestureRecognizerToFail:(UIGestureRecognizer *)other;
- (BOOL)canPreventGestureRecognizer:(UIGestureRecognizer *)other;
- (BOOL)canBePreventedByGestureRecognizer:(UIGestureRecognizer *)other;
- (BOOL)shouldRequireFailureOfGestureRecognizer:(UIGestureRecognizer *)other;
- (BOOL)shouldBeRequiredToFailByGestureRecognizer:(UIGestureRecognizer *)other;
- (CGPoint)locationInView:(UIView *)view;
- (CGPoint)locationOfTouch:(NSUInteger)touchIndex inView:(UIView *)view;
- (NSUInteger)numberOfTouches;
- (void)reset;
- (void)touchesBegan:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesMoved:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesEnded:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)touchesCancelled:(NSSet *)touches withEvent:(UIEvent *)event;
- (void)pressesBegan:(NSSet *)presses withEvent:(UIEvent *)event;
- (void)pressesChanged:(NSSet *)presses withEvent:(UIEvent *)event;
- (void)pressesEnded:(NSSet *)presses withEvent:(UIEvent *)event;
- (void)pressesCancelled:(NSSet *)presses withEvent:(UIEvent *)event;
- (void)gu_syncGestureState:(NSInteger)state locationX:(double)x
    locationY:(double)y translationX:(double)tx translationY:(double)ty
    velocityX:(double)vx velocityY:(double)vy scale:(double)scale
    rotation:(double)rotation touchCount:(NSInteger)touchCount;
- (BOOL)gu_shouldBegin;
- (BOOL)gu_shouldRecognizeSimultaneouslyWith:(UIGestureRecognizer *)other;
- (BOOL)gu_shouldReceiveTouch:(UITouch *)touch;
- (void)gu_bridgeProps;
- (NSInteger)gu_kind;
@end

@interface UITapGestureRecognizer : UIGestureRecognizer {
@public
    NSUInteger _numberOfTapsRequired;
    NSUInteger _numberOfTouchesRequired;
    NSInteger _buttonMask;
}
- (NSUInteger)numberOfTapsRequired;
- (void)setNumberOfTapsRequired:(NSUInteger)taps;
- (NSUInteger)numberOfTouchesRequired;
- (void)setNumberOfTouchesRequired:(NSUInteger)touches;
- (NSInteger)buttonMask;
- (void)setButtonMask:(NSInteger)mask;
@end

@interface UILongPressGestureRecognizer : UIGestureRecognizer {
@public
    NSTimeInterval _minimumPressDuration;
    NSUInteger _numberOfTouchesRequired;
    NSUInteger _numberOfTapsRequired;
    CGFloat _allowableMovement;
    NSInteger _buttonMask;
}
- (NSTimeInterval)minimumPressDuration;
- (void)setMinimumPressDuration:(NSTimeInterval)duration;
- (NSUInteger)numberOfTouchesRequired;
- (void)setNumberOfTouchesRequired:(NSUInteger)touches;
- (NSUInteger)numberOfTapsRequired;
- (void)setNumberOfTapsRequired:(NSUInteger)taps;
- (CGFloat)allowableMovement;
- (void)setAllowableMovement:(CGFloat)movement;
- (NSInteger)buttonMask;
- (void)setButtonMask:(NSInteger)mask;
@end

@interface UIPanGestureRecognizer : UIGestureRecognizer {
@public
    CGPoint _translation;
    CGPoint _velocity;
    NSUInteger _minimumNumberOfTouches;
    NSUInteger _maximumNumberOfTouches;
    NSInteger _buttonMask;
}
- (CGPoint)translationInView:(UIView *)view;
- (void)setTranslation:(CGPoint)translation inView:(UIView *)view;
- (CGPoint)velocityInView:(UIView *)view;
- (NSUInteger)minimumNumberOfTouches;
- (void)setMinimumNumberOfTouches:(NSUInteger)touches;
- (NSUInteger)maximumNumberOfTouches;
- (void)setMaximumNumberOfTouches:(NSUInteger)touches;
- (NSInteger)buttonMask;
- (void)setButtonMask:(NSInteger)mask;
@end

@interface UIScreenEdgePanGestureRecognizer : UIPanGestureRecognizer {
@public
    NSInteger _edges;
}
- (NSInteger)edges;
- (void)setEdges:(NSInteger)edges;
@end

@interface UISwipeGestureRecognizer : UIGestureRecognizer {
@public
    NSInteger _direction;
    NSUInteger _numberOfTouchesRequired;
    NSInteger _buttonMask;
}
- (NSInteger)direction;
- (void)setDirection:(NSInteger)direction;
- (NSUInteger)numberOfTouchesRequired;
- (void)setNumberOfTouchesRequired:(NSUInteger)touches;
- (NSInteger)buttonMask;
- (void)setButtonMask:(NSInteger)mask;
@end

@interface UIPinchGestureRecognizer : UIGestureRecognizer {
@public
    CGFloat _scale;
    CGFloat _velocity;
}
- (CGFloat)scale;
- (void)setScale:(CGFloat)scale;
- (CGFloat)velocity;
@end

@interface UIRotationGestureRecognizer : UIGestureRecognizer {
@public
    CGFloat _rotation;
    CGFloat _velocity;
}
- (CGFloat)rotation;
- (void)setRotation:(CGFloat)rotation;
- (CGFloat)velocity;
@end

// Zero-method shell: the class registers so class probes
// pass; hover input has no host source yet.
@interface UIHoverGestureRecognizer : UIGestureRecognizer
@end

@interface UITextPosition : NSObject {
@public
    NSInteger _offset;
}
+ (id)positionWithOffset:(NSInteger)offset;
- (NSInteger)offset;
@end

@interface UITextRange : NSObject {
@public
    UITextPosition *_start;
    UITextPosition *_end;
}
+ (id)rangeWithStart:(UITextPosition *)start end:(UITextPosition *)end;
- (UITextPosition *)start;
- (UITextPosition *)end;
- (BOOL)isEmpty;
@end

// Zero-method shell: the class registers so class probes
// pass; tokenization granularity stays character-level in
// the position methods above.
@interface UITextInputStringTokenizer : NSObject
@end

// --- UITextField ----------------------------------------------

@interface UITextField : UIControl {
@public
    NSMutableString *_text;
    NSString *_placeholder;
    UIFont *_font;
    UIColor *_textColor;
    NSInteger _textAlignment;
    NSInteger _borderStyle;
    id _delegate;
    BOOL _editing;
    BOOL _secureTextEntry;
    NSInteger _keyboardType;
    NSInteger _returnKeyType;
    NSInteger _autocapitalizationType;
    NSInteger _autocorrectionType;
    NSInteger _spellCheckingType;
    NSInteger _keyboardAppearance;
    NSInteger _clearButtonMode;
    BOOL _clearsOnBeginEditing;
    BOOL _adjustsFontSizeToFitWidth;
    CGFloat _minimumFontSize;
    BOOL _enablesReturnKeyAutomatically;
    NSRange _selectedRange;
    UIView *_leftView;
    NSInteger _leftViewMode;
    UIView *_rightView;
    NSInteger _rightViewMode;
    UIView *_inputView;
    UIView *_inputAccessoryView;
    id _attributedText;
    id _attributedPlaceholder;
    NSDictionary *_typingAttributes;
    NSString *_textContentType;
    NSRange _markedRange;
    BOOL _hasMarkedText;
}
- (NSString *)text;
- (void)setText:(NSString *)text;
- (NSString *)placeholder;
- (void)setPlaceholder:(NSString *)placeholder;
- (UIFont *)font;
- (void)setFont:(UIFont *)font;
- (UIColor *)textColor;
- (void)setTextColor:(UIColor *)color;
- (NSInteger)textAlignment;
- (void)setTextAlignment:(NSInteger)alignment;
- (NSInteger)borderStyle;
- (void)setBorderStyle:(NSInteger)style;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isEditing;
- (BOOL)isSecureTextEntry;
- (void)setSecureTextEntry:(BOOL)secure;
- (NSInteger)keyboardType;
- (void)setKeyboardType:(NSInteger)type;
- (NSInteger)returnKeyType;
- (void)setReturnKeyType:(NSInteger)type;
- (NSInteger)autocapitalizationType;
- (void)setAutocapitalizationType:(NSInteger)type;
- (NSInteger)autocorrectionType;
- (void)setAutocorrectionType:(NSInteger)type;
- (NSInteger)spellCheckingType;
- (void)setSpellCheckingType:(NSInteger)type;
- (NSInteger)keyboardAppearance;
- (void)setKeyboardAppearance:(NSInteger)appearance;
- (NSInteger)clearButtonMode;
- (void)setClearButtonMode:(NSInteger)mode;
- (BOOL)clearsOnBeginEditing;
- (void)setClearsOnBeginEditing:(BOOL)clears;
- (BOOL)adjustsFontSizeToFitWidth;
- (void)setAdjustsFontSizeToFitWidth:(BOOL)adjusts;
- (CGFloat)minimumFontSize;
- (void)setMinimumFontSize:(CGFloat)size;
- (BOOL)enablesReturnKeyAutomatically;
- (void)setEnablesReturnKeyAutomatically:(BOOL)enables;
- (NSRange)selectedRange;
- (void)setSelectedRange:(NSRange)range;
- (UITextRange *)selectedTextRange;
- (void)setSelectedTextRange:(UITextRange *)range;
- (UITextPosition *)beginningOfDocument;
- (UITextPosition *)endOfDocument;
- (UITextPosition *)positionFromPosition:(UITextPosition *)position offset:(NSInteger)offset;
- (UITextPosition *)positionFromPosition:(UITextPosition *)position inDirection:(NSInteger)direction offset:(NSInteger)offset;
- (NSInteger)comparePosition:(UITextPosition *)position toPosition:(UITextPosition *)other;
- (NSInteger)offsetFromPosition:(UITextPosition *)from toPosition:(UITextPosition *)to;
- (UITextPosition *)positionWithinRange:(UITextRange *)range farthestInDirection:(NSInteger)direction;
- (UITextRange *)characterRangeByExtendingPosition:(UITextPosition *)position inDirection:(NSInteger)direction;
- (NSString *)textInRange:(UITextRange *)range;
- (void)replaceRange:(UITextRange *)range withText:(NSString *)text;
- (UITextRange *)markedTextRange;
- (void)setMarkedText:(NSString *)markedText selectedRange:(NSRange)selectedRange;
- (void)unmarkText;
- (id)tokenizer;
- (void)scrollRangeToVisible:(NSRange)range;

- (UIView *)leftView;
- (void)setLeftView:(UIView *)view;
- (NSInteger)leftViewMode;
- (void)setLeftViewMode:(NSInteger)mode;
- (UIView *)rightView;
- (void)setRightView:(UIView *)view;
- (NSInteger)rightViewMode;
- (void)setRightViewMode:(NSInteger)mode;
- (UIView *)inputView;
- (void)setInputView:(UIView *)view;
- (UIView *)inputAccessoryView;
- (void)setInputAccessoryView:(UIView *)view;
- (id)attributedText;
- (void)setAttributedText:(id)text;
- (id)attributedPlaceholder;
- (void)setAttributedPlaceholder:(id)text;
- (NSDictionary *)typingAttributes;
- (void)setTypingAttributes:(NSDictionary *)attributes;
- (NSString *)textContentType;
- (void)setTextContentType:(NSString *)type;
- (void)insertText:(NSString *)text;
- (void)deleteBackward;
- (BOOL)hasText;
- (CGRect)textRectForBounds:(CGRect)bounds;
- (CGRect)editingRectForBounds:(CGRect)bounds;
- (CGRect)placeholderRectForBounds:(CGRect)bounds;
- (CGRect)leftViewRectForBounds:(CGRect)bounds;
- (CGRect)rightViewRectForBounds:(CGRect)bounds;
- (CGRect)clearButtonRectForBounds:(CGRect)bounds;
@end

@protocol UITextFieldDelegate
- (BOOL)textFieldShouldBeginEditing:(UITextField *)textField;
- (void)textFieldDidBeginEditing:(UITextField *)textField;
- (BOOL)textFieldShouldEndEditing:(UITextField *)textField;
- (void)textFieldDidEndEditing:(UITextField *)textField;
- (BOOL)textField:(UITextField *)textField shouldChangeCharactersInRange:(NSRange)range replacementString:(NSString *)string;
- (BOOL)textFieldShouldClear:(UITextField *)textField;
- (BOOL)textFieldShouldReturn:(UITextField *)textField;
- (void)textFieldDidChangeSelection:(UITextField *)textField;
@end

// --- UIImageView ----------------------------------------------

@interface UIImageView : UIView {
@public
    UIImage *_image;
    UIImage *_highlightedImage;
    BOOL _highlighted;
    NSMutableArray *_animationImages;
    double _animationDuration;
    NSInteger _animationRepeatCount;
    BOOL _animating;
}
- (id)initWithImage:(UIImage *)image;
- (id)initWithImage:(UIImage *)image highlightedImage:(UIImage *)highlightedImage;
- (UIImage *)image;
- (void)setImage:(UIImage *)image;
- (UIImage *)highlightedImage;
- (void)setHighlightedImage:(UIImage *)image;
- (BOOL)isHighlighted;
- (void)setHighlighted:(BOOL)highlighted;
- (NSArray *)animationImages;
- (void)setAnimationImages:(NSArray *)images;
- (double)animationDuration;
- (void)setAnimationDuration:(double)duration;
- (NSInteger)animationRepeatCount;
- (void)setAnimationRepeatCount:(NSInteger)count;
- (void)startAnimating;
- (void)stopAnimating;
- (BOOL)isAnimating;
@end

// --- UIColor --------------------------------------------------

@interface UIColor : NSObject {
@public
    double _r;
    double _g;
    double _b;
    double _a;
    double _darkR;
    double _darkG;
    double _darkB;
    double _darkA;
    BOOL _isDynamic;
    UIImage *_patternImage;
}
+ (UIColor *)colorWithRed:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha;
+ (UIColor *)colorWithWhite:(CGFloat)white alpha:(CGFloat)alpha;
+ (UIColor *)colorWithHue:(CGFloat)hue saturation:(CGFloat)saturation brightness:(CGFloat)brightness alpha:(CGFloat)alpha;
+ (UIColor *)colorWithDisplayP3Red:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha;
+ (UIColor *)colorWithCGColor:(CGColorRef)cgColor;
+ (UIColor *)colorWithPatternImage:(UIImage *)image;
+ (UIColor *)colorNamed:(NSString *)name;
+ (UIColor *)blackColor;
+ (UIColor *)whiteColor;
+ (UIColor *)clearColor;
+ (UIColor *)redColor;
+ (UIColor *)greenColor;
+ (UIColor *)blueColor;
+ (UIColor *)cyanColor;
+ (UIColor *)magentaColor;
+ (UIColor *)yellowColor;
+ (UIColor *)orangeColor;
+ (UIColor *)purpleColor;
+ (UIColor *)brownColor;
+ (UIColor *)grayColor;
+ (UIColor *)darkGrayColor;
+ (UIColor *)lightGrayColor;
+ (UIColor *)labelColor;
+ (UIColor *)secondaryLabelColor;
+ (UIColor *)tertiaryLabelColor;
+ (UIColor *)quaternaryLabelColor;
+ (UIColor *)placeholderTextColor;
+ (UIColor *)separatorColor;
+ (UIColor *)opaqueSeparatorColor;
+ (UIColor *)linkColor;
+ (UIColor *)systemBackgroundColor;
+ (UIColor *)secondarySystemBackgroundColor;
+ (UIColor *)tertiarySystemBackgroundColor;
+ (UIColor *)systemGroupedBackgroundColor;
+ (UIColor *)secondarySystemGroupedBackgroundColor;
+ (UIColor *)tertiarySystemGroupedBackgroundColor;
+ (UIColor *)systemBlueColor;
+ (UIColor *)systemGreenColor;
+ (UIColor *)systemIndigoColor;
+ (UIColor *)systemOrangeColor;
+ (UIColor *)systemPinkColor;
+ (UIColor *)systemPurpleColor;
+ (UIColor *)systemRedColor;
+ (UIColor *)systemTealColor;
+ (UIColor *)systemYellowColor;
+ (UIColor *)systemMintColor;
+ (UIColor *)systemCyanColor;
+ (UIColor *)systemGrayColor;
+ (UIColor *)systemGray2Color;
+ (UIColor *)systemGray3Color;
+ (UIColor *)systemGray4Color;
+ (UIColor *)systemGray5Color;
+ (UIColor *)systemGray6Color;
+ (UIColor *)systemFillColor;
+ (UIColor *)secondarySystemFillColor;
+ (UIColor *)tertiarySystemFillColor;
+ (UIColor *)quaternarySystemFillColor;
+ (UIColor *)lightTextColor;
+ (UIColor *)darkTextColor;
- (id)initWithRed:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha;
- (id)initWithWhite:(CGFloat)white alpha:(CGFloat)alpha;
- (id)initWithHue:(CGFloat)hue saturation:(CGFloat)saturation brightness:(CGFloat)brightness alpha:(CGFloat)alpha;
- (BOOL)getRed:(CGFloat *)red green:(CGFloat *)green blue:(CGFloat *)blue alpha:(CGFloat *)alpha;
- (BOOL)getWhite:(CGFloat *)white alpha:(CGFloat *)alpha;
- (BOOL)getHue:(CGFloat *)hue saturation:(CGFloat *)saturation brightness:(CGFloat *)brightness alpha:(CGFloat *)alpha;
- (CGColorRef)CGColor;
- (UIColor *)colorWithAlphaComponent:(CGFloat)alpha;
- (UIColor *)resolvedColorWithTraitCollection:(UITraitCollection *)traitCollection;
- (void)setFill;
- (void)setStroke;
- (void)set;
@end

// --- UIFont ---------------------------------------------------

@interface UIFont : NSObject {
@public
    double _size;
    double _weight;
    BOOL _italic;
    BOOL _mono;
    BOOL _monoDigits;
    NSString *_name;
    NSString *_familyName;
}
+ (UIFont *)systemFontOfSize:(CGFloat)size;
+ (UIFont *)systemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight;
+ (UIFont *)boldSystemFontOfSize:(CGFloat)size;
+ (UIFont *)italicSystemFontOfSize:(CGFloat)size;
+ (UIFont *)monospacedSystemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight;
+ (UIFont *)monospacedDigitSystemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight;
+ (UIFont *)fontWithName:(NSString *)name size:(CGFloat)size;
+ (UIFont *)fontWithDescriptor:(UIFontDescriptor *)descriptor size:(CGFloat)size;
+ (UIFont *)preferredFontForTextStyle:(NSString *)style;
+ (UIFont *)preferredFontForTextStyle:(NSString *)style
        compatibleWithTraitCollection:(UITraitCollection *)traitCollection;
+ (CGFloat)systemFontSize;
+ (CGFloat)smallSystemFontSize;
+ (CGFloat)labelFontSize;
+ (CGFloat)buttonFontSize;
+ (NSArray *)familyNames;
+ (NSArray *)fontNamesForFamilyName:(NSString *)familyName;
- (CGFloat)pointSize;
- (NSString *)fontName;
- (NSString *)familyName;
- (CGFloat)ascender;
- (CGFloat)descender;
- (CGFloat)capHeight;
- (CGFloat)xHeight;
- (CGFloat)lineHeight;
- (CGFloat)leading;
- (UIFont *)fontWithSize:(CGFloat)size;
- (UIFontDescriptor *)fontDescriptor;
@end

@interface UIFontDescriptor : NSObject {
@public
    NSString *_name;
    double _size;
    double _weight;
    BOOL _italic;
    BOOL _mono;
}
+ (UIFontDescriptor *)fontDescriptorWithName:(NSString *)name size:(CGFloat)size;
+ (UIFontDescriptor *)fontDescriptorWithFontAttributes:(NSDictionary *)attributes;
- (UIFontDescriptor *)fontDescriptorWithSize:(CGFloat)size;
- (UIFontDescriptor *)fontDescriptorWithSymbolicTraits:(NSUInteger)traits;
- (UIFontDescriptor *)fontDescriptorWithFace:(NSString *)face;
- (NSString *)postscriptName;
- (CGFloat)pointSize;
- (NSUInteger)symbolicTraits;
- (NSDictionary *)fontAttributes;
@end

// --- UIImage --------------------------------------------------

@interface UIImageConfiguration : NSObject
@end

@interface UIImageSymbolConfiguration : UIImageConfiguration {
@public
    double _pointSize;
    double _weight;
    NSInteger _scale;
    NSString *_textStyle;
}
+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize;
+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize
                                                    weight:(UIFontWeight)weight;
+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize
                                                    weight:(UIFontWeight)weight
                                                     scale:(UIImageSymbolScale)scale;
+ (UIImageSymbolConfiguration *)configurationWithScale:(UIImageSymbolScale)scale;
+ (UIImageSymbolConfiguration *)configurationWithTextStyle:(NSString *)style;
+ (UIImageSymbolConfiguration *)configurationWithTextStyle:(NSString *)style
                                                     scale:(UIImageSymbolScale)scale;
+ (UIImageSymbolConfiguration *)configurationWithFont:(UIFont *)font;
+ (UIImageSymbolConfiguration *)configurationWithFont:(UIFont *)font
                                                scale:(UIImageSymbolScale)scale;
- (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize;
- (UIImageSymbolConfiguration *)configurationWithScale:(UIImageSymbolScale)scale;
- (CGFloat)pointSize;
- (UIFontWeight)weight;
- (UIImageSymbolScale)scale;
@end

@interface UIImage : NSObject {
@public
    NSInteger _kind;
    NSString *_name;
    double _pointSize;
    double _weight;
    NSInteger _symbolScale;
    double _width;
    double _height;
    double _scale;
    NSInteger _renderingMode;
    UIColor *_tintColor;
    UIEdgeInsets _capInsets;
    NSInteger _resizingMode;
    unsigned long _hostToken;
}
+ (UIImage *)systemImageNamed:(NSString *)name;
+ (UIImage *)systemImageNamed:(NSString *)name
            withConfiguration:(UIImageSymbolConfiguration *)configuration;
+ (UIImage *)systemImageNamed:(NSString *)name
    compatibleWithTraitCollection:(UITraitCollection *)traitCollection;
+ (UIImage *)imageNamed:(NSString *)name;
+ (UIImage *)imageNamed:(NSString *)name inBundle:(NSBundle *)bundle
    compatibleWithTraitCollection:(UITraitCollection *)traitCollection;
+ (UIImage *)imageWithData:(NSData *)data;
+ (UIImage *)imageWithData:(NSData *)data scale:(CGFloat)scale;
+ (UIImage *)imageWithContentsOfFile:(NSString *)path;
- (CGSize)size;
- (CGFloat)scale;
- (UIImageRenderingMode)renderingMode;
- (UIImage *)imageWithRenderingMode:(UIImageRenderingMode)mode;
- (UIImage *)withTintColor:(UIColor *)color;
- (UIImage *)withTintColor:(UIColor *)color renderingMode:(UIImageRenderingMode)mode;
- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)insets;
- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)insets
                            resizingMode:(UIImageResizingMode)mode;
- (UIEdgeInsets)capInsets;
- (UIImageResizingMode)resizingMode;
- (UIImageSymbolConfiguration *)symbolConfiguration;
- (UIImage *)applySymbolConfiguration:(UIImageSymbolConfiguration *)configuration;
- (BOOL)isSymbolImage;
- (id)CGImage;
- (NSInteger)imageOrientation;
- (NSArray *)images;
- (double)duration;
- (UIEdgeInsets)alignmentRectInsets;
- (UIImage *)imageWithAlignmentRectInsets:(UIEdgeInsets)insets;
@end

// --- UIScreen / UIDevice --------------------------------------

@interface UIScreen : NSObject {
@public
    double _brightness;
    BOOL _captured;
    BOOL _wantsDimming;
    NSInteger _overscan;
    NSInteger _maximumFramesPerSecond;
}
+ (UIScreen *)mainScreen;
- (CGRect)bounds;
- (CGRect)applicationFrame;
- (CGFloat)scale;
- (CGFloat)nativeScale;
- (CGRect)nativeBounds;
- (CGFloat)brightness;
- (void)setBrightness:(CGFloat)brightness;
- (BOOL)isCaptured;
- (BOOL)wantsSoftwareDimming;
- (void)setWantsSoftwareDimming:(BOOL)wants;
- (NSInteger)overscanCompensation;
- (void)setOverscanCompensation:(NSInteger)compensation;
- (NSInteger)maximumFramesPerSecond;
- (UITraitCollection *)traitCollection;
- (id)coordinateSpace;
- (id)fixedCoordinateSpace;
- (UIScreen *)mirroredScreen;
- (id)currentMode;
- (NSArray *)availableModes;
- (id)preferredMode;
- (UIView *)snapshotViewAfterScreenUpdates:(BOOL)afterUpdates;
- (UIView *)focusedView;
- (id)displayLinkWithTarget:(id)target selector:(SEL)selector;
@end

@interface UIDevice : NSObject {
@public
    BOOL _batteryMonitoring;
    BOOL _proximityMonitoring;
    BOOL _orientationNotifications;
    NSUUID *_vendorIdentifier;
}
+ (UIDevice *)currentDevice;
- (NSString *)name;
- (NSString *)model;
- (NSString *)localizedModel;
- (NSString *)systemName;
- (NSString *)systemVersion;
- (UIUserInterfaceIdiom)userInterfaceIdiom;
- (NSUUID *)identifierForVendor;
- (BOOL)isMultitaskingSupported;
- (BOOL)isBatteryMonitoringEnabled;
- (void)setBatteryMonitoringEnabled:(BOOL)enabled;
- (float)batteryLevel;
- (UIDeviceBatteryState)batteryState;
- (BOOL)isProximityMonitoringEnabled;
- (void)setProximityMonitoringEnabled:(BOOL)enabled;
- (BOOL)proximityState;
- (UIDeviceOrientation)orientation;
- (BOOL)generatesDeviceOrientationNotifications;
- (void)beginGeneratingDeviceOrientationNotifications;
- (void)endGeneratingDeviceOrientationNotifications;
- (void)playInputClick;
@end

// --- UIWindow -------------------------------------------------

@interface UIWindow : UIView {
@public
    UIViewController *_rootViewController;
    UIWindowLevel _windowLevel;
    BOOL _isKeyWindow;
    UIScreen *_screen;
    UIWindowScene *_windowScene;
}
- (id)initWithWindowScene:(UIWindowScene *)scene;
- (UIViewController *)rootViewController;
- (void)setRootViewController:(UIViewController *)viewController;
- (void)makeKeyAndVisible;
- (void)makeKeyWindow;
- (BOOL)isKeyWindow;
- (void)becomeKeyWindow;
- (void)resignKeyWindow;
- (UIWindowLevel)windowLevel;
- (void)setWindowLevel:(UIWindowLevel)level;
- (UIScreen *)screen;
- (UIWindowScene *)windowScene;
- (UIWindowScene *)_windowHostingScene;
- (void)sendEvent:(UIEvent *)event;
@end

// --- UIScene / UIWindowScene --------------------------------
// The launcher runs one foreground scene. SwiftUI's hosting
// view gates its CADisplayLink update cycle on
// window._windowHostingScene != nil plus the observed
// scene's activationState == foregroundActive; without a
// real scene it falls back to timer/async renders and the
// Button label view is dropped after a tap (v0.248.0).

@interface UIScene : NSObject {
@public
    id _delegate;
    NSString *_title;
}
- (NSInteger)activationState;
- (id)session;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
@end

@interface UIWindowScene : UIScene {
@public
    UIWindow *_keyWindow;
}
+ (UIWindowScene *)gu_sharedScene;
- (NSArray *)windows;
- (UIWindow *)keyWindow;
- (UIScreen *)screen;
- (NSInteger)interfaceOrientation;
- (UITraitCollection *)traitCollection;
- (id)coordinateSpace;
- (id)fixedCoordinateSpace;
@end

// --- Bar items (storage only in slice 1) ----------------------

@interface UIBarItem : NSObject {
@public
    NSString *_title;
    UIImage *_image;
    BOOL _enabled;
    NSInteger _tag;
    UIEdgeInsets _imageInsets;
    double _width;
}
- (double)width;
- (void)setWidth:(double)width;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (UIImage *)image;
- (void)setImage:(UIImage *)image;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (NSInteger)tag;
- (void)setTag:(NSInteger)tag;
- (UIEdgeInsets)imageInsets;
- (void)setImageInsets:(UIEdgeInsets)insets;
@end

@interface UIBarButtonItem : UIBarItem {
@public
    NSInteger _style;
    id _target;
    SEL _action;
    UIView *_customView;
    NSInteger _systemItem;
    BOOL _systemItemSet;
    UIViewController *_navOwner;
    NSInteger _navSide;
    id _toolbarOwner;
    NSInteger _toolbarIndex;
}
- (id)initWithTitle:(NSString *)title style:(NSInteger)style
             target:(id)target action:(SEL)action;
- (id)initWithImage:(UIImage *)image style:(NSInteger)style
             target:(id)target action:(SEL)action;
- (id)initWithBarButtonSystemItem:(NSInteger)systemItem
                           target:(id)target action:(SEL)action;
- (id)initWithCustomView:(UIView *)customView;
- (NSInteger)style;
- (id)target;
- (void)setTarget:(id)target;
- (SEL)action;
- (void)setAction:(SEL)action;
- (UIView *)customView;
- (void)setCustomView:(UIView *)view;
- (void)gu_resync_toolbar;
@end

@interface UINavigationItem : NSObject {
@public
    NSString *_title;
    NSString *_prompt;
    BOOL _hidesBackButton;
    UIBarButtonItem *_backBarButtonItem;
    UIBarButtonItem *_leftBarButtonItem;
    UIBarButtonItem *_rightBarButtonItem;
    NSArray *_leftBarButtonItems;
    NSArray *_rightBarButtonItems;
    UIView *_titleView;
    BOOL _largeTitleDisplayModeSet;
    NSInteger _largeTitleDisplayMode;
    UIViewController *_owner;
}
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (NSString *)prompt;
- (void)setPrompt:(NSString *)prompt;
- (BOOL)hidesBackButton;
- (void)setHidesBackButton:(BOOL)hides;
- (UIBarButtonItem *)backBarButtonItem;
- (void)setBackBarButtonItem:(UIBarButtonItem *)item;
- (UIBarButtonItem *)leftBarButtonItem;
- (void)setLeftBarButtonItem:(UIBarButtonItem *)item;
- (UIBarButtonItem *)rightBarButtonItem;
- (void)setRightBarButtonItem:(UIBarButtonItem *)item;
- (NSArray *)leftBarButtonItems;
- (void)setLeftBarButtonItems:(NSArray *)items;
- (NSArray *)rightBarButtonItems;
- (void)setRightBarButtonItems:(NSArray *)items;
- (UIView *)titleView;
- (void)setTitleView:(UIView *)view;
- (NSInteger)largeTitleDisplayMode;
- (void)setLargeTitleDisplayMode:(NSInteger)mode;
@end

@interface UITabBarItem : UIBarItem {
@public
    UIImage *_selectedImage;
    NSString *_badgeValue;
    UIViewController *_owner;
}
- (id)initWithTitle:(NSString *)title image:(UIImage *)image tag:(NSInteger)tag;
- (id)initWithTitle:(NSString *)title image:(UIImage *)image
      selectedImage:(UIImage *)selectedImage;
- (UIImage *)selectedImage;
- (void)setSelectedImage:(UIImage *)image;
- (NSString *)badgeValue;
- (void)setBadgeValue:(NSString *)value;
@end

// --- UIViewController -----------------------------------------

@interface UIViewController : UIResponder {
@public
    UIView *_view;
    NSString *_title;
    BOOL _viewLoaded;
    BOOL _appearing;
    UIViewController *_parentViewController;
    UIViewController *_presentedViewController;
    UIViewController *_presentingViewController;
    NSMutableArray *_childViewControllers;
    UINavigationItem *_navigationItem;
    UITabBarItem *_tabBarItem;
    NSInteger _modalPresentationStyle;
    NSInteger _modalTransitionStyle;
    BOOL _definesPresentationContext;
    BOOL _providesPresentationContextTransitionStyle;
    BOOL _isBeingPresented;
    BOOL _isBeingDismissed;
    CGSize _preferredContentSize;
    NSInteger _edgesForExtendedLayout;
    BOOL _extendedLayoutIncludesOpaqueBars;
    BOOL _editing;
    NSArray *_toolbarItems;
    NSString *_restorationIdentifier;
    BOOL _guSuppressAppearanceForward;
    NSString *_nibName;
    UIStoryboard *_storyboard;
}
- (id)initWithNibName:(NSString *)nibName bundle:(NSBundle *)bundle;
- (UIStoryboard *)storyboard;
- (void)setStoryboard:(UIStoryboard *)storyboard;
- (void)performSegueWithIdentifier:(NSString *)identifier sender:(id)sender;
- (void)prepareForSegue:(UIStoryboardSegue *)segue sender:(id)sender;
- (UIView *)view;
- (void)setView:(UIView *)view;
- (void)loadView;
- (void)viewDidLoad;
- (void)viewWillAppear:(BOOL)animated;
- (void)viewDidAppear:(BOOL)animated;
- (void)viewWillDisappear:(BOOL)animated;
- (void)viewDidDisappear:(BOOL)animated;
- (void)viewWillLayoutSubviews;
- (void)viewDidLayoutSubviews;
- (BOOL)isViewLoaded;
- (UIView *)viewIfLoaded;
- (void)loadViewIfNeeded;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (UIViewController *)parentViewController;
- (UIViewController *)presentedViewController;
- (UIViewController *)presentingViewController;
- (NSArray *)childViewControllers;
- (void)addChildViewController:(UIViewController *)child;
- (void)removeFromParentViewController;
- (void)willMoveToParentViewController:(UIViewController *)parent;
- (void)didMoveToParentViewController:(UIViewController *)parent;
- (void)presentViewController:(UIViewController *)viewController
                     animated:(BOOL)animated
                   completion:(void (^)(void))completion;
- (void)dismissViewControllerAnimated:(BOOL)animated
                           completion:(void (^)(void))completion;
- (BOOL)isBeingPresented;
- (BOOL)isBeingDismissed;
- (BOOL)isMovingToParentViewController;
- (BOOL)isMovingFromParentViewController;
- (id)navigationController;
- (id)tabBarController;
- (id)splitViewController;
- (UINavigationItem *)navigationItem;
- (UITabBarItem *)tabBarItem;
- (void)setTabBarItem:(UITabBarItem *)item;
- (void)didReceiveMemoryWarning;
- (NSInteger)preferredStatusBarStyle;
- (BOOL)prefersStatusBarHidden;
- (NSInteger)preferredStatusBarUpdateAnimation;
- (void)setNeedsStatusBarAppearanceUpdate;
- (BOOL)shouldAutorotate;
- (NSUInteger)supportedInterfaceOrientations;
- (NSInteger)preferredInterfaceOrientationForPresentation;
- (UITraitCollection *)traitCollection;
- (BOOL)definesPresentationContext;
- (void)setDefinesPresentationContext:(BOOL)defines;
- (BOOL)providesPresentationContextTransitionStyle;
- (void)setProvidesPresentationContextTransitionStyle:(BOOL)provides;
- (NSInteger)modalPresentationStyle;
- (void)setModalPresentationStyle:(NSInteger)style;
- (NSInteger)modalTransitionStyle;
- (void)setModalTransitionStyle:(NSInteger)style;
- (CGSize)preferredContentSize;
- (void)setPreferredContentSize:(CGSize)size;
- (NSInteger)edgesForExtendedLayout;
- (void)setEdgesForExtendedLayout:(NSInteger)edges;
- (BOOL)extendedLayoutIncludesOpaqueBars;
- (void)setExtendedLayoutIncludesOpaqueBars:(BOOL)includes;
- (BOOL)isEditing;
- (void)setEditing:(BOOL)editing animated:(BOOL)animated;
- (NSArray *)toolbarItems;
- (void)setToolbarItems:(NSArray *)items;
- (void)setToolbarItems:(NSArray *)items animated:(BOOL)animated;
- (NSString *)restorationIdentifier;
- (void)setRestorationIdentifier:(NSString *)identifier;
- (NSString *)nibName;
- (NSBundle *)nibBundle;
- (void)beginAppearanceTransition:(BOOL)isAppearing animated:(BOOL)animated;
- (void)endAppearanceTransition;
@end

typedef enum {
    UIAlertActionStyleDefault = 0,
    UIAlertActionStyleCancel = 1,
    UIAlertActionStyleDestructive = 2
} UIAlertActionStyle;

typedef enum {
    UIAlertControllerStyleActionSheet = 0,
    UIAlertControllerStyleAlert = 1
} UIAlertControllerStyle;

@interface UIAlertAction : NSObject {
@public
    NSString *_title;
    NSInteger _style;
    BOOL _enabled;
    void *_handler;
}
+ (UIAlertAction *)actionWithTitle:(NSString *)title
                             style:(UIAlertActionStyle)style
                           handler:(void (^)(UIAlertAction *action))handler;
- (NSString *)title;
- (UIAlertActionStyle)style;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
@end

@interface UIAlertController : UIViewController {
@public
    NSString *_message;
    NSInteger _preferredStyle;
    NSMutableArray *_actions;
    UIAlertAction *_preferredAction;
    BOOL _guAlertBuilt;
}
+ (UIAlertController *)alertControllerWithTitle:(NSString *)title
                                        message:(NSString *)message
                                 preferredStyle:(UIAlertControllerStyle)preferredStyle;
- (NSString *)message;
- (void)setMessage:(NSString *)message;
- (UIAlertControllerStyle)preferredStyle;
- (NSArray *)actions;
- (void)addAction:(UIAlertAction *)action;
- (UIAlertAction *)preferredAction;
- (void)setPreferredAction:(UIAlertAction *)action;
@end

// --- Slice 2: scroll, bars, containers ------------------------

typedef enum {
    UITableViewStylePlain = 0,
    UITableViewStyleGrouped = 1,
    UITableViewStyleInsetGrouped = 2
} UITableViewStyle;

typedef enum {
    UITableViewCellStyleDefault = 0,
    UITableViewCellStyleValue1 = 1,
    UITableViewCellStyleValue2 = 2,
    UITableViewCellStyleSubtitle = 3
} UITableViewCellStyle;

typedef enum {
    UITableViewCellAccessoryNone = 0,
    UITableViewCellAccessoryDisclosureIndicator = 1,
    UITableViewCellAccessoryDetailDisclosureButton = 2,
    UITableViewCellAccessoryCheckmark = 3,
    UITableViewCellAccessoryDetailButton = 4
} UITableViewCellAccessoryType;

typedef enum {
    UITableViewCellSeparatorStyleNone = 0,
    UITableViewCellSeparatorStyleSingleLine = 1
} UITableViewCellSeparatorStyle;

typedef enum {
    UITableViewCellSelectionStyleNone = 0,
    UITableViewCellSelectionStyleBlue = 1,
    UITableViewCellSelectionStyleGray = 2,
    UITableViewCellSelectionStyleDefault = 3
} UITableViewCellSelectionStyle;

typedef enum {
    UITableViewScrollPositionNone = 0,
    UITableViewScrollPositionTop = 1,
    UITableViewScrollPositionMiddle = 2,
    UITableViewScrollPositionBottom = 3
} UITableViewScrollPosition;

typedef enum {
    UITableViewRowAnimationFade = 0,
    UITableViewRowAnimationRight = 1,
    UITableViewRowAnimationLeft = 2,
    UITableViewRowAnimationTop = 3,
    UITableViewRowAnimationBottom = 4,
    UITableViewRowAnimationNone = 5,
    UITableViewRowAnimationMiddle = 6,
    UITableViewRowAnimationAutomatic = 100
} UITableViewRowAnimation;

typedef enum {
    UICollectionViewScrollDirectionVertical = 0,
    UICollectionViewScrollDirectionHorizontal = 1
} UICollectionViewScrollDirection;

typedef enum {
    UICollectionViewScrollPositionNone = 0,
    UICollectionViewScrollPositionTop = 1,
    UICollectionViewScrollPositionCenteredVertically = 2,
    UICollectionViewScrollPositionBottom = 4,
    UICollectionViewScrollPositionLeft = 8,
    UICollectionViewScrollPositionCenteredHorizontally = 16,
    UICollectionViewScrollPositionRight = 32
} UICollectionViewScrollPosition;

extern NSString *const UICollectionElementKindSectionHeader;
extern NSString *const UICollectionElementKindSectionFooter;

@interface UIScrollView : UIView {
@public
    CGPoint _contentOffset;
    CGSize _contentSize;
    UIEdgeInsets _contentInset;
    UIEdgeInsets _adjustedContentInset;
    BOOL _scrollEnabled;
    BOOL _pagingEnabled;
    BOOL _bounces;
    BOOL _alwaysBounceVertical;
    BOOL _alwaysBounceHorizontal;
    BOOL _showsVerticalScrollIndicator;
    BOOL _showsHorizontalScrollIndicator;
    NSInteger _indicatorStyle;
    CGFloat _decelerationRate;
    id _delegate;
    BOOL _dragging;
    BOOL _tracking;
    BOOL _decelerating;
    CGFloat _minimumZoomScale;
    CGFloat _maximumZoomScale;
    CGFloat _zoomScale;
    BOOL _bouncesZoom;
    BOOL _delaysContentTouches;
    BOOL _canCancelContentTouches;
    NSInteger _keyboardDismissMode;
    NSInteger _contentInsetAdjustmentBehavior;
    BOOL _directionalLockEnabled;
    BOOL _scrollsToTop;
    BOOL _explicitContentSize;
    UIRefreshControl *_refreshControl;
}
- (CGPoint)contentOffset;
- (void)setContentOffset:(CGPoint)offset;
- (void)setContentOffset:(CGPoint)offset animated:(BOOL)animated;
- (CGSize)contentSize;
- (void)setContentSize:(CGSize)size;
- (UIEdgeInsets)contentInset;
- (void)setContentInset:(UIEdgeInsets)inset;
- (UIEdgeInsets)adjustedContentInset;
- (BOOL)isScrollEnabled;
- (void)setScrollEnabled:(BOOL)enabled;
- (BOOL)isPagingEnabled;
- (void)setPagingEnabled:(BOOL)enabled;
- (BOOL)bounces;
- (void)setBounces:(BOOL)bounces;
- (BOOL)alwaysBounceVertical;
- (void)setAlwaysBounceVertical:(BOOL)always;
- (BOOL)alwaysBounceHorizontal;
- (void)setAlwaysBounceHorizontal:(BOOL)always;
- (BOOL)showsVerticalScrollIndicator;
- (void)setShowsVerticalScrollIndicator:(BOOL)shows;
- (BOOL)showsHorizontalScrollIndicator;
- (void)setShowsHorizontalScrollIndicator:(BOOL)shows;
- (NSInteger)indicatorStyle;
- (void)setIndicatorStyle:(NSInteger)style;
- (CGFloat)decelerationRate;
- (void)setDecelerationRate:(CGFloat)rate;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isDragging;
- (BOOL)isTracking;
- (BOOL)isDecelerating;
- (CGFloat)minimumZoomScale;
- (void)setMinimumZoomScale:(CGFloat)scale;
- (CGFloat)maximumZoomScale;
- (void)setMaximumZoomScale:(CGFloat)scale;
- (CGFloat)zoomScale;
- (void)setZoomScale:(CGFloat)scale;
- (void)setZoomScale:(CGFloat)scale animated:(BOOL)animated;
- (BOOL)bouncesZoom;
- (void)setBouncesZoom:(BOOL)bounces;
- (BOOL)delaysContentTouches;
- (void)setDelaysContentTouches:(BOOL)delays;
- (BOOL)canCancelContentTouches;
- (void)setCanCancelContentTouches:(BOOL)can;
- (NSInteger)keyboardDismissMode;
- (void)setKeyboardDismissMode:(NSInteger)mode;
- (NSInteger)contentInsetAdjustmentBehavior;
- (void)setContentInsetAdjustmentBehavior:(NSInteger)behavior;
- (void)scrollRectToVisible:(CGRect)rect animated:(BOOL)animated;
- (void)zoomToRect:(CGRect)rect animated:(BOOL)animated;
- (BOOL)isZooming;
- (BOOL)isZoomBouncing;
- (void)flashScrollIndicators;
- (BOOL)isDirectionalLockEnabled;
- (void)setDirectionalLockEnabled:(BOOL)enabled;
- (BOOL)scrollsToTop;
- (void)setScrollsToTop:(BOOL)scrolls;
- (UIRefreshControl *)refreshControl;
- (void)setRefreshControl:(UIRefreshControl *)control;
- (id)panGestureRecognizer;
- (id)pinchGestureRecognizer;
@end

@protocol UIScrollViewDelegate
- (void)scrollViewDidScroll:(UIScrollView *)scrollView;
- (void)scrollViewWillBeginDragging:(UIScrollView *)scrollView;
- (void)scrollViewDidEndDragging:(UIScrollView *)scrollView willDecelerate:(BOOL)decelerate;
- (void)scrollViewDidEndDecelerating:(UIScrollView *)scrollView;
- (void)scrollViewDidEndScrollingAnimation:(UIScrollView *)scrollView;
- (UIView *)viewForZoomingInScrollView:(UIScrollView *)scrollView;
- (void)scrollViewWillBeginZooming:(UIScrollView *)scrollView withView:(UIView *)view;
- (void)scrollViewDidEndZooming:(UIScrollView *)scrollView withView:(UIView *)view atScale:(CGFloat)scale;
- (void)scrollViewDidZoom:(UIScrollView *)scrollView;
- (BOOL)scrollViewShouldScrollToTop:(UIScrollView *)scrollView;
- (void)scrollViewDidScrollToTop:(UIScrollView *)scrollView;
@end

// --- UISearchBar ----------------------------------------------

typedef enum {
    UISearchBarStyleDefault = 0,
    UISearchBarStyleProminent = 1,
    UISearchBarStyleMinimal = 2,
} UISearchBarStyle;

@interface UISearchBar : UIView {
@public
    NSMutableString *_text;
    NSString *_placeholder;
    id _delegate;
    NSArray *_scopeButtonTitles;
    NSInteger _selectedScopeButtonIndex;
    BOOL _showsCancelButton;
    BOOL _showsScopeBar;
    BOOL _showsBookmarkButton;
    BOOL _showsSearchResultsButton;
    NSInteger _searchBarStyle;
    NSInteger _barStyle;
    UIColor *_barTintColor;
    NSString *_prompt;
    BOOL _translucent;
}
- (NSString *)text;
- (void)setText:(NSString *)text;
- (NSString *)placeholder;
- (void)setPlaceholder:(NSString *)placeholder;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)showsCancelButton;
- (void)setShowsCancelButton:(BOOL)shows;
- (void)setShowsCancelButton:(BOOL)shows animated:(BOOL)animated;
- (BOOL)showsScopeBar;
- (void)setShowsScopeBar:(BOOL)shows;
- (BOOL)showsBookmarkButton;
- (void)setShowsBookmarkButton:(BOOL)shows;
- (NSArray *)scopeButtonTitles;
- (void)setScopeButtonTitles:(NSArray *)titles;
- (NSInteger)selectedScopeButtonIndex;
- (void)setSelectedScopeButtonIndex:(NSInteger)index;
- (UISearchBarStyle)searchBarStyle;
- (void)setSearchBarStyle:(UISearchBarStyle)style;
- (NSInteger)barStyle;
- (void)setBarStyle:(NSInteger)style;
- (UIColor *)barTintColor;
- (void)setBarTintColor:(UIColor *)color;
- (NSString *)prompt;
- (void)setPrompt:(NSString *)prompt;
- (BOOL)isTranslucent;
- (void)setTranslucent:(BOOL)translucent;
- (UITextField *)searchTextField;
- (void)setShowsSearchResultsButton:(BOOL)shows;
- (BOOL)showsSearchResultsButton;
@end

@protocol UISearchBarDelegate
- (BOOL)searchBarShouldBeginEditing:(UISearchBar *)searchBar;
- (void)searchBarTextDidBeginEditing:(UISearchBar *)searchBar;
- (BOOL)searchBarShouldEndEditing:(UISearchBar *)searchBar;
- (void)searchBarTextDidEndEditing:(UISearchBar *)searchBar;
- (void)searchBar:(UISearchBar *)searchBar textDidChange:(NSString *)searchText;
- (BOOL)searchBar:(UISearchBar *)searchBar shouldChangeTextInRange:(NSRange)range replacementText:(NSString *)text;
- (void)searchBarSearchButtonClicked:(UISearchBar *)searchBar;
- (void)searchBarBookmarkButtonClicked:(UISearchBar *)searchBar;
- (void)searchBarCancelButtonClicked:(UISearchBar *)searchBar;
- (void)searchBar:(UISearchBar *)searchBar selectedScopeButtonIndexDidChange:(NSInteger)selectedScope;
@end

// --- UITextView -----------------------------------------------

@interface UITextView : UIScrollView {
@public
    NSMutableString *_text;
    UIFont *_font;
    UIColor *_textColor;
    NSInteger _textAlignment;
    BOOL _editable;
    BOOL _selectable;
    NSRange _selectedRange;
    UIEdgeInsets _textContainerInset;
    NSUInteger _dataDetectorTypes;
    BOOL _clearsOnInsertion;
    BOOL _allowsEditingTextAttributes;
    NSDictionary *_typingAttributes;
    NSDictionary *_linkTextAttributes;
    id _attributedText;
    NSInteger _keyboardType;
    NSInteger _returnKeyType;
    NSInteger _autocapitalizationType;
    NSInteger _autocorrectionType;
    NSInteger _spellCheckingType;
    BOOL _secureTextEntry;
    BOOL _enablesReturnKeyAutomatically;
    UIView *_inputView;
    UIView *_inputAccessoryView;
    NSString *_textContentType;
    NSRange _markedRange;
    BOOL _hasMarkedText;
}
- (id)initWithFrame:(CGRect)frame textContainer:(id)container;
- (NSString *)text;
- (void)setText:(NSString *)text;
- (UIFont *)font;
- (void)setFont:(UIFont *)font;
- (UIColor *)textColor;
- (void)setTextColor:(UIColor *)color;
- (NSInteger)textAlignment;
- (void)setTextAlignment:(NSInteger)alignment;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isEditable;
- (void)setEditable:(BOOL)editable;
- (BOOL)isSelectable;
- (void)setSelectable:(BOOL)selectable;
- (NSRange)selectedRange;
- (void)setSelectedRange:(NSRange)range;
- (UITextRange *)selectedTextRange;
- (void)setSelectedTextRange:(UITextRange *)range;
- (UITextPosition *)beginningOfDocument;
- (UITextPosition *)endOfDocument;
- (UITextPosition *)positionFromPosition:(UITextPosition *)position offset:(NSInteger)offset;
- (UITextPosition *)positionFromPosition:(UITextPosition *)position inDirection:(NSInteger)direction offset:(NSInteger)offset;
- (NSInteger)comparePosition:(UITextPosition *)position toPosition:(UITextPosition *)other;
- (NSInteger)offsetFromPosition:(UITextPosition *)from toPosition:(UITextPosition *)to;
- (UITextPosition *)positionWithinRange:(UITextRange *)range farthestInDirection:(NSInteger)direction;
- (UITextRange *)characterRangeByExtendingPosition:(UITextPosition *)position inDirection:(NSInteger)direction;
- (NSString *)textInRange:(UITextRange *)range;
- (void)replaceRange:(UITextRange *)range withText:(NSString *)text;
- (UITextRange *)markedTextRange;
- (void)setMarkedText:(NSString *)markedText selectedRange:(NSRange)selectedRange;
- (void)unmarkText;
- (id)tokenizer;
- (void)scrollRangeToVisible:(NSRange)range;

- (UIEdgeInsets)textContainerInset;
- (void)setTextContainerInset:(UIEdgeInsets)inset;
- (NSUInteger)dataDetectorTypes;
- (void)setDataDetectorTypes:(NSUInteger)types;
- (BOOL)clearsOnInsertion;
- (void)setClearsOnInsertion:(BOOL)clears;
- (BOOL)allowsEditingTextAttributes;
- (void)setAllowsEditingTextAttributes:(BOOL)allows;
- (NSDictionary *)typingAttributes;
- (void)setTypingAttributes:(NSDictionary *)attributes;
- (NSDictionary *)linkTextAttributes;
- (void)setLinkTextAttributes:(NSDictionary *)attributes;
- (id)attributedText;
- (void)setAttributedText:(id)text;
- (NSInteger)keyboardType;
- (void)setKeyboardType:(NSInteger)type;
- (NSInteger)returnKeyType;
- (void)setReturnKeyType:(NSInteger)type;
- (NSInteger)autocapitalizationType;
- (void)setAutocapitalizationType:(NSInteger)type;
- (NSInteger)autocorrectionType;
- (void)setAutocorrectionType:(NSInteger)type;
- (NSInteger)spellCheckingType;
- (void)setSpellCheckingType:(NSInteger)type;
- (BOOL)isSecureTextEntry;
- (void)setSecureTextEntry:(BOOL)secure;
- (BOOL)enablesReturnKeyAutomatically;
- (void)setEnablesReturnKeyAutomatically:(BOOL)enables;
- (UIView *)inputView;
- (void)setInputView:(UIView *)view;
- (UIView *)inputAccessoryView;
- (void)setInputAccessoryView:(UIView *)view;
- (NSString *)textContentType;
- (void)setTextContentType:(NSString *)type;
- (id)textStorage;
- (id)layoutManager;
- (id)textContainer;
- (id)textLayoutManager;
- (id)textContentStorage;
- (void)insertText:(NSString *)text;
- (void)deleteBackward;
- (BOOL)hasText;
- (void)scrollRangeToVisible:(NSRange)range;
@end

@protocol UITextViewDelegate
- (BOOL)textViewShouldBeginEditing:(UITextView *)textView;
- (void)textViewDidBeginEditing:(UITextView *)textView;
- (BOOL)textViewShouldEndEditing:(UITextView *)textView;
- (void)textViewDidEndEditing:(UITextView *)textView;
- (BOOL)textView:(UITextView *)textView shouldChangeTextInRange:(NSRange)range replacementText:(NSString *)text;
- (void)textViewDidChange:(UITextView *)textView;
- (void)textViewDidChangeSelection:(UITextView *)textView;
@end

@interface UINavigationBar : UIView {
@public
    NSMutableArray *_items;
    UIColor *_barTintColor;
    NSDictionary *_titleTextAttributes;
    NSDictionary *_largeTitleTextAttributes;
    BOOL _prefersLargeTitles;
    BOOL _isTranslucent;
    UIImage *_shadowImage;
    UIImage *_backgroundImage;
    id _delegate;
}
- (NSArray *)items;
- (void)setItems:(NSArray *)items;
- (void)setItems:(NSArray *)items animated:(BOOL)animated;
- (UINavigationItem *)topItem;
- (UINavigationItem *)backItem;
- (void)pushNavigationItem:(UINavigationItem *)item animated:(BOOL)animated;
- (UINavigationItem *)popNavigationItemAnimated:(BOOL)animated;
- (UIColor *)barTintColor;
- (void)setBarTintColor:(UIColor *)color;
- (NSDictionary *)titleTextAttributes;
- (void)setTitleTextAttributes:(NSDictionary *)attributes;
- (NSDictionary *)largeTitleTextAttributes;
- (void)setLargeTitleTextAttributes:(NSDictionary *)attributes;
- (BOOL)prefersLargeTitles;
- (void)setPrefersLargeTitles:(BOOL)prefers;
- (BOOL)isTranslucent;
- (void)setTranslucent:(BOOL)translucent;
- (UIImage *)shadowImage;
- (void)setShadowImage:(UIImage *)image;
- (UIImage *)backgroundImageForBarMetrics:(NSInteger)metrics;
- (void)setBackgroundImage:(UIImage *)image forBarMetrics:(NSInteger)metrics;
- (id)delegate;
- (void)setDelegate:(id)delegate;
@end

@interface UIToolbar : UIView {
@public
    NSArray *_items;
    UIColor *_barTintColor;
    BOOL _isTranslucent;
    UIImage *_shadowImage;
    id _delegate;
}
- (NSArray *)items;
- (void)setItems:(NSArray *)items;
- (void)setItems:(NSArray *)items animated:(BOOL)animated;
- (UIColor *)barTintColor;
- (void)setBarTintColor:(UIColor *)color;
- (BOOL)isTranslucent;
- (void)setTranslucent:(BOOL)translucent;
- (UIImage *)shadowImage;
- (void)setShadowImage:(UIImage *)image;
- (id)delegate;
- (void)setDelegate:(id)delegate;
@end

@interface UITabBar : UIView {
@public
    NSArray *_items;
    UITabBarItem *_selectedItem;
    UIColor *_barTintColor;
    UIColor *_unselectedItemTintColor;
    BOOL _isTranslucent;
    UIImage *_shadowImage;
    UIImage *_backgroundImage;
    id _delegate;
}
- (NSArray *)items;
- (void)setItems:(NSArray *)items;
- (void)setItems:(NSArray *)items animated:(BOOL)animated;
- (UITabBarItem *)selectedItem;
- (void)setSelectedItem:(UITabBarItem *)item;
- (UIColor *)barTintColor;
- (void)setBarTintColor:(UIColor *)color;
- (UIColor *)unselectedItemTintColor;
- (void)setUnselectedItemTintColor:(UIColor *)color;
- (BOOL)isTranslucent;
- (void)setTranslucent:(BOOL)translucent;
- (UIImage *)shadowImage;
- (void)setShadowImage:(UIImage *)image;
- (UIImage *)backgroundImage;
- (void)setBackgroundImage:(UIImage *)image;
- (id)delegate;
- (void)setDelegate:(id)delegate;
@end

@interface UINib : NSObject {
@public
    NSString *_nibName;
    NSData *_nibData;
}
+ (UINib *)nibWithNibName:(NSString *)name bundle:(NSBundle *)bundle;
+ (UINib *)nibWithData:(NSData *)data bundle:(NSBundle *)bundle;
- (id)initWithNibName:(NSString *)name bundle:(NSBundle *)bundle;
- (id)initWithData:(NSData *)data bundle:(NSBundle *)bundle;
- (NSArray *)instantiateWithOwner:(id)owner options:(NSDictionary *)options;
@end

@interface UIStoryboardSegue : NSObject {
@public
    NSString *_identifier;
    UIViewController *_sourceViewController;
    UIViewController *_destinationViewController;
}
- (id)initWithIdentifier:(NSString *)identifier
                  source:(UIViewController *)source
             destination:(UIViewController *)destination;
- (NSString *)identifier;
- (UIViewController *)sourceViewController;
- (UIViewController *)destinationViewController;
- (void)perform;
@end

@interface UIStoryboard : NSObject {
@public
    NSString *_name;
}
+ (UIStoryboard *)storyboardWithName:(NSString *)name bundle:(NSBundle *)bundle;
- (id)initWithName:(NSString *)name bundle:(NSBundle *)bundle;
- (UIViewController *)instantiateInitialViewController;
- (UIViewController *)instantiateViewControllerWithIdentifier:(NSString *)identifier;
@end

@interface UINavigationController : UIViewController {
@public
    NSMutableArray *_viewControllers;
    UINavigationBar *_navigationBar;
    UIToolbar *_toolbar;
    id _delegate;
    BOOL _navigationBarHidden;
    BOOL _toolbarHidden;
    BOOL _hidesBarsOnSwipe;
    BOOL _hidesBarsOnTap;
    BOOL _hidesBarsWhenKeyboardAppears;
    BOOL _hidesBarsWhenVerticallyCompact;
}
- (id)initWithRootViewController:(UIViewController *)rootViewController;
- (id)initWithNavigationBarClass:(Class)navigationBarClass
                    toolbarClass:(Class)toolbarClass;
- (NSArray *)viewControllers;
- (void)setViewControllers:(NSArray *)viewControllers;
- (void)setViewControllers:(NSArray *)viewControllers animated:(BOOL)animated;
- (UIViewController *)topViewController;
- (UIViewController *)visibleViewController;
- (void)pushViewController:(UIViewController *)viewController
                  animated:(BOOL)animated;
- (UIViewController *)popViewControllerAnimated:(BOOL)animated;
- (NSArray *)popToRootViewControllerAnimated:(BOOL)animated;
- (NSArray *)popToViewController:(UIViewController *)viewController
                        animated:(BOOL)animated;
- (UINavigationBar *)navigationBar;
- (UIToolbar *)toolbar;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isNavigationBarHidden;
- (void)setNavigationBarHidden:(BOOL)hidden;
- (void)setNavigationBarHidden:(BOOL)hidden animated:(BOOL)animated;
- (BOOL)isToolbarHidden;
- (void)setToolbarHidden:(BOOL)hidden;
- (void)setToolbarHidden:(BOOL)hidden animated:(BOOL)animated;
- (BOOL)hidesBarsOnSwipe;
- (void)setHidesBarsOnSwipe:(BOOL)hides;
- (BOOL)hidesBarsOnTap;
- (void)setHidesBarsOnTap:(BOOL)hides;
- (BOOL)hidesBarsWhenKeyboardAppears;
- (void)setHidesBarsWhenKeyboardAppears:(BOOL)hides;
- (BOOL)hidesBarsWhenVerticallyCompact;
- (void)setHidesBarsWhenVerticallyCompact:(BOOL)hides;
- (UIGestureRecognizer *)interactivePopGestureRecognizer;
@end

@interface UITabBarController : UIViewController {
@public
    NSMutableArray *_viewControllers;
    NSInteger _selectedIndex;
    UITabBar *_tabBar;
    id _delegate;
    NSArray *_customizableViewControllers;
}
- (NSArray *)viewControllers;
- (void)setViewControllers:(NSArray *)viewControllers;
- (void)setViewControllers:(NSArray *)viewControllers animated:(BOOL)animated;
- (NSUInteger)selectedIndex;
- (void)setSelectedIndex:(NSUInteger)index;
- (UIViewController *)selectedViewController;
- (void)setSelectedViewController:(UIViewController *)viewController;
- (UITabBar *)tabBar;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSArray *)customizableViewControllers;
- (void)setCustomizableViewControllers:(NSArray *)viewControllers;
- (UINavigationController *)moreNavigationController;
@end

@protocol NSObject
- (BOOL)respondsToSelector:(SEL)aSelector;
- (BOOL)isKindOfClass:(Class)aClass;
@end

@protocol UITableViewDataSource <NSObject>
@required
- (NSInteger)tableView:(UITableView *)tableView
    numberOfRowsInSection:(NSInteger)section;
- (UITableViewCell *)tableView:(UITableView *)tableView
         cellForRowAtIndexPath:(NSIndexPath *)indexPath;
@optional
- (NSInteger)numberOfSectionsInTableView:(UITableView *)tableView;
- (NSString *)tableView:(UITableView *)tableView
    titleForHeaderInSection:(NSInteger)section;
- (NSString *)tableView:(UITableView *)tableView
    titleForFooterInSection:(NSInteger)section;
- (BOOL)tableView:(UITableView *)tableView
    canEditRowAtIndexPath:(NSIndexPath *)indexPath;
- (BOOL)tableView:(UITableView *)tableView
    canMoveRowAtIndexPath:(NSIndexPath *)indexPath;
- (void)tableView:(UITableView *)tableView
    commitEditingStyle:(NSInteger)editingStyle
    forRowAtIndexPath:(NSIndexPath *)indexPath;
- (void)tableView:(UITableView *)tableView
    moveRowAtIndexPath:(NSIndexPath *)sourceIndexPath
           toIndexPath:(NSIndexPath *)destinationIndexPath;
@end

@protocol UITableViewDelegate <NSObject>
@optional
- (void)tableView:(UITableView *)tableView
    didSelectRowAtIndexPath:(NSIndexPath *)indexPath;
- (void)tableView:(UITableView *)tableView
    didDeselectRowAtIndexPath:(NSIndexPath *)indexPath;
- (NSIndexPath *)tableView:(UITableView *)tableView
    willSelectRowAtIndexPath:(NSIndexPath *)indexPath;
- (NSIndexPath *)tableView:(UITableView *)tableView
    willDeselectRowAtIndexPath:(NSIndexPath *)indexPath;
- (CGFloat)tableView:(UITableView *)tableView
    heightForRowAtIndexPath:(NSIndexPath *)indexPath;
- (CGFloat)tableView:(UITableView *)tableView
    heightForHeaderInSection:(NSInteger)section;
- (CGFloat)tableView:(UITableView *)tableView
    heightForFooterInSection:(NSInteger)section;
- (UIView *)tableView:(UITableView *)tableView
    viewForHeaderInSection:(NSInteger)section;
- (UIView *)tableView:(UITableView *)tableView
    viewForFooterInSection:(NSInteger)section;
- (void)tableView:(UITableView *)tableView
    willDisplayCell:(UITableViewCell *)cell
    forRowAtIndexPath:(NSIndexPath *)indexPath;
- (void)tableView:(UITableView *)tableView
    didEndDisplayingCell:(UITableViewCell *)cell
    forRowAtIndexPath:(NSIndexPath *)indexPath;
- (void)tableView:(UITableView *)tableView
    accessoryButtonTappedForRowWithIndexPath:(NSIndexPath *)indexPath;
- (NSInteger)tableView:(UITableView *)tableView
    editingStyleForRowAtIndexPath:(NSIndexPath *)indexPath;
@end

@interface UITableViewCell : UIView {
@public
    NSInteger _style;
    NSString *_reuseIdentifier;
    UIView *_contentView;
    UILabel *_textLabel;
    UILabel *_detailTextLabel;
    UIImageView *_imageView;
    UIView *_backgroundView;
    UIView *_selectedBackgroundView;
    UIView *_accessoryView;
    NSInteger _accessoryType;
    NSInteger _selectionStyle;
    BOOL _selected;
    BOOL _highlighted;
    BOOL _editing;
    BOOL _showingDeleteConfirmation;
    NSInteger _indentationLevel;
    CGFloat _indentationWidth;
    UIEdgeInsets _separatorInset;
    UIView *_separatorView;
    UILabel *_accessoryLabel;
    BOOL _guRegistered;
    UIColor *_guAppBackgroundColor;
}
- (id)initWithStyle:(UITableViewCellStyle)style
    reuseIdentifier:(NSString *)reuseIdentifier;
- (NSString *)reuseIdentifier;
- (UIView *)contentView;
- (UILabel *)textLabel;
- (UILabel *)detailTextLabel;
- (UIImageView *)imageView;
- (UIView *)backgroundView;
- (void)setBackgroundView:(UIView *)view;
- (UIView *)selectedBackgroundView;
- (void)setSelectedBackgroundView:(UIView *)view;
- (UIView *)accessoryView;
- (void)setAccessoryView:(UIView *)view;
- (UITableViewCellAccessoryType)accessoryType;
- (void)setAccessoryType:(UITableViewCellAccessoryType)type;
- (UITableViewCellSelectionStyle)selectionStyle;
- (void)setSelectionStyle:(UITableViewCellSelectionStyle)style;
- (BOOL)isSelected;
- (void)setSelected:(BOOL)selected;
- (void)setSelected:(BOOL)selected animated:(BOOL)animated;
- (BOOL)isHighlighted;
- (void)setHighlighted:(BOOL)highlighted;
- (void)setHighlighted:(BOOL)highlighted animated:(BOOL)animated;
- (BOOL)isEditing;
- (void)setEditing:(BOOL)editing animated:(BOOL)animated;
- (BOOL)showingDeleteConfirmation;
- (NSInteger)indentationLevel;
- (void)setIndentationLevel:(NSInteger)level;
- (CGFloat)indentationWidth;
- (void)setIndentationWidth:(CGFloat)width;
- (UIEdgeInsets)separatorInset;
- (void)setSeparatorInset:(UIEdgeInsets)inset;
- (void)prepareForReuse;
@end

@interface UITableView : UIScrollView {
@public
    NSInteger _style;
    id _dataSource;
    CGFloat _rowHeight;
    CGFloat _estimatedRowHeight;
    CGFloat _sectionHeaderHeight;
    CGFloat _sectionFooterHeight;
    CGFloat _estimatedSectionHeaderHeight;
    CGFloat _estimatedSectionFooterHeight;
    NSInteger _separatorStyle;
    UIColor *_separatorColor;
    UIEdgeInsets _separatorInset;
    UIView *_tableHeaderView;
    UIView *_tableFooterView;
    UIView *_backgroundView;
    BOOL _allowsSelection;
    BOOL _allowsMultipleSelection;
    BOOL _allowsSelectionDuringEditing;
    BOOL _allowsMultipleSelectionDuringEditing;
    BOOL _editing;
    BOOL _remembersLastFocusedIndexPath;
    NSMutableDictionary *_cellClasses;
    NSMutableDictionary *_reusePools;
    NSMutableArray *_visibleCells;
    NSMutableArray *_visibleIndexPaths;
    NSMutableArray *_sectionCounts;
    NSMutableArray *_sectionHeaderViews;
    NSMutableArray *_sectionFooterViews;
    NSMutableArray *_sectionHeaderHeights;
    NSMutableArray *_sectionFooterHeights;
    NSMutableArray *_rowHeights;
    NSMutableArray *_selectedIndexPaths;
    NSMutableArray *_sectionOffsets;
    NSInteger _updateDepth;
    BOOL _needsReload;
}
- (id)initWithFrame:(CGRect)frame style:(UITableViewStyle)style;
- (UITableViewStyle)style;
- (id)dataSource;
- (void)setDataSource:(id)dataSource;
- (CGFloat)rowHeight;
- (void)setRowHeight:(CGFloat)height;
- (CGFloat)estimatedRowHeight;
- (void)setEstimatedRowHeight:(CGFloat)height;
- (CGFloat)sectionHeaderHeight;
- (void)setSectionHeaderHeight:(CGFloat)height;
- (CGFloat)sectionFooterHeight;
- (void)setSectionFooterHeight:(CGFloat)height;
- (CGFloat)estimatedSectionHeaderHeight;
- (void)setEstimatedSectionHeaderHeight:(CGFloat)height;
- (CGFloat)estimatedSectionFooterHeight;
- (void)setEstimatedSectionFooterHeight:(CGFloat)height;
- (UITableViewCellSeparatorStyle)separatorStyle;
- (void)setSeparatorStyle:(UITableViewCellSeparatorStyle)style;
- (UIColor *)separatorColor;
- (void)setSeparatorColor:(UIColor *)color;
- (UIEdgeInsets)separatorInset;
- (void)setSeparatorInset:(UIEdgeInsets)inset;
- (UIView *)tableHeaderView;
- (void)setTableHeaderView:(UIView *)view;
- (UIView *)tableFooterView;
- (void)setTableFooterView:(UIView *)view;
- (UIView *)backgroundView;
- (void)setBackgroundView:(UIView *)view;
- (BOOL)allowsSelection;
- (void)setAllowsSelection:(BOOL)allows;
- (BOOL)allowsMultipleSelection;
- (void)setAllowsMultipleSelection:(BOOL)allows;
- (BOOL)allowsSelectionDuringEditing;
- (void)setAllowsSelectionDuringEditing:(BOOL)allows;
- (BOOL)allowsMultipleSelectionDuringEditing;
- (void)setAllowsMultipleSelectionDuringEditing:(BOOL)allows;
- (BOOL)isEditing;
- (void)setEditing:(BOOL)editing animated:(BOOL)animated;
- (BOOL)remembersLastFocusedIndexPath;
- (void)setRemembersLastFocusedIndexPath:(BOOL)remembers;
- (void)reloadData;
- (NSInteger)numberOfSections;
- (NSInteger)numberOfRowsInSection:(NSInteger)section;
- (CGRect)rectForSection:(NSInteger)section;
- (CGRect)rectForHeaderInSection:(NSInteger)section;
- (CGRect)rectForFooterInSection:(NSInteger)section;
- (CGRect)rectForRowAtIndexPath:(NSIndexPath *)indexPath;
- (NSIndexPath *)indexPathForRowAtPoint:(CGPoint)point;
- (NSIndexPath *)indexPathForCell:(UITableViewCell *)cell;
- (NSArray *)indexPathsForRowsInRect:(CGRect)rect;
- (UITableViewCell *)cellForRowAtIndexPath:(NSIndexPath *)indexPath;
- (NSArray *)visibleCells;
- (NSArray *)indexPathsForVisibleRows;
- (void)scrollToRowAtIndexPath:(NSIndexPath *)indexPath
              atScrollPosition:(UITableViewScrollPosition)position
                      animated:(BOOL)animated;
- (void)registerClass:(Class)cellClass
    forCellReuseIdentifier:(NSString *)identifier;
- (void)registerNib:(id)nib forCellReuseIdentifier:(NSString *)identifier;
- (UITableViewCell *)dequeueReusableCellWithIdentifier:(NSString *)identifier;
- (UITableViewCell *)dequeueReusableCellWithIdentifier:(NSString *)identifier
                                          forIndexPath:(NSIndexPath *)indexPath;
- (void)selectRowAtIndexPath:(NSIndexPath *)indexPath
                    animated:(BOOL)animated
              scrollPosition:(UITableViewScrollPosition)position;
- (void)deselectRowAtIndexPath:(NSIndexPath *)indexPath animated:(BOOL)animated;
- (NSIndexPath *)indexPathForSelectedRow;
- (NSArray *)indexPathsForSelectedRows;
- (void)beginUpdates;
- (void)endUpdates;
- (void)insertSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation;
- (void)deleteSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation;
- (void)reloadSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation;
- (void)moveSection:(NSInteger)section toSection:(NSInteger)newSection;
- (void)insertRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation;
- (void)deleteRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation;
- (void)reloadRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation;
- (void)moveRowAtIndexPath:(NSIndexPath *)indexPath
               toIndexPath:(NSIndexPath *)newIndexPath;
@end

@interface UICollectionReusableView : UIView {
@public
    NSString *_reuseIdentifier;
    BOOL _guRegistered;
}
- (NSString *)reuseIdentifier;
- (void)prepareForReuse;
- (void)applyLayoutAttributes:(UICollectionViewLayoutAttributes *)attributes;
@end

@interface UICollectionViewCell : UICollectionReusableView {
@public
    UIView *_contentView;
    UIView *_backgroundView;
    UIView *_selectedBackgroundView;
    BOOL _selected;
    BOOL _highlighted;
}
- (UIView *)contentView;
- (UIView *)backgroundView;
- (void)setBackgroundView:(UIView *)view;
- (UIView *)selectedBackgroundView;
- (void)setSelectedBackgroundView:(UIView *)view;
- (BOOL)isSelected;
- (void)setSelected:(BOOL)selected;
- (BOOL)isHighlighted;
- (void)setHighlighted:(BOOL)highlighted;
@end

@interface UICollectionViewLayoutAttributes : NSObject {
@public
    CGRect _frame;
    NSIndexPath *_indexPath;
    NSString *_representedElementKind;
    NSInteger _representedElementCategory;
    CGFloat _alpha;
    NSInteger _zIndex;
    CGPoint _center;
    CGSize _size;
    BOOL _hidden;
}
+ (UICollectionViewLayoutAttributes *)layoutAttributesForCellWithIndexPath:(NSIndexPath *)indexPath;
+ (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryViewOfKind:(NSString *)kind
                                                                     withIndexPath:(NSIndexPath *)indexPath;
- (CGRect)frame;
- (void)setFrame:(CGRect)frame;
- (NSIndexPath *)indexPath;
- (NSString *)representedElementKind;
- (NSInteger)representedElementCategory;
- (CGFloat)alpha;
- (void)setAlpha:(CGFloat)alpha;
- (NSInteger)zIndex;
- (void)setZIndex:(NSInteger)zIndex;
- (CGPoint)center;
- (void)setCenter:(CGPoint)center;
- (CGSize)size;
- (void)setSize:(CGSize)size;
- (BOOL)isHidden;
- (void)setHidden:(BOOL)hidden;
@end

@interface UICollectionViewLayout : NSObject {
@public
    UICollectionView *_collectionView;
}
- (UICollectionView *)collectionView;
- (void)prepareLayout;
- (void)invalidateLayout;
- (CGSize)collectionViewContentSize;
- (UICollectionViewLayoutAttributes *)layoutAttributesForItemAtIndexPath:(NSIndexPath *)indexPath;
- (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryViewOfKind:(NSString *)kind
                                                                     atIndexPath:(NSIndexPath *)indexPath;
@end

@interface UICollectionViewFlowLayout : UICollectionViewLayout {
@public
    CGFloat _minimumLineSpacing;
    CGFloat _minimumInteritemSpacing;
    CGSize _itemSize;
    CGSize _estimatedItemSize;
    UICollectionViewScrollDirection _scrollDirection;
    CGSize _headerReferenceSize;
    CGSize _footerReferenceSize;
    UIEdgeInsets _sectionInset;
    BOOL _sectionHeadersPinToVisibleBounds;
    BOOL _sectionFootersPinToVisibleBounds;
}
- (CGFloat)minimumLineSpacing;
- (void)setMinimumLineSpacing:(CGFloat)spacing;
- (CGFloat)minimumInteritemSpacing;
- (void)setMinimumInteritemSpacing:(CGFloat)spacing;
- (CGSize)itemSize;
- (void)setItemSize:(CGSize)size;
- (CGSize)estimatedItemSize;
- (void)setEstimatedItemSize:(CGSize)size;
- (UICollectionViewScrollDirection)scrollDirection;
- (void)setScrollDirection:(UICollectionViewScrollDirection)direction;
- (CGSize)headerReferenceSize;
- (void)setHeaderReferenceSize:(CGSize)size;
- (CGSize)footerReferenceSize;
- (void)setFooterReferenceSize:(CGSize)size;
- (UIEdgeInsets)sectionInset;
- (void)setSectionInset:(UIEdgeInsets)inset;
- (BOOL)sectionHeadersPinToVisibleBounds;
- (void)setSectionHeadersPinToVisibleBounds:(BOOL)pins;
- (BOOL)sectionFootersPinToVisibleBounds;
- (void)setSectionFootersPinToVisibleBounds:(BOOL)pins;
@end

@protocol UICollectionViewDataSource <NSObject>
@required
- (NSInteger)collectionView:(UICollectionView *)collectionView
     numberOfItemsInSection:(NSInteger)section;
- (UICollectionViewCell *)collectionView:(UICollectionView *)collectionView
                  cellForItemAtIndexPath:(NSIndexPath *)indexPath;
@optional
- (NSInteger)numberOfSectionsInCollectionView:(UICollectionView *)collectionView;
- (UICollectionReusableView *)collectionView:(UICollectionView *)collectionView
    viewForSupplementaryElementOfKind:(NSString *)kind
                          atIndexPath:(NSIndexPath *)indexPath;
@end

@protocol UICollectionViewDelegate <NSObject>
@optional
- (BOOL)collectionView:(UICollectionView *)collectionView
    shouldSelectItemAtIndexPath:(NSIndexPath *)indexPath;
- (BOOL)collectionView:(UICollectionView *)collectionView
    shouldDeselectItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    didSelectItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    didDeselectItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    willDisplayCell:(UICollectionViewCell *)cell
    forItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    didEndDisplayingCell:(UICollectionViewCell *)cell
    forItemAtIndexPath:(NSIndexPath *)indexPath;
- (BOOL)collectionView:(UICollectionView *)collectionView
    shouldHighlightItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    didHighlightItemAtIndexPath:(NSIndexPath *)indexPath;
- (void)collectionView:(UICollectionView *)collectionView
    didUnhighlightItemAtIndexPath:(NSIndexPath *)indexPath;
@end

@protocol UICollectionViewDelegateFlowLayout <UICollectionViewDelegate>
@optional
- (CGSize)collectionView:(UICollectionView *)collectionView
                    layout:(UICollectionViewLayout *)layout
    sizeForItemAtIndexPath:(NSIndexPath *)indexPath;
- (UIEdgeInsets)collectionView:(UICollectionView *)collectionView
                        layout:(UICollectionViewLayout *)layout
        insetForSectionAtIndex:(NSInteger)section;
- (CGFloat)collectionView:(UICollectionView *)collectionView
                   layout:(UICollectionViewLayout *)layout
    minimumLineSpacingForSectionAtIndex:(NSInteger)section;
- (CGFloat)collectionView:(UICollectionView *)collectionView
                   layout:(UICollectionViewLayout *)layout
    minimumInteritemSpacingForSectionAtIndex:(NSInteger)section;
- (CGSize)collectionView:(UICollectionView *)collectionView
                  layout:(UICollectionViewLayout *)layout
    referenceSizeForHeaderInSection:(NSInteger)section;
- (CGSize)collectionView:(UICollectionView *)collectionView
                  layout:(UICollectionViewLayout *)layout
    referenceSizeForFooterInSection:(NSInteger)section;
@end

@interface UICollectionView : UIScrollView {
@public
    UICollectionViewLayout *_collectionViewLayout;
    id _dataSource;
    BOOL _allowsSelection;
    BOOL _allowsMultipleSelection;
    UIView *_backgroundView;
    BOOL _prefetchingEnabled;
    NSMutableDictionary *_cellClasses;
    NSMutableDictionary *_supplementaryClasses;
    NSMutableDictionary *_reusePools;
    NSMutableArray *_visibleCells;
    NSMutableArray *_visibleIndexPaths;
    NSMutableArray *_sectionCounts;
    NSMutableArray *_selectedIndexPaths;
    NSMutableArray *_itemFrames;
    NSMutableArray *_supplementaryViews;
    BOOL _needsReload;
}
- (id)initWithFrame:(CGRect)frame
    collectionViewLayout:(UICollectionViewLayout *)layout;
- (UICollectionViewLayout *)collectionViewLayout;
- (void)setCollectionViewLayout:(UICollectionViewLayout *)layout;
- (void)setCollectionViewLayout:(UICollectionViewLayout *)layout
                       animated:(BOOL)animated;
- (id)dataSource;
- (void)setDataSource:(id)dataSource;
- (BOOL)allowsSelection;
- (void)setAllowsSelection:(BOOL)allows;
- (BOOL)allowsMultipleSelection;
- (void)setAllowsMultipleSelection:(BOOL)allows;
- (UIView *)backgroundView;
- (void)setBackgroundView:(UIView *)view;
- (BOOL)isPrefetchingEnabled;
- (void)setPrefetchingEnabled:(BOOL)enabled;
- (void)reloadData;
- (NSInteger)numberOfSections;
- (NSInteger)numberOfItemsInSection:(NSInteger)section;
- (UICollectionViewCell *)cellForItemAtIndexPath:(NSIndexPath *)indexPath;
- (NSIndexPath *)indexPathForCell:(UICollectionViewCell *)cell;
- (NSArray *)visibleCells;
- (NSArray *)indexPathsForVisibleItems;
- (UICollectionViewLayoutAttributes *)layoutAttributesForItemAtIndexPath:(NSIndexPath *)indexPath;
- (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryElementOfKind:(NSString *)kind
                                                                        atIndexPath:(NSIndexPath *)indexPath;
- (void)registerClass:(Class)cellClass
    forCellWithReuseIdentifier:(NSString *)identifier;
- (void)registerNib:(id)nib forCellWithReuseIdentifier:(NSString *)identifier;
- (void)registerClass:(Class)viewClass
    forSupplementaryViewOfKind:(NSString *)kind
           withReuseIdentifier:(NSString *)identifier;
- (void)registerNib:(id)nib
    forSupplementaryViewOfKind:(NSString *)kind
           withReuseIdentifier:(NSString *)identifier;
- (UICollectionViewCell *)dequeueReusableCellWithReuseIdentifier:(NSString *)identifier
                                                    forIndexPath:(NSIndexPath *)indexPath;
- (UICollectionReusableView *)dequeueReusableSupplementaryViewOfKind:(NSString *)kind
                                                 withReuseIdentifier:(NSString *)identifier
                                                        forIndexPath:(NSIndexPath *)indexPath;
- (void)selectItemAtIndexPath:(NSIndexPath *)indexPath
                     animated:(BOOL)animated
               scrollPosition:(UICollectionViewScrollPosition)position;
- (void)deselectItemAtIndexPath:(NSIndexPath *)indexPath animated:(BOOL)animated;
- (NSArray *)indexPathsForSelectedItems;
- (void)scrollToItemAtIndexPath:(NSIndexPath *)indexPath
               atScrollPosition:(UICollectionViewScrollPosition)position
                       animated:(BOOL)animated;
- (void)insertSections:(NSIndexSet *)sections;
- (void)deleteSections:(NSIndexSet *)sections;
- (void)reloadSections:(NSIndexSet *)sections;
- (void)moveSection:(NSInteger)section toSection:(NSInteger)newSection;
- (void)insertItemsAtIndexPaths:(NSArray *)indexPaths;
- (void)deleteItemsAtIndexPaths:(NSArray *)indexPaths;
- (void)reloadItemsAtIndexPaths:(NSArray *)indexPaths;
- (void)moveItemAtIndexPath:(NSIndexPath *)indexPath
                toIndexPath:(NSIndexPath *)newIndexPath;
- (void)performBatchUpdates:(void (^)(void))updates
                 completion:(void (^)(BOOL finished))completion;
@end

@interface UITableViewController : UIViewController {
@public
    UITableView *_tableView;
    NSInteger _tableStyle;
    BOOL _clearsSelectionOnViewWillAppear;
    BOOL _refreshControlSet;
    UIRefreshControl *_refreshControl;
}
- (id)initWithStyle:(UITableViewStyle)style;
- (UITableView *)tableView;
- (void)setTableView:(UITableView *)tableView;
- (BOOL)clearsSelectionOnViewWillAppear;
- (void)setClearsSelectionOnViewWillAppear:(BOOL)clears;
- (UIRefreshControl *)refreshControl;
- (void)setRefreshControl:(UIRefreshControl *)control;
@end

@interface UICollectionViewController : UIViewController {
@public
    UICollectionView *_collectionView;
    BOOL _clearsSelectionOnViewWillAppear;
}
- (id)initWithCollectionViewLayout:(UICollectionViewLayout *)layout;
- (UICollectionView *)collectionView;
- (void)setCollectionView:(UICollectionView *)collectionView;
- (BOOL)clearsSelectionOnViewWillAppear;
- (void)setClearsSelectionOnViewWillAppear:(BOOL)clears;
@end

// --- Auto Layout basics ---------------------------------------

@interface NSLayoutAnchor : NSObject {
@public
    id _item;
    NSInteger _attribute;
}
- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor;
- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                       constant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor;
- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                    constant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor;
- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                 constant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintEqualToConstant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintGreaterThanOrEqualToConstant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintLessThanOrEqualToConstant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                     multiplier:(CGFloat)multiplier;
- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                     multiplier:(CGFloat)multiplier
                                       constant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                  multiplier:(CGFloat)multiplier
                                                    constant:(CGFloat)constant;
- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                               multiplier:(CGFloat)multiplier
                                                 constant:(CGFloat)constant;
@end

@interface NSLayoutConstraint : NSObject {
@public
    id _firstItem;
    NSInteger _firstAttribute;
    NSInteger _relation;
    id _secondItem;
    NSInteger _secondAttribute;
    CGFloat _multiplier;
    CGFloat _constant;
    CGFloat _priority;
    BOOL _active;
    NSString *_identifier;
}
+ (NSLayoutConstraint *)constraintWithItem:(id)view1
                                 attribute:(NSInteger)attribute1
                                 relatedBy:(NSInteger)relation
                                    toItem:(id)view2
                                 attribute:(NSInteger)attribute2
                                multiplier:(CGFloat)multiplier
                                  constant:(CGFloat)constant;
+ (void)activateConstraints:(NSArray *)constraints;
+ (void)deactivateConstraints:(NSArray *)constraints;
- (id)firstItem;
- (NSInteger)firstAttribute;
- (NSInteger)relation;
- (id)secondItem;
- (NSInteger)secondAttribute;
- (CGFloat)multiplier;
- (CGFloat)constant;
- (void)setConstant:(CGFloat)constant;
- (CGFloat)priority;
- (void)setPriority:(CGFloat)priority;
- (BOOL)isActive;
- (void)setActive:(BOOL)active;
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)identifier;
@end

@interface UILayoutGuide : NSObject {
@public
    UIView *_owningView;
    NSString *_identifier;
}
- (UIView *)owningView;
- (CGRect)layoutFrame;
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)identifier;
- (NSLayoutAnchor *)leftAnchor;
- (NSLayoutAnchor *)rightAnchor;
- (NSLayoutAnchor *)topAnchor;
- (NSLayoutAnchor *)bottomAnchor;
- (NSLayoutAnchor *)leadingAnchor;
- (NSLayoutAnchor *)trailingAnchor;
- (NSLayoutAnchor *)widthAnchor;
- (NSLayoutAnchor *)heightAnchor;
- (NSLayoutAnchor *)centerXAnchor;
- (NSLayoutAnchor *)centerYAnchor;
@end

// --- UIStackView ----------------------------------------------

@interface UIStackView : UIView {
@public
    NSMutableArray *_arrangedSubviews;
    NSInteger _axis;
    CGFloat _spacing;
    NSInteger _distribution;
    NSInteger _alignment;
    BOOL _baselineRelativeArrangement;
    BOOL _layoutMarginsRelativeArrangement;
    NSMutableDictionary *_customSpacing;
}
- (id)initWithArrangedSubviews:(NSArray *)views;
- (NSArray *)arrangedSubviews;
- (void)addArrangedSubview:(UIView *)view;
- (void)removeArrangedSubview:(UIView *)view;
- (void)insertArrangedSubview:(UIView *)view atIndex:(NSUInteger)index;
- (NSInteger)axis;
- (void)setAxis:(NSInteger)axis;
- (CGFloat)spacing;
- (void)setSpacing:(CGFloat)spacing;
- (NSInteger)distribution;
- (void)setDistribution:(NSInteger)distribution;
- (NSInteger)alignment;
- (void)setAlignment:(NSInteger)alignment;
- (BOOL)isBaselineRelativeArrangement;
- (void)setBaselineRelativeArrangement:(BOOL)baseline;
- (BOOL)isLayoutMarginsRelativeArrangement;
- (void)setLayoutMarginsRelativeArrangement:(BOOL)margins;
- (void)setCustomSpacing:(CGFloat)spacing afterView:(UIView *)view;
- (CGFloat)customSpacingAfterView:(UIView *)view;
@end

// --- UIPickerView ---------------------------------------------

@interface UIPickerView : UIView {
@public
    id _dataSource;
    id _delegate;
    BOOL _showsSelectionIndicator;
    NSMutableArray *_componentCounts;
    NSMutableArray *_componentTitles;
    NSMutableArray *_componentWidths;
    NSMutableArray *_rowHeights;
    NSMutableArray *_selectedRows;
}
- (id)dataSource;
- (void)setDataSource:(id)dataSource;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)showsSelectionIndicator;
- (void)setShowsSelectionIndicator:(BOOL)shows;
- (NSInteger)numberOfComponents;
- (NSInteger)numberOfRowsInComponent:(NSInteger)component;
- (CGSize)rowSizeForComponent:(NSInteger)component;
- (UIView *)viewForRow:(NSInteger)row forComponent:(NSInteger)component;
- (void)reloadAllComponents;
- (void)reloadComponent:(NSInteger)component;
- (void)selectRow:(NSInteger)row inComponent:(NSInteger)component animated:(BOOL)animated;
- (NSInteger)selectedRowInComponent:(NSInteger)component;
@end

@protocol UIPickerViewDataSource
- (NSInteger)numberOfComponentsInPickerView:(UIPickerView *)pickerView;
- (NSInteger)pickerView:(UIPickerView *)pickerView numberOfRowsInComponent:(NSInteger)component;
@end

@protocol UIPickerViewDelegate
@optional
- (CGFloat)pickerView:(UIPickerView *)pickerView widthForComponent:(NSInteger)component;
- (CGFloat)pickerView:(UIPickerView *)pickerView rowHeightForComponent:(NSInteger)component;
- (NSString *)pickerView:(UIPickerView *)pickerView titleForRow:(NSInteger)row forComponent:(NSInteger)component;
- (id)pickerView:(UIPickerView *)pickerView attributedTitleForRow:(NSInteger)row forComponent:(NSInteger)component;
- (UIView *)pickerView:(UIPickerView *)pickerView viewForRow:(NSInteger)row forComponent:(NSInteger)component reusingView:(UIView *)view;
- (void)pickerView:(UIPickerView *)pickerView didSelectRow:(NSInteger)row inComponent:(NSInteger)component;
@end

// --- UIDatePicker ---------------------------------------------

// NSDate/NSCalendar/NSLocale/NSTimeZone are host Foundation
// classes; only the selectors the picker surface needs are
// declared here. NSDate objects cross as host objects, the
// picker state itself is the interval in guest ivars.
@interface NSCalendar : NSObject
+ (NSCalendar *)currentCalendar;
@end

@interface NSLocale : NSObject
+ (NSLocale *)currentLocale;
@end

@interface NSTimeZone : NSObject
+ (NSTimeZone *)localTimeZone;
@end

typedef NSInteger UIDatePickerMode;
enum {
    UIDatePickerModeTime = 0,
    UIDatePickerModeDate = 1,
    UIDatePickerModeDateAndTime = 2,
    UIDatePickerModeCountDownTimer = 3,
};

typedef NSInteger UIDatePickerStyle;
enum {
    UIDatePickerStyleAutomatic = 0,
    UIDatePickerStyleWheels = 1,
    UIDatePickerStyleCompact = 2,
    UIDatePickerStyleInline = 3,
};

@interface UIDatePicker : UIControl {
@public
    NSInteger _datePickerMode;
    NSTimeInterval _dateInterval;
    NSTimeInterval _minimumInterval;
    NSTimeInterval _maximumInterval;
    BOOL _hasMinimum;
    BOOL _hasMaximum;
    NSInteger _minuteInterval;
    NSTimeInterval _countDownDuration;
    NSInteger _preferredDatePickerStyle;
    id _calendar;
    id _locale;
    id _timeZone;
}
- (NSDate *)date;
- (void)setDate:(NSDate *)date;
- (void)setDate:(NSDate *)date animated:(BOOL)animated;
- (UIDatePickerMode)datePickerMode;
- (void)setDatePickerMode:(UIDatePickerMode)mode;
- (NSDate *)minimumDate;
- (void)setMinimumDate:(NSDate *)date;
- (NSDate *)maximumDate;
- (void)setMaximumDate:(NSDate *)date;
- (NSInteger)minuteInterval;
- (void)setMinuteInterval:(NSInteger)interval;
- (NSTimeInterval)countDownDuration;
- (void)setCountDownDuration:(NSTimeInterval)duration;
- (UIDatePickerStyle)preferredDatePickerStyle;
- (void)setPreferredDatePickerStyle:(UIDatePickerStyle)style;
- (UIDatePickerStyle)datePickerStyle;
- (NSCalendar *)calendar;
- (void)setCalendar:(NSCalendar *)calendar;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
@end

// --- UIPasteboard ---------------------------------------------
//
// The general pasteboard plus named pasteboards, the copy /
// paste surface every real app touches. State is guest-side:
// items are type -> value dictionaries (NSString for
// public.utf8-plain-text, NSData for raw types, UIImage for
// public.png), changeCount bumps on every mutation, and the
// typed accessors (string / strings / image / data / value)
// read and replace the item list the way UIKit does.

typedef NSString *UIPasteboardName;
extern UIPasteboardName const UIPasteboardNameGeneral;

@interface UIPasteboard : NSObject {
@public
    NSString *_name;
    NSMutableArray *_items;
    NSInteger _changeCount;
    BOOL _persistent;
}
+ (UIPasteboard *)generalPasteboard;
+ (UIPasteboard *)pasteboardWithName:(UIPasteboardName)name
                              create:(BOOL)create;
+ (UIPasteboard *)pasteboardWithUniqueName;
+ (void)removePasteboardWithName:(UIPasteboardName)name;
- (UIPasteboardName)name;
- (NSInteger)changeCount;
- (BOOL)isPersistent;
- (void)setPersistent:(BOOL)persistent;
- (NSArray *)pasteboardTypes;
- (BOOL)containsPasteboardTypes:(NSArray *)pasteboardTypes;
- (NSData *)dataForPasteboardType:(NSString *)pasteboardType;
- (id)valueForPasteboardType:(NSString *)pasteboardType;
- (void)setValue:(id)value forPasteboardType:(NSString *)pasteboardType;
- (void)setData:(NSData *)data forPasteboardType:(NSString *)pasteboardType;
- (NSArray *)items;
- (void)setItems:(NSArray *)items;
- (void)addItems:(NSArray *)items;
- (NSUInteger)numberOfItems;
- (NSIndexSet *)itemSetWithPasteboardTypes:(NSArray *)pasteboardTypes;
- (NSArray *)dataForPasteboardType:(NSString *)pasteboardType
                       inItemSet:(NSIndexSet *)itemSet;
- (NSArray *)valuesForPasteboardType:(NSString *)pasteboardType
                         inItemSet:(NSIndexSet *)itemSet;
- (NSString *)string;
- (void)setString:(NSString *)string;
- (NSArray *)strings;
- (void)setStrings:(NSArray *)strings;
- (BOOL)hasStrings;
- (UIImage *)image;
- (void)setImage:(UIImage *)image;
- (NSArray *)images;
- (void)setImages:(NSArray *)images;
- (BOOL)hasImages;
- (BOOL)hasURLs;
@end

@interface NSValue (GuestGeometry)
+ (NSValue *)valueWithCGRect:(CGRect)rect;
+ (NSValue *)valueWithCGPoint:(CGPoint)point;
+ (NSValue *)valueWithCGSize:(CGSize)size;
+ (NSValue *)valueWithUIEdgeInsets:(UIEdgeInsets)insets;
- (CGRect)CGRectValue;
- (CGPoint)CGPointValue;
- (CGSize)CGSizeValue;
- (UIEdgeInsets)UIEdgeInsetsValue;
@end

@interface UIView (GuestAnchors)
- (NSLayoutAnchor *)leftAnchor;
- (NSLayoutAnchor *)rightAnchor;
- (NSLayoutAnchor *)topAnchor;
- (NSLayoutAnchor *)bottomAnchor;
- (NSLayoutAnchor *)leadingAnchor;
- (NSLayoutAnchor *)trailingAnchor;
- (NSLayoutAnchor *)widthAnchor;
- (NSLayoutAnchor *)heightAnchor;
- (NSLayoutAnchor *)centerXAnchor;
- (NSLayoutAnchor *)centerYAnchor;
- (NSLayoutAnchor *)firstBaselineAnchor;
- (NSLayoutAnchor *)lastBaselineAnchor;
- (UILayoutGuide *)safeAreaLayoutGuide;
@end


// Gate widening 188+189: timing
// parameters. Real values held in
// the guest objects; no animation
// or spring motion is faked.
typedef struct CGVector {
    CGFloat dx;
    CGFloat dy;
} CGVector;

static inline CGVector CGVectorMake(CGFloat dx, CGFloat dy) {
    CGVector vector = {dx, dy};
    return vector;
}

typedef NSInteger UIViewAnimationCurve;
enum {
    UIViewAnimationCurveEaseInOut = 0,
    UIViewAnimationCurveEaseIn = 1,
    UIViewAnimationCurveEaseOut = 2,
    UIViewAnimationCurveLinear = 3,
};

typedef NSInteger UITimingCurveType;
enum {
    UITimingCurveTypeCubic = 0,
    UITimingCurveTypeSpring = 1,
};

@interface UICubicTimingParameters : NSObject {
@public
    NSInteger _curve;
    CGPoint _controlPoint1;
    CGPoint _controlPoint2;
}
- (id)init;
- (id)initWithAnimationCurve:(UIViewAnimationCurve)curve;
- (id)initWithControlPoint1:(CGPoint)point1
              controlPoint2:(CGPoint)point2;
- (id)initWithCoder:(id)coder;
- (UIViewAnimationCurve)animationCurve;
- (CGPoint)controlPoint1;
- (CGPoint)controlPoint2;
- (UITimingCurveType)timingCurveType;
- (UICubicTimingParameters *)cubicTimingParameters;
- (id)springTimingParameters;
- (id)copyWithZone:(void *)zone;
- (NSString *)description;
@end

@interface UISpringTimingParameters : NSObject {
@public
    CGFloat _dampingRatio;
    CGFloat _mass;
    CGFloat _stiffness;
    CGFloat _damping;
    CGFloat _duration;
    CGFloat _bounce;
    CGVector _initialVelocity;
}
- (id)init;
- (id)initWithDampingRatio:(CGFloat)ratio;
- (id)initWithDampingRatio:(CGFloat)ratio
           initialVelocity:(CGVector)velocity;
- (id)initWithMass:(CGFloat)mass
         stiffness:(CGFloat)stiffness
           damping:(CGFloat)damping
   initialVelocity:(CGVector)velocity;
- (id)initWithDuration:(CGFloat)duration
                bounce:(CGFloat)bounce;
- (id)initWithDuration:(CGFloat)duration
                bounce:(CGFloat)bounce
       initialVelocity:(CGVector)velocity;
- (id)initWithCoder:(id)coder;
- (CGVector)initialVelocity;
- (UITimingCurveType)timingCurveType;
- (id)cubicTimingParameters;
- (UISpringTimingParameters *)springTimingParameters;
- (id)copyWithZone:(void *)zone;
- (NSString *)description;
@end

// Gate widening 190+191:
// acceleration. Real values held
// in the guest objects; no sensor
// is read and no motion event is
// faked or delivered.
typedef double UIAccelerationValue;

@class UIAccelerometer;
@class UIAcceleration;

@protocol UIAccelerometerDelegate <NSObject>
@optional
- (void)accelerometer:(UIAccelerometer *)accelerometer
        didAccelerate:(UIAcceleration *)acceleration;
@end

@interface UIAcceleration : NSObject {
@public
    NSTimeInterval _timestamp;
    UIAccelerationValue _x;
    UIAccelerationValue _y;
    UIAccelerationValue _z;
}
- (id)init;
// Internal construction path a
// real sensor delivery would
// use; public properties below
// stay read-only.
- (id)initWithTimestamp:(NSTimeInterval)timestamp
                      x:(UIAccelerationValue)x
                      y:(UIAccelerationValue)y
                      z:(UIAccelerationValue)z;
- (id)initWithCoder:(id)coder;
- (NSTimeInterval)timestamp;
- (UIAccelerationValue)x;
- (UIAccelerationValue)y;
- (UIAccelerationValue)z;
- (NSString *)description;
@end

@interface UIAccelerometer : NSObject {
@public
    id _delegate;
    NSTimeInterval _updateInterval;
}
+ (UIAccelerometer *)sharedAccelerometer;
- (id)init;
- (id)initWithCoder:(id)coder;
// Weak-held: the delegate is
// stored, never retained.
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSTimeInterval)updateInterval;
- (void)setUpdateInterval:(NSTimeInterval)interval;
- (NSString *)description;
@end

// Gate widening 192+193: screen
// mode and dictation phrase. Real
// values held in the guest
// objects; no display mode is
// switched and no dictation is
// recognized or faked. Invalid
// value-init arguments raise
// NSInvalidArgumentException on
// the host; in the guest the
// init returns nil and the old
// values stay.
@interface UIScreenMode : NSObject {
@public
    CGSize _size;
    double _pixelAspectRatio;
}
- (id)init;
// Internal construction path a
// real screen would use; public
// properties below stay
// read-only.
- (id)initWithSize:(CGSize)size
    pixelAspectRatio:(double)pixelAspectRatio;
- (id)initWithCoder:(id)coder;
- (CGSize)size;
- (double)pixelAspectRatio;
- (NSString *)description;
@end

@interface UIDictationPhrase : NSObject {
@public
    NSString *_text;
    NSArray *_alternatives;
}
- (id)init;
// Internal construction path a
// real dictation delivery would
// use; public properties below
// stay read-only.
- (id)initWithText:(NSString *)text
    alternativeInterpretations:(NSArray *)alternatives;
- (id)initWithCoder:(id)coder;
- (NSString *)text;
- (NSArray *)alternativeInterpretations;
- (NSString *)description;
@end

// Gate widening 194+195: lexicon
// entry and string drawing
// context. Real values held in
// the guest objects; no lexicon
// is loaded and no text is
// measured or faked. Invalid
// arguments raise
// NSInvalidArgumentException on
// the host; in the guest the
// init returns nil or the setter
// is refused and the old values
// stay.
@interface UILexiconEntry : NSObject {
@public
    NSString *_userInput;
    NSString *_documentText;
}
- (id)init;
// Internal construction path a
// real supplementary lexicon
// would use; public properties
// below stay read-only.
- (id)initWithUserInput:(NSString *)userInput
           documentText:(NSString *)documentText;
- (id)initWithCoder:(id)coder;
- (NSString *)userInput;
- (NSString *)documentText;
- (NSString *)description;
@end

@interface NSStringDrawingContext : NSObject {
@public
    double _minimumScaleFactor;
    double _actualScaleFactor;
    double _minimumTrackingAdjustment;
    double _actualTrackingAdjustment;
    CGRect _totalBounds;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)minimumScaleFactor;
- (void)setMinimumScaleFactor:(double)factor;
- (double)actualScaleFactor;
- (double)minimumTrackingAdjustment;
- (void)setMinimumTrackingAdjustment:(double)adjustment;
- (double)actualTrackingAdjustment;
- (CGRect)totalBounds;
- (id)copyWithZone:(void *)zone;
- (NSString *)description;
@end

// Gate widening 196+197: data
// asset and menu item. Real
// values held in the guest
// objects; no asset catalog is
// loaded and no menu is shown
// or faked. Invalid arguments
// raise NSInvalidArgumentException
// on the host; in the guest the
// init returns nil or the setter
// is refused and the old values
// stay.
@interface NSDataAsset : NSObject {
@public
    NSString *_name;
    NSData *_data;
    NSString *_typeIdentifier;
}
- (id)init;
- (id)initWithName:(NSString *)name;
- (id)initWithName:(NSString *)name
            bundle:(id)bundle;
// Internal construction path a
// real asset catalog would use;
// public properties below stay
// read-only.
- (id)initWithName:(NSString *)name
              data:(NSData *)data
    typeIdentifier:(NSString *)typeIdentifier;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (NSData *)data;
- (NSString *)typeIdentifier;
- (NSString *)description;
@end

@interface UIMenuItem : NSObject {
@public
    NSString *_title;
    SEL _action;
}
- (id)init;
- (id)initWithTitle:(NSString *)title
             action:(SEL)action;
- (id)initWithCoder:(id)coder;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (SEL)action;
- (void)setAction:(SEL)action;
- (NSString *)description;
@end

// Gate widening 198+199: custom
// rotor and bar button group.
// Real values held in the guest
// objects; no accessibility
// search is run and no toolbar
// is shown or faked. Invalid
// arguments raise
// NSInvalidArgumentException
// on the host; in the guest the
// init returns nil or the setter
// is refused and old values stay.
@interface UIAccessibilityCustomRotor : NSObject {
@public
    NSString *_name;
    NSAttributedString *_attributedName;
    NSInteger _systemRotorType;
    id _itemSearchBlock;
}
- (id)init;
- (id)initWithName:(NSString *)name
   itemSearchBlock:(id)itemSearchBlock;
- (id)initWithAttributedName:(NSAttributedString *)name
             itemSearchBlock:(id)itemSearchBlock;
- (id)initWithSystemType:(NSInteger)systemType
         itemSearchBlock:(id)itemSearchBlock;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (void)setName:(NSString *)name;
- (NSAttributedString *)attributedName;
- (void)setAttributedName:(NSAttributedString *)name;
- (NSInteger)systemRotorType;
- (id)itemSearchBlock;
- (void)setItemSearchBlock:(id)block;
- (NSString *)description;
@end

@interface UIBarButtonItemGroup : NSObject {
@public
    NSArray *_barButtonItems;
    UIBarButtonItem *_representativeItem;
    BOOL _hidden;
    BOOL _alwaysAvailable;
    id _menuRepresentation;
}
- (id)init;
- (id)initWithBarButtonItems:(NSArray *)items
          representativeItem:(UIBarButtonItem *)item;
- (id)initWithCoder:(id)coder;
- (NSArray *)barButtonItems;
- (void)setBarButtonItems:(NSArray *)items;
- (UIBarButtonItem *)representativeItem;
- (BOOL)isHidden;
- (void)setHidden:(BOOL)hidden;
- (BOOL)alwaysAvailable;
- (void)setAlwaysAvailable:(BOOL)always;
- (id)menuRepresentation;
- (void)setMenuRepresentation:(id)menu;
- (BOOL)isDisplayingRepresentativeItem;
- (NSString *)description;
@end

// Gate widening 200+201: rotor
// item result and search
// predicate. Real values held
// in the guest objects; no
// accessibility search is run
// or faked. Bad search
// direction raises
// NSInvalidArgumentException
// on the host; in the guest the
// setter is refused and the old
// value stays.
@interface UIAccessibilityCustomRotorItemResult : NSObject {
@public
    id _targetElement;
    id _targetRange;
}
- (id)init;
- (id)initWithTargetElement:(id)targetElement
                targetRange:(id)targetRange;
- (id)initWithCoder:(id)coder;
- (id)targetElement;
- (void)setTargetElement:(id)element;
- (id)targetRange;
- (void)setTargetRange:(id)range;
- (NSString *)description;
@end

@interface UIAccessibilityCustomRotorSearchPredicate : NSObject {
@public
    UIAccessibilityCustomRotorItemResult *_currentItem;
    NSInteger _searchDirection;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (UIAccessibilityCustomRotorItemResult *)currentItem;
- (void)setCurrentItem:(UIAccessibilityCustomRotorItemResult *)item;
- (NSInteger)searchDirection;
- (void)setSearchDirection:(NSInteger)direction;
- (NSString *)description;
@end

// Gate widening 202+203:
// location descriptor and bar
// minimization. Real values
// held in the guest objects;
// no accessibility location
// is announced and no bar is
// minimized or faked. Nil name
// and unknown behavior raise
// NSInvalidArgumentException
// on the host; in the guest
// the init returns nil or the
// setter is refused and the
// old value stays.
@interface UIAccessibilityLocationDescriptor : NSObject {
@public
    NSString *_name;
    NSAttributedString *_attributedName;
    CGPoint _point;
    UIView *_view;
}
- (id)init;
- (id)initWithName:(NSString *)name
             point:(CGPoint)point
            inView:(UIView *)view;
- (id)initWithAttributedName:(NSAttributedString *)name
                       point:(CGPoint)point
                      inView:(UIView *)view;
- (id)initWithName:(NSString *)name
              view:(UIView *)view;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (NSAttributedString *)attributedName;
- (CGPoint)point;
- (UIView *)view;
- (NSString *)description;
@end

@interface UIBarMinimization : NSObject {
@public
    NSInteger _minimizationBehavior;
    NSInteger _restorationBehavior;
    NSInteger _safeAreaAdjustment;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)minimizationBehavior;
- (void)setMinimizationBehavior:(NSInteger)behavior;
- (NSInteger)restorationBehavior;
- (void)setRestorationBehavior:(NSInteger)behavior;
- (NSInteger)safeAreaAdjustment;
- (void)setSafeAreaAdjustment:(NSInteger)adjustment;
- (NSString *)description;
@end

// Gate widening 204+205:
// activity items configuration
// and bar button item badge.
// Real values held in the
// guest objects; no share
// sheet is shown and no badge
// is drawn or faked. Nil array,
// unknown interaction, negative
// count and nil string raise
// NSInvalidArgumentException
// on the host; in the guest
// the init or factory returns
// nil or the setter is refused
// and the old value stays.
@interface UIActivityItemsConfiguration : NSObject {
@public
    NSArray *_itemProviders;
    NSArray *_objects;
    id _localObject;
    NSInteger _supportedInteractions;
}
- (id)init;
- (id)initWithItemProviders:(NSArray *)itemProviders;
- (id)initWithObjects:(NSArray *)objects;
- (id)initWithCoder:(id)coder;
+ (id)activityItemsConfigurationWithItemProviders:(NSArray *)itemProviders;
+ (id)activityItemsConfigurationWithObjects:(NSArray *)objects;
- (NSArray *)itemProviders;
- (NSArray *)objects;
- (id)localObject;
- (void)setLocalObject:(id)localObject;
- (NSInteger)supportedInteractions;
- (void)setSupportedInteractions:(NSInteger)interactions;
- (NSString *)description;
@end

@interface UIBarButtonItemBadge : NSObject {
@public
    NSString *_stringValue;
    BOOL _isIndicator;
    UIColor *_backgroundColor;
    UIColor *_foregroundColor;
    UIFont *_font;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)badgeWithCount:(NSInteger)count;
+ (id)badgeWithString:(NSString *)string;
+ (id)indicatorBadge;
- (NSString *)stringValue;
- (UIColor *)backgroundColor;
- (void)setBackgroundColor:(UIColor *)color;
- (UIColor *)foregroundColor;
- (void)setForegroundColor:(UIColor *)color;
- (UIFont *)font;
- (void)setFont:(UIFont *)font;
- (NSString *)description;
@end

// Gate widening 206+207:
// band selection interaction
// and arrangement view state.
// Real values held in the
// guest objects; no band
// selection is run and no
// view is arranged or faked.
// Nil selection handler and
// unknown split axis raise
// NSInvalidArgumentException
// on the host; in the guest
// the init returns nil or
// the setter is refused and
// the old value stays.
@interface UIBandSelectionInteraction : NSObject {
@public
    BOOL _enabled;
    NSInteger _state;
    CGRect _selectionRect;
    NSInteger _initialModifierFlags;
    id _selectionHandler;
    id _shouldBeginHandler;
}
- (id)init;
- (id)initWithSelectionHandler:(id)handler;
- (id)initWithCoder:(id)coder;
- (BOOL)isEnabled;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)enabled;
- (NSInteger)state;
- (CGRect)selectionRect;
- (NSInteger)initialModifierFlags;
- (id)selectionHandler;
- (id)shouldBeginHandler;
- (void)setShouldBeginHandler:(id)handler;
- (NSString *)description;
@end

@interface UIArrangementViewState : NSObject {
@public
    BOOL _hidden;
    NSInteger _splitAxis;
    NSInteger _zIndex;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)hidden;
- (BOOL)isHidden;
- (void)setHidden:(BOOL)hidden;
- (NSInteger)splitAxis;
- (void)setSplitAxis:(NSInteger)axis;
- (NSInteger)zIndex;
- (void)setZIndex:(NSInteger)zIndex;
- (NSString *)description;
@end

// Gate widening 208+209:
// calendar selection and
// calendar view decoration.
// Real values held in the
// guest objects; no calendar
// view is refreshed and no
// decoration is drawn or
// faked. Nil color, image or
// provider and unknown size
// raise
// NSInvalidArgumentException
// on the host; in the guest
// the factory or init
// returns nil and the old
// values stay.
@interface UICalendarSelection : NSObject {
@public
    NSInteger _updateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (void)updateSelectableDates;
- (NSString *)description;
@end

@interface UICalendarViewDecoration : NSObject {
@public
    NSInteger _kind;
    id _color;
    id _image;
    NSInteger _size;
    id _customViewProvider;
}
+ (id)decorationWithColor:(id)color size:(NSInteger)size;
+ (id)decorationWithImage:(id)image;
+ (id)decorationWithImage:(id)image
                    color:(id)color
                     size:(NSInteger)size;
+ (id)decorationWithCustomViewProvider:(id)provider;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithImage:(id)image
              color:(id)color
               size:(NSInteger)size;
- (id)initWithCustomViewProvider:(id)provider;
- (NSString *)description;
@end

// Gate widening 210+211:
// canvas feedback generator
// and cell accessory. Real
// values held in the guest
// objects; no haptic is
// played and no accessory is
// drawn or faked. A
// non-finite point, unknown
// displayed state and
// invalid reserved width
// raise
// NSInvalidArgumentException
// on the host; in the guest
// they are refused and the
// old values stay.
@interface UICanvasFeedbackGenerator : NSObject {
@public
    NSInteger _prepareCount;
    NSInteger _alignmentCount;
    double _alignmentX;
    double _alignmentY;
    NSInteger _pathCount;
    double _pathX;
    double _pathY;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (void)prepare;
- (void)alignmentOccurredAt:(CGPoint)point;
- (void)pathCompletedAt:(CGPoint)point;
- (NSString *)description;
@end

@interface UICellAccessory : NSObject {
@public
    NSInteger _displayedState;
    BOOL _hidden;
    double _reservedLayoutWidth;
    id _tintColor;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)displayedState;
- (void)setDisplayedState:(NSInteger)state;
- (BOOL)isHidden;
- (BOOL)hidden;
- (void)setHidden:(BOOL)hidden;
- (double)reservedLayoutWidth;
- (void)setReservedLayoutWidth:(double)width;
- (id)tintColor;
- (void)setTintColor:(id)color;
- (NSString *)description;
@end

// Gate widening 212+213:
// list configuration and
// orthogonal scrolling
// properties. Real values
// held in the guest
// objects; no list is laid
// out and no section is
// scrolled or faked. An
// unknown appearance, mode,
// bounce or rate and an
// invalid padding raise
// NSInvalidArgumentException
// on the host; in the guest
// they are refused and the
// old values stay.
@interface UICollectionLayoutListConfiguration : NSObject {
@public
    NSInteger _appearance;
    BOOL _showsSeparators;
    id _backgroundColor;
    id _separatorConfiguration;
    NSInteger _headerMode;
    NSInteger _footerMode;
    double _headerTopPadding;
    id _leadingSwipeProvider;
    id _trailingSwipeProvider;
    id _itemSeparatorHandler;
}
- (id)init;
- (id)initWithAppearance:(NSInteger)appearance;
- (id)initWithCoder:(id)coder;
- (NSInteger)appearance;
- (BOOL)showsSeparators;
- (void)setShowsSeparators:(BOOL)shows;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)color;
- (id)separatorConfiguration;
- (void)setSeparatorConfiguration:(id)config;
- (NSInteger)headerMode;
- (void)setHeaderMode:(NSInteger)mode;
- (NSInteger)footerMode;
- (void)setFooterMode:(NSInteger)mode;
- (double)headerTopPadding;
- (void)setHeaderTopPadding:(double)padding;
- (id)leadingSwipeActionsConfigurationProvider;
- (void)setLeadingSwipeActionsConfigurationProvider:(id)provider;
- (id)trailingSwipeActionsConfigurationProvider;
- (void)setTrailingSwipeActionsConfigurationProvider:(id)provider;
- (id)itemSeparatorHandler;
- (void)setItemSeparatorHandler:(id)handler;
- (NSString *)description;
@end

@interface UICollectionLayoutSectionOrthogonalScrollingProperties : NSObject {
@public
    NSInteger _bounce;
    NSInteger _decelerationRate;
}
- (id)init;
- (id)initWithBounce:(NSInteger)bounce
    decelerationRate:(NSInteger)rate;
- (id)initWithCoder:(id)coder;
- (NSInteger)bounce;
- (void)setBounce:(NSInteger)bounce;
- (NSInteger)decelerationRate;
- (void)setDecelerationRate:(NSInteger)rate;
- (NSString *)description;
@end

// Gate widening 214+215:
// cell registration and
// compositional layout
// configuration. Real
// values held in the guest
// objects; no cell is
// registered or dequeued
// and no layout is
// computed or faked. A nil
// class, nib or handler
// and an unknown direction
// or reference and an
// invalid spacing raise
// NSInvalidArgumentException
// on the host; in the guest
// they are refused and the
// old values stay.
@interface UICollectionViewCellRegistration : NSObject {
@public
    Class _cellClass;
    id _cellNib;
    id _configurationHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)registrationWithCellClass:(Class)cellClass
    configurationHandler:(id)handler;
+ (id)registrationWithCellNib:(id)cellNib
    configurationHandler:(id)handler;
- (Class)cellClass;
- (id)cellNib;
- (id)configurationHandler;
- (NSString *)description;
@end

@interface UICollectionViewCompositionalLayoutConfiguration : NSObject {
@public
    NSInteger _scrollDirection;
    double _interSectionSpacing;
    NSInteger _contentInsetsReference;
    id _boundarySupplementaryItems;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)scrollDirection;
- (void)setScrollDirection:(NSInteger)direction;
- (double)interSectionSpacing;
- (void)setInterSectionSpacing:(double)spacing;
- (NSInteger)contentInsetsReference;
- (void)setContentInsetsReference:(NSInteger)reference;
- (id)boundarySupplementaryItems;
- (void)setBoundarySupplementaryItems:(id)items;
- (NSString *)description;
@end


// Gate widening 216+217:
// diffable data source and
// its reference form. Real
// collection view, provider,
// handler and applied
// snapshot handles held;
// no cell provided, no diff
// computed, no reload or
// completion faked, so
// identifier lookups find
// nothing. Nil collection
// view, cell provider,
// snapshot or section
// raises on the host; in
// the guest refused / nil
// and old values stay.
@interface UICollectionViewDiffableDataSource : NSObject {
@public
    id _collectionView;
    id _cellProvider;
    id _supplementaryViewProvider;
    id _reorderingHandlers;
    id _sectionSnapshotHandlers;
    id _snapshot;
    id _sectionSnapshot;
    id _sectionSnapshotSection;
    BOOL _animatingDifferences;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithCollectionView:(id)collectionView
    cellProvider:(id)cellProvider;
- (id)collectionView;
- (id)cellProvider;
- (id)supplementaryViewProvider;
- (void)setSupplementaryViewProvider:(id)provider;
- (id)reorderingHandlers;
- (void)setReorderingHandlers:(id)handlers;
- (id)sectionSnapshotHandlers;
- (void)setSectionSnapshotHandlers:(id)handlers;
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating;
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating
    completion:(id)completion;
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating;
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating
    completion:(id)completion;
- (void)applySnapshotUsingReloadData:(id)snapshot;
- (void)applySnapshotUsingReloadData:(id)snapshot
    completion:(id)completion;
- (id)snapshot;
- (id)snapshotForSection:(id)section;
- (NSInteger)indexForSectionIdentifier:(id)identifier;
- (id)indexPathForItemIdentifier:(id)identifier;
- (id)itemIdentifierForIndexPath:(id)indexPath;
- (id)sectionIdentifierForIndex:(NSInteger)index;
- (NSString *)description;
@end

@interface UICollectionViewDiffableDataSourceReference : NSObject {
@public
    id _collectionView;
    id _cellProvider;
    id _supplementaryViewProvider;
    id _reorderingHandlers;
    id _sectionSnapshotHandlers;
    id _snapshot;
    id _sectionSnapshot;
    id _sectionSnapshotSection;
    BOOL _animatingDifferences;
}
- (id)initWithCollectionView:(id)collectionView
    cellProvider:(id)cellProvider;
- (id)collectionView;
- (id)cellProvider;
- (id)supplementaryViewProvider;
- (id)reorderingHandlers;
- (id)sectionSnapshotHandlers;
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating;
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating
    completion:(id)completion;
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating;
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating
    completion:(id)completion;
- (void)applySnapshotUsingReloadData:(id)snapshot;
- (void)applySnapshotUsingReloadData:(id)snapshot
    completion:(id)completion;
- (id)snapshot;
- (id)snapshotForSection:(id)section;
- (NSInteger)indexForSectionIdentifier:(id)identifier;
- (id)indexPathForItemIdentifier:(id)identifier;
- (id)itemIdentifierFor:(id)indexPath;
- (id)sectionIdentifierFor:(NSInteger)index;
- (NSString *)description;
@end

// Gate widening 218+219:
// diffable handlers.
// Handler block handles
// held as given, settable
// back to nil; no handler
// invoked, no reorder,
// expand or collapse faked.
@interface UICollectionViewDiffableDataSourceReorderingHandlers : NSObject {
@public
    id _canReorderItemHandler;
    id _willReorderHandler;
    id _didReorderHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)canReorderItemHandler;
- (void)setCanReorderItemHandler:(id)handler;
- (id)willReorderHandler;
- (void)setWillReorderHandler:(id)handler;
- (id)didReorderHandler;
- (void)setDidReorderHandler:(id)handler;
- (NSString *)description;
@end

@interface UICollectionViewDiffableDataSourceSectionSnapshotHandlers : NSObject {
@public
    id _shouldExpandItemHandler;
    id _shouldCollapseItemHandler;
    id _snapshotForExpandingParentItemHandler;
    id _willExpandItemHandler;
    id _willCollapseItemHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)shouldExpandItemHandler;
- (void)setShouldExpandItemHandler:(id)handler;
- (id)shouldCollapseItemHandler;
- (void)setShouldCollapseItemHandler:(id)handler;
- (id)snapshotForExpandingParentItemHandler;
- (void)setSnapshotForExpandingParentItemHandler:(id)handler;
- (id)willExpandItemHandler;
- (void)setWillExpandItemHandler:(id)handler;
- (id)willCollapseItemHandler;
- (void)setWillCollapseItemHandler:(id)handler;
- (NSString *)description;
@end

// Gate widening 220+221:
// placeholder and
// supplementary registration.
// Handles held as given,
// nil parts refused; no
// placeholder inserted, no
// view registered, no
// handler invoked or faked.
@interface UICollectionViewPlaceholder : NSObject {
@public
    id _insertionIndexPath;
    id _reuseIdentifier;
    id _cellUpdateHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier;
- (id)cellUpdateHandler;
- (void)setCellUpdateHandler:(id)handler;
- (NSString *)description;
@end

@interface UICollectionViewSupplementaryRegistration : NSObject {
@public
    Class _supplementaryClass;
    id _supplementaryNib;
    id _elementKind;
    id _configurationHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)registrationWithSupplementaryClass:(Class)supplementaryClass
    elementKind:(NSString *)elementKind
    configurationHandler:(id)handler;
+ (id)registrationWithSupplementaryNib:(id)supplementaryNib
    elementKind:(NSString *)elementKind
    configurationHandler:(id)handler;
- (Class)supplementaryClass;
- (id)supplementaryNib;
- (NSString *)elementKind;
- (id)configurationHandler;
- (NSString *)description;
@end

// Gate widening 222+223:
// update item and drop
// placeholder. Handles held
// as given, invalid parts
// refused; no layout update
// or drop committed, no
// provider invoked or faked.
@interface UICollectionViewUpdateItem : NSObject {
@public
    NSInteger _updateAction;
    id _indexPathBeforeUpdate;
    id _indexPathAfterUpdate;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithAction:(NSInteger)action
    forIndexPathBeforeUpdate:(id)before
    forIndexPathAfterUpdate:(id)after;
- (NSInteger)updateAction;
- (id)indexPathBeforeUpdate;
- (id)indexPathAfterUpdate;
- (NSString *)description;
@end

@interface UICollectionViewDropPlaceholder
    : UICollectionViewPlaceholder {
@public
    id _previewParametersProvider;
}
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    previewParametersProvider:(id)provider;
- (id)previewParametersProvider;
- (void)setPreviewParametersProvider:(id)provider;
- (NSString *)description;
@end

// Gate widening 224+225:
// drop proposal and flow
// layout invalidation context.
// Values held as given,
// invalid parts refused; no
// drop or layout invalidation
// performed or faked.
@interface UICollectionViewDropProposal : NSObject {
@public
    NSInteger _operation;
    NSInteger _intent;
    BOOL _precise;
    BOOL _prefersFullSizePreview;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithOperation:(NSInteger)operation;
- (id)initWithDropOperation:(NSInteger)operation;
- (id)initWithOperation:(NSInteger)operation
    intent:(NSInteger)intent;
- (id)initWithDropOperation:(NSInteger)operation
    intent:(NSInteger)intent;
- (NSInteger)operation;
- (NSInteger)intent;
- (BOOL)isPrecise;
- (BOOL)precise;
- (void)setPrecise:(BOOL)precise;
- (BOOL)prefersFullSizePreview;
- (void)setPrefersFullSizePreview:(BOOL)prefers;
- (NSString *)description;
@end

@interface UICollectionViewFlowLayoutInvalidationContext
    : NSObject {
@public
    BOOL _invalidateFlowLayoutAttributes;
    BOOL _invalidateFlowLayoutDelegateMetrics;
    BOOL _invalidateEverything;
    BOOL _invalidateDataSourceCounts;
    CGPoint _contentOffsetAdjustment;
    CGSize _contentSizeAdjustment;
    id _invalidatedItemIndexPaths;
    id _invalidatedSupplementaryIndexPaths;
    id _invalidatedDecorationIndexPaths;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)invalidateFlowLayoutAttributes;
- (void)setInvalidateFlowLayoutAttributes:(BOOL)value;
- (BOOL)invalidateFlowLayoutDelegateMetrics;
- (void)setInvalidateFlowLayoutDelegateMetrics:(BOOL)value;
- (BOOL)invalidateEverything;
- (void)setInvalidateEverything:(BOOL)value;
- (BOOL)invalidateDataSourceCounts;
- (void)setInvalidateDataSourceCounts:(BOOL)value;
- (CGPoint)contentOffsetAdjustment;
- (void)setContentOffsetAdjustment:(CGPoint)value;
- (CGSize)contentSizeAdjustment;
- (void)setContentSizeAdjustment:(CGSize)value;
- (void)invalidateItemsAtIndexPaths:(id)indexPaths;
- (void)invalidateSupplementaryElementsOfKind:(NSString *)kind
    atIndexPaths:(id)indexPaths;
- (void)invalidateDecorationElementsOfKind:(NSString *)kind
    atIndexPaths:(id)indexPaths;
- (id)invalidatedItemIndexPaths;
- (id)invalidatedSupplementaryIndexPaths;
- (id)invalidatedDecorationIndexPaths;
- (NSString *)description;
@end

// Gate widening 226+227:
// focus update context and
// list cell. Values held as
// given, invalid parts refused;
// no focus update or list
// layout performed or faked.
@interface UICollectionViewFocusUpdateContext : NSObject {
@public
    id _previouslyFocusedIndexPath;
    id _nextFocusedIndexPath;
    id _previouslyFocusedView;
    id _nextFocusedView;
    NSInteger _focusHeading;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)previouslyFocusedIndexPath;
- (void)setPreviouslyFocusedIndexPath:(id)indexPath;
- (id)nextFocusedIndexPath;
- (void)setNextFocusedIndexPath:(id)indexPath;
- (id)previouslyFocusedView;
- (void)setPreviouslyFocusedView:(id)view;
- (id)nextFocusedView;
- (void)setNextFocusedView:(id)view;
- (NSInteger)focusHeading;
- (void)setFocusHeading:(NSInteger)heading;
- (NSString *)description;
@end

@interface UICollectionViewListCell
    : UICollectionViewCell {
@public
    id _accessories;
    id _defaultContentConfiguration;
    id _separatorLayoutGuide;
    NSInteger _indentationLevel;
    CGFloat _indentationWidth;
    BOOL _indentsAccessories;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithFrame:(CGRect)frame;
- (id)accessories;
- (void)setAccessories:(id)accessories;
- (id)defaultContentConfiguration;
- (void)setDefaultContentConfiguration:(id)configuration;
- (id)separatorLayoutGuide;
- (void)setSeparatorLayoutGuide:(id)guide;
- (NSInteger)indentationLevel;
- (void)setIndentationLevel:(NSInteger)level;
- (CGFloat)indentationWidth;
- (void)setIndentationWidth:(CGFloat)width;
- (BOOL)indentsAccessories;
- (void)setIndentsAccessories:(BOOL)indents;
- (NSString *)description;
@end

// Gate widening 228+229:
// transition layout and
// collision behavior. Values
// held as given, invalid parts
// refused; no layout transition
// or collision physics performed
// or faked.
@interface UICollectionViewTransitionLayout
    : UICollectionViewLayout {
@public
    id _currentLayout;
    id _nextLayout;
    CGFloat _transitionProgress;
    id _animatedValues;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithCurrentLayout:(id)currentLayout
                 nextLayout:(id)nextLayout;
- (id)currentLayout;
- (id)nextLayout;
- (CGFloat)transitionProgress;
- (void)setTransitionProgress:(CGFloat)progress;
- (void)updateValue:(CGFloat)value
    forAnimatedKey:(id)key;
- (CGFloat)valueForAnimatedKey:(id)key;
- (NSString *)description;
@end

@interface UICollisionBehavior : NSObject {
@public
    id _items;
    id _boundaryIdentifiers;
    id _boundaryPaths;
    NSInteger _collisionMode;
    id _collisionDelegate;
    BOOL _translatesReferenceBoundsIntoBoundary;
    CGFloat _referenceBoundsInsetTop;
    CGFloat _referenceBoundsInsetLeft;
    CGFloat _referenceBoundsInsetBottom;
    CGFloat _referenceBoundsInsetRight;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItems:(id)items;
- (id)items;
- (void)addItem:(id)item;
- (void)removeItem:(id)item;
- (NSInteger)collisionMode;
- (void)setCollisionMode:(NSInteger)mode;
- (id)collisionDelegate;
- (void)setCollisionDelegate:(id)delegate;
- (BOOL)translatesReferenceBoundsIntoBoundary;
- (void)setTranslatesReferenceBoundsIntoBoundary:
    (BOOL)translates;
- (void)setTranslatesReferenceBoundsIntoBoundaryWithInsets:
    (UIEdgeInsets)insets;
- (void)setTranslatesReferenceBoundsIntoBoundaryWith:
    (UIEdgeInsets)insets;
- (void)addBoundaryWithIdentifier:(id)identifier
                          forPath:(id)path;
- (void)addBoundaryWithIdentifier:(id)identifier
                        fromPoint:(CGPoint)fromPoint
                          toPoint:(CGPoint)toPoint;
- (void)addBoundaryWithIdentifier:(id)identifier
                             from:(CGPoint)fromPoint
                               to:(CGPoint)toPoint;
- (id)boundaryIdentifiers;
- (id)boundaryWithIdentifier:(id)identifier;
- (void)removeBoundaryWithIdentifier:(id)identifier;
- (void)removeAllBoundaries;
- (NSString *)description;
@end

// Gate widening 230+231: color
// effect and color picker.
// Values held as given, invalid
// parts refused; no color effect
// or picking UI performed or
// faked, delegate never called.
@interface UIColorEffect : UIVisualEffect {
@public
    id _color;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithColor:(id)color;
+ (id)effectWithColor:(id)color;
- (NSString *)description;
@end

@interface UIColorPickerViewController
    : UIViewController {
@public
    id _delegate;
    id _selectedColor;
    BOOL _supportsAlpha;
    BOOL _supportsEyedropper;
    CGFloat _maximumLinearExposure;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithNibName:(NSString *)nibName
               bundle:(NSBundle *)bundle;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)selectedColor;
- (void)setSelectedColor:(id)color;
- (BOOL)supportsAlpha;
- (void)setSupportsAlpha:(BOOL)supports;
- (BOOL)supportsEyedropper;
- (void)setSupportsEyedropper:(BOOL)supports;
- (CGFloat)maximumLinearExposure;
- (void)setMaximumLinearExposure:(CGFloat)exposure;
- (NSString *)description;
@end


// Gate widening 232+233: gravity
// and push behaviors. Values held
// as given, invalid parts refused;
// no dynamics physics performed
// or faked.
@interface UIGravityBehavior : NSObject {
@public
    id _items;
    CGVector _gravityDirection;
    CGFloat _angle;
    CGFloat _magnitude;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItems:(id)items;
- (id)items;
- (void)addItem:(id)item;
- (void)removeItem:(id)item;
- (CGVector)gravityDirection;
- (void)setGravityDirection:(CGVector)direction;
- (CGFloat)angle;
- (void)setAngle:(CGFloat)angle;
- (CGFloat)magnitude;
- (void)setMagnitude:(CGFloat)magnitude;
- (NSString *)description;
@end

@interface UIPushBehavior : NSObject {
@public
    id _items;
    NSInteger _mode;
    CGVector _pushDirection;
    CGFloat _angle;
    CGFloat _magnitude;
    BOOL _active;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItems:(id)items mode:(NSInteger)mode;
- (id)items;
- (void)addItem:(id)item;
- (void)removeItem:(id)item;
- (NSInteger)mode;
- (CGVector)pushDirection;
- (void)setPushDirection:(CGVector)direction;
- (CGFloat)angle;
- (void)setAngle:(CGFloat)angle;
- (CGFloat)magnitude;
- (void)setMagnitude:(CGFloat)magnitude;
- (BOOL)isActive;
- (BOOL)active;
- (void)setActive:(BOOL)active;
- (NSString *)description;
@end

// Gate widening 234+235: color
// well and command alternate.
// Values held as given, invalid
// parts refused; no picking UI
// or command performed or faked.
@interface UIColorWell : UIControl {
@public
    id _title;
    id _selectedColor;
    BOOL _supportsAlpha;
    BOOL _supportsEyedropper;
    CGFloat _maximumLinearExposure;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithFrame:(CGRect)frame;
- (id)title;
- (void)setTitle:(id)title;
- (id)selectedColor;
- (void)setSelectedColor:(id)color;
- (BOOL)supportsAlpha;
- (void)setSupportsAlpha:(BOOL)supports;
- (BOOL)supportsEyedropper;
- (CGFloat)maximumLinearExposure;
- (NSString *)description;
@end

@interface UICommandAlternate : NSObject {
@public
    id _title;
    SEL _action;
    NSUInteger _modifierFlags;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTitle:(id)title
             action:(SEL)action
      modifierFlags:(NSUInteger)modifierFlags;
+ (id)alternateWithTitle:(id)title
                  action:(SEL)action
           modifierFlags:(NSUInteger)modifierFlags;
- (id)title;
- (SEL)action;
- (NSUInteger)modifierFlags;
- (NSString *)description;
@end

// Gate widening 236+237: content
// unavailable button properties
// and configuration. Values held
// as given, invalid parts refused;
// no unavailable view or button
// shown or performed or faked.
@interface UIContentUnavailableButtonProperties : NSObject {
@public
    BOOL _enabled;
    id _menu;
    id _primaryAction;
    id _role;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isEnabled;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)enabled;
- (id)menu;
- (void)setMenu:(id)menu;
- (id)primaryAction;
- (void)setPrimaryAction:(id)action;
- (id)role;
- (void)setRole:(id)role;
- (NSString *)description;
@end

@interface UIContentUnavailableConfiguration : NSObject {
@public
    id _kind;
    id _image;
    id _imageProperties;
    id _text;
    id _attributedText;
    id _textProperties;
    id _secondaryText;
    id _secondaryAttributedText;
    id _secondaryTextProperties;
    id _button;
    id _buttonProperties;
    id _secondaryButton;
    id _secondaryButtonProperties;
    id _background;
    NSInteger _alignment;
    NSUInteger _axes;
    NSDirectionalEdgeInsets _margins;
    CGFloat _imageToTextPadding;
    CGFloat _textToSecondaryTextPadding;
    CGFloat _textToButtonPadding;
    CGFloat _buttonToSecondaryButtonPadding;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)emptyConfiguration;
+ (id)loadingConfiguration;
+ (id)searchConfiguration;
- (id)image;
- (void)setImage:(id)image;
- (id)imageProperties;
- (void)setImageProperties:(id)properties;
- (id)text;
- (void)setText:(id)text;
- (id)attributedText;
- (void)setAttributedText:(id)text;
- (id)textProperties;
- (void)setTextProperties:(id)properties;
- (id)secondaryText;
- (void)setSecondaryText:(id)text;
- (id)secondaryAttributedText;
- (void)setSecondaryAttributedText:(id)text;
- (id)secondaryTextProperties;
- (void)setSecondaryTextProperties:(id)properties;
- (id)button;
- (void)setButton:(id)button;
- (id)buttonProperties;
- (void)setButtonProperties:(id)properties;
- (id)secondaryButton;
- (void)setSecondaryButton:(id)button;
- (id)secondaryButtonProperties;
- (void)setSecondaryButtonProperties:(id)properties;
- (id)background;
- (void)setBackground:(id)background;
- (NSInteger)alignment;
- (void)setAlignment:(NSInteger)alignment;
- (NSUInteger)axesPreservingSuperviewLayoutMargins;
- (void)setAxesPreservingSuperviewLayoutMargins:(NSUInteger)axes;
- (NSDirectionalEdgeInsets)directionalLayoutMargins;
- (void)setDirectionalLayoutMargins:(NSDirectionalEdgeInsets)margins;
- (CGFloat)imageToTextPadding;
- (void)setImageToTextPadding:(CGFloat)padding;
- (CGFloat)textToSecondaryTextPadding;
- (void)setTextToSecondaryTextPadding:(CGFloat)padding;
- (CGFloat)textToButtonPadding;
- (void)setTextToButtonPadding:(CGFloat)padding;
- (CGFloat)buttonToSecondaryButtonPadding;
- (void)setButtonToSecondaryButtonPadding:(CGFloat)padding;
- (NSString *)description;
@end

// Gate widening 238+239: content
// unavailable configuration state
// and image properties. Values
// held as given, invalid parts
// refused; no unavailable view,
// search, or image shown or faked.
@interface UIContentUnavailableConfigurationState : NSObject {
@public
    id _traitCollection;
    id _searchText;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTraitCollection:(id)collection;
- (id)traitCollection;
- (void)setTraitCollection:(id)collection;
- (id)searchText;
- (void)setSearchText:(id)text;
- (NSString *)description;
@end

@interface UIContentUnavailableImageProperties : NSObject {
@public
    id _tintColor;
    id _preferredSymbolConfiguration;
    CGSize _maximumSize;
    CGFloat _cornerRadius;
    BOOL _accessibilityIgnoresInvertColors;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)tintColor;
- (void)setTintColor:(id)color;
- (id)preferredSymbolConfiguration;
- (void)setPreferredSymbolConfiguration:(id)config;
- (CGSize)maximumSize;
- (void)setMaximumSize:(CGSize)size;
- (CGFloat)cornerRadius;
- (void)setCornerRadius:(CGFloat)radius;
- (BOOL)accessibilityIgnoresInvertColors;
- (void)setAccessibilityIgnoresInvertColors:(BOOL)flag;
- (NSString *)description;
@end

// Gate widening 240+241: content
// unavailable text properties and
// context menu interaction. Values
// held as given, invalid parts
// refused; no text layout or
// context menu shown or faked.
@interface UIContentUnavailableTextProperties : NSObject {
@public
    id _font;
    id _color;
    NSInteger _lineBreakMode;
    NSInteger _numberOfLines;
    BOOL _adjustsFontSizeToFitWidth;
    CGFloat _minimumScaleFactor;
    BOOL _allowsDefaultTighteningForTruncation;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)font;
- (void)setFont:(id)font;
- (id)color;
- (void)setColor:(id)color;
- (NSInteger)lineBreakMode;
- (void)setLineBreakMode:(NSInteger)mode;
- (NSInteger)numberOfLines;
- (void)setNumberOfLines:(NSInteger)lines;
- (BOOL)adjustsFontSizeToFitWidth;
- (void)setAdjustsFontSizeToFitWidth:(BOOL)flag;
- (CGFloat)minimumScaleFactor;
- (void)setMinimumScaleFactor:(CGFloat)factor;
- (BOOL)allowsDefaultTighteningForTruncation;
- (void)setAllowsDefaultTighteningForTruncation:(BOOL)flag;
- (NSString *)description;
@end

@interface UIContextMenuInteraction : NSObject {
@public
    id _delegate;
    NSInteger _menuAppearance;
    NSUInteger _dismissCount;
    id _updateBlock;
    NSUInteger _updateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDelegate:(id)delegate;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSInteger)menuAppearance;
- (void)setMenuAppearance:(NSInteger)appearance;
- (NSInteger)appearance;
- (void)setAppearance:(NSInteger)appearance;
- (void)dismissMenu;
- (void)updateVisibleMenuWithBlock:(id)block;
- (void)updateVisibleMenu:(id)block;
- (CGPoint)locationInView:(id)view;
- (CGPoint)locationIn:(id)view;
- (NSString *)description;
@end

@interface UIContextMenuSystem : NSObject {
@public
    NSUInteger _rebuildCount;
}
+ (id)shared;
- (id)init;
- (id)initWithCoder:(id)coder;
- (void)setNeedsRebuild;
- (NSString *)description;
@end

@interface UIContextualAction : NSObject {
@public
    NSInteger _style;
    id _title;
    id _handler;
    id _image;
    id _backgroundColor;
}
+ (id)contextualActionWithStyle:(NSInteger)style
    title:(id)title handler:(id)handler;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithStyle:(NSInteger)style
    title:(id)title handler:(id)handler;
- (NSInteger)style;
- (id)title;
- (void)setTitle:(id)title;
- (id)handler;
- (id)image;
- (void)setImage:(id)image;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)color;
- (NSString *)description;
@end

@interface UIConversationContext : NSObject {
@public
    id _entries;
    id _participantNames;
    id _responseRecipients;
    id _selfIdentifiers;
    id _threadIdentifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)entries;
- (void)setEntries:(id)entries;
- (id)participantNameByIdentifier;
- (void)setParticipantNameByIdentifier:(id)names;
- (id)responsePrimaryRecipientIdentifiers;
- (void)setResponsePrimaryRecipientIdentifiers:(id)ids;
- (id)selfIdentifiers;
- (void)setSelfIdentifiers:(id)ids;
- (id)threadIdentifier;
- (void)setThreadIdentifier:(id)threadId;
- (NSString *)description;
@end

@interface UICornerConfiguration : NSObject {
@public
    NSInteger _kind;
    double _topLeftRadius;
    double _topRightRadius;
    double _bottomLeftRadius;
    double _bottomRightRadius;
    double _maximumRadius;
}
+ (id)capsuleConfiguration;
+ (id)capsuleConfigurationWithMaximumRadius:(double)radius;
+ (id)configurationWithRadius:(double)radius;
+ (id)configurationWithTopLeftRadius:(double)topLeft
    topRightRadius:(double)topRight
    bottomLeftRadius:(double)bottomLeft
    bottomRightRadius:(double)bottomRight;
+ (id)configurationWithUniformBottomRadius:(double)bottom
    topLeftRadius:(double)topLeft
    topRightRadius:(double)topRight;
+ (id)configurationWithUniformLeftRadius:(double)left
    topRightRadius:(double)topRight
    bottomRightRadius:(double)bottomRight;
+ (id)configurationWithUniformLeftRadius:(double)left
    uniformRightRadius:(double)right;
+ (id)configurationWithUniformRadius:(double)radius;
+ (id)configurationWithUniformRightRadius:(double)right
    topLeftRadius:(double)topLeft
    bottomLeftRadius:(double)bottomLeft;
+ (id)configurationWithUniformTopRadius:(double)top
    bottomLeftRadius:(double)bottomLeft
    bottomRightRadius:(double)bottomRight;
+ (id)configurationWithUniformTopRadius:(double)top
    uniformBottomRadius:(double)bottom;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)kind;
- (double)topLeftRadius;
- (double)topRightRadius;
- (double)bottomLeftRadius;
- (double)bottomRightRadius;
- (double)maximumRadius;
- (NSString *)description;
@end

@interface UICornerRadius : NSObject {
@public
    NSInteger _kind;
    double _radius;
    double _minimumRadius;
}
+ (id)fixedRadius:(double)radius;
+ (id)fixed:(double)radius;
+ (id)containerConcentricRadius;
+ (id)containerConcentricRadiusWithMinimum:(double)minimum;
+ (id)containerConcentricMinimum:(double)minimum;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)kind;
- (double)radius;
- (double)minimumRadius;
- (BOOL)isContainerConcentric;
- (NSString *)description;
@end

@interface UIDocumentProperties : NSObject {
@public
    id _url;
    id _metadata;
    BOOL _wantsIconRepresentation;
    id _activityViewControllerProvider;
    id _dragItemsProvider;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithURL:(id)url;
- (id)initWithUrl:(id)url;
- (id)initWithMetadata:(id)metadata;
- (id)url;
- (id)URL;
- (void)setUrl:(id)url;
- (void)setURL:(id)url;
- (id)metadata;
- (void)setMetadata:(id)metadata;
- (BOOL)wantsIconRepresentation;
- (void)setWantsIconRepresentation:(BOOL)wants;
- (id)activityViewControllerProvider;
- (void)setActivityViewControllerProvider:(id)provider;
- (id)dragItemsProvider;
- (void)setDragItemsProvider:(id)provider;
- (NSString *)description;
@end

@interface UIDocumentViewController : UIViewController {
@public
    id _document;
    id _launchOptions;
    id _primaryAction;
    id _secondaryAction;
    id _backgroundAccessoryView;
    id _foregroundAccessoryView;
    id _browserViewController;
    id _documentTargetView;
    id _undoRedoItemGroup;
    id _openHandler;
    id _lastIntent;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDocument:(id)document;
- (id)document;
- (void)setDocument:(id)document;
- (id)launchOptions;
- (void)setLaunchOptions:(id)options;
- (id)primaryAction;
- (void)setPrimaryAction:(id)action;
- (id)secondaryAction;
- (void)setSecondaryAction:(id)action;
- (id)backgroundAccessoryView;
- (void)setBackgroundAccessoryView:(id)view;
- (id)foregroundAccessoryView;
- (void)setForegroundAccessoryView:(id)view;
- (id)browserViewController;
- (void)setBrowserViewController:(id)controller;
- (id)documentTargetView;
- (void)setDocumentTargetView:(id)view;
- (id)undoRedoItemGroup;
- (void)setUndoRedoItemGroup:(id)group;
- (id)createDocumentActionWithIntent:(id)intent;
- (void)openDocumentCompletionHandler:(id)handler;
- (void)documentDidOpen;
- (void)navigationItemDidUpdate;
- (NSString *)description;
@end

@interface UIDragPreview : NSObject {
@public
    id _view;
    id _parameters;
    id _url;
    id _title;
}
+ (id)previewForURL:(id)url;
+ (id)previewForUrl:(id)url;
+ (id)previewForURL:(id)url title:(id)title;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithView:(id)view;
- (id)initWithView:(id)view parameters:(id)parameters;
- (id)initWithForURL:(id)url;
- (id)initWithFor:(id)url;
- (id)initWithForURL:(id)url title:(id)title;
- (id)initWithFor:(id)url title:(id)title;
- (id)view;
- (id)parameters;
- (id)url;
- (id)URL;
- (id)title;
- (NSString *)description;
@end

@interface UIDragPreviewParameters : NSObject {
@public
    id _backgroundColor;
    id _visiblePath;
    id _shadowPath;
    id _textLineRects;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTextLineRects:(id)rects;
- (id)textLineRects;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)color;
- (id)visiblePath;
- (void)setVisiblePath:(id)path;
- (id)shadowPath;
- (void)setShadowPath:(id)path;
- (NSString *)description;
@end

@interface UIDragPreviewTarget : NSObject {
@public
    id _container;
    double _centerX;
    double _centerY;
    double _transformA;
    double _transformB;
    double _transformC;
    double _transformD;
    double _transformTx;
    double _transformTy;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContainer:(id)container center:(CGPoint)center;
- (id)initWithContainer:(id)container center:(CGPoint)center
    transform:(CGAffineTransform)transform;
- (id)container;
- (CGPoint)center;
- (CGAffineTransform)transform;
- (NSString *)description;
@end

@interface UIDynamicAnimator : NSObject {
@public
    id _referenceView;
    id _collectionLayout;
    id _delegate;
    id _behaviors;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithReferenceView:(id)view;
- (id)initWithCollectionViewLayout:(id)layout;
- (id)referenceView;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)behaviors;
- (void)addBehavior:(id)behavior;
- (void)removeBehavior:(id)behavior;
- (void)removeAllBehaviors;
- (BOOL)isRunning;
- (BOOL)running;
- (double)elapsedTime;
- (void)updateItemUsingCurrentState:(id)item;
- (id)itemsInRect:(CGRect)rect;
- (id)itemsIn:(CGRect)rect;
- (id)layoutAttributesForCellAtIndexPath:(id)indexPath;
- (id)layoutAttributesForCellAt:(id)indexPath;
- (id)layoutAttributesForSupplementaryViewOfKind:(id)kind
    atIndexPath:(id)indexPath;
- (id)layoutAttributesForSupplementaryViewOfKind:(id)kind
    at:(id)indexPath;
- (id)layoutAttributesForDecorationViewOfKind:(id)kind
    atIndexPath:(id)indexPath;
- (id)layoutAttributesForDecorationViewOfKind:(id)kind
    at:(id)indexPath;
- (NSString *)description;
@end

@interface UIDynamicItemBehavior : NSObject {
@public
    id _items;
    id _childBehaviors;
    id _dynamicAnimator;
    id _action;
    BOOL _allowsRotation;
    BOOL _anchored;
    double _density;
    double _elasticity;
    double _friction;
    double _resistance;
    double _angularResistance;
    double _charge;
    id _velocityItems;
    id _linearX;
    id _linearY;
    id _angularItems;
    id _angularValues;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItems:(id)items;
- (id)items;
- (void)addItem:(id)item;
- (void)removeItem:(id)item;
- (id)childBehaviors;
- (void)addChildBehavior:(id)behavior;
- (void)removeChildBehavior:(id)behavior;
- (id)dynamicAnimator;
- (void)willMoveToAnimator:(id)animator;
- (void)willMoveTo:(id)animator;
- (id)action;
- (void)setAction:(id)action;
- (BOOL)allowsRotation;
- (void)setAllowsRotation:(BOOL)allows;
- (BOOL)anchored;
- (BOOL)isAnchored;
- (void)setAnchored:(BOOL)anchored;
- (double)density;
- (void)setDensity:(double)value;
- (double)elasticity;
- (void)setElasticity:(double)value;
- (double)friction;
- (void)setFriction:(double)value;
- (double)resistance;
- (void)setResistance:(double)value;
- (double)angularResistance;
- (void)setAngularResistance:(double)value;
- (double)charge;
- (void)setCharge:(double)value;
- (void)addLinearVelocity:(CGVector)velocity forItem:(id)item;
- (void)addLinearVelocity:(CGVector)velocity for:(id)item;
- (CGVector)linearVelocityForItem:(id)item;
- (CGVector)linearVelocityFor:(id)item;
- (void)addAngularVelocity:(double)velocity forItem:(id)item;
- (void)addAngularVelocity:(double)velocity for:(id)item;
- (double)angularVelocityForItem:(id)item;
- (double)angularVelocityFor:(id)item;
- (NSString *)description;
@end

@interface UIDynamicItemGroup : NSObject {
@public
    id _items;
    double _boundsX;
    double _boundsY;
    double _boundsWidth;
    double _boundsHeight;
    double _centerX;
    double _centerY;
    double _transformA;
    double _transformB;
    double _transformC;
    double _transformD;
    double _transformTx;
    double _transformTy;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItems:(id)items;
- (id)items;
- (CGRect)bounds;
- (void)setBounds:(CGRect)bounds;
- (CGPoint)center;
- (void)setCenter:(CGPoint)center;
- (CGAffineTransform)transform;
- (void)setTransform:(CGAffineTransform)transform;
- (NSInteger)collisionBoundsType;
- (id)collisionBoundingPath;
- (NSString *)description;
@end

@interface UIEditMenuConfiguration : NSObject {
@public
    id _identifier;
    double _sourcePointX;
    double _sourcePointY;
    NSInteger _preferredArrowDirection;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIdentifier:(id)identifier
    sourcePoint:(CGPoint)sourcePoint;
+ (id)configurationWithIdentifier:(id)identifier
    sourcePoint:(CGPoint)sourcePoint;
- (id)identifier;
- (CGPoint)sourcePoint;
- (NSInteger)preferredArrowDirection;
- (void)setPreferredArrowDirection:(NSInteger)direction;
- (NSString *)description;
@end

@interface UIEventAttribution : NSObject {
@public
    id _sourceIdentifier;
    id _destinationURL;
    id _sourceDescription;
    id _purchaser;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSourceIdentifier:(id)sourceIdentifier
    destinationURL:(id)destinationURL
    sourceDescription:(id)sourceDescription
    purchaser:(id)purchaser;
- (id)sourceIdentifier;
- (id)destinationURL;
- (id)sourceDescription;
- (id)purchaser;
- (id)reportEndpoint;
- (NSString *)description;
@end

@interface UIFieldBehavior : NSObject {
@public
    NSInteger _kind;
    id _items;
    double _positionX;
    double _positionY;
    id _region;
    double _strength;
    double _falloff;
    double _minimumRadius;
    double _directionX;
    double _directionY;
    double _smoothness;
    double _animationSpeed;
    id _evaluationBlock;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)dragField;
- (id)electricField;
- (id)magneticField;
- (id)springField;
- (id)vortexField;
- (id)noiseFieldSmoothness:(double)smoothness
    animationSpeed:(double)speed;
- (id)turbulenceFieldSmoothness:(double)smoothness
    animationSpeed:(double)speed;
- (id)radialGravityFieldPosition:(CGPoint)position;
- (id)linearGravityFieldDirection:(CGVector)direction;
- (id)velocityFieldDirection:(CGVector)direction;
- (id)fieldEvaluationBlock:(id)block;
+ (id)dragField;
+ (id)electricField;
+ (id)magneticField;
+ (id)springField;
+ (id)vortexField;
+ (id)noiseFieldWithSmoothness:(double)smoothness
    animationSpeed:(double)speed;
+ (id)turbulenceFieldWithSmoothness:(double)smoothness
    animationSpeed:(double)speed;
+ (id)radialGravityFieldWithPosition:(CGPoint)position;
+ (id)linearGravityFieldWithVector:(CGVector)direction;
+ (id)velocityFieldWithVector:(CGVector)direction;
+ (id)fieldWithEvaluationBlock:(id)block;
- (id)items;
- (void)addItem:(id)item;
- (void)removeItem:(id)item;
- (CGPoint)position;
- (void)setPosition:(CGPoint)position;
- (CGVector)direction;
- (void)setDirection:(CGVector)direction;
- (id)region;
- (void)setRegion:(id)region;
- (double)strength;
- (void)setStrength:(double)value;
- (double)falloff;
- (void)setFalloff:(double)value;
- (double)minimumRadius;
- (void)setMinimumRadius:(double)value;
- (double)smoothness;
- (void)setSmoothness:(double)value;
- (double)animationSpeed;
- (void)setAnimationSpeed:(double)value;
- (id)fieldEvaluationBlock;
- (void)setFieldEvaluationBlock:(id)block;
- (NSString *)description;
@end

@interface UIFocusEffect : NSObject {
@public
    NSInteger _kind;
    id _path;
    double _rectX;
    double _rectY;
    double _rectWidth;
    double _rectHeight;
    double _cornerRadius;
    NSInteger _curve;
    id _containerView;
    id _referenceView;
    NSInteger _position;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)effect;
+ (id)effect;
- (NSString *)description;
@end

@interface UIFocusHaloEffect : UIFocusEffect
- (id)initWithPath:(id)path;
- (id)initWithRect:(CGRect)rect;
- (id)initWithRoundedRect:(CGRect)rect
    cornerRadius:(double)cornerRadius
    curve:(NSInteger)curve;
- (id)initWithRawValue:(NSInteger)rawValue;
+ (id)effectWithPath:(id)path;
+ (id)effectWithRect:(CGRect)rect;
+ (id)effectWithRoundedRect:(CGRect)rect
    cornerRadius:(double)cornerRadius
    curve:(NSInteger)curve;
- (id)path;
- (CGRect)rect;
- (double)cornerRadius;
- (NSInteger)curve;
- (id)containerView;
- (void)setContainerView:(id)view;
- (id)referenceView;
- (void)setReferenceView:(id)view;
- (NSInteger)position;
- (void)setPosition:(NSInteger)position;
- (NSInteger)automatic;
- (NSInteger)outside;
- (NSInteger)inside;
@end

#ifndef GUEST_CATRANSFORM3D_DEFINED
#define GUEST_CATRANSFORM3D_DEFINED
typedef struct CATransform3D {
    CGFloat m11, m12, m13, m14;
    CGFloat m21, m22, m23, m24;
    CGFloat m31, m32, m33, m34;
    CGFloat m41, m42, m43, m44;
} CATransform3D;
#define CATransform3DIdentity \
    (CATransform3D){1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1}
@interface UIPointerShape : NSObject {
@public
    NSInteger _shapeKind;
    double _rectX;
    double _rectY;
    double _rectWidth;
    double _rectHeight;
    double _cornerRadius;
    id _path;
    double _beamLength;
    NSInteger _axis;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)shapeWithRoundedRect:(CGRect)rect;
+ (id)shapeWithRoundedRect:(CGRect)rect cornerRadius:(double)cornerRadius;
+ (id)shapeWithPath:(id)path;
+ (id)beamWithPreferredLength:(double)length axis:(NSInteger)axis;
- (NSInteger)shapeKind;
- (double)rectX;
- (double)rectY;
- (double)rectWidth;
- (double)rectHeight;
- (double)cornerRadius;
- (id)path;
- (double)beamLength;
- (NSInteger)axis;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPointerStyle : NSObject {
@public
    id _effect;
    id _shape;
    NSInteger _constrainedAxes;
    BOOL _hidden;
    BOOL _system;
    id _accessories;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithEffect:(id)effect shape:(id)shape;
- (id)initWithShape:(id)shape constrainedAxes:(NSInteger)axes;
+ (id)systemPointerStyle;
+ (id)hiddenPointerStyle;
+ (id)styleWithEffect:(id)effect shape:(id)shape;
+ (id)styleWithShape:(id)shape constrainedAxes:(NSInteger)axes;
- (id)effect;
- (id)shape;
- (NSInteger)constrainedAxes;
- (BOOL)hidden;
- (BOOL)isHidden;
- (BOOL)system;
- (BOOL)isSystem;
- (id)accessories;
- (void)setAccessories:(id)accessories;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPopoverBackgroundView : UIView {
@public
    NSInteger _arrowDirection;
    double _arrowOffset;
    BOOL _wantsDefaultContentAppearance;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithFrame:(CGRect)frame;
- (NSInteger)arrowDirection;
- (void)setArrowDirection:(NSInteger)direction;
- (double)arrowOffset;
- (void)setArrowOffset:(double)offset;
- (BOOL)wantsDefaultContentAppearance;
- (void)setWantsDefaultContentAppearance:(BOOL)wants;
+ (double)arrowBase;
+ (double)arrowHeight;
+ (UIEdgeInsets)contentViewInsets;
- (double)arrowBase;
- (double)arrowHeight;
- (UIEdgeInsets)contentViewInsets;
- (NSString *)description;
@end

@interface UIPopoverController : NSObject {
@public
    id _contentViewController;
    id _contentView;
    id _delegate;
    id _backgroundColor;
    id _backgroundViewClass;
    id _passthroughViews;
    CGSize _popoverContentSize;
    UIEdgeInsets _popoverLayoutMargins;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContentViewController:(id)controller;
- (id)contentViewController;
- (void)setContentViewController:(id)controller;
- (void)setContentViewController:(id)controller animated:(BOOL)animated;
- (id)contentView;
- (void)setContentView:(id)view animated:(BOOL)animated;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)color;
- (id)popoverBackgroundViewClass;
- (id)backgroundViewClass;
- (void)setPopoverBackgroundViewClass:(id)cls;
- (id)passthroughViews;
- (void)setPassthroughViews:(id)views;
- (CGSize)popoverContentSize;
- (CGSize)contentSize;
- (void)setPopoverContentSize:(CGSize)size;
- (void)setPopoverContentSize:(CGSize)size animated:(BOOL)animated;
- (void)setContentSize:(CGSize)size animated:(BOOL)animated;
- (UIEdgeInsets)popoverLayoutMargins;
- (UIEdgeInsets)layoutMargins;
- (void)setPopoverLayoutMargins:(UIEdgeInsets)margins;
- (NSInteger)popoverArrowDirection;
- (NSInteger)arrowDirection;
- (BOOL)isPopoverVisible;
- (BOOL)popoverVisible;
- (void)presentPopoverFromRect:(CGRect)rect inView:(id)view
    permittedArrowDirections:(NSInteger)directions animated:(BOOL)animated;
- (void)presentPopoverFromBarButtonItem:(id)item
    permittedArrowDirections:(NSInteger)directions animated:(BOOL)animated;
- (void)dismissPopoverAnimated:(BOOL)animated;
- (void)dismissAnimated:(BOOL)animated;
- (NSString *)description;
@end

@interface UIPressesEvent : NSObject {
@public
    id _presses;
    double _timestamp;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)type;
- (NSInteger)subtype;
- (double)timestamp;
- (id)allPresses;
- (id)pressesForGestureRecognizer:(id)recognizer;
- (id)pressesFor:(id)recognizer;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPreviewAction : NSObject {
@public
    id _title;
    NSInteger _style;
    id _handler;
}
+ (id)actionWithTitle:(id)title style:(NSInteger)style handler:(id)handler;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTitle:(id)title style:(NSInteger)style handler:(id)handler;
- (id)title;
- (NSInteger)style;
- (id)handler;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPreviewActionGroup : NSObject {
@public
    id _title;
    NSInteger _style;
    id _actions;
}
+ (id)actionGroupWithTitle:(id)title style:(NSInteger)style actions:(id)actions;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTitle:(id)title style:(NSInteger)style actions:(id)actions;
- (id)title;
- (NSInteger)style;
- (id)actions;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPreviewInteraction : NSObject {
@public
    id _view;
    id _delegate;
    BOOL _cancelled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithView:(id)view;
- (id)view;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)cancelInteraction;
- (void)cancel;
- (CGPoint)locationInCoordinateSpace:(id)space;
- (CGPoint)locationIn:(id)space;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPrintPageRenderer : NSObject {
@public
    double _headerHeight;
    double _footerHeight;
    id _formatters;
    id _formatterStartPages;
    NSRange _preparedRange;
    NSInteger _drawnPages;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)headerHeight;
- (void)setHeaderHeight:(double)height;
- (double)footerHeight;
- (void)setFooterHeight:(double)height;
- (CGRect)paperRect;
- (CGRect)printableRect;
- (NSInteger)numberOfPages;
- (id)printFormatters;
- (void)setPrintFormatters:(id)formatters;
- (void)addPrintFormatter:(id)formatter startingAtPageAtIndex:(NSInteger)index;
- (void)addPrintFormatter:(id)formatter startingAtPageAt:(NSInteger)index;
- (id)printFormattersForPageAtIndex:(NSInteger)index;
- (id)printFormattersForPageAt:(NSInteger)index;
- (void)prepareForDrawingPages:(NSRange)range;
- (void)drawPageAtIndex:(NSInteger)index inRect:(CGRect)rect;
- (void)drawPageAt:(NSInteger)index in:(CGRect)rect;
- (void)drawContentForPageAtIndex:(NSInteger)index inRect:(CGRect)rect;
- (void)drawContentForPageAt:(NSInteger)index in:(CGRect)rect;
- (void)drawHeaderForPageAtIndex:(NSInteger)index inRect:(CGRect)rect;
- (void)drawHeaderForPageAt:(NSInteger)index in:(CGRect)rect;
- (void)drawFooterForPageAtIndex:(NSInteger)index inRect:(CGRect)rect;
- (void)drawFooterForPageAt:(NSInteger)index in:(CGRect)rect;
- (void)drawPrintFormatter:(id)formatter forPageAtIndex:(NSInteger)index;
- (void)drawPrintFormatter:(id)formatter forPageAt:(NSInteger)index;
- (NSInteger)currentRenderingQualityForRequestedRenderingQuality:(NSInteger)quality;
- (NSInteger)currentRenderingQualityForRequested:(NSInteger)quality;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPrintPaper : NSObject {
@public
    CGSize _paperSize;
    CGRect _printableRect;
}
+ (id)bestPaperForPageSize:(CGSize)pageSize withPapersFromArray:(id)papers;
+ (id)bestPaperForPageSize:(CGSize)pageSize withPapersFrom:(id)papers;
- (id)init;
- (id)initWithCoder:(id)coder;
- (CGSize)paperSize;
- (CGRect)printableRect;
- (CGRect)printRect;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPrintServiceExtension : NSObject {
@public
    NSInteger _queries;
    id _lastPrintInfo;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)printerDestinationsForPrintInfo:(id)printInfo;
- (id)printerDestinationsFor:(id)printInfo;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPrinter : NSObject {
@public
    id _url;
    NSInteger _contacts;
    id _lastContactHandler;
}
+ (id)printerWithURL:(id)url;
+ (id)printerWithUrl:(id)url;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithURL:(id)url;
- (id)initWithUrl:(id)url;
- (id)url;
- (id)URL;
- (NSString *)displayName;
- (NSString *)displayLocation;
- (NSString *)makeAndModel;
- (BOOL)supportsColor;
- (BOOL)supportsDuplex;
- (NSUInteger)supportedJobTypes;
- (void)contactPrinter:(id)handler;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end


@interface UIPrinterDestination : NSObject {
@public
    id _url;
    NSString *_displayName;
    id _txtRecord;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithURL:(id)url;
- (id)initWithUrl:(id)url;
- (id)url;
- (id)URL;
- (void)setURL:(id)url;
- (void)setUrl:(id)url;
- (NSString *)displayName;
- (void)setDisplayName:(NSString *)name;
- (id)txtRecord;
- (void)setTxtRecord:(id)record;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPrinterPickerController : NSObject {
@public
    id _selectedPrinter;
    id _delegate;
    NSInteger _presentations;
    NSInteger _dismissals;
    id _lastPresenter;
    id _lastCompletionHandler;
    BOOL _lastAnimated;
}
+ (id)printerPickerControllerWithInitiallySelectedPrinter:(id)printer;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithInitiallySelectedPrinter:(id)printer;
- (id)selectedPrinter;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)presentAnimated:(BOOL)animated
    completionHandler:(id)handler;
- (void)presentFrom:(id)presenter animated:(BOOL)animated
    completionHandler:(id)handler;
- (void)presentFrom:(id)presenter in:(id)container
    animated:(BOOL)animated completionHandler:(id)handler;
- (void)presentFromBarButtonItem:(id)item animated:(BOOL)animated
    completionHandler:(id)handler;
- (void)presentFromRect:(CGRect)rect inView:(id)view
    animated:(BOOL)animated completionHandler:(id)handler;
- (void)dismissAnimated:(BOOL)animated;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIRegion : NSObject {
@public
    NSInteger _kind;
    double _radius;
    double _width;
    double _height;
    id _left;
    id _right;
}
+ (id)infiniteRegion;
+ (id)infinite;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithRadius:(double)radius;
- (id)initWithSize:(CGSize)size;
- (id)inverseRegion;
- (id)inverse;
- (id)regionByUnionWithRegion:(id)other;
- (id)byUnionWith:(id)other;
- (id)regionByIntersectionWithRegion:(id)other;
- (id)byIntersectionWith:(id)other;
- (id)regionByDifferenceFromRegion:(id)other;
- (id)byDifferenceFrom:(id)other;
- (BOOL)containsPoint:(CGPoint)point;
- (BOOL)contains:(CGPoint)point;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIResolvedShape : NSObject {
@public
    id _shape;
    id _path;
    CGRect _boundingRect;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithShape:(id)shape path:(id)path
    boundingRect:(CGRect)rect;
- (id)shape;
- (void)setShape:(id)shape;
- (id)path;
- (void)setPath:(id)path;
- (CGRect)boundingRect;
- (void)setBoundingRect:(CGRect)rect;
- (id)shapeByApplyingInset:(double)inset;
- (id)shapeByApplyingInsets:(NSDirectionalEdgeInsets)insets;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneAccessory : NSObject {
@public
    NSInteger _kind;
    id _sceneConfiguration;
    id _userInfo;
}
+ (id)cameraCaptureSceneConfiguration:(id)configuration;
+ (id)cameraCaptureSceneConfiguration:(id)configuration
    userInfo:(id)userInfo;
+ (id)externalNonInteractiveSceneConfiguration:(id)configuration;
+ (id)externalNonInteractiveSceneConfiguration:(id)configuration
    userInfo:(id)userInfo;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithCameraCaptureSceneConfiguration:(id)configuration;
- (id)initWithCameraCaptureSceneConfiguration:(id)configuration
    userInfo:(id)userInfo;
- (id)initWithExternalNonInteractiveSceneConfiguration:(id)configuration;
- (id)initWithExternalNonInteractiveSceneConfiguration:(id)configuration
    userInfo:(id)userInfo;
- (NSInteger)kind;
- (NSInteger)accessoryKind;
- (BOOL)isCameraCapture;
- (BOOL)isExternalNonInteractive;
- (id)sceneConfiguration;
- (void)setSceneConfiguration:(id)configuration;
- (id)userInfo;
- (void)setUserInfo:(id)userInfo;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneAccessoryRegistration : NSObject {
@public
    BOOL _available;
    BOOL _enabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithAvailable:(BOOL)available enabled:(BOOL)enabled;
- (BOOL)isAvailable;
- (BOOL)available;
- (void)setAvailable:(BOOL)available;
- (BOOL)isEnabled;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)enabled;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneActivationRequestOptions : NSObject {
@public
    id _requestingScene;
    NSInteger _collectionJoinBehavior;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithRequestingScene:(id)scene;
- (id)initWithRequestingScene:(id)scene
    collectionJoinBehavior:(NSInteger)behavior;
- (id)requestingScene;
- (void)setRequestingScene:(id)scene;
- (NSInteger)collectionJoinBehavior;
- (void)setCollectionJoinBehavior:(NSInteger)behavior;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneClosureConfirmation : NSObject {
@public
    NSString *_title;
    NSString *_message;
    id _actions;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTitle:(NSString *)title
    message:(NSString *)message actions:(id)actions;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (NSString *)message;
- (void)setMessage:(NSString *)message;
- (id)actions;
- (void)setActions:(id)actions;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneDestructionCondition : NSObject {
@public
    NSInteger _kind;
}
+ (id)systemDisconnection;
+ (id)userInitiatedDismissal;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
@end

@interface UISceneDestructionRequestOptions : NSObject {
@public
    id _conditions;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithConditions:(id)conditions;
- (id)conditions;
- (void)setConditions:(id)conditions;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneOpenExternalURLOptions : NSObject {
@public
    BOOL _universalLinksOnly;
    id _eventAttribution;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)universalLinksOnly;
- (void)setUniversalLinksOnly:(BOOL)value;
- (id)eventAttribution;
- (void)setEventAttribution:(id)value;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneOpenURLOptions : NSObject {
@public
    NSString *_sourceApplication;
    id _annotation;
    BOOL _openInPlace;
    id _eventAttribution;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)sourceApplication;
- (void)setSourceApplication:(NSString *)value;
- (id)annotation;
- (void)setAnnotation:(id)value;
- (BOOL)openInPlace;
- (void)setOpenInPlace:(BOOL)value;
- (id)eventAttribution;
- (void)setEventAttribution:(id)value;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneSizeRestrictions : NSObject {
@public
    CGSize _minimumSize;
    CGSize _maximumSize;
    BOOL _allowsFullScreen;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (CGSize)minimumSize;
- (void)setMinimumSize:(CGSize)value;
- (CGSize)maximumSize;
- (void)setMaximumSize:(CGSize)value;
- (BOOL)allowsFullScreen;
- (void)setAllowsFullScreen:(BOOL)value;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UISceneWindowingBehaviors : NSObject {
@public
    BOOL _closable;
    BOOL _miniaturizable;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isClosable;
- (BOOL)closable;
- (void)setClosable:(BOOL)value;
- (BOOL)isMiniaturizable;
- (BOOL)miniaturizable;
- (void)setMiniaturizable:(BOOL)value;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIScreenshotService : NSObject {
@public
    id _delegate;
    id _windowScene;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)windowScene;
- (NSString *)description;
@end

@interface UIScribbleInteraction : NSObject {
@public
    id _delegate;
    BOOL _handlingWriting;
    BOOL _pencilInputExpected;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDelegate:(id)delegate;
- (id)delegate;
- (BOOL)isHandlingWriting;
- (BOOL)handlingWriting;
- (BOOL)isPencilInputExpected;
- (BOOL)pencilInputExpected;
- (NSString *)description;
@end

@interface UIScrollEdgeEffect : NSObject {
@public
    NSInteger _style;
    BOOL _isHidden;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)automatic;
- (NSInteger)soft;
- (NSInteger)hard;
- (NSInteger)style;
- (void)setStyle:(NSInteger)value;
- (BOOL)isHidden;
- (BOOL)hidden;
- (void)setHidden:(BOOL)value;
- (void)setIsHidden:(BOOL)value;
- (NSString *)description;
@end

@interface UIScrollEdgeElementContainerInteraction : NSObject {
@public
    id _scrollView;
    NSUInteger _edge;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithScrollView:(id)scrollView edge:(NSUInteger)edge;
- (id)scrollView;
- (NSUInteger)edge;
- (NSString *)description;
@end

@interface UISearchContainerViewController
    : UIViewController {
@public
    id _searchController;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithNibName:(NSString *)nibName
               bundle:(NSBundle *)bundle;
- (id)initWithSearchController:(id)searchController;
- (id)searchController;
- (NSString *)description;
@end

@interface UISearchDisplayController : NSObject {
@public
    id _searchBar;
    id _searchContentsController;
    id _delegate;
    id _searchResultsDataSource;
    id _searchResultsDelegate;
    NSString *_searchResultsTitle;
    BOOL _isActive;
    BOOL _displaysSearchBarInNavigationBar;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSearchBar:(id)searchBar
     contentsController:(id)contentsController;
- (id)searchBar;
- (id)searchContentsController;
- (id)navigationItem;
- (id)searchResultsTableView;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)searchResultsDataSource;
- (void)setSearchResultsDataSource:(id)dataSource;
- (id)searchResultsDelegate;
- (void)setSearchResultsDelegate:(id)delegate;
- (NSString *)searchResultsTitle;
- (void)setSearchResultsTitle:(NSString *)title;
- (BOOL)isActive;
- (BOOL)active;
- (void)setActive:(BOOL)active;
- (void)setActive:(BOOL)active animated:(BOOL)animated;
- (BOOL)displaysSearchBarInNavigationBar;
- (void)setDisplaysSearchBarInNavigationBar:(BOOL)displays;
- (NSString *)description;
@end

@interface UISearchSuggestionItem : NSObject {
@public
    NSString *_localizedSuggestion;
    NSAttributedString *_localizedAttributedSuggestion;
    NSString *_localizedDescription;
    id _iconImage;
    id _representedObject;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithLocalizedSuggestion:(NSString *)suggestion;
- (id)initWithLocalizedSuggestion:(NSString *)suggestion
             localizedDescription:(NSString *)description;
- (id)initWithLocalizedSuggestion:(NSString *)suggestion
             localizedDescription:(NSString *)description
                        iconImage:(id)iconImage;
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion;
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
             localizedDescription:(NSString *)description;
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
             localizedDescription:(NSString *)description
                        iconImage:(id)iconImage;
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion;
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion
                      descriptionString:(NSString *)description;
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion
                      descriptionString:(NSString *)description
                              iconImage:(id)iconImage;
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion;
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
                      descriptionString:(NSString *)description;
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
                      descriptionString:(NSString *)description
                              iconImage:(id)iconImage;
- (NSString *)localizedSuggestion;
- (NSAttributedString *)localizedAttributedSuggestion;
- (NSString *)localizedDescription;
- (id)iconImage;
- (id)representedObject;
- (void)setRepresentedObject:(id)representedObject;
- (NSString *)description;
@end

// UISearchTab is a UITab subclass
// on iOS; UITab itself is not
// gated yet, so the guest class
// stands on NSObject and holds
// the inherited identifier,
// title and image itself.
@interface UISearchTab : NSObject {
@public
    NSString *_identifier;
    NSString *_title;
    id _image;
    id _viewControllerProvider;
    BOOL _automaticallyActivatesSearch;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithViewControllerProvider:(id)provider;
- (id)initWithTitle:(NSString *)title
              image:(id)image
         identifier:(NSString *)identifier
viewControllerProvider:(id)provider;
- (NSString *)identifier;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (id)image;
- (void)setImage:(id)image;
- (BOOL)automaticallyActivatesSearch;
- (void)setAutomaticallyActivatesSearch:(BOOL)activates;
- (NSString *)description;
@end

@interface UISearchTextField : UITextField {
@public
    NSMutableArray *_tokens;
    NSArray *_searchSuggestions;
    id _tokenBackgroundColor;
    BOOL _allowsCopyingTokens;
    BOOL _allowsDeletingTokens;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSArray *)tokens;
- (void)setTokens:(NSArray *)tokens;
- (NSArray *)searchSuggestions;
- (void)setSearchSuggestions:(NSArray *)suggestions;
- (id)tokenBackgroundColor;
- (void)setTokenBackgroundColor:(id)color;
- (BOOL)allowsCopyingTokens;
- (void)setAllowsCopyingTokens:(BOOL)allows;
- (BOOL)allowsDeletingTokens;
- (void)setAllowsDeletingTokens:(BOOL)allows;
- (void)insertToken:(id)token atIndex:(NSInteger)index;
- (void)removeTokenAtIndex:(NSInteger)index;
- (id)positionOfTokenAtIndex:(NSInteger)index;
- (void)replaceTextualPortionOfRange:(id)range
                           withToken:(id)token
                             atIndex:(NSInteger)index;
- (NSArray *)tokensInRange:(id)range;
- (id)textualRange;
- (NSString *)description;
@end

@interface UISearchToken : NSObject {
@public
    id _icon;
    NSString *_text;
    id _representedObject;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIcon:(id)icon text:(NSString *)text;
+ (id)tokenWithIcon:(id)icon text:(NSString *)text;
- (id)representedObject;
- (void)setRepresentedObject:(id)representedObject;
- (NSString *)description;
@end

@interface UIShadowProperties : NSObject {
@public
    id _color;
    CGSize _offset;
    double _opacity;
    double _radius;
    id _path;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)color;
- (void)setColor:(id)color;
- (CGSize)offset;
- (void)setOffset:(CGSize)offset;
- (double)opacity;
- (void)setOpacity:(double)opacity;
- (double)radius;
- (void)setRadius:(double)radius;
- (id)path;
- (void)setPath:(id)path;
- (NSString *)description;
@end

@interface UIShape : NSObject {
@public
    NSString *_kind;
    double _cornerRadius;
    NSInteger _cornerCurve;
    NSInteger _maskedCorners;
    CGRect _fixedRect;
    double _inset;
    UIEdgeInsets _insets;
    id _bezierPath;
    id _provider;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)capsuleShape;
+ (id)circleShape;
+ (id)rectShape;
+ (id)rectShapeWithCornerRadius:(double)cornerRadius;
+ (id)rectShapeWithCornerRadius:(double)cornerRadius
                    cornerCurve:(NSInteger)cornerCurve;
+ (id)rectShapeWithCornerRadius:(double)cornerRadius
                    cornerCurve:(NSInteger)cornerCurve
                  maskedCorners:(NSInteger)maskedCorners;
+ (id)fixedRectShapeWithRect:(CGRect)rect;
+ (id)fixedRectShapeWithRect:(CGRect)rect
                cornerRadius:(double)cornerRadius;
+ (id)fixedRectShapeWithRect:(CGRect)rect
                cornerRadius:(double)cornerRadius
                 cornerCurve:(NSInteger)cornerCurve
               maskedCorners:(NSInteger)maskedCorners;
+ (id)shapeWithBezierPath:(id)bezierPath;
+ (id)shapeWithProvider:(id)provider;
- (id)shapeByApplyingInset:(double)inset;
- (id)shapeByApplyingInsets:(UIEdgeInsets)insets;
- (id)resolvedShapeInContext:(id)context;
- (NSString *)kind;
- (double)cornerRadius;
- (NSInteger)cornerCurve;
- (NSInteger)maskedCorners;
- (CGRect)fixedRect;
- (double)inset;
- (id)bezierPath;
- (id)provider;
- (NSString *)description;
@end

@interface UIShapeResolutionContext : NSObject {
@public
    id _contentShape;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContentShape:(id)contentShape;
- (id)contentShape;
- (void)setContentShape:(id)contentShape;
- (NSString *)description;
@end

@interface UISliderTick : NSObject {
@public
    double _position;
    NSString *_title;
    id _image;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithPosition:(double)position
                 title:(NSString *)title
                 image:(id)image;
+ (id)tickWithPosition:(double)position
                 title:(NSString *)title
                 image:(id)image;
- (double)position;
- (void)setPosition:(double)position;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (id)image;
- (void)setImage:(id)image;
- (NSString *)description;
@end


@interface UISliderTrackConfiguration : NSObject {
@public
    NSArray *_ticks;
    BOOL _allowsTickValuesOnly;
    double _minimumEnabledValue;
    double _maximumEnabledValue;
    double _neutralValue;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTicks:(NSArray *)ticks;
+ (id)configurationWithTicks:(NSArray *)ticks;
+ (id)configurationWithNumberOfTicks:(NSInteger)numberOfTicks;
- (NSArray *)ticks;
- (void)setTicks:(NSArray *)ticks;
- (BOOL)allowsTickValuesOnly;
- (void)setAllowsTickValuesOnly:(BOOL)value;
- (double)minimumEnabledValue;
- (void)setMinimumEnabledValue:(double)value;
- (double)maximumEnabledValue;
- (void)setMaximumEnabledValue:(double)value;
- (double)neutralValue;
- (void)setNeutralValue:(double)value;
- (NSString *)description;
@end

@interface UISmartReplySuggestion : NSObject {
@public
    NSString *_smartReply;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSmartReply:(NSString *)smartReply;
+ (id)suggestionWithSmartReply:(NSString *)smartReply;
- (NSString *)smartReply;
- (void)setSmartReply:(NSString *)smartReply;
- (NSString *)description;
@end


@interface UISnapBehavior : NSObject {
@public
    id _item;
    double _snapX;
    double _snapY;
    double _damping;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithItem:(id)item snapTo:(CGPoint)point;
- (id)initWithItem:(id)item snapToPoint:(CGPoint)point;
- (id)item;
- (CGPoint)snapPoint;
- (void)setSnapPoint:(CGPoint)point;
- (double)damping;
- (void)setDamping:(double)damping;
- (NSString *)description;
@end

@interface UISplitArrangement : NSObject {
@public
    NSInteger _axes;
    id _minimum;
    id _preferred;
    id _maximum;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)axes;
- (id)axes:(NSInteger)axes;
- (void)setAxes:(NSInteger)axes;
- (id)minimum;
- (void)setMinimum:(id)minimum;
- (id)preferred;
- (void)setPreferred:(id)preferred;
- (id)maximum;
- (void)setMaximum:(id)maximum;
- (NSString *)description;
@end

@interface UISplitArrangementDimension : NSObject {
@public
    NSInteger _kind;
    double _value;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)automaticDimension;
+ (id)intrinsicDimension;
+ (id)absoluteDimension:(double)value;
+ (id)fractionalDimension:(double)value;
- (NSInteger)kind;
- (double)value;
- (id)copy;
- (id)copyWithZone:(id)zone;
- (NSString *)description;
@end

@interface UISplitArrangementDimensionRange : NSObject {
@public
    id _minimum;
    id _preferred;
    id _maximum;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)minimum;
- (void)setMinimum:(id)minimum;
- (id)preferred;
- (void)setPreferred:(id)preferred;
- (id)maximum;
- (void)setMaximum:(id)maximum;
- (id)copy;
- (id)copyWithZone:(id)zone;
- (NSString *)description;
@end

@interface UISplitArrangementViewProperties : NSObject {
@public
    id _width;
    id _height;
    double _layoutPriority;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)width;
- (void)setWidth:(id)width;
- (id)height;
- (void)setHeight:(id)height;
- (double)layoutPriority;
- (void)setLayoutPriority:(double)priority;
- (id)copy;
- (id)copyWithZone:(id)zone;
- (NSString *)description;
@end

@interface UISpringLoadedInteraction : NSObject {
@public
    id _behavior;
    id _effect;
    id _handler;
    id _view;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithActivationHandler:(id)handler;
- (id)initWithInteractionBehavior:(id)behavior
    interactionEffect:(id)effect
    activationHandler:(id)handler;
- (id)interactionBehavior;
- (id)interactionEffect;
- (id)activationHandler;
- (id)view;
- (void)willMoveToView:(id)view;
- (void)didMoveToView;
- (NSString *)description;
@end

@interface UIStandardTextCursorView : UIView {
@public
    BOOL _blinking;
    NSInteger _blinkResets;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithFrame:(CGRect)frame;
- (void)setFrame:(CGRect)frame;
- (BOOL)isBlinking;
- (void)setBlinking:(BOOL)blinking;
- (void)resetBlinkAnimation;
- (NSString *)description;
@end

@interface UIStatusBarManager : NSObject {
@public
    CGRect _statusBarFrame;
    NSInteger _statusBarStyle;
    BOOL _statusBarHidden;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (CGRect)statusBarFrame;
- (NSInteger)statusBarStyle;
- (BOOL)isStatusBarHidden;
- (BOOL)statusBarHidden;
- (NSString *)description;
@end

@interface UIStoryboardPopoverSegue : UIStoryboardSegue {
@public
    id _popoverController;
    NSInteger _performCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIdentifier:(NSString *)identifier
                  source:(UIViewController *)source
             destination:(UIViewController *)destination;
- (UIViewController *)source;
- (UIViewController *)destination;
- (id)popoverController;
- (void)perform;
- (NSString *)description;
@end

@interface UIStoryboardUnwindSegueSource : NSObject {
@public
    id _source;
    id _sender;
    SEL _unwindAction;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSource:(id)source sender:(id)sender
        unwindAction:(SEL)action;
- (id)source;
- (id)sourceViewController;
- (id)sender;
- (SEL)unwindAction;
- (NSString *)description;
@end

@interface UISwipeActionsConfiguration : NSObject {
@public
    NSArray *_actions;
    BOOL _performsFirstActionWithFullSwipe;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithActions:(NSArray *)actions;
+ (id)configurationWithActions:(NSArray *)actions;
- (NSArray *)actions;
- (BOOL)performsFirstActionWithFullSwipe;
- (void)setPerformsFirstActionWithFullSwipe:(BOOL)value;
- (NSString *)description;
@end

@interface UISymbolContentTransition : NSObject {
@public
    id _contentTransition;
    id _options;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContentTransition:(id)contentTransition;
- (id)initWithContentTransition:(id)contentTransition
                        options:(id)options;
+ (id)transitionWithContentTransition:(id)contentTransition;
+ (id)transitionWithContentTransition:(id)contentTransition
                              options:(id)options;
- (id)contentTransition;
- (id)options;
- (NSString *)description;
@end

@interface UISymbolEffectCompletionContext : NSObject {
@public
    id _effect;
    id _sender;
    BOOL _isFinished;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithEffect:(id)effect sender:(id)sender
          isFinished:(BOOL)isFinished;
+ (id)contextWithEffect:(id)effect sender:(id)sender
             isFinished:(BOOL)isFinished;
- (id)effect;
- (id)sender;
- (BOOL)isFinished;
- (NSString *)description;
@end

@interface UITabAccessory : NSObject {
@public
    id _contentView;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContentView:(id)contentView;
+ (id)accessoryWithContentView:(id)contentView;
- (id)contentView;
+ (NSInteger)unspecified;
- (NSInteger)unspecified;
- (NSString *)description;
@end

// UITabGroup is a UITab subclass
// on iOS; UITab itself is not
// a guest class here.
@interface UITabGroup : NSObject {
@public
    NSString *_title;
    id _image;
    NSString *_identifier;
    id _children;
    id _viewControllerProvider;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTitle:(NSString *)title image:(id)image
         identifier:(NSString *)identifier
           children:(id)children
viewControllerProvider:(id)provider;
- (NSString *)title;
- (id)image;
- (NSString *)identifier;
- (id)children;
- (id)selectedChild;
- (NSString *)description;
@end

@interface UITabSidebarItem : NSObject {
@public
    id _request;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithRequest:(id)request;
- (id)request;
- (id)tab;
- (id)action;
- (id)accessories;
- (NSString *)description;
@end

@interface UITabSidebarScrollTarget : NSObject {
@public
    NSInteger _kind;
    id _tab;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)targetForHeader;
+ (id)targetForFooter;
+ (id)targetForTab:(id)tab;
- (id)targetForHeader;
- (id)targetForFooter;
- (id)targetForTab:(id)tab;
- (NSInteger)kind;
- (id)tab;
- (NSString *)description;
@end

@interface UITableViewDiffableDataSource : NSObject {
@public
    id _tableView;
    id _cellProvider;
    NSInteger _defaultRowAnimation;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTableView:(id)tableView
           cellProvider:(id)cellProvider;
- (id)tableView;
- (id)cellProvider;
- (NSInteger)defaultRowAnimation;
- (void)setDefaultRowAnimation:(NSInteger)value;
- (NSString *)description;
@end

@interface UITableViewDiffableDataSourceReference : NSObject {
@public
    id _tableView;
    id _cellProvider;
    NSInteger _defaultRowAnimation;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTableView:(id)tableView
           cellProvider:(id)cellProvider;
- (id)tableView;
- (id)cellProvider;
- (NSInteger)defaultRowAnimation;
- (void)setDefaultRowAnimation:(NSInteger)value;
- (NSString *)description;
@end

@interface UITableViewDropPlaceholder : NSObject {
@public
    id _insertionIndexPath;
    NSString *_reuseIdentifier;
    id _cellUpdateHandler;
    id _previewParametersProvider;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    cellUpdateHandler:(id)handler;
- (id)insertionIndexPath;
- (NSString *)reuseIdentifier;
- (id)cellUpdateHandler;
- (void)setCellUpdateHandler:(id)handler;
- (id)previewParametersProvider;
- (void)setPreviewParametersProvider:(id)provider;
- (NSString *)description;
@end

@interface UITableViewDropProposal : NSObject {
@public
    NSInteger _operation;
    NSInteger _intent;
    BOOL _precise;
    BOOL _prefersFullSizePreview;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithOperation:(NSInteger)operation;
- (id)initWithDropOperation:(NSInteger)operation;
- (id)initWithOperation:(NSInteger)operation
    intent:(NSInteger)intent;
- (id)initWithDropOperation:(NSInteger)operation
    intent:(NSInteger)intent;
- (NSInteger)operation;
- (NSInteger)intent;
- (BOOL)isPrecise;
- (BOOL)precise;
- (void)setPrecise:(BOOL)precise;
- (BOOL)prefersFullSizePreview;
- (void)setPrefersFullSizePreview:(BOOL)prefers;
- (NSString *)description;
@end

@interface UITableViewFocusUpdateContext : NSObject {
@public
    id _previouslyFocusedIndexPath;
    id _nextFocusedIndexPath;
    id _previouslyFocusedView;
    id _nextFocusedView;
    NSInteger _focusHeading;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)previouslyFocusedIndexPath;
- (void)setPreviouslyFocusedIndexPath:(id)path;
- (id)nextFocusedIndexPath;
- (void)setNextFocusedIndexPath:(id)path;
- (id)previouslyFocusedView;
- (void)setPreviouslyFocusedView:(id)view;
- (id)nextFocusedView;
- (void)setNextFocusedView:(id)view;
- (NSInteger)focusHeading;
- (void)setFocusHeading:(NSInteger)heading;
- (NSString *)description;
@end

@interface UITableViewPlaceholder : NSObject {
@public
    id _insertionIndexPath;
    NSString *_reuseIdentifier;
    double _rowHeight;
    id _cellUpdateHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    rowHeight:(double)rowHeight;
- (id)insertionIndexPath;
- (NSString *)reuseIdentifier;
- (double)rowHeight;
- (id)cellUpdateHandler;
- (void)setCellUpdateHandler:(id)handler;
- (NSString *)description;
@end

@interface UITableViewRowAction : NSObject {
@public
    NSInteger _style;
    NSString *_title;
    id _handler;
    id _backgroundColor;
    id _backgroundEffect;
}
+ (id)rowActionWithStyle:(NSInteger)style
    title:(NSString *)title handler:(id)handler;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithStyle:(NSInteger)style
    title:(NSString *)title handler:(id)handler;
- (NSInteger)style;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)color;
- (id)backgroundEffect;
- (void)setBackgroundEffect:(id)effect;
- (NSString *)description;
@end

@interface UITargetedPreview : NSObject {
@public
    id _view;
    id _parameters;
    id _target;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithView:(id)view;
- (id)initWithView:(id)view parameters:(id)parameters;
- (id)initWithView:(id)view parameters:(id)parameters
    target:(id)target;
- (id)view;
- (id)parameters;
- (id)target;
- (CGSize)size;
- (id)retargetedPreviewWith:(id)target;
- (id)retargetedPreviewWithTarget:(id)target;
- (NSString *)description;
@end

@interface UITargetedDragPreview : UITargetedPreview {
@public
    id _url;
    id _title;
}
+ (id)previewForURL:(id)url target:(id)target;
+ (id)previewForURL:(id)url title:(id)title
    target:(id)target;
- (id)initWithFor:(id)url target:(id)target;
- (id)initWithFor:(id)url title:(id)title
    target:(id)target;
- (id)initWithForURL:(id)url target:(id)target;
- (id)initWithForURL:(id)url title:(id)title
    target:(id)target;
- (id)url;
- (id)URL;
- (id)title;
- (NSString *)description;
@end

@interface UITextChecker : NSObject {
@public
    NSMutableArray *_ignoredWords;
    NSMutableArray *_grammarIgnored;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSArray *)availableLanguages;
- (NSArray *)ignoredWords;
- (void)setIgnoredWords:(NSArray *)words;
- (void)ignoreWord:(NSString *)word;
- (void)learnWord:(NSString *)word;
- (void)unlearnWord:(NSString *)word;
- (BOOL)hasLearnedWord:(NSString *)word;
+ (void)learnWord:(NSString *)word;
+ (void)unlearnWord:(NSString *)word;
+ (BOOL)hasLearnedWord:(NSString *)word;
- (NSRange)rangeOfMisspelledWordInString:(NSString *)string
    range:(NSRange)range startingAt:(NSInteger)startingAt
    wrap:(BOOL)wrap language:(NSString *)language;
- (NSRange)rangeOfMisspelledWordIn:(NSString *)string
    range:(NSRange)range startingAt:(NSInteger)startingAt
    wrap:(BOOL)wrap language:(NSString *)language;
- (NSArray *)guessesForWordRange:(NSRange)range
    inString:(NSString *)string language:(NSString *)language;
- (NSArray *)guessesForWordRange:(NSRange)range
    in:(NSString *)string language:(NSString *)language;
- (NSArray *)completionsForPartialWordRange:(NSRange)range
    inString:(NSString *)string language:(NSString *)language;
- (NSArray *)completionsForPartialWordRange:(NSRange)range
    in:(NSString *)string language:(NSString *)language;
- (void)ignoreGrammarRange:(NSRange)range
    inSentence:(NSString *)sentence;
- (void)requestGrammarCheckingOf:(NSString *)string
    range:(NSRange)range waitForAllResults:(BOOL)wait
    completionHandler:(id)handler;
- (NSString *)description;
@end

@interface UITextCursorDropPositionAnimator : NSObject {
@public
    id _cursorView;
    id _textInput;
    double _lastX;
    double _lastY;
    NSInteger _placedCount;
    BOOL _lastAnimated;
    BOOL _cursorVisible;
    NSInteger _visibleSetCount;
    NSInteger _animateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTextCursorView:(id)cursorView
    textInput:(id)textInput;
- (id)cursorView;
- (id)textInput;
- (void)placeCursorAt:(CGPoint)point animated:(BOOL)animated;
- (void)setCursorVisible:(BOOL)visible animated:(BOOL)animated;
- (void)animateAlongsideChanges:(id)changes
    completion:(id)completion;
- (NSString *)description;
@end

@interface UITextCursorView : NSObject {
@public
    BOOL _blinking;
    NSInteger _blinkResets;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isBlinking;
- (void)setBlinking:(BOOL)blinking;
- (void)resetBlinkAnimation;
- (NSString *)description;
@end

@interface UITextDragPreviewRenderer : NSObject {
@public
    id _layoutManager;
    NSRange _range;
    BOOL _unifyRects;
    CGRect _firstLineRect;
    CGRect _bodyRect;
    CGRect _lastLineRect;
    CGPoint _textOrigin;
    NSInteger _adjustCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithLayoutManager:(id)layoutManager
    range:(NSRange)range;
- (id)initWithLayoutManager:(id)layoutManager
    range:(NSRange)range unifyRects:(BOOL)unifyRects;
- (id)layoutManager;
- (CGRect)firstLineRect;
- (CGRect)bodyRect;
- (CGRect)lastLineRect;
- (id)image;
- (void)adjustFirstLineRect:(CGRect *)firstLineRect
    bodyRect:(CGRect *)bodyRect
    lastLineRect:(CGRect *)lastLineRect
    textOrigin:(CGPoint *)textOrigin;
- (NSString *)description;
@end

@interface UITextDropProposal : NSObject {
@public
    NSInteger _dropAction;
    NSInteger _dropPerformer;
    NSInteger _dropProgressMode;
    BOOL _useFastSameViewOperations;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)dropAction;
- (void)setDropAction:(NSInteger)dropAction;
- (NSInteger)dropPerformer;
- (void)setDropPerformer:(NSInteger)dropPerformer;
- (NSInteger)dropProgressMode;
- (void)setDropProgressMode:(NSInteger)dropProgressMode;
- (BOOL)useFastSameViewOperations;
- (void)setUseFastSameViewOperations:(BOOL)useFast;
- (NSString *)description;
@end

@interface UITextFormattingCoordinator : NSObject {
@public
    id _windowScene;
    id _delegate;
    id _selectedAttributes;
    BOOL _isMultiple;
    NSInteger _toggleCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithWindowScene:(id)windowScene;
+ (id)textFormattingCoordinatorForWindowScene:(id)windowScene;
- (id)windowScene;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (BOOL)isFontPanelVisible;
- (void)setSelectedAttributes:(id)attributes
    isMultiple:(BOOL)isMultiple;
- (void)toggleFontPanel:(id)sender;
- (NSString *)description;
@end

@interface UITextFormattingViewController
    : UIViewController {
@public
    id _configuration;
    id _delegate;
    id _formattingDescriptor;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithConfiguration:(id)configuration;
- (id)configuration;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)formattingDescriptor;
- (void)setFormattingDescriptor:(id)descriptor;
- (NSString *)description;
@end

@interface UITextFormattingViewControllerChangeValue
    : NSObject {
@public
    NSInteger _changeType;
    id _color;
    id _font;
    id _formattingStyleKey;
    id _highlight;
    double _numberValue;
    NSInteger _textAlignment;
    id _textList;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)changeType;
- (void)setChangeType:(NSInteger)changeType;
- (id)color;
- (void)setColor:(id)color;
- (id)font;
- (void)setFont:(id)font;
- (id)formattingStyleKey;
- (void)setFormattingStyleKey:(id)key;
- (id)highlight;
- (void)setHighlight:(id)highlight;
- (double)numberValue;
- (void)setNumberValue:(double)numberValue;
- (NSInteger)textAlignment;
- (void)setTextAlignment:(NSInteger)alignment;
- (id)textList;
- (void)setTextList:(id)textList;
- (NSString *)description;
@end

@interface UITextFormattingViewControllerFormattingDescriptor
    : NSObject {
@public
    id _attributes;
    id _string;
    NSRange _range;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithAttributes:(id)attributes;
- (id)initWithString:(id)string range:(NSRange)range;
- (id)fonts;
- (id)formattingStyleKey;
- (id)highlights;
- (double)lineHeight;
- (BOOL)strikethroughPresent;
- (id)textAlignments;
- (id)textColors;
- (id)textLists;
- (BOOL)underlinePresent;
- (NSString *)description;
@end

@interface UITextFormattingViewControllerFormattingStyle
    : NSObject {
@public
    id _styleKey;
    id _title;
    id _attributes;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithStyleKey:(id)styleKey title:(id)title
    attributes:(id)attributes;
- (id)styleKey;
- (id)title;
- (id)attributes;
- (NSString *)description;
@end

@interface UITextInputAssistantItem : NSObject {
@public
    BOOL _allowsHidingShortcuts;
    id _leadingBarButtonGroups;
    id _trailingBarButtonGroups;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)allowsHidingShortcuts;
- (void)setAllowsHidingShortcuts:(BOOL)allows;
- (id)leadingBarButtonGroups;
- (void)setLeadingBarButtonGroups:(id)groups;
- (id)trailingBarButtonGroups;
- (void)setTrailingBarButtonGroups:(id)groups;
- (id)keyboardAction;
- (NSString *)description;
@end

@interface UITextInputContext : NSObject {
@public
    BOOL _dictationInputExpected;
    BOOL _hardwareKeyboardInputExpected;
    BOOL _pencilInputExpected;
}
+ (id)current;
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isDictationInputExpected;
- (BOOL)dictationInputExpected;
- (void)setDictationInputExpected:(BOOL)expected;
- (BOOL)isHardwareKeyboardInputExpected;
- (BOOL)hardwareKeyboardInputExpected;
- (void)setHardwareKeyboardInputExpected:(BOOL)expected;
- (BOOL)isPencilInputExpected;
- (BOOL)pencilInputExpected;
- (void)setPencilInputExpected:(BOOL)expected;
- (NSString *)description;
@end

@interface UITextInputMode : NSObject {
@public
    id _primaryLanguage;
}
+ (id)activeInputModes;
+ (id)currentInputMode;
+ (id)currentInputModeDidChangeNotification;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)primaryLanguage;
- (id)activeInputModes;
- (id)currentInputMode;
- (id)currentInputModeDidChangeNotification;
- (NSString *)description;
@end

@interface UITextInputPasswordRules : NSObject {
@public
    id _passwordRulesDescriptor;
}
+ (id)passwordRulesWithDescriptor:(id)descriptor;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDescriptor:(id)descriptor;
- (id)passwordRulesDescriptor;
- (NSString *)description;
@end

@interface UITextInteraction : NSObject {
@public
    id _delegate;
    id _textInput;
    NSInteger _textInteractionMode;
}
+ (id)textInteractionForMode:(NSInteger)mode;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithFor:(id)textInput;
- (id)initWithForMode:(id)textInput mode:(NSInteger)mode;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (id)textInput;
- (void)setTextInput:(id)textInput;
- (NSInteger)textInteractionMode;
- (id)gesturesForFailureRequirements;
- (NSString *)description;
@end

@interface UITextItem : NSObject {
@public
    id _preview;
    id _menu;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithPreview:(id)preview menu:(id)menu;
- (id)content;
- (NSInteger)contentType;
- (id)link;
- (id)range;
- (id)tagIdentifier;
- (id)textAttachment;
- (NSString *)description;
@end

@interface UITextItemMenuPreview : NSObject {
@public
    id _view;
}
+ (id)defaultPreview;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithView:(id)view;
- (id)view;
- (NSString *)description;
@end

@interface UITextLoupeSession : NSObject {
@public
    CGPoint _point;
    id _widget;
    id _container;
    CGRect _caretRect;
    BOOL _trackingCaret;
    BOOL _active;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)beginAt:(CGPoint)point
    fromSelectionWidgetView:(id)widget in:(id)container;
- (void)moveTo:(CGPoint)point
    withCaretRect:(CGRect)caretRect
    trackingCaret:(BOOL)trackingCaret;
- (void)invalidate;
- (BOOL)isActive;
- (BOOL)trackingCaret;
- (NSString *)description;
@end

@interface UITextPlaceholder : NSObject {
@public
    id _rects;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithRects:(id)rects;
- (id)rects;
- (NSString *)description;
@end

@interface UITextSearchOptions : NSObject {
@public
    NSInteger _rawValue;
    NSInteger _stringCompareOptions;
    NSInteger _wordMatchMethod;
}
+ (id)contains;
+ (id)startsWith;
+ (id)fullWord;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithRawValue:(NSInteger)rawValue;
- (NSInteger)rawValue;
- (NSInteger)stringCompareOptions;
- (NSInteger)wordMatchMethod;
- (NSString *)description;
@end

@interface UITextSearchingFindSession : NSObject {
@public
    id _searchableObject;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSearchableObject:(id)searchableObject;
- (id)searchableObject;
- (NSString *)description;
@end

@interface UITextSelectionDisplayInteraction : NSObject {
@public
    id _textInput;
    id _delegate;
    BOOL _activated;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTextInput:(id)textInput delegate:(id)delegate;
- (id)textInput;
- (id)delegate;
- (id)cursorView;
- (id)highlightView;
- (id)handleViews;
- (BOOL)isActivated;
- (void)layoutManagedSubviews;
- (void)setNeedsSelectionUpdate;
- (NSString *)description;
@end

@interface UITitlebar : NSObject {
@public
    BOOL _autoHidesToolbarInFullScreen;
    id _representedURL;
    NSInteger _separatorStyle;
    NSInteger _titleVisibility;
    id _toolbar;
    NSInteger _toolbarStyle;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)autoHidesToolbarInFullScreen;
- (void)setAutoHidesToolbarInFullScreen:(BOOL)value;
- (id)representedURL;
- (void)setRepresentedURL:(id)value;
- (NSInteger)separatorStyle;
- (void)setSeparatorStyle:(NSInteger)value;
- (NSInteger)titleVisibility;
- (void)setTitleVisibility:(NSInteger)value;
- (id)toolbar;
- (void)setToolbar:(id)value;
- (NSInteger)toolbarStyle;
- (void)setToolbarStyle:(NSInteger)value;
- (NSString *)description;
@end

@interface UIToolTipConfiguration : NSObject {
@public
    id _toolTip;
    CGRect _sourceRect;
}
+ (id)configurationWithToolTip:(id)toolTip;
+ (id)configurationWithToolTip:(id)toolTip inRect:(CGRect)rect;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithToolTip:(id)toolTip;
- (id)initWithToolTip:(id)toolTip in:(id)view;
- (id)initWithToolTip:(id)toolTip inRect:(CGRect)rect;
- (id)toolTip;
- (CGRect)sourceRect;
- (NSString *)description;
@end

@interface UIToolTipInteraction : NSObject {
@public
    id _defaultToolTip;
    id _delegate;
    BOOL _enabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDefaultToolTip:(id)toolTip;
- (id)defaultToolTip;
- (void)setDefaultToolTip:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)value;
- (NSString *)description;
@end

@interface UITrackingLayoutGuide : UILayoutGuide {
@public
    NSMutableDictionary *_nearEdge;
    NSMutableDictionary *_awayEdge;
    NSMutableArray *_awayView;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSArray *)constraintsActiveWhenAwayFrom:(id)view;
- (NSArray *)constraintsActiveWhenAwayFromEdge:(NSInteger)edge;
- (NSArray *)constraintsActiveWhenNearEdge:(NSInteger)edge;
- (void)removeAllTrackedConstraints;
- (void)setConstraints:(NSArray *)constraints
    activeWhenAwayFrom:(id)view;
- (void)setConstraints:(NSArray *)constraints
    activeWhenAwayFromEdge:(NSInteger)edge;
- (void)setConstraints:(NSArray *)constraints
    activeWhenNearEdge:(NSInteger)edge;
- (NSString *)description;
@end

@interface UIUpdateActionPhase : NSObject {
@public
    NSInteger _kind;
}
+ (id)beforeEventDispatch;
+ (id)afterEventDispatch;
+ (id)beforeCADisplayLinkDispatch;
+ (id)afterCADisplayLinkDispatch;
+ (id)beforeCATransactionCommit;
+ (id)afterCATransactionCommit;
+ (id)afterUpdateScheduled;
+ (id)afterUpdateComplete;
+ (id)beforeLowLatencyEventDispatch;
+ (id)afterLowLatencyEventDispatch;
+ (id)beforeLowLatencyCATransactionCommit;
+ (id)afterLowLatencyCATransactionCommit;
- (id)init;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
@end

@interface UIUpdateInfo : NSObject {
@public
    double _modelTime;
    double _estimatedPresentationTime;
    double _completionDeadlineTime;
    BOOL _immediatePresentationExpected;
    BOOL _lowLatencyEventDispatchConfirmed;
    BOOL _performingLowLatencyPhases;
}
+ (id)currentFor:(id)view;
- (id)init;
- (double)modelTime;
- (double)estimatedPresentationTime;
- (double)completionDeadlineTime;
- (BOOL)isImmediatePresentationExpected;
- (BOOL)isLowLatencyEventDispatchConfirmed;
- (BOOL)isPerformingLowLatencyPhases;
- (NSString *)description;
@end

typedef struct {
    float minimum;
    float maximum;
    float preferred;
} CAFrameRateRange;

@interface UIUpdateLink : NSObject {
@public
    id _view;
    id _windowScene;
    BOOL _enabled;
    BOOL _requiresContinuousUpdates;
    BOOL _wantsImmediatePresentation;
    BOOL _wantsLowLatencyEventDispatch;
    CAFrameRateRange _preferredFrameRateRange;
    NSInteger _actionCount;
    id _lastPhase;
    id _lastTarget;
}
- (id)init;
- (id)initWithView:(id)view;
- (id)initWithView:(id)view actionHandler:(id)handler;
- (id)initWithView:(id)view actionTarget:(id)target
    selector:(SEL)selector;
- (id)initWithWindowScene:(id)scene;
- (id)initWithWindowScene:(id)scene actionHandler:(id)handler;
- (id)initWithWindowScene:(id)scene actionTarget:(id)target
    selector:(SEL)selector;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (BOOL)requiresContinuousUpdates;
- (void)setRequiresContinuousUpdates:(BOOL)value;
- (BOOL)wantsImmediatePresentation;
- (void)setWantsImmediatePresentation:(BOOL)value;
- (BOOL)wantsLowLatencyEventDispatch;
- (void)setWantsLowLatencyEventDispatch:(BOOL)value;
- (CAFrameRateRange)preferredFrameRateRange;
- (void)setPreferredFrameRateRange:(CAFrameRateRange)range;
- (id)currentUpdateInfo;
- (void)addActionHandler:(id)handler;
- (void)addActionTarget:(id)target selector:(SEL)selector;
- (void)addActionTo:(id)phase handler:(id)handler;
- (void)addActionTo:(id)phase target:(id)target
    selector:(SEL)selector;
- (NSString *)description;
@end

@interface UIUserNotificationAction : NSObject {
@public
    NSString *_identifier;
    NSString *_title;
    NSInteger _activationMode;
    BOOL _authenticationRequired;
    BOOL _destructive;
    NSInteger _behavior;
    id _parameters;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)identifier;
- (NSString *)title;
- (NSInteger)activationMode;
- (BOOL)isAuthenticationRequired;
- (BOOL)authenticationRequired;
- (BOOL)isDestructive;
- (BOOL)destructive;
- (NSInteger)behavior;
- (id)parameters;
- (NSString *)description;
@end

@interface UIUserNotificationCategory : NSObject {
@public
    NSString *_identifier;
    id _defaultActions;
    id _minimalActions;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)identifier;
- (id)actionsForContext:(NSInteger)context;
- (id)actionsFor:(NSInteger)context;
- (NSString *)description;
@end

@interface UIUserNotificationSettings : NSObject {
@public
    NSInteger _types;
    id _categories;
}
+ (id)settingsForTypes:(NSInteger)types categories:(id)categories;
- (id)init;
- (id)initWithTypes:(NSInteger)types categories:(id)categories;
- (id)initWithForTypes:(NSInteger)types categories:(id)categories;
- (NSInteger)types;
- (id)categories;
- (NSString *)description;
@end

@interface UIVideoEditorController : UINavigationController {
@public
    id _editorDelegate;
    NSString *_videoPath;
    double _videoMaximumDuration;
    NSInteger _videoQuality;
}
+ (BOOL)canEditVideoAtPath:(NSString *)videoPath;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSString *)videoPath;
- (void)setVideoPath:(NSString *)videoPath;
- (double)videoMaximumDuration;
- (void)setVideoMaximumDuration:(double)duration;
- (NSInteger)videoQuality;
- (void)setVideoQuality:(NSInteger)quality;
- (NSString *)description;
@end

@interface UIViewConfigurationState : NSObject {
@public
    id _traitCollection;
    BOOL _disabled;
    BOOL _focused;
    BOOL _highlighted;
    BOOL _pinned;
    BOOL _selected;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTraitCollection:(id)traitCollection;
- (id)copy;
- (id)traitCollection;
- (void)setTraitCollection:(id)traitCollection;
- (BOOL)isDisabled;
- (BOOL)disabled;
- (void)setDisabled:(BOOL)disabled;
- (BOOL)isFocused;
- (BOOL)focused;
- (void)setFocused:(BOOL)focused;
- (BOOL)isHighlighted;
- (BOOL)highlighted;
- (void)setHighlighted:(BOOL)highlighted;
- (BOOL)isPinned;
- (BOOL)pinned;
- (void)setPinned:(BOOL)pinned;
- (BOOL)isSelected;
- (BOOL)selected;
- (void)setSelected:(BOOL)selected;
- (NSString *)description;
@end

@interface UIViewLayoutRegion : NSObject {
@public
    NSInteger _kind;
    NSInteger _edge;
    double _extent;
    NSInteger _cornerAdaptation;
}
+ (id)layoutRegionForBarOnEdge:(NSInteger)edge;
+ (id)layoutRegionForBarOnEdge:(NSInteger)edge
    extent:(double)extent;
+ (id)layoutRegionForBarOnDirectionalEdge:(NSInteger)edge;
+ (id)layoutRegionForBarOnDirectionalEdge:(NSInteger)edge
    extent:(double)extent;
+ (id)marginsLayoutRegionWithCornerAdaptation:(NSInteger)adaptation;
+ (id)readableContentLayoutRegionWithCornerAdaptation:(NSInteger)adaptation;
+ (id)safeAreaLayoutRegionWithCornerAdaptation:(NSInteger)adaptation;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)copy;
- (NSInteger)kind;
- (NSInteger)edge;
- (double)extent;
- (NSInteger)cornerAdaptation;
- (NSString *)description;
@end

@interface UIViewReservedRegion : NSObject {
@public
    id _identifier;
    id _kind;
    CGRect _frame;
    UIEdgeInsets _margins;
    BOOL _active;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)copy;
- (id)identifier;
- (id)kind;
- (CGRect)frame;
- (UIEdgeInsets)margins;
- (BOOL)active;
- (BOOL)isActive;
- (NSString *)description;
@end

@interface UIViewReservedRegionIdentifier : NSObject
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)copy;
- (NSString *)description;
@end

@interface UIViewReservedRegionKind : NSObject {
@public
    NSInteger _kind;
}
+ (id)divisionRegionKind;
+ (id)occlusionRegionKind;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)copy;
- (BOOL)isEqual:(id)other;
- (NSUInteger)hash;
- (NSString *)description;
@end

@interface UIWebView : UIView {
@public
    id _delegate;
    UIScrollView *_scrollView;
    id _request;
    BOOL _scalesPageToFit;
    NSUInteger _dataDetectorTypes;
    BOOL _allowsInlineMediaPlayback;
    BOOL _mediaPlaybackRequiresUserAction;
    BOOL _mediaPlaybackAllowsAirPlay;
    BOOL _suppressesIncrementalRendering;
    BOOL _keyboardDisplayRequiresUserAction;
    NSInteger _paginationMode;
    NSInteger _paginationBreakingMode;
    double _pageLength;
    double _gapBetweenPages;
    BOOL _allowsPictureInPictureMediaPlayback;
    BOOL _allowsLinkPreview;
}
- (id)init;
- (id)initWithFrame:(CGRect)frame;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (UIScrollView *)scrollView;
- (id)request;
- (void)loadRequest:(id)request;
- (void)loadHTMLString:(NSString *)string baseURL:(id)baseURL;
- (void)loadData:(id)data MIMEType:(NSString *)mimeType
    textEncodingName:(NSString *)encoding baseURL:(id)baseURL;
- (void)goBack;
- (void)goForward;
- (void)reload;
- (void)stopLoading;
- (BOOL)canGoBack;
- (BOOL)canGoForward;
- (BOOL)isLoading;
- (NSUInteger)pageCount;
- (NSString *)stringByEvaluatingJavaScriptFromString:(NSString *)script;
- (BOOL)scalesPageToFit;
- (void)setScalesPageToFit:(BOOL)value;
- (NSUInteger)dataDetectorTypes;
- (void)setDataDetectorTypes:(NSUInteger)value;
- (BOOL)detectsPhoneNumbers;
- (void)setDetectsPhoneNumbers:(BOOL)value;
- (BOOL)allowsInlineMediaPlayback;
- (void)setAllowsInlineMediaPlayback:(BOOL)value;
- (BOOL)mediaPlaybackRequiresUserAction;
- (void)setMediaPlaybackRequiresUserAction:(BOOL)value;
- (BOOL)mediaPlaybackAllowsAirPlay;
- (void)setMediaPlaybackAllowsAirPlay:(BOOL)value;
- (BOOL)suppressesIncrementalRendering;
- (void)setSuppressesIncrementalRendering:(BOOL)value;
- (BOOL)keyboardDisplayRequiresUserAction;
- (void)setKeyboardDisplayRequiresUserAction:(BOOL)value;
- (NSInteger)paginationMode;
- (void)setPaginationMode:(NSInteger)value;
- (NSInteger)paginationBreakingMode;
- (void)setPaginationBreakingMode:(NSInteger)value;
- (double)pageLength;
- (void)setPageLength:(double)value;
- (double)gapBetweenPages;
- (void)setGapBetweenPages:(double)value;
- (BOOL)allowsPictureInPictureMediaPlayback;
- (void)setAllowsPictureInPictureMediaPlayback:(BOOL)value;
- (BOOL)allowsLinkPreview;
- (void)setAllowsLinkPreview:(BOOL)value;
- (NSString *)description;
@end

@interface UIWindowSceneActivationAction : NSObject {
@public
    NSString *_title;
    id _image;
    NSString *_identifier;
    id _handler;
    id _alternateAction;
    id _configurationProvider;
}
+ (id)actionWithHandler:(id)handler;
+ (id)actionWithTitle:(NSString *)title image:(id)image
    identifier:(NSString *)identifier handler:(id)handler;
+ (id)actionWithIdentifier:(NSString *)identifier
    alternateAction:(id)alternateAction
    configurationProvider:(id)provider;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)title;
- (void)setTitle:(NSString *)title;
- (id)image;
- (void)setImage:(id)image;
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)identifier;
- (id)handler;
- (void)setHandler:(id)handler;
- (id)alternateAction;
- (void)setAlternateAction:(id)action;
- (id)configurationProvider;
- (void)setConfigurationProvider:(id)provider;
- (NSString *)description;
@end

@interface UIWindowSceneActivationConfiguration : NSObject {
@public
    id _userActivity;
    id _preview;
    id _options;
}
- (id)init;
- (id)initWithUserActivity:(id)userActivity;
- (id)initWithCoder:(id)coder;
- (id)userActivity;
- (id)preview;
- (void)setPreview:(id)preview;
- (id)options;
- (void)setOptions:(id)options;
- (NSString *)description;
@end

@interface UIWindowSceneActivationInteraction : NSObject {
@public
    id _configurationProvider;
    id _errorHandler;
}
- (id)init;
- (id)initWithConfigurationProvider:(id)provider
    errorHandler:(id)errorHandler;
- (id)initWithCoder:(id)coder;
- (id)configurationProvider;
- (void)setConfigurationProvider:(id)provider;
- (id)errorHandler;
- (void)setErrorHandler:(id)errorHandler;
- (NSString *)description;
@end

#endif

@interface UIFocusMovementHint : NSObject {
@public
    double _directionX;
    double _directionY;
    double _translationX;
    double _translationY;
    double _rotationX;
    double _rotationY;
    CATransform3D _interactionTransform;
    CATransform3D _perspectiveTransform;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithMovementDirection:(CGVector)direction
    translation:(CGVector)translation
    rotation:(CGVector)rotation
    interactionTransform:(CATransform3D)interaction
    perspectiveTransform:(CATransform3D)perspective;
- (CGVector)movementDirection;
- (void)setMovementDirection:(CGVector)direction;
- (CGVector)translation;
- (void)setTranslation:(CGVector)translation;
- (CGVector)rotation;
- (void)setRotation:(CGVector)rotation;
- (CATransform3D)interactionTransform;
- (void)setInteractionTransform:(CATransform3D)transform;
- (CATransform3D)perspectiveTransform;
- (void)setPerspectiveTransform:(CATransform3D)transform;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIHinge : NSObject {
@public
    double _angle;
    NSInteger _status;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithAngle:(double)angle status:(NSInteger)status;
- (id)initWithRawValue:(NSInteger)rawValue;
- (double)angle;
- (void)setAngle:(double)angle;
- (NSInteger)status;
- (void)setStatus:(NSInteger)status;
- (NSInteger)unknown;
- (NSInteger)closed;
- (NSInteger)partiallyOpen;
- (NSInteger)fullyOpen;
- (NSString *)description;
@end

@interface UIHoverAutomaticEffect : NSObject {
@public
    NSInteger _kind;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)kind;
- (BOOL)automatic;
- (BOOL)highlight;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIHoverHighlightEffect : NSObject {
@public
    NSInteger _kind;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)kind;
- (BOOL)automatic;
- (BOOL)highlight;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end


@interface UIHoverLiftEffect : NSObject {
@public
    NSInteger _kind;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)kind;
- (BOOL)automatic;
- (BOOL)highlight;
- (BOOL)lift;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIHoverStyle : NSObject {
@public
    id _effect;
    id _shape;
    BOOL _enabled;
}
+ (id)automaticStyle;
+ (id)styleWithEffect:(id)effect shape:(id)shape;
+ (id)styleWithShape:(id)shape;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithEffect:(id)effect shape:(id)shape;
- (id)initWithShape:(id)shape;
- (id)effect;
- (id)shape;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIHoverEffectLayer : NSObject {
@public
    id _containerView;
    id _hoverStyle;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContainerView:(id)containerView style:(id)style;
- (id)containerView;
- (id)hoverStyle;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPencilHoverPose : NSObject {
@public
    CGPoint _location;
    double _zOffset;
    double _altitudeAngle;
    double _azimuthAngle;
    CGPoint _azimuthUnitVector;
    double _rollAngle;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (CGPoint)location;
- (double)zOffset;
- (double)altitudeAngle;
- (double)azimuthAngle;
- (CGPoint)azimuthUnitVector;
- (double)rollAngle;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end


@interface UIFocusGuide : UILayoutGuide {
@public
    BOOL _enabled;
    id _preferredFocusEnvironments;
    id _preferredFocusedView;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)enabled;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)enabled;
- (id)preferredFocusEnvironments;
- (void)setPreferredFocusEnvironments:(id)environments;
- (id)preferredFocusedView;
- (void)setPreferredFocusedView:(id)view;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPointerHoverEffect : NSObject {
@public
    NSInteger _preferredTintMode;
    BOOL _prefersShadow;
    BOOL _prefersScaledContent;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)preferredTintMode;
- (void)setPreferredTintMode:(NSInteger)mode;
- (BOOL)prefersShadow;
- (void)setPrefersShadow:(BOOL)prefers;
- (BOOL)prefersScaledContent;
- (void)setPrefersScaledContent:(BOOL)prefers;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end


@interface UIPointerHighlightEffect : NSObject {
@public
    id _preview;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithPreview:(id)preview;
+ (id)effectWithPreview:(id)preview;
- (id)preview;
- (void)setPreview:(id)preview;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIPointerLiftEffect : NSObject {
@public
    id _preview;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithPreview:(id)preview;
+ (id)effectWithPreview:(id)preview;
- (id)preview;
- (void)setPreview:(id)preview;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIWindowSceneActivationRequestOptions : UISceneActivationRequestOptions {
@public
    NSInteger _preferredPresentationStyle;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)preferredPresentationStyle;
- (void)setPreferredPresentationStyle:(NSInteger)style;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIWindowSceneDestructionRequestOptions : UISceneDestructionRequestOptions {
@public
    NSInteger _windowDismissalAnimation;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)windowDismissalAnimation;
- (void)setWindowDismissalAnimation:(NSInteger)animation;
- (id)copyWithZone:(void *)zone;
- (id)copy;
- (NSString *)description;
@end

@interface UIWindowSceneDragInteraction : NSObject {
@public
    id _gestureForFailureRelationships;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)gestureForFailureRelationships;
- (void)setGestureForFailureRelationships:(id)gesture;
- (NSString *)description;
@end

@interface UIWindowSceneGeometry : NSObject {
@public
    NSInteger _interfaceOrientation;
    CGRect _systemFrame;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)interfaceOrientation;
- (CGRect)systemFrame;
- (NSString *)description;
@end

@interface UIWindowSceneGeometryPreferences : NSObject
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)description;
@end

@interface UIWindowSceneGeometryPreferencesIOS : UIWindowSceneGeometryPreferences {
@public
    NSInteger _interfaceOrientations;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithInterfaceOrientations:(NSInteger)orientations;
- (NSInteger)interfaceOrientations;
- (void)setInterfaceOrientations:(NSInteger)orientations;
- (NSString *)description;
@end

@interface UIWindowSceneGeometryPreferencesMac : UIWindowSceneGeometryPreferences {
@public
    CGRect _systemFrame;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSystemFrame:(CGRect)frame;
- (CGRect)systemFrame;
- (void)setSystemFrame:(CGRect)frame;
- (NSString *)description;
@end

@interface UIWritingToolsCoordinator : NSObject {
@public
    id _delegate;
    NSInteger _behavior;
    NSInteger _preferredBehavior;
    BOOL _includesTextListMarkers;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithDelegate:(id)delegate;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSInteger)behavior;
- (void)setBehavior:(NSInteger)behavior;
- (NSInteger)preferredBehavior;
- (void)setPreferredBehavior:(NSInteger)behavior;
- (BOOL)includesTextListMarkers;
- (void)setIncludesTextListMarkers:(BOOL)includes;
- (NSInteger)state;
- (BOOL)isWritingToolsAvailable;
- (void)stopWritingTools;
- (NSString *)description;
@end

#endif
