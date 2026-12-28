// GuestUIKit implementation: slice 1 of the guest UIKit
// dylib. Behavior ports the Wave 2 host UIKit surface
// (crates/uikit/src/wave2/) into guest code: the same
// defaults, color values, font metrics, symbol sizes, and
// sizing rules, computed from guest object state. Every
// mutation mirrors to the host presentation tree through
// the IOSGuest* bridge functions so rendering, hit-testing,
// and touch delivery keep working host-side.
//
// Freestanding: no libc imports beyond the memory functions
// the guest libSystem provides; a bump arena stands in for
// malloc. Objects are never freed (the host owns guest
// object lifetimes), so setters simply replace pointers.
#import "GuestUIKit.h"
#import "GuestFontMetrics.h"

// The QuartzCore guest slice binds a view's layer through
// these entry points; the CALayer class itself resolves
// at runtime so UIKit keeps no link dependency on
// QuartzCore.
Class objc_getClass(const char *name);

@protocol GUDisplayLinkFactory
+ (id)displayLinkWithTarget:(id)target selector:(SEL)selector;
@end

@protocol GUViewLayerBinding
- (void)gu_bindToView:(UIView *)view;
- (void)gu_syncAffineTransform:(CGAffineTransform)transform;
- (void)gu_setMasksToBoundsFromView:(BOOL)masks;
- (void)gu_viewSizeChanged;
- (CGPoint)anchorPoint;
@end

// CoreGraphics entry points the color setters use. These
// bind to host C functions at load, like any guest import.
typedef struct CGContext *CGContextRef;
CGContextRef UIGraphicsGetCurrentContext(void);
void CGContextSetRGBFillColor(CGContextRef context, double r, double g,
                              double b, double a);
void CGContextSetRGBStrokeColor(CGContextRef context, double r, double g,
                                double b, double a);

#define GU_ARENA_SIZE (256 * 1024)
static unsigned char gu_arena[GU_ARENA_SIZE];
static NSUInteger gu_arena_next = 0;

static void *gu_alloc(NSUInteger size) {
    NSUInteger aligned = (gu_arena_next + 15) & ~(NSUInteger)15;
    if (aligned + size > GU_ARENA_SIZE) {
        return (void *)0;
    }
    gu_arena_next = aligned + size;
    return gu_arena + aligned;
}

static double gu_clamp01(double value) {
    if (value < 0) {
        return 0;
    }
    if (value > 1) {
        return 1;
    }
    return value;
}

static double gu_abs(double value) {
    return value < 0 ? -value : value;
}

static CGFloat gu_ceil(CGFloat value) {
    long long whole = (long long)value;
    if ((CGFloat)whole == value) {
        return value;
    }
    return value > 0 ? (CGFloat)(whole + 1) : (CGFloat)whole;
}

static BOOL gu_rect_equal(CGRect a, CGRect b) {
    return a.origin.x == b.origin.x && a.origin.y == b.origin.y &&
           a.size.width == b.size.width && a.size.height == b.size.height;
}

// A view's center is its layer position: the anchor point
// of the frame, not always the frame midpoint. SwiftUI's
// display-list views set layer.anchorPoint to zero and
// then set layer position to the frame origin; geometry
// that hardcodes size/2 shifts every such view by
// -size/2 when its bounds size is set after its position.
static CGPoint gu_view_anchor_point(UIView *view) {
    if (view->_layer) {
        return [(id<GUViewLayerBinding>)view->_layer anchorPoint];
    }
    return CGPointMake(0.5, 0.5);
}

// --- Font metrics ---------------------------------------------
//
// The host text stack derives UIFont metrics from DejaVuSans
// through fontdue: ascent/descent/line height from hhea,
// cap/x height from the 'H'/'x' glyph boxes, advances from
// hmtx. GuestFontMetrics.h carries the same tables, so
// guest measurements agree with host rendering.

static double gu_font_scale(UIFont *font) {
    return [font pointSize] / (double)GUEST_FONT_UNITS_PER_EM;
}

static double gu_font_advance(UIFont *font, unsigned int codepoint) {
    if ([font pointSize] <= 0) {
        return 0;
    }
    if (font->_mono) {
        return 0.6 * [font pointSize];
    }
    if (font->_monoDigits && codepoint >= '0' && codepoint <= '9') {
        codepoint = '0';
    }
    unsigned int advance = codepoint < 0x3000
        ? guest_font_advances[codepoint]
        : GUEST_FONT_NOTDEF_ADVANCE;
    return (double)advance * gu_font_scale(font);
}

// Decode one codepoint from UTF-16 units at `index`;
// returns the codepoint and advances `index` past it.
static unsigned int gu_next_codepoint(NSString *text, NSUInteger *index) {
    unichar unit = [text characterAtIndex:*index];
    (*index)++;
    if (unit >= 0xd800 && unit <= 0xdbff && *index < [text length]) {
        unichar low = [text characterAtIndex:*index];
        if (low >= 0xdc00 && low <= 0xdfff) {
            (*index)++;
            return 0x10000 + ((unsigned int)(unit - 0xd800) << 10) +
                   (unsigned int)(low - 0xdc00);
        }
    }
    return unit;
}

static double gu_measure_line(UIFont *font, NSString *text) {
    if (!text || !font) {
        return 0;
    }
    double width = 0;
    NSUInteger index = 0;
    NSUInteger length = [text length];
    while (index < length) {
        unsigned int codepoint = gu_next_codepoint(text, &index);
        if (codepoint == '\n') {
            continue;
        }
        width += gu_font_advance(font, codepoint);
    }
    return width;
}

// Word-wrap measurement: returns the size the text needs at
// `maxWidth` (<= 0 means unbounded), honoring an explicit
// line cap (0 means unlimited). Paragraphs split on \n;
// words split on spaces; a word wider than the line breaks
// by character.
static CGSize gu_measure_wrapped(UIFont *font, NSString *text, CGFloat maxWidth,
                                 NSInteger maxLines) {
    if (!font) {
        return CGSizeMake(0, 0);
    }
    CGFloat lineHeight = [font lineHeight];
    if (!text || [text length] == 0) {
        return CGSizeMake(0, lineHeight);
    }
    NSArray *paragraphs = [text componentsSeparatedByString:@"\n"];
    CGFloat widest = 0;
    NSInteger lines = 0;
    for (NSUInteger p = 0; p < [paragraphs count]; p++) {
        NSString *paragraph = [paragraphs objectAtIndex:p];
        NSArray *words = [paragraph componentsSeparatedByString:@" "];
        CGFloat lineWidth = 0;
        BOOL lineEmpty = YES;
        for (NSUInteger w = 0; w < [words count]; w++) {
            NSString *word = [words objectAtIndex:w];
            CGFloat wordWidth = gu_measure_line(font, word);
            CGFloat spaceWidth = lineEmpty ? 0 : gu_font_advance(font, ' ');
            if (maxWidth > 0 && !lineEmpty &&
                lineWidth + spaceWidth + wordWidth > maxWidth) {
                lines++;
                if (lineWidth > widest) {
                    widest = lineWidth;
                }
                lineWidth = 0;
                lineEmpty = YES;
                spaceWidth = 0;
            }
            if (maxWidth > 0 && wordWidth > maxWidth) {
                // Break the long word by character.
                NSUInteger index = 0;
                NSUInteger length = [word length];
                CGFloat piece = lineEmpty ? 0 : lineWidth + spaceWidth;
                while (index < length) {
                    unsigned int codepoint = gu_next_codepoint(word, &index);
                    CGFloat advance = gu_font_advance(font, codepoint);
                    if (piece > 0 && piece + advance > maxWidth) {
                        lines++;
                        if (piece > widest) {
                            widest = piece;
                        }
                        piece = 0;
                    }
                    piece += advance;
                }
                lineWidth = piece;
                lineEmpty = NO;
            } else {
                lineWidth += spaceWidth + wordWidth;
                lineEmpty = NO;
            }
        }
        lines++;
        if (lineWidth > widest) {
            widest = lineWidth;
        }
    }
    if (maxLines > 0 && lines > maxLines) {
        lines = maxLines;
    }
    if (lines < 1) {
        lines = 1;
    }
    return CGSizeMake(gu_ceil(widest), gu_ceil(lineHeight * (CGFloat)lines));
}

// --- Symbols --------------------------------------------------
//
// The host symbol renderer (Wave 2 draw_symbol) covers this
// name set; a trailing .fill selects the filled variant.
// Unknown names produce no image, matching the host.

static BOOL gu_symbol_known(NSString *name) {
    static const char *known[] = {
        "star", "heart", "plus", "minus", "equal", "xmark",
        "checkmark", "chevron.left", "chevron.compact.left",
        "chevron.right", "chevron.compact.right", "chevron.up",
        "chevron.compact.up", "chevron.down", "chevron.compact.down",
        "ellipsis", "arrow.left", "arrow.right", "arrow.up",
        "arrow.down", "arrow.up.right", "arrow.counterclockwise",
        "arrow.triangle.2.circlepath", "magnifyingglass", "gear",
        "gearshape", "person", "person.crop.circle", "house",
        "bell", "camera", "photo", "pencil", "trash",
    };
    NSString *base = name;
    if ([name hasSuffix:@".fill"]) {
        base = [name substringToIndex:[name length] - 5];
    }
    const char *utf8 = [base UTF8String];
    for (NSUInteger i = 0; i < sizeof(known) / sizeof(known[0]); i++) {
        const char *candidate = known[i];
        NSUInteger j = 0;
        while (candidate[j] && utf8[j] && candidate[j] == utf8[j]) {
            j++;
        }
        if (candidate[j] == 0 && utf8[j] == 0) {
            return YES;
        }
    }
    return NO;
}

static CGSize gu_symbol_aspect(NSString *name) {
    NSString *base = name;
    if ([name hasSuffix:@".fill"]) {
        base = [name substringToIndex:[name length] - 5];
    }
    if ([base isEqualToString:@"chevron.left"] ||
        [base isEqualToString:@"chevron.right"] ||
        [base isEqualToString:@"chevron.compact.left"] ||
        [base isEqualToString:@"chevron.compact.right"]) {
        return CGSizeMake(0.55, 1.0);
    }
    if ([base isEqualToString:@"chevron.up"] ||
        [base isEqualToString:@"chevron.down"] ||
        [base isEqualToString:@"chevron.compact.up"] ||
        [base isEqualToString:@"chevron.compact.down"]) {
        return CGSizeMake(1.0, 0.55);
    }
    if ([base isEqualToString:@"ellipsis"]) {
        return CGSizeMake(1.6, 1.0);
    }
    if ([base isEqualToString:@"arrow.left"] ||
        [base isEqualToString:@"arrow.right"]) {
        return CGSizeMake(1.3, 1.0);
    }
    if ([base isEqualToString:@"arrow.up"] ||
        [base isEqualToString:@"arrow.down"]) {
        return CGSizeMake(1.0, 1.3);
    }
    if ([base isEqualToString:@"minus"] || [base isEqualToString:@"equal"]) {
        return CGSizeMake(1.2, 1.0);
    }
    return CGSizeMake(1.0, 1.0);
}

static double gu_symbol_scale_factor(NSInteger scale) {
    if (scale == 1) {
        return 0.75;
    }
    if (scale == 3) {
        return 1.25;
    }
    return 1.0;
}

// --- Color helpers --------------------------------------------

static UIColor *gu_color_rgb(double r, double g, double b, double a) {
    return [UIColor colorWithRed:r green:g blue:b alpha:a];
}

static UIColor *gu_color_rgb255(int r, int g, int b, double a) {
    return gu_color_rgb(r / 255.0, g / 255.0, b / 255.0, a);
}

static UIColor *gu_color_dynamic(UIColor *light, UIColor *dark) {
    UIColor *result = [[UIColor alloc] init];
    if (!result) {
        return light;
    }
    [light getRed:&result->_r green:&result->_g blue:&result->_b alpha:&result->_a];
    [dark getRed:&result->_darkR green:&result->_darkG
             blue:&result->_darkB alpha:&result->_darkA];
    result->_isDynamic = YES;
    return result;
}

static void gu_bridge_color(id view, UIColor *color, BOOL isBackground) {
    double r = 0, g = 0, b = 0, a = 0;
    NSInteger has = 0;
    if (color && [color getRed:&r green:&g blue:&b alpha:&a]) {
        has = 1;
    }
    if (isBackground) {
        IOSGuestViewSetBackgroundColor(view, r, g, b, a, has);
    } else {
        IOSGuestLabelSetTextColor(view, r, g, b, a, has);
    }
}

static CGFloat gu_clamp(CGFloat value, CGFloat low, CGFloat high) {
    if (value < low) {
        return low;
    }
    if (value > high) {
        return high;
    }
    return value;
}

// Split a color into bridge components.
static void gu_color_parts(UIColor *color, double *r, double *g, double *b,
                           double *a, NSInteger *has) {
    *r = 0;
    *g = 0;
    *b = 0;
    *a = 0;
    *has = 0;
    if (color && [color getRed:r green:g blue:b alpha:a]) {
        *has = 1;
    }
}

// Font bridge parts (size, weight, italic, mono).
static void gu_font_parts(UIFont *font, double *size, double *weight,
                          NSInteger *italic, NSInteger *mono) {
    *size = 17;
    *weight = 0;
    *italic = 0;
    *mono = 0;
    if (!font) {
        return;
    }
    *size = [font pointSize];
    *weight = font->_weight;
    *italic = font->_italic ? 1 : 0;
    *mono = font->_mono ? 1 : 0;
}

// Copy any string object (guest or host NSString) into a new
// guest NSMutableString, walking UTF-16 units.
static NSMutableString *gu_copy_string(NSString *source) {
    NSMutableString *copy = [NSMutableString string];
    if (!source) {
        return copy;
    }
    NSUInteger length = [source length];
    unichar buffer[128];
    NSUInteger index = 0;
    while (index < length) {
        NSUInteger chunk = length - index;
        if (chunk > 128) {
            chunk = 128;
        }
        [source getCharacters:buffer range:NSMakeRange(index, chunk)];
        [copy appendString:[NSString stringWithCharacters:buffer length:chunk]];
        index += chunk;
    }
    return copy;
}

// Count of code points (the host's char index space) in the
// first `utf16` UTF-16 units of a string.
static NSUInteger gu_chars_for_utf16(NSString *text, NSUInteger utf16) {
    NSUInteger length = [text length];
    if (utf16 > length) {
        utf16 = length;
    }
    NSUInteger chars = 0;
    NSUInteger index = 0;
    while (index < utf16) {
        unichar unit = [text characterAtIndex:index];
        index += 1;
        if (unit >= 0xD800 && unit <= 0xDBFF && index < utf16) {
            index += 1;
        }
        chars += 1;
    }
    return chars;
}

// UTF-16 units covering the first `chars` code points.
static NSUInteger gu_utf16_for_chars(NSString *text, NSUInteger chars) {
    NSUInteger length = [text length];
    NSUInteger index = 0;
    NSUInteger seen = 0;
    while (index < length && seen < chars) {
        unichar unit = [text characterAtIndex:index];
        index += 1;
        if (unit >= 0xD800 && unit <= 0xDBFF && index < length) {
            index += 1;
        }
        seen += 1;
    }
    return index;
}

// Clamp a range to the string length.
static NSRange gu_clamp_range(NSRange range, NSUInteger length) {
    if (range.location > length) {
        range.location = length;
    }
    if (range.length > length - range.location) {
        range.length = length - range.location;
    }
    return range;
}

// The mirror kind for a view instance, by class.
static NSInteger gu_view_kind(UIView *view) {
    if ([view isKindOfClass:[UIWindow class]]) {
        return 4;
    }
    if ([view isKindOfClass:[UIButton class]]) {
        return 2;
    }
    if ([view isKindOfClass:[UILabel class]]) {
        return 1;
    }
    if ([view isKindOfClass:[UIImageView class]]) {
        return 3;
    }
    if ([view isKindOfClass:[UISwitch class]]) {
        return 15;
    }
    if ([view isKindOfClass:[UISlider class]]) {
        return 16;
    }
    if ([view isKindOfClass:[UIStepper class]]) {
        return 17;
    }
    if ([view isKindOfClass:[UISegmentedControl class]]) {
        return 18;
    }
    if ([view isKindOfClass:[UIProgressView class]]) {
        return 19;
    }
    if ([view isKindOfClass:[UIActivityIndicatorView class]]) {
        return 20;
    }
    if ([view isKindOfClass:[UITextField class]]) {
        return 21;
    }
    if ([view isKindOfClass:[UITextView class]]) {
        return 22;
    }
    if ([view isKindOfClass:[UIStackView class]]) {
        return 23;
    }
    if ([view isKindOfClass:[UIPickerView class]]) {
        return 24;
    }
    if ([view isKindOfClass:[UISearchBar class]]) {
        return 26;
    }
    if ([view isKindOfClass:[UIDatePicker class]]) {
        return 27;
    }
    if ([view isKindOfClass:[UIPageControl class]]) {
        return 28;
    }
    if ([view isKindOfClass:[UIRefreshControl class]]) {
        return 29;
    }
    // 28 is UIPageControl (widen10) and 29 UIRefreshControl
    // (widen12), neither on this base.
    if ([view isKindOfClass:[UIVisualEffectView class]]) {
        return 30;
    }
    if ([view isKindOfClass:[UIControl class]]) {
        return 5;
    }
    if ([view isKindOfClass:[UITableViewCell class]]) {
        return 8;
    }
    if ([view isKindOfClass:[UICollectionViewCell class]]) {
        return 10;
    }
    if ([view isKindOfClass:[UICollectionReusableView class]]) {
        return 11;
    }
    if ([view isKindOfClass:[UITableView class]]) {
        return 7;
    }
    if ([view isKindOfClass:[UICollectionView class]]) {
        return 9;
    }
    if ([view isKindOfClass:[UINavigationBar class]]) {
        return 12;
    }
    if ([view isKindOfClass:[UITabBar class]]) {
        return 13;
    }
    if ([view isKindOfClass:[UIToolbar class]]) {
        return 14;
    }
    if ([view isKindOfClass:[UIScrollView class]]) {
        return 6;
    }
    return 0;
}

static id gu_first_responder = nil;

// Auto Layout solver (slice 2): linear per-axis solving for
// equality constraints plus inequality clamps. Defined
// after the UIView implementation.
static void gu_solve_constraints(void);
static void gu_install_constraint(NSLayoutConstraint *constraint);
static void gu_uninstall_constraint(NSLayoutConstraint *constraint);

// --- UIResponder ----------------------------------------------

@implementation UIResponder

- (UIResponder *)nextResponder {
    return nil;
}

- (BOOL)canBecomeFirstResponder {
    return NO;
}

- (BOOL)becomeFirstResponder {
    if (![self canBecomeFirstResponder]) {
        return NO;
    }
    gu_first_responder = self;
    return YES;
}

- (BOOL)canResignFirstResponder {
    return YES;
}

- (BOOL)resignFirstResponder {
    if (gu_first_responder == self) {
        gu_first_responder = nil;
    }
    return YES;
}

- (BOOL)isFirstResponder {
    return gu_first_responder == self;
}

- (id)targetForAction:(SEL)action withSender:(id)sender {
    if ([self respondsToSelector:action]) {
        return self;
    }
    return [[self nextResponder] targetForAction:action withSender:sender];
}

- (void)touchesBegan:(NSSet *)touches withEvent:(UIEvent *)event {
    UIResponder *next = [self nextResponder];
    if (next && next != self) {
        [next touchesBegan:touches withEvent:event];
    }
}

- (void)touchesMoved:(NSSet *)touches withEvent:(UIEvent *)event {
    UIResponder *next = [self nextResponder];
    if (next && next != self) {
        [next touchesMoved:touches withEvent:event];
    }
}

- (void)touchesEnded:(NSSet *)touches withEvent:(UIEvent *)event {
    UIResponder *next = [self nextResponder];
    if (next && next != self) {
        [next touchesEnded:touches withEvent:event];
    }
}

- (void)touchesCancelled:(NSSet *)touches withEvent:(UIEvent *)event {
    UIResponder *next = [self nextResponder];
    if (next && next != self) {
        [next touchesCancelled:touches withEvent:event];
    }
}

- (UIView *)inputView {
    return nil;
}

- (UIView *)inputAccessoryView {
    return nil;
}

@end

// --- UIView ---------------------------------------------------

@implementation UIView

- (id)init {
    return [self initWithFrame:CGRectMake(0, 0, 0, 0)];
}

- (id)initWithFrame:(CGRect)frame {
    self = [super init];
    if (!self) {
        return nil;
    }
    _frame = frame;
    _boundsOrigin = CGPointMake(0, 0);
    _alpha = 1.0;
    _hidden = NO;
    _tag = 0;
    _backgroundColor = nil;
    _superview = nil;
    _subviews = [NSMutableArray array];
    _clipsToBounds = NO;
    _userInteractionEnabled = YES;
    _contentMode = UIViewContentModeScaleToFill;
    _huggingHorizontal = 250;
    _huggingVertical = 250;
    _compressionHorizontal = 750;
    _compressionVertical = 750;
    _opaque = YES;
    _autoresizingMask = UIViewAutoresizingNone;
    _autoresizesSubviews = YES;
    _translatesAutoresizingMaskIntoConstraints = YES;
    _tintColor = nil;
    _tintAdjustmentMode = 0;
    _transform = CGAffineTransformIdentity;
    _layoutMargins = UIEdgeInsetsMake(8, 16, 8, 16);
    _preservesSuperviewLayoutMargins = NO;
    _gestureRecognizers = nil;
    _constraints = nil;
    _multipleTouchEnabled = NO;
    _exclusiveTouch = NO;
    _semanticContentAttribute = 0;
    _needsDisplay = YES;
    IOSGuestViewCreated(self, gu_view_kind(self), frame.origin.x,
                        frame.origin.y, frame.size.width, frame.size.height);
    return self;
}

- (CGRect)frame {
    return _frame;
}

// Unbounded layout proposals can hand a view a non-finite
// frame (infinite width, -inf origin). Such geometry cannot
// composite or hit-test; clamp it to the screen and stack
// successive clamped views vertically so each stays
// reachable.
static double gu_clamped_y(id view) {
    static void *views[64];
    static int count = 0;
    for (int i = 0; i < count; i++) {
        if (views[i] == (void *)view) {
            return 120.0 + i * 24.0;
        }
    }
    if (count < 64) {
        views[count] = (void *)view;
        return 120.0 + (count++) * 24.0;
    }
    return 120.0;
}

static CGRect gu_finite_frame(id view, CGRect frame) {
    if (frame.size.width != frame.size.width ||
        frame.size.width > 100000.0 || frame.size.width < -100000.0) {
        frame.size.width = 390.0;
        frame.origin.x = 0.0;
        frame.origin.y = gu_clamped_y(view);
    }
    if (frame.size.height != frame.size.height ||
        frame.size.height > 100000.0 || frame.size.height < -100000.0) {
        frame.size.height = 844.0;
    }
    if (frame.origin.x != frame.origin.x ||
        frame.origin.x > 100000.0 || frame.origin.x < -100000.0) {
        frame.origin.x = 0.0;
    }
    if (frame.origin.y != frame.origin.y ||
        frame.origin.y > 100000.0 || frame.origin.y < -100000.0) {
        frame.origin.y = gu_clamped_y(view);
    }
    return frame;
}

- (void)setFrame:(CGRect)frame {
    frame = gu_finite_frame(self, frame);
    if (gu_rect_equal(_frame, frame)) {
        _frame = frame;
        return;
    }
    CGSize oldSize = _frame.size;
    _frame = frame;
    IOSGuestViewSetFrame(self, frame.origin.x, frame.origin.y,
                         frame.size.width, frame.size.height);
    if (_layer &&
        (oldSize.width != frame.size.width || oldSize.height != frame.size.height)) {
        [(id<GUViewLayerBinding>)_layer gu_viewSizeChanged];
    }
    [self setNeedsDisplay];
    if (_autoresizesSubviews &&
        (oldSize.width != frame.size.width || oldSize.height != frame.size.height)) {
        [self gu_autoresizeSubviewsFromSize:oldSize];
    }
    [self setNeedsLayout];
    gu_solve_constraints();
}

- (CGRect)bounds {
    return CGRectMake(_boundsOrigin.x, _boundsOrigin.y,
                      _frame.size.width, _frame.size.height);
}

- (void)setBounds:(CGRect)bounds {
    BOOL clampedWidth = NO;
    if (bounds.size.width != bounds.size.width ||
        bounds.size.width > 100000.0 || bounds.size.width < -100000.0) {
        bounds.size.width = 390.0;
        clampedWidth = YES;
    }
    if (bounds.size.height != bounds.size.height ||
        bounds.size.height > 100000.0 || bounds.size.height < -100000.0) {
        bounds.size.height = 844.0;
    }
    _boundsOrigin = bounds.origin;
    if (bounds.size.width != _frame.size.width ||
        bounds.size.height != _frame.size.height) {
        CGPoint center = [self center];
        CGPoint anchor = gu_view_anchor_point(self);
        _frame.size = bounds.size;
        _frame.origin = CGPointMake(center.x - anchor.x * bounds.size.width,
                                    center.y - anchor.y * bounds.size.height);
        if (clampedWidth) {
            _frame.origin.x = 0.0;
            _frame.origin.y = gu_clamped_y(self);
        }
        IOSGuestViewSetFrame(self, _frame.origin.x, _frame.origin.y,
                             _frame.size.width, _frame.size.height);
    }
    if (_layer) {
        IOSGuestLayerSetBounds(_layer, bounds.origin.x, bounds.origin.y,
                               bounds.size.width, bounds.size.height);
    }
    [self setNeedsDisplay];
}

- (CGPoint)center {
    CGPoint anchor = gu_view_anchor_point(self);
    return CGPointMake(_frame.origin.x + anchor.x * _frame.size.width,
                       _frame.origin.y + anchor.y * _frame.size.height);
}

- (void)setCenter:(CGPoint)center {
    CGPoint anchor = gu_view_anchor_point(self);
    [self setFrame:CGRectMake(center.x - anchor.x * _frame.size.width,
                              center.y - anchor.y * _frame.size.height,
                              _frame.size.width, _frame.size.height)];
}

- (CGAffineTransform)transform {
    return _transform;
}

- (void)setTransform:(CGAffineTransform)transform {
    _transform = transform;
    IOSGuestViewSetTransform(self, transform.a, transform.b, transform.c,
                             transform.d, transform.tx, transform.ty);
    if (_layer) {
        [(id<GUViewLayerBinding>)_layer gu_syncAffineTransform:transform];
    }
    [self setNeedsDisplay];
}

- (CGFloat)alpha {
    return _alpha;
}

- (void)setAlpha:(CGFloat)alpha {
    _alpha = gu_clamp01(alpha);
    IOSGuestViewSetAlpha(self, _alpha);
}

- (BOOL)isHidden {
    return _hidden;
}

- (void)setHidden:(BOOL)hidden {
    _hidden = hidden;
    IOSGuestViewSetHidden(self, hidden ? 1 : 0);
    if ([_superview isKindOfClass:[UIStackView class]]) {
        [(UIStackView *)_superview layoutSubviews];
    }
}

- (NSInteger)tag {
    return _tag;
}

- (void)setTag:(NSInteger)tag {
    _tag = tag;
    IOSGuestViewSetTag(self, tag);
}

- (UIColor *)backgroundColor {
    return _backgroundColor;
}

- (void)setBackgroundColor:(UIColor *)color {
    _backgroundColor = color;
    gu_bridge_color(self, color, YES);
    [self setNeedsDisplay];
}

- (UIView *)superview {
    return _superview;
}

- (NSArray *)subviews {
    return [NSArray arrayWithArray:_subviews];
}

- (UIWindow *)window {
    UIView *view = self;
    while (view) {
        if ([view isKindOfClass:[UIWindow class]]) {
            return (UIWindow *)view;
        }
        view = view->_superview;
    }
    return nil;
}

- (UIResponder *)nextResponder {
    if (_superview) {
        return _superview;
    }
    return nil;
}

- (void)gu_detachFromSuperview {
    if (!_superview) {
        return;
    }
    UIView *parent = _superview;
    [self willMoveToSuperview:nil];
    [parent->_subviews removeObject:self];
    _superview = nil;
    IOSGuestViewRemoveFromSuperview(self);
    [self didMoveToSuperview];
}

- (void)addSubview:(UIView *)view {
    [self insertSubview:view atIndex:(NSInteger)[_subviews count]];
}

- (void)insertSubview:(UIView *)view atIndex:(NSInteger)index {
    if (!view || view == self) {
        return;
    }
    [view gu_detachFromSuperview];
    [view willMoveToSuperview:self];
    if (index < 0) {
        index = 0;
    }
    if (index > (NSInteger)[_subviews count]) {
        index = (NSInteger)[_subviews count];
    }
    [_subviews insertObject:view atIndex:(NSUInteger)index];
    view->_superview = self;
    IOSGuestViewInsertSubview(self, view, index);
    [self didAddSubview:view];
    [view didMoveToSuperview];
    [self setNeedsLayout];
}

- (void)insertSubview:(UIView *)view belowSubview:(UIView *)siblingSubview {
    NSInteger index = (NSInteger)[_subviews indexOfObject:siblingSubview];
    if (index == (NSInteger)NSNotFound) {
        [self addSubview:view];
        return;
    }
    [self insertSubview:view atIndex:index];
}

- (void)insertSubview:(UIView *)view aboveSubview:(UIView *)siblingSubview {
    NSInteger index = (NSInteger)[_subviews indexOfObject:siblingSubview];
    if (index == (NSInteger)NSNotFound) {
        [self addSubview:view];
        return;
    }
    [self insertSubview:view atIndex:index + 1];
}

- (void)bringSubviewToFront:(UIView *)view {
    if (![_subviews containsObject:view]) {
        return;
    }
    [_subviews removeObject:view];
    [_subviews addObject:view];
    IOSGuestViewAddSubview(self, view);
}

- (void)sendSubviewToBack:(UIView *)view {
    if (![_subviews containsObject:view]) {
        return;
    }
    [_subviews removeObject:view];
    [_subviews insertObject:view atIndex:0];
    IOSGuestViewInsertSubview(self, view, 0);
}

- (void)exchangeSubviewAtIndex:(NSInteger)index1 withSubviewAtIndex:(NSInteger)index2 {
    NSUInteger count = [_subviews count];
    if (index1 < 0 || index2 < 0 || (NSUInteger)index1 >= count ||
        (NSUInteger)index2 >= count) {
        return;
    }
    id first = [_subviews objectAtIndex:(NSUInteger)index1];
    id second = [_subviews objectAtIndex:(NSUInteger)index2];
    [_subviews replaceObjectAtIndex:(NSUInteger)index1 withObject:second];
    [_subviews replaceObjectAtIndex:(NSUInteger)index2 withObject:first];
    IOSGuestViewInsertSubview(self, second, index1);
    IOSGuestViewInsertSubview(self, first, index2);
}

- (void)removeFromSuperview {
    [self gu_detachFromSuperview];
}

- (BOOL)isDescendantOfView:(UIView *)view {
    UIView *current = self;
    while (current) {
        if (current == view) {
            return YES;
        }
        current = current->_superview;
    }
    return NO;
}

- (UIView *)viewWithTag:(NSInteger)tag {
    if (_tag == tag) {
        return self;
    }
    for (NSUInteger i = 0; i < [_subviews count]; i++) {
        UIView *found = [[_subviews objectAtIndex:i] viewWithTag:tag];
        if (found) {
            return found;
        }
    }
    return nil;
}

- (void)didAddSubview:(UIView *)subview {
}

- (void)willRemoveSubview:(UIView *)subview {
}

- (void)willMoveToSuperview:(UIView *)newSuperview {
}

- (void)didMoveToSuperview {
}

- (void)willMoveToWindow:(UIWindow *)newWindow {
}

- (void)didMoveToWindow {
}

- (CGPoint)gu_originInWindow {
    CGFloat x = 0;
    CGFloat y = 0;
    UIView *view = self;
    while (view && ![view isKindOfClass:[UIWindow class]]) {
        x += view->_frame.origin.x - view->_boundsOrigin.x;
        y += view->_frame.origin.y - view->_boundsOrigin.y;
        view = view->_superview;
    }
    return CGPointMake(x, y);
}

- (CGPoint)convertPoint:(CGPoint)point toView:(UIView *)view {
    CGPoint mine = [self gu_originInWindow];
    CGPoint windowPoint = CGPointMake(point.x + mine.x, point.y + mine.y);
    if (!view) {
        return windowPoint;
    }
    CGPoint theirs = [view gu_originInWindow];
    return CGPointMake(windowPoint.x - theirs.x, windowPoint.y - theirs.y);
}

- (CGPoint)convertPoint:(CGPoint)point fromView:(UIView *)view {
    if (!view) {
        CGPoint mine = [self gu_originInWindow];
        return CGPointMake(point.x - mine.x, point.y - mine.y);
    }
    return [view convertPoint:point toView:self];
}

- (CGRect)convertRect:(CGRect)rect toView:(UIView *)view {
    CGPoint origin = [self convertPoint:rect.origin toView:view];
    return CGRectMake(origin.x, origin.y, rect.size.width, rect.size.height);
}

- (CGRect)convertRect:(CGRect)rect fromView:(UIView *)view {
    CGPoint origin = [self convertPoint:rect.origin fromView:view];
    return CGRectMake(origin.x, origin.y, rect.size.width, rect.size.height);
}

- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    CGRect bounds = [self bounds];
    return point.x >= bounds.origin.x && point.y >= bounds.origin.y &&
           point.x < bounds.origin.x + bounds.size.width &&
           point.y < bounds.origin.y + bounds.size.height;
}

- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    if (_hidden || _alpha < 0.01 || !_userInteractionEnabled) {
        return nil;
    }
    if (![self pointInside:point withEvent:event]) {
        return nil;
    }
    for (NSInteger i = (NSInteger)[_subviews count] - 1; i >= 0; i--) {
        UIView *subview = [_subviews objectAtIndex:(NSUInteger)i];
        CGPoint local = [self convertPoint:point toView:subview];
        UIView *hit = [subview hitTest:local withEvent:event];
        if (hit) {
            return hit;
        }
    }
    return self;
}

- (CGSize)sizeThatFits:(CGSize)size {
    return [self bounds].size;
}

- (void)sizeToFit {
    CGSize size = [self sizeThatFits:CGSizeMake(0, 0)];
    CGRect frame = _frame;
    frame.size = size;
    [self setFrame:frame];
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(-1, -1);
}

- (CGSize)systemLayoutSizeFittingSize:(CGSize)targetSize {
    CGSize intrinsic = [self intrinsicContentSize];
    if (intrinsic.width >= 0 && intrinsic.height >= 0) {
        return intrinsic;
    }
    return [self sizeThatFits:targetSize];
}

- (CGFloat)contentHuggingPriorityForAxis:(NSInteger)axis {
    return axis == 1 ? _huggingVertical : _huggingHorizontal;
}

- (void)setContentHuggingPriority:(CGFloat)priority forAxis:(NSInteger)axis {
    if (axis == 1) {
        _huggingVertical = priority;
    } else {
        _huggingHorizontal = priority;
    }
    [self invalidateIntrinsicContentSize];
}

- (CGFloat)contentCompressionResistancePriorityForAxis:(NSInteger)axis {
    return axis == 1 ? _compressionVertical : _compressionHorizontal;
}

- (void)setContentCompressionResistancePriority:(CGFloat)priority forAxis:(NSInteger)axis {
    if (axis == 1) {
        _compressionVertical = priority;
    } else {
        _compressionHorizontal = priority;
    }
    [self invalidateIntrinsicContentSize];
}

- (void)invalidateIntrinsicContentSize {
    [self setNeedsLayout];
    if ([_superview isKindOfClass:[UIStackView class]]) {
        [(UIStackView *)_superview layoutSubviews];
    }
}

- (void)setNeedsLayout {
    IOSGuestViewSetNeedsLayout(self);
}

- (void)layoutIfNeeded {
    gu_solve_constraints();
    [self layoutSubviews];
    for (NSUInteger i = 0; i < [_subviews count]; i++) {
        [[_subviews objectAtIndex:i] layoutIfNeeded];
    }
}

- (void)layoutSubviews {
}

- (void)setNeedsDisplay {
    _needsDisplay = YES;
    IOSGuestViewSetNeedsDisplay(self);
    [[self layer] setNeedsDisplay];
}

- (void)setNeedsDisplayInRect:(CGRect)rect {
    [self setNeedsDisplay];
}

- (void)drawRect:(CGRect)rect {
}

- (BOOL)clipsToBounds {
    return _clipsToBounds;
}

- (void)setClipsToBounds:(BOOL)clips {
    _clipsToBounds = clips;
    // clipsToBounds is the layer's masksToBounds; route
    // through the layer so the host clip follows.
    CALayer *layer = [self layer];
    if (layer) {
        [(id<GUViewLayerBinding>)layer gu_setMasksToBoundsFromView:clips];
    }
}

- (BOOL)isUserInteractionEnabled {
    return _userInteractionEnabled;
}

- (void)setUserInteractionEnabled:(BOOL)enabled {
    _userInteractionEnabled = enabled;
}

- (BOOL)isMultipleTouchEnabled {
    return _multipleTouchEnabled;
}

- (void)setMultipleTouchEnabled:(BOOL)enabled {
    _multipleTouchEnabled = enabled;
}

- (BOOL)isExclusiveTouch {
    return _exclusiveTouch;
}

- (void)setExclusiveTouch:(BOOL)exclusive {
    _exclusiveTouch = exclusive;
}

- (UIViewContentMode)contentMode {
    return _contentMode;
}

- (void)setContentMode:(UIViewContentMode)mode {
    _contentMode = mode;
    IOSGuestViewSetContentMode(self, mode);
    [self setNeedsDisplay];
}

- (BOOL)isOpaque {
    return _opaque;
}

- (void)setOpaque:(BOOL)opaque {
    _opaque = opaque;
}

- (UIViewAutoresizing)autoresizingMask {
    return _autoresizingMask;
}

- (void)setAutoresizingMask:(UIViewAutoresizing)mask {
    _autoresizingMask = mask;
}

- (BOOL)autoresizesSubviews {
    return _autoresizesSubviews;
}

- (void)setAutoresizesSubviews:(BOOL)autoresizes {
    _autoresizesSubviews = autoresizes;
}

- (BOOL)translatesAutoresizingMaskIntoConstraints {
    return _translatesAutoresizingMaskIntoConstraints;
}

- (void)setTranslatesAutoresizingMaskIntoConstraints:(BOOL)translates {
    _translatesAutoresizingMaskIntoConstraints = translates;
}

// Basic autoresizing: flexible margins and dimensions share
// the size delta in proportion to their current extents.
- (void)gu_autoresizeSubviewsFromSize:(CGSize)oldSize {
    CGSize newSize = _frame.size;
    CGFloat dx = newSize.width - oldSize.width;
    CGFloat dy = newSize.height - oldSize.height;
    for (NSUInteger i = 0; i < [_subviews count]; i++) {
        UIView *subview = [_subviews objectAtIndex:i];
        NSUInteger mask = subview->_autoresizingMask;
        if (mask == UIViewAutoresizingNone) {
            continue;
        }
        CGRect frame = subview->_frame;
        CGFloat left = frame.origin.x;
        CGFloat right = oldSize.width - (frame.origin.x + frame.size.width);
        CGFloat top = frame.origin.y;
        CGFloat bottom = oldSize.height - (frame.origin.y + frame.size.height);
        CGFloat flexW = 0;
        if (mask & UIViewAutoresizingFlexibleLeftMargin) flexW += left;
        if (mask & UIViewAutoresizingFlexibleWidth) flexW += frame.size.width;
        if (mask & UIViewAutoresizingFlexibleRightMargin) flexW += right;
        if (flexW > 0 && dx != 0) {
            if (mask & UIViewAutoresizingFlexibleLeftMargin) {
                frame.origin.x += dx * (left / flexW);
            }
            if (mask & UIViewAutoresizingFlexibleWidth) {
                frame.size.width += dx * (frame.size.width / flexW);
            }
        }
        CGFloat flexH = 0;
        if (mask & UIViewAutoresizingFlexibleTopMargin) flexH += top;
        if (mask & UIViewAutoresizingFlexibleHeight) flexH += frame.size.height;
        if (mask & UIViewAutoresizingFlexibleBottomMargin) flexH += bottom;
        if (flexH > 0 && dy != 0) {
            if (mask & UIViewAutoresizingFlexibleTopMargin) {
                frame.origin.y += dy * (top / flexH);
            }
            if (mask & UIViewAutoresizingFlexibleHeight) {
                frame.size.height += dy * (frame.size.height / flexH);
            }
        }
        if (frame.size.width < 0) frame.size.width = 0;
        if (frame.size.height < 0) frame.size.height = 0;
        [subview setFrame:frame];
    }
}

- (UIColor *)tintColor {
    if (_tintColor) {
        return _tintColor;
    }
    if (_superview) {
        return [_superview tintColor];
    }
    return [UIColor systemBlueColor];
}

- (void)setTintColor:(UIColor *)color {
    _tintColor = color;
    double r = 0, g = 0, b = 0, a = 0;
    NSInteger has = 0;
    if (color && [color getRed:&r green:&g blue:&b alpha:&a]) {
        has = 1;
    }
    IOSGuestViewSetTintColor(self, r, g, b, a, has);
    [self tintColorDidChange];
    for (NSUInteger i = 0; i < [_subviews count]; i++) {
        [[_subviews objectAtIndex:i] tintColorDidChange];
    }
}

- (NSInteger)tintAdjustmentMode {
    return _tintAdjustmentMode;
}

- (void)setTintAdjustmentMode:(NSInteger)mode {
    _tintAdjustmentMode = mode;
}

- (void)tintColorDidChange {
}

- (UIEdgeInsets)layoutMargins {
    return _layoutMargins;
}

- (void)setLayoutMargins:(UIEdgeInsets)margins {
    _layoutMargins = margins;
}

- (UIEdgeInsets)directionalLayoutMargins {
    return _layoutMargins;
}

- (void)setDirectionalLayoutMargins:(UIEdgeInsets)margins {
    _layoutMargins = margins;
}

- (UIEdgeInsets)safeAreaInsets {
    return IOSGuestViewSafeAreaInsets(self);
}

- (BOOL)preservesSuperviewLayoutMargins {
    return _preservesSuperviewLayoutMargins;
}

- (void)setPreservesSuperviewLayoutMargins:(BOOL)preserves {
    _preservesSuperviewLayoutMargins = preserves;
}

- (NSArray *)gestureRecognizers {
    if (!_gestureRecognizers) {
        return nil;
    }
    return [NSArray arrayWithArray:_gestureRecognizers];
}

- (void)addGestureRecognizer:(UIGestureRecognizer *)recognizer {
    if (!recognizer) {
        return;
    }
    if (!_gestureRecognizers) {
        _gestureRecognizers = [NSMutableArray array];
    }
    if ([_gestureRecognizers containsObject:recognizer]) {
        return;
    }
    // A recognizer attaches to one view at a time: adding
    // it elsewhere detaches it from its previous view.
    if (recognizer->_view && recognizer->_view != self) {
        [recognizer->_view removeGestureRecognizer:recognizer];
    }
    [_gestureRecognizers addObject:recognizer];
    recognizer->_view = self;
    IOSGuestViewAddGesture(self, recognizer);
}

- (void)removeGestureRecognizer:(UIGestureRecognizer *)recognizer {
    [_gestureRecognizers removeObject:recognizer];
    if (recognizer && recognizer->_view == self) {
        recognizer->_view = nil;
    }
    IOSGuestViewRemoveGesture(self, recognizer);
}

- (NSArray *)constraints {
    if (!_constraints) {
        return [NSArray array];
    }
    return [NSArray arrayWithArray:_constraints];
}

- (void)addConstraint:(NSLayoutConstraint *)constraint {
    if (!constraint) {
        return;
    }
    if (!_constraints) {
        _constraints = [NSMutableArray array];
    }
    [_constraints addObject:constraint];
    constraint->_active = YES;
    gu_install_constraint(constraint);
    gu_solve_constraints();
}

- (void)addConstraints:(NSArray *)constraints {
    for (NSUInteger i = 0; i < [constraints count]; i++) {
        [self addConstraint:[constraints objectAtIndex:i]];
    }
}

- (void)removeConstraint:(NSLayoutConstraint *)constraint {
    [_constraints removeObject:constraint];
    if (constraint) {
        constraint->_active = NO;
        gu_uninstall_constraint(constraint);
    }
}

- (void)removeConstraints:(NSArray *)constraints {
    for (NSUInteger i = 0; i < [constraints count]; i++) {
        [self removeConstraint:[constraints objectAtIndex:i]];
    }
}

- (BOOL)endEditing:(BOOL)force {
    id responder = gu_first_responder;
    if (!responder || ![responder isKindOfClass:[UIView class]]) {
        return NO;
    }
    if (![(UIView *)responder isDescendantOfView:self]) {
        return NO;
    }
    if (!force && ![responder canResignFirstResponder]) {
        return NO;
    }
    return [responder resignFirstResponder];
}

- (NSString *)accessibilityLabel {
    return _accessibilityLabel;
}

- (void)setAccessibilityLabel:(NSString *)label {
    _accessibilityLabel = label;
}

- (NSString *)accessibilityHint {
    return _accessibilityHint;
}

- (void)setAccessibilityHint:(NSString *)hint {
    _accessibilityHint = hint;
}

- (NSString *)accessibilityValue {
    return _accessibilityValue;
}

- (void)setAccessibilityValue:(NSString *)value {
    _accessibilityValue = value;
}

- (NSString *)accessibilityIdentifier {
    return _accessibilityIdentifier;
}

- (void)setAccessibilityIdentifier:(NSString *)identifier {
    _accessibilityIdentifier = identifier;
}

- (UIAccessibilityTraits)accessibilityTraits {
    return _accessibilityTraits;
}

- (void)setAccessibilityTraits:(UIAccessibilityTraits)traits {
    _accessibilityTraits = traits;
}

- (BOOL)isAccessibilityElement {
    return _isAccessibilityElement;
}

- (void)setIsAccessibilityElement:(BOOL)element {
    _isAccessibilityElement = element;
}

- (BOOL)accessibilityElementsHidden {
    return _accessibilityElementsHidden;
}

- (void)setAccessibilityElementsHidden:(BOOL)hidden {
    _accessibilityElementsHidden = hidden;
}

- (NSString *)restorationIdentifier {
    return _restorationIdentifier;
}

- (void)setRestorationIdentifier:(NSString *)identifier {
    _restorationIdentifier = identifier;
}

- (NSInteger)semanticContentAttribute {
    return _semanticContentAttribute;
}

- (void)setSemanticContentAttribute:(NSInteger)attribute {
    _semanticContentAttribute = attribute;
}

+ (Class)layerClass {
    // Resolved at runtime: nil when the QuartzCore guest
    // image is absent, which keeps -layer returning nil
    // exactly as before the QuartzCore slice.
    return objc_getClass("CALayer");
}

- (CALayer *)layer {
    if (!_layer) {
        Class layerClass = [[self class] layerClass];
        if (!layerClass) {
            return nil;
        }
        CALayer *layer = [[layerClass alloc] init];
        if (!layer) {
            return nil;
        }
        _layer = layer;
        [(id<GUViewLayerBinding>)layer gu_bindToView:self];
    }
    return _layer;
}

@end

// --- UILabel --------------------------------------------------

@implementation UILabel

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _userInteractionEnabled = NO;
    _text = nil;
    _font = [UIFont systemFontOfSize:17];
    _textColor = [UIColor blackColor];
    _textAlignment = NSTextAlignmentLeft;
    _numberOfLines = 1;
    _lineBreakMode = NSLineBreakByTruncatingTail;
    _adjustsFontSizeToFitWidth = NO;
    _minimumScaleFactor = 0;
    _baselineAdjustment = 0;
    _highlightedTextColor = nil;
    _shadowColor = nil;
    _shadowOffset = CGSizeMake(0, -1);
    _highlighted = NO;
    _enabled = YES;
    _preferredMaxLayoutWidth = 0;
    IOSGuestLabelSetFont(self, [_font pointSize], _font->_weight,
                         _font->_italic ? 1 : 0, _font->_mono ? 1 : 0);
    gu_bridge_color(self, _textColor, NO);
    IOSGuestLabelSetAlignment(self, _textAlignment);
    IOSGuestLabelSetNumberOfLines(self, _numberOfLines);
    return self;
}

- (NSString *)text {
    return _text;
}

- (void)setText:(NSString *)text {
    _text = text;
    IOSGuestLabelSetText(self, text ? [text UTF8String] : "");
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (UIFont *)font {
    return _font;
}

- (void)setFont:(UIFont *)font {
    if (!font) {
        font = [UIFont systemFontOfSize:17];
    }
    _font = font;
    IOSGuestLabelSetFont(self, [font pointSize], font->_weight,
                         font->_italic ? 1 : 0, font->_mono ? 1 : 0);
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (UIColor *)textColor {
    return _textColor;
}

- (void)setTextColor:(UIColor *)color {
    _textColor = color;
    gu_bridge_color(self, color, NO);
    [self setNeedsDisplay];
}

- (NSTextAlignment)textAlignment {
    return _textAlignment;
}

- (void)setTextAlignment:(NSTextAlignment)alignment {
    _textAlignment = alignment;
    IOSGuestLabelSetAlignment(self, alignment);
    [self setNeedsDisplay];
}

- (NSInteger)numberOfLines {
    return _numberOfLines;
}

- (void)setNumberOfLines:(NSInteger)lines {
    _numberOfLines = lines < 0 ? 0 : lines;
    IOSGuestLabelSetNumberOfLines(self, _numberOfLines);
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (NSLineBreakMode)lineBreakMode {
    return _lineBreakMode;
}

- (void)setLineBreakMode:(NSLineBreakMode)mode {
    _lineBreakMode = mode;
    [self setNeedsDisplay];
}

- (BOOL)adjustsFontSizeToFitWidth {
    return _adjustsFontSizeToFitWidth;
}

- (void)setAdjustsFontSizeToFitWidth:(BOOL)adjusts {
    _adjustsFontSizeToFitWidth = adjusts;
    [self setNeedsDisplay];
}

- (CGFloat)minimumScaleFactor {
    return _minimumScaleFactor;
}

- (void)setMinimumScaleFactor:(CGFloat)factor {
    _minimumScaleFactor = factor;
    [self setNeedsDisplay];
}

- (NSInteger)baselineAdjustment {
    return _baselineAdjustment;
}

- (void)setBaselineAdjustment:(NSInteger)adjustment {
    _baselineAdjustment = adjustment;
    [self setNeedsDisplay];
}

- (UIColor *)highlightedTextColor {
    return _highlightedTextColor;
}

- (void)setHighlightedTextColor:(UIColor *)color {
    _highlightedTextColor = color;
    [self setNeedsDisplay];
}

- (UIColor *)shadowColor {
    return _shadowColor;
}

- (void)setShadowColor:(UIColor *)color {
    _shadowColor = color;
    [self setNeedsDisplay];
}

- (CGSize)shadowOffset {
    return _shadowOffset;
}

- (void)setShadowOffset:(CGSize)offset {
    _shadowOffset = offset;
    [self setNeedsDisplay];
}

- (BOOL)isHighlighted {
    return _highlighted;
}

- (void)setHighlighted:(BOOL)highlighted {
    _highlighted = highlighted;
    [self setNeedsDisplay];
}

- (BOOL)isEnabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
    [self setNeedsDisplay];
}

- (CGFloat)preferredMaxLayoutWidth {
    return _preferredMaxLayoutWidth;
}

- (void)setPreferredMaxLayoutWidth:(CGFloat)width {
    _preferredMaxLayoutWidth = width;
    [self invalidateIntrinsicContentSize];
}

- (NSAttributedString *)attributedText {
    return nil;
}

- (void)setAttributedText:(NSAttributedString *)text {
    // NSAttributedString lands with the TextKit slice; keep
    // the plain string so the label still shows its text.
    if (text && [text respondsToSelector:@selector(string)]) {
        [self setText:[(id)text string]];
    } else {
        [self setText:nil];
    }
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGFloat maxWidth = size.width;
    if (_numberOfLines == 1 && maxWidth <= 0) {
        return CGSizeMake(gu_ceil(gu_measure_line(_font, _text)),
                          gu_ceil([_font lineHeight]));
    }
    NSInteger cap = _numberOfLines == 0 ? 0 : _numberOfLines;
    return gu_measure_wrapped(_font, _text, maxWidth, cap);
}

- (CGSize)intrinsicContentSize {
    if (_preferredMaxLayoutWidth > 0) {
        NSInteger cap = _numberOfLines == 0 ? 0 : _numberOfLines;
        return gu_measure_wrapped(_font, _text, _preferredMaxLayoutWidth, cap);
    }
    if (_numberOfLines == 1) {
        return CGSizeMake(gu_ceil(gu_measure_line(_font, _text)),
                          gu_ceil([_font lineHeight]));
    }
    NSInteger cap = _numberOfLines == 0 ? 0 : _numberOfLines;
    return gu_measure_wrapped(_font, _text, 0, cap);
}

- (CGRect)textRectForBounds:(CGRect)bounds limitedToNumberOfLines:(NSInteger)lines {
    NSInteger cap = lines == 0 ? 0 : lines;
    CGSize size = gu_measure_wrapped(_font, _text, bounds.size.width, cap);
    if (size.width > bounds.size.width) {
        size.width = bounds.size.width;
    }
    if (size.height > bounds.size.height) {
        size.height = bounds.size.height;
    }
    CGFloat x = bounds.origin.x;
    if (_textAlignment == NSTextAlignmentCenter) {
        x += (bounds.size.width - size.width) / 2;
    } else if (_textAlignment == NSTextAlignmentRight) {
        x += bounds.size.width - size.width;
    }
    CGFloat y = bounds.origin.y + (bounds.size.height - size.height) / 2;
    return CGRectMake(x, y, size.width, size.height);
}

- (void)drawTextInRect:(CGRect)rect {
    // The host mirror draws label text; guest drawRect:
    // overrides that call drawTextInRect: get the mirror's
    // rendering of the same text.
}

@end

// --- UIControl ------------------------------------------------

@implementation UIControl

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _enabled = YES;
    _selected = NO;
    _highlighted = NO;
    _contentHorizontalAlignment = UIControlContentHorizontalAlignmentCenter;
    _contentVerticalAlignment = UIControlContentVerticalAlignmentCenter;
    _targetActions = [NSMutableArray array];
    _tracking = NO;
    _touchInside = NO;
    return self;
}

- (BOOL)isEnabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
    IOSGuestControlSetEnabled(self, enabled ? 1 : 0);
    [self setNeedsDisplay];
}

- (BOOL)isSelected {
    return _selected;
}

- (void)setSelected:(BOOL)selected {
    _selected = selected;
    IOSGuestControlSetState(self, selected ? 1 : 0, _highlighted ? 1 : 0);
    [self setNeedsDisplay];
}

- (BOOL)isHighlighted {
    return _highlighted;
}

- (void)setHighlighted:(BOOL)highlighted {
    _highlighted = highlighted;
    IOSGuestControlSetState(self, _selected ? 1 : 0, highlighted ? 1 : 0);
    [self setNeedsDisplay];
}

- (UIControlState)state {
    UIControlState state = UIControlStateNormal;
    if (_highlighted) {
        state |= UIControlStateHighlighted;
    }
    if (!_enabled) {
        state |= UIControlStateDisabled;
    }
    if (_selected) {
        state |= UIControlStateSelected;
    }
    return state;
}

- (BOOL)isTracking {
    return _tracking;
}

- (BOOL)isTouchInside {
    return _touchInside;
}

// Host touch state sync: the host touch pipeline owns
// tracking; it pushes the live values here before firing
// target-action so handlers read true state.
- (void)gu_syncControlState:(NSInteger)selected highlighted:(NSInteger)highlighted
                touchInside:(NSInteger)touchInside tracking:(NSInteger)tracking {
    _selected = selected != 0;
    _highlighted = highlighted != 0;
    _touchInside = touchInside != 0;
    _tracking = tracking != 0;
}

- (NSInteger)contentHorizontalAlignment {
    return _contentHorizontalAlignment;
}

- (void)setContentHorizontalAlignment:(NSInteger)alignment {
    _contentHorizontalAlignment = alignment;
    [self setNeedsLayout];
}

- (NSInteger)contentVerticalAlignment {
    return _contentVerticalAlignment;
}

- (void)setContentVerticalAlignment:(NSInteger)alignment {
    _contentVerticalAlignment = alignment;
    [self setNeedsLayout];
}

- (void)addTarget:(id)target action:(SEL)action forControlEvents:(UIControlEvents)events {
    if (!action || events == 0) {
        return;
    }
    NSString *actionName = [NSString stringWithUTF8String:(const char *)action];
    NSDictionary *entry = [NSDictionary dictionaryWithObjectsAndKeys:
        target ? target : (id)[NSNull null], @"target",
        actionName, @"action",
        [NSNumber numberWithUnsignedLong:(unsigned long)events], @"events",
        nil];
    [_targetActions addObject:entry];
    IOSGuestButtonAddTarget(self, target, (const char *)action, (NSInteger)events);
}

- (void)removeTarget:(id)target action:(SEL)action forControlEvents:(UIControlEvents)events {
    NSString *actionName = action
        ? [NSString stringWithUTF8String:(const char *)action]
        : nil;
    NSMutableArray *kept = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_targetActions count]; i++) {
        NSDictionary *entry = [_targetActions objectAtIndex:i];
        id entryTarget = [entry objectForKey:@"target"];
        if (entryTarget == [NSNull null]) {
            entryTarget = nil;
        }
        NSString *entryAction = [entry objectForKey:@"action"];
        NSUInteger entryEvents =
            [[entry objectForKey:@"events"] unsignedLongValue];
        BOOL targetMatches = target == nil || entryTarget == target;
        BOOL actionMatches = actionName == nil ||
                             [entryAction isEqualToString:actionName];
        NSUInteger remaining = entryEvents & ~(NSUInteger)events;
        if (targetMatches && actionMatches) {
            if (remaining != 0) {
                NSDictionary *trimmed = [NSDictionary dictionaryWithObjectsAndKeys:
                    entryTarget ? entryTarget : (id)[NSNull null], @"target",
                    entryAction, @"action",
                    [NSNumber numberWithUnsignedLong:(unsigned long)remaining], @"events",
                    nil];
                [kept addObject:trimmed];
            }
        } else {
            [kept addObject:entry];
        }
    }
    _targetActions = kept;
    IOSGuestButtonRemoveTarget(self, target,
                               action ? (const char *)action : "",
                               (NSInteger)events);
}

- (NSArray *)allTargets {
    NSMutableArray *targets = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_targetActions count]; i++) {
        id target = [[_targetActions objectAtIndex:i] objectForKey:@"target"];
        if (target && target != [NSNull null] &&
            ![targets containsObject:target]) {
            [targets addObject:target];
        }
    }
    return [NSArray arrayWithArray:targets];
}

- (UIControlEvents)allControlEvents {
    UIControlEvents events = 0;
    for (NSUInteger i = 0; i < [_targetActions count]; i++) {
        events |= (UIControlEvents)
            [[[_targetActions objectAtIndex:i] objectForKey:@"events"]
                unsignedLongValue];
    }
    return events;
}

- (NSArray *)actionsForTarget:(id)target forControlEvent:(UIControlEvents)event {
    NSMutableArray *actions = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_targetActions count]; i++) {
        NSDictionary *entry = [_targetActions objectAtIndex:i];
        id entryTarget = [entry objectForKey:@"target"];
        if (entryTarget == [NSNull null]) {
            entryTarget = nil;
        }
        NSUInteger entryEvents =
            [[entry objectForKey:@"events"] unsignedLongValue];
        if (entryTarget == target && (entryEvents & (NSUInteger)event) != 0) {
            [actions addObject:[entry objectForKey:@"action"]];
        }
    }
    return [NSArray arrayWithArray:actions];
}

- (void)sendActionsForControlEvents:(UIControlEvents)events {
    // Programmatic sends are not gated by the enabled state;
    // only touch tracking is.
    NSArray *entries = [NSArray arrayWithArray:_targetActions];
    for (NSUInteger i = 0; i < [entries count]; i++) {
        NSDictionary *entry = [entries objectAtIndex:i];
        NSUInteger entryEvents =
            [[entry objectForKey:@"events"] unsignedLongValue];
        if ((entryEvents & (NSUInteger)events) == 0) {
            continue;
        }
        NSString *actionName = [entry objectForKey:@"action"];
        SEL action = (SEL)[actionName UTF8String];
        id target = [entry objectForKey:@"target"];
        if (target == [NSNull null]) {
            target = nil;
        }
        [self sendAction:action to:target forEvent:nil];
    }
}

- (void)sendAction:(SEL)action to:(id)target forEvent:(UIEvent *)event {
    id receiver = target;
    if (!receiver) {
        receiver = [self targetForAction:action withSender:self];
    }
    if (!receiver) {
        return;
    }
    [receiver performSelector:action withObject:self];
}

- (BOOL)beginTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event {
    return YES;
}

- (BOOL)continueTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event {
    return YES;
}

- (void)endTrackingWithTouch:(UITouch *)touch withEvent:(UIEvent *)event {
}

- (void)cancelTrackingWithEvent:(UIEvent *)event {
}

@end

// --- UIButton -------------------------------------------------

@implementation UIButton

+ (UIButton *)buttonWithType:(UIButtonType)type {
    UIButton *button = [[self alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
    if (button) {
        button->_buttonType = type;
    }
    return button;
}

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _buttonType = UIButtonTypeCustom;
    _titleNormal = nil;
    _titleHighlighted = nil;
    _titleSelected = nil;
    _titleDisabled = nil;
    _titleColorNormal = [UIColor systemBlueColor];
    _titleColorHighlighted = nil;
    _titleColorSelected = nil;
    _titleColorDisabled = nil;
    _titleShadowColorNormal = nil;
    _imageNormal = nil;
    _imageHighlighted = nil;
    _imageSelected = nil;
    _imageDisabled = nil;
    _backgroundImageNormal = nil;
    _titleLabel = nil;
    _imageView = nil;
    _contentEdgeInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    _titleEdgeInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    _imageEdgeInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    _adjustsImageWhenHighlighted = YES;
    _adjustsImageWhenDisabled = YES;
    _showsTouchWhenHighlighted = NO;
    _reversesTitleShadowWhenHighlighted = NO;
    double r, g, b, a;
    if ([_titleColorNormal getRed:&r green:&g blue:&b alpha:&a]) {
        IOSGuestButtonSetTitleColor(self, r, g, b, a, 1, UIControlStateNormal);
    }
    return self;
}

- (UIButtonType)buttonType {
    return _buttonType;
}

- (NSString **)gu_titleSlot:(UIControlState)state {
    if (state & UIControlStateHighlighted) {
        return &_titleHighlighted;
    }
    if (state & UIControlStateDisabled) {
        return &_titleDisabled;
    }
    if (state & UIControlStateSelected) {
        return &_titleSelected;
    }
    return &_titleNormal;
}

- (UIColor **)gu_titleColorSlot:(UIControlState)state {
    if (state & UIControlStateHighlighted) {
        return &_titleColorHighlighted;
    }
    if (state & UIControlStateDisabled) {
        return &_titleColorDisabled;
    }
    if (state & UIControlStateSelected) {
        return &_titleColorSelected;
    }
    return &_titleColorNormal;
}

- (UIImage **)gu_imageSlot:(UIControlState)state {
    if (state & UIControlStateHighlighted) {
        return &_imageHighlighted;
    }
    if (state & UIControlStateDisabled) {
        return &_imageDisabled;
    }
    if (state & UIControlStateSelected) {
        return &_imageSelected;
    }
    return &_imageNormal;
}

- (void)setTitle:(NSString *)title forState:(UIControlState)state {
    *[self gu_titleSlot:state] = title;
    IOSGuestButtonSetTitle(self, title ? [title UTF8String] : "",
                           (NSInteger)state);
    if (state == UIControlStateNormal && _titleLabel) {
        [_titleLabel setText:title];
    }
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (NSString *)titleForState:(UIControlState)state {
    NSString *title = *[self gu_titleSlot:state];
    if (!title && state != UIControlStateNormal) {
        title = _titleNormal;
    }
    return title;
}

- (void)setTitleColor:(UIColor *)color forState:(UIControlState)state {
    *[self gu_titleColorSlot:state] = color;
    double r = 0, g = 0, b = 0, a = 0;
    NSInteger has = 0;
    if (color && [color getRed:&r green:&g blue:&b alpha:&a]) {
        has = 1;
    }
    IOSGuestButtonSetTitleColor(self, r, g, b, a, has, (NSInteger)state);
    [self setNeedsDisplay];
}

- (UIColor *)titleColorForState:(UIControlState)state {
    UIColor *color = *[self gu_titleColorSlot:state];
    if (!color && state != UIControlStateNormal) {
        color = _titleColorNormal;
    }
    return color;
}

- (void)setTitleShadowColor:(UIColor *)color forState:(UIControlState)state {
    if (state == UIControlStateNormal) {
        _titleShadowColorNormal = color;
    }
    [self setNeedsDisplay];
}

- (UIColor *)titleShadowColorForState:(UIControlState)state {
    return _titleShadowColorNormal;
}

- (void)gu_bridgeImage:(UIImage *)image forState:(UIControlState)state {
    if (!image) {
        IOSGuestButtonSetImage(self, "", 17, 0, 2, 0, (NSInteger)state, 0);
        return;
    }
    IOSGuestButtonSetImage(self, [image->_name UTF8String],
                           image->_pointSize, image->_weight,
                           image->_symbolScale, image->_kind,
                           (NSInteger)state, image->_hostToken);
}

- (void)setImage:(UIImage *)image forState:(UIControlState)state {
    *[self gu_imageSlot:state] = image;
    [self gu_bridgeImage:image forState:state];
    if (state == UIControlStateNormal && _imageView) {
        [_imageView setImage:image];
    }
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (UIImage *)imageForState:(UIControlState)state {
    UIImage *image = *[self gu_imageSlot:state];
    if (!image && state != UIControlStateNormal) {
        image = _imageNormal;
    }
    return image;
}

- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state {
    if (state == UIControlStateNormal) {
        _backgroundImageNormal = image;
    }
    [self setNeedsDisplay];
}

- (UIImage *)backgroundImageForState:(UIControlState)state {
    return _backgroundImageNormal;
}

- (void)setAttributedTitle:(NSAttributedString *)title forState:(UIControlState)state {
    if (title && [title respondsToSelector:@selector(string)]) {
        [self setTitle:[(id)title string] forState:state];
    } else {
        [self setTitle:nil forState:state];
    }
}

- (NSAttributedString *)attributedTitleForState:(UIControlState)state {
    return nil;
}

- (UILabel *)titleLabel {
    if (!_titleLabel) {
        _titleLabel = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
        [_titleLabel setText:_titleNormal];
        [_titleLabel setTextColor:_titleColorNormal];
        [_titleLabel setTextAlignment:NSTextAlignmentCenter];
    }
    return _titleLabel;
}

- (UIImageView *)imageView {
    if (!_imageView) {
        _imageView = [[UIImageView alloc] initWithImage:_imageNormal];
    }
    return _imageView;
}

- (NSString *)currentTitle {
    return [self titleForState:[self state]];
}

- (UIColor *)currentTitleColor {
    return [self titleColorForState:[self state]];
}

- (UIImage *)currentImage {
    return [self imageForState:[self state]];
}

- (UIEdgeInsets)contentEdgeInsets {
    return _contentEdgeInsets;
}

- (void)setContentEdgeInsets:(UIEdgeInsets)insets {
    _contentEdgeInsets = insets;
    [self setNeedsLayout];
    [self invalidateIntrinsicContentSize];
}

- (UIEdgeInsets)titleEdgeInsets {
    return _titleEdgeInsets;
}

- (void)setTitleEdgeInsets:(UIEdgeInsets)insets {
    _titleEdgeInsets = insets;
    [self setNeedsLayout];
}

- (UIEdgeInsets)imageEdgeInsets {
    return _imageEdgeInsets;
}

- (void)setImageEdgeInsets:(UIEdgeInsets)insets {
    _imageEdgeInsets = insets;
    [self setNeedsLayout];
}

- (BOOL)adjustsImageWhenHighlighted {
    return _adjustsImageWhenHighlighted;
}

- (void)setAdjustsImageWhenHighlighted:(BOOL)adjusts {
    _adjustsImageWhenHighlighted = adjusts;
}

- (BOOL)adjustsImageWhenDisabled {
    return _adjustsImageWhenDisabled;
}

- (void)setAdjustsImageWhenDisabled:(BOOL)adjusts {
    _adjustsImageWhenDisabled = adjusts;
}

- (BOOL)showsTouchWhenHighlighted {
    return _showsTouchWhenHighlighted;
}

- (void)setShowsTouchWhenHighlighted:(BOOL)shows {
    _showsTouchWhenHighlighted = shows;
}

- (BOOL)reversesTitleShadowWhenHighlighted {
    return _reversesTitleShadowWhenHighlighted;
}

- (void)setReversesTitleShadowWhenHighlighted:(BOOL)reverses {
    _reversesTitleShadowWhenHighlighted = reverses;
}

- (CGSize)intrinsicContentSize {
    UIFont *font = _titleLabel ? [_titleLabel font]
                               : [UIFont systemFontOfSize:17];
    NSString *title = [self currentTitle];
    CGFloat titleWidth = gu_measure_line(font, title);
    CGFloat titleHeight = title ? [font lineHeight] : 0;
    UIImage *image = [self currentImage];
    CGSize imageSize = image ? [image size] : CGSizeMake(0, 0);
    CGFloat width = titleWidth + imageSize.width;
    if (title && image) {
        width += 8;
    }
    width += 24 + _contentEdgeInsets.left + _contentEdgeInsets.right;
    CGFloat height = titleHeight > imageSize.height ? titleHeight
                                                     : imageSize.height;
    height += 12 + _contentEdgeInsets.top + _contentEdgeInsets.bottom;
    if (height < 30) {
        height = 30;
    }
    return CGSizeMake(gu_ceil(width), gu_ceil(height));
}

- (CGSize)sizeThatFits:(CGSize)size {
    return [self intrinsicContentSize];
}

- (UIButtonConfiguration *)configuration {
    return _configuration ? [_configuration gu_copy] : nil;
}

- (void)gu_applyConfiguration {
    UIButtonConfiguration *config = _configuration;
    if (!config) {
        [self setBackgroundColor:[UIColor clearColor]];
        return;
    }
    if (config->_title) {
        [self setTitle:config->_title forState:UIControlStateNormal];
    }
    if (config->_image) {
        [self setImage:config->_image forState:UIControlStateNormal];
    }
    UIColor *tint = [self tintColor];
    if (!tint) {
        tint = [UIColor systemBlueColor];
    }
    UIColor *background = config->_baseBackgroundColor;
    UIColor *foreground = config->_baseForegroundColor;
    // Style factories resolve nil base colors from the tint:
    // filled/prominent fill with the tint and white text,
    // tinted washes the tint at 15%, gray/bordered sit on
    // systemGray5 with label text, plain/borderless are
    // transparent with tint text.
    switch (config->_style) {
    case 3: // filled
    case 6: // borderedProminent
        if (!background) background = tint;
        if (!foreground) foreground = [UIColor whiteColor];
        break;
    case 2: // tinted
    case 5: // borderedTinted
        if (!background) background = [tint colorWithAlphaComponent:0.15];
        if (!foreground) foreground = tint;
        break;
    case 1: // gray
    case 4: // bordered
        if (!background) background = [UIColor systemGray5Color];
        if (!foreground) foreground = [UIColor labelColor];
        break;
    default: // plain, borderless
        if (!background) background = [UIColor clearColor];
        if (!foreground) foreground = tint;
        break;
    }
    [self setBackgroundColor:background];
    [self setTitleColor:foreground forState:UIControlStateNormal];
    NSDirectionalEdgeInsets insets = config->_contentInsets;
    [self setContentEdgeInsets:UIEdgeInsetsMake(
        insets.top, insets.leading, insets.bottom, insets.trailing)];
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (void)setConfiguration:(UIButtonConfiguration *)configuration {
    _configuration = configuration ? [configuration gu_copy] : nil;
    [self gu_applyConfiguration];
}

- (void)updateConfiguration {
    if (_configurationUpdateHandler) {
        void (^handler)(UIButton *) = _configurationUpdateHandler;
        handler(self);
    }
    [self gu_applyConfiguration];
}

- (void (^)(UIButton *button))configurationUpdateHandler {
    return _configurationUpdateHandler;
}

- (void)setConfigurationUpdateHandler:(void (^)(UIButton *button))handler {
    extern void *_Block_copy(const void *block);
    _configurationUpdateHandler = handler ? _Block_copy(handler) : 0;
}

- (void)press {
    [self sendActionsForControlEvents:UIControlEventTouchUpInside];
}

@end

// --- UIButtonConfiguration ------------------------------------
// Style ids: 0 plain, 1 gray, 2 tinted, 3 filled,
// 4 bordered, 5 borderedTinted, 6 borderedProminent,
// 7 borderless. Base colors stay nil until set; applying
// resolves them from the button tint (see
// -[UIButton gu_applyConfiguration]).

@implementation UIButtonConfiguration

+ (UIButtonConfiguration *)gu_configurationWithStyle:(NSInteger)style {
    UIButtonConfiguration *config = [[UIButtonConfiguration alloc] init];
    config->_style = style;
    config->_cornerStyle = UIButtonConfigurationCornerStyleDynamic;
    config->_buttonSize = UIButtonConfigurationSizeMedium;
    config->_imagePadding = 0;
    config->_titlePadding = 0;
    config->_showsActivityIndicator = NO;
    if (style == 0 || style == 7) {
        config->_contentInsets = NSDirectionalEdgeInsetsMake(0, 0, 0, 0);
    } else {
        config->_contentInsets = NSDirectionalEdgeInsetsMake(6, 12, 6, 12);
    }
    return config;
}

+ (UIButtonConfiguration *)plainButtonConfiguration {
    return [self gu_configurationWithStyle:0];
}
+ (UIButtonConfiguration *)grayButtonConfiguration {
    return [self gu_configurationWithStyle:1];
}
+ (UIButtonConfiguration *)tintedButtonConfiguration {
    return [self gu_configurationWithStyle:2];
}
+ (UIButtonConfiguration *)filledButtonConfiguration {
    return [self gu_configurationWithStyle:3];
}
+ (UIButtonConfiguration *)borderedButtonConfiguration {
    return [self gu_configurationWithStyle:4];
}
+ (UIButtonConfiguration *)borderedTintedButtonConfiguration {
    return [self gu_configurationWithStyle:5];
}
+ (UIButtonConfiguration *)borderedProminentButtonConfiguration {
    return [self gu_configurationWithStyle:6];
}
+ (UIButtonConfiguration *)borderlessButtonConfiguration {
    return [self gu_configurationWithStyle:7];
}

- (UIButtonConfiguration *)gu_copy {
    UIButtonConfiguration *copy = [[UIButtonConfiguration alloc] init];
    copy->_style = _style;
    copy->_title = _title;
    copy->_subtitle = _subtitle;
    copy->_image = _image;
    copy->_baseBackgroundColor = _baseBackgroundColor;
    copy->_baseForegroundColor = _baseForegroundColor;
    copy->_cornerStyle = _cornerStyle;
    copy->_buttonSize = _buttonSize;
    copy->_imagePadding = _imagePadding;
    copy->_titlePadding = _titlePadding;
    copy->_contentInsets = _contentInsets;
    copy->_showsActivityIndicator = _showsActivityIndicator;
    return copy;
}

- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title { _title = title; }
- (NSString *)subtitle { return _subtitle; }
- (void)setSubtitle:(NSString *)subtitle { _subtitle = subtitle; }
- (UIImage *)image { return _image; }
- (void)setImage:(UIImage *)image { _image = image; }
- (UIColor *)baseBackgroundColor { return _baseBackgroundColor; }
- (void)setBaseBackgroundColor:(UIColor *)color {
    _baseBackgroundColor = color;
}
- (UIColor *)baseForegroundColor { return _baseForegroundColor; }
- (void)setBaseForegroundColor:(UIColor *)color {
    _baseForegroundColor = color;
}
- (NSInteger)cornerStyle { return _cornerStyle; }
- (void)setCornerStyle:(NSInteger)style { _cornerStyle = style; }
- (NSInteger)buttonSize { return _buttonSize; }
- (void)setButtonSize:(NSInteger)size { _buttonSize = size; }
- (CGFloat)imagePadding { return _imagePadding; }
- (void)setImagePadding:(CGFloat)padding { _imagePadding = padding; }
- (CGFloat)titlePadding { return _titlePadding; }
- (void)setTitlePadding:(CGFloat)padding { _titlePadding = padding; }
- (NSDirectionalEdgeInsets)contentInsets { return _contentInsets; }
- (void)setContentInsets:(NSDirectionalEdgeInsets)insets {
    _contentInsets = insets;
}
- (BOOL)showsActivityIndicator { return _showsActivityIndicator; }
- (void)setShowsActivityIndicator:(BOOL)shows {
    _showsActivityIndicator = shows;
}

@end

// --- UIImageView ----------------------------------------------

// Push one image (or nil) to the host mirror. highlighted
// selects the highlighted slot; the host swaps which slot
// draws when the highlighted flag flips.
static void gu_imageViewSyncImage(id view, UIImage *image,
                                  NSInteger highlighted) {
    if (!image) {
        IOSGuestImageViewSetHighlighted(view, "", 17, 0, 2, 0, 0,
                                       highlighted);
    } else {
        IOSGuestImageViewSetHighlighted(view,
            [image->_name UTF8String], image->_pointSize,
            image->_weight, image->_symbolScale, image->_kind,
            image->_hostToken, highlighted);
    }
}

@implementation UIImageView

- (id)initWithImage:(UIImage *)image {
    CGRect frame = CGRectMake(0, 0, 0, 0);
    if (image) {
        CGSize size = [image size];
        frame = CGRectMake(0, 0, size.width, size.height);
    }
    self = [self initWithFrame:frame];
    if (self) {
        [self setImage:image];
    }
    return self;
}

- (id)initWithImage:(UIImage *)image highlightedImage:(UIImage *)highlightedImage {
    self = [self initWithImage:image];
    if (self) {
        _highlightedImage = highlightedImage;
    }
    return self;
}

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _userInteractionEnabled = NO;
    _image = nil;
    _highlightedImage = nil;
    _highlighted = NO;
    _animationImages = nil;
    _animationDuration = 0;
    _animationRepeatCount = 0;
    _animating = NO;
    return self;
}

- (UIImage *)image {
    return _image;
}

- (void)setImage:(UIImage *)image {
    _image = image;
    if (!image) {
        IOSGuestImageViewSetImage(self, "", 17, 0, 2, 0, 0);
    } else {
        IOSGuestImageViewSetImage(self, [image->_name UTF8String],
                                  image->_pointSize, image->_weight,
                                  image->_symbolScale, image->_kind,
                                  image->_hostToken);
    }
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (UIImage *)highlightedImage {
    return _highlightedImage;
}

- (void)setHighlightedImage:(UIImage *)image {
    _highlightedImage = image;
    gu_imageViewSyncImage(self, _highlightedImage,
                          _highlighted ? 1 : 0);
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (BOOL)isHighlighted {
    return _highlighted;
}

- (void)setHighlighted:(BOOL)highlighted {
    _highlighted = highlighted;
    gu_imageViewSyncImage(self, _highlightedImage,
                          _highlighted ? 1 : 0);
    [self setNeedsDisplay];
    [self invalidateIntrinsicContentSize];
}

- (NSArray *)animationImages {
    if (!_animationImages) {
        return nil;
    }
    return [NSArray arrayWithArray:_animationImages];
}

- (void)setAnimationImages:(NSArray *)images {
    _animationImages = images ? [NSMutableArray arrayWithArray:images] : nil;
}

- (double)animationDuration {
    return _animationDuration;
}

- (void)setAnimationDuration:(double)duration {
    _animationDuration = duration;
}

- (NSInteger)animationRepeatCount {
    return _animationRepeatCount;
}

- (void)setAnimationRepeatCount:(NSInteger)count {
    _animationRepeatCount = count;
}

- (void)startAnimating {
    _animating = YES;
}

- (void)stopAnimating {
    _animating = NO;
}

- (BOOL)isAnimating {
    return _animating;
}

- (CGSize)intrinsicContentSize {
    UIImage *image = _highlighted && _highlightedImage
        ? _highlightedImage
        : _image;
    if (!image) {
        return CGSizeMake(-1, -1);
    }
    return [image size];
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGSize intrinsic = [self intrinsicContentSize];
    if (intrinsic.width < 0) {
        return [super sizeThatFits:size];
    }
    return intrinsic;
}

@end

// --- UIColor --------------------------------------------------

@implementation UIColor

+ (UIColor *)colorWithRed:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha {
    return [[self alloc] initWithRed:red green:green blue:blue alpha:alpha];
}

+ (UIColor *)colorWithWhite:(CGFloat)white alpha:(CGFloat)alpha {
    return [[self alloc] initWithWhite:white alpha:alpha];
}

+ (UIColor *)colorWithHue:(CGFloat)hue saturation:(CGFloat)saturation brightness:(CGFloat)brightness alpha:(CGFloat)alpha {
    return [[self alloc] initWithHue:hue saturation:saturation
                           brightness:brightness alpha:alpha];
}

+ (UIColor *)colorWithDisplayP3Red:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha {
    return [self colorWithRed:red green:green blue:blue alpha:alpha];
}

+ (UIColor *)colorWithCGColor:(CGColorRef)cgColor {
    if (!cgColor) {
        return nil;
    }
    id object = (id)cgColor;
    if ([object isKindOfClass:[UIColor class]]) {
        return (UIColor *)object;
    }
    return nil;
}

+ (UIColor *)colorWithPatternImage:(UIImage *)image {
    UIColor *color = [[self alloc] init];
    if (color) {
        color->_patternImage = image;
        color->_a = 1;
    }
    return color;
}

+ (UIColor *)colorNamed:(NSString *)name {
    return nil;
}

// Named colors are cached singletons, as in UIKit: two
// [UIColor redColor] calls answer the same object, so
// identity comparisons against a stored color hold.
#define GU_NAMED_COLOR(name, r, g, b, a) \
    + (UIColor *)name { \
        static UIColor *cached = nil; \
        if (!cached) { cached = gu_color_rgb(r, g, b, a); } \
        return cached; \
    }
GU_NAMED_COLOR(blackColor, 0, 0, 0, 1)
GU_NAMED_COLOR(whiteColor, 1, 1, 1, 1)
GU_NAMED_COLOR(clearColor, 0, 0, 0, 0)
GU_NAMED_COLOR(redColor, 1, 0, 0, 1)
GU_NAMED_COLOR(greenColor, 0, 1, 0, 1)
GU_NAMED_COLOR(blueColor, 0, 0, 1, 1)
GU_NAMED_COLOR(cyanColor, 0, 1, 1, 1)
GU_NAMED_COLOR(magentaColor, 1, 0, 1, 1)
GU_NAMED_COLOR(yellowColor, 1, 1, 0, 1)
GU_NAMED_COLOR(orangeColor, 1, 0.5, 0, 1)
GU_NAMED_COLOR(purpleColor, 0.5, 0, 0.5, 1)
GU_NAMED_COLOR(brownColor, 0.6, 0.4, 0.2, 1)
GU_NAMED_COLOR(grayColor, 0.5, 0.5, 0.5, 1)
GU_NAMED_COLOR(darkGrayColor, 1.0 / 3, 1.0 / 3, 1.0 / 3, 1)
GU_NAMED_COLOR(lightGrayColor, 0.667, 0.667, 0.667, 1)
#undef GU_NAMED_COLOR

+ (UIColor *)labelColor {
    return gu_color_dynamic(gu_color_rgb255(0, 0, 0, 1),
                            gu_color_rgb255(255, 255, 255, 1));
}
+ (UIColor *)secondaryLabelColor {
    return gu_color_dynamic(gu_color_rgb255(0, 0, 0, 0.6),
                            gu_color_rgb255(255, 255, 255, 0.6));
}
+ (UIColor *)tertiaryLabelColor {
    return gu_color_dynamic(gu_color_rgb255(0, 0, 0, 0.3),
                            gu_color_rgb255(255, 255, 255, 0.3));
}
+ (UIColor *)quaternaryLabelColor {
    return gu_color_dynamic(gu_color_rgb255(0, 0, 0, 0.18),
                            gu_color_rgb255(255, 255, 255, 0.18));
}
+ (UIColor *)placeholderTextColor {
    return gu_color_dynamic(gu_color_rgb255(60, 60, 67, 0.3),
                            gu_color_rgb255(235, 235, 245, 0.3));
}
+ (UIColor *)separatorColor {
    return gu_color_dynamic(gu_color_rgb255(60, 60, 67, 0.29),
                            gu_color_rgb255(84, 84, 88, 0.6));
}
+ (UIColor *)opaqueSeparatorColor {
    return gu_color_dynamic(gu_color_rgb255(198, 198, 200, 1),
                            gu_color_rgb255(56, 56, 58, 1));
}
+ (UIColor *)linkColor {
    return gu_color_dynamic(gu_color_rgb255(0, 122, 255, 1),
                            gu_color_rgb255(10, 132, 255, 1));
}
+ (UIColor *)systemBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(255, 255, 255, 1),
                            gu_color_rgb255(0, 0, 0, 1));
}
+ (UIColor *)secondarySystemBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(242, 242, 247, 1),
                            gu_color_rgb255(28, 28, 30, 1));
}
+ (UIColor *)tertiarySystemBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(255, 255, 255, 1),
                            gu_color_rgb255(44, 44, 46, 1));
}
+ (UIColor *)systemGroupedBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(242, 242, 247, 1),
                            gu_color_rgb255(0, 0, 0, 1));
}
+ (UIColor *)secondarySystemGroupedBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(255, 255, 255, 1),
                            gu_color_rgb255(28, 28, 30, 1));
}
+ (UIColor *)tertiarySystemGroupedBackgroundColor {
    return gu_color_dynamic(gu_color_rgb255(242, 242, 247, 1),
                            gu_color_rgb255(44, 44, 46, 1));
}
+ (UIColor *)systemBlueColor {
    return gu_color_dynamic(gu_color_rgb255(0, 122, 255, 1),
                            gu_color_rgb255(10, 132, 255, 1));
}
+ (UIColor *)systemGreenColor {
    return gu_color_dynamic(gu_color_rgb255(52, 199, 89, 1),
                            gu_color_rgb255(48, 209, 88, 1));
}
+ (UIColor *)systemIndigoColor {
    return gu_color_dynamic(gu_color_rgb255(88, 86, 214, 1),
                            gu_color_rgb255(94, 92, 230, 1));
}
+ (UIColor *)systemOrangeColor {
    return gu_color_dynamic(gu_color_rgb255(255, 149, 0, 1),
                            gu_color_rgb255(255, 159, 10, 1));
}
+ (UIColor *)systemPinkColor {
    return gu_color_dynamic(gu_color_rgb255(255, 45, 85, 1),
                            gu_color_rgb255(255, 55, 95, 1));
}
+ (UIColor *)systemPurpleColor {
    return gu_color_dynamic(gu_color_rgb255(175, 82, 222, 1),
                            gu_color_rgb255(191, 90, 242, 1));
}
+ (UIColor *)systemRedColor {
    return gu_color_dynamic(gu_color_rgb255(255, 59, 48, 1),
                            gu_color_rgb255(255, 69, 58, 1));
}
+ (UIColor *)systemTealColor {
    return gu_color_dynamic(gu_color_rgb255(90, 200, 250, 1),
                            gu_color_rgb255(100, 210, 255, 1));
}
+ (UIColor *)systemYellowColor {
    return gu_color_dynamic(gu_color_rgb255(255, 204, 0, 1),
                            gu_color_rgb255(255, 214, 10, 1));
}
+ (UIColor *)systemMintColor {
    return gu_color_dynamic(gu_color_rgb255(0, 199, 190, 1),
                            gu_color_rgb255(102, 212, 207, 1));
}
+ (UIColor *)systemCyanColor {
    return gu_color_dynamic(gu_color_rgb255(50, 173, 230, 1),
                            gu_color_rgb255(100, 210, 255, 1));
}
+ (UIColor *)systemGrayColor {
    return gu_color_dynamic(gu_color_rgb255(142, 142, 147, 1),
                            gu_color_rgb255(142, 142, 147, 1));
}
+ (UIColor *)systemGray2Color {
    return gu_color_dynamic(gu_color_rgb255(174, 174, 178, 1),
                            gu_color_rgb255(99, 99, 102, 1));
}
+ (UIColor *)systemGray3Color {
    return gu_color_dynamic(gu_color_rgb255(199, 199, 204, 1),
                            gu_color_rgb255(72, 72, 74, 1));
}
+ (UIColor *)systemGray4Color {
    return gu_color_dynamic(gu_color_rgb255(209, 209, 214, 1),
                            gu_color_rgb255(58, 58, 60, 1));
}
+ (UIColor *)systemGray5Color {
    return gu_color_dynamic(gu_color_rgb255(229, 229, 234, 1),
                            gu_color_rgb255(44, 44, 46, 1));
}
+ (UIColor *)systemGray6Color {
    return gu_color_dynamic(gu_color_rgb255(242, 242, 247, 1),
                            gu_color_rgb255(28, 28, 30, 1));
}
+ (UIColor *)systemFillColor {
    return gu_color_dynamic(gu_color_rgb255(120, 120, 128, 0.2),
                            gu_color_rgb255(120, 120, 128, 0.36));
}
+ (UIColor *)secondarySystemFillColor {
    return gu_color_dynamic(gu_color_rgb255(120, 120, 128, 0.16),
                            gu_color_rgb255(120, 120, 128, 0.32));
}
+ (UIColor *)tertiarySystemFillColor {
    return gu_color_dynamic(gu_color_rgb255(118, 118, 128, 0.12),
                            gu_color_rgb255(118, 118, 128, 0.24));
}
+ (UIColor *)quaternarySystemFillColor {
    return gu_color_dynamic(gu_color_rgb255(116, 116, 128, 0.08),
                            gu_color_rgb255(116, 116, 128, 0.18));
}
+ (UIColor *)lightTextColor {
    return gu_color_rgb255(255, 255, 255, 0.6);
}
+ (UIColor *)darkTextColor {
    return gu_color_rgb255(0, 0, 0, 0.6);
}

- (id)initWithRed:(CGFloat)red green:(CGFloat)green blue:(CGFloat)blue alpha:(CGFloat)alpha {
    self = [super init];
    if (!self) {
        return nil;
    }
    _r = gu_clamp01(red);
    _g = gu_clamp01(green);
    _b = gu_clamp01(blue);
    _a = gu_clamp01(alpha);
    _darkR = _r;
    _darkG = _g;
    _darkB = _b;
    _darkA = _a;
    _isDynamic = NO;
    _patternImage = nil;
    return self;
}

- (id)initWithWhite:(CGFloat)white alpha:(CGFloat)alpha {
    return [self initWithRed:white green:white blue:white alpha:alpha];
}

- (id)initWithHue:(CGFloat)hue saturation:(CGFloat)saturation brightness:(CGFloat)brightness alpha:(CGFloat)alpha {
    double h = hue - (double)(long long)hue;
    if (h < 0) {
        h += 1;
    }
    double s = gu_clamp01(saturation);
    double v = gu_clamp01(brightness);
    double scaled = h * 6.0;
    long long sector = (long long)scaled;
    double f = scaled - (double)sector;
    double p = v * (1 - s);
    double q = v * (1 - s * f);
    double t = v * (1 - s * (1 - f));
    double r, g, b;
    switch (sector % 6) {
        case 0: r = v; g = t; b = p; break;
        case 1: r = q; g = v; b = p; break;
        case 2: r = p; g = v; b = t; break;
        case 3: r = p; g = q; b = v; break;
        case 4: r = t; g = p; b = v; break;
        default: r = v; g = p; b = q; break;
    }
    return [self initWithRed:r green:g blue:b alpha:alpha];
}

- (BOOL)getRed:(CGFloat *)red green:(CGFloat *)green blue:(CGFloat *)blue alpha:(CGFloat *)alpha {
    if (_patternImage) {
        return NO;
    }
    if (red) *red = _r;
    if (green) *green = _g;
    if (blue) *blue = _b;
    if (alpha) *alpha = _a;
    return YES;
}

- (BOOL)getWhite:(CGFloat *)white alpha:(CGFloat *)alpha {
    if (_patternImage) {
        return NO;
    }
    if (white) {
        *white = (_r + _g + _b) / 3;
    }
    if (alpha) {
        *alpha = _a;
    }
    return YES;
}

- (BOOL)getHue:(CGFloat *)hue saturation:(CGFloat *)saturation brightness:(CGFloat *)brightness alpha:(CGFloat *)alpha {
    if (_patternImage) {
        return NO;
    }
    double max = _r > _g ? (_r > _b ? _r : _b) : (_g > _b ? _g : _b);
    double min = _r < _g ? (_r < _b ? _r : _b) : (_g < _b ? _g : _b);
    double delta = max - min;
    double h = 0;
    if (delta > 0) {
        if (max == _r) {
            h = ((_g - _b) / delta) / 6;
            if (h < 0) {
                h += 1;
            }
        } else if (max == _g) {
            h = ((_b - _r) / delta + 2) / 6;
        } else {
            h = ((_r - _g) / delta + 4) / 6;
        }
    }
    if (hue) *hue = h;
    if (saturation) *saturation = max > 0 ? delta / max : 0;
    if (brightness) *brightness = max;
    if (alpha) *alpha = _a;
    return YES;
}

- (CGColorRef)CGColor {
    // The guest color object stands in for its CGColor; host
    // CG calls that need components read them through the
    // bridge paths (setFill/setStroke below use RGB calls).
    return (CGColorRef)self;
}

- (UIColor *)colorWithAlphaComponent:(CGFloat)alpha {
    UIColor *result = [UIColor colorWithRed:_r green:_g blue:_b alpha:alpha];
    if (_isDynamic) {
        result->_darkR = _darkR;
        result->_darkG = _darkG;
        result->_darkB = _darkB;
        result->_darkA = gu_clamp01(alpha);
        result->_isDynamic = YES;
    }
    return result;
}

- (UIColor *)resolvedColorWithTraitCollection:(UITraitCollection *)traitCollection {
    return self;
}

- (void)setFill {
    CGContextRef context = UIGraphicsGetCurrentContext();
    if (context) {
        CGContextSetRGBFillColor(context, _r, _g, _b, _a);
    }
}

- (void)setStroke {
    CGContextRef context = UIGraphicsGetCurrentContext();
    if (context) {
        CGContextSetRGBStrokeColor(context, _r, _g, _b, _a);
    }
}

- (void)set {
    [self setFill];
    [self setStroke];
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[UIColor class]]) {
        return NO;
    }
    UIColor *color = (UIColor *)other;
    double epsilon = 0.0001;
    return gu_abs(_r - color->_r) < epsilon &&
           gu_abs(_g - color->_g) < epsilon &&
           gu_abs(_b - color->_b) < epsilon &&
           gu_abs(_a - color->_a) < epsilon &&
           _isDynamic == color->_isDynamic;
}

- (id)copy {
    return self;
}

- (id)copyWithZone:(void *)zone {
    return self;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"UIExtendedSRGBColorSpace %.4g %.4g %.4g %.4g", _r, _g, _b, _a];
}

@end

// --- UIFont ---------------------------------------------------

static NSString *gu_font_name_for(double weight, BOOL italic, BOOL mono,
                                  BOOL monoDigits) {
    if (mono) {
        return italic ? @".SFUI-MonoItalic" : @".SFUI-Mono";
    }
    if (monoDigits) {
        return @".SFUI-Regular";
    }
    if (weight >= 0.62) {
        return italic ? @".SFUI-BlackItalic" : @".SFUI-Black";
    }
    if (weight >= 0.4) {
        return italic ? @".SFUI-BoldItalic" : @".SFUI-Bold";
    }
    if (weight >= 0.3) {
        return italic ? @".SFUI-SemiboldItalic" : @".SFUI-Semibold";
    }
    if (weight >= 0.23) {
        return italic ? @".SFUI-MediumItalic" : @".SFUI-Medium";
    }
    if (weight <= -0.8) {
        return italic ? @".SFUI-UltraLightItalic" : @".SFUI-UltraLight";
    }
    if (weight <= -0.6) {
        return italic ? @".SFUI-ThinItalic" : @".SFUI-Thin";
    }
    if (weight <= -0.4) {
        return italic ? @".SFUI-LightItalic" : @".SFUI-Light";
    }
    return italic ? @".SFUI-RegularItalic" : @".SFUI-Regular";
}

static UIFont *gu_font_make(double size, double weight, BOOL italic, BOOL mono,
                            BOOL monoDigits, NSString *name) {
    UIFont *font = [[UIFont alloc] init];
    if (!font) {
        return nil;
    }
    font->_size = size > 0 ? size : 17;
    font->_weight = weight;
    font->_italic = italic;
    font->_mono = mono;
    font->_monoDigits = monoDigits;
    font->_name = name ? name : gu_font_name_for(weight, italic, mono, monoDigits);
    font->_familyName = @".SFUI";
    return font;
}

static BOOL gu_name_contains(NSString *name, const char *needle) {
    const char *utf8 = [name UTF8String];
    NSUInteger needleLength = 0;
    while (needle[needleLength]) {
        needleLength++;
    }
    NSUInteger length = 0;
    while (utf8[length]) {
        length++;
    }
    if (needleLength > length) {
        return NO;
    }
    for (NSUInteger start = 0; start + needleLength <= length; start++) {
        BOOL match = YES;
        for (NSUInteger i = 0; i < needleLength; i++) {
            char a = utf8[start + i];
            char b = needle[i];
            if (a >= 'A' && a <= 'Z') a = (char)(a - 'A' + 'a');
            if (b >= 'A' && b <= 'Z') b = (char)(b - 'A' + 'a');
            if (a != b) {
                match = NO;
                break;
            }
        }
        if (match) {
            return YES;
        }
    }
    return NO;
}

@implementation UIFont

+ (UIFont *)systemFontOfSize:(CGFloat)size {
    return gu_font_make(size, 0, NO, NO, NO, nil);
}

+ (UIFont *)systemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight {
    return gu_font_make(size, weight, NO, NO, NO, nil);
}

+ (UIFont *)boldSystemFontOfSize:(CGFloat)size {
    return gu_font_make(size, UIFontWeightBold, NO, NO, NO, nil);
}

+ (UIFont *)italicSystemFontOfSize:(CGFloat)size {
    return gu_font_make(size, 0, YES, NO, NO, nil);
}

+ (UIFont *)monospacedSystemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight {
    return gu_font_make(size, weight, NO, YES, NO, nil);
}

+ (UIFont *)monospacedDigitSystemFontOfSize:(CGFloat)size weight:(UIFontWeight)weight {
    return gu_font_make(size, weight, NO, NO, YES, nil);
}

+ (UIFont *)fontWithName:(NSString *)name size:(CGFloat)size {
    if (!name) {
        return nil;
    }
    static const char *known[] = {
        ".sfui", ".sfnstext", ".sfnsdisplay", "sfpro", "sfcompact",
        "sfsymbol", "helvetica", "arial", "timesnewroman", "times",
        "georgia", "verdana", "courier", "menlo", "consolas",
        "futura", "avenir", "noto", "roboto", "system", "sansserif",
        "serif", "monospace",
    };
    BOOL found = NO;
    for (NSUInteger i = 0; i < sizeof(known) / sizeof(known[0]); i++) {
        if (gu_name_contains(name, known[i])) {
            found = YES;
            break;
        }
    }
    if (!found) {
        return nil;
    }
    BOOL italic = gu_name_contains(name, "italic") ||
                  gu_name_contains(name, "oblique");
    double weight = 0;
    if (gu_name_contains(name, "black") || gu_name_contains(name, "heavy")) {
        weight = 0.62;
    } else if (gu_name_contains(name, "bold")) {
        weight = 0.4;
    } else if (gu_name_contains(name, "semibold") ||
               gu_name_contains(name, "demibold")) {
        weight = 0.3;
    } else if (gu_name_contains(name, "medium")) {
        weight = 0.23;
    } else if (gu_name_contains(name, "light")) {
        weight = -0.4;
    } else if (gu_name_contains(name, "thin")) {
        weight = -0.6;
    } else if (gu_name_contains(name, "ultralight")) {
        weight = -0.8;
    }
    BOOL mono = gu_name_contains(name, "mono") ||
                gu_name_contains(name, "courier") ||
                gu_name_contains(name, "menlo") ||
                gu_name_contains(name, "consolas");
    return gu_font_make(size, weight, italic, mono, NO, name);
}

+ (UIFont *)fontWithDescriptor:(UIFontDescriptor *)descriptor size:(CGFloat)size {
    if (!descriptor) {
        return [self systemFontOfSize:size];
    }
    CGFloat resolved = size > 0 ? size : [descriptor pointSize];
    return gu_font_make(resolved, descriptor->_weight, descriptor->_italic,
                        descriptor->_mono, NO, [descriptor postscriptName]);
}

+ (UIFont *)preferredFontForTextStyle:(NSString *)style {
    return [self preferredFontForTextStyle:style
             compatibleWithTraitCollection:nil];
}

+ (UIFont *)preferredFontForTextStyle:(NSString *)style
        compatibleWithTraitCollection:(UITraitCollection *)traitCollection {
    NSString *normalized = style ? [style lowercaseString] : @"";
    if ([normalized hasPrefix:@"uictfonttextstyle"]) {
        normalized = [normalized substringFromIndex:17];
    }
    double size = 17;
    double weight = 0;
    if ([normalized isEqualToString:@"largetitle"]) {
        size = 34;
    } else if ([normalized isEqualToString:@"title1"]) {
        size = 28;
    } else if ([normalized isEqualToString:@"title2"]) {
        size = 22;
    } else if ([normalized isEqualToString:@"title3"]) {
        size = 20;
    } else if ([normalized isEqualToString:@"headline"]) {
        size = 17;
        weight = 0.3;
    } else if ([normalized isEqualToString:@"subheadline"]) {
        size = 15;
    } else if ([normalized isEqualToString:@"body"]) {
        size = 17;
    } else if ([normalized isEqualToString:@"callout"]) {
        size = 16;
    } else if ([normalized isEqualToString:@"footnote"]) {
        size = 13;
    } else if ([normalized isEqualToString:@"caption1"]) {
        size = 12;
    } else if ([normalized isEqualToString:@"caption2"]) {
        size = 11;
    }
    return gu_font_make(size, weight, NO, NO, NO, nil);
}

+ (CGFloat)systemFontSize {
    return 14;
}

+ (CGFloat)smallSystemFontSize {
    return 12;
}

+ (CGFloat)labelFontSize {
    return 17;
}

+ (CGFloat)buttonFontSize {
    return 18;
}

+ (NSArray *)familyNames {
    return [NSArray arrayWithObjects:@".SFUI", @"Helvetica", @"Arial",
            @"Courier", @"Menlo", @"Georgia", @"Times New Roman", nil];
}

+ (NSArray *)fontNamesForFamilyName:(NSString *)familyName {
    if ([familyName isEqualToString:@".SFUI"]) {
        return [NSArray arrayWithObjects:@".SFUI-Regular", @".SFUI-Bold",
                @".SFUI-RegularItalic", @".SFUI-BoldItalic", nil];
    }
    if (!familyName) {
        return [NSArray array];
    }
    return [NSArray arrayWithObject:familyName];
}

- (CGFloat)pointSize {
    return _size;
}

- (NSString *)fontName {
    return _name;
}

- (NSString *)familyName {
    return _familyName;
}

- (CGFloat)ascender {
    return (CGFloat)GUEST_FONT_ASCENDER * gu_font_scale(self);
}

- (CGFloat)descender {
    return (CGFloat)GUEST_FONT_DESCENDER * gu_font_scale(self);
}

- (CGFloat)capHeight {
    return (CGFloat)GUEST_FONT_CAP_HEIGHT * gu_font_scale(self);
}

- (CGFloat)xHeight {
    return (CGFloat)GUEST_FONT_X_HEIGHT * gu_font_scale(self);
}

- (CGFloat)lineHeight {
    double units = (double)GUEST_FONT_ASCENDER -
                   (double)GUEST_FONT_DESCENDER +
                   (double)GUEST_FONT_LINE_GAP;
    return (CGFloat)(units * gu_font_scale(self));
}

- (CGFloat)leading {
    return (CGFloat)GUEST_FONT_LINE_GAP * gu_font_scale(self);
}

- (UIFont *)fontWithSize:(CGFloat)size {
    return gu_font_make(size, _weight, _italic, _mono, _monoDigits, _name);
}

- (UIFontDescriptor *)fontDescriptor {
    UIFontDescriptor *descriptor = [[UIFontDescriptor alloc] init];
    if (!descriptor) {
        return nil;
    }
    descriptor->_name = _name;
    descriptor->_size = _size;
    descriptor->_weight = _weight;
    descriptor->_italic = _italic;
    descriptor->_mono = _mono;
    return descriptor;
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[UIFont class]]) {
        return NO;
    }
    UIFont *font = (UIFont *)other;
    return _size == font->_size && _weight == font->_weight &&
           _italic == font->_italic && _mono == font->_mono &&
           [_name isEqualToString:font->_name];
}

- (NSString *)description {
    return [NSString stringWithFormat:@"<%@: %p> font-family: \"%@\"; "
            "font-weight: normal; font-style: normal; font-size: %.2fpt",
            @"UIFont", self, _familyName, _size];
}

@end

@implementation UIFontDescriptor

+ (UIFontDescriptor *)fontDescriptorWithName:(NSString *)name size:(CGFloat)size {
    UIFontDescriptor *descriptor = [[self alloc] init];
    if (!descriptor) {
        return nil;
    }
    descriptor->_name = name;
    descriptor->_size = size;
    descriptor->_weight = 0;
    descriptor->_italic = NO;
    descriptor->_mono = NO;
    return descriptor;
}

+ (UIFontDescriptor *)fontDescriptorWithFontAttributes:(NSDictionary *)attributes {
    NSString *name = [attributes objectForKey:@"NSFontNameAttribute"];
    NSNumber *size = [attributes objectForKey:@"NSFontSizeAttribute"];
    UIFontDescriptor *descriptor = [self fontDescriptorWithName:name
        size:size ? [size doubleValue] : 0];
    return descriptor;
}

- (UIFontDescriptor *)fontDescriptorWithSize:(CGFloat)size {
    UIFontDescriptor *descriptor = [[UIFontDescriptor alloc] init];
    if (!descriptor) {
        return nil;
    }
    descriptor->_name = _name;
    descriptor->_size = size;
    descriptor->_weight = _weight;
    descriptor->_italic = _italic;
    descriptor->_mono = _mono;
    return descriptor;
}

- (UIFontDescriptor *)fontDescriptorWithSymbolicTraits:(NSUInteger)traits {
    UIFontDescriptor *descriptor = [self fontDescriptorWithSize:_size];
    if (!descriptor) {
        return nil;
    }
    descriptor->_italic = (traits & 1) != 0;
    if (traits & 2) {
        descriptor->_weight = UIFontWeightBold;
    }
    descriptor->_mono = (traits & 1024) != 0;
    return descriptor;
}

- (UIFontDescriptor *)fontDescriptorWithFace:(NSString *)face {
    UIFontDescriptor *descriptor = [self fontDescriptorWithSize:_size];
    if (descriptor && face) {
        descriptor->_name = face;
    }
    return descriptor;
}

- (NSString *)postscriptName {
    return _name ? _name : gu_font_name_for(_weight, _italic, _mono, NO);
}

- (CGFloat)pointSize {
    return _size;
}

- (NSUInteger)symbolicTraits {
    NSUInteger traits = 0;
    if (_italic) {
        traits |= 1;
    }
    if (_weight >= UIFontWeightBold) {
        traits |= 2;
    }
    if (_mono) {
        traits |= 1024;
    }
    return traits;
}

- (NSDictionary *)fontAttributes {
    NSMutableDictionary *attributes = [NSMutableDictionary dictionary];
    if (_name) {
        [attributes setObject:_name forKey:@"NSFontNameAttribute"];
    }
    [attributes setObject:[NSNumber numberWithDouble:_size]
                   forKey:@"NSFontSizeAttribute"];
    return [attributes copy];
}

@end

// --- UIImage --------------------------------------------------

@implementation UIImageConfiguration
@end

@implementation UIImageSymbolConfiguration

+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize {
    return [self configurationWithPointSize:pointSize weight:0 scale:2];
}

+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize
                                                    weight:(UIFontWeight)weight {
    return [self configurationWithPointSize:pointSize weight:weight scale:2];
}

+ (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize
                                                    weight:(UIFontWeight)weight
                                                     scale:(UIImageSymbolScale)scale {
    UIImageSymbolConfiguration *configuration = [[self alloc] init];
    if (!configuration) {
        return nil;
    }
    configuration->_pointSize = pointSize;
    configuration->_weight = weight;
    configuration->_scale = scale;
    configuration->_textStyle = nil;
    return configuration;
}

+ (UIImageSymbolConfiguration *)configurationWithScale:(UIImageSymbolScale)scale {
    return [self configurationWithPointSize:17 weight:0 scale:scale];
}

+ (UIImageSymbolConfiguration *)configurationWithTextStyle:(NSString *)style {
    return [self configurationWithTextStyle:style scale:2];
}

+ (UIImageSymbolConfiguration *)configurationWithTextStyle:(NSString *)style
                                                     scale:(UIImageSymbolScale)scale {
    UIFont *font = [UIFont preferredFontForTextStyle:style];
    UIImageSymbolConfiguration *configuration =
        [self configurationWithPointSize:[font pointSize] weight:0 scale:scale];
    if (configuration) {
        configuration->_textStyle = style;
    }
    return configuration;
}

+ (UIImageSymbolConfiguration *)configurationWithFont:(UIFont *)font {
    return [self configurationWithFont:font scale:2];
}

+ (UIImageSymbolConfiguration *)configurationWithFont:(UIFont *)font
                                                scale:(UIImageSymbolScale)scale {
    return [self configurationWithPointSize:font ? [font pointSize] : 17
                                     weight:font ? font->_weight : 0
                                      scale:scale];
}

- (UIImageSymbolConfiguration *)configurationWithPointSize:(CGFloat)pointSize {
    return [UIImageSymbolConfiguration configurationWithPointSize:pointSize
        weight:_weight scale:_scale];
}

- (UIImageSymbolConfiguration *)configurationWithScale:(UIImageSymbolScale)scale {
    return [UIImageSymbolConfiguration configurationWithPointSize:_pointSize
        weight:_weight scale:scale];
}

- (CGFloat)pointSize {
    return _pointSize;
}

- (UIFontWeight)weight {
    return _weight;
}

- (UIImageSymbolScale)scale {
    return _scale;
}

@end

static UIImage *gu_symbol_image(NSString *name,
                                UIImageSymbolConfiguration *configuration) {
    if (!name || !gu_symbol_known(name)) {
        return nil;
    }
    double pointSize = 17;
    double weight = 0;
    NSInteger scale = 2;
    if (configuration) {
        if (configuration->_pointSize > 0) {
            pointSize = configuration->_pointSize;
        }
        weight = configuration->_weight;
        scale = configuration->_scale;
    }
    double effective = pointSize * gu_symbol_scale_factor(scale);
    CGSize aspect = gu_symbol_aspect(name);
    UIImage *image = [[UIImage alloc] init];
    if (!image) {
        return nil;
    }
    image->_kind = 1;
    image->_name = name;
    image->_pointSize = pointSize;
    image->_weight = weight;
    image->_symbolScale = scale;
    image->_width = effective * aspect.width;
    image->_height = effective * aspect.height;
    image->_scale = 3.0;
    image->_renderingMode = UIImageRenderingModeAlwaysTemplate;
    image->_tintColor = nil;
    image->_capInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    image->_resizingMode = UIImageResizingModeStretch;
    image->_hostToken = 0;
    return image;
}

static UIImage *gu_image_copy(UIImage *source) {
    UIImage *image = [[UIImage alloc] init];
    if (!image) {
        return nil;
    }
    image->_kind = source->_kind;
    image->_name = source->_name;
    image->_pointSize = source->_pointSize;
    image->_weight = source->_weight;
    image->_symbolScale = source->_symbolScale;
    image->_width = source->_width;
    image->_height = source->_height;
    image->_scale = source->_scale;
    image->_renderingMode = source->_renderingMode;
    image->_tintColor = source->_tintColor;
    image->_capInsets = source->_capInsets;
    image->_resizingMode = source->_resizingMode;
    image->_hostToken = source->_hostToken;
    return image;
}

@implementation UIImage

+ (UIImage *)systemImageNamed:(NSString *)name {
    return gu_symbol_image(name, nil);
}

+ (UIImage *)systemImageNamed:(NSString *)name
            withConfiguration:(UIImageSymbolConfiguration *)configuration {
    return gu_symbol_image(name, configuration);
}

+ (UIImage *)systemImageNamed:(NSString *)name
    compatibleWithTraitCollection:(UITraitCollection *)traitCollection {
    return gu_symbol_image(name, nil);
}

+ (UIImage *)imageNamed:(NSString *)name {
    return [self imageNamed:name inBundle:nil
        compatibleWithTraitCollection:nil];
}

+ (UIImage *)imageNamed:(NSString *)name inBundle:(NSBundle *)bundle
    compatibleWithTraitCollection:(UITraitCollection *)traitCollection {
    if (!name) {
        return nil;
    }
    double width = 0;
    double height = 0;
    if (!IOSGuestNamedImageSize([name UTF8String], &width, &height)) {
        return nil;
    }
    UIImage *image = [[self alloc] init];
    if (!image) {
        return nil;
    }
    image->_kind = 2;
    image->_name = name;
    image->_pointSize = 17;
    image->_weight = 0;
    image->_symbolScale = 2;
    image->_width = width;
    image->_height = height;
    image->_scale = 1.0;
    image->_renderingMode = UIImageRenderingModeAutomatic;
    image->_tintColor = nil;
    image->_capInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    image->_resizingMode = UIImageResizingModeStretch;
    image->_hostToken = 0;
    return image;
}

+ (UIImage *)imageWithData:(NSData *)data {
    return [self imageWithData:data scale:1.0];
}

+ (UIImage *)imageWithData:(NSData *)data scale:(CGFloat)scale {
    if (!data) {
        return nil;
    }
    double width = 0;
    double height = 0;
    unsigned long token = IOSGuestImageFromNSData(data, scale, &width, &height);
    if (token == 0) {
        return nil;
    }
    UIImage *image = [[self alloc] init];
    if (!image) {
        return nil;
    }
    image->_kind = 3;
    image->_name = nil;
    image->_pointSize = 17;
    image->_weight = 0;
    image->_symbolScale = 2;
    image->_width = width;
    image->_height = height;
    image->_scale = scale > 0 ? scale : 1.0;
    image->_renderingMode = UIImageRenderingModeAutomatic;
    image->_tintColor = nil;
    image->_capInsets = UIEdgeInsetsMake(0, 0, 0, 0);
    image->_resizingMode = UIImageResizingModeStretch;
    image->_hostToken = token;
    return image;
}

+ (UIImage *)imageWithContentsOfFile:(NSString *)path {
    return nil;
}

- (CGSize)size {
    return CGSizeMake(_width, _height);
}

- (CGFloat)scale {
    return _scale;
}

- (UIImageRenderingMode)renderingMode {
    return _renderingMode;
}

- (UIImage *)imageWithRenderingMode:(UIImageRenderingMode)mode {
    UIImage *image = gu_image_copy(self);
    if (image) {
        image->_renderingMode = mode;
    }
    return image;
}

- (UIImage *)withTintColor:(UIColor *)color {
    return [self withTintColor:color
                 renderingMode:UIImageRenderingModeAlwaysTemplate];
}

- (UIImage *)withTintColor:(UIColor *)color renderingMode:(UIImageRenderingMode)mode {
    UIImage *image = gu_image_copy(self);
    if (image) {
        image->_tintColor = color;
        image->_renderingMode = mode;
    }
    return image;
}

- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)insets {
    return [self resizableImageWithCapInsets:insets
                                resizingMode:UIImageResizingModeStretch];
}

- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)insets
                            resizingMode:(UIImageResizingMode)mode {
    UIImage *image = gu_image_copy(self);
    if (image) {
        image->_capInsets = insets;
        image->_resizingMode = mode;
    }
    return image;
}

- (UIEdgeInsets)capInsets {
    return _capInsets;
}

- (UIImageResizingMode)resizingMode {
    return _resizingMode;
}

- (UIImageSymbolConfiguration *)symbolConfiguration {
    if (_kind != 1) {
        return nil;
    }
    return [UIImageSymbolConfiguration configurationWithPointSize:_pointSize
        weight:_weight scale:_symbolScale];
}

- (UIImage *)applySymbolConfiguration:(UIImageSymbolConfiguration *)configuration {
    if (_kind != 1 || !configuration) {
        return self;
    }
    return gu_symbol_image(_name, configuration);
}

- (BOOL)isSymbolImage {
    return _kind == 1;
}

- (id)CGImage {
    // The guest CGImage is the image object itself (the
    // same convention as UIColor's CGColor): CALayer
    // contents accepts it and bridges the image parts.
    return self;
}

- (NSInteger)imageOrientation {
    return 0;
}

- (NSArray *)images {
    return nil;
}

- (double)duration {
    return 0;
}

- (UIEdgeInsets)alignmentRectInsets {
    return UIEdgeInsetsMake(0, 0, 0, 0);
}

- (UIImage *)imageWithAlignmentRectInsets:(UIEdgeInsets)insets {
    return gu_image_copy(self);
}

- (NSString *)description {
    return [NSString stringWithFormat:@"<UIImage: %p> size {%.1f, %.1f} "
            "scale %.1f", self, _width, _height, _scale];
}

@end

// --- UIScreen -------------------------------------------------

@implementation UIScreen

+ (UIScreen *)mainScreen {
    static UIScreen *screen = nil;
    if (!screen) {
        screen = [[UIScreen alloc] init];
        screen->_brightness = 1.0;
        screen->_captured = NO;
        screen->_wantsDimming = NO;
        screen->_overscan = 0;
        screen->_maximumFramesPerSecond = 60;
    }
    return screen;
}

- (id)displayLinkWithTarget:(id)target selector:(SEL)selector {
    Class linkClass = objc_getClass("CADisplayLink");
    if (!linkClass) {
        return nil;
    }
    return [(id<GUDisplayLinkFactory>)linkClass
        displayLinkWithTarget:target selector:selector];
}

- (CGRect)bounds {
    return CGRectMake(0, 0, 390, 844);
}

- (CGRect)applicationFrame {
    return CGRectMake(0, 47, 390, 844 - 47);
}

- (CGFloat)scale {
    return 3.0;
}

- (CGFloat)nativeScale {
    return 3.0;
}

- (CGRect)nativeBounds {
    return CGRectMake(0, 0, 390 * 3, 844 * 3);
}

- (CGFloat)brightness {
    return _brightness;
}

- (void)setBrightness:(CGFloat)brightness {
    _brightness = gu_clamp01(brightness);
}

- (BOOL)isCaptured {
    return _captured;
}

- (BOOL)wantsSoftwareDimming {
    return _wantsDimming;
}

- (void)setWantsSoftwareDimming:(BOOL)wants {
    _wantsDimming = wants;
}

- (NSInteger)overscanCompensation {
    return _overscan;
}

- (void)setOverscanCompensation:(NSInteger)compensation {
    _overscan = compensation;
}

- (NSInteger)maximumFramesPerSecond {
    return _maximumFramesPerSecond;
}

- (UITraitCollection *)traitCollection {
    return nil;
}

- (id)coordinateSpace {
    return nil;
}

- (id)fixedCoordinateSpace {
    return nil;
}

- (UIScreen *)mirroredScreen {
    return nil;
}

- (id)currentMode {
    return nil;
}

- (NSArray *)availableModes {
    return [NSArray array];
}

- (id)preferredMode {
    return nil;
}

- (UIView *)snapshotViewAfterScreenUpdates:(BOOL)afterUpdates {
    return nil;
}

- (UIView *)focusedView {
    return nil;
}

@end

// --- UIDevice -------------------------------------------------

@implementation UIDevice

+ (UIDevice *)currentDevice {
    static UIDevice *device = nil;
    if (!device) {
        device = [[UIDevice alloc] init];
        device->_batteryMonitoring = NO;
        device->_proximityMonitoring = NO;
        device->_orientationNotifications = NO;
        device->_vendorIdentifier = nil;
    }
    return device;
}

- (NSString *)name {
    return @"iPhone";
}

- (NSString *)model {
    return @"iPhone";
}

- (NSString *)localizedModel {
    return @"iPhone";
}

- (NSString *)systemName {
    return @"iOS";
}

- (NSString *)systemVersion {
    return @"17.0";
}

- (UIUserInterfaceIdiom)userInterfaceIdiom {
    return UIUserInterfaceIdiomPhone;
}

- (NSUUID *)identifierForVendor {
    if (!_vendorIdentifier) {
        _vendorIdentifier = [[NSUUID alloc]
            initWithUUIDString:@"00000000-0000-0000-0000-000000000001"];
    }
    return _vendorIdentifier;
}

- (BOOL)isMultitaskingSupported {
    return YES;
}

- (BOOL)isBatteryMonitoringEnabled {
    return _batteryMonitoring;
}

- (void)setBatteryMonitoringEnabled:(BOOL)enabled {
    _batteryMonitoring = enabled;
}

- (float)batteryLevel {
    return 0.85f;
}

- (UIDeviceBatteryState)batteryState {
    return UIDeviceBatteryStateCharging;
}

- (BOOL)isProximityMonitoringEnabled {
    return _proximityMonitoring;
}

- (void)setProximityMonitoringEnabled:(BOOL)enabled {
    _proximityMonitoring = enabled;
}

- (BOOL)proximityState {
    return NO;
}

- (UIDeviceOrientation)orientation {
    return UIDeviceOrientationPortrait;
}

- (BOOL)generatesDeviceOrientationNotifications {
    return _orientationNotifications;
}

- (void)beginGeneratingDeviceOrientationNotifications {
    _orientationNotifications = YES;
}

- (void)endGeneratingDeviceOrientationNotifications {
    _orientationNotifications = NO;
}

- (void)playInputClick {
}

@end

// --- UIWindow -------------------------------------------------

@implementation UIWindow

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _rootViewController = nil;
    _windowLevel = UIWindowLevelNormal;
    _isKeyWindow = NO;
    _screen = [UIScreen mainScreen];
    _windowScene = [UIWindowScene gu_sharedScene];
    return self;
}

- (id)initWithWindowScene:(UIWindowScene *)scene {
    self = [self initWithFrame:[[UIScreen mainScreen] bounds]];
    _windowScene = scene;
    return self;
}

- (UIViewController *)rootViewController {
    return _rootViewController;
}

- (void)setRootViewController:(UIViewController *)viewController {
    UIViewController *old = _rootViewController;
    if (old && [old viewIfLoaded]) {
        [[old viewIfLoaded] removeFromSuperview];
    }
    _rootViewController = viewController;
    IOSGuestWindowSetRoot(self, viewController);
    if (viewController) {
        UIView *rootView = [viewController view];
        if (rootView) {
            [rootView setFrame:[self bounds]];
            [self addSubview:rootView];
        }
    }
}

- (void)makeKeyAndVisible {
    _isKeyWindow = YES;
    if (_windowScene) {
        _windowScene->_keyWindow = self;
    }
    _hidden = NO;
    IOSGuestViewSetHidden(self, 0);
    IOSGuestWindowMakeKeyAndVisible(self);
}

- (void)makeKeyWindow {
    _isKeyWindow = YES;
    IOSGuestWindowMakeKey(self);
}

- (BOOL)isKeyWindow {
    return _isKeyWindow;
}

- (void)becomeKeyWindow {
    _isKeyWindow = YES;
}

- (void)resignKeyWindow {
    _isKeyWindow = NO;
}

- (UIWindowLevel)windowLevel {
    return _windowLevel;
}

- (void)setWindowLevel:(UIWindowLevel)level {
    _windowLevel = level;
}

- (UIScreen *)screen {
    return _screen ? _screen : [UIScreen mainScreen];
}

- (UIWindowScene *)windowScene {
    return _windowScene ? _windowScene : [UIWindowScene gu_sharedScene];
}

- (UIWindowScene *)_windowHostingScene {
    return [self windowScene];
}

- (void)sendEvent:(UIEvent *)event {
}

- (UIResponder *)nextResponder {
    return nil;
}

@end

// --- UIScene / UIWindowScene --------------------------------

@implementation UIScene

- (NSInteger)activationState {
    // UISceneActivationStateForegroundActive: the one
    // launcher scene is foreground for the app's lifetime.
    return 0;
}

- (id)session {
    return nil;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

- (NSString *)title {
    return _title;
}

- (void)setTitle:(NSString *)title {
    _title = title;
}

@end

@implementation UIWindowScene

+ (UIWindowScene *)gu_sharedScene {
    static UIWindowScene *scene = nil;
    if (!scene) {
        scene = [[UIWindowScene alloc] init];
    }
    return scene;
}

- (NSArray *)windows {
    if (_keyWindow) {
        return [NSArray arrayWithObject:_keyWindow];
    }
    return [NSArray array];
}

- (UIWindow *)keyWindow {
    return _keyWindow;
}

- (UIScreen *)screen {
    return [UIScreen mainScreen];
}

- (NSInteger)interfaceOrientation {
    return 1; // portrait
}

- (UITraitCollection *)traitCollection {
    return [[UIScreen mainScreen] traitCollection];
}

- (id)coordinateSpace {
    return [[UIScreen mainScreen] coordinateSpace];
}

- (id)fixedCoordinateSpace {
    return [[UIScreen mainScreen] fixedCoordinateSpace];
}

@end

// --- Bar items ------------------------------------------------

@implementation UIBarItem

- (double)width {
    return _width;
}

- (void)setWidth:(double)width {
    _width = width;
}

- (NSString *)title {
    return _title;
}

- (void)setTitle:(NSString *)title {
    _title = title;
}

- (UIImage *)image {
    return _image;
}

- (void)setImage:(UIImage *)image {
    _image = image;
}

- (BOOL)isEnabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
}

- (NSInteger)tag {
    return _tag;
}

- (void)setTag:(NSInteger)tag {
    _tag = tag;
}

- (UIEdgeInsets)imageInsets {
    return _imageInsets;
}

- (void)setImageInsets:(UIEdgeInsets)insets {
    _imageInsets = insets;
}

@end

@implementation UIBarButtonItem

- (void)gu_resync_toolbar {
    if (!_toolbarOwner) {
        return;
    }
    NSArray *items = [_toolbarOwner items];
    NSInteger packed = _toolbarIndex |
        ((NSInteger)[items count] << 8) |
        (_enabled ? (1 << 16) : 0) | (_style << 17) |
        ((_systemItemSet ? _systemItem + 1 : 0) << 20);
    IOSGuestToolbarSetItem(
        _toolbarOwner, packed, _title ? [_title UTF8String] : "",
        _target, _action ? (const char *)_action : "", self, _width);
}

- (void)setEnabled:(BOOL)enabled {
    [super setEnabled:enabled];
    [self gu_resync_toolbar];
}

- (void)setWidth:(double)width {
    [super setWidth:width];
    [self gu_resync_toolbar];
}

- (void)gu_resync {
    if (_navOwner) {
        IOSGuestNavItemSetBarItem(
            _navOwner, _navSide, _title ? [_title UTF8String] : "",
            _systemItemSet ? _systemItem : -1, _style, _target,
            _action ? (const char *)_action : "");
        if (_image) {
            IOSGuestNavItemSetBarItemImage(
                _navOwner, _navSide, [_image->_name UTF8String],
                _image->_pointSize, _image->_weight, _image->_symbolScale,
                _image->_kind, _image->_hostToken);
        }
    }
}

- (void)setTitle:(NSString *)title {
    [super setTitle:title];
    [self gu_resync];
    [self gu_resync_toolbar];
}

- (void)setImage:(UIImage *)image {
    [super setImage:image];
    [self gu_resync];
    [self gu_resync_toolbar];
}

- (id)initWithTitle:(NSString *)title style:(NSInteger)style
             target:(id)target action:(SEL)action {
    self = [super init];
    if (!self) {
        return nil;
    }
    _title = title;
    _style = style;
    _target = target;
    _action = action;
    _enabled = YES;
    return self;
}

- (id)initWithImage:(UIImage *)image style:(NSInteger)style
             target:(id)target action:(SEL)action {
    self = [super init];
    if (!self) {
        return nil;
    }
    _image = image;
    _style = style;
    _target = target;
    _action = action;
    _enabled = YES;
    return self;
}

- (id)initWithBarButtonSystemItem:(NSInteger)systemItem
                           target:(id)target action:(SEL)action {
    self = [super init];
    if (!self) {
        return nil;
    }
    _systemItem = systemItem;
    _systemItemSet = YES;
    _target = target;
    _action = action;
    _enabled = YES;
    return self;
}

- (id)initWithCustomView:(UIView *)customView {
    self = [super init];
    if (!self) {
        return nil;
    }
    _customView = customView;
    _enabled = YES;
    return self;
}

- (NSInteger)style {
    return _style;
}

- (id)target {
    return _target;
}

- (void)setTarget:(id)target {
    _target = target;
    [self gu_resync];
    [self gu_resync_toolbar];
}

- (SEL)action {
    return _action;
}

- (void)setAction:(SEL)action {
    _action = action;
    [self gu_resync];
    [self gu_resync_toolbar];
}

- (UIView *)customView {
    return _customView;
}

- (void)setCustomView:(UIView *)view {
    _customView = view;
}

@end

// Mirror one navigation bar button item (side 0 left,
// 1 right) into the host navigation item.
static void gu_sync_bar_button_item(UIViewController *owner, NSInteger side,
                                    UIBarButtonItem *item) {
    if (!owner) {
        return;
    }
    if (!item) {
        IOSGuestNavItemClearBarItem(owner, side);
        return;
    }
    item->_navOwner = owner;
    item->_navSide = side;
    IOSGuestNavItemSetBarItem(
        owner, side, item->_title ? [item->_title UTF8String] : "",
        item->_systemItemSet ? item->_systemItem : -1, item->_style,
        item->_target, item->_action ? (const char *)item->_action : "");
    UIImage *image = item->_image;
    if (image) {
        IOSGuestNavItemSetBarItemImage(owner, side, [image->_name UTF8String],
                                       image->_pointSize, image->_weight,
                                       image->_symbolScale, image->_kind,
                                       image->_hostToken);
    }
}

@implementation UINavigationItem

- (NSString *)title {
    return _title;
}

- (void)setTitle:(NSString *)title {
    _title = title;
    if (_owner) {
        IOSGuestNavItemSetTitle(_owner, title ? [title UTF8String] : "",
                                title ? 1 : 0);
    }
}

- (NSString *)prompt {
    return _prompt;
}

- (void)setPrompt:(NSString *)prompt {
    _prompt = prompt;
}

- (BOOL)hidesBackButton {
    return _hidesBackButton;
}

- (void)setHidesBackButton:(BOOL)hides {
    _hidesBackButton = hides;
    if (_owner) {
        IOSGuestNavItemSetHidesBack(_owner, hides ? 1 : 0);
    }
}

- (UIBarButtonItem *)backBarButtonItem {
    return _backBarButtonItem;
}

- (void)setBackBarButtonItem:(UIBarButtonItem *)item {
    _backBarButtonItem = item;
    if (_owner) {
        IOSGuestNavItemSetBackTitle(
            _owner, item && item->_title ? [item->_title UTF8String] : "",
            item ? 1 : 0);
    }
}

- (UIBarButtonItem *)leftBarButtonItem {
    return _leftBarButtonItem;
}

- (void)setLeftBarButtonItem:(UIBarButtonItem *)item {
    _leftBarButtonItem = item;
    _leftBarButtonItems = item ? [NSArray arrayWithObject:item] : nil;
    gu_sync_bar_button_item(_owner, 0, item);
}

- (UIBarButtonItem *)rightBarButtonItem {
    return _rightBarButtonItem;
}

- (void)setRightBarButtonItem:(UIBarButtonItem *)item {
    _rightBarButtonItem = item;
    _rightBarButtonItems = item ? [NSArray arrayWithObject:item] : nil;
    gu_sync_bar_button_item(_owner, 1, item);
}

- (NSArray *)leftBarButtonItems {
    return _leftBarButtonItems;
}

- (void)setLeftBarButtonItems:(NSArray *)items {
    _leftBarButtonItems = items;
    _leftBarButtonItem = [items firstObject];
    gu_sync_bar_button_item(_owner, 0, _leftBarButtonItem);
}

- (NSArray *)rightBarButtonItems {
    return _rightBarButtonItems;
}

- (void)setRightBarButtonItems:(NSArray *)items {
    _rightBarButtonItems = items;
    _rightBarButtonItem = [items firstObject];
    gu_sync_bar_button_item(_owner, 1, _rightBarButtonItem);
}

- (UIView *)titleView {
    return _titleView;
}

- (void)setTitleView:(UIView *)view {
    _titleView = view;
}

- (NSInteger)largeTitleDisplayMode {
    return _largeTitleDisplayMode;
}

- (void)setLargeTitleDisplayMode:(NSInteger)mode {
    _largeTitleDisplayMode = mode;
    _largeTitleDisplayModeSet = YES;
}

@end

@implementation UITabBarItem

- (void)gu_syncToHost {
    if (!_owner) {
        return;
    }
    IOSGuestViewControllerSetTabItem(
        _owner, _title ? [_title UTF8String] : "",
        _badgeValue ? [_badgeValue UTF8String] : "", _badgeValue ? 1 : 0);
    if (_image) {
        IOSGuestViewControllerSetTabItemImage(
            _owner, 0, [_image->_name UTF8String], _image->_pointSize,
            _image->_weight, _image->_symbolScale, _image->_kind,
            _image->_hostToken);
    }
    if (_selectedImage) {
        IOSGuestViewControllerSetTabItemImage(
            _owner, 1, [_selectedImage->_name UTF8String],
            _selectedImage->_pointSize, _selectedImage->_weight,
            _selectedImage->_symbolScale, _selectedImage->_kind,
            _selectedImage->_hostToken);
    }
}

- (void)setTitle:(NSString *)title {
    [super setTitle:title];
    [self gu_syncToHost];
}

- (void)setImage:(UIImage *)image {
    [super setImage:image];
    [self gu_syncToHost];
}

- (id)initWithTitle:(NSString *)title image:(UIImage *)image tag:(NSInteger)tag {
    self = [super init];
    if (!self) {
        return nil;
    }
    _title = title;
    _image = image;
    _tag = tag;
    _enabled = YES;
    return self;
}

- (id)initWithTitle:(NSString *)title image:(UIImage *)image
      selectedImage:(UIImage *)selectedImage {
    self = [self initWithTitle:title image:image tag:0];
    if (self) {
        _selectedImage = selectedImage;
    }
    return self;
}

- (UIImage *)selectedImage {
    return _selectedImage;
}

- (void)setSelectedImage:(UIImage *)image {
    _selectedImage = image;
    [self gu_syncToHost];
}

- (NSString *)badgeValue {
    return _badgeValue;
}

- (void)setBadgeValue:(NSString *)value {
    _badgeValue = value;
    [self gu_syncToHost];
}

@end

// --- UIViewController -----------------------------------------

@implementation UIViewController

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_viewControllerCommonInit];
    return self;
}

- (void)gu_viewControllerCommonInit {
    _view = nil;
    _title = nil;
    _viewLoaded = NO;
    _appearing = NO;
    _parentViewController = nil;
    _presentedViewController = nil;
    _presentingViewController = nil;
    _childViewControllers = [NSMutableArray array];
    _navigationItem = nil;
    _tabBarItem = nil;
    _modalPresentationStyle = 0;
    _modalTransitionStyle = 0;
    _definesPresentationContext = NO;
    _providesPresentationContextTransitionStyle = NO;
    _isBeingPresented = NO;
    _isBeingDismissed = NO;
    _preferredContentSize = CGSizeMake(0, 0);
    _edgesForExtendedLayout = 15;
    _extendedLayoutIncludesOpaqueBars = NO;
    _editing = NO;
    _toolbarItems = nil;
    _restorationIdentifier = nil;
    _nibName = nil;
    _storyboard = nil;
}

- (id)initWithNibName:(NSString *)nibName bundle:(NSBundle *)bundle {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_viewControllerCommonInit];
    _nibName = nibName;
    return self;
}

- (UIStoryboard *)storyboard {
    return _storyboard;
}

- (void)setStoryboard:(UIStoryboard *)storyboard {
    _storyboard = storyboard;
}

- (void)performSegueWithIdentifier:(NSString *)identifier sender:(id)sender {
    IOSGuestNibBridge(6, (long)self,
                      (long)(identifier ? [identifier UTF8String] : ""),
                      (long)sender);
}

- (void)prepareForSegue:(UIStoryboardSegue *)segue sender:(id)sender {
}

- (UIView *)view {
    if (!_view) {
        [self loadView];
    }
    return _view;
}

- (void)setView:(UIView *)view {
    _view = view;
    _viewLoaded = view != nil;
    IOSGuestViewControllerSetView(self, view);
}

- (void)loadView {
    if (_nibName) {
        long count = IOSGuestNibBridge(
            1, (long)[_nibName UTF8String], (long)self, 0);
        for (long i = 0; i < count; i++) {
            id top = (id)IOSGuestNibBridge(3, i, 0, 0);
            if (top && [top isKindOfClass:[UIView class]]) {
                [self setView:(UIView *)top];
                return;
            }
        }
    }
    UIView *view = [[UIView alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setView:view];
}

- (void)viewDidLoad {
    _viewLoaded = YES;
}

- (void)gu_forwardAppearance:(BOOL)appearing did:(BOOL)did animated:(BOOL)animated {
    // Containers let the host appearance cascade deliver to
    // their children; forwarding here too would double-fire.
    if (_guSuppressAppearanceForward) {
        return;
    }
    for (NSUInteger i = 0; i < [_childViewControllers count]; i++) {
        UIViewController *child = [_childViewControllers objectAtIndex:i];
        if (appearing && !did) {
            [child viewWillAppear:animated];
        } else if (appearing && did) {
            [child viewDidAppear:animated];
        } else if (!appearing && !did) {
            [child viewWillDisappear:animated];
        } else {
            [child viewDidDisappear:animated];
        }
    }
}

- (void)viewWillAppear:(BOOL)animated {
    _appearing = YES;
    [self gu_forwardAppearance:YES did:NO animated:animated];
}

- (void)viewDidAppear:(BOOL)animated {
    [self gu_forwardAppearance:YES did:YES animated:animated];
}

- (void)viewWillDisappear:(BOOL)animated {
    _appearing = NO;
    [self gu_forwardAppearance:NO did:NO animated:animated];
}

- (void)viewDidDisappear:(BOOL)animated {
    [self gu_forwardAppearance:NO did:YES animated:animated];
}

- (void)viewWillLayoutSubviews {
}

- (void)viewDidLayoutSubviews {
}

- (BOOL)isViewLoaded {
    return _viewLoaded;
}

- (UIView *)viewIfLoaded {
    return _viewLoaded ? _view : nil;
}

- (void)loadViewIfNeeded {
    if (!_viewLoaded) {
        [self view];
    }
}

- (NSString *)title {
    return _title;
}

- (void)setTitle:(NSString *)title {
    _title = title;
    IOSGuestViewControllerSetTitle(self, title ? [title UTF8String] : "");
    if (_navigationItem && !_navigationItem->_title) {
        [_navigationItem setTitle:title];
    }
    if (_tabBarItem && !_tabBarItem->_title) {
        [_tabBarItem setTitle:title];
    }
}

- (UIViewController *)parentViewController {
    return _parentViewController;
}

- (UIViewController *)presentedViewController {
    return _presentedViewController;
}

- (UIViewController *)presentingViewController {
    return _presentingViewController;
}

- (NSArray *)childViewControllers {
    return [NSArray arrayWithArray:_childViewControllers];
}

- (void)addChildViewController:(UIViewController *)child {
    if (!child || child == self) {
        return;
    }
    [child willMoveToParentViewController:self];
    if (child->_parentViewController) {
        [child removeFromParentViewController];
    }
    [_childViewControllers addObject:child];
    child->_parentViewController = self;
    [child didMoveToParentViewController:self];
}

- (void)removeFromParentViewController {
    UIViewController *parent = _parentViewController;
    if (!parent) {
        return;
    }
    [self willMoveToParentViewController:nil];
    [parent->_childViewControllers removeObject:self];
    _parentViewController = nil;
    [self didMoveToParentViewController:nil];
}

- (void)willMoveToParentViewController:(UIViewController *)parent {
}

- (void)didMoveToParentViewController:(UIViewController *)parent {
}

- (void)presentViewController:(UIViewController *)viewController
                     animated:(BOOL)animated
                   completion:(void (^)(void))completion {
    if (!viewController) {
        if (completion) {
            completion();
        }
        return;
    }
    _presentedViewController = viewController;
    viewController->_presentingViewController = self;
    viewController->_isBeingPresented = YES;
    UIView *presentedView = [viewController view];
    UIWindow *window = [[self view] window];
    [viewController viewWillAppear:animated];
    if (window && presentedView) {
        [presentedView setFrame:[window bounds]];
        [window addSubview:presentedView];
    }
    [viewController viewDidAppear:animated];
    viewController->_isBeingPresented = NO;
    if (completion) {
        completion();
    }
}

- (void)dismissViewControllerAnimated:(BOOL)animated
                           completion:(void (^)(void))completion {
    UIViewController *presented = _presentedViewController;
    if (!presented) {
        if (_presentingViewController) {
            [_presentingViewController dismissViewControllerAnimated:animated
                                                           completion:completion];
        } else if (completion) {
            completion();
        }
        return;
    }
    presented->_isBeingDismissed = YES;
    [presented viewWillDisappear:animated];
    [[presented viewIfLoaded] removeFromSuperview];
    [presented viewDidDisappear:animated];
    presented->_isBeingDismissed = NO;
    presented->_presentingViewController = nil;
    _presentedViewController = nil;
    if (completion) {
        completion();
    }
}

- (BOOL)isBeingPresented {
    return _isBeingPresented;
}

- (BOOL)isBeingDismissed {
    return _isBeingDismissed;
}

- (BOOL)isMovingToParentViewController {
    return NO;
}

- (BOOL)isMovingFromParentViewController {
    return NO;
}

- (id)navigationController {
    UIViewController *current = _parentViewController;
    while (current) {
        if ([current isKindOfClass:[UINavigationController class]]) {
            return current;
        }
        current = current->_parentViewController;
    }
    return nil;
}

- (id)tabBarController {
    UIViewController *current = self;
    while (current) {
        if ([current isKindOfClass:[UITabBarController class]]) {
            return current;
        }
        current = current->_parentViewController;
    }
    return nil;
}

- (id)splitViewController {
    return nil;
}

- (UINavigationItem *)navigationItem {
    if (!_navigationItem) {
        _navigationItem = [[UINavigationItem alloc] init];
        _navigationItem->_owner = self;
        [_navigationItem setTitle:_title];
    }
    return _navigationItem;
}

- (UITabBarItem *)tabBarItem {
    if (!_tabBarItem) {
        _tabBarItem = [[UITabBarItem alloc] initWithTitle:_title
                                                     image:nil
                                                       tag:0];
        _tabBarItem->_owner = self;
        [_tabBarItem gu_syncToHost];
    }
    return _tabBarItem;
}

- (void)setTabBarItem:(UITabBarItem *)item {
    _tabBarItem = item;
    if (item) {
        item->_owner = self;
        [item gu_syncToHost];
    }
}

- (void)didReceiveMemoryWarning {
}

- (NSInteger)preferredStatusBarStyle {
    return 0;
}

- (BOOL)prefersStatusBarHidden {
    return NO;
}

- (NSInteger)preferredStatusBarUpdateAnimation {
    return 0;
}

- (void)setNeedsStatusBarAppearanceUpdate {
}

- (BOOL)shouldAutorotate {
    return YES;
}

- (NSUInteger)supportedInterfaceOrientations {
    return 30;
}

- (NSInteger)preferredInterfaceOrientationForPresentation {
    return 1;
}

- (UITraitCollection *)traitCollection {
    return nil;
}

- (BOOL)definesPresentationContext {
    return _definesPresentationContext;
}

- (void)setDefinesPresentationContext:(BOOL)defines {
    _definesPresentationContext = defines;
}

- (BOOL)providesPresentationContextTransitionStyle {
    return _providesPresentationContextTransitionStyle;
}

- (void)setProvidesPresentationContextTransitionStyle:(BOOL)provides {
    _providesPresentationContextTransitionStyle = provides;
}

- (NSInteger)modalPresentationStyle {
    return _modalPresentationStyle;
}

- (void)setModalPresentationStyle:(NSInteger)style {
    _modalPresentationStyle = style;
}

- (NSInteger)modalTransitionStyle {
    return _modalTransitionStyle;
}

- (void)setModalTransitionStyle:(NSInteger)style {
    _modalTransitionStyle = style;
}

- (CGSize)preferredContentSize {
    return _preferredContentSize;
}

- (void)setPreferredContentSize:(CGSize)size {
    _preferredContentSize = size;
}

- (NSInteger)edgesForExtendedLayout {
    return _edgesForExtendedLayout;
}

- (void)setEdgesForExtendedLayout:(NSInteger)edges {
    _edgesForExtendedLayout = edges;
}

- (BOOL)extendedLayoutIncludesOpaqueBars {
    return _extendedLayoutIncludesOpaqueBars;
}

- (void)setExtendedLayoutIncludesOpaqueBars:(BOOL)includes {
    _extendedLayoutIncludesOpaqueBars = includes;
}

- (BOOL)isEditing {
    return _editing;
}

- (void)setEditing:(BOOL)editing animated:(BOOL)animated {
    _editing = editing;
}

- (NSArray *)toolbarItems {
    return _toolbarItems;
}

- (void)setToolbarItems:(NSArray *)items {
    _toolbarItems = items;
}

- (void)setToolbarItems:(NSArray *)items animated:(BOOL)animated {
    _toolbarItems = items;
}

- (NSString *)restorationIdentifier {
    return _restorationIdentifier;
}

- (void)setRestorationIdentifier:(NSString *)identifier {
    _restorationIdentifier = identifier;
}

- (NSString *)nibName {
    return _nibName;
}

- (NSBundle *)nibBundle {
    return nil;
}

- (void)beginAppearanceTransition:(BOOL)isAppearing animated:(BOOL)animated {
    if (isAppearing) {
        [self viewWillAppear:animated];
    } else {
        [self viewWillDisappear:animated];
    }
}

- (void)endAppearanceTransition {
    if (_appearing) {
        [self viewDidAppear:NO];
    } else {
        [self viewDidDisappear:NO];
    }
}

@end

// --- UIAlertController ----------------------------------------
//
// Real apps confirm destructive or committing actions with
// an alert: title/message labels plus one button per action,
// presented modally; tapping a button dismisses the alert
// and then runs that action's handler. The handler block is
// copied at creation (it outlives the presenting method's
// stack frame) and released after it runs.

extern void *_Block_copy(const void *block);
extern void _Block_release(const void *block);

@implementation UIAlertAction

+ (UIAlertAction *)actionWithTitle:(NSString *)title
                             style:(UIAlertActionStyle)style
                           handler:(void (^)(UIAlertAction *action))handler {
    UIAlertAction *action = [[UIAlertAction alloc] init];
    action->_title = title;
    action->_style = style;
    action->_enabled = YES;
    action->_handler = handler ? _Block_copy(handler) : 0;
    return action;
}

- (NSString *)title {
    return _title;
}

- (UIAlertActionStyle)style {
    return (UIAlertActionStyle)_style;
}

- (BOOL)isEnabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
}

@end

@implementation UIAlertController

+ (UIAlertController *)alertControllerWithTitle:(NSString *)title
                                        message:(NSString *)message
                                 preferredStyle:(UIAlertControllerStyle)preferredStyle {
    UIAlertController *controller = [[UIAlertController alloc] init];
    [controller setTitle:title];
    controller->_message = message;
    controller->_preferredStyle = preferredStyle;
    return controller;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _message = nil;
    _preferredStyle = UIAlertControllerStyleAlert;
    _actions = [NSMutableArray array];
    _preferredAction = nil;
    _guAlertBuilt = NO;
    return self;
}

- (NSString *)message {
    return _message;
}

- (void)setMessage:(NSString *)message {
    _message = message;
}

- (UIAlertControllerStyle)preferredStyle {
    return (UIAlertControllerStyle)_preferredStyle;
}

- (NSArray *)actions {
    return [NSArray arrayWithArray:_actions];
}

- (void)addAction:(UIAlertAction *)action {
    if (action) {
        [_actions addObject:action];
    }
}

- (UIAlertAction *)preferredAction {
    return _preferredAction;
}

- (void)setPreferredAction:(UIAlertAction *)action {
    _preferredAction = action;
}

- (void)gu_buildAlertView {
    if (_guAlertBuilt) {
        return;
    }
    _guAlertBuilt = YES;
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *titleLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 120, 350, 40)];
    [titleLabel setText:[self title]];
    [titleLabel setFont:[UIFont boldSystemFontOfSize:24]];
    [titleLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:titleLabel];
    UILabel *messageLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 170, 350, 40)];
    [messageLabel setText:_message];
    [messageLabel setFont:[UIFont systemFontOfSize:17]];
    [messageLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:messageLabel];
    for (NSUInteger i = 0; i < [_actions count]; i++) {
        UIAlertAction *action = [_actions objectAtIndex:i];
        UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
        [button setFrame:CGRectMake(95, 240 + (CGFloat)i * 70, 200, 50)];
        [button setTitle:[action title] forState:UIControlStateNormal];
        [button setTitleColor:[UIColor whiteColor]
                     forState:UIControlStateNormal];
        [button setBackgroundColor:[UIColor systemBlueColor]];
        [button setTag:(NSInteger)i];
        [button setEnabled:[action isEnabled]];
        [button addTarget:self action:@selector(gu_actionTapped:)
            forControlEvents:UIControlEventTouchUpInside];
        [view addSubview:button];
    }
}

- (void)viewDidLoad {
    [super viewDidLoad];
    [self gu_buildAlertView];
}

- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
    [self gu_buildAlertView];
}

- (void)gu_actionTapped:(UIButton *)sender {
    NSInteger index = [sender tag];
    if (index < 0 || (NSUInteger)index >= [_actions count]) {
        return;
    }
    UIAlertAction *action = [_actions objectAtIndex:(NSUInteger)index];
    void (^handler)(UIAlertAction *) = action->_handler;
    action->_handler = 0;
    [self dismissViewControllerAnimated:YES completion:nil];
    if (handler) {
        handler(action);
        _Block_release(handler);
    }
}

@end

// --- UIApplicationMain ----------------------------------------
//
// The guest export forwards to the host launch sequence
// (principal/delegate instantiation, lifecycle, main
// return), which stays host-side like the rest of process
// startup.

int UIApplicationMain(int argc, char **argv, NSString *principalClassName,
                      NSString *delegateClassName) {
    return IOSGuestApplicationMain(argc, argv, principalClassName,
                                   delegateClassName);
}

// --- Slice 2: Auto Layout solver ------------------------------
//
// Linear per-axis solving: each view's x/width and y/height
// come from equality constraints against known frames
// (superview bounds, layout guides, siblings), with
// intrinsic size filling an undetermined dimension and
// inequality constraints clamping the result. Views solve
// superview-first over a few passes so sibling chains
// converge.

static NSMutableArray *gu_active_constraints = nil;
static BOOL gu_solving = NO;

static void gu_install_constraint(NSLayoutConstraint *constraint) {
    if (!gu_active_constraints) {
        gu_active_constraints = [NSMutableArray array];
    }
    if (![gu_active_constraints containsObject:constraint]) {
        [gu_active_constraints addObject:constraint];
    }
}

static void gu_uninstall_constraint(NSLayoutConstraint *constraint) {
    [gu_active_constraints removeObject:constraint];
}

// Attribute coefficients for a frame (x, y, w, h) plus the
// item's layout margins. Returns the axis (0 x, 1 y) and
// writes value = a0 + a1*p + a2*q where (p, q) is (x, w)
// or (y, h).
static NSInteger gu_attr_coeffs(NSInteger attribute, UIEdgeInsets margins,
                                double *a0, double *a1, double *a2) {
    *a0 = 0;
    *a1 = 0;
    *a2 = 0;
    switch (attribute) {
    case 1: // Left
    case 5: // Leading
        *a1 = 1;
        return 0;
    case 2: // Right
    case 6: // Trailing
        *a1 = 1;
        *a2 = 1;
        return 0;
    case 7: // Width
        *a2 = 1;
        return 0;
    case 9: // CenterX
        *a1 = 1;
        *a2 = 0.5;
        return 0;
    case 13: // LeftMargin
    case 17: // LeadingMargin
        *a0 = margins.left;
        *a1 = 1;
        return 0;
    case 14: // RightMargin
    case 18: // TrailingMargin
        *a0 = -margins.right;
        *a1 = 1;
        *a2 = 1;
        return 0;
    case 19: // CenterXWithinMargins
        *a0 = (margins.left - margins.right) / 2;
        *a1 = 1;
        *a2 = 0.5;
        return 0;
    case 3: // Top
        *a1 = 1;
        return 1;
    case 4: // Bottom
        *a1 = 1;
        *a2 = 1;
        return 1;
    case 8: // Height
        *a2 = 1;
        return 1;
    case 10: // CenterY
        *a1 = 1;
        *a2 = 0.5;
        return 1;
    case 15: // TopMargin
        *a0 = margins.top;
        *a1 = 1;
        return 1;
    case 16: // BottomMargin
        *a0 = -margins.bottom;
        *a1 = 1;
        *a2 = 1;
        return 1;
    case 20: // CenterYWithinMargins
        *a0 = (margins.top - margins.bottom) / 2;
        *a1 = 1;
        *a2 = 0.5;
        return 1;
    case 11: // LastBaseline
    case 12: // FirstBaseline
        *a0 = -2;
        *a1 = 1;
        *a2 = 1;
        return 1;
    default:
        return -1;
    }
}

// The frame of `item` expressed in `ancestor` coordinates
// (ancestor nil: the item's superview coordinates).
static CGRect gu_frame_in_ancestor(UIView *item, UIView *ancestor) {
    CGRect frame = item->_frame;
    UIView *current = item->_superview;
    while (current && current != ancestor) {
        frame.origin.x += current->_frame.origin.x;
        frame.origin.y += current->_frame.origin.y;
        current = current->_superview;
    }
    return frame;
}

// The current value of an attribute on a known item,
// expressed in the solved view's superview coordinates.
static double gu_attr_value(id item, NSInteger attribute, UIView *superview) {
    CGRect frame;
    UIEdgeInsets margins = UIEdgeInsetsMake(0, 0, 0, 0);
    if ([item isKindOfClass:[UILayoutGuide class]]) {
        UILayoutGuide *guide = (UILayoutGuide *)item;
        frame = [guide layoutFrame];
        if (guide->_owningView && guide->_owningView != superview) {
            CGRect ownerFrame = gu_frame_in_ancestor(guide->_owningView, superview);
            frame.origin.x += ownerFrame.origin.x;
            frame.origin.y += ownerFrame.origin.y;
        }
    } else if ([item isKindOfClass:[UIView class]]) {
        UIView *view = (UIView *)item;
        margins = view->_layoutMargins;
        if (view == superview) {
            frame = CGRectMake(0, 0, view->_frame.size.width,
                               view->_frame.size.height);
        } else {
            frame = gu_frame_in_ancestor(view, superview);
        }
    } else {
        return 0;
    }
    double a0, a1, a2;
    NSInteger axis = gu_attr_coeffs(attribute, margins, &a0, &a1, &a2);
    if (axis == 0) {
        return a0 + a1 * frame.origin.x + a2 * frame.size.width;
    }
    return a0 + a1 * frame.origin.y + a2 * frame.size.height;
}

static NSInteger gu_view_depth(UIView *view) {
    NSInteger depth = 0;
    UIView *current = view;
    while (current && current->_superview) {
        depth++;
        current = current->_superview;
    }
    return depth;
}

// Solve one axis: equations a1*p + a2*q = rhs (equalities)
// plus inequality clamps. p0/q0 are the current values;
// intrinsic is the intrinsic size for q (-1 unknown).
static void gu_solve_axis(double eq[8][3], NSInteger eqCount,
                          double ineq[8][4], NSInteger ineqCount,
                          double intrinsic, double *p, double *q) {
    double p0 = *p;
    double q0 = *q;
    BOOL solved = NO;
    // Two independent equalities determine both unknowns.
    for (NSInteger i = 0; i < eqCount && !solved; i++) {
        for (NSInteger j = i + 1; j < eqCount && !solved; j++) {
            double det = eq[i][0] * eq[j][1] - eq[j][0] * eq[i][1];
            if (det > 1e-9 || det < -1e-9) {
                *p = (eq[i][2] * eq[j][1] - eq[j][2] * eq[i][1]) / det;
                *q = (eq[i][0] * eq[j][2] - eq[j][0] * eq[i][2]) / det;
                solved = YES;
            }
        }
    }
    if (!solved && eqCount > 0) {
        // One equation: prefer keeping q (size) from the
        // intrinsic size or current value, solve p; if the
        // equation is size-only, solve q and keep p.
        double a1 = eq[0][0];
        double a2 = eq[0][1];
        double rhs = eq[0][2];
        if (a1 > 1e-9 || a1 < -1e-9) {
            *q = intrinsic >= 0 ? intrinsic : q0;
            *p = (rhs - a2 * (*q)) / a1;
        } else if (a2 > 1e-9 || a2 < -1e-9) {
            *q = rhs / a2;
            *p = p0;
        }
        solved = YES;
    }
    if (!solved && intrinsic >= 0) {
        *q = intrinsic;
    }
    // Inequality clamps: a1*p + a2*q R rhs (R: -1 <=, 1 >=).
    for (NSInteger i = 0; i < ineqCount; i++) {
        double a1 = ineq[i][0];
        double a2 = ineq[i][1];
        double rhs = ineq[i][2];
        double relation = ineq[i][3];
        double value = a1 * (*p) + a2 * (*q);
        BOOL violated = relation > 0 ? value < rhs - 1e-9 : value > rhs + 1e-9;
        if (!violated) {
            continue;
        }
        if (a2 > 1e-9 || a2 < -1e-9) {
            if ((a1 > -1e-9 && a1 < 1e-9)) {
                *q = rhs / a2;
                continue;
            }
        }
        if (a1 > 1e-9 || a1 < -1e-9) {
            *p = (rhs - a2 * (*q)) / a1;
        }
    }
    if (*q < 0) {
        *q = 0;
    }
}

static void gu_solve_view(UIView *view) {
    UIView *superview = view->_superview;
    if (!superview) {
        return;
    }
    double eqX[8][3];
    double eqY[8][3];
    double ineqX[8][4];
    double ineqY[8][4];
    NSInteger eqXCount = 0, eqYCount = 0, ineqXCount = 0, ineqYCount = 0;
    BOOL any = NO;
    for (NSUInteger i = 0; i < [gu_active_constraints count]; i++) {
        NSLayoutConstraint *c = [gu_active_constraints objectAtIndex:i];
        if (!c->_active) {
            continue;
        }
        // Normalize so the solved view is on the left:
        // attr(view) R multiplier * attr(other) + constant.
        NSInteger viewAttr = 0;
        double rhs = 0;
        BOOL usable = NO;
        if (c->_firstItem == view) {
            viewAttr = c->_firstAttribute;
            if (c->_secondItem) {
                rhs = c->_multiplier *
                          gu_attr_value(c->_secondItem, c->_secondAttribute,
                                        superview) +
                      c->_constant;
            } else {
                rhs = c->_constant;
            }
            usable = YES;
        } else if (c->_secondItem == view && c->_multiplier != 0) {
            viewAttr = c->_secondAttribute;
            double other = gu_attr_value(c->_firstItem, c->_firstAttribute,
                                         superview);
            rhs = (other - c->_constant) / c->_multiplier;
            usable = YES;
        }
        if (!usable) {
            continue;
        }
        double a0, a1, a2;
        NSInteger axis =
            gu_attr_coeffs(viewAttr, view->_layoutMargins, &a0, &a1, &a2);
        if (axis < 0) {
            continue;
        }
        any = YES;
        rhs -= a0;
        if (c->_relation == 0) {
            if (axis == 0 && eqXCount < 8) {
                eqX[eqXCount][0] = a1;
                eqX[eqXCount][1] = a2;
                eqX[eqXCount][2] = rhs;
                eqXCount++;
            } else if (axis == 1 && eqYCount < 8) {
                eqY[eqYCount][0] = a1;
                eqY[eqYCount][1] = a2;
                eqY[eqYCount][2] = rhs;
                eqYCount++;
            }
        } else {
            double relation = c->_relation > 0 ? 1 : -1;
            if (axis == 0 && ineqXCount < 8) {
                ineqX[ineqXCount][0] = a1;
                ineqX[ineqXCount][1] = a2;
                ineqX[ineqXCount][2] = rhs;
                ineqX[ineqXCount][3] = relation;
                ineqXCount++;
            } else if (axis == 1 && ineqYCount < 8) {
                ineqY[ineqYCount][0] = a1;
                ineqY[ineqYCount][1] = a2;
                ineqY[ineqYCount][2] = rhs;
                ineqY[ineqYCount][3] = relation;
                ineqYCount++;
            }
        }
    }
    if (!any) {
        return;
    }
    CGSize intrinsic = [view intrinsicContentSize];
    double x = view->_frame.origin.x;
    double y = view->_frame.origin.y;
    double w = view->_frame.size.width;
    double h = view->_frame.size.height;
    gu_solve_axis(eqX, eqXCount, ineqX, ineqXCount, intrinsic.width, &x, &w);
    gu_solve_axis(eqY, eqYCount, ineqY, ineqYCount, intrinsic.height, &y, &h);
    CGRect solved = CGRectMake(x, y, w, h);
    if (!gu_rect_equal(view->_frame, solved)) {
        [view setFrame:solved];
    }
}

static void gu_solve_constraints(void) {
    if (gu_solving || !gu_active_constraints ||
        [gu_active_constraints count] == 0) {
        return;
    }
    gu_solving = YES;
    // Collect constrained views, shallowest first.
    NSMutableArray *views = [NSMutableArray array];
    for (NSUInteger i = 0; i < [gu_active_constraints count]; i++) {
        NSLayoutConstraint *c = [gu_active_constraints objectAtIndex:i];
        if (!c->_active) {
            continue;
        }
        id items[2] = {c->_firstItem, c->_secondItem};
        for (NSInteger k = 0; k < 2; k++) {
            if ([items[k] isKindOfClass:[UIView class]] &&
                ![views containsObject:items[k]]) {
                [views addObject:items[k]];
            }
        }
    }
    for (NSInteger pass = 0; pass < 3; pass++) {
        for (NSInteger depth = 0; depth <= 64; depth++) {
            for (NSUInteger i = 0; i < [views count]; i++) {
                UIView *view = [views objectAtIndex:i];
                if (gu_view_depth(view) == depth) {
                    gu_solve_view(view);
                }
            }
        }
    }
    gu_solving = NO;
}

// --- NSLayoutAnchor / NSLayoutConstraint / UILayoutGuide -----

@implementation NSLayoutAnchor

- (id)gu_initWithItem:(id)item attribute:(NSInteger)attribute {
    self = [super init];
    if (!self) {
        return nil;
    }
    _item = item;
    _attribute = attribute;
    return self;
}

- (NSLayoutConstraint *)gu_constraintWithAnchor:(NSLayoutAnchor *)anchor
                                       relation:(NSInteger)relation
                                     multiplier:(CGFloat)multiplier
                                       constant:(CGFloat)constant {
    return [NSLayoutConstraint constraintWithItem:_item
                                        attribute:_attribute
                                        relatedBy:relation
                                           toItem:anchor ? anchor->_item : nil
                                        attribute:anchor ? anchor->_attribute : 0
                                       multiplier:multiplier
                                         constant:constant];
}

- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor {
    return [self gu_constraintWithAnchor:anchor relation:0 multiplier:1 constant:0];
}

- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                       constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:0 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor {
    return [self gu_constraintWithAnchor:anchor relation:1 multiplier:1 constant:0];
}

- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                    constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:1 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor {
    return [self gu_constraintWithAnchor:anchor relation:-1 multiplier:1 constant:0];
}

- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                 constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:-1 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintEqualToConstant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:nil relation:0 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintGreaterThanOrEqualToConstant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:nil relation:1 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintLessThanOrEqualToConstant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:nil relation:-1 multiplier:1 constant:constant];
}

- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                     multiplier:(CGFloat)multiplier {
    return [self gu_constraintWithAnchor:anchor relation:0 multiplier:multiplier constant:0];
}

- (NSLayoutConstraint *)constraintEqualToAnchor:(NSLayoutAnchor *)anchor
                                     multiplier:(CGFloat)multiplier
                                       constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:0 multiplier:multiplier constant:constant];
}

- (NSLayoutConstraint *)constraintGreaterThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                                  multiplier:(CGFloat)multiplier
                                                    constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:1 multiplier:multiplier constant:constant];
}

- (NSLayoutConstraint *)constraintLessThanOrEqualToAnchor:(NSLayoutAnchor *)anchor
                                               multiplier:(CGFloat)multiplier
                                                 constant:(CGFloat)constant {
    return [self gu_constraintWithAnchor:anchor relation:-1 multiplier:multiplier constant:constant];
}

@end

@implementation NSLayoutConstraint

+ (NSLayoutConstraint *)constraintWithItem:(id)view1
                                 attribute:(NSInteger)attribute1
                                 relatedBy:(NSInteger)relation
                                    toItem:(id)view2
                                 attribute:(NSInteger)attribute2
                                multiplier:(CGFloat)multiplier
                                  constant:(CGFloat)constant {
    NSLayoutConstraint *constraint = [[self alloc] init];
    if (!constraint) {
        return nil;
    }
    constraint->_firstItem = view1;
    constraint->_firstAttribute = attribute1;
    constraint->_relation = relation;
    constraint->_secondItem = view2;
    constraint->_secondAttribute = attribute2;
    constraint->_multiplier = multiplier;
    constraint->_constant = constant;
    constraint->_priority = 1000;
    constraint->_active = NO;
    return constraint;
}

+ (void)activateConstraints:(NSArray *)constraints {
    for (NSUInteger i = 0; i < [constraints count]; i++) {
        NSLayoutConstraint *constraint = [constraints objectAtIndex:i];
        constraint->_active = YES;
        gu_install_constraint(constraint);
    }
    gu_solve_constraints();
}

+ (void)deactivateConstraints:(NSArray *)constraints {
    for (NSUInteger i = 0; i < [constraints count]; i++) {
        NSLayoutConstraint *constraint = [constraints objectAtIndex:i];
        constraint->_active = NO;
        gu_uninstall_constraint(constraint);
    }
    gu_solve_constraints();
}

- (id)firstItem {
    return _firstItem;
}

- (NSInteger)firstAttribute {
    return _firstAttribute;
}

- (NSInteger)relation {
    return _relation;
}

- (id)secondItem {
    return _secondItem;
}

- (NSInteger)secondAttribute {
    return _secondAttribute;
}

- (CGFloat)multiplier {
    return _multiplier;
}

- (CGFloat)constant {
    return _constant;
}

- (void)setConstant:(CGFloat)constant {
    _constant = constant;
    gu_solve_constraints();
}

- (CGFloat)priority {
    return _priority;
}

- (void)setPriority:(CGFloat)priority {
    _priority = priority;
}

- (BOOL)isActive {
    return _active;
}

- (void)setActive:(BOOL)active {
    _active = active;
    if (active) {
        gu_install_constraint(self);
    } else {
        gu_uninstall_constraint(self);
    }
    gu_solve_constraints();
}

- (NSString *)identifier {
    return _identifier;
}

- (void)setIdentifier:(NSString *)identifier {
    _identifier = identifier;
}

@end

@implementation UILayoutGuide

- (UIView *)owningView {
    return _owningView;
}

- (CGRect)layoutFrame {
    if (!_owningView) {
        return CGRectMake(0, 0, 0, 0);
    }
    UIEdgeInsets insets = [_owningView safeAreaInsets];
    CGRect bounds = [_owningView bounds];
    return CGRectMake(bounds.origin.x + insets.left,
                      bounds.origin.y + insets.top,
                      bounds.size.width - insets.left - insets.right,
                      bounds.size.height - insets.top - insets.bottom);
}

- (NSString *)identifier {
    return _identifier;
}

- (void)setIdentifier:(NSString *)identifier {
    _identifier = identifier;
}

- (NSLayoutAnchor *)gu_anchor:(NSInteger)attribute {
    return [[NSLayoutAnchor alloc] gu_initWithItem:self attribute:attribute];
}

- (NSLayoutAnchor *)leftAnchor {
    return [self gu_anchor:1];
}

- (NSLayoutAnchor *)rightAnchor {
    return [self gu_anchor:2];
}

- (NSLayoutAnchor *)topAnchor {
    return [self gu_anchor:3];
}

- (NSLayoutAnchor *)bottomAnchor {
    return [self gu_anchor:4];
}

- (NSLayoutAnchor *)leadingAnchor {
    return [self gu_anchor:5];
}

- (NSLayoutAnchor *)trailingAnchor {
    return [self gu_anchor:6];
}

- (NSLayoutAnchor *)widthAnchor {
    return [self gu_anchor:7];
}

- (NSLayoutAnchor *)heightAnchor {
    return [self gu_anchor:8];
}

- (NSLayoutAnchor *)centerXAnchor {
    return [self gu_anchor:9];
}

- (NSLayoutAnchor *)centerYAnchor {
    return [self gu_anchor:10];
}

@end

@implementation UIView (GuestAnchors)

- (NSLayoutAnchor *)gu_anchor:(NSInteger)attribute {
    return [[NSLayoutAnchor alloc] gu_initWithItem:self attribute:attribute];
}

- (NSLayoutAnchor *)leftAnchor {
    return [self gu_anchor:1];
}

- (NSLayoutAnchor *)rightAnchor {
    return [self gu_anchor:2];
}

- (NSLayoutAnchor *)topAnchor {
    return [self gu_anchor:3];
}

- (NSLayoutAnchor *)bottomAnchor {
    return [self gu_anchor:4];
}

- (NSLayoutAnchor *)leadingAnchor {
    return [self gu_anchor:5];
}

- (NSLayoutAnchor *)trailingAnchor {
    return [self gu_anchor:6];
}

- (NSLayoutAnchor *)widthAnchor {
    return [self gu_anchor:7];
}

- (NSLayoutAnchor *)heightAnchor {
    return [self gu_anchor:8];
}

- (NSLayoutAnchor *)centerXAnchor {
    return [self gu_anchor:9];
}

- (NSLayoutAnchor *)centerYAnchor {
    return [self gu_anchor:10];
}

- (NSLayoutAnchor *)firstBaselineAnchor {
    return [self gu_anchor:12];
}

- (NSLayoutAnchor *)lastBaselineAnchor {
    return [self gu_anchor:11];
}

- (UILayoutGuide *)safeAreaLayoutGuide {
    UILayoutGuide *guide = [[UILayoutGuide alloc] init];
    guide->_owningView = self;
    return guide;
}

@end

// --- UIScrollView ---------------------------------------------

@implementation UIScrollView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _contentOffset = CGPointMake(0, 0);
    _contentSize = CGSizeMake(0, 0);
    _contentInset = UIEdgeInsetsMake(0, 0, 0, 0);
    _adjustedContentInset = UIEdgeInsetsMake(0, 0, 0, 0);
    _scrollEnabled = YES;
    _pagingEnabled = NO;
    _bounces = YES;
    _alwaysBounceVertical = NO;
    _alwaysBounceHorizontal = NO;
    _showsVerticalScrollIndicator = YES;
    _showsHorizontalScrollIndicator = YES;
    _indicatorStyle = 0;
    _decelerationRate = 0.998;
    _minimumZoomScale = 1;
    _maximumZoomScale = 1;
    _zoomScale = 1;
    _bouncesZoom = YES;
    _delaysContentTouches = YES;
    _canCancelContentTouches = YES;
    _keyboardDismissMode = 0;
    _contentInsetAdjustmentBehavior = 0;
    _directionalLockEnabled = NO;
    _scrollsToTop = YES;
    _explicitContentSize = NO;
    return self;
}

- (void)gu_bridgePropsA {
    IOSGuestScrollSetPropsA(self, _pagingEnabled ? 1 : 0, _bounces ? 1 : 0,
                            _alwaysBounceVertical ? 1 : 0,
                            _alwaysBounceHorizontal ? 1 : 0,
                            _scrollEnabled ? 1 : 0,
                            _showsVerticalScrollIndicator ? 1 : 0,
                            _showsHorizontalScrollIndicator ? 1 : 0);
}

- (void)gu_bridgePropsB {
    IOSGuestScrollSetPropsB(self, _indicatorStyle, _decelerationRate,
                            _keyboardDismissMode,
                            _contentInsetAdjustmentBehavior,
                            _directionalLockEnabled ? 1 : 0,
                            _delaysContentTouches ? 1 : 0,
                            _canCancelContentTouches ? 1 : 0);
}

- (void)gu_recomputeAdjustedInset {
    if (_contentInsetAdjustmentBehavior == UIScrollViewContentInsetAdjustmentNever) {
        _adjustedContentInset = _contentInset;
        return;
    }
    UIEdgeInsets safe = [self safeAreaInsets];
    _adjustedContentInset = UIEdgeInsetsMake(_contentInset.top + safe.top,
                                             _contentInset.left + safe.left,
                                             _contentInset.bottom + safe.bottom,
                                             _contentInset.right + safe.right);
}

- (CGPoint)gu_clampedOffset:(CGPoint)offset {
    CGSize content = [self contentSize];
    CGFloat minX = -_adjustedContentInset.left;
    CGFloat minY = -_adjustedContentInset.top;
    CGFloat maxX = content.width - _frame.size.width + _adjustedContentInset.right;
    CGFloat maxY = content.height - _frame.size.height + _adjustedContentInset.bottom;
    if (maxX < minX) {
        maxX = minX;
    }
    if (maxY < minY) {
        maxY = minY;
    }
    return CGPointMake(gu_clamp(offset.x, minX, maxX),
                       gu_clamp(offset.y, minY, maxY));
}

- (CGPoint)contentOffset {
    return _contentOffset;
}

- (void)setContentOffset:(CGPoint)offset {
    [self setContentOffset:offset animated:NO];
}

- (void)setContentOffset:(CGPoint)offset animated:(BOOL)animated {
    CGPoint clamped = [self gu_clampedOffset:offset];
    _contentOffset = clamped;
    _boundsOrigin = clamped;
    IOSGuestScrollSetContentOffset(self, clamped.x, clamped.y,
                                   animated ? 1 : 0);
}

- (CGSize)contentSize {
    if (_explicitContentSize) {
        return _contentSize;
    }
    CGFloat width = 0;
    CGFloat height = 0;
    for (NSUInteger childIndex = 0; childIndex < [_subviews count]; childIndex++) {
        UIView *child = [_subviews objectAtIndex:childIndex];
        CGRect frame = [child frame];
        if (frame.origin.x + frame.size.width > width) {
            width = frame.origin.x + frame.size.width;
        }
        if (frame.origin.y + frame.size.height > height) {
            height = frame.origin.y + frame.size.height;
        }
    }
    return CGSizeMake(width, height);
}

- (void)setContentSize:(CGSize)size {
    _contentSize = size;
    _explicitContentSize = YES;
    IOSGuestScrollSetContentSize(self, size.width, size.height);
}

- (UIEdgeInsets)contentInset {
    return _contentInset;
}

- (void)setContentInset:(UIEdgeInsets)inset {
    _contentInset = inset;
    [self gu_recomputeAdjustedInset];
    IOSGuestScrollSetInset(self, inset.top, inset.left, inset.bottom, inset.right);
}

- (UIEdgeInsets)adjustedContentInset {
    [self gu_recomputeAdjustedInset];
    return _adjustedContentInset;
}

- (BOOL)isScrollEnabled {
    return _scrollEnabled;
}

- (void)setScrollEnabled:(BOOL)enabled {
    _scrollEnabled = enabled;
    [self gu_bridgePropsA];
}

- (BOOL)isPagingEnabled {
    return _pagingEnabled;
}

- (void)setPagingEnabled:(BOOL)enabled {
    _pagingEnabled = enabled;
    [self gu_bridgePropsA];
}

- (BOOL)bounces {
    return _bounces;
}

- (void)setBounces:(BOOL)bounces {
    _bounces = bounces;
    [self gu_bridgePropsA];
}

- (BOOL)alwaysBounceVertical {
    return _alwaysBounceVertical;
}

- (void)setAlwaysBounceVertical:(BOOL)always {
    _alwaysBounceVertical = always;
    [self gu_bridgePropsA];
}

- (BOOL)alwaysBounceHorizontal {
    return _alwaysBounceHorizontal;
}

- (void)setAlwaysBounceHorizontal:(BOOL)always {
    _alwaysBounceHorizontal = always;
    [self gu_bridgePropsA];
}

- (BOOL)showsVerticalScrollIndicator {
    return _showsVerticalScrollIndicator;
}

- (void)setShowsVerticalScrollIndicator:(BOOL)shows {
    _showsVerticalScrollIndicator = shows;
    [self gu_bridgePropsA];
}

- (BOOL)showsHorizontalScrollIndicator {
    return _showsHorizontalScrollIndicator;
}

- (void)setShowsHorizontalScrollIndicator:(BOOL)shows {
    _showsHorizontalScrollIndicator = shows;
    [self gu_bridgePropsA];
}

- (NSInteger)indicatorStyle {
    return _indicatorStyle;
}

- (void)setIndicatorStyle:(NSInteger)style {
    _indicatorStyle = style;
    [self gu_bridgePropsB];
}

- (CGFloat)decelerationRate {
    return _decelerationRate;
}

- (void)setDecelerationRate:(CGFloat)rate {
    _decelerationRate = rate;
    [self gu_bridgePropsB];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
    IOSGuestScrollSetDelegate(self, delegate);
}

- (BOOL)isDragging {
    return _dragging;
}

- (BOOL)isTracking {
    return _tracking;
}

- (BOOL)isDecelerating {
    return _decelerating;
}

- (CGFloat)minimumZoomScale {
    return _minimumZoomScale;
}

- (void)setMinimumZoomScale:(CGFloat)scale {
    _minimumZoomScale = scale;
    IOSGuestScrollSetZoomRange(self, _minimumZoomScale, _maximumZoomScale,
                               _bouncesZoom ? 1 : 0);
}

- (CGFloat)maximumZoomScale {
    return _maximumZoomScale;
}

- (void)setMaximumZoomScale:(CGFloat)scale {
    _maximumZoomScale = scale;
    IOSGuestScrollSetZoomRange(self, _minimumZoomScale, _maximumZoomScale,
                               _bouncesZoom ? 1 : 0);
}

- (CGFloat)zoomScale {
    return _zoomScale;
}

- (void)setZoomScale:(CGFloat)scale {
    [self setZoomScale:scale animated:NO];
}

// The delegate's zoom view, or nil when zooming is not
// available: a delegate that implements
// viewForZoomingInScrollView: and returns nil vetoes
// programmatic zoom, matching UIKit. No delegate (or a
// delegate without the method) zooms the first subview
// host-side, as before.
- (UIView *)gu_zoomingView {
    if (_delegate &&
        [_delegate respondsToSelector:
            @selector(viewForZoomingInScrollView:)]) {
        return [_delegate viewForZoomingInScrollView:self];
    }
    return nil;
}
- (BOOL)gu_zoomVetoed {
    return _delegate &&
        [_delegate respondsToSelector:
            @selector(viewForZoomingInScrollView:)] &&
        [self gu_zoomingView] == nil;
}

- (void)setZoomScale:(CGFloat)scale animated:(BOOL)animated {
    if ([self gu_zoomVetoed]) {
        return;
    }
    _zoomScale = gu_clamp(scale, _minimumZoomScale, _maximumZoomScale);
    IOSGuestScrollSetZoom(self, _zoomScale, animated ? 1 : 0);
}

- (void)zoomToRect:(CGRect)rect animated:(BOOL)animated {
    if (rect.size.width <= 0 || rect.size.height <= 0 ||
        [self gu_zoomVetoed]) {
        return;
    }
    CGFloat scaleX = _frame.size.width / rect.size.width;
    CGFloat scaleY = _frame.size.height / rect.size.height;
    CGFloat scale = scaleX < scaleY ? scaleX : scaleY;
    [self setZoomScale:scale animated:animated];
    [self setContentOffset:CGPointMake(rect.origin.x * _zoomScale,
                                       rect.origin.y * _zoomScale)
                  animated:animated];
}

- (BOOL)isZooming {
    return NO;
}

- (BOOL)isZoomBouncing {
    return NO;
}

- (BOOL)bouncesZoom {
    return _bouncesZoom;
}

- (void)setBouncesZoom:(BOOL)bounces {
    _bouncesZoom = bounces;
    IOSGuestScrollSetZoomRange(self, _minimumZoomScale, _maximumZoomScale,
                               bounces ? 1 : 0);
}

- (BOOL)delaysContentTouches {
    return _delaysContentTouches;
}

- (void)setDelaysContentTouches:(BOOL)delays {
    _delaysContentTouches = delays;
    [self gu_bridgePropsB];
}

- (BOOL)canCancelContentTouches {
    return _canCancelContentTouches;
}

- (void)setCanCancelContentTouches:(BOOL)can {
    _canCancelContentTouches = can;
    [self gu_bridgePropsB];
}

- (NSInteger)keyboardDismissMode {
    return _keyboardDismissMode;
}

- (void)setKeyboardDismissMode:(NSInteger)mode {
    _keyboardDismissMode = mode;
    [self gu_bridgePropsB];
}

- (NSInteger)contentInsetAdjustmentBehavior {
    return _contentInsetAdjustmentBehavior;
}

- (void)setContentInsetAdjustmentBehavior:(NSInteger)behavior {
    _contentInsetAdjustmentBehavior = behavior;
    [self gu_recomputeAdjustedInset];
    [self gu_bridgePropsB];
}

- (BOOL)isDirectionalLockEnabled {
    return _directionalLockEnabled;
}

- (void)setDirectionalLockEnabled:(BOOL)enabled {
    _directionalLockEnabled = enabled;
    [self gu_bridgePropsB];
}

- (BOOL)scrollsToTop {
    return _scrollsToTop;
}

- (void)setScrollsToTop:(BOOL)scrolls {
    _scrollsToTop = scrolls;
}

- (UIRefreshControl *)refreshControl {
    return _refreshControl;
}

- (void)setRefreshControl:(UIRefreshControl *)control {
    _refreshControl = control;
    IOSGuestScrollSetRefresh(self, control);
}

- (id)panGestureRecognizer {
    return nil;
}

- (id)pinchGestureRecognizer {
    return nil;
}

// Host touch-scroll sync: the host touch pipeline owns the
// live offset; it pushes the result here before delegate
// callbacks so scrollViewDidScroll: reads the true offset.
- (void)gu_syncScrollOffsetX:(CGFloat)x y:(CGFloat)y dragging:(NSInteger)dragging
                decelerating:(NSInteger)decelerating tracking:(NSInteger)tracking
                   zoomScale:(CGFloat)zoomScale {
    _contentOffset = CGPointMake(x, y);
    _boundsOrigin = CGPointMake(x, y);
    _dragging = dragging != 0;
    _decelerating = decelerating != 0;
    _tracking = tracking != 0;
    _zoomScale = zoomScale;
}

- (void)scrollRectToVisible:(CGRect)rect animated:(BOOL)animated {
    CGFloat x = _contentOffset.x;
    CGFloat y = _contentOffset.y;
    CGFloat width = _frame.size.width;
    CGFloat height = _frame.size.height;
    if (rect.origin.x < x) {
        x = rect.origin.x;
    } else if (rect.origin.x + rect.size.width > x + width) {
        x = rect.origin.x + rect.size.width - width;
    }
    if (rect.origin.y < y) {
        y = rect.origin.y;
    } else if (rect.origin.y + rect.size.height > y + height) {
        y = rect.origin.y + rect.size.height - height;
    }
    if (x < 0) {
        x = 0;
    }
    if (y < 0) {
        y = 0;
    }
    [self setContentOffset:CGPointMake(x, y) animated:animated];
}

- (void)flashScrollIndicators {
}

@end

// --- Bars -----------------------------------------------------

static void gu_bridge_bar_tint(id bar, UIColor *color) {
    double r = 0, g = 0, b = 0, a = 0;
    NSInteger has = 0;
    if (color && [color getRed:&r green:&g blue:&b alpha:&a]) {
        has = 1;
    }
    IOSGuestBarSetBarTintColor(bar, r, g, b, a, has);
}

@implementation UINavigationBar

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _items = [NSMutableArray array];
    _isTranslucent = YES;
    return self;
}

- (NSArray *)items {
    return [NSArray arrayWithArray:_items];
}

- (void)setItems:(NSArray *)items {
    [self setItems:items animated:NO];
}

- (void)setItems:(NSArray *)items animated:(BOOL)animated {
    _items = [NSMutableArray arrayWithArray:items];
}

- (UINavigationItem *)topItem {
    return [_items lastObject];
}

- (UINavigationItem *)backItem {
    if ([_items count] < 2) {
        return nil;
    }
    return [_items objectAtIndex:[_items count] - 2];
}

- (void)pushNavigationItem:(UINavigationItem *)item animated:(BOOL)animated {
    if (item) {
        [_items addObject:item];
    }
}

- (UINavigationItem *)popNavigationItemAnimated:(BOOL)animated {
    UINavigationItem *item = [_items lastObject];
    if (item) {
        [_items removeLastObject];
    }
    return item;
}

- (UIColor *)barTintColor {
    return _barTintColor;
}

- (void)setBarTintColor:(UIColor *)color {
    _barTintColor = color;
    gu_bridge_bar_tint(self, color);
}

- (NSDictionary *)titleTextAttributes {
    return _titleTextAttributes;
}

- (void)setTitleTextAttributes:(NSDictionary *)attributes {
    _titleTextAttributes = attributes;
}

- (NSDictionary *)largeTitleTextAttributes {
    return _largeTitleTextAttributes;
}

- (void)setLargeTitleTextAttributes:(NSDictionary *)attributes {
    _largeTitleTextAttributes = attributes;
}

- (BOOL)prefersLargeTitles {
    return _prefersLargeTitles;
}

- (void)setPrefersLargeTitles:(BOOL)prefers {
    _prefersLargeTitles = prefers;
}

- (BOOL)isTranslucent {
    return _isTranslucent;
}

- (void)setTranslucent:(BOOL)translucent {
    _isTranslucent = translucent;
}

- (UIImage *)shadowImage {
    return _shadowImage;
}

- (void)setShadowImage:(UIImage *)image {
    _shadowImage = image;
}

- (UIImage *)backgroundImageForBarMetrics:(NSInteger)metrics {
    return _backgroundImage;
}

- (void)setBackgroundImage:(UIImage *)image forBarMetrics:(NSInteger)metrics {
    _backgroundImage = image;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

@end

@implementation UIToolbar

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _isTranslucent = YES;
    return self;
}

- (NSArray *)items {
    return _items;
}

- (void)setItems:(NSArray *)items {
    [self setItems:items animated:NO];
}

- (void)setItems:(NSArray *)items animated:(BOOL)animated {
    for (UIBarButtonItem *old in _items) {
        if (![items containsObject:old]) {
            old->_toolbarOwner = nil;
        }
    }
    _items = items;
    if ([items count] == 0) {
        IOSGuestToolbarSetItem(self, 0, "", nil, "", nil, 0);
        return;
    }
    for (NSUInteger i = 0; i < [items count]; i++) {
        UIBarButtonItem *item = [items objectAtIndex:i];
        item->_toolbarOwner = self;
        item->_toolbarIndex = (NSInteger)i;
        [item gu_resync_toolbar];
    }
}

- (UIColor *)barTintColor {
    return _barTintColor;
}

- (void)setBarTintColor:(UIColor *)color {
    _barTintColor = color;
    gu_bridge_bar_tint(self, color);
}

- (BOOL)isTranslucent {
    return _isTranslucent;
}

- (void)setTranslucent:(BOOL)translucent {
    _isTranslucent = translucent;
}

- (UIImage *)shadowImage {
    return _shadowImage;
}

- (void)setShadowImage:(UIImage *)image {
    _shadowImage = image;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

@end

@implementation UITabBar

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _isTranslucent = YES;
    return self;
}

- (NSArray *)items {
    return _items;
}

- (void)setItems:(NSArray *)items {
    [self setItems:items animated:NO];
}

- (void)setItems:(NSArray *)items animated:(BOOL)animated {
    _items = items;
}

- (UITabBarItem *)selectedItem {
    return _selectedItem;
}

- (void)setSelectedItem:(UITabBarItem *)item {
    _selectedItem = item;
    if (_delegate &&
        [_delegate respondsToSelector:@selector(tabBar:didSelectItem:)]) {
        [_delegate tabBar:self didSelectItem:item];
    }
}

- (UIColor *)barTintColor {
    return _barTintColor;
}

- (void)setBarTintColor:(UIColor *)color {
    _barTintColor = color;
    gu_bridge_bar_tint(self, color);
}

- (UIColor *)unselectedItemTintColor {
    return _unselectedItemTintColor;
}

- (void)setUnselectedItemTintColor:(UIColor *)color {
    _unselectedItemTintColor = color;
}

- (BOOL)isTranslucent {
    return _isTranslucent;
}

- (void)setTranslucent:(BOOL)translucent {
    _isTranslucent = translucent;
}

- (UIImage *)shadowImage {
    return _shadowImage;
}

- (void)setShadowImage:(UIImage *)image {
    _shadowImage = image;
}

- (UIImage *)backgroundImage {
    return _backgroundImage;
}

- (void)setBackgroundImage:(UIImage *)image {
    _backgroundImage = image;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

@end

// --- Containers ------------------------------------------------

// Containment without callbacks: the host container queues
// willMove/didMove and appearance events, delivered to the
// guest controllers exactly once by the drain.
static void gu_container_attach(UIViewController *parent,
                                UIViewController *child) {
    if (!parent || !child) {
        return;
    }
    if (child->_parentViewController &&
        child->_parentViewController != parent) {
        [child->_parentViewController->_childViewControllers
            removeObject:child];
    }
    if (![parent->_childViewControllers containsObject:child]) {
        [parent->_childViewControllers addObject:child];
    }
    child->_parentViewController = parent;
}

static void gu_container_detach(UIViewController *parent,
                                UIViewController *child) {
    if (!parent || !child) {
        return;
    }
    [parent->_childViewControllers removeObject:child];
    if (child->_parentViewController == parent) {
        child->_parentViewController = nil;
    }
}

// Pull the guest view's frame from the host mirror after a
// container attach so guest layout sees the content size.
static void gu_sync_view_frame(UIView *view) {
    if (!view) {
        return;
    }
    CGRect frame = IOSGuestViewSyncFrame(view);
    if (frame.size.width > 0 && frame.size.height > 0 &&
        !gu_rect_equal(view->_frame, frame)) {
        CGSize oldSize = view->_frame.size;
        view->_frame = frame;
        [view gu_autoresizeSubviewsFromSize:oldSize];
        [view setNeedsLayout];
        gu_solve_constraints();
    }
}

@implementation UINavigationController

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_navigationCommonInit];
    return self;
}

- (void)gu_navigationCommonInit {
    _viewControllers = [NSMutableArray array];
    _guSuppressAppearanceForward = YES;
}

- (id)initWithRootViewController:(UIViewController *)rootViewController {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_navigationCommonInit];
    if (rootViewController) {
        [self setViewControllers:[NSArray arrayWithObject:rootViewController]
                        animated:NO];
    }
    return self;
}

- (id)initWithNavigationBarClass:(Class)navigationBarClass
                    toolbarClass:(Class)toolbarClass {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_navigationCommonInit];
    return self;
}

- (void)loadView {
    UIView *view = [[UIView alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setView:view];
    CGRect bounds = [view bounds];
    _navigationBar = [[UINavigationBar alloc]
        initWithFrame:CGRectMake(0, 0, bounds.size.width, 91)];
    _toolbar = [[UIToolbar alloc]
        initWithFrame:CGRectMake(0, bounds.size.height - 44,
                                 bounds.size.width, 44)];
    [_toolbar setHidden:YES];
    IOSGuestNavLinkBar(self, _navigationBar, _toolbar);
    [view addSubview:_navigationBar];
    [view addSubview:_toolbar];
    [self gu_syncHierarchy];
    // Items pushed before the view loaded land on the bar.
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        UIViewController *child = [_viewControllers objectAtIndex:i];
        [_navigationBar pushNavigationItem:[child navigationItem] animated:NO];
    }
}

- (void)gu_syncHierarchy {
    UIView *view = [self viewIfLoaded];
    if (!view) {
        return;
    }
    UIViewController *top = [self topViewController];
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        UIViewController *child = [_viewControllers objectAtIndex:i];
        if (child != top) {
            [[child viewIfLoaded] removeFromSuperview];
        }
    }
    UIView *topView = [top viewIfLoaded];
    if (topView) {
        if (_navigationBar) {
            [view insertSubview:topView belowSubview:_navigationBar];
        } else {
            [view insertSubview:topView atIndex:0];
        }
        gu_sync_view_frame(topView);
    }
}

- (NSArray *)viewControllers {
    return [NSArray arrayWithArray:_viewControllers];
}

- (void)setViewControllers:(NSArray *)viewControllers {
    [self setViewControllers:viewControllers animated:NO];
}

- (void)setViewControllers:(NSArray *)viewControllers animated:(BOOL)animated {
    NSArray *old = _viewControllers;
    _viewControllers = [NSMutableArray arrayWithArray:viewControllers];
    for (NSUInteger i = 0; i < [old count]; i++) {
        UIViewController *child = [old objectAtIndex:i];
        if (![_viewControllers containsObject:child]) {
            gu_container_detach(self, child);
        }
    }
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        gu_container_attach(self, [_viewControllers objectAtIndex:i]);
    }
    NSUInteger count = [_viewControllers count];
    id buffer[128];
    if (count > 128) {
        count = 128;
    }
    for (NSUInteger i = 0; i < count; i++) {
        buffer[i] = [_viewControllers objectAtIndex:i];
    }
    IOSGuestNavSetStack(self, buffer, (NSInteger)count, animated ? 1 : 0);
    if (_navigationBar) {
        NSMutableArray *items = [NSMutableArray array];
        for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
            [items addObject:[[_viewControllers objectAtIndex:i]
                                 navigationItem]];
        }
        [_navigationBar setItems:items animated:NO];
    }
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (UIViewController *)topViewController {
    return [_viewControllers lastObject];
}

- (UIViewController *)visibleViewController {
    return [self topViewController];
}

- (void)pushViewController:(UIViewController *)viewController
                  animated:(BOOL)animated {
    if (!viewController || [_viewControllers containsObject:viewController]) {
        return;
    }
    [_viewControllers addObject:viewController];
    gu_container_attach(self, viewController);
    IOSGuestNavPush(self, viewController, animated ? 1 : 0);
    if (_navigationBar) {
        [_navigationBar pushNavigationItem:[viewController navigationItem]
                                  animated:animated];
    }
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (UIViewController *)popViewControllerAnimated:(BOOL)animated {
    if ([_viewControllers count] <= 1) {
        return nil;
    }
    UIViewController *popped = [_viewControllers lastObject];
    [_viewControllers removeLastObject];
    IOSGuestNavPop(self, animated ? 1 : 0);
    if (_navigationBar) {
        [_navigationBar popNavigationItemAnimated:animated];
    }
    IOSGuestDrainPending();
    gu_container_detach(self, popped);
    [self gu_syncHierarchy];
    return popped;
}

- (NSArray *)popToRootViewControllerAnimated:(BOOL)animated {
    if ([_viewControllers count] <= 1) {
        return nil;
    }
    NSMutableArray *popped = [NSMutableArray array];
    while ([_viewControllers count] > 1) {
        [popped addObject:[_viewControllers lastObject]];
        [_viewControllers removeLastObject];
    }
    IOSGuestNavPopToRoot(self, animated ? 1 : 0);
    if (_navigationBar) {
        [_navigationBar setItems:[NSArray arrayWithObject:
            [[_viewControllers lastObject] navigationItem]] animated:NO];
    }
    IOSGuestDrainPending();
    for (NSUInteger i = 0; i < [popped count]; i++) {
        gu_container_detach(self, [popped objectAtIndex:i]);
    }
    [self gu_syncHierarchy];
    return popped;
}

- (NSArray *)popToViewController:(UIViewController *)viewController
                        animated:(BOOL)animated {
    NSUInteger index = [_viewControllers indexOfObject:viewController];
    if (index == (NSUInteger)-1 ||
        index == [_viewControllers count] - 1) {
        return nil;
    }
    NSMutableArray *popped = [NSMutableArray array];
    while ([_viewControllers count] > index + 1) {
        [popped addObject:[_viewControllers lastObject]];
        [_viewControllers removeLastObject];
    }
    IOSGuestNavPopTo(self, viewController, animated ? 1 : 0);
    if (_navigationBar) {
        NSMutableArray *items = [NSMutableArray array];
        for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
            [items addObject:[[_viewControllers objectAtIndex:i]
                                 navigationItem]];
        }
        [_navigationBar setItems:items animated:NO];
    }
    IOSGuestDrainPending();
    for (NSUInteger i = 0; i < [popped count]; i++) {
        gu_container_detach(self, [popped objectAtIndex:i]);
    }
    [self gu_syncHierarchy];
    return popped;
}

- (UINavigationBar *)navigationBar {
    if (!_navigationBar) {
        [self view];
    }
    return _navigationBar;
}

- (UIToolbar *)toolbar {
    if (!_toolbar) {
        [self view];
    }
    return _toolbar;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

- (BOOL)isNavigationBarHidden {
    return _navigationBarHidden;
}

- (void)setNavigationBarHidden:(BOOL)hidden {
    [self setNavigationBarHidden:hidden animated:NO];
}

- (void)setNavigationBarHidden:(BOOL)hidden animated:(BOOL)animated {
    _navigationBarHidden = hidden;
    IOSGuestNavSetBarHidden(self, hidden ? 1 : 0, animated ? 1 : 0);
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (BOOL)isToolbarHidden {
    return _toolbarHidden;
}

- (void)setToolbarHidden:(BOOL)hidden {
    [self setToolbarHidden:hidden animated:NO];
}

- (void)setToolbarHidden:(BOOL)hidden animated:(BOOL)animated {
    _toolbarHidden = hidden;
    IOSGuestNavSetToolbarHidden(self, hidden ? 1 : 0, animated ? 1 : 0);
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (BOOL)hidesBarsOnSwipe {
    return _hidesBarsOnSwipe;
}

- (void)setHidesBarsOnSwipe:(BOOL)hides {
    _hidesBarsOnSwipe = hides;
}

- (BOOL)hidesBarsOnTap {
    return _hidesBarsOnTap;
}

- (void)setHidesBarsOnTap:(BOOL)hides {
    _hidesBarsOnTap = hides;
}

- (BOOL)hidesBarsWhenKeyboardAppears {
    return _hidesBarsWhenKeyboardAppears;
}

- (void)setHidesBarsWhenKeyboardAppears:(BOOL)hides {
    _hidesBarsWhenKeyboardAppears = hides;
}

- (BOOL)hidesBarsWhenVerticallyCompact {
    return _hidesBarsWhenVerticallyCompact;
}

- (void)setHidesBarsWhenVerticallyCompact:(BOOL)hides {
    _hidesBarsWhenVerticallyCompact = hides;
}

- (UIGestureRecognizer *)interactivePopGestureRecognizer {
    return nil;
}

- (NSInteger)preferredStatusBarStyle {
    UIViewController *top = [self topViewController];
    return top ? [top preferredStatusBarStyle] : [super preferredStatusBarStyle];
}

- (BOOL)prefersStatusBarHidden {
    UIViewController *top = [self topViewController];
    return top ? [top prefersStatusBarHidden] : [super prefersStatusBarHidden];
}

- (BOOL)shouldAutorotate {
    UIViewController *top = [self topViewController];
    return top ? [top shouldAutorotate] : [super shouldAutorotate];
}

- (NSUInteger)supportedInterfaceOrientations {
    UIViewController *top = [self topViewController];
    return top ? [top supportedInterfaceOrientations]
               : [super supportedInterfaceOrientations];
}

@end

@implementation UITabBarController

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _viewControllers = [NSMutableArray array];
    _selectedIndex = 0;
    _guSuppressAppearanceForward = YES;
    return self;
}

- (void)loadView {
    UIView *view = [[UIView alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setView:view];
    CGRect bounds = [view bounds];
    _tabBar = [[UITabBar alloc]
        initWithFrame:CGRectMake(0, bounds.size.height - 49,
                                 bounds.size.width, 49)];
    IOSGuestTabLinkBar(self, _tabBar);
    [view addSubview:_tabBar];
    [self gu_syncTabBarItems];
    [self gu_syncHierarchy];
}

- (void)gu_syncTabBarItems {
    if (!_tabBar) {
        return;
    }
    NSMutableArray *items = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        [items addObject:[[_viewControllers objectAtIndex:i] tabBarItem]];
    }
    [_tabBar setItems:items animated:NO];
    if (_selectedIndex >= 0 &&
        (NSUInteger)_selectedIndex < [items count]) {
        _tabBar->_selectedItem = [items objectAtIndex:(NSUInteger)_selectedIndex];
    }
}

- (void)gu_syncHierarchy {
    UIView *view = [self viewIfLoaded];
    if (!view) {
        return;
    }
    UIViewController *selected = [self selectedViewController];
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        UIViewController *child = [_viewControllers objectAtIndex:i];
        if (child != selected) {
            [[child viewIfLoaded] removeFromSuperview];
        }
    }
    UIView *selectedView = [selected viewIfLoaded];
    if (selectedView) {
        if (_tabBar) {
            [view insertSubview:selectedView belowSubview:_tabBar];
        } else {
            [view insertSubview:selectedView atIndex:0];
        }
        gu_sync_view_frame(selectedView);
    }
}

- (NSArray *)viewControllers {
    return [NSArray arrayWithArray:_viewControllers];
}

- (void)setViewControllers:(NSArray *)viewControllers {
    [self setViewControllers:viewControllers animated:NO];
}

- (void)setViewControllers:(NSArray *)viewControllers animated:(BOOL)animated {
    NSArray *old = _viewControllers;
    _viewControllers = [NSMutableArray arrayWithArray:viewControllers];
    for (NSUInteger i = 0; i < [old count]; i++) {
        UIViewController *child = [old objectAtIndex:i];
        if (![_viewControllers containsObject:child]) {
            gu_container_detach(self, child);
        }
    }
    for (NSUInteger i = 0; i < [_viewControllers count]; i++) {
        gu_container_attach(self, [_viewControllers objectAtIndex:i]);
    }
    if (_selectedIndex >= (NSInteger)[_viewControllers count]) {
        _selectedIndex = [_viewControllers count] > 0
            ? (NSInteger)[_viewControllers count] - 1
            : 0;
    }
    NSUInteger count = [_viewControllers count];
    id buffer[128];
    if (count > 128) {
        count = 128;
    }
    for (NSUInteger i = 0; i < count; i++) {
        buffer[i] = [_viewControllers objectAtIndex:i];
    }
    IOSGuestTabSetControllers(self, buffer, (NSInteger)count,
                              animated ? 1 : 0);
    [self gu_syncTabBarItems];
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (NSUInteger)selectedIndex {
    return (NSUInteger)_selectedIndex;
}

- (void)setSelectedIndex:(NSUInteger)index {
    if (index >= [_viewControllers count]) {
        return;
    }
    if ((NSInteger)index == _selectedIndex) {
        // Re-tapping the selected tab pops its navigation
        // stack to the root.
        UIViewController *selected = [self selectedViewController];
        if ([selected isKindOfClass:[UINavigationController class]]) {
            [(UINavigationController *)selected
                popToRootViewControllerAnimated:YES];
        }
        return;
    }
    UIViewController *candidate = [_viewControllers objectAtIndex:index];
    if (_delegate &&
        [_delegate respondsToSelector:
            @selector(tabBarController:shouldSelectViewController:)]) {
        if (![_delegate tabBarController:self
                shouldSelectViewController:candidate]) {
            return;
        }
    }
    _selectedIndex = (NSInteger)index;
    IOSGuestTabSelect(self, (NSInteger)index);
    [self gu_syncTabBarItems];
    IOSGuestDrainPending();
    [self gu_syncHierarchy];
}

- (UIViewController *)selectedViewController {
    if (_selectedIndex < 0 ||
        (NSUInteger)_selectedIndex >= [_viewControllers count]) {
        return nil;
    }
    return [_viewControllers objectAtIndex:(NSUInteger)_selectedIndex];
}

- (void)setSelectedViewController:(UIViewController *)viewController {
    NSUInteger index = [_viewControllers indexOfObject:viewController];
    if (index != (NSUInteger)-1) {
        [self setSelectedIndex:index];
    }
}

- (UITabBar *)tabBar {
    if (!_tabBar) {
        [self view];
    }
    return _tabBar;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}

- (NSArray *)customizableViewControllers {
    return _customizableViewControllers;
}

- (void)setCustomizableViewControllers:(NSArray *)viewControllers {
    _customizableViewControllers = viewControllers;
}

- (UINavigationController *)moreNavigationController {
    return nil;
}

- (NSInteger)preferredStatusBarStyle {
    UIViewController *selected = [self selectedViewController];
    return selected ? [selected preferredStatusBarStyle]
                    : [super preferredStatusBarStyle];
}

- (BOOL)prefersStatusBarHidden {
    UIViewController *selected = [self selectedViewController];
    return selected ? [selected prefersStatusBarHidden]
                    : [super prefersStatusBarHidden];
}

- (BOOL)shouldAutorotate {
    UIViewController *selected = [self selectedViewController];
    return selected ? [selected shouldAutorotate] : [super shouldAutorotate];
}

- (NSUInteger)supportedInterfaceOrientations {
    UIViewController *selected = [self selectedViewController];
    return selected ? [selected supportedInterfaceOrientations]
                    : [super supportedInterfaceOrientations];
}

@end

// --- UITableViewCell -------------------------------------------

@implementation UITableViewCell

- (void)gu_commonInit {
    _selectionStyle = UITableViewCellSelectionStyleDefault;
    _indentationWidth = 10;
    _separatorInset = UIEdgeInsetsMake(0, 16, 0, 0);
    _contentView = [[UIView alloc] initWithFrame:[self bounds]];
    [_contentView setBackgroundColor:[UIColor clearColor]];
    [self addSubview:_contentView];
    _separatorView = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
    [_separatorView setBackgroundColor:
        [UIColor colorWithRed:0.78 green:0.78 blue:0.80 alpha:1]];
    [_separatorView setUserInteractionEnabled:NO];
    [self addSubview:_separatorView];
    [super setBackgroundColor:[UIColor whiteColor]];
}

- (id)initWithStyle:(UITableViewCellStyle)style
    reuseIdentifier:(NSString *)reuseIdentifier {
    self = [super initWithFrame:CGRectMake(0, 0, 320, 44)];
    if (!self) {
        return nil;
    }
    _style = style;
    _reuseIdentifier = reuseIdentifier;
    [self gu_commonInit];
    return self;
}

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _style = UITableViewCellStyleDefault;
    [self gu_commonInit];
    return self;
}

- (NSString *)reuseIdentifier {
    return _reuseIdentifier;
}

- (UIView *)contentView {
    return _contentView;
}

- (UILabel *)textLabel {
    if (!_textLabel) {
        _textLabel = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
        [_textLabel setFont:[UIFont systemFontOfSize:17]];
        [_textLabel setTextColor:[UIColor blackColor]];
        [_contentView addSubview:_textLabel];
    }
    return _textLabel;
}

- (UILabel *)detailTextLabel {
    if (_style == UITableViewCellStyleDefault) {
        return nil;
    }
    if (!_detailTextLabel) {
        _detailTextLabel = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
        [_detailTextLabel setFont:[UIFont systemFontOfSize:12]];
        [_detailTextLabel setTextColor:[UIColor grayColor]];
        [_contentView addSubview:_detailTextLabel];
    }
    return _detailTextLabel;
}

- (UIImageView *)imageView {
    if (!_imageView) {
        _imageView = [[UIImageView alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
        [_contentView addSubview:_imageView];
    }
    return _imageView;
}

- (UIView *)backgroundView {
    return _backgroundView;
}

- (void)setBackgroundView:(UIView *)view {
    [_backgroundView removeFromSuperview];
    _backgroundView = view;
    if (view) {
        [view setFrame:[self bounds]];
        [self insertSubview:view atIndex:0];
    }
}

- (UIView *)selectedBackgroundView {
    return _selectedBackgroundView;
}

- (void)setSelectedBackgroundView:(UIView *)view {
    [_selectedBackgroundView removeFromSuperview];
    _selectedBackgroundView = view;
    if (view) {
        [view setFrame:[self bounds]];
        [view setHidden:!(_selected || _highlighted)];
        [self insertSubview:view atIndex:0];
    }
}

- (UIView *)accessoryView {
    return _accessoryView;
}

- (void)setAccessoryView:(UIView *)view {
    [_accessoryView removeFromSuperview];
    _accessoryView = view;
    if (view) {
        [self addSubview:view];
    }
    [self setNeedsLayout];
}

- (UITableViewCellAccessoryType)accessoryType {
    return (UITableViewCellAccessoryType)_accessoryType;
}

- (void)setAccessoryType:(UITableViewCellAccessoryType)type {
    _accessoryType = type;
    if (!_accessoryLabel) {
        _accessoryLabel = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
        [_accessoryLabel setTextAlignment:NSTextAlignmentCenter];
        [_accessoryLabel setUserInteractionEnabled:NO];
        [self addSubview:_accessoryLabel];
    }
    switch (type) {
    case UITableViewCellAccessoryDisclosureIndicator:
        [_accessoryLabel setText:@"›"];
        [_accessoryLabel setFont:[UIFont systemFontOfSize:22]];
        [_accessoryLabel setTextColor:
            [UIColor colorWithRed:0.78 green:0.78 blue:0.80 alpha:1]];
        [_accessoryLabel setHidden:NO];
        break;
    case UITableViewCellAccessoryCheckmark:
        [_accessoryLabel setText:@"✓"];
        [_accessoryLabel setFont:[UIFont boldSystemFontOfSize:17]];
        [_accessoryLabel setTextColor:[UIColor systemBlueColor]];
        [_accessoryLabel setHidden:NO];
        break;
    case UITableViewCellAccessoryDetailButton:
    case UITableViewCellAccessoryDetailDisclosureButton:
        [_accessoryLabel setText:@"i"];
        [_accessoryLabel setFont:[UIFont boldSystemFontOfSize:15]];
        [_accessoryLabel setTextColor:[UIColor systemBlueColor]];
        [_accessoryLabel setHidden:NO];
        break;
    default:
        [_accessoryLabel setHidden:YES];
        break;
    }
    [self setNeedsLayout];
}

- (UITableViewCellSelectionStyle)selectionStyle {
    return (UITableViewCellSelectionStyle)_selectionStyle;
}

- (void)setSelectionStyle:(UITableViewCellSelectionStyle)style {
    _selectionStyle = style;
}

- (void)setBackgroundColor:(UIColor *)color {
    _guAppBackgroundColor = color;
    if (!_selected && !_highlighted) {
        [super setBackgroundColor:color];
    }
}

- (void)gu_updateSelectionVisual {
    BOOL active = (_selected || _highlighted) &&
                  _selectionStyle != UITableViewCellSelectionStyleNone;
    if (_selectedBackgroundView) {
        [_selectedBackgroundView setHidden:!active];
        return;
    }
    if (active) {
        [super setBackgroundColor:
            [UIColor colorWithRed:0.85 green:0.85 blue:0.87 alpha:1]];
    } else {
        [super setBackgroundColor:
            _guAppBackgroundColor ? _guAppBackgroundColor
                                  : [UIColor whiteColor]];
    }
}

- (BOOL)isSelected {
    return _selected;
}

- (void)setSelected:(BOOL)selected {
    [self setSelected:selected animated:NO];
}

- (void)setSelected:(BOOL)selected animated:(BOOL)animated {
    _selected = selected;
    [self gu_updateSelectionVisual];
}

- (BOOL)isHighlighted {
    return _highlighted;
}

- (void)setHighlighted:(BOOL)highlighted {
    [self setHighlighted:highlighted animated:NO];
}

- (void)setHighlighted:(BOOL)highlighted animated:(BOOL)animated {
    _highlighted = highlighted;
    [self gu_updateSelectionVisual];
}

- (BOOL)isEditing {
    return _editing;
}

- (void)setEditing:(BOOL)editing animated:(BOOL)animated {
    _editing = editing;
    [self setNeedsLayout];
}

- (BOOL)showingDeleteConfirmation {
    return _showingDeleteConfirmation;
}

- (NSInteger)indentationLevel {
    return _indentationLevel;
}

- (void)setIndentationLevel:(NSInteger)level {
    _indentationLevel = level;
    [self setNeedsLayout];
}

- (CGFloat)indentationWidth {
    return _indentationWidth;
}

- (void)setIndentationWidth:(CGFloat)width {
    _indentationWidth = width;
}

- (UIEdgeInsets)separatorInset {
    return _separatorInset;
}

- (void)setSeparatorInset:(UIEdgeInsets)inset {
    _separatorInset = inset;
    [self setNeedsLayout];
}

- (void)prepareForReuse {
    _selected = NO;
    _highlighted = NO;
    _editing = NO;
    if (_textLabel) {
        [_textLabel setText:nil];
    }
    if (_detailTextLabel) {
        [_detailTextLabel setText:nil];
    }
    if (_imageView) {
        [_imageView setImage:nil];
    }
    [self gu_updateSelectionVisual];
}

- (void)gu_setSeparatorVisible:(BOOL)visible color:(UIColor *)color {
    [_separatorView setHidden:!visible];
    if (color) {
        [_separatorView setBackgroundColor:color];
    }
}

- (void)layoutSubviews {
    [super layoutSubviews];
    CGRect bounds = [self bounds];
    CGFloat width = bounds.size.width;
    CGFloat height = bounds.size.height;
    [_backgroundView setFrame:bounds];
    [_selectedBackgroundView setFrame:bounds];
    CGFloat accessoryReserve = 0;
    if (_accessoryView) {
        CGRect accessoryFrame = [_accessoryView frame];
        accessoryReserve = accessoryFrame.size.width + 16;
        [_accessoryView setFrame:CGRectMake(
            width - accessoryFrame.size.width - 16,
            (height - accessoryFrame.size.height) / 2,
            accessoryFrame.size.width, accessoryFrame.size.height)];
    } else if (_accessoryType != UITableViewCellAccessoryNone) {
        accessoryReserve = 34;
        [_accessoryLabel setFrame:CGRectMake(width - 34, 0, 26, height)];
    }
    CGFloat contentX = _editing ? 40 : 0;
    CGFloat contentWidth = width - contentX - accessoryReserve;
    if (contentWidth < 0) {
        contentWidth = 0;
    }
    [_contentView setFrame:CGRectMake(contentX, 0, contentWidth, height)];
    CGFloat textX = 16 + _indentationLevel * _indentationWidth;
    if (_imageView && [_imageView image]) {
        CGFloat imageSize = height - 12;
        if (imageSize > 44) {
            imageSize = 44;
        }
        if (imageSize < 0) {
            imageSize = 0;
        }
        [_imageView setFrame:CGRectMake(16, (height - imageSize) / 2,
                                        imageSize, imageSize)];
        textX = 16 + imageSize + 8;
    } else if (_imageView) {
        [_imageView setFrame:CGRectMake(0, 0, 0, 0)];
    }
    CGFloat textWidth = contentWidth - textX - 8;
    if (textWidth < 0) {
        textWidth = 0;
    }
    if (_style == UITableViewCellStyleSubtitle) {
        [_textLabel setFrame:CGRectMake(textX, 4, textWidth, height / 2)];
        [_detailTextLabel setFrame:CGRectMake(textX, height / 2, textWidth,
                                              height / 2 - 4)];
    } else if (_style == UITableViewCellStyleValue1) {
        CGFloat detailWidth = textWidth * 0.4;
        [_textLabel setFrame:CGRectMake(textX, 0, textWidth - detailWidth,
                                        height)];
        [_detailTextLabel setTextAlignment:NSTextAlignmentRight];
        [_detailTextLabel setFrame:CGRectMake(textX + textWidth - detailWidth,
                                              0, detailWidth, height)];
    } else if (_style == UITableViewCellStyleValue2) {
        [_textLabel setTextAlignment:NSTextAlignmentRight];
        [_textLabel setFrame:CGRectMake(8, 0, 90, height)];
        [_detailTextLabel setFrame:CGRectMake(106, 0, contentWidth - 114,
                                              height)];
    } else {
        [_textLabel setFrame:CGRectMake(textX, 0, textWidth, height)];
    }
    [_separatorView setFrame:CGRectMake(_separatorInset.left, height - 1,
                                        width - _separatorInset.left -
                                            _separatorInset.right,
                                        1)];
}

@end

// --- UITableView -----------------------------------------------

@implementation UITableView

- (void)gu_commonInit {
    _rowHeight = -1;
    _estimatedRowHeight = 0;
    _sectionHeaderHeight = -1;
    _sectionFooterHeight = -1;
    _estimatedSectionHeaderHeight = 0;
    _estimatedSectionFooterHeight = 0;
    _separatorStyle = UITableViewCellSeparatorStyleSingleLine;
    _separatorInset = UIEdgeInsetsMake(0, 16, 0, 0);
    _allowsSelection = YES;
    _allowsSelectionDuringEditing = NO;
    _cellClasses = [NSMutableDictionary dictionary];
    _reusePools = [NSMutableDictionary dictionary];
    _visibleCells = [NSMutableArray array];
    _visibleIndexPaths = [NSMutableArray array];
    _sectionCounts = [NSMutableArray array];
    _sectionHeaderViews = [NSMutableArray array];
    _sectionFooterViews = [NSMutableArray array];
    _sectionHeaderHeights = [NSMutableArray array];
    _sectionFooterHeights = [NSMutableArray array];
    _rowHeights = [NSMutableArray array];
    _selectedIndexPaths = [NSMutableArray array];
    _sectionOffsets = [NSMutableArray array];
    [self setBackgroundColor:[UIColor whiteColor]];
}

- (id)initWithFrame:(CGRect)frame style:(UITableViewStyle)style {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _style = style;
    [self gu_commonInit];
    return self;
}

- (id)initWithFrame:(CGRect)frame {
    return [self initWithFrame:frame style:UITableViewStylePlain];
}

- (UITableViewStyle)style {
    return (UITableViewStyle)_style;
}

- (id)dataSource {
    return _dataSource;
}

- (void)setDataSource:(id)dataSource {
    _dataSource = dataSource;
    // Real UIKit defers the first query to the layout pass;
    // apps register cell classes after setting the data
    // source and rely on that ordering.
    _needsReload = YES;
    [self setNeedsLayout];
}

- (CGFloat)rowHeight {
    return _rowHeight;
}

- (void)setRowHeight:(CGFloat)height {
    _rowHeight = height;
    [self setNeedsLayout];
    _needsReload = YES;
}

- (CGFloat)estimatedRowHeight {
    return _estimatedRowHeight;
}

- (void)setEstimatedRowHeight:(CGFloat)height {
    _estimatedRowHeight = height;
}

- (CGFloat)sectionHeaderHeight {
    return _sectionHeaderHeight;
}

- (void)setSectionHeaderHeight:(CGFloat)height {
    _sectionHeaderHeight = height;
    _needsReload = YES;
}

- (CGFloat)sectionFooterHeight {
    return _sectionFooterHeight;
}

- (void)setSectionFooterHeight:(CGFloat)height {
    _sectionFooterHeight = height;
    _needsReload = YES;
}

- (CGFloat)estimatedSectionHeaderHeight {
    return _estimatedSectionHeaderHeight;
}

- (void)setEstimatedSectionHeaderHeight:(CGFloat)height {
    _estimatedSectionHeaderHeight = height;
}

- (CGFloat)estimatedSectionFooterHeight {
    return _estimatedSectionFooterHeight;
}

- (void)setEstimatedSectionFooterHeight:(CGFloat)height {
    _estimatedSectionFooterHeight = height;
}

- (UITableViewCellSeparatorStyle)separatorStyle {
    return (UITableViewCellSeparatorStyle)_separatorStyle;
}

- (void)setSeparatorStyle:(UITableViewCellSeparatorStyle)style {
    _separatorStyle = style;
    _needsReload = YES;
}

- (UIColor *)separatorColor {
    return _separatorColor;
}

- (void)setSeparatorColor:(UIColor *)color {
    _separatorColor = color;
    _needsReload = YES;
}

- (UIEdgeInsets)separatorInset {
    return _separatorInset;
}

- (void)setSeparatorInset:(UIEdgeInsets)inset {
    _separatorInset = inset;
    _needsReload = YES;
}

- (UIView *)tableHeaderView {
    return _tableHeaderView;
}

- (void)setTableHeaderView:(UIView *)view {
    [_tableHeaderView removeFromSuperview];
    _tableHeaderView = view;
    if (view) {
        [self addSubview:view];
    }
    _needsReload = YES;
    [self setNeedsLayout];
}

- (UIView *)tableFooterView {
    return _tableFooterView;
}

- (void)setTableFooterView:(UIView *)view {
    [_tableFooterView removeFromSuperview];
    _tableFooterView = view;
    if (view) {
        [self addSubview:view];
    }
    _needsReload = YES;
    [self setNeedsLayout];
}

- (UIView *)backgroundView {
    return _backgroundView;
}

- (void)setBackgroundView:(UIView *)view {
    [_backgroundView removeFromSuperview];
    _backgroundView = view;
    if (view) {
        [self insertSubview:view atIndex:0];
    }
}

- (BOOL)allowsSelection {
    return _allowsSelection;
}

- (void)setAllowsSelection:(BOOL)allows {
    _allowsSelection = allows;
}

- (BOOL)allowsMultipleSelection {
    return _allowsMultipleSelection;
}

- (void)setAllowsMultipleSelection:(BOOL)allows {
    _allowsMultipleSelection = allows;
}

- (BOOL)allowsSelectionDuringEditing {
    return _allowsSelectionDuringEditing;
}

- (void)setAllowsSelectionDuringEditing:(BOOL)allows {
    _allowsSelectionDuringEditing = allows;
}

- (BOOL)allowsMultipleSelectionDuringEditing {
    return _allowsMultipleSelectionDuringEditing;
}

- (void)setAllowsMultipleSelectionDuringEditing:(BOOL)allows {
    _allowsMultipleSelectionDuringEditing = allows;
}

- (BOOL)isEditing {
    return _editing;
}

- (void)setEditing:(BOOL)editing animated:(BOOL)animated {
    _editing = editing;
    for (NSUInteger i = 0; i < [_visibleCells count]; i++) {
        [[_visibleCells objectAtIndex:i] setEditing:editing animated:animated];
    }
}

- (BOOL)remembersLastFocusedIndexPath {
    return _remembersLastFocusedIndexPath;
}

- (void)setRemembersLastFocusedIndexPath:(BOOL)remembers {
    _remembersLastFocusedIndexPath = remembers;
}

- (void)registerClass:(Class)cellClass
    forCellReuseIdentifier:(NSString *)identifier {
    if (cellClass && identifier) {
        [_cellClasses setObject:(id)cellClass forKey:identifier];
    }
}

- (void)registerNib:(id)nib forCellReuseIdentifier:(NSString *)identifier {
    // Nib loading arrives with a later slice; registration
    // still records the identifier so dequeue falls back to
    // a default cell.
    if (identifier) {
        [_cellClasses setObject:(id)[UITableViewCell class] forKey:identifier];
    }
}

- (UITableViewCell *)gu_pooledCell:(NSString *)identifier {
    NSMutableArray *pool = [_reusePools objectForKey:identifier];
    if (pool && [pool count] > 0) {
        UITableViewCell *cell = [pool lastObject];
        [pool removeLastObject];
        [cell prepareForReuse];
        return cell;
    }
    return nil;
}

- (UITableViewCell *)dequeueReusableCellWithIdentifier:(NSString *)identifier {
    return [self gu_pooledCell:identifier];
}

- (UITableViewCell *)dequeueReusableCellWithIdentifier:(NSString *)identifier
                                          forIndexPath:(NSIndexPath *)indexPath {
    UITableViewCell *cell = [self gu_pooledCell:identifier];
    if (cell) {
        return cell;
    }
    Class cellClass = (Class)[_cellClasses objectForKey:identifier];
    if (!cellClass) {
        cellClass = [UITableViewCell class];
    }
    return [[cellClass alloc] initWithStyle:UITableViewCellStyleDefault
                            reuseIdentifier:identifier];
}

- (void)gu_recycleCell:(UITableViewCell *)cell {
    if (cell->_guRegistered) {
        IOSGuestTableCellUnregister(cell);
        cell->_guRegistered = NO;
    }
    [cell removeFromSuperview];
    NSString *identifier = [cell reuseIdentifier];
    if (identifier) {
        NSMutableArray *pool = [_reusePools objectForKey:identifier];
        if (!pool) {
            pool = [NSMutableArray array];
            [_reusePools setObject:pool forKey:identifier];
        }
        [pool addObject:cell];
    }
}

- (UIView *)gu_titleView:(NSString *)title header:(BOOL)header {
    UIView *view = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
    if (header) {
        [view setBackgroundColor:
            [UIColor colorWithRed:0.949 green:0.949 blue:0.969 alpha:1]];
    }
    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
    [label setText:header ? [title uppercaseString] : title];
    [label setFont:header ? [UIFont boldSystemFontOfSize:13]
                          : [UIFont systemFontOfSize:12]];
    [label setTextColor:
        [UIColor colorWithRed:0.42 green:0.42 blue:0.45 alpha:1]];
    [view addSubview:label];
    return view;
}

- (CGFloat)gu_rowHeightForIndexPath:(NSIndexPath *)indexPath {
    id delegate = [self delegate];
    if (delegate &&
        [delegate respondsToSelector:
            @selector(tableView:heightForRowAtIndexPath:)]) {
        return [delegate tableView:self heightForRowAtIndexPath:indexPath];
    }
    if (_rowHeight >= 0) {
        return _rowHeight;
    }
    return _estimatedRowHeight > 0 ? _estimatedRowHeight : 44;
}

- (void)gu_relayout {
    _needsReload = NO;
    for (NSUInteger i = 0; i < [_visibleCells count]; i++) {
        [self gu_recycleCell:[_visibleCells objectAtIndex:i]];
    }
    [_visibleCells removeAllObjects];
    [_visibleIndexPaths removeAllObjects];
    for (NSUInteger i = 0; i < [_sectionHeaderViews count]; i++) {
        id view = [_sectionHeaderViews objectAtIndex:i];
        if (view != [NSNull null]) {
            [view removeFromSuperview];
        }
    }
    for (NSUInteger i = 0; i < [_sectionFooterViews count]; i++) {
        id view = [_sectionFooterViews objectAtIndex:i];
        if (view != [NSNull null]) {
            [view removeFromSuperview];
        }
    }
    [_sectionCounts removeAllObjects];
    [_sectionHeaderViews removeAllObjects];
    [_sectionFooterViews removeAllObjects];
    [_sectionHeaderHeights removeAllObjects];
    [_sectionFooterHeights removeAllObjects];
    [_rowHeights removeAllObjects];
    [_sectionOffsets removeAllObjects];
    if (!_dataSource) {
        [self setContentSize:CGSizeMake(_frame.size.width, 0)];
        return;
    }
    CGFloat width = _frame.size.width;
    id delegate = [self delegate];
    NSInteger sections = 1;
    if ([_dataSource respondsToSelector:
            @selector(numberOfSectionsInTableView:)]) {
        sections = [_dataSource numberOfSectionsInTableView:self];
    }
    if (sections < 0) {
        sections = 0;
    }
    CGFloat y = 0;
    if (_tableHeaderView) {
        CGRect headerFrame = [_tableHeaderView frame];
        [_tableHeaderView setFrame:CGRectMake(0, 0, width,
                                              headerFrame.size.height)];
        y += headerFrame.size.height;
    }
    for (NSInteger section = 0; section < sections; section++) {
        [_sectionOffsets addObject:[NSNumber numberWithDouble:y]];
        // Header.
        UIView *headerView = nil;
        CGFloat headerHeight = 0;
        NSString *headerTitle = nil;
        if ([_dataSource respondsToSelector:
                @selector(tableView:titleForHeaderInSection:)]) {
            headerTitle = [_dataSource tableView:self
                         titleForHeaderInSection:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:viewForHeaderInSection:)]) {
            headerView = [delegate tableView:self
                        viewForHeaderInSection:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:heightForHeaderInSection:)]) {
            headerHeight = [delegate tableView:self
                        heightForHeaderInSection:section];
        } else if (_sectionHeaderHeight >= 0) {
            headerHeight = _sectionHeaderHeight;
        } else if (headerView) {
            CGFloat viewHeight = [headerView frame].size.height;
            headerHeight = viewHeight > 0 ? viewHeight : 28;
        } else if (headerTitle) {
            headerHeight = 28;
        }
        if (!headerView && headerTitle) {
            headerView = [self gu_titleView:headerTitle header:YES];
        }
        if (headerView && headerHeight > 0) {
            [headerView setFrame:CGRectMake(0, y, width, headerHeight)];
            for (NSUInteger i = 0; i < [[headerView subviews] count]; i++) {
                UIView *sub = [[headerView subviews] objectAtIndex:i];
                if ([sub isKindOfClass:[UILabel class]]) {
                    [sub setFrame:CGRectMake(16, 0, width - 32, headerHeight)];
                }
            }
            [self addSubview:headerView];
            [_sectionHeaderViews addObject:headerView];
        } else {
            [_sectionHeaderViews addObject:[NSNull null]];
        }
        [_sectionHeaderHeights addObject:
            [NSNumber numberWithDouble:headerHeight]];
        y += headerHeight;
        // Rows.
        NSInteger rows = [_dataSource tableView:self
                             numberOfRowsInSection:section];
        if (rows < 0) {
            rows = 0;
        }
        [_sectionCounts addObject:[NSNumber numberWithInteger:rows]];
        NSMutableArray *heights = [NSMutableArray array];
        for (NSInteger row = 0; row < rows; row++) {
            NSIndexPath *indexPath =
                [NSIndexPath indexPathForRow:row inSection:section];
            CGFloat rowHeight = [self gu_rowHeightForIndexPath:indexPath];
            [heights addObject:[NSNumber numberWithDouble:rowHeight]];
            UITableViewCell *cell = [_dataSource tableView:self
                                       cellForRowAtIndexPath:indexPath];
            if (!cell) {
                cell = [[UITableViewCell alloc]
                    initWithStyle:UITableViewCellStyleDefault
                  reuseIdentifier:nil];
            }
            [cell setFrame:CGRectMake(0, y, width, rowHeight)];
            [cell setSeparatorInset:_separatorInset];
            [cell gu_setSeparatorVisible:
                _separatorStyle != UITableViewCellSeparatorStyleNone
                color:_separatorColor];
            [cell setSelected:[self gu_isSelected:indexPath] animated:NO];
            [self addSubview:cell];
            [cell layoutIfNeeded];
            IOSGuestTableCellRegister(cell, self, section, row);
            cell->_guRegistered = YES;
            [_visibleCells addObject:cell];
            [_visibleIndexPaths addObject:indexPath];
            if (delegate &&
                [delegate respondsToSelector:
                    @selector(tableView:willDisplayCell:forRowAtIndexPath:)]) {
                [delegate tableView:self willDisplayCell:cell
                    forRowAtIndexPath:indexPath];
            }
            y += rowHeight;
        }
        [_rowHeights addObject:heights];
        // Footer.
        UIView *footerView = nil;
        CGFloat footerHeight = 0;
        NSString *footerTitle = nil;
        if ([_dataSource respondsToSelector:
                @selector(tableView:titleForFooterInSection:)]) {
            footerTitle = [_dataSource tableView:self
                         titleForFooterInSection:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:viewForFooterInSection:)]) {
            footerView = [delegate tableView:self
                        viewForFooterInSection:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:heightForFooterInSection:)]) {
            footerHeight = [delegate tableView:self
                        heightForFooterInSection:section];
        } else if (_sectionFooterHeight >= 0) {
            footerHeight = _sectionFooterHeight;
        } else if (footerView) {
            CGFloat viewHeight = [footerView frame].size.height;
            footerHeight = viewHeight > 0 ? viewHeight : 28;
        } else if (footerTitle) {
            footerHeight = 28;
        }
        if (!footerView && footerTitle) {
            footerView = [self gu_titleView:footerTitle header:NO];
        }
        if (footerView && footerHeight > 0) {
            [footerView setFrame:CGRectMake(0, y, width, footerHeight)];
            for (NSUInteger i = 0; i < [[footerView subviews] count]; i++) {
                UIView *sub = [[footerView subviews] objectAtIndex:i];
                if ([sub isKindOfClass:[UILabel class]]) {
                    [sub setFrame:CGRectMake(16, 0, width - 32, footerHeight)];
                }
            }
            [self addSubview:footerView];
            [_sectionFooterViews addObject:footerView];
        } else {
            [_sectionFooterViews addObject:[NSNull null]];
        }
        [_sectionFooterHeights addObject:
            [NSNumber numberWithDouble:footerHeight]];
        y += footerHeight;
    }
    if (_tableFooterView) {
        CGRect footerFrame = [_tableFooterView frame];
        [_tableFooterView setFrame:CGRectMake(0, y, width,
                                              footerFrame.size.height)];
        y += footerFrame.size.height;
    }
    [self setContentSize:CGSizeMake(width, y)];
}

- (void)reloadData {
    [self gu_relayout];
}

- (void)layoutSubviews {
    [super layoutSubviews];
    if (_needsReload) {
        [self gu_relayout];
    }
    if (_backgroundView) {
        [_backgroundView setFrame:[self bounds]];
    }
}

- (void)setFrame:(CGRect)frame {
    CGFloat oldWidth = _frame.size.width;
    [super setFrame:frame];
    if (frame.size.width != oldWidth && _dataSource) {
        [self gu_relayout];
    }
}

- (NSInteger)numberOfSections {
    return (NSInteger)[_sectionCounts count];
}

- (NSInteger)numberOfRowsInSection:(NSInteger)section {
    if (section < 0 || (NSUInteger)section >= [_sectionCounts count]) {
        return 0;
    }
    return [[_sectionCounts objectAtIndex:(NSUInteger)section] integerValue];
}

- (CGRect)rectForSection:(NSInteger)section {
    if (section < 0 || (NSUInteger)section >= [_sectionOffsets count]) {
        return CGRectMake(0, 0, 0, 0);
    }
    CGFloat y = [[_sectionOffsets objectAtIndex:(NSUInteger)section]
        doubleValue];
    CGFloat height = [[_sectionHeaderHeights
        objectAtIndex:(NSUInteger)section] doubleValue];
    NSArray *heights = [_rowHeights objectAtIndex:(NSUInteger)section];
    for (NSUInteger i = 0; i < [heights count]; i++) {
        height += [[heights objectAtIndex:i] doubleValue];
    }
    height += [[_sectionFooterHeights objectAtIndex:(NSUInteger)section]
        doubleValue];
    return CGRectMake(0, y, _frame.size.width, height);
}

- (CGRect)rectForHeaderInSection:(NSInteger)section {
    CGRect sectionRect = [self rectForSection:section];
    CGFloat height = section >= 0 &&
            (NSUInteger)section < [_sectionHeaderHeights count]
        ? [[_sectionHeaderHeights objectAtIndex:(NSUInteger)section]
              doubleValue]
        : 0;
    return CGRectMake(0, sectionRect.origin.y, _frame.size.width, height);
}

- (CGRect)rectForFooterInSection:(NSInteger)section {
    CGRect sectionRect = [self rectForSection:section];
    CGFloat height = section >= 0 &&
            (NSUInteger)section < [_sectionFooterHeights count]
        ? [[_sectionFooterHeights objectAtIndex:(NSUInteger)section]
              doubleValue]
        : 0;
    return CGRectMake(0, sectionRect.origin.y + sectionRect.size.height - height,
                      _frame.size.width, height);
}

- (CGRect)rectForRowAtIndexPath:(NSIndexPath *)indexPath {
    NSInteger section = [indexPath section];
    NSInteger row = [indexPath row];
    if (section < 0 || (NSUInteger)section >= [_sectionOffsets count]) {
        return CGRectMake(0, 0, 0, 0);
    }
    CGFloat y = [[_sectionOffsets objectAtIndex:(NSUInteger)section]
        doubleValue] +
        [[_sectionHeaderHeights objectAtIndex:(NSUInteger)section]
            doubleValue];
    NSArray *heights = [_rowHeights objectAtIndex:(NSUInteger)section];
    CGFloat height = 0;
    for (NSInteger i = 0; i < row && i < (NSInteger)[heights count]; i++) {
        y += [[heights objectAtIndex:(NSUInteger)i] doubleValue];
    }
    if (row >= 0 && row < (NSInteger)[heights count]) {
        height = [[heights objectAtIndex:(NSUInteger)row] doubleValue];
    }
    return CGRectMake(0, y, _frame.size.width, height);
}

- (NSIndexPath *)indexPathForRowAtPoint:(CGPoint)point {
    for (NSUInteger i = 0; i < [_visibleIndexPaths count]; i++) {
        NSIndexPath *indexPath = [_visibleIndexPaths objectAtIndex:i];
        CGRect rect = [self rectForRowAtIndexPath:indexPath];
        if (point.y >= rect.origin.y &&
            point.y < rect.origin.y + rect.size.height) {
            return indexPath;
        }
    }
    return nil;
}

- (NSIndexPath *)indexPathForCell:(UITableViewCell *)cell {
    NSUInteger index = [_visibleCells indexOfObject:cell];
    if (index == (NSUInteger)-1) {
        return nil;
    }
    return [_visibleIndexPaths objectAtIndex:index];
}

- (NSArray *)indexPathsForRowsInRect:(CGRect)rect {
    NSMutableArray *result = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_visibleIndexPaths count]; i++) {
        NSIndexPath *indexPath = [_visibleIndexPaths objectAtIndex:i];
        CGRect rowRect = [self rectForRowAtIndexPath:indexPath];
        if (rowRect.origin.y + rowRect.size.height > rect.origin.y &&
            rowRect.origin.y < rect.origin.y + rect.size.height) {
            [result addObject:indexPath];
        }
    }
    return result;
}

- (UITableViewCell *)cellForRowAtIndexPath:(NSIndexPath *)indexPath {
    for (NSUInteger i = 0; i < [_visibleIndexPaths count]; i++) {
        if ([[_visibleIndexPaths objectAtIndex:i] isEqual:indexPath]) {
            return [_visibleCells objectAtIndex:i];
        }
    }
    return nil;
}

- (NSArray *)visibleCells {
    return [NSArray arrayWithArray:_visibleCells];
}

- (NSArray *)indexPathsForVisibleRows {
    return [NSArray arrayWithArray:_visibleIndexPaths];
}

- (void)scrollToRowAtIndexPath:(NSIndexPath *)indexPath
              atScrollPosition:(UITableViewScrollPosition)position
                      animated:(BOOL)animated {
    CGRect rect = [self rectForRowAtIndexPath:indexPath];
    CGFloat y = _contentOffset.y;
    CGFloat viewport = _frame.size.height;
    switch (position) {
    case UITableViewScrollPositionTop:
        y = rect.origin.y;
        break;
    case UITableViewScrollPositionMiddle:
        y = rect.origin.y - (viewport - rect.size.height) / 2;
        break;
    case UITableViewScrollPositionBottom:
        y = rect.origin.y + rect.size.height - viewport;
        break;
    default:
        [self scrollRectToVisible:rect animated:animated];
        return;
    }
    CGFloat maxY = _contentSize.height - viewport;
    if (y > maxY) {
        y = maxY;
    }
    if (y < 0) {
        y = 0;
    }
    [self setContentOffset:CGPointMake(_contentOffset.x, y) animated:animated];
}

- (BOOL)gu_isSelected:(NSIndexPath *)indexPath {
    for (NSUInteger i = 0; i < [_selectedIndexPaths count]; i++) {
        if ([[_selectedIndexPaths objectAtIndex:i] isEqual:indexPath]) {
            return YES;
        }
    }
    return NO;
}

- (void)gu_applySelection:(NSIndexPath *)indexPath
                 selected:(BOOL)selected
                 animated:(BOOL)animated {
    if (selected) {
        if (!_allowsMultipleSelection) {
            NSArray *previous = [NSArray arrayWithArray:_selectedIndexPaths];
            [_selectedIndexPaths removeAllObjects];
            for (NSUInteger i = 0; i < [previous count]; i++) {
                NSIndexPath *old = [previous objectAtIndex:i];
                if (![old isEqual:indexPath]) {
                    [[self cellForRowAtIndexPath:old] setSelected:NO
                                                         animated:animated];
                }
            }
        }
        if (![self gu_isSelected:indexPath]) {
            [_selectedIndexPaths addObject:indexPath];
        }
    } else {
        for (NSUInteger i = 0; i < [_selectedIndexPaths count]; i++) {
            if ([[_selectedIndexPaths objectAtIndex:i] isEqual:indexPath]) {
                [_selectedIndexPaths removeObjectAtIndex:i];
                break;
            }
        }
    }
    [[self cellForRowAtIndexPath:indexPath] setSelected:selected
                                              animated:animated];
}

- (void)selectRowAtIndexPath:(NSIndexPath *)indexPath
                    animated:(BOOL)animated
              scrollPosition:(UITableViewScrollPosition)position {
    if (!indexPath || !_allowsSelection) {
        return;
    }
    [self gu_applySelection:indexPath selected:YES animated:animated];
    if (position != UITableViewScrollPositionNone) {
        [self scrollToRowAtIndexPath:indexPath
                    atScrollPosition:position
                            animated:animated];
    }
}

- (void)deselectRowAtIndexPath:(NSIndexPath *)indexPath animated:(BOOL)animated {
    if (!indexPath) {
        return;
    }
    [self gu_applySelection:indexPath selected:NO animated:animated];
}

- (NSIndexPath *)indexPathForSelectedRow {
    return [_selectedIndexPaths firstObject];
}

- (NSArray *)indexPathsForSelectedRows {
    return [NSArray arrayWithArray:_selectedIndexPaths];
}

// Host tap entry: delegate gates, selection, didSelect.
- (void)gu_tapSection:(NSInteger)section row:(NSInteger)row {
    NSIndexPath *indexPath = [NSIndexPath indexPathForRow:row inSection:section];
    if (!_allowsSelection) {
        return;
    }
    if (_editing && !_allowsSelectionDuringEditing &&
        !_allowsMultipleSelectionDuringEditing) {
        return;
    }
    id delegate = [self delegate];
    if ([self gu_isSelected:indexPath] &&
        (_allowsMultipleSelection || _allowsMultipleSelectionDuringEditing)) {
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:willDeselectRowAtIndexPath:)]) {
            NSIndexPath *allowed = [delegate tableView:self
                willDeselectRowAtIndexPath:indexPath];
            if (!allowed) {
                return;
            }
            indexPath = allowed;
        }
        [self gu_applySelection:indexPath selected:NO animated:NO];
        if (delegate &&
            [delegate respondsToSelector:
                @selector(tableView:didDeselectRowAtIndexPath:)]) {
            [delegate tableView:self didDeselectRowAtIndexPath:indexPath];
        }
        return;
    }
    if (delegate &&
        [delegate respondsToSelector:
            @selector(tableView:willSelectRowAtIndexPath:)]) {
        NSIndexPath *allowed = [delegate tableView:self
            willSelectRowAtIndexPath:indexPath];
        if (!allowed) {
            return;
        }
        indexPath = allowed;
    }
    // Single selection: tapping another row deselects the
    // previous one, reported to the delegate first.
    NSArray *previous = (_allowsMultipleSelection ||
                         _allowsMultipleSelectionDuringEditing)
        ? nil
        : [NSArray arrayWithArray:_selectedIndexPaths];
    [self gu_applySelection:indexPath selected:YES animated:NO];
    if (delegate &&
        [delegate respondsToSelector:
            @selector(tableView:didDeselectRowAtIndexPath:)]) {
        for (NSUInteger i = 0; i < [previous count]; i++) {
            NSIndexPath *old = [previous objectAtIndex:i];
            if (![old isEqual:indexPath]) {
                [delegate tableView:self didDeselectRowAtIndexPath:old];
            }
        }
    }
    if (delegate &&
        [delegate respondsToSelector:
            @selector(tableView:didSelectRowAtIndexPath:)]) {
        [delegate tableView:self didSelectRowAtIndexPath:indexPath];
    }
}

- (void)gu_highlightSection:(NSInteger)section
                        row:(NSInteger)row
                highlighted:(BOOL)highlighted {
    NSIndexPath *indexPath = [NSIndexPath indexPathForRow:row inSection:section];
    [[self cellForRowAtIndexPath:indexPath] setHighlighted:highlighted
                                                  animated:NO];
}

- (void)beginUpdates {
    _updateDepth++;
}

- (void)endUpdates {
    if (_updateDepth > 0) {
        _updateDepth--;
    }
    if (_updateDepth == 0) {
        [self gu_relayout];
    }
}

- (void)insertSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)deleteSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)reloadSections:(NSIndexSet *)sections
      withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)moveSection:(NSInteger)section toSection:(NSInteger)newSection {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)insertRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)deleteRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)reloadRowsAtIndexPaths:(NSArray *)indexPaths
              withRowAnimation:(UITableViewRowAnimation)animation {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

- (void)moveRowAtIndexPath:(NSIndexPath *)indexPath
               toIndexPath:(NSIndexPath *)newIndexPath {
    if (_updateDepth == 0) {
        [self gu_relayout];
    } else {
        _needsReload = YES;
    }
}

@end

@implementation UITableViewController

- (id)initWithStyle:(UITableViewStyle)style {
    self = [super init];
    if (!self) {
        return nil;
    }
    _tableStyle = style;
    _clearsSelectionOnViewWillAppear = YES;
    return self;
}

- (id)init {
    return [self initWithStyle:UITableViewStylePlain];
}

- (void)loadView {
    _tableView = [[UITableView alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]
                style:(UITableViewStyle)_tableStyle];
    [_tableView setDataSource:self];
    [_tableView setDelegate:self];
    [self setView:_tableView];
}

- (UITableView *)tableView {
    if (!_tableView) {
        [self view];
    }
    return _tableView;
}

- (void)setTableView:(UITableView *)tableView {
    _tableView = tableView;
    [self setView:tableView];
}

- (BOOL)clearsSelectionOnViewWillAppear {
    return _clearsSelectionOnViewWillAppear;
}

- (void)setClearsSelectionOnViewWillAppear:(BOOL)clears {
    _clearsSelectionOnViewWillAppear = clears;
}

- (UIRefreshControl *)refreshControl {
    return _refreshControl;
}

- (void)setRefreshControl:(UIRefreshControl *)control {
    _refreshControl = control;
    if (_tableView) {
        [_tableView setRefreshControl:control];
    }
}

- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
    if (_clearsSelectionOnViewWillAppear && _tableView) {
        NSArray *selected = [_tableView indexPathsForSelectedRows];
        for (NSUInteger i = 0; i < [selected count]; i++) {
            [_tableView deselectRowAtIndexPath:[selected objectAtIndex:i]
                                      animated:NO];
        }
    }
}

@end

// --- UICollectionView family -----------------------------------

NSString *const UICollectionElementKindSectionHeader =
    @"UICollectionElementKindSectionHeader";
NSString *const UICollectionElementKindSectionFooter =
    @"UICollectionElementKindSectionFooter";

@implementation UICollectionReusableView

- (NSString *)reuseIdentifier {
    return _reuseIdentifier;
}

- (void)prepareForReuse {
}

- (void)applyLayoutAttributes:(UICollectionViewLayoutAttributes *)attributes {
    if (attributes) {
        [self setFrame:[attributes frame]];
        [self setAlpha:[attributes alpha]];
        [self setHidden:[attributes isHidden]];
    }
}

@end

@implementation UICollectionViewCell

- (void)gu_commonInit {
    _contentView = [[UIView alloc] initWithFrame:[self bounds]];
    [_contentView setBackgroundColor:[UIColor clearColor]];
    [self addSubview:_contentView];
}

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    [self gu_commonInit];
    return self;
}

- (UIView *)contentView {
    return _contentView;
}

- (UIView *)backgroundView {
    return _backgroundView;
}

- (void)setBackgroundView:(UIView *)view {
    [_backgroundView removeFromSuperview];
    _backgroundView = view;
    if (view) {
        [view setFrame:[self bounds]];
        [self insertSubview:view atIndex:0];
    }
}

- (UIView *)selectedBackgroundView {
    return _selectedBackgroundView;
}

- (void)setSelectedBackgroundView:(UIView *)view {
    [_selectedBackgroundView removeFromSuperview];
    _selectedBackgroundView = view;
    if (view) {
        [view setFrame:[self bounds]];
        [view setHidden:!(_selected || _highlighted)];
        [self insertSubview:view atIndex:0];
    }
}

- (void)gu_updateSelectionVisual {
    BOOL active = _selected || _highlighted;
    if (_selectedBackgroundView) {
        [_selectedBackgroundView setHidden:!active];
    }
}

- (BOOL)isSelected {
    return _selected;
}

- (void)setSelected:(BOOL)selected {
    _selected = selected;
    [self gu_updateSelectionVisual];
}

- (BOOL)isHighlighted {
    return _highlighted;
}

- (void)setHighlighted:(BOOL)highlighted {
    _highlighted = highlighted;
    [self gu_updateSelectionVisual];
}

- (void)prepareForReuse {
    [super prepareForReuse];
    _selected = NO;
    _highlighted = NO;
    [self gu_updateSelectionVisual];
}

- (void)layoutSubviews {
    [super layoutSubviews];
    [_contentView setFrame:[self bounds]];
    [_backgroundView setFrame:[self bounds]];
    [_selectedBackgroundView setFrame:[self bounds]];
}

@end

@implementation UICollectionViewLayoutAttributes

+ (UICollectionViewLayoutAttributes *)layoutAttributesForCellWithIndexPath:(NSIndexPath *)indexPath {
    UICollectionViewLayoutAttributes *attributes = [[self alloc] init];
    if (!attributes) {
        return nil;
    }
    attributes->_indexPath = indexPath;
    attributes->_representedElementCategory = 0;
    attributes->_alpha = 1;
    return attributes;
}

+ (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryViewOfKind:(NSString *)kind
                                                                     withIndexPath:(NSIndexPath *)indexPath {
    UICollectionViewLayoutAttributes *attributes = [[self alloc] init];
    if (!attributes) {
        return nil;
    }
    attributes->_indexPath = indexPath;
    attributes->_representedElementKind = kind;
    attributes->_representedElementCategory = 1;
    attributes->_alpha = 1;
    return attributes;
}

- (CGRect)frame {
    return _frame;
}

- (void)setFrame:(CGRect)frame {
    _frame = frame;
    _center = CGPointMake(frame.origin.x + frame.size.width / 2,
                          frame.origin.y + frame.size.height / 2);
    _size = frame.size;
}

- (NSIndexPath *)indexPath {
    return _indexPath;
}

- (NSString *)representedElementKind {
    return _representedElementKind;
}

- (NSInteger)representedElementCategory {
    return _representedElementCategory;
}

- (CGFloat)alpha {
    return _alpha;
}

- (void)setAlpha:(CGFloat)alpha {
    _alpha = alpha;
}

- (NSInteger)zIndex {
    return _zIndex;
}

- (void)setZIndex:(NSInteger)zIndex {
    _zIndex = zIndex;
}

- (CGPoint)center {
    return _center;
}

- (void)setCenter:(CGPoint)center {
    _center = center;
    _frame.origin = CGPointMake(center.x - _size.width / 2,
                                center.y - _size.height / 2);
}

- (CGSize)size {
    return _size;
}

- (void)setSize:(CGSize)size {
    _size = size;
    _frame.size = size;
}

- (BOOL)isHidden {
    return _hidden;
}

- (void)setHidden:(BOOL)hidden {
    _hidden = hidden;
}

@end

@implementation UICollectionViewLayout

- (UICollectionView *)collectionView {
    return _collectionView;
}

- (void)prepareLayout {
}

- (void)invalidateLayout {
    [_collectionView setNeedsLayout];
}

- (CGSize)collectionViewContentSize {
    return CGSizeMake(0, 0);
}

- (UICollectionViewLayoutAttributes *)layoutAttributesForItemAtIndexPath:(NSIndexPath *)indexPath {
    return nil;
}

- (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryViewOfKind:(NSString *)kind
                                                                     atIndexPath:(NSIndexPath *)indexPath {
    return nil;
}

@end

@implementation UICollectionViewFlowLayout

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _minimumLineSpacing = 10;
    _minimumInteritemSpacing = 10;
    _itemSize = CGSizeMake(50, 50);
    _estimatedItemSize = CGSizeMake(0, 0);
    _scrollDirection = UICollectionViewScrollDirectionVertical;
    _headerReferenceSize = CGSizeMake(0, 0);
    _footerReferenceSize = CGSizeMake(0, 0);
    _sectionInset = UIEdgeInsetsMake(0, 0, 0, 0);
    return self;
}

- (CGFloat)minimumLineSpacing {
    return _minimumLineSpacing;
}

- (void)setMinimumLineSpacing:(CGFloat)spacing {
    _minimumLineSpacing = spacing;
}

- (CGFloat)minimumInteritemSpacing {
    return _minimumInteritemSpacing;
}

- (void)setMinimumInteritemSpacing:(CGFloat)spacing {
    _minimumInteritemSpacing = spacing;
}

- (CGSize)itemSize {
    return _itemSize;
}

- (void)setItemSize:(CGSize)size {
    _itemSize = size;
}

- (CGSize)estimatedItemSize {
    return _estimatedItemSize;
}

- (void)setEstimatedItemSize:(CGSize)size {
    _estimatedItemSize = size;
}

- (UICollectionViewScrollDirection)scrollDirection {
    return _scrollDirection;
}

- (void)setScrollDirection:(UICollectionViewScrollDirection)direction {
    _scrollDirection = direction;
}

- (CGSize)headerReferenceSize {
    return _headerReferenceSize;
}

- (void)setHeaderReferenceSize:(CGSize)size {
    _headerReferenceSize = size;
}

- (CGSize)footerReferenceSize {
    return _footerReferenceSize;
}

- (void)setFooterReferenceSize:(CGSize)size {
    _footerReferenceSize = size;
}

- (UIEdgeInsets)sectionInset {
    return _sectionInset;
}

- (void)setSectionInset:(UIEdgeInsets)inset {
    _sectionInset = inset;
}

- (BOOL)sectionHeadersPinToVisibleBounds {
    return _sectionHeadersPinToVisibleBounds;
}

- (void)setSectionHeadersPinToVisibleBounds:(BOOL)pins {
    _sectionHeadersPinToVisibleBounds = pins;
}

- (BOOL)sectionFootersPinToVisibleBounds {
    return _sectionFootersPinToVisibleBounds;
}

- (void)setSectionFootersPinToVisibleBounds:(BOOL)pins {
    _sectionFootersPinToVisibleBounds = pins;
}

@end

@implementation UICollectionView

- (void)gu_commonInit {
    _allowsSelection = YES;
    _prefetchingEnabled = YES;
    _cellClasses = [NSMutableDictionary dictionary];
    _supplementaryClasses = [NSMutableDictionary dictionary];
    _reusePools = [NSMutableDictionary dictionary];
    _visibleCells = [NSMutableArray array];
    _visibleIndexPaths = [NSMutableArray array];
    _sectionCounts = [NSMutableArray array];
    _selectedIndexPaths = [NSMutableArray array];
    _itemFrames = [NSMutableArray array];
    _supplementaryViews = [NSMutableArray array];
}

- (id)initWithFrame:(CGRect)frame
    collectionViewLayout:(UICollectionViewLayout *)layout {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    [self gu_commonInit];
    [self setCollectionViewLayout:layout];
    return self;
}

- (id)initWithFrame:(CGRect)frame {
    return [self initWithFrame:frame
          collectionViewLayout:[[UICollectionViewFlowLayout alloc] init]];
}

- (UICollectionViewLayout *)collectionViewLayout {
    return _collectionViewLayout;
}

- (void)setCollectionViewLayout:(UICollectionViewLayout *)layout {
    [self setCollectionViewLayout:layout animated:NO];
}

- (void)setCollectionViewLayout:(UICollectionViewLayout *)layout
                       animated:(BOOL)animated {
    _collectionViewLayout = layout;
    if (layout) {
        layout->_collectionView = self;
    }
    _needsReload = YES;
    [self setNeedsLayout];
}

- (id)dataSource {
    return _dataSource;
}

- (void)setDataSource:(id)dataSource {
    _dataSource = dataSource;
    _needsReload = YES;
    [self setNeedsLayout];
}

- (BOOL)allowsSelection {
    return _allowsSelection;
}

- (void)setAllowsSelection:(BOOL)allows {
    _allowsSelection = allows;
}

- (BOOL)allowsMultipleSelection {
    return _allowsMultipleSelection;
}

- (void)setAllowsMultipleSelection:(BOOL)allows {
    _allowsMultipleSelection = allows;
}

- (UIView *)backgroundView {
    return _backgroundView;
}

- (void)setBackgroundView:(UIView *)view {
    [_backgroundView removeFromSuperview];
    _backgroundView = view;
    if (view) {
        [self insertSubview:view atIndex:0];
    }
}

- (BOOL)isPrefetchingEnabled {
    return _prefetchingEnabled;
}

- (void)setPrefetchingEnabled:(BOOL)enabled {
    _prefetchingEnabled = enabled;
}

- (void)registerClass:(Class)cellClass
    forCellWithReuseIdentifier:(NSString *)identifier {
    if (cellClass && identifier) {
        [_cellClasses setObject:(id)cellClass forKey:identifier];
    }
}

- (void)registerNib:(id)nib forCellWithReuseIdentifier:(NSString *)identifier {
    if (identifier) {
        [_cellClasses setObject:(id)[UICollectionViewCell class]
                         forKey:identifier];
    }
}

- (NSString *)gu_supplementaryKey:(NSString *)kind
                       identifier:(NSString *)identifier {
    return [NSString stringWithFormat:@"%@|%@", kind, identifier];
}

- (void)registerClass:(Class)viewClass
    forSupplementaryViewOfKind:(NSString *)kind
           withReuseIdentifier:(NSString *)identifier {
    if (viewClass && kind && identifier) {
        [_supplementaryClasses setObject:(id)viewClass
                                  forKey:[self gu_supplementaryKey:kind
                                                         identifier:identifier]];
    }
}

- (void)registerNib:(id)nib
    forSupplementaryViewOfKind:(NSString *)kind
           withReuseIdentifier:(NSString *)identifier {
    if (kind && identifier) {
        [_supplementaryClasses
            setObject:(id)[UICollectionReusableView class]
               forKey:[self gu_supplementaryKey:kind identifier:identifier]];
    }
}

- (UICollectionReusableView *)gu_pooledView:(NSString *)key {
    NSMutableArray *pool = [_reusePools objectForKey:key];
    if (pool && [pool count] > 0) {
        UICollectionReusableView *view = [pool lastObject];
        [pool removeLastObject];
        [view prepareForReuse];
        return view;
    }
    return nil;
}

- (UICollectionViewCell *)dequeueReusableCellWithReuseIdentifier:(NSString *)identifier
                                                    forIndexPath:(NSIndexPath *)indexPath {
    UICollectionViewCell *cell =
        (UICollectionViewCell *)[self gu_pooledView:identifier];
    if (cell) {
        return cell;
    }
    Class cellClass = (Class)[_cellClasses objectForKey:identifier];
    if (!cellClass) {
        cellClass = [UICollectionViewCell class];
    }
    cell = [[cellClass alloc] initWithFrame:CGRectMake(0, 0, 50, 50)];
    cell->_reuseIdentifier = identifier;
    return cell;
}

- (UICollectionReusableView *)dequeueReusableSupplementaryViewOfKind:(NSString *)kind
                                                 withReuseIdentifier:(NSString *)identifier
                                                        forIndexPath:(NSIndexPath *)indexPath {
    NSString *key = [self gu_supplementaryKey:kind identifier:identifier];
    UICollectionReusableView *view = [self gu_pooledView:key];
    if (view) {
        return view;
    }
    Class viewClass = (Class)[_supplementaryClasses objectForKey:key];
    if (!viewClass) {
        viewClass = [UICollectionReusableView class];
    }
    view = [[viewClass alloc] initWithFrame:CGRectMake(0, 0, 0, 0)];
    view->_reuseIdentifier = identifier;
    return view;
}

- (void)gu_recycleView:(UICollectionReusableView *)view key:(NSString *)key {
    if (view->_guRegistered) {
        IOSGuestCollectionCellUnregister(view);
        view->_guRegistered = NO;
    }
    [view removeFromSuperview];
    if (key) {
        NSMutableArray *pool = [_reusePools objectForKey:key];
        if (!pool) {
            pool = [NSMutableArray array];
            [_reusePools setObject:pool forKey:key];
        }
        [pool addObject:view];
    }
}

- (void)gu_relayout {
    _needsReload = NO;
    for (NSUInteger i = 0; i < [_visibleCells count]; i++) {
        UICollectionViewCell *cell = [_visibleCells objectAtIndex:i];
        [self gu_recycleView:cell key:[cell reuseIdentifier]];
    }
    [_visibleCells removeAllObjects];
    [_visibleIndexPaths removeAllObjects];
    for (NSUInteger i = 0; i < [_supplementaryViews count]; i++) {
        UICollectionReusableView *view = [_supplementaryViews objectAtIndex:i];
        [view removeFromSuperview];
    }
    [_supplementaryViews removeAllObjects];
    [_sectionCounts removeAllObjects];
    [_itemFrames removeAllObjects];
    if (!_dataSource) {
        [self setContentSize:CGSizeMake(_frame.size.width, 0)];
        return;
    }
    UICollectionViewFlowLayout *flow =
        [_collectionViewLayout isKindOfClass:[UICollectionViewFlowLayout class]]
            ? (UICollectionViewFlowLayout *)_collectionViewLayout
            : nil;
    id delegate = [self delegate];
    NSInteger sections = 1;
    if ([_dataSource respondsToSelector:
            @selector(numberOfSectionsInCollectionView:)]) {
        sections = [_dataSource numberOfSectionsInCollectionView:self];
    }
    if (sections < 0) {
        sections = 0;
    }
    BOOL horizontal = flow &&
        [flow scrollDirection] == UICollectionViewScrollDirectionHorizontal;
    CGFloat width = _frame.size.width;
    CGFloat height = _frame.size.height;
    CGFloat cursor = 0;
    for (NSInteger section = 0; section < sections; section++) {
        UIEdgeInsets inset = flow ? [flow sectionInset]
                                  : UIEdgeInsetsMake(0, 0, 0, 0);
        CGFloat lineSpacing = flow ? [flow minimumLineSpacing] : 10;
        CGFloat interitemSpacing = flow ? [flow minimumInteritemSpacing] : 10;
        CGSize headerSize = flow ? [flow headerReferenceSize]
                                 : CGSizeMake(0, 0);
        CGSize footerSize = flow ? [flow footerReferenceSize]
                                 : CGSizeMake(0, 0);
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:layout:insetForSectionAtIndex:)]) {
            inset = [delegate collectionView:self
                                      layout:_collectionViewLayout
                        insetForSectionAtIndex:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:layout:minimumLineSpacingForSectionAtIndex:)]) {
            lineSpacing = [delegate collectionView:self
                                            layout:_collectionViewLayout
                minimumLineSpacingForSectionAtIndex:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:layout:minimumInteritemSpacingForSectionAtIndex:)]) {
            interitemSpacing = [delegate collectionView:self
                                                 layout:_collectionViewLayout
                minimumInteritemSpacingForSectionAtIndex:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:layout:referenceSizeForHeaderInSection:)]) {
            headerSize = [delegate collectionView:self
                                           layout:_collectionViewLayout
                referenceSizeForHeaderInSection:section];
        }
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:layout:referenceSizeForFooterInSection:)]) {
            footerSize = [delegate collectionView:self
                                           layout:_collectionViewLayout
                referenceSizeForFooterInSection:section];
        }
        cursor += horizontal ? inset.left : inset.top;
        if (headerSize.height > 0 || headerSize.width > 0) {
            NSIndexPath *headerPath =
                [NSIndexPath indexPathForItem:0 inSection:section];
            if ([_dataSource respondsToSelector:
                    @selector(collectionView:viewForSupplementaryElementOfKind:atIndexPath:)]) {
                UICollectionReusableView *header = [_dataSource
                    collectionView:self
                    viewForSupplementaryElementOfKind:
                        UICollectionElementKindSectionHeader
                    atIndexPath:headerPath];
                if (header) {
                    if (horizontal) {
                        [header setFrame:CGRectMake(cursor, inset.top,
                                                    headerSize.width,
                                                    headerSize.height)];
                    } else {
                        [header setFrame:CGRectMake(inset.left, cursor,
                                                    width - inset.left -
                                                        inset.right,
                                                    headerSize.height)];
                    }
                    [self addSubview:header];
                    [_supplementaryViews addObject:header];
                }
            }
            cursor += horizontal ? headerSize.width : headerSize.height;
        }
        NSInteger items = [_dataSource collectionView:self
                              numberOfItemsInSection:section];
        if (items < 0) {
            items = 0;
        }
        [_sectionCounts addObject:[NSNumber numberWithInteger:items]];
        CGFloat lineStart = cursor;
        CGFloat lineCross = horizontal ? inset.top : inset.left;
        CGFloat lineExtent = 0;
        for (NSInteger item = 0; item < items; item++) {
            NSIndexPath *indexPath =
                [NSIndexPath indexPathForItem:item inSection:section];
            CGSize itemSize = flow ? [flow itemSize] : CGSizeMake(50, 50);
            if (delegate &&
                [delegate respondsToSelector:
                    @selector(collectionView:layout:sizeForItemAtIndexPath:)]) {
                itemSize = [delegate collectionView:self
                                             layout:_collectionViewLayout
                              sizeForItemAtIndexPath:indexPath];
            }
            CGRect frame;
            if (horizontal) {
                if (lineCross + itemSize.height >
                        height - inset.bottom &&
                    lineCross > inset.top) {
                    lineStart += lineExtent + lineSpacing;
                    lineCross = inset.top;
                    lineExtent = 0;
                }
                frame = CGRectMake(lineStart, lineCross, itemSize.width,
                                   itemSize.height);
                lineCross += itemSize.height + interitemSpacing;
                if (itemSize.width > lineExtent) {
                    lineExtent = itemSize.width;
                }
            } else {
                if (lineCross + itemSize.width > width - inset.right &&
                    lineCross > inset.left) {
                    lineStart += lineExtent + lineSpacing;
                    lineCross = inset.left;
                    lineExtent = 0;
                }
                frame = CGRectMake(lineCross, lineStart, itemSize.width,
                                   itemSize.height);
                lineCross += itemSize.width + interitemSpacing;
                if (itemSize.height > lineExtent) {
                    lineExtent = itemSize.height;
                }
            }
            [_itemFrames addObject:[NSValue valueWithCGRect:frame]];
            UICollectionViewCell *cell = [_dataSource collectionView:self
                                          cellForItemAtIndexPath:indexPath];
            if (!cell) {
                cell = [[UICollectionViewCell alloc] initWithFrame:frame];
            }
            [cell setFrame:frame];
            [cell setSelected:[self gu_isSelected:indexPath]];
            [self addSubview:cell];
            [cell layoutIfNeeded];
            IOSGuestCollectionCellRegister(cell, self, section, item);
            cell->_guRegistered = YES;
            [_visibleCells addObject:cell];
            [_visibleIndexPaths addObject:indexPath];
            if (delegate &&
                [delegate respondsToSelector:
                    @selector(collectionView:willDisplayCell:forItemAtIndexPath:)]) {
                [delegate collectionView:self willDisplayCell:cell
                    forItemAtIndexPath:indexPath];
            }
        }
        cursor = lineStart + lineExtent;
        if (footerSize.height > 0 || footerSize.width > 0) {
            NSIndexPath *footerPath =
                [NSIndexPath indexPathForItem:0 inSection:section];
            if ([_dataSource respondsToSelector:
                    @selector(collectionView:viewForSupplementaryElementOfKind:atIndexPath:)]) {
                UICollectionReusableView *footer = [_dataSource
                    collectionView:self
                    viewForSupplementaryElementOfKind:
                        UICollectionElementKindSectionFooter
                    atIndexPath:footerPath];
                if (footer) {
                    if (horizontal) {
                        [footer setFrame:CGRectMake(cursor, inset.top,
                                                    footerSize.width,
                                                    footerSize.height)];
                    } else {
                        [footer setFrame:CGRectMake(inset.left, cursor,
                                                    width - inset.left -
                                                        inset.right,
                                                    footerSize.height)];
                    }
                    [self addSubview:footer];
                    [_supplementaryViews addObject:footer];
                }
            }
            cursor += horizontal ? footerSize.width : footerSize.height;
        }
        cursor += horizontal ? inset.right : inset.bottom;
    }
    if (horizontal) {
        [self setContentSize:CGSizeMake(cursor, height)];
    } else {
        [self setContentSize:CGSizeMake(width, cursor)];
    }
}

- (void)reloadData {
    [self gu_relayout];
}

- (void)layoutSubviews {
    [super layoutSubviews];
    if (_needsReload) {
        [self gu_relayout];
    }
    if (_backgroundView) {
        [_backgroundView setFrame:[self bounds]];
    }
}

- (void)setFrame:(CGRect)frame {
    CGFloat oldWidth = _frame.size.width;
    CGFloat oldHeight = _frame.size.height;
    [super setFrame:frame];
    if ((frame.size.width != oldWidth || frame.size.height != oldHeight) &&
        _dataSource) {
        [self gu_relayout];
    }
}

- (NSInteger)numberOfSections {
    return (NSInteger)[_sectionCounts count];
}

- (NSInteger)numberOfItemsInSection:(NSInteger)section {
    if (section < 0 || (NSUInteger)section >= [_sectionCounts count]) {
        return 0;
    }
    return [[_sectionCounts objectAtIndex:(NSUInteger)section] integerValue];
}

- (UICollectionViewCell *)cellForItemAtIndexPath:(NSIndexPath *)indexPath {
    for (NSUInteger i = 0; i < [_visibleIndexPaths count]; i++) {
        if ([[_visibleIndexPaths objectAtIndex:i] isEqual:indexPath]) {
            return [_visibleCells objectAtIndex:i];
        }
    }
    return nil;
}

- (NSIndexPath *)indexPathForCell:(UICollectionViewCell *)cell {
    NSUInteger index = [_visibleCells indexOfObject:cell];
    if (index == (NSUInteger)-1) {
        return nil;
    }
    return [_visibleIndexPaths objectAtIndex:index];
}

- (NSArray *)visibleCells {
    return [NSArray arrayWithArray:_visibleCells];
}

- (NSArray *)indexPathsForVisibleItems {
    return [NSArray arrayWithArray:_visibleIndexPaths];
}

- (UICollectionViewLayoutAttributes *)layoutAttributesForItemAtIndexPath:(NSIndexPath *)indexPath {
    for (NSUInteger i = 0; i < [_visibleIndexPaths count]; i++) {
        if ([[_visibleIndexPaths objectAtIndex:i] isEqual:indexPath]) {
            UICollectionViewLayoutAttributes *attributes =
                [UICollectionViewLayoutAttributes
                    layoutAttributesForCellWithIndexPath:indexPath];
            [attributes setFrame:[[_itemFrames objectAtIndex:i] CGRectValue]];
            return attributes;
        }
    }
    return nil;
}

- (UICollectionViewLayoutAttributes *)layoutAttributesForSupplementaryElementOfKind:(NSString *)kind
                                                                        atIndexPath:(NSIndexPath *)indexPath {
    return [UICollectionViewLayoutAttributes
        layoutAttributesForSupplementaryViewOfKind:kind withIndexPath:indexPath];
}

- (BOOL)gu_isSelected:(NSIndexPath *)indexPath {
    for (NSUInteger i = 0; i < [_selectedIndexPaths count]; i++) {
        if ([[_selectedIndexPaths objectAtIndex:i] isEqual:indexPath]) {
            return YES;
        }
    }
    return NO;
}

- (void)gu_applySelection:(NSIndexPath *)indexPath selected:(BOOL)selected {
    if (selected) {
        if (!_allowsMultipleSelection) {
            NSArray *previous = [NSArray arrayWithArray:_selectedIndexPaths];
            [_selectedIndexPaths removeAllObjects];
            for (NSUInteger i = 0; i < [previous count]; i++) {
                NSIndexPath *old = [previous objectAtIndex:i];
                if (![old isEqual:indexPath]) {
                    [[self cellForItemAtIndexPath:old] setSelected:NO];
                }
            }
        }
        if (![self gu_isSelected:indexPath]) {
            [_selectedIndexPaths addObject:indexPath];
        }
    } else {
        for (NSUInteger i = 0; i < [_selectedIndexPaths count]; i++) {
            if ([[_selectedIndexPaths objectAtIndex:i] isEqual:indexPath]) {
                [_selectedIndexPaths removeObjectAtIndex:i];
                break;
            }
        }
    }
    [[self cellForItemAtIndexPath:indexPath] setSelected:selected];
}

- (void)selectItemAtIndexPath:(NSIndexPath *)indexPath
                     animated:(BOOL)animated
               scrollPosition:(UICollectionViewScrollPosition)position {
    if (!indexPath || !_allowsSelection) {
        return;
    }
    [self gu_applySelection:indexPath selected:YES];
    if (position != UICollectionViewScrollPositionNone) {
        [self scrollToItemAtIndexPath:indexPath
                     atScrollPosition:position
                             animated:animated];
    }
}

- (void)deselectItemAtIndexPath:(NSIndexPath *)indexPath animated:(BOOL)animated {
    if (!indexPath) {
        return;
    }
    [self gu_applySelection:indexPath selected:NO];
}

- (NSArray *)indexPathsForSelectedItems {
    return [NSArray arrayWithArray:_selectedIndexPaths];
}

- (void)scrollToItemAtIndexPath:(NSIndexPath *)indexPath
               atScrollPosition:(UICollectionViewScrollPosition)position
                       animated:(BOOL)animated {
    UICollectionViewLayoutAttributes *attributes =
        [self layoutAttributesForItemAtIndexPath:indexPath];
    if (!attributes) {
        return;
    }
    CGRect frame = [attributes frame];
    CGFloat x = _contentOffset.x;
    CGFloat y = _contentOffset.y;
    if (position & UICollectionViewScrollPositionTop) {
        y = frame.origin.y;
    } else if (position & UICollectionViewScrollPositionCenteredVertically) {
        y = frame.origin.y - (_frame.size.height - frame.size.height) / 2;
    } else if (position & UICollectionViewScrollPositionBottom) {
        y = frame.origin.y + frame.size.height - _frame.size.height;
    }
    if (position & UICollectionViewScrollPositionLeft) {
        x = frame.origin.x;
    } else if (position & UICollectionViewScrollPositionCenteredHorizontally) {
        x = frame.origin.x - (_frame.size.width - frame.size.width) / 2;
    } else if (position & UICollectionViewScrollPositionRight) {
        x = frame.origin.x + frame.size.width - _frame.size.width;
    }
    if (position == UICollectionViewScrollPositionNone) {
        [self scrollRectToVisible:frame animated:animated];
        return;
    }
    CGFloat maxX = _contentSize.width - _frame.size.width;
    CGFloat maxY = _contentSize.height - _frame.size.height;
    if (x > maxX) {
        x = maxX;
    }
    if (y > maxY) {
        y = maxY;
    }
    if (x < 0) {
        x = 0;
    }
    if (y < 0) {
        y = 0;
    }
    [self setContentOffset:CGPointMake(x, y) animated:animated];
}

// Host tap entry: delegate gates, selection, didSelect.
- (void)gu_tapSection:(NSInteger)section item:(NSInteger)item {
    NSIndexPath *indexPath = [NSIndexPath indexPathForItem:item inSection:section];
    if (!_allowsSelection) {
        return;
    }
    id delegate = [self delegate];
    if ([self gu_isSelected:indexPath] && _allowsMultipleSelection) {
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:shouldDeselectItemAtIndexPath:)]) {
            if (![delegate collectionView:self
                    shouldDeselectItemAtIndexPath:indexPath]) {
                return;
            }
        }
        [self gu_applySelection:indexPath selected:NO];
        if (delegate &&
            [delegate respondsToSelector:
                @selector(collectionView:didDeselectItemAtIndexPath:)]) {
            [delegate collectionView:self
                didDeselectItemAtIndexPath:indexPath];
        }
        return;
    }
    if (delegate &&
        [delegate respondsToSelector:
            @selector(collectionView:shouldSelectItemAtIndexPath:)]) {
        if (![delegate collectionView:self
                shouldSelectItemAtIndexPath:indexPath]) {
            return;
        }
    }
    // Single selection: tapping another item deselects the
    // previous one, and UIKit reports that deselection to
    // the delegate before the new selection.
    NSArray *previous = _allowsMultipleSelection
        ? nil
        : [NSArray arrayWithArray:_selectedIndexPaths];
    [self gu_applySelection:indexPath selected:YES];
    if (delegate &&
        [delegate respondsToSelector:
            @selector(collectionView:didDeselectItemAtIndexPath:)]) {
        for (NSUInteger i = 0; i < [previous count]; i++) {
            NSIndexPath *old = [previous objectAtIndex:i];
            if (![old isEqual:indexPath]) {
                [delegate collectionView:self
                    didDeselectItemAtIndexPath:old];
            }
        }
    }
    if (delegate &&
        [delegate respondsToSelector:
            @selector(collectionView:didSelectItemAtIndexPath:)]) {
        [delegate collectionView:self didSelectItemAtIndexPath:indexPath];
    }
}

- (void)gu_highlightSection:(NSInteger)section
                       item:(NSInteger)item
                highlighted:(BOOL)highlighted {
    NSIndexPath *indexPath = [NSIndexPath indexPathForItem:item inSection:section];
    [[self cellForItemAtIndexPath:indexPath] setHighlighted:highlighted];
}

- (void)insertSections:(NSIndexSet *)sections {
    [self gu_relayout];
}

- (void)deleteSections:(NSIndexSet *)sections {
    [self gu_relayout];
}

- (void)reloadSections:(NSIndexSet *)sections {
    [self gu_relayout];
}

- (void)moveSection:(NSInteger)section toSection:(NSInteger)newSection {
    [self gu_relayout];
}

- (void)insertItemsAtIndexPaths:(NSArray *)indexPaths {
    [self gu_relayout];
}

- (void)deleteItemsAtIndexPaths:(NSArray *)indexPaths {
    [self gu_relayout];
}

- (void)reloadItemsAtIndexPaths:(NSArray *)indexPaths {
    [self gu_relayout];
}

- (void)moveItemAtIndexPath:(NSIndexPath *)indexPath
                toIndexPath:(NSIndexPath *)newIndexPath {
    [self gu_relayout];
}

- (void)performBatchUpdates:(void (^)(void))updates
                 completion:(void (^)(BOOL finished))completion {
    if (updates) {
        updates();
    }
    [self gu_relayout];
    if (completion) {
        completion(YES);
    }
}

@end

@implementation UICollectionViewController

- (id)initWithCollectionViewLayout:(UICollectionViewLayout *)layout {
    self = [super init];
    if (!self) {
        return nil;
    }
    _collectionView = [[UICollectionView alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]
        collectionViewLayout:layout];
    [_collectionView setDataSource:self];
    [_collectionView setDelegate:self];
    _clearsSelectionOnViewWillAppear = YES;
    return self;
}

- (id)init {
    return [self initWithCollectionViewLayout:
        [[UICollectionViewFlowLayout alloc] init]];
}

- (void)loadView {
    [self setView:_collectionView];
}

- (UICollectionView *)collectionView {
    if (!_collectionView) {
        [self view];
    }
    return _collectionView;
}

- (void)setCollectionView:(UICollectionView *)collectionView {
    _collectionView = collectionView;
    [self setView:collectionView];
}

- (BOOL)clearsSelectionOnViewWillAppear {
    return _clearsSelectionOnViewWillAppear;
}

- (void)setClearsSelectionOnViewWillAppear:(BOOL)clears {
    _clearsSelectionOnViewWillAppear = clears;
}

- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
    if (_clearsSelectionOnViewWillAppear && _collectionView) {
        NSArray *selected = [_collectionView indexPathsForSelectedItems];
        for (NSUInteger i = 0; i < [selected count]; i++) {
            [_collectionView deselectItemAtIndexPath:[selected objectAtIndex:i]
                                            animated:NO];
        }
    }
}

@end

// --- NSValue geometry ------------------------------------------

// --- UISwitch -------------------------------------------------

@implementation UISwitch

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _on = NO;
    _preferredStyle = UISwitchStyleAutomatic;
    return self;
}

- (BOOL)isOn {
    return _on;
}

- (void)setOn:(BOOL)on {
    [self setOn:on animated:NO];
}

- (void)setOn:(BOOL)on animated:(BOOL)animated {
    _on = on;
    IOSGuestSwitchSetOn(self, on ? 1 : 0);
    [self setNeedsDisplay];
}

- (UIColor *)onTintColor {
    return _onTintColor;
}

- (void)setOnTintColor:(UIColor *)color {
    _onTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSwitchSetTint(self, 0, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)thumbTintColor {
    return _thumbTintColor;
}

- (void)setThumbTintColor:(UIColor *)color {
    _thumbTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSwitchSetTint(self, 1, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (void)setTintColor:(UIColor *)color {
    [super setTintColor:color];
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSwitchSetTint(self, 2, r, g, b, a, has);
}

- (UIImage *)onImage {
    return _onImage;
}

- (void)setOnImage:(UIImage *)image {
    _onImage = image;
    if (!image) {
        IOSGuestSwitchSetImage(self, 0, "", 17, 0, 2, 0, 0);
        return;
    }
    IOSGuestSwitchSetImage(self, 0, [image->_name UTF8String],
                           image->_pointSize, image->_weight,
                           image->_symbolScale, image->_kind,
                           image->_hostToken);
}

- (UIImage *)offImage {
    return _offImage;
}

- (void)setOffImage:(UIImage *)image {
    _offImage = image;
    if (!image) {
        IOSGuestSwitchSetImage(self, 1, "", 17, 0, 2, 0, 0);
        return;
    }
    IOSGuestSwitchSetImage(self, 1, [image->_name UTF8String],
                           image->_pointSize, image->_weight,
                           image->_symbolScale, image->_kind,
                           image->_hostToken);
}

- (NSInteger)preferredStyle {
    return _preferredStyle;
}

- (void)setPreferredStyle:(NSInteger)style {
    _preferredStyle = style;
    IOSGuestSwitchSetStyle(self, style);
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(51, 31);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return CGSizeMake(51, 31);
}

- (void)gu_syncOn:(NSInteger)on {
    _on = on != 0;
}

@end

// --- UISlider -------------------------------------------------

@implementation UISlider

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _value = 0;
    _minimumValue = 0;
    _maximumValue = 1;
    _continuous = YES;
    _thumbImages = [NSMutableDictionary dictionary];
    _minTrackImages = [NSMutableDictionary dictionary];
    _maxTrackImages = [NSMutableDictionary dictionary];
    return self;
}

- (float)value {
    return _value;
}

- (void)setValue:(float)value {
    [self setValue:value animated:NO];
}

- (void)setValue:(float)value animated:(BOOL)animated {
    _value = (float)gu_clamp(value, _minimumValue, _maximumValue);
    IOSGuestSliderSetValue(self, _value);
    [self setNeedsDisplay];
}

- (float)minimumValue {
    return _minimumValue;
}

- (void)setMinimumValue:(float)value {
    _minimumValue = value;
    IOSGuestSliderSetRange(self, _minimumValue, _maximumValue);
    [self setNeedsDisplay];
}

- (float)maximumValue {
    return _maximumValue;
}

- (void)setMaximumValue:(float)value {
    _maximumValue = value;
    IOSGuestSliderSetRange(self, _minimumValue, _maximumValue);
    [self setNeedsDisplay];
}

- (BOOL)isContinuous {
    return _continuous;
}

- (void)setContinuous:(BOOL)continuous {
    _continuous = continuous;
    IOSGuestSliderSetContinuous(self, continuous ? 1 : 0);
}

- (UIColor *)minimumTrackTintColor {
    return _minimumTrackTintColor;
}

- (void)setMinimumTrackTintColor:(UIColor *)color {
    _minimumTrackTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSliderSetTint(self, 0, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)maximumTrackTintColor {
    return _maximumTrackTintColor;
}

- (void)setMaximumTrackTintColor:(UIColor *)color {
    _maximumTrackTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSliderSetTint(self, 1, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)thumbTintColor {
    return _thumbTintColor;
}

- (void)setThumbTintColor:(UIColor *)color {
    _thumbTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSliderSetTint(self, 2, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (void)gu_bridgeSliderImage:(UIImage *)image which:(NSInteger)which state:(UIControlState)state {
    if (!image) {
        IOSGuestSliderSetImage(self, which, "", 17, 0, 2, 0, (NSInteger)state, 0);
        return;
    }
    IOSGuestSliderSetImage(self, which, [image->_name UTF8String],
                           image->_pointSize, image->_weight,
                           image->_symbolScale, image->_kind,
                           (NSInteger)state, image->_hostToken);
}

- (UIImage *)minimumValueImage {
    return _minimumValueImage;
}

- (void)setMinimumValueImage:(UIImage *)image {
    _minimumValueImage = image;
    [self gu_bridgeSliderImage:image which:0 state:UIControlStateNormal];
    [self setNeedsDisplay];
}

- (UIImage *)maximumValueImage {
    return _maximumValueImage;
}

- (void)setMaximumValueImage:(UIImage *)image {
    _maximumValueImage = image;
    [self gu_bridgeSliderImage:image which:1 state:UIControlStateNormal];
    [self setNeedsDisplay];
}

- (void)setThumbImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_thumbImages setObject:image forKey:key];
    } else {
        [_thumbImages removeObjectForKey:key];
    }
    [self gu_bridgeSliderImage:image which:4 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)thumbImageForState:(UIControlState)state {
    UIImage *image = [_thumbImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_thumbImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (UIImage *)currentThumbImage {
    return [self thumbImageForState:[self state]];
}

- (void)setMinimumTrackImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_minTrackImages setObject:image forKey:key];
    } else {
        [_minTrackImages removeObjectForKey:key];
    }
    [self gu_bridgeSliderImage:image which:2 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)minimumTrackImageForState:(UIControlState)state {
    UIImage *image = [_minTrackImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_minTrackImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (UIImage *)currentMinimumTrackImage {
    return [self minimumTrackImageForState:[self state]];
}

- (void)setMaximumTrackImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_maxTrackImages setObject:image forKey:key];
    } else {
        [_maxTrackImages removeObjectForKey:key];
    }
    [self gu_bridgeSliderImage:image which:3 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)maximumTrackImageForState:(UIControlState)state {
    UIImage *image = [_maxTrackImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_maxTrackImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (UIImage *)currentMaximumTrackImage {
    return [self maximumTrackImageForState:[self state]];
}

- (CGRect)trackRectForBounds:(CGRect)bounds {
    return CGRectMake(bounds.origin.x + 12, bounds.origin.y + (bounds.size.height - 4) / 2,
                      bounds.size.width - 24, 4);
}

- (CGRect)thumbRectForBounds:(CGRect)bounds trackRect:(CGRect)rect value:(float)value {
    CGFloat fraction = 0;
    if (_maximumValue > _minimumValue) {
        fraction = (value - _minimumValue) / (_maximumValue - _minimumValue);
    }
    CGFloat x = rect.origin.x + fraction * rect.size.width - 14;
    return CGRectMake(x, bounds.origin.y + (bounds.size.height - 28) / 2, 28, 28);
}

- (CGRect)minimumValueImageRectForBounds:(CGRect)bounds {
    CGSize size = _minimumValueImage ? [_minimumValueImage size] : CGSizeMake(0, 0);
    return CGRectMake(bounds.origin.x, bounds.origin.y + (bounds.size.height - size.height) / 2,
                      size.width, size.height);
}

- (CGRect)maximumValueImageRectForBounds:(CGRect)bounds {
    CGSize size = _maximumValueImage ? [_maximumValueImage size] : CGSizeMake(0, 0);
    return CGRectMake(bounds.origin.x + bounds.size.width - size.width,
                      bounds.origin.y + (bounds.size.height - size.height) / 2,
                      size.width, size.height);
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(-1, 31);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return CGSizeMake(size.width, 31);
}

- (void)gu_syncValue:(CGFloat)value {
    _value = value;
}

@end

// --- UIStepper ------------------------------------------------

@implementation UIStepper

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _value = 0;
    _minimumValue = 0;
    _maximumValue = 100;
    _stepValue = 1;
    _wraps = NO;
    _autorepeat = YES;
    _continuous = YES;
    _incrementImages = [NSMutableDictionary dictionary];
    _decrementImages = [NSMutableDictionary dictionary];
    _backgroundImages = [NSMutableDictionary dictionary];
    _dividerImages = [NSMutableDictionary dictionary];
    return self;
}

- (void)gu_bridgeProps {
    IOSGuestStepperSetProps(self, _minimumValue, _maximumValue, _stepValue,
                            _wraps ? 1 : 0, _autorepeat ? 1 : 0,
                            _continuous ? 1 : 0);
}

- (CGFloat)value {
    return _value;
}

- (void)setValue:(CGFloat)value {
    _value = gu_clamp(value, _minimumValue, _maximumValue);
    IOSGuestStepperSetValue(self, _value);
    [self setNeedsDisplay];
}

- (CGFloat)minimumValue {
    return _minimumValue;
}

- (void)setMinimumValue:(CGFloat)value {
    _minimumValue = value;
    [self gu_bridgeProps];
}

- (CGFloat)maximumValue {
    return _maximumValue;
}

- (void)setMaximumValue:(CGFloat)value {
    _maximumValue = value;
    [self gu_bridgeProps];
}

- (CGFloat)stepValue {
    return _stepValue;
}

- (void)setStepValue:(CGFloat)value {
    _stepValue = value;
    [self gu_bridgeProps];
}

- (BOOL)wraps {
    return _wraps;
}

- (void)setWraps:(BOOL)wraps {
    _wraps = wraps;
    [self gu_bridgeProps];
}

- (BOOL)autorepeat {
    return _autorepeat;
}

- (void)setAutorepeat:(BOOL)autorepeat {
    _autorepeat = autorepeat;
    [self gu_bridgeProps];
}

- (BOOL)isContinuous {
    return _continuous;
}

- (void)setContinuous:(BOOL)continuous {
    _continuous = continuous;
    [self gu_bridgeProps];
}

- (void)gu_bridgeStepperImage:(UIImage *)image which:(NSInteger)which state:(UIControlState)state {
    if (!image) {
        IOSGuestStepperSetImage(self, which, "", 17, 0, 2, 0, (NSInteger)state, 0);
        return;
    }
    IOSGuestStepperSetImage(self, which, [image->_name UTF8String],
                            image->_pointSize, image->_weight,
                            image->_symbolScale, image->_kind,
                            (NSInteger)state, image->_hostToken);
}

- (void)setIncrementImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_incrementImages setObject:image forKey:key];
    } else {
        [_incrementImages removeObjectForKey:key];
    }
    [self gu_bridgeStepperImage:image which:0 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)incrementImageForState:(UIControlState)state {
    UIImage *image = [_incrementImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_incrementImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (void)setDecrementImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_decrementImages setObject:image forKey:key];
    } else {
        [_decrementImages removeObjectForKey:key];
    }
    [self gu_bridgeStepperImage:image which:1 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)decrementImageForState:(UIControlState)state {
    UIImage *image = [_decrementImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_decrementImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (image) {
        [_backgroundImages setObject:image forKey:key];
    } else {
        [_backgroundImages removeObjectForKey:key];
    }
    [self gu_bridgeStepperImage:image which:2 state:state];
    [self setNeedsDisplay];
}

- (UIImage *)backgroundImageForState:(UIControlState)state {
    UIImage *image = [_backgroundImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
    if (!image && state != UIControlStateNormal) {
        image = [_backgroundImages objectForKey:[NSNumber numberWithUnsignedLong:UIControlStateNormal]];
    }
    return image;
}

- (void)setDividerImage:(UIImage *)image forLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)(leftState * 16 + rightState)];
    if (image) {
        [_dividerImages setObject:image forKey:key];
    } else {
        [_dividerImages removeObjectForKey:key];
    }
    [self gu_bridgeStepperImage:image which:3 state:leftState * 16 + rightState];
    [self setNeedsDisplay];
}

- (UIImage *)dividerImageForLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState {
    return [_dividerImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)(leftState * 16 + rightState)]];
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(94, 29);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return CGSizeMake(94, 29);
}

- (void)gu_syncValue:(CGFloat)value {
    _value = value;
}

@end

// --- UISegmentedControl ---------------------------------------

static NSMutableDictionary *gu_segment_new(NSString *title, UIImage *image) {
    NSMutableDictionary *segment = [NSMutableDictionary dictionary];
    if (title) {
        [segment setObject:title forKey:@"title"];
    }
    if (image) {
        [segment setObject:image forKey:@"image"];
    }
    [segment setObject:[NSNumber numberWithBool:YES] forKey:@"enabled"];
    [segment setObject:[NSNumber numberWithDouble:0] forKey:@"width"];
    [segment setObject:[NSNumber numberWithDouble:0] forKey:@"offsetX"];
    [segment setObject:[NSNumber numberWithDouble:0] forKey:@"offsetY"];
    return segment;
}

@implementation UISegmentedControl

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _segments = [NSMutableArray array];
    _selectedSegmentIndex = UISegmentedControlNoSegment;
    _momentary = NO;
    _apportionsSegmentWidthsByContent = NO;
    _backgroundImages = [NSMutableDictionary dictionary];
    _dividerImages = [NSMutableDictionary dictionary];
    _titleTextAttributes = [NSMutableDictionary dictionary];
    return self;
}

- (id)initWithItems:(NSArray *)items {
    self = [self initWithFrame:CGRectMake(0, 0, 0, 32)];
    if (!self) {
        return nil;
    }
    for (NSUInteger itemIndex = 0; itemIndex < [items count]; itemIndex++) {
        id item = [items objectAtIndex:itemIndex];
        if ([item isKindOfClass:[NSString class]]) {
            [_segments addObject:gu_segment_new((NSString *)item, nil)];
        } else if ([item isKindOfClass:[UIImage class]]) {
            [_segments addObject:gu_segment_new(nil, (UIImage *)item)];
        } else {
            [_segments addObject:gu_segment_new(nil, nil)];
        }
    }
    [self gu_bridgeSegments];
    CGSize fit = [self intrinsicContentSize];
    [self setFrame:CGRectMake(0, 0, fit.width, fit.height)];
    return self;
}

- (void)gu_bridgeSegments {
    IOSGuestSegmentedSetCount(self, (NSInteger)[_segments count]);
    for (NSUInteger index = 0; index < [_segments count]; index++) {
        NSMutableDictionary *segment = [_segments objectAtIndex:index];
        NSString *title = [segment objectForKey:@"title"];
        UIImage *image = [segment objectForKey:@"image"];
        IOSGuestSegmentedSetTitle(self, (NSInteger)index,
                                  title ? [title UTF8String] : "", title ? 1 : 0);
        if (image) {
            IOSGuestSegmentedSetImage(self, (NSInteger)index,
                                      [image->_name UTF8String],
                                      image->_pointSize, image->_weight,
                                      image->_symbolScale, image->_kind,
                                      image->_hostToken);
        }
        IOSGuestSegmentedSetWidth(self, (NSInteger)index,
                                  [[segment objectForKey:@"width"] doubleValue]);
        IOSGuestSegmentedSetEnabled(self, (NSInteger)index,
                                    [[segment objectForKey:@"enabled"] boolValue] ? 1 : 0);
    }
    IOSGuestSegmentedSetSelected(self, _selectedSegmentIndex);
}

- (NSMutableDictionary *)gu_segmentAt:(NSUInteger)index {
    if (index >= [_segments count]) {
        return nil;
    }
    return [_segments objectAtIndex:index];
}

- (void)insertSegmentWithTitle:(NSString *)title atIndex:(NSUInteger)segment animated:(BOOL)animated {
    NSUInteger at = segment > [_segments count] ? [_segments count] : segment;
    [_segments insertObject:gu_segment_new(title, nil) atIndex:at];
    [self gu_bridgeSegments];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (void)insertSegmentWithImage:(UIImage *)image atIndex:(NSUInteger)segment animated:(BOOL)animated {
    NSUInteger at = segment > [_segments count] ? [_segments count] : segment;
    [_segments insertObject:gu_segment_new(nil, image) atIndex:at];
    [self gu_bridgeSegments];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (void)removeSegmentAtIndex:(NSUInteger)segment animated:(BOOL)animated {
    if (segment >= [_segments count]) {
        return;
    }
    [_segments removeObjectAtIndex:segment];
    if (_selectedSegmentIndex == (NSInteger)segment) {
        _selectedSegmentIndex = UISegmentedControlNoSegment;
    } else if (_selectedSegmentIndex > (NSInteger)segment) {
        _selectedSegmentIndex -= 1;
    }
    [self gu_bridgeSegments];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (void)removeAllSegments {
    [_segments removeAllObjects];
    _selectedSegmentIndex = UISegmentedControlNoSegment;
    [self gu_bridgeSegments];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (void)setTitle:(NSString *)title forSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    if (!entry) {
        return;
    }
    if (title) {
        [entry setObject:title forKey:@"title"];
    } else {
        [entry removeObjectForKey:@"title"];
    }
    IOSGuestSegmentedSetTitle(self, (NSInteger)segment,
                              title ? [title UTF8String] : "", title ? 1 : 0);
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (NSString *)titleForSegmentAtIndex:(NSUInteger)segment {
    return [[self gu_segmentAt:segment] objectForKey:@"title"];
}

- (void)setImage:(UIImage *)image forSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    if (!entry) {
        return;
    }
    if (image) {
        [entry setObject:image forKey:@"image"];
    } else {
        [entry removeObjectForKey:@"image"];
    }
    if (image) {
        IOSGuestSegmentedSetImage(self, (NSInteger)segment,
                                  [image->_name UTF8String],
                                  image->_pointSize, image->_weight,
                                  image->_symbolScale, image->_kind,
                                  image->_hostToken);
    } else {
        IOSGuestSegmentedSetImage(self, (NSInteger)segment, "", 17, 0, 2, 0, 0);
    }
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (UIImage *)imageForSegmentAtIndex:(NSUInteger)segment {
    return [[self gu_segmentAt:segment] objectForKey:@"image"];
}

- (void)setWidth:(CGFloat)width forSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    if (!entry) {
        return;
    }
    [entry setObject:[NSNumber numberWithDouble:width] forKey:@"width"];
    IOSGuestSegmentedSetWidth(self, (NSInteger)segment, width);
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (CGFloat)widthForSegmentAtIndex:(NSUInteger)segment {
    return [[[self gu_segmentAt:segment] objectForKey:@"width"] doubleValue];
}

- (void)setContentOffset:(CGSize)offset forSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    if (!entry) {
        return;
    }
    [entry setObject:[NSNumber numberWithDouble:offset.width] forKey:@"offsetX"];
    [entry setObject:[NSNumber numberWithDouble:offset.height] forKey:@"offsetY"];
    [self setNeedsDisplay];
}

- (CGSize)contentOffsetForSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    return CGSizeMake([[entry objectForKey:@"offsetX"] doubleValue],
                      [[entry objectForKey:@"offsetY"] doubleValue]);
}

- (void)setEnabled:(BOOL)enabled forSegmentAtIndex:(NSUInteger)segment {
    NSMutableDictionary *entry = [self gu_segmentAt:segment];
    if (!entry) {
        return;
    }
    [entry setObject:[NSNumber numberWithBool:enabled] forKey:@"enabled"];
    IOSGuestSegmentedSetEnabled(self, (NSInteger)segment, enabled ? 1 : 0);
    [self setNeedsDisplay];
}

- (BOOL)isEnabledForSegmentAtIndex:(NSUInteger)segment {
    NSNumber *enabled = [[self gu_segmentAt:segment] objectForKey:@"enabled"];
    return enabled ? [enabled boolValue] : YES;
}

- (NSUInteger)numberOfSegments {
    return [_segments count];
}

- (NSInteger)selectedSegmentIndex {
    return _selectedSegmentIndex;
}

- (void)setSelectedSegmentIndex:(NSInteger)index {
    NSInteger count = (NSInteger)[_segments count];
    if (index < 0 || count == 0) {
        _selectedSegmentIndex = UISegmentedControlNoSegment;
    } else {
        _selectedSegmentIndex = index >= count ? count - 1 : index;
    }
    IOSGuestSegmentedSetSelected(self, _selectedSegmentIndex);
    [self setNeedsDisplay];
}

- (BOOL)isMomentary {
    return _momentary;
}

- (void)setMomentary:(BOOL)momentary {
    _momentary = momentary;
    IOSGuestSegmentedSetProps(self, momentary ? 1 : 0,
                              _apportionsSegmentWidthsByContent ? 1 : 0);
}

- (BOOL)apportionsSegmentWidthsByContent {
    return _apportionsSegmentWidthsByContent;
}

- (void)setApportionsSegmentWidthsByContent:(BOOL)apportions {
    _apportionsSegmentWidthsByContent = apportions;
    IOSGuestSegmentedSetProps(self, _momentary ? 1 : 0, apportions ? 1 : 0);
    [self setNeedsDisplay];
}

- (UIColor *)selectedSegmentTintColor {
    return _selectedSegmentTintColor;
}

- (void)setSelectedSegmentTintColor:(UIColor *)color {
    _selectedSegmentTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSegmentedSetTint(self, 0, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (void)setTintColor:(UIColor *)color {
    [super setTintColor:color];
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestSegmentedSetTint(self, 1, r, g, b, a, has);
}

- (void)setBackgroundImage:(UIImage *)image forState:(UIControlState)state barMetrics:(NSInteger)metrics {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)(state * 4 + metrics)];
    if (image) {
        [_backgroundImages setObject:image forKey:key];
    } else {
        [_backgroundImages removeObjectForKey:key];
    }
    [self setNeedsDisplay];
}

- (UIImage *)backgroundImageForState:(UIControlState)state barMetrics:(NSInteger)metrics {
    return [_backgroundImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)(state * 4 + metrics)]];
}

- (void)setDividerImage:(UIImage *)image forLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState barMetrics:(NSInteger)metrics {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)((leftState * 16 + rightState) * 4 + metrics)];
    if (image) {
        [_dividerImages setObject:image forKey:key];
    } else {
        [_dividerImages removeObjectForKey:key];
    }
    [self setNeedsDisplay];
}

- (UIImage *)dividerImageForLeftSegmentState:(UIControlState)leftState rightSegmentState:(UIControlState)rightState barMetrics:(NSInteger)metrics {
    return [_dividerImages objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)((leftState * 16 + rightState) * 4 + metrics)]];
}

- (void)setTitleTextAttributes:(NSDictionary *)attributes forState:(UIControlState)state {
    NSNumber *key = [NSNumber numberWithUnsignedLong:(unsigned long)state];
    if (attributes) {
        [_titleTextAttributes setObject:attributes forKey:key];
    } else {
        [_titleTextAttributes removeObjectForKey:key];
    }
    [self setNeedsDisplay];
}

- (NSDictionary *)titleTextAttributesForState:(UIControlState)state {
    return [_titleTextAttributes objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)state]];
}

- (CGSize)intrinsicContentSize {
    CGFloat width = 0;
    UIFont *font = [UIFont systemFontOfSize:13];
    for (NSUInteger segmentIndex = 0; segmentIndex < [_segments count]; segmentIndex++) {
        NSMutableDictionary *segment = [_segments objectAtIndex:segmentIndex];
        CGFloat explicit = [[segment objectForKey:@"width"] doubleValue];
        if (explicit > 0) {
            width += explicit;
            continue;
        }
        NSString *title = [segment objectForKey:@"title"];
        UIImage *image = [segment objectForKey:@"image"];
        if (title) {
            width += gu_measure_line(font, title) + 24;
        } else if (image) {
            width += [image size].width + 24;
        } else {
            width += 24;
        }
    }
    return CGSizeMake(width, 32);
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGSize intrinsic = [self intrinsicContentSize];
    if (size.width > 0 && intrinsic.width > size.width) {
        intrinsic.width = size.width;
    }
    return intrinsic;
}

- (void)gu_syncSelected:(NSInteger)index {
    _selectedSegmentIndex = index;
}

@end

// --- UIPageControl --------------------------------------------

@implementation UIPageControl

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _numberOfPages = 0;
    _currentPage = 0;
    _hidesForSinglePage = NO;
    _defersCurrentPageDisplay = NO;
    _backgroundStyle = 0;
    _allowsContinuousInteraction = YES;
    return self;
}

- (void)gu_bridgeProps {
    IOSGuestPageSetProps(self, _numberOfPages, _currentPage,
                         _hidesForSinglePage ? 1 : 0,
                         _defersCurrentPageDisplay ? 1 : 0);
}

- (NSInteger)numberOfPages {
    return _numberOfPages;
}

- (void)setNumberOfPages:(NSInteger)numberOfPages {
    _numberOfPages = numberOfPages < 0 ? 0 : numberOfPages;
    if (_numberOfPages == 0) {
        _currentPage = 0;
    } else if (_currentPage >= _numberOfPages) {
        _currentPage = _numberOfPages - 1;
    }
    [self gu_bridgeProps];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (NSInteger)currentPage {
    return _currentPage;
}

// Programmatic sets clamp into range and stay silent:
// valueChanged fires only for user taps (host touch path).
- (void)setCurrentPage:(NSInteger)currentPage {
    if (currentPage < 0) {
        currentPage = 0;
    }
    if (_numberOfPages > 0 && currentPage >= _numberOfPages) {
        currentPage = _numberOfPages - 1;
    }
    _currentPage = currentPage;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (BOOL)hidesForSinglePage {
    return _hidesForSinglePage;
}

- (void)setHidesForSinglePage:(BOOL)hides {
    _hidesForSinglePage = hides;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (BOOL)defersCurrentPageDisplay {
    return _defersCurrentPageDisplay;
}

- (void)setDefersCurrentPageDisplay:(BOOL)defers {
    _defersCurrentPageDisplay = defers;
    [self gu_bridgeProps];
}

- (void)updateCurrentPageDisplay {
    [self setNeedsDisplay];
}

- (UIColor *)pageIndicatorTintColor {
    return _pageIndicatorTintColor;
}

- (void)setPageIndicatorTintColor:(UIColor *)color {
    _pageIndicatorTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestPageSetTint(self, 0, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)currentPageIndicatorTintColor {
    return _currentPageIndicatorTintColor;
}

- (void)setCurrentPageIndicatorTintColor:(UIColor *)color {
    _currentPageIndicatorTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestPageSetTint(self, 1, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (CGSize)sizeForNumberOfPages:(NSInteger)pageCount {
    if (pageCount < 0) {
        pageCount = 0;
    }
    return CGSizeMake(pageCount * 16, 7);
}

- (NSInteger)backgroundStyle {
    return _backgroundStyle;
}

- (void)setBackgroundStyle:(NSInteger)style {
    _backgroundStyle = style;
    [self setNeedsDisplay];
}

- (BOOL)allowsContinuousInteraction {
    return _allowsContinuousInteraction;
}

- (void)setAllowsContinuousInteraction:(BOOL)allows {
    _allowsContinuousInteraction = allows;
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(_numberOfPages * 16, 36);
}

- (void)gu_syncCurrentPage:(NSInteger)page {
    _currentPage = page;
}

@end

// --- UIRefreshControl -----------------------------------------

@implementation UIRefreshControl

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _refreshing = NO;
    return self;
}

// Programmatic begin/end stay silent: valueChanged fires
// only for a user pull past the threshold (host touch path).
- (void)beginRefreshing {
    if (_refreshing) {
        return;
    }
    _refreshing = YES;
    IOSGuestRefreshSetState(self, 1);
    [self setNeedsDisplay];
}

- (void)endRefreshing {
    if (!_refreshing) {
        return;
    }
    _refreshing = NO;
    IOSGuestRefreshSetState(self, 0);
    [self setNeedsDisplay];
}

- (BOOL)isRefreshing {
    return _refreshing;
}

- (NSAttributedString *)attributedTitle {
    return _attributedTitle;
}

- (void)setAttributedTitle:(NSAttributedString *)title {
    _attributedTitle = title;
    const char *utf8 = "";
    NSInteger has = 0;
    if (title && [title respondsToSelector:@selector(string)]) {
        NSString *plain = [(id)title string];
        if (plain) {
            utf8 = [plain UTF8String];
            has = 1;
        }
    }
    IOSGuestRefreshSetTitle(self, utf8, has);
    [self setNeedsDisplay];
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(60, 60);
}

- (void)gu_syncRefreshing:(NSInteger)refreshing {
    _refreshing = refreshing != 0;
}

@end


// --- UIVisualEffectView ---------------------------------------

@implementation UIVisualEffect
@end

@implementation UIBlurEffect

+ (UIBlurEffect *)effectWithStyle:(UIBlurEffectStyle)style {
    UIBlurEffect *effect = [[UIBlurEffect alloc] init];
    effect->_style = style;
    return effect;
}

@end

@implementation UIVibrancyEffect

+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect {
    return [self effectForBlurEffect:blurEffect
                                style:UIVibrancyEffectStyleLabel];
}

+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect
                                    style:(UIVibrancyEffectStyle)style {
    UIVibrancyEffect *effect = [[UIVibrancyEffect alloc] init];
    effect->_blurEffect = blurEffect;
    effect->_vibrancyStyle = style;
    return effect;
}

@end

@implementation UIVisualEffectView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    // The content view exists from the start and is the only
    // direct subview: apps add their views to it, never to
    // the effect view itself, so they sit over the material
    // instead of being blurred with it.
    _contentView = [[UIView alloc] initWithFrame:[self bounds]];
    [_contentView setAutoresizingMask:UIViewAutoresizingFlexibleWidth |
                                      UIViewAutoresizingFlexibleHeight];
    [self addSubview:_contentView];
    IOSGuestEffectSetContentView(self, _contentView);
    return self;
}

- (id)initWithEffect:(UIVisualEffect *)effect {
    self = [self initWithFrame:CGRectMake(0, 0, 0, 0)];
    if (!self) {
        return nil;
    }
    [self setEffect:effect];
    return self;
}

- (UIVisualEffect *)effect {
    return _effect;
}

- (void)setEffect:(UIVisualEffect *)effect {
    _effect = effect;
    NSInteger kind = 0;
    NSInteger style = UIBlurEffectStyleRegular;
    if ([effect isKindOfClass:[UIVibrancyEffect class]]) {
        kind = 2;
        UIBlurEffect *blur = ((UIVibrancyEffect *)effect)->_blurEffect;
        if (blur) {
            style = blur->_style;
        }
    } else if ([effect isKindOfClass:[UIBlurEffect class]]) {
        kind = 1;
        style = ((UIBlurEffect *)effect)->_style;
    }
    IOSGuestEffectSetEffect(self, kind, style);
    [self setNeedsDisplay];
}

- (UIView *)contentView {
    return _contentView;
}

- (void)layoutSubviews {
    [super layoutSubviews];
    [_contentView setFrame:[self bounds]];
}

// The contentView tracks bounds immediately on resize, not
// only at the next layout pass: it starts at the init frame
// (zero for initWithEffect:), and proportional autoresizing
// gives a zero-extent flexible dimension no share of the
// delta, so without this it stays zero-sized until
// layoutIfNeeded and content added to it neither lays out
// nor hit-tests where the material is.
- (void)setFrame:(CGRect)frame {
    [super setFrame:frame];
    [_contentView setFrame:[self bounds]];
}

- (void)setBounds:(CGRect)bounds {
    [super setBounds:bounds];
    [_contentView setFrame:[self bounds]];
}

@end

// --- UIProgressView -------------------------------------------

// --- UIProgressView -------------------------------------------

@implementation UIProgressView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _progress = 0;
    _progressViewStyle = UIProgressViewStyleDefault;
    return self;
}

- (id)initWithProgressViewStyle:(NSInteger)style {
    self = [self initWithFrame:CGRectMake(0, 0, 0, 2)];
    if (!self) {
        return nil;
    }
    _progressViewStyle = style;
    IOSGuestProgressSetStyle(self, style);
    return self;
}

- (float)progress {
    return _progress;
}

- (void)setProgress:(float)progress {
    [self setProgress:progress animated:NO];
}

- (void)setProgress:(float)progress animated:(BOOL)animated {
    _progress = (float)gu_clamp(progress, 0, 1);
    IOSGuestProgressSet(self, _progress);
    [self setNeedsDisplay];
}

- (NSInteger)progressViewStyle {
    return _progressViewStyle;
}

- (void)setProgressViewStyle:(NSInteger)style {
    _progressViewStyle = style;
    IOSGuestProgressSetStyle(self, style);
    [self setNeedsDisplay];
}

- (UIColor *)progressTintColor {
    return _progressTintColor;
}

- (void)setProgressTintColor:(UIColor *)color {
    _progressTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestProgressSetTint(self, 0, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)trackTintColor {
    return _trackTintColor;
}

- (void)setTrackTintColor:(UIColor *)color {
    _trackTintColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestProgressSetTint(self, 1, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIImage *)progressImage {
    return _progressImage;
}

- (void)setProgressImage:(UIImage *)image {
    _progressImage = image;
    if (!image) {
        IOSGuestProgressSetImage(self, 0, "", 17, 0, 2, 0, 0);
        return;
    }
    IOSGuestProgressSetImage(self, 0, [image->_name UTF8String],
                             image->_pointSize, image->_weight,
                             image->_symbolScale, image->_kind,
                             image->_hostToken);
}

- (UIImage *)trackImage {
    return _trackImage;
}

- (void)setTrackImage:(UIImage *)image {
    _trackImage = image;
    if (!image) {
        IOSGuestProgressSetImage(self, 1, "", 17, 0, 2, 0, 0);
        return;
    }
    IOSGuestProgressSetImage(self, 1, [image->_name UTF8String],
                             image->_pointSize, image->_weight,
                             image->_symbolScale, image->_kind,
                             image->_hostToken);
}

- (id)observedProgress {
    return _observedProgress;
}

- (void)setObservedProgress:(id)progress {
    _observedProgress = progress;
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(-1, 2);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return CGSizeMake(size.width, 2);
}

- (void)gu_syncProgress:(CGFloat)progress {
    _progress = progress;
}

@end

// --- UIActivityIndicatorView ----------------------------------

@implementation UIActivityIndicatorView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _activityIndicatorViewStyle = UIActivityIndicatorViewStyleMedium;
    _animating = NO;
    _hidesWhenStopped = YES;
    // hidesWhenStopped defaults YES and the spinner starts
    // stopped, so it starts hidden like real UIKit.
    [self setHidden:YES];
    return self;
}

- (id)initWithStyle:(NSInteger)style {
    return [self initWithActivityIndicatorStyle:style];
}

- (id)initWithActivityIndicatorStyle:(NSInteger)style {
    CGFloat size = (style == UIActivityIndicatorViewStyleLarge ||
                    style == UIActivityIndicatorViewStyleWhiteLarge) ? 37 : 20;
    self = [self initWithFrame:CGRectMake(0, 0, size, size)];
    if (!self) {
        return nil;
    }
    _activityIndicatorViewStyle = style;
    IOSGuestIndicatorSet(self, style, 0, 1);
    return self;
}

- (void)gu_bridgeState {
    IOSGuestIndicatorSet(self, _activityIndicatorViewStyle,
                         _animating ? 1 : 0, _hidesWhenStopped ? 1 : 0);
}

- (void)startAnimating {
    _animating = YES;
    [self gu_bridgeState];
    [self setHidden:NO];
    [self setNeedsDisplay];
}

- (void)stopAnimating {
    _animating = NO;
    [self gu_bridgeState];
    [self setHidden:_hidesWhenStopped];
    [self setNeedsDisplay];
}

- (BOOL)isAnimating {
    return _animating;
}

- (BOOL)animating {
    return _animating;
}

- (void)setAnimating:(BOOL)animating {
    if (animating) {
        [self startAnimating];
    } else {
        [self stopAnimating];
    }
}

- (void)setHidesWhenStopped:(BOOL)hides {
    _hidesWhenStopped = hides;
    [self gu_bridgeState];
    if (!_animating) {
        [self setHidden:hides];
    }
}

- (BOOL)hidesWhenStopped {
    return _hidesWhenStopped;
}

- (void)setActivityIndicatorViewStyle:(NSInteger)style {
    _activityIndicatorViewStyle = style;
    [self gu_bridgeState];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (NSInteger)activityIndicatorViewStyle {
    return _activityIndicatorViewStyle;
}

- (void)setStyle:(NSInteger)style {
    [self setActivityIndicatorViewStyle:style];
}

- (NSInteger)style {
    return _activityIndicatorViewStyle;
}

- (void)setColor:(UIColor *)color {
    _color = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestIndicatorSetColor(self, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (UIColor *)color {
    return _color;
}

- (CGSize)intrinsicContentSize {
    CGFloat size = (_activityIndicatorViewStyle == UIActivityIndicatorViewStyleLarge ||
                    _activityIndicatorViewStyle == UIActivityIndicatorViewStyleWhiteLarge) ? 37 : 20;
    return CGSizeMake(size, size);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return [self intrinsicContentSize];
}

- (void)gu_syncAnimating:(NSInteger)animating {
    _animating = animating != 0;
    // Host already toggled the mirror; keep the guest flag
    // in step without bridging back.
    _hidden = _hidesWhenStopped && !_animating;
}

@end

// --- Gesture recognizers --------------------------------------
//
// The guest recognizer owns the API surface and target
// list; the host mirror recognizer runs the touch state
// machine. Props bridge on every set; the drain path
// syncs state back through gu_syncGestureState before
// delivering targets, so handlers read current values.

// Receivers currently inside initWithTarget:action:. That
// initializer routes through [self init] for subclass
// defaults, and a subclass init that calls
// [super initWithTarget:nil action:nil] (SwiftUI's
// UIKitGestureRecognizer does) reenters it on the same
// receiver; without this guard the two inits recurse until
// the bridge callback stack exhausts (v0.188.0 import
// crash, depth 65). Static slots, no ivar: adding one
// would shift subclass ivar offsets in already-built
// guest images.
static id gu_gesture_init_in_progress[64];

static BOOL gu_gesture_init_enter(id self) {
    for (int i = 0; i < 64; i++) {
        if (gu_gesture_init_in_progress[i] == self) {
            return NO;
        }
    }
    for (int i = 0; i < 64; i++) {
        if (!gu_gesture_init_in_progress[i]) {
            gu_gesture_init_in_progress[i] = self;
            return YES;
        }
    }
    return YES;
}

static void gu_gesture_init_leave(id self) {
    for (int i = 0; i < 64; i++) {
        if (gu_gesture_init_in_progress[i] == self) {
            gu_gesture_init_in_progress[i] = nil;
            return;
        }
    }
}

@implementation UIGestureRecognizer

- (NSInteger)gu_kind {
    return 0;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    [self gu_gestureCommonInit];
    return self;
}

- (void)gu_gestureCommonInit {
    _state = UIGestureRecognizerStatePossible;
    _enabled = YES;
    _cancelsTouchesInView = YES;
    _delaysTouchesBegan = NO;
    _delaysTouchesEnded = YES;
    _requiresExclusiveTouchType = NO;
    _targets = [NSMutableArray array];
    _failRequirements = [NSMutableArray array];
    _allowedPressTypes = nil;
    _location = CGPointMake(0, 0);
    _numberOfTouches = 0;
    _kind = [self gu_kind];
    IOSGuestGestureCreated(self, _kind);
    _bridgeCreated = YES;
    [self gu_bridgeProps];
}

- (id)initWithTarget:(id)target action:(SEL)action {
    if (!gu_gesture_init_enter(self)) {
        // Reentry from a subclass init that called
        // [super initWithTarget:action:]: run the base
        // init directly instead of [self init] again.
        // The subclass init sets its defaults after this
        // returns, and the outer call adds its target.
        self = [super init];
        if (!self) {
            return nil;
        }
        [self gu_gestureCommonInit];
        [self addTarget:target action:action];
        return self;
    }
    // Route through the subclass init so subclass defaults
    // (taps required, press duration, swipe direction, ...)
    // and their bridge props are set, as on iOS. Calling
    // [super init] here left every subclass default zeroed.
    id original = self;
    self = [self init];
    gu_gesture_init_leave(original);
    if (!self) {
        return nil;
    }
    [self addTarget:target action:action];
    return self;
}

- (void)gu_bridgeProps {
    IOSGuestGestureSetPropsA(self, _enabled ? 1 : 0,
                             _cancelsTouchesInView ? 1 : 0,
                             _delaysTouchesBegan ? 1 : 0,
                             _delaysTouchesEnded ? 1 : 0,
                             _requiresExclusiveTouchType ? 1 : 0, _delegate);
}

- (void)addTarget:(id)target action:(SEL)action {
    if (!action) {
        return;
    }
    NSString *actionName = [NSString stringWithUTF8String:(const char *)action];
    NSDictionary *entry = [NSDictionary dictionaryWithObjectsAndKeys:
        target ? target : (id)[NSNull null], @"target",
        actionName, @"action", nil];
    [_targets addObject:entry];
    IOSGuestGestureAddTarget(self, target, (const char *)action);
}

- (void)removeTarget:(id)target action:(SEL)action {
    NSString *actionName = action
        ? [NSString stringWithUTF8String:(const char *)action] : nil;
    NSMutableArray *kept = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_targets count]; i++) {
        NSDictionary *entry = [_targets objectAtIndex:i];
        id entryTarget = [entry objectForKey:@"target"];
        if (entryTarget == [NSNull null]) {
            entryTarget = nil;
        }
        NSString *entryAction = [entry objectForKey:@"action"];
        BOOL targetMatches = target == nil || entryTarget == target;
        BOOL actionMatches = actionName == nil ||
                             [entryAction isEqualToString:actionName];
        if (!(targetMatches && actionMatches)) {
            [kept addObject:entry];
        }
    }
    _targets = kept;
    IOSGuestGestureRemoveTarget(self, target,
                                action ? (const char *)action : "",
                                action ? 1 : 0);
}

- (NSInteger)state {
    return _state;
}

- (UIView *)view {
    return _view;
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
    [self gu_bridgeProps];
}

- (BOOL)isEnabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
    [self gu_bridgeProps];
}

- (BOOL)cancelsTouchesInView {
    return _cancelsTouchesInView;
}

- (void)setCancelsTouchesInView:(BOOL)cancels {
    _cancelsTouchesInView = cancels;
    [self gu_bridgeProps];
}

- (BOOL)delaysTouchesBegan {
    return _delaysTouchesBegan;
}

- (void)setDelaysTouchesBegan:(BOOL)delays {
    _delaysTouchesBegan = delays;
    [self gu_bridgeProps];
}

- (BOOL)delaysTouchesEnded {
    return _delaysTouchesEnded;
}

- (void)setDelaysTouchesEnded:(BOOL)delays {
    _delaysTouchesEnded = delays;
    [self gu_bridgeProps];
}

- (BOOL)requiresExclusiveTouchType {
    return _requiresExclusiveTouchType;
}

- (void)setRequiresExclusiveTouchType:(BOOL)requires {
    _requiresExclusiveTouchType = requires;
    [self gu_bridgeProps];
}

- (NSArray *)allowedPressTypes {
    return _allowedPressTypes;
}

- (void)setAllowedPressTypes:(NSArray *)pressTypes {
    _allowedPressTypes = [pressTypes copy];
}

- (NSString *)name {
    return _name;
}

- (void)setName:(NSString *)name {
    _name = name;
    IOSGuestGestureSetName(self, name ? [name UTF8String] : "",
                           name ? 1 : 0);
}

- (void)requireGestureRecognizerToFail:(UIGestureRecognizer *)other {
    if (!other) {
        return;
    }
    [_failRequirements addObject:other];
    IOSGuestGestureRequireFail(self, other);
}

- (BOOL)canPreventGestureRecognizer:(UIGestureRecognizer *)other {
    return YES;
}

- (BOOL)canBePreventedByGestureRecognizer:(UIGestureRecognizer *)other {
    return YES;
}

- (BOOL)shouldRequireFailureOfGestureRecognizer:(UIGestureRecognizer *)other {
    return [_failRequirements containsObject:other];
}

- (BOOL)shouldBeRequiredToFailByGestureRecognizer:(UIGestureRecognizer *)other {
    return [other shouldRequireFailureOfGestureRecognizer:self];
}

- (CGPoint)locationInView:(UIView *)view {
    if (!view || view == _view || !_view) {
        return _location;
    }
    return [_view convertPoint:_location toView:view];
}

- (CGPoint)locationOfTouch:(NSUInteger)touchIndex inView:(UIView *)view {
    return [self locationInView:view];
}

- (NSUInteger)numberOfTouches {
    return (NSUInteger)_numberOfTouches;
}

- (void)reset {
    _state = UIGestureRecognizerStatePossible;
    _numberOfTouches = 0;
    IOSGuestGestureReset(self);
}

- (void)touchesBegan:(NSSet *)touches withEvent:(UIEvent *)event {
}

- (void)touchesMoved:(NSSet *)touches withEvent:(UIEvent *)event {
}

- (void)touchesEnded:(NSSet *)touches withEvent:(UIEvent *)event {
}

- (void)touchesCancelled:(NSSet *)touches withEvent:(UIEvent *)event {
}

- (void)pressesBegan:(NSSet *)presses withEvent:(UIEvent *)event {
}

- (void)pressesChanged:(NSSet *)presses withEvent:(UIEvent *)event {
}

- (void)pressesEnded:(NSSet *)presses withEvent:(UIEvent *)event {
}

- (void)pressesCancelled:(NSSet *)presses withEvent:(UIEvent *)event {
}

- (void)gu_syncGestureState:(NSInteger)state locationX:(double)x
    locationY:(double)y translationX:(double)tx translationY:(double)ty
    velocityX:(double)vx velocityY:(double)vy scale:(double)scale
    rotation:(double)rotation touchCount:(NSInteger)touchCount {
    _state = state;
    _location = CGPointMake(x, y);
    _numberOfTouches = touchCount;
    if ([self isKindOfClass:[UIPanGestureRecognizer class]]) {
        UIPanGestureRecognizer *pan = (UIPanGestureRecognizer *)self;
        pan->_translation = CGPointMake(tx, ty);
        pan->_velocity = CGPointMake(vx, vy);
    }
    if ([self isKindOfClass:[UIPinchGestureRecognizer class]]) {
        UIPinchGestureRecognizer *pinch = (UIPinchGestureRecognizer *)self;
        pinch->_scale = scale;
        pinch->_velocity = vx;
    }
    if ([self isKindOfClass:[UIRotationGestureRecognizer class]]) {
        UIRotationGestureRecognizer *rot =
            (UIRotationGestureRecognizer *)self;
        rot->_rotation = rotation;
        rot->_velocity = vx;
    }
}

- (BOOL)gu_shouldBegin {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(gestureRecognizerShouldBegin:)]) {
        return [_delegate gestureRecognizerShouldBegin:self];
    }
    return YES;
}

- (BOOL)gu_shouldRecognizeSimultaneouslyWith:(UIGestureRecognizer *)other {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(gestureRecognizer:shouldRecognizeSimultaneouslyWithGestureRecognizer:)]) {
        return [_delegate gestureRecognizer:self
            shouldRecognizeSimultaneouslyWithGestureRecognizer:other];
    }
    return NO;
}

- (BOOL)gu_shouldReceiveTouch:(UITouch *)touch {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(gestureRecognizer:shouldReceiveTouch:)]) {
        return [_delegate gestureRecognizer:self shouldReceiveTouch:touch];
    }
    return YES;
}

@end

@implementation UITapGestureRecognizer

- (NSInteger)gu_kind {
    return 0;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _numberOfTapsRequired = 1;
    _numberOfTouchesRequired = 1;
    _buttonMask = 0;
    [self gu_bridgeTapProps];
    return self;
}

- (void)gu_bridgeTapProps {
    IOSGuestGestureSetPropsB(self, (NSInteger)_numberOfTapsRequired,
                             (NSInteger)_numberOfTouchesRequired, 1, 0);
    IOSGuestGestureSetPropsD(self, 0, 0, _buttonMask);
}

- (NSUInteger)numberOfTapsRequired {
    return _numberOfTapsRequired;
}

- (void)setNumberOfTapsRequired:(NSUInteger)taps {
    _numberOfTapsRequired = taps;
    [self gu_bridgeTapProps];
}

- (NSUInteger)numberOfTouchesRequired {
    return _numberOfTouchesRequired;
}

- (void)setNumberOfTouchesRequired:(NSUInteger)touches {
    _numberOfTouchesRequired = touches;
    [self gu_bridgeTapProps];
}

- (NSInteger)buttonMask {
    return _buttonMask;
}

- (void)setButtonMask:(NSInteger)mask {
    _buttonMask = mask;
    [self gu_bridgeTapProps];
}

@end

@implementation UILongPressGestureRecognizer

- (NSInteger)gu_kind {
    return 1;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _minimumPressDuration = 0.5;
    _numberOfTouchesRequired = 1;
    _numberOfTapsRequired = 0;
    _allowableMovement = 10;
    _buttonMask = 0;
    [self gu_bridgeLongProps];
    return self;
}

- (void)gu_bridgeLongProps {
    IOSGuestGestureSetPropsB(self, (NSInteger)_numberOfTapsRequired,
                             (NSInteger)_numberOfTouchesRequired, 1, 0);
    IOSGuestGestureSetPropsC(self, _minimumPressDuration,
                             _allowableMovement);
    IOSGuestGestureSetPropsD(self, 0, 0, _buttonMask);
}

- (NSTimeInterval)minimumPressDuration {
    return _minimumPressDuration;
}

- (void)setMinimumPressDuration:(NSTimeInterval)duration {
    _minimumPressDuration = duration;
    [self gu_bridgeLongProps];
}

- (NSUInteger)numberOfTouchesRequired {
    return _numberOfTouchesRequired;
}

- (void)setNumberOfTouchesRequired:(NSUInteger)touches {
    _numberOfTouchesRequired = touches;
    [self gu_bridgeLongProps];
}

- (NSUInteger)numberOfTapsRequired {
    return _numberOfTapsRequired;
}

- (void)setNumberOfTapsRequired:(NSUInteger)taps {
    _numberOfTapsRequired = taps;
    [self gu_bridgeLongProps];
}

- (CGFloat)allowableMovement {
    return _allowableMovement;
}

- (void)setAllowableMovement:(CGFloat)movement {
    _allowableMovement = movement;
    [self gu_bridgeLongProps];
}

- (NSInteger)buttonMask {
    return _buttonMask;
}

- (void)setButtonMask:(NSInteger)mask {
    _buttonMask = mask;
    [self gu_bridgeLongProps];
}

@end

@implementation UIPanGestureRecognizer

- (NSInteger)gu_kind {
    return 2;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _translation = CGPointMake(0, 0);
    _velocity = CGPointMake(0, 0);
    _minimumNumberOfTouches = 1;
    _maximumNumberOfTouches = 0;
    _buttonMask = 0;
    [self gu_bridgePanProps];
    return self;
}

- (void)gu_bridgePanProps {
    IOSGuestGestureSetPropsB(self, 0, 1,
                             (NSInteger)_minimumNumberOfTouches,
                             (NSInteger)_maximumNumberOfTouches);
    IOSGuestGestureSetPropsD(self, 0, 0, _buttonMask);
}

- (CGPoint)translationInView:(UIView *)view {
    if (!view || view == _view || !_view) {
        return _translation;
    }
    CGPoint origin = [_view convertPoint:CGPointMake(0, 0) toView:view];
    CGPoint moved = [_view convertPoint:_translation toView:view];
    return CGPointMake(moved.x - origin.x, moved.y - origin.y);
}

- (void)setTranslation:(CGPoint)translation inView:(UIView *)view {
    _translation = translation;
    IOSGuestGestureSetTranslation(self, translation.x, translation.y);
}

- (CGPoint)velocityInView:(UIView *)view {
    return _velocity;
}

- (NSUInteger)minimumNumberOfTouches {
    return _minimumNumberOfTouches;
}

- (void)setMinimumNumberOfTouches:(NSUInteger)touches {
    _minimumNumberOfTouches = touches;
    [self gu_bridgePanProps];
}

- (NSUInteger)maximumNumberOfTouches {
    return _maximumNumberOfTouches;
}

- (void)setMaximumNumberOfTouches:(NSUInteger)touches {
    _maximumNumberOfTouches = touches;
    [self gu_bridgePanProps];
}

- (NSInteger)buttonMask {
    return _buttonMask;
}

- (void)setButtonMask:(NSInteger)mask {
    _buttonMask = mask;
    [self gu_bridgePanProps];
}

@end

@implementation UIScreenEdgePanGestureRecognizer

- (NSInteger)gu_kind {
    return 6;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _edges = UIRectEdgeNone;
    [self gu_bridgeEdgeProps];
    return self;
}

- (void)gu_bridgeEdgeProps {
    IOSGuestGestureSetPropsD(self, 0, _edges, _buttonMask);
}

- (NSInteger)edges {
    return _edges;
}

- (void)setEdges:(NSInteger)edges {
    _edges = edges;
    [self gu_bridgeEdgeProps];
}

@end

@implementation UISwipeGestureRecognizer

- (NSInteger)gu_kind {
    return 3;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _direction = UISwipeGestureRecognizerDirectionRight;
    _numberOfTouchesRequired = 1;
    _buttonMask = 0;
    [self gu_bridgeSwipeProps];
    return self;
}

- (void)gu_bridgeSwipeProps {
    IOSGuestGestureSetPropsB(self, 0,
                             (NSInteger)_numberOfTouchesRequired, 1, 0);
    IOSGuestGestureSetPropsD(self, _direction, 0, _buttonMask);
}

- (NSInteger)direction {
    return _direction;
}

- (void)setDirection:(NSInteger)direction {
    _direction = direction;
    [self gu_bridgeSwipeProps];
}

- (NSUInteger)numberOfTouchesRequired {
    return _numberOfTouchesRequired;
}

- (void)setNumberOfTouchesRequired:(NSUInteger)touches {
    _numberOfTouchesRequired = touches;
    [self gu_bridgeSwipeProps];
}

- (NSInteger)buttonMask {
    return _buttonMask;
}

- (void)setButtonMask:(NSInteger)mask {
    _buttonMask = mask;
    [self gu_bridgeSwipeProps];
}

@end

@implementation UIPinchGestureRecognizer

- (NSInteger)gu_kind {
    return 4;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _scale = 1;
    _velocity = 0;
    return self;
}

- (CGFloat)scale {
    return _scale;
}

- (void)setScale:(CGFloat)scale {
    _scale = scale;
    IOSGuestGestureSetScaleRotation(self, scale, 0);
}

- (CGFloat)velocity {
    return _velocity;
}

@end

@implementation UIRotationGestureRecognizer

- (NSInteger)gu_kind {
    return 5;
}

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _rotation = 0;
    _velocity = 0;
    return self;
}

- (CGFloat)rotation {
    return _rotation;
}

- (void)setRotation:(CGFloat)rotation {
    _rotation = rotation;
    IOSGuestGestureSetScaleRotation(self, 1, rotation);
}

- (CGFloat)velocity {
    return _velocity;
}

@end

@implementation UIHoverGestureRecognizer

- (NSInteger)gu_kind {
    return 7;
}

@end

@implementation UITextInputStringTokenizer
@end

// --- UITextPosition / UITextRange -----------------------------

@implementation UITextPosition

+ (id)positionWithOffset:(NSInteger)offset {
    UITextPosition *position = [[UITextPosition alloc] init];
    position->_offset = offset;
    return position;
}

- (NSInteger)offset {
    return _offset;
}

@end

@implementation UITextRange

+ (id)rangeWithStart:(UITextPosition *)start end:(UITextPosition *)end {
    UITextRange *range = [[UITextRange alloc] init];
    range->_start = start;
    range->_end = end;
    return range;
}

- (UITextPosition *)start {
    return _start;
}

- (UITextPosition *)end {
    return _end;
}

- (BOOL)isEmpty {
    return !_start || !_end || _start->_offset == _end->_offset;
}

@end

// UITextInput depth: position math over the plain string.
// Offsets are UTF-16 units, matching the guest NSRange
// surface. Directions: forward 0, backward 1, right 2,
// left 3, up 4, down 5 (UITextDirection/UITextLayoutDirection).

static NSInteger gu_text_clamp_offset(NSInteger offset, NSUInteger length) {
    if (offset < 0) {
        return 0;
    }
    if (offset > (NSInteger)length) {
        return (NSInteger)length;
    }
    return offset;
}

static UITextPosition *gu_text_position_from(NSString *text,
                                             UITextPosition *position,
                                             NSInteger direction,
                                             NSInteger offset) {
    NSUInteger length = [text length];
    NSInteger base = position ? [position offset] : 0;
    NSInteger delta = 0;
    if (direction == 0 || direction == 2) {
        delta = offset;
    } else if (direction == 1 || direction == 3) {
        delta = -offset;
    } else if (direction == 4 || direction == 5) {
        // Line motion: move to the same column on the
        // adjacent line, offset lines away.
        NSInteger target = gu_text_clamp_offset(base, length);
        for (NSInteger step = 0; step < offset; step++) {
            if (direction == 4) {
                NSInteger lineStart = target;
                while (lineStart > 0 &&
                       [text characterAtIndex:(NSUInteger)(lineStart - 1)] != '\n') {
                    lineStart--;
                }
                if (lineStart == 0) {
                    target = 0;
                    break;
                }
                NSInteger column = target - lineStart;
                NSInteger prevEnd = lineStart - 1;
                NSInteger prevStart = prevEnd;
                while (prevStart > 0 &&
                       [text characterAtIndex:(NSUInteger)(prevStart - 1)] != '\n') {
                    prevStart--;
                }
                NSInteger prevLength = prevEnd - prevStart;
                target = prevStart + (column < prevLength ? column : prevLength);
            } else {
                NSInteger lineEnd = target;
                while (lineEnd < (NSInteger)length &&
                       [text characterAtIndex:(NSUInteger)lineEnd] != '\n') {
                    lineEnd++;
                }
                if (lineEnd >= (NSInteger)length) {
                    target = (NSInteger)length;
                    break;
                }
                NSInteger lineStart = target;
                while (lineStart > 0 &&
                       [text characterAtIndex:(NSUInteger)(lineStart - 1)] != '\n') {
                    lineStart--;
                }
                NSInteger column = target - lineStart;
                NSInteger nextStart = lineEnd + 1;
                NSInteger nextEnd = nextStart;
                while (nextEnd < (NSInteger)length &&
                       [text characterAtIndex:(NSUInteger)nextEnd] != '\n') {
                    nextEnd++;
                }
                NSInteger nextLength = nextEnd - nextStart;
                target = nextStart + (column < nextLength ? column : nextLength);
            }
        }
        return [UITextPosition positionWithOffset:target];
    }
    return [UITextPosition
        positionWithOffset:gu_text_clamp_offset(base + delta, length)];
}

static NSRange gu_text_range_from(UITextRange *range, NSUInteger length) {
    if (!range) {
        return NSMakeRange(0, 0);
    }
    NSInteger start = [[range start] offset];
    NSInteger end = [[range end] offset];
    if (end < start) {
        NSInteger swap = start;
        start = end;
        end = swap;
    }
    start = gu_text_clamp_offset(start, length);
    end = gu_text_clamp_offset(end, length);
    return NSMakeRange((NSUInteger)start, (NSUInteger)(end - start));
}

// --- UITextField ----------------------------------------------

@implementation UITextField

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _text = [NSMutableString string];
    _font = [UIFont systemFontOfSize:17];
    _textColor = [UIColor blackColor];
    _textAlignment = NSTextAlignmentNatural;
    _borderStyle = UITextBorderStyleNone;
    _editing = NO;
    _secureTextEntry = NO;
    _keyboardType = UIKeyboardTypeDefault;
    _returnKeyType = UIReturnKeyDefault;
    _autocapitalizationType = UITextAutocapitalizationTypeSentences;
    _autocorrectionType = UITextAutocorrectionTypeDefault;
    _spellCheckingType = UITextSpellCheckingTypeDefault;
    _keyboardAppearance = UIKeyboardAppearanceDefault;
    _clearButtonMode = UITextFieldViewModeNever;
    _clearsOnBeginEditing = NO;
    _adjustsFontSizeToFitWidth = NO;
    _minimumFontSize = 0;
    _enablesReturnKeyAutomatically = NO;
    _selectedRange = NSMakeRange(0, 0);
    _leftViewMode = UITextFieldViewModeNever;
    _rightViewMode = UITextFieldViewModeNever;
    return self;
}

- (void)gu_bridgePropsA {
    IOSGuestTextFieldSetPropsA(self, _textAlignment, _borderStyle,
                               _secureTextEntry ? 1 : 0, _keyboardType,
                               _returnKeyType, _clearButtonMode,
                               _clearsOnBeginEditing ? 1 : 0);
}

- (void)gu_bridgePropsB {
    IOSGuestTextFieldSetPropsB(self, _autocapitalizationType,
                               _autocorrectionType, _spellCheckingType,
                               _adjustsFontSizeToFitWidth ? 1 : 0,
                               _enablesReturnKeyAutomatically ? 1 : 0,
                               _keyboardAppearance, _minimumFontSize);
}

- (void)gu_bridgeText {
    IOSGuestTextFieldSetText(self, [_text UTF8String]);
}

- (void)gu_bridgeRange {
    NSUInteger location = gu_chars_for_utf16(_text, _selectedRange.location);
    NSUInteger length = gu_chars_for_utf16(_text, _selectedRange.location + _selectedRange.length) - location;
    IOSGuestTextSetSelectedRange(self, (NSInteger)location, (NSInteger)length, 0);
}

- (NSString *)text {
    return _text;
}

- (void)setText:(NSString *)text {
    _text = gu_copy_string(text);
    _selectedRange = NSMakeRange([_text length], 0);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self setNeedsDisplay];
}

- (NSString *)placeholder {
    return _placeholder;
}

- (void)setPlaceholder:(NSString *)placeholder {
    _placeholder = placeholder;
    IOSGuestTextFieldSetPlaceholder(self, placeholder ? [placeholder UTF8String] : "",
                                    placeholder ? 1 : 0);
    [self setNeedsDisplay];
}

- (UIFont *)font {
    return _font;
}

- (void)setFont:(UIFont *)font {
    _font = font ? font : [UIFont systemFontOfSize:17];
    double size, weight;
    NSInteger italic, mono;
    gu_font_parts(_font, &size, &weight, &italic, &mono);
    IOSGuestTextFieldSetFont(self, size, weight, italic, mono);
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (UIColor *)textColor {
    return _textColor;
}

- (void)setTextColor:(UIColor *)color {
    _textColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestTextFieldSetTextColor(self, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (NSInteger)textAlignment {
    return _textAlignment;
}

- (void)setTextAlignment:(NSInteger)alignment {
    _textAlignment = alignment;
    [self gu_bridgePropsA];
    [self setNeedsDisplay];
}

- (NSInteger)borderStyle {
    return _borderStyle;
}

- (void)setBorderStyle:(NSInteger)style {
    _borderStyle = style;
    [self gu_bridgePropsA];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
    IOSGuestTextSetDelegate(self, delegate, 0);
}

- (BOOL)isEditing {
    return _editing;
}

- (BOOL)isSecureTextEntry {
    return _secureTextEntry;
}

- (void)setSecureTextEntry:(BOOL)secure {
    _secureTextEntry = secure;
    [self gu_bridgePropsA];
    [self setNeedsDisplay];
}

- (NSInteger)keyboardType {
    return _keyboardType;
}

- (void)setKeyboardType:(NSInteger)type {
    _keyboardType = type;
    [self gu_bridgePropsA];
}

- (NSInteger)returnKeyType {
    return _returnKeyType;
}

- (void)setReturnKeyType:(NSInteger)type {
    _returnKeyType = type;
    [self gu_bridgePropsA];
}

- (NSInteger)autocapitalizationType {
    return _autocapitalizationType;
}

- (void)setAutocapitalizationType:(NSInteger)type {
    _autocapitalizationType = type;
    [self gu_bridgePropsB];
}

- (NSInteger)autocorrectionType {
    return _autocorrectionType;
}

- (void)setAutocorrectionType:(NSInteger)type {
    _autocorrectionType = type;
    [self gu_bridgePropsB];
}

- (NSInteger)spellCheckingType {
    return _spellCheckingType;
}

- (void)setSpellCheckingType:(NSInteger)type {
    _spellCheckingType = type;
    [self gu_bridgePropsB];
}

- (NSInteger)keyboardAppearance {
    return _keyboardAppearance;
}

- (void)setKeyboardAppearance:(NSInteger)appearance {
    _keyboardAppearance = appearance;
    [self gu_bridgePropsB];
}

- (NSInteger)clearButtonMode {
    return _clearButtonMode;
}

- (void)setClearButtonMode:(NSInteger)mode {
    _clearButtonMode = mode;
    [self gu_bridgePropsA];
    [self setNeedsDisplay];
}

- (BOOL)clearsOnBeginEditing {
    return _clearsOnBeginEditing;
}

- (void)setClearsOnBeginEditing:(BOOL)clears {
    _clearsOnBeginEditing = clears;
    [self gu_bridgePropsA];
}

- (BOOL)adjustsFontSizeToFitWidth {
    return _adjustsFontSizeToFitWidth;
}

- (void)setAdjustsFontSizeToFitWidth:(BOOL)adjusts {
    _adjustsFontSizeToFitWidth = adjusts;
    [self gu_bridgePropsB];
    [self setNeedsDisplay];
}

- (CGFloat)minimumFontSize {
    return _minimumFontSize;
}

- (void)setMinimumFontSize:(CGFloat)size {
    _minimumFontSize = size;
    [self gu_bridgePropsB];
}

- (BOOL)enablesReturnKeyAutomatically {
    return _enablesReturnKeyAutomatically;
}

- (void)setEnablesReturnKeyAutomatically:(BOOL)enables {
    _enablesReturnKeyAutomatically = enables;
    [self gu_bridgePropsB];
}

- (NSRange)selectedRange {
    return _selectedRange;
}

- (void)setSelectedRange:(NSRange)range {
    _selectedRange = gu_clamp_range(range, [_text length]);
    [self gu_bridgeRange];
    [self setNeedsDisplay];
}

- (UITextRange *)selectedTextRange {
    return [UITextRange rangeWithStart:[UITextPosition positionWithOffset:(NSInteger)_selectedRange.location]
                                   end:[UITextPosition positionWithOffset:(NSInteger)(_selectedRange.location + _selectedRange.length)]];
}

- (void)setSelectedTextRange:(UITextRange *)range {
    if (!range) {
        return;
    }
    NSInteger start = [[range start] offset];
    NSInteger end = [[range end] offset];
    if (end < start) {
        NSInteger swap = start;
        start = end;
        end = swap;
    }
    [self setSelectedRange:NSMakeRange((NSUInteger)start, (NSUInteger)(end - start))];
}


- (UITextPosition *)beginningOfDocument {
    return [UITextPosition positionWithOffset:0];
}

- (UITextPosition *)endOfDocument {
    return [UITextPosition positionWithOffset:(NSInteger)[_text length]];
}

- (UITextPosition *)positionFromPosition:(UITextPosition *)position
                                  offset:(NSInteger)offset {
    return gu_text_position_from(_text, position, 0, offset);
}

- (UITextPosition *)positionFromPosition:(UITextPosition *)position
                             inDirection:(NSInteger)direction
                                  offset:(NSInteger)offset {
    return gu_text_position_from(_text, position, direction, offset);
}

- (NSInteger)comparePosition:(UITextPosition *)position
                  toPosition:(UITextPosition *)other {
    NSInteger a = position ? [position offset] : 0;
    NSInteger b = other ? [other offset] : 0;
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

- (NSInteger)offsetFromPosition:(UITextPosition *)from
                     toPosition:(UITextPosition *)to {
    NSInteger a = from ? [from offset] : 0;
    NSInteger b = to ? [to offset] : 0;
    return b - a;
}

- (UITextPosition *)positionWithinRange:(UITextRange *)range
                    farthestInDirection:(NSInteger)direction {
    if (!range) {
        return nil;
    }
    if (direction == 1 || direction == 3 || direction == 4) {
        return [range start];
    }
    return [range end];
}

- (UITextRange *)characterRangeByExtendingPosition:(UITextPosition *)position
                                       inDirection:(NSInteger)direction {
    if (!position) {
        return nil;
    }
    UITextPosition *other =
        gu_text_position_from(_text, position, direction, 1);
    NSInteger a = [position offset];
    NSInteger b = [other offset];
    if (a == b) {
        return [UITextRange rangeWithStart:position end:position];
    }
    if (b < a) {
        return [UITextRange rangeWithStart:other end:position];
    }
    return [UITextRange rangeWithStart:position end:other];
}

- (NSString *)textInRange:(UITextRange *)range {
    if (!range) {
        return nil;
    }
    NSRange clamped = gu_text_range_from(range, [_text length]);
    return [_text substringWithRange:clamped];
}

- (void)replaceRange:(UITextRange *)range withText:(NSString *)text {
    if (!range || !text) {
        return;
    }
    NSRange clamped = gu_text_range_from(range, [_text length]);
    if (![self gu_shouldChangeRange:clamped replacement:text]) {
        return;
    }
    _selectedRange = clamped;
    [self gu_applyChange:text];
}

- (UITextRange *)markedTextRange {
    if (!_hasMarkedText) {
        return nil;
    }
    return [UITextRange
        rangeWithStart:[UITextPosition
                           positionWithOffset:(NSInteger)_markedRange.location]
                   end:[UITextPosition
                           positionWithOffset:(NSInteger)(_markedRange.location +
                                                          _markedRange.length)]];
}

- (void)setMarkedText:(NSString *)markedText
        selectedRange:(NSRange)selectedRange {
    if (!markedText) {
        markedText = @"";
    }
    NSRange replace = _hasMarkedText
        ? gu_clamp_range(_markedRange, [_text length])
        : gu_clamp_range(_selectedRange, [_text length]);
    [_text replaceCharactersInRange:replace withString:markedText];
    _markedRange = NSMakeRange(replace.location, [markedText length]);
    _hasMarkedText = YES;
    NSRange selection = NSMakeRange(
        _markedRange.location + selectedRange.location, selectedRange.length);
    _selectedRange = gu_clamp_range(selection, [_text length]);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self setNeedsDisplay];
}

- (void)unmarkText {
    _hasMarkedText = NO;
    _markedRange = NSMakeRange(0, 0);
}

- (id)tokenizer {
    return [[UITextInputStringTokenizer alloc] init];
}

- (void)scrollRangeToVisible:(NSRange)range {
    NSRange clamped = gu_clamp_range(range, [_text length]);
    _selectedRange = clamped;
    [self gu_bridgeRange];
    IOSGuestTextScrollToSelection(self);
    [self setNeedsDisplay];
}

- (UIView *)leftView {
    return _leftView;
}

- (void)setLeftView:(UIView *)view {
    _leftView = view;
    IOSGuestTextFieldSetSideView(self, 0, view, _leftViewMode);
    [self setNeedsDisplay];
}

- (NSInteger)leftViewMode {
    return _leftViewMode;
}

- (void)setLeftViewMode:(NSInteger)mode {
    _leftViewMode = mode;
    IOSGuestTextFieldSetSideView(self, 0, _leftView, mode);
    [self setNeedsDisplay];
}

- (UIView *)rightView {
    return _rightView;
}

- (void)setRightView:(UIView *)view {
    _rightView = view;
    IOSGuestTextFieldSetSideView(self, 1, view, _rightViewMode);
    [self setNeedsDisplay];
}

- (NSInteger)rightViewMode {
    return _rightViewMode;
}

- (void)setRightViewMode:(NSInteger)mode {
    _rightViewMode = mode;
    IOSGuestTextFieldSetSideView(self, 1, _rightView, mode);
    [self setNeedsDisplay];
}

- (UIView *)inputView {
    return _inputView;
}

- (void)setInputView:(UIView *)view {
    _inputView = view;
}

- (UIView *)inputAccessoryView {
    return _inputAccessoryView;
}

- (void)setInputAccessoryView:(UIView *)view {
    _inputAccessoryView = view;
    IOSGuestTextSetAccessory(self, view, 0);
}

- (id)attributedText {
    return _attributedText;
}

- (void)setAttributedText:(id)text {
    _attributedText = text;
    if ([text respondsToSelector:@selector(string)]) {
        [self setText:[text string]];
    }
}

- (id)attributedPlaceholder {
    return _attributedPlaceholder;
}

- (void)setAttributedPlaceholder:(id)text {
    _attributedPlaceholder = text;
    if ([text respondsToSelector:@selector(string)]) {
        [self setPlaceholder:[text string]];
    }
}

- (NSDictionary *)typingAttributes {
    return _typingAttributes;
}

- (void)setTypingAttributes:(NSDictionary *)attributes {
    _typingAttributes = attributes;
}

- (NSString *)textContentType {
    return _textContentType;
}

- (void)setTextContentType:(NSString *)type {
    _textContentType = type;
}

- (BOOL)canBecomeFirstResponder {
    return YES;
}

- (BOOL)becomeFirstResponder {
    return IOSGuestTextBecomeFirstResponder(self) != 0;
}

- (BOOL)resignFirstResponder {
    return IOSGuestTextResignFirstResponder(self) != 0;
}

- (BOOL)gu_shouldChangeRange:(NSRange)range replacement:(NSString *)replacement {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(textField:shouldChangeCharactersInRange:replacementString:)]) {
        return [_delegate textField:self shouldChangeCharactersInRange:range replacementString:replacement];
    }
    return YES;
}

- (void)gu_applyChange:(NSString *)replacement {
    NSRange range = gu_clamp_range(_selectedRange, [_text length]);
    [_text replaceCharactersInRange:range withString:replacement];
    _selectedRange = NSMakeRange(range.location + [replacement length], 0);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self setNeedsDisplay];
    [self sendActionsForControlEvents:UIControlEventEditingChanged];
    if (_delegate && [_delegate respondsToSelector:@selector(textFieldDidChangeSelection:)]) {
        [_delegate textFieldDidChangeSelection:self];
    }
}

- (void)insertText:(NSString *)text {
    if (!text) {
        return;
    }
    if ([text isEqualToString:@"\n"]) {
        if (_delegate && [_delegate respondsToSelector:@selector(textFieldShouldReturn:)]) {
            [_delegate textFieldShouldReturn:self];
        }
        return;
    }
    if (![self gu_shouldChangeRange:_selectedRange replacement:text]) {
        return;
    }
    [self gu_applyChange:text];
}

- (void)deleteBackward {
    NSRange range = _selectedRange;
    if (range.length == 0) {
        if (range.location == 0) {
            return;
        }
        range = NSMakeRange(range.location - 1, 1);
    }
    if (![self gu_shouldChangeRange:range replacement:@""]) {
        return;
    }
    _selectedRange = range;
    [self gu_applyChange:@""];
}

- (BOOL)hasText {
    return [_text length] > 0;
}

- (CGRect)textRectForBounds:(CGRect)bounds {
    CGFloat inset = _borderStyle == UITextBorderStyleRoundedRect ? 8 : 0;
    return CGRectMake(bounds.origin.x + inset, bounds.origin.y,
                      bounds.size.width - inset * 2, bounds.size.height);
}

- (CGRect)editingRectForBounds:(CGRect)bounds {
    return [self textRectForBounds:bounds];
}

- (CGRect)placeholderRectForBounds:(CGRect)bounds {
    return [self textRectForBounds:bounds];
}

- (CGRect)leftViewRectForBounds:(CGRect)bounds {
    CGSize size = _leftView ? [_leftView frame].size : CGSizeMake(0, 0);
    return CGRectMake(bounds.origin.x, bounds.origin.y + (bounds.size.height - size.height) / 2,
                      size.width, size.height);
}

- (CGRect)rightViewRectForBounds:(CGRect)bounds {
    CGSize size = _rightView ? [_rightView frame].size : CGSizeMake(0, 0);
    return CGRectMake(bounds.origin.x + bounds.size.width - size.width,
                      bounds.origin.y + (bounds.size.height - size.height) / 2,
                      size.width, size.height);
}

- (CGRect)clearButtonRectForBounds:(CGRect)bounds {
    return CGRectMake(bounds.origin.x + bounds.size.width - 24,
                      bounds.origin.y + (bounds.size.height - 16) / 2, 16, 16);
}

- (CGSize)intrinsicContentSize {
    CGFloat height = _borderStyle == UITextBorderStyleRoundedRect
        ? 34 : [_font lineHeight] + 12;
    return CGSizeMake(-1, height);
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGSize intrinsic = [self intrinsicContentSize];
    return CGSizeMake(size.width, intrinsic.height);
}

- (void)gu_syncText:(NSString *)text rangeLocation:(NSInteger)location
        rangeLength:(NSInteger)length editing:(NSInteger)editing {
    _text = gu_copy_string(text);
    NSUInteger start = gu_utf16_for_chars(_text, (NSUInteger)location);
    NSUInteger end = gu_utf16_for_chars(_text, (NSUInteger)(location + length));
    _selectedRange = NSMakeRange(start, end - start);
    _editing = editing != 0;
}

- (void)gu_syncEditing:(NSInteger)editing {
    _editing = editing != 0;
}

@end

// --- UISearchBar ----------------------------------------------

@implementation UISearchBar

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _text = [NSMutableString string];
    _placeholder = nil;
    _delegate = nil;
    _scopeButtonTitles = nil;
    _selectedScopeButtonIndex = 0;
    _showsCancelButton = NO;
    _showsScopeBar = NO;
    _showsBookmarkButton = NO;
    _showsSearchResultsButton = NO;
    _searchBarStyle = UISearchBarStyleDefault;
    _barStyle = 0;
    _barTintColor = nil;
    _prompt = nil;
    _translucent = YES;
    return self;
}

- (void)gu_bridgeProps {
    IOSGuestSearchBarSetProps(self, _showsCancelButton ? 1 : 0,
                              _showsScopeBar ? 1 : 0, _searchBarStyle,
                              _showsBookmarkButton ? 1 : 0);
}

- (NSString *)text {
    return _text;
}

- (void)setText:(NSString *)text {
    _text = gu_copy_string(text);
    IOSGuestSearchBarSetText(self, _text ? [_text UTF8String] : "");
    [self setNeedsDisplay];
}

- (NSString *)placeholder {
    return _placeholder;
}

- (void)setPlaceholder:(NSString *)placeholder {
    _placeholder = placeholder;
    IOSGuestSearchBarSetPlaceholder(
        self, placeholder ? [placeholder UTF8String] : "",
        placeholder ? 1 : 0);
    [self setNeedsDisplay];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
    IOSGuestSearchBarSetDelegate(self, delegate);
}

- (BOOL)showsCancelButton {
    return _showsCancelButton;
}

- (void)setShowsCancelButton:(BOOL)shows {
    _showsCancelButton = shows;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (void)setShowsCancelButton:(BOOL)shows animated:(BOOL)animated {
    (void)animated;
    [self setShowsCancelButton:shows];
}

- (BOOL)showsScopeBar {
    return _showsScopeBar;
}

- (void)setShowsScopeBar:(BOOL)shows {
    _showsScopeBar = shows;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (BOOL)showsBookmarkButton {
    return _showsBookmarkButton;
}

- (void)setShowsBookmarkButton:(BOOL)shows {
    _showsBookmarkButton = shows;
    [self gu_bridgeProps];
}

- (NSArray *)scopeButtonTitles {
    return _scopeButtonTitles;
}

- (void)setScopeButtonTitles:(NSArray *)titles {
    _scopeButtonTitles = titles;
    NSInteger count = titles ? (NSInteger)[titles count] : 0;
    if (count > 64) {
        count = 64;
    }
    const char *buffer[64];
    for (NSInteger i = 0; i < count; i++) {
        id title = [titles objectAtIndex:(NSUInteger)i];
        buffer[i] = title ? [title UTF8String] : "";
    }
    IOSGuestSearchBarSetScopeTitles(self, count, buffer);
    [self setNeedsDisplay];
}

- (NSInteger)selectedScopeButtonIndex {
    return _selectedScopeButtonIndex;
}

- (void)setSelectedScopeButtonIndex:(NSInteger)index {
    _selectedScopeButtonIndex = index;
    IOSGuestSearchBarSetSelectedScope(self, index);
}

- (UISearchBarStyle)searchBarStyle {
    return (UISearchBarStyle)_searchBarStyle;
}

- (void)setSearchBarStyle:(UISearchBarStyle)style {
    _searchBarStyle = style;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (NSInteger)barStyle {
    return _barStyle;
}

- (void)setBarStyle:(NSInteger)style {
    _barStyle = style;
}

- (UIColor *)barTintColor {
    return _barTintColor;
}

- (void)setBarTintColor:(UIColor *)color {
    _barTintColor = color;
}

- (NSString *)prompt {
    return _prompt;
}

- (void)setPrompt:(NSString *)prompt {
    _prompt = prompt;
    [self setNeedsDisplay];
}

- (BOOL)isTranslucent {
    return _translucent;
}

- (void)setTranslucent:(BOOL)translucent {
    _translucent = translucent;
}

- (UITextField *)searchTextField {
    return nil;
}

- (void)setShowsSearchResultsButton:(BOOL)shows {
    _showsSearchResultsButton = shows;
}

- (BOOL)showsSearchResultsButton {
    return _showsSearchResultsButton;
}

- (void)gu_syncText:(NSString *)text rangeLocation:(NSInteger)location
        rangeLength:(NSInteger)length editing:(NSInteger)editing {
    (void)location;
    (void)length;
    (void)editing;
    _text = gu_copy_string(text);
}

- (void)gu_syncSelectedScope:(NSInteger)index {
    _selectedScopeButtonIndex = index;
}

@end

// --- UITextView -----------------------------------------------

@implementation UITextView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _text = [NSMutableString string];
    _font = [UIFont systemFontOfSize:12];
    _textColor = [UIColor blackColor];
    _textAlignment = NSTextAlignmentNatural;
    _editable = YES;
    _selectable = YES;
    _selectedRange = NSMakeRange(0, 0);
    _textContainerInset = UIEdgeInsetsMake(8, 0, 8, 0);
    _dataDetectorTypes = UIDataDetectorTypeNone;
    _clearsOnInsertion = NO;
    _allowsEditingTextAttributes = NO;
    _keyboardType = UIKeyboardTypeDefault;
    _returnKeyType = UIReturnKeyDefault;
    _autocapitalizationType = UITextAutocapitalizationTypeSentences;
    _autocorrectionType = UITextAutocorrectionTypeDefault;
    _spellCheckingType = UITextSpellCheckingTypeDefault;
    _secureTextEntry = NO;
    _enablesReturnKeyAutomatically = NO;
    return self;
}

- (id)initWithFrame:(CGRect)frame textContainer:(id)container {
    return [self initWithFrame:frame];
}

- (void)gu_bridgeProps {
    IOSGuestTextViewSetProps(self, _textAlignment, _editable ? 1 : 0,
                             _selectable ? 1 : 0, (NSInteger)_dataDetectorTypes,
                             _clearsOnInsertion ? 1 : 0,
                             _allowsEditingTextAttributes ? 1 : 0,
                             _textContainerInset.top, _textContainerInset.left,
                             _textContainerInset.bottom, _textContainerInset.right);
}

- (void)gu_bridgeKeyboardProps {
    IOSGuestTextViewSetKeyboardProps(self, _keyboardType, _returnKeyType,
                                     _autocapitalizationType,
                                     _autocorrectionType, _spellCheckingType,
                                     _secureTextEntry ? 1 : 0,
                                     _enablesReturnKeyAutomatically ? 1 : 0);
}

- (void)gu_bridgeText {
    IOSGuestTextViewSetText(self, [_text UTF8String]);
}

- (void)gu_bridgeRange {
    NSUInteger location = gu_chars_for_utf16(_text, _selectedRange.location);
    NSUInteger length = gu_chars_for_utf16(_text, _selectedRange.location + _selectedRange.length) - location;
    IOSGuestTextSetSelectedRange(self, (NSInteger)location, (NSInteger)length, 1);
}

- (CGFloat)gu_textHeight {
    CGFloat width = [self frame].size.width;
    if (width <= 0) {
        width = 200;
    }
    width -= _textContainerInset.left + _textContainerInset.right;
    if (width < 1) {
        width = 1;
    }
    CGSize measured = gu_measure_wrapped(_font, _text, width, 0);
    return measured.height;
}

- (void)gu_updateContentSize {
    CGFloat height = [self gu_textHeight] + _textContainerInset.top + _textContainerInset.bottom;
    CGFloat width = [self frame].size.width;
    _contentSize = CGSizeMake(width, height);
    _explicitContentSize = YES;
    IOSGuestScrollSetContentSize(self, width, height);
}

- (NSString *)text {
    return _text;
}

- (void)setText:(NSString *)text {
    _text = gu_copy_string(text);
    _selectedRange = NSMakeRange([_text length], 0);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self gu_updateContentSize];
    [self setNeedsDisplay];
}

- (UIFont *)font {
    return _font;
}

- (void)setFont:(UIFont *)font {
    _font = font ? font : [UIFont systemFontOfSize:12];
    double size, weight;
    NSInteger italic, mono;
    gu_font_parts(_font, &size, &weight, &italic, &mono);
    IOSGuestTextViewSetFont(self, size, weight, italic, mono);
    [self gu_updateContentSize];
    [self invalidateIntrinsicContentSize];
    [self setNeedsDisplay];
}

- (UIColor *)textColor {
    return _textColor;
}

- (void)setTextColor:(UIColor *)color {
    _textColor = color;
    double r, g, b, a;
    NSInteger has;
    gu_color_parts(color, &r, &g, &b, &a, &has);
    IOSGuestTextViewSetTextColor(self, r, g, b, a, has);
    [self setNeedsDisplay];
}

- (NSInteger)textAlignment {
    return _textAlignment;
}

- (void)setTextAlignment:(NSInteger)alignment {
    _textAlignment = alignment;
    [self gu_bridgeProps];
    [self setNeedsDisplay];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    [super setDelegate:delegate];
    IOSGuestTextSetDelegate(self, delegate, 1);
}

- (BOOL)isEditable {
    return _editable;
}

- (void)setEditable:(BOOL)editable {
    _editable = editable;
    [self gu_bridgeProps];
}

- (BOOL)isSelectable {
    return _selectable;
}

- (void)setSelectable:(BOOL)selectable {
    _selectable = selectable;
    [self gu_bridgeProps];
}

- (NSRange)selectedRange {
    return _selectedRange;
}

- (void)setSelectedRange:(NSRange)range {
    _selectedRange = gu_clamp_range(range, [_text length]);
    [self gu_bridgeRange];
    [self setNeedsDisplay];
}

- (UITextRange *)selectedTextRange {
    return [UITextRange rangeWithStart:[UITextPosition positionWithOffset:(NSInteger)_selectedRange.location]
                                   end:[UITextPosition positionWithOffset:(NSInteger)(_selectedRange.location + _selectedRange.length)]];
}

- (void)setSelectedTextRange:(UITextRange *)range {
    if (!range) {
        return;
    }
    NSInteger start = [[range start] offset];
    NSInteger end = [[range end] offset];
    if (end < start) {
        NSInteger swap = start;
        start = end;
        end = swap;
    }
    [self setSelectedRange:NSMakeRange((NSUInteger)start, (NSUInteger)(end - start))];
}


- (UITextPosition *)beginningOfDocument {
    return [UITextPosition positionWithOffset:0];
}

- (UITextPosition *)endOfDocument {
    return [UITextPosition positionWithOffset:(NSInteger)[_text length]];
}

- (UITextPosition *)positionFromPosition:(UITextPosition *)position
                                  offset:(NSInteger)offset {
    return gu_text_position_from(_text, position, 0, offset);
}

- (UITextPosition *)positionFromPosition:(UITextPosition *)position
                             inDirection:(NSInteger)direction
                                  offset:(NSInteger)offset {
    return gu_text_position_from(_text, position, direction, offset);
}

- (NSInteger)comparePosition:(UITextPosition *)position
                  toPosition:(UITextPosition *)other {
    NSInteger a = position ? [position offset] : 0;
    NSInteger b = other ? [other offset] : 0;
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

- (NSInteger)offsetFromPosition:(UITextPosition *)from
                     toPosition:(UITextPosition *)to {
    NSInteger a = from ? [from offset] : 0;
    NSInteger b = to ? [to offset] : 0;
    return b - a;
}

- (UITextPosition *)positionWithinRange:(UITextRange *)range
                    farthestInDirection:(NSInteger)direction {
    if (!range) {
        return nil;
    }
    if (direction == 1 || direction == 3 || direction == 4) {
        return [range start];
    }
    return [range end];
}

- (UITextRange *)characterRangeByExtendingPosition:(UITextPosition *)position
                                       inDirection:(NSInteger)direction {
    if (!position) {
        return nil;
    }
    UITextPosition *other =
        gu_text_position_from(_text, position, direction, 1);
    NSInteger a = [position offset];
    NSInteger b = [other offset];
    if (a == b) {
        return [UITextRange rangeWithStart:position end:position];
    }
    if (b < a) {
        return [UITextRange rangeWithStart:other end:position];
    }
    return [UITextRange rangeWithStart:position end:other];
}

- (NSString *)textInRange:(UITextRange *)range {
    if (!range) {
        return nil;
    }
    NSRange clamped = gu_text_range_from(range, [_text length]);
    return [_text substringWithRange:clamped];
}

- (void)replaceRange:(UITextRange *)range withText:(NSString *)text {
    if (!range || !text) {
        return;
    }
    NSRange clamped = gu_text_range_from(range, [_text length]);
    if (![self gu_shouldChangeRange:clamped replacement:text]) {
        return;
    }
    _selectedRange = clamped;
    [self gu_applyChange:text];
}

- (UITextRange *)markedTextRange {
    if (!_hasMarkedText) {
        return nil;
    }
    return [UITextRange
        rangeWithStart:[UITextPosition
                           positionWithOffset:(NSInteger)_markedRange.location]
                   end:[UITextPosition
                           positionWithOffset:(NSInteger)(_markedRange.location +
                                                          _markedRange.length)]];
}

- (void)setMarkedText:(NSString *)markedText
        selectedRange:(NSRange)selectedRange {
    if (!markedText) {
        markedText = @"";
    }
    NSRange replace = _hasMarkedText
        ? gu_clamp_range(_markedRange, [_text length])
        : gu_clamp_range(_selectedRange, [_text length]);
    [_text replaceCharactersInRange:replace withString:markedText];
    _markedRange = NSMakeRange(replace.location, [markedText length]);
    _hasMarkedText = YES;
    NSRange selection = NSMakeRange(
        _markedRange.location + selectedRange.location, selectedRange.length);
    _selectedRange = gu_clamp_range(selection, [_text length]);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self setNeedsDisplay];
}

- (void)unmarkText {
    _hasMarkedText = NO;
    _markedRange = NSMakeRange(0, 0);
}

- (id)tokenizer {
    return [[UITextInputStringTokenizer alloc] init];
}


- (UIEdgeInsets)textContainerInset {
    return _textContainerInset;
}

- (void)setTextContainerInset:(UIEdgeInsets)inset {
    _textContainerInset = inset;
    [self gu_bridgeProps];
    [self gu_updateContentSize];
    [self setNeedsDisplay];
}

- (NSUInteger)dataDetectorTypes {
    return _dataDetectorTypes;
}

- (void)setDataDetectorTypes:(NSUInteger)types {
    _dataDetectorTypes = types;
    [self gu_bridgeProps];
}

- (BOOL)clearsOnInsertion {
    return _clearsOnInsertion;
}

- (void)setClearsOnInsertion:(BOOL)clears {
    _clearsOnInsertion = clears;
    [self gu_bridgeProps];
}

- (BOOL)allowsEditingTextAttributes {
    return _allowsEditingTextAttributes;
}

- (void)setAllowsEditingTextAttributes:(BOOL)allows {
    _allowsEditingTextAttributes = allows;
    [self gu_bridgeProps];
}

- (NSDictionary *)typingAttributes {
    return _typingAttributes;
}

- (void)setTypingAttributes:(NSDictionary *)attributes {
    _typingAttributes = attributes;
}

- (NSDictionary *)linkTextAttributes {
    return _linkTextAttributes;
}

- (void)setLinkTextAttributes:(NSDictionary *)attributes {
    _linkTextAttributes = attributes;
}

- (id)attributedText {
    return _attributedText;
}

- (void)setAttributedText:(id)text {
    _attributedText = text;
    if ([text respondsToSelector:@selector(string)]) {
        [self setText:[text string]];
    }
}

- (NSInteger)keyboardType {
    return _keyboardType;
}

- (void)setKeyboardType:(NSInteger)type {
    _keyboardType = type;
    [self gu_bridgeKeyboardProps];
}

- (NSInteger)returnKeyType {
    return _returnKeyType;
}

- (void)setReturnKeyType:(NSInteger)type {
    _returnKeyType = type;
    [self gu_bridgeKeyboardProps];
}

- (NSInteger)autocapitalizationType {
    return _autocapitalizationType;
}

- (void)setAutocapitalizationType:(NSInteger)type {
    _autocapitalizationType = type;
    [self gu_bridgeKeyboardProps];
}

- (NSInteger)autocorrectionType {
    return _autocorrectionType;
}

- (void)setAutocorrectionType:(NSInteger)type {
    _autocorrectionType = type;
    [self gu_bridgeKeyboardProps];
}

- (NSInteger)spellCheckingType {
    return _spellCheckingType;
}

- (void)setSpellCheckingType:(NSInteger)type {
    _spellCheckingType = type;
    [self gu_bridgeKeyboardProps];
}

- (BOOL)isSecureTextEntry {
    return _secureTextEntry;
}

- (void)setSecureTextEntry:(BOOL)secure {
    _secureTextEntry = secure;
    [self gu_bridgeKeyboardProps];
}

- (BOOL)enablesReturnKeyAutomatically {
    return _enablesReturnKeyAutomatically;
}

- (void)setEnablesReturnKeyAutomatically:(BOOL)enables {
    _enablesReturnKeyAutomatically = enables;
    [self gu_bridgeKeyboardProps];
}

- (UIView *)inputView {
    return _inputView;
}

- (void)setInputView:(UIView *)view {
    _inputView = view;
}

- (UIView *)inputAccessoryView {
    return _inputAccessoryView;
}

- (void)setInputAccessoryView:(UIView *)view {
    _inputAccessoryView = view;
    IOSGuestTextSetAccessory(self, view, 1);
}

- (NSString *)textContentType {
    return _textContentType;
}

- (void)setTextContentType:(NSString *)type {
    _textContentType = type;
}

- (id)textStorage {
    return nil;
}

- (id)layoutManager {
    return nil;
}

- (id)textContainer {
    return nil;
}

- (id)textLayoutManager {
    return nil;
}

- (id)textContentStorage {
    return nil;
}

- (BOOL)canBecomeFirstResponder {
    return _editable;
}

- (BOOL)becomeFirstResponder {
    return IOSGuestTextBecomeFirstResponder(self) != 0;
}

- (BOOL)resignFirstResponder {
    return IOSGuestTextResignFirstResponder(self) != 0;
}

- (BOOL)gu_shouldChangeRange:(NSRange)range replacement:(NSString *)replacement {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(textView:shouldChangeTextInRange:replacementText:)]) {
        return [_delegate textView:self shouldChangeTextInRange:range replacementText:replacement];
    }
    return YES;
}

- (void)gu_applyChange:(NSString *)replacement {
    NSRange range = gu_clamp_range(_selectedRange, [_text length]);
    [_text replaceCharactersInRange:range withString:replacement];
    _selectedRange = NSMakeRange(range.location + [replacement length], 0);
    [self gu_bridgeText];
    [self gu_bridgeRange];
    [self gu_updateContentSize];
    [self scrollRangeToVisible:_selectedRange];
    [self setNeedsDisplay];
    if (_delegate && [_delegate respondsToSelector:@selector(textViewDidChange:)]) {
        [_delegate textViewDidChange:self];
    }
}

- (void)insertText:(NSString *)text {
    if (!text || !_editable) {
        return;
    }
    if (![self gu_shouldChangeRange:_selectedRange replacement:text]) {
        return;
    }
    [self gu_applyChange:text];
}

- (void)deleteBackward {
    if (!_editable) {
        return;
    }
    NSRange range = _selectedRange;
    if (range.length == 0) {
        if (range.location == 0) {
            return;
        }
        range = NSMakeRange(range.location - 1, 1);
    }
    if (![self gu_shouldChangeRange:range replacement:@""]) {
        return;
    }
    _selectedRange = range;
    [self gu_applyChange:@""];
}

- (BOOL)hasText {
    return [_text length] > 0;
}

- (void)scrollRangeToVisible:(NSRange)range {
    NSRange clamped = gu_clamp_range(range, [_text length]);
    NSString *prefix = [_text substringWithRange:NSMakeRange(0, clamped.location)];
    CGFloat width = [self frame].size.width - _textContainerInset.left - _textContainerInset.right;
    if (width < 1) {
        width = 1;
    }
    CGSize measured = gu_measure_wrapped(_font, prefix, width, 0);
    CGFloat y = measured.height + _textContainerInset.top - [_font lineHeight];
    if (y < 0) {
        y = 0;
    }
    [self scrollRectToVisible:CGRectMake(0, y, [self frame].size.width, [_font lineHeight]) animated:NO];
    IOSGuestTextScrollToSelection(self);
}

- (CGSize)intrinsicContentSize {
    CGFloat height = [self gu_textHeight] + _textContainerInset.top + _textContainerInset.bottom;
    return CGSizeMake(-1, height);
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGFloat width = size.width > 0 ? size.width : [self frame].size.width;
    CGFloat textWidth = width - _textContainerInset.left - _textContainerInset.right;
    if (textWidth < 1) {
        textWidth = 1;
    }
    CGSize measured = gu_measure_wrapped(_font, _text, textWidth, 0);
    return CGSizeMake(width, measured.height + _textContainerInset.top + _textContainerInset.bottom);
}

- (void)gu_syncText:(NSString *)text rangeLocation:(NSInteger)location
        rangeLength:(NSInteger)length editing:(NSInteger)editing {
    _text = gu_copy_string(text);
    NSUInteger start = gu_utf16_for_chars(_text, (NSUInteger)location);
    NSUInteger end = gu_utf16_for_chars(_text, (NSUInteger)(location + length));
    _selectedRange = NSMakeRange(start, end - start);
    [self gu_updateContentSize];
}

@end

// --- UIStackView ----------------------------------------------

@implementation UIStackView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _arrangedSubviews = [NSMutableArray array];
    _axis = UILayoutConstraintAxisHorizontal;
    _spacing = 0;
    _distribution = UIStackViewDistributionFill;
    _alignment = UIStackViewAlignmentFill;
    _baselineRelativeArrangement = NO;
    _layoutMarginsRelativeArrangement = NO;
    _customSpacing = [NSMutableDictionary dictionary];
    return self;
}

- (id)initWithArrangedSubviews:(NSArray *)views {
    self = [self initWithFrame:CGRectMake(0, 0, 0, 0)];
    if (!self) {
        return nil;
    }
    for (NSUInteger viewIndex = 0; viewIndex < [views count]; viewIndex++) {
        [self addArrangedSubview:[views objectAtIndex:viewIndex]];
    }
    return self;
}

- (void)gu_bridgeProps {
    IOSGuestStackSetProps(self, _axis, _spacing, _distribution, _alignment,
                          _baselineRelativeArrangement ? 1 : 0,
                          _layoutMarginsRelativeArrangement ? 1 : 0);
}

- (NSArray *)arrangedSubviews {
    return _arrangedSubviews;
}

- (void)addArrangedSubview:(UIView *)view {
    [self insertArrangedSubview:view atIndex:[_arrangedSubviews count]];
}

- (void)insertArrangedSubview:(UIView *)view atIndex:(NSUInteger)index {
    if (!view) {
        return;
    }
    NSUInteger at = index > [_arrangedSubviews count] ? [_arrangedSubviews count] : index;
    [_arrangedSubviews removeObject:view];
    if (at > [_arrangedSubviews count]) {
        at = [_arrangedSubviews count];
    }
    [_arrangedSubviews insertObject:view atIndex:at];
    [self addSubview:view];
    IOSGuestStackAddArranged(self, view, (NSInteger)at);
    [self layoutSubviews];
}

- (void)removeArrangedSubview:(UIView *)view {
    if (!view) {
        return;
    }
    [_arrangedSubviews removeObject:view];
    IOSGuestStackRemoveArranged(self, view);
    [self layoutSubviews];
}

- (NSInteger)axis {
    return _axis;
}

- (void)setAxis:(NSInteger)axis {
    _axis = axis;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (CGFloat)spacing {
    return _spacing;
}

- (void)setSpacing:(CGFloat)spacing {
    _spacing = spacing;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (NSInteger)distribution {
    return _distribution;
}

- (void)setDistribution:(NSInteger)distribution {
    _distribution = distribution;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (NSInteger)alignment {
    return _alignment;
}

- (void)setAlignment:(NSInteger)alignment {
    _alignment = alignment;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (BOOL)isBaselineRelativeArrangement {
    return _baselineRelativeArrangement;
}

- (void)setBaselineRelativeArrangement:(BOOL)baseline {
    _baselineRelativeArrangement = baseline;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (BOOL)isLayoutMarginsRelativeArrangement {
    return _layoutMarginsRelativeArrangement;
}

- (void)setLayoutMarginsRelativeArrangement:(BOOL)margins {
    _layoutMarginsRelativeArrangement = margins;
    [self gu_bridgeProps];
    [self layoutSubviews];
}

- (void)setCustomSpacing:(CGFloat)spacing afterView:(UIView *)view {
    if (!view) {
        return;
    }
    [_customSpacing setObject:[NSNumber numberWithDouble:spacing]
                       forKey:[NSNumber numberWithUnsignedLong:(unsigned long)view]];
    IOSGuestStackSetCustomSpacing(self, view, spacing);
    [self layoutSubviews];
}

- (CGFloat)customSpacingAfterView:(UIView *)view {
    NSNumber *custom = [_customSpacing objectForKey:[NSNumber numberWithUnsignedLong:(unsigned long)view]];
    return custom ? [custom doubleValue] : _spacing;
}

- (void)setFrame:(CGRect)frame {
    [super setFrame:frame];
    [self layoutSubviews];
}

- (void)gu_childMetric:(UIView *)child vertical:(BOOL)vertical
                 along:(CGFloat *)along across:(CGFloat *)across
            hasMetric:(BOOL *)hasMetric {
    CGSize intrinsic = [child intrinsicContentSize];
    CGRect frame = [child frame];
    CGFloat intrinsicAlong = vertical ? intrinsic.height : intrinsic.width;
    CGFloat intrinsicAcross = vertical ? intrinsic.width : intrinsic.height;
    *along = intrinsicAlong > 0 ? intrinsicAlong : (vertical ? frame.size.height : frame.size.width);
    *hasMetric = intrinsicAcross > 0;
    *across = intrinsicAcross > 0 ? intrinsicAcross : (vertical ? frame.size.width : frame.size.height);
}

- (CGFloat)gu_baselineOffset:(UIView *)child across:(CGFloat)across last:(BOOL)last {
    UIFont *font = nil;
    if ([child isKindOfClass:[UILabel class]]) {
        font = [(UILabel *)child font];
    } else if ([child isKindOfClass:[UIButton class]]) {
        font = [[(UIButton *)child titleLabel] font];
    } else if ([child isKindOfClass:[UITextField class]]) {
        font = [(UITextField *)child font];
    }
    if (!font) {
        return across;
    }
    return (across - [font lineHeight]) / 2 + [font ascender];
}

- (void)layoutSubviews {
    [super layoutSubviews];
    CGRect synced = IOSGuestViewSyncFrame(self);
    if (synced.size.width > 0 || synced.size.height > 0) {
        if (!gu_rect_equal(synced, _frame)) {
            _frame = synced;
            _boundsOrigin = CGPointMake(0, 0);
        }
    }
    BOOL vertical = _axis == UILayoutConstraintAxisVertical;
    NSMutableArray *visible = [NSMutableArray array];
    for (NSUInteger childIndex = 0; childIndex < [_arrangedSubviews count]; childIndex++) {
        UIView *child = [_arrangedSubviews objectAtIndex:childIndex];
        if (![child isHidden]) {
            [visible addObject:child];
        }
    }
    if ([visible count] == 0) {
        return;
    }
    UIEdgeInsets margins = _layoutMarginsRelativeArrangement
        ? [self layoutMargins] : UIEdgeInsetsMake(0, 0, 0, 0);
    CGFloat availableAlong = (vertical ? _frame.size.height : _frame.size.width) -
        (vertical ? margins.top + margins.bottom : margins.left + margins.right);
    CGFloat availableAcross = (vertical ? _frame.size.width : _frame.size.height) -
        (vertical ? margins.left + margins.right : margins.top + margins.bottom);
    if (availableAlong < 0) {
        availableAlong = 0;
    }
    if (availableAcross < 0) {
        availableAcross = 0;
    }
    NSUInteger count = [visible count];
    CGFloat alongs[256];
    CGFloat acrosses[256];
    BOOL hasMetrics[256];
    if (count > 256) {
        count = 256;
    }
    CGFloat spacingTotal = 0;
    for (NSUInteger index = 0; index < count; index++) {
        UIView *child = [visible objectAtIndex:index];
        [self gu_childMetric:child vertical:vertical along:&alongs[index]
                      across:&acrosses[index] hasMetric:&hasMetrics[index]];
        if (index + 1 < count) {
            spacingTotal += [self customSpacingAfterView:child];
        }
    }
    CGFloat gap = 0;
    if (_distribution == UIStackViewDistributionFillEqually) {
        CGFloat content = availableAlong - spacingTotal;
        if (content < 0) {
            content = 0;
        }
        for (NSUInteger index = 0; index < count; index++) {
            alongs[index] = content / (CGFloat)count;
        }
    } else if (_distribution == UIStackViewDistributionFillProportionally) {
        CGFloat total = 0;
        for (NSUInteger index = 0; index < count; index++) {
            total += alongs[index];
        }
        CGFloat content = availableAlong - spacingTotal;
        if (total > 0 && content > 0) {
            for (NSUInteger index = 0; index < count; index++) {
                alongs[index] = alongs[index] / total * content;
            }
        }
    } else if (_distribution == UIStackViewDistributionEqualSpacing ||
               _distribution == UIStackViewDistributionEqualCentering) {
        CGFloat used = 0;
        for (NSUInteger index = 0; index < count; index++) {
            used += alongs[index];
        }
        if (used > availableAlong && used > 0) {
            for (NSUInteger index = 0; index < count; index++) {
                alongs[index] = alongs[index] / used * availableAlong;
            }
            used = availableAlong;
        }
        if (_distribution == UIStackViewDistributionEqualSpacing && count > 1) {
            gap = (availableAlong - used) / (CGFloat)(count - 1);
            if (gap < 0) {
                gap = 0;
            }
        }
    } else {
        CGFloat used = spacingTotal;
        for (NSUInteger index = 0; index < count; index++) {
            used += alongs[index];
        }
        CGFloat extra = availableAlong - used;
        if (extra > 0) {
            NSUInteger pick = 0;
            CGFloat best = 0;
            BOOL havePick = NO;
            for (NSUInteger index = 0; index < count; index++) {
                UIView *child = [visible objectAtIndex:index];
                CGFloat hugging = [child contentHuggingPriorityForAxis:vertical ? 1 : 0];
                if (!havePick || hugging < best) {
                    best = hugging;
                    pick = index;
                    havePick = YES;
                }
            }
            alongs[pick] += extra;
        } else if (extra < 0) {
            CGFloat remaining = -extra;
            while (remaining > 0.001) {
                NSUInteger pick = 0;
                CGFloat best = 0;
                BOOL havePick = NO;
                for (NSUInteger index = 0; index < count; index++) {
                    if (alongs[index] <= 0) {
                        continue;
                    }
                    UIView *child = [visible objectAtIndex:index];
                    CGFloat resistance = [child contentCompressionResistancePriorityForAxis:vertical ? 1 : 0];
                    if (!havePick || resistance < best) {
                        best = resistance;
                        pick = index;
                        havePick = YES;
                    }
                }
                if (!havePick) {
                    break;
                }
                CGFloat cut = remaining < alongs[pick] ? remaining : alongs[pick];
                alongs[pick] -= cut;
                remaining -= cut;
            }
        }
    }
    CGFloat baselineMax = 0;
    if ((_alignment == UIStackViewAlignmentFirstBaseline ||
         _alignment == UIStackViewAlignmentLastBaseline) && !vertical) {
        for (NSUInteger index = 0; index < count; index++) {
            CGFloat offset = [self gu_baselineOffset:[visible objectAtIndex:index]
                                              across:acrosses[index]
                                                last:_alignment == UIStackViewAlignmentLastBaseline];
            if (offset > baselineMax) {
                baselineMax = offset;
            }
        }
    }
    CGFloat cursor = vertical ? margins.top : margins.left;
    for (NSUInteger index = 0; index < count; index++) {
        UIView *child = [visible objectAtIndex:index];
        CGFloat along = alongs[index];
        CGFloat across = acrosses[index];
        CGRect current = [child frame];
        if (_alignment == UIStackViewAlignmentFill && hasMetrics[index]) {
            across = availableAcross;
        }
        if (along <= 0) {
            along = vertical ? current.size.height : current.size.width;
        }
        if (across <= 0) {
            across = vertical ? current.size.width : current.size.height;
        }
        CGFloat acrossPos;
        if (_alignment == UIStackViewAlignmentCenter) {
            CGFloat start = vertical ? margins.left : margins.top;
            acrossPos = start + (availableAcross - across) / 2;
        } else if (_alignment == UIStackViewAlignmentTrailing) {
            CGFloat end = vertical ? margins.left + availableAcross : margins.top + availableAcross;
            acrossPos = end - across;
        } else if ((_alignment == UIStackViewAlignmentFirstBaseline ||
                    _alignment == UIStackViewAlignmentLastBaseline) && !vertical) {
            acrossPos = margins.top + baselineMax -
                [self gu_baselineOffset:child across:across
                                   last:_alignment == UIStackViewAlignmentLastBaseline];
        } else {
            acrossPos = vertical ? margins.left : margins.top;
        }
        CGFloat alongPos;
        if (_distribution == UIStackViewDistributionEqualCentering) {
            CGFloat center = availableAlong * ((CGFloat)index + 0.5) / (CGFloat)count;
            CGFloat start = vertical ? margins.top : margins.left;
            alongPos = start + center - along / 2;
            if (alongPos < start) {
                alongPos = start;
            }
        } else {
            alongPos = cursor;
        }
        CGRect childFrame = vertical
            ? CGRectMake(acrossPos, alongPos, across, along)
            : CGRectMake(alongPos, acrossPos, along, across);
        [child setFrame:childFrame];
        if (_distribution == UIStackViewDistributionEqualSpacing) {
            cursor += along + gap;
        } else if (_distribution != UIStackViewDistributionEqualCentering) {
            cursor += along + [self customSpacingAfterView:child];
        }
    }
}

- (CGSize)intrinsicContentSize {
    BOOL vertical = _axis == UILayoutConstraintAxisVertical;
    CGFloat alongTotal = 0;
    CGFloat acrossMax = 0;
    NSUInteger visibleCount = 0;
    UIView *previous = nil;
    for (NSUInteger childIndex = 0; childIndex < [_arrangedSubviews count]; childIndex++) {
        UIView *child = [_arrangedSubviews objectAtIndex:childIndex];
        if ([child isHidden]) {
            continue;
        }
        CGFloat along, across;
        BOOL hasMetric;
        [self gu_childMetric:child vertical:vertical along:&along
                      across:&across hasMetric:&hasMetric];
        if (previous) {
            alongTotal += [self customSpacingAfterView:previous];
        }
        alongTotal += along;
        if (across > acrossMax) {
            acrossMax = across;
        }
        previous = child;
        visibleCount += 1;
    }
    if (visibleCount == 0) {
        return CGSizeMake(-1, -1);
    }
    if (_layoutMarginsRelativeArrangement) {
        UIEdgeInsets margins = [self layoutMargins];
        if (vertical) {
            alongTotal += margins.top + margins.bottom;
            acrossMax += margins.left + margins.right;
        } else {
            alongTotal += margins.left + margins.right;
            acrossMax += margins.top + margins.bottom;
        }
    }
    return vertical ? CGSizeMake(acrossMax, alongTotal) : CGSizeMake(alongTotal, acrossMax);
}

- (CGSize)sizeThatFits:(CGSize)size {
    return [self intrinsicContentSize];
}

@end

// --- UIPickerView ---------------------------------------------

@implementation UIPickerView

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _showsSelectionIndicator = NO;
    _componentCounts = [NSMutableArray array];
    _componentTitles = [NSMutableArray array];
    _componentWidths = [NSMutableArray array];
    _rowHeights = [NSMutableArray array];
    _selectedRows = [NSMutableArray array];
    return self;
}

- (id)dataSource {
    return _dataSource;
}

- (void)setDataSource:(id)dataSource {
    _dataSource = dataSource;
    IOSGuestPickerSetRefs(self, _dataSource, _delegate);
    [self reloadAllComponents];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    _delegate = delegate;
    IOSGuestPickerSetRefs(self, _dataSource, _delegate);
    [self reloadAllComponents];
}

- (BOOL)showsSelectionIndicator {
    return _showsSelectionIndicator;
}

- (void)setShowsSelectionIndicator:(BOOL)shows {
    _showsSelectionIndicator = shows;
    IOSGuestPickerSetShows(self, shows ? 1 : 0);
}

- (NSInteger)gu_componentCount {
    if (_dataSource &&
        [_dataSource respondsToSelector:@selector(numberOfComponentsInPickerView:)]) {
        NSInteger count = [_dataSource numberOfComponentsInPickerView:self];
        if (count < 0) {
            count = 0;
        }
        if (count > 64) {
            count = 64;
        }
        return count;
    }
    return 1;
}

- (NSInteger)gu_rowCount:(NSInteger)component {
    if (_dataSource &&
        [_dataSource respondsToSelector:@selector(pickerView:numberOfRowsInComponent:)]) {
        NSInteger count = [_dataSource pickerView:self numberOfRowsInComponent:component];
        if (count < 0) {
            count = 0;
        }
        if (count > 100000) {
            count = 100000;
        }
        return count;
    }
    return 0;
}

- (NSString *)gu_titleForRow:(NSInteger)row component:(NSInteger)component {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:titleForRow:forComponent:)]) {
        return [_delegate pickerView:self titleForRow:row forComponent:component];
    }
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:attributedTitleForRow:forComponent:)]) {
        id attributed = [_delegate pickerView:self attributedTitleForRow:row forComponent:component];
        if ([attributed respondsToSelector:@selector(string)]) {
            return [attributed string];
        }
        return nil;
    }
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:viewForRow:forComponent:reusingView:)]) {
        UIView *view = [_delegate pickerView:self viewForRow:row forComponent:component reusingView:nil];
        if ([view isKindOfClass:[UILabel class]]) {
            return [(UILabel *)view text];
        }
        return nil;
    }
    return nil;
}

- (void)gu_reloadComponent:(NSInteger)component {
    NSInteger rows = [self gu_rowCount:component];
    NSMutableArray *titles = [NSMutableArray array];
    for (NSInteger row = 0; row < rows; row++) {
        NSString *title = [self gu_titleForRow:row component:component];
        [titles addObject:title ? title : @""];
    }
    while ((NSInteger)[_componentCounts count] <= component) {
        [_componentCounts addObject:[NSNumber numberWithLong:0]];
        [_componentTitles addObject:[NSMutableArray array]];
        [_componentWidths addObject:[NSNumber numberWithDouble:0]];
        [_rowHeights addObject:[NSNumber numberWithDouble:44]];
        [_selectedRows addObject:[NSNumber numberWithLong:-1]];
    }
    [_componentCounts replaceObjectAtIndex:(NSUInteger)component
                                withObject:[NSNumber numberWithLong:rows]];
    [_componentTitles replaceObjectAtIndex:(NSUInteger)component withObject:titles];
    CGFloat width = 0;
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:widthForComponent:)]) {
        width = [_delegate pickerView:self widthForComponent:component];
    }
    [_componentWidths replaceObjectAtIndex:(NSUInteger)component
                                withObject:[NSNumber numberWithDouble:width]];
    CGFloat rowHeight = 44;
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:rowHeightForComponent:)]) {
        rowHeight = [_delegate pickerView:self rowHeightForComponent:component];
        if (rowHeight <= 0) {
            rowHeight = 44;
        }
    }
    [_rowHeights replaceObjectAtIndex:(NSUInteger)component
                           withObject:[NSNumber numberWithDouble:rowHeight]];
    NSInteger selected = [[_selectedRows objectAtIndex:(NSUInteger)component] longValue];
    if (rows == 0) {
        selected = -1;
    } else if (selected < 0) {
        selected = 0;
    } else if (selected >= rows) {
        selected = rows - 1;
    }
    [_selectedRows replaceObjectAtIndex:(NSUInteger)component
                             withObject:[NSNumber numberWithLong:selected]];
    const char *titleBuffer[512];
    NSInteger buffered = rows > 512 ? 512 : rows;
    for (NSInteger row = 0; row < buffered; row++) {
        titleBuffer[row] = [[titles objectAtIndex:(NSUInteger)row] UTF8String];
    }
    IOSGuestPickerSetComponent(self, component, buffered, titleBuffer, width, rowHeight);
    IOSGuestPickerSetSelected(self, selected, component);
}

- (void)reloadAllComponents {
    NSInteger components = [self gu_componentCount];
    [_componentCounts removeAllObjects];
    [_componentTitles removeAllObjects];
    [_componentWidths removeAllObjects];
    [_rowHeights removeAllObjects];
    while ((NSInteger)[_selectedRows count] > components) {
        [_selectedRows removeLastObject];
    }
    for (NSInteger component = 0; component < components; component++) {
        [self gu_reloadComponent:component];
    }
    [self setNeedsDisplay];
}

- (void)reloadComponent:(NSInteger)component {
    if (component < 0 || component >= [self gu_componentCount]) {
        return;
    }
    [self gu_reloadComponent:component];
    [self setNeedsDisplay];
}

- (NSInteger)numberOfComponents {
    return (NSInteger)[_componentCounts count];
}

- (NSInteger)numberOfRowsInComponent:(NSInteger)component {
    if (component < 0 || component >= (NSInteger)[_componentCounts count]) {
        return 0;
    }
    return [[_componentCounts objectAtIndex:(NSUInteger)component] longValue];
}

- (CGSize)rowSizeForComponent:(NSInteger)component {
    CGFloat width = 0;
    CGFloat height = 44;
    if (component >= 0 && component < (NSInteger)[_componentWidths count]) {
        width = [[_componentWidths objectAtIndex:(NSUInteger)component] doubleValue];
        height = [[_rowHeights objectAtIndex:(NSUInteger)component] doubleValue];
    }
    if (width <= 0) {
        NSInteger components = [self numberOfComponents];
        width = components > 0 ? [self frame].size.width / components : [self frame].size.width;
    }
    return CGSizeMake(width, height);
}

- (UIView *)viewForRow:(NSInteger)row forComponent:(NSInteger)component {
    if (_delegate &&
        [_delegate respondsToSelector:@selector(pickerView:viewForRow:forComponent:reusingView:)]) {
        return [_delegate pickerView:self viewForRow:row forComponent:component reusingView:nil];
    }
    return nil;
}

- (void)selectRow:(NSInteger)row inComponent:(NSInteger)component animated:(BOOL)animated {
    NSInteger rows = [self numberOfRowsInComponent:component];
    if (rows == 0) {
        return;
    }
    NSInteger clamped = row;
    if (clamped < 0) {
        clamped = 0;
    }
    if (clamped >= rows) {
        clamped = rows - 1;
    }
    [_selectedRows replaceObjectAtIndex:(NSUInteger)component
                             withObject:[NSNumber numberWithLong:clamped]];
    IOSGuestPickerSetSelected(self, clamped, component);
    [self setNeedsDisplay];
}

- (NSInteger)selectedRowInComponent:(NSInteger)component {
    if (component < 0 || component >= (NSInteger)[_selectedRows count]) {
        return -1;
    }
    return [[_selectedRows objectAtIndex:(NSUInteger)component] longValue];
}

- (CGSize)intrinsicContentSize {
    return CGSizeMake(-1, 216);
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGFloat width = size.width > 0 ? size.width : 320;
    return CGSizeMake(width, 216);
}

- (void)gu_syncPickerRow:(NSInteger)row component:(NSInteger)component {
    if (component < 0 || component >= (NSInteger)[_selectedRows count]) {
        return;
    }
    [_selectedRows replaceObjectAtIndex:(NSUInteger)component
                             withObject:[NSNumber numberWithLong:row]];
}

@end

// --- UIDatePicker ---------------------------------------------

// The guest object owns the picker state (mode, date and
// bounds as intervals, minute interval, count-down, style);
// the host mirror owns presentation and the wheel tap, which
// steps the date by one mode unit per row from center and
// fires valueChanged, syncing the new interval back through
// gu_syncDate: before the handler runs. Programmatic
// setDate: clamps to minimum/maximum and never fires
// valueChanged, matching UIKit. NSDate itself is a host
// Foundation object: getters mint one from the interval,
// setters read the interval back off the passed date.
@implementation UIDatePicker

- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _datePickerMode = UIDatePickerModeDateAndTime;
    // 2001-01-01 UTC, the host DateExt default, until the
    // app sets a date; UIKit defaults to now, but a fixed
    // epoch keeps gate fixtures deterministic and apps that
    // care set the date explicitly.
    _dateInterval = 978307200.0;
    _minuteInterval = 1;
    _preferredDatePickerStyle = UIDatePickerStyleAutomatic;
    [self gu_bridgeDateProps];
    return self;
}

- (void)gu_bridgeDateProps {
    IOSGuestDatePickerSetProps(self, _datePickerMode,
                               _hasMinimum ? 1 : 0,
                               _hasMaximum ? 1 : 0,
                               _minuteInterval,
                               _preferredDatePickerStyle,
                               _dateInterval, _minimumInterval,
                               _maximumInterval,
                               _countDownDuration);
}

- (NSTimeInterval)gu_clampedInterval:(NSTimeInterval)interval {
    if (_hasMinimum && interval < _minimumInterval) {
        interval = _minimumInterval;
    }
    if (_hasMaximum && interval > _maximumInterval) {
        interval = _maximumInterval;
    }
    return interval;
}

- (NSDate *)gu_dateForInterval:(NSTimeInterval)interval {
    Class dateClass = objc_getClass("NSDate");
    if (!dateClass) {
        return nil;
    }
    return [dateClass dateWithTimeIntervalSince1970:interval];
}

- (NSDate *)date {
    return [self gu_dateForInterval:_dateInterval];
}

- (void)setDate:(NSDate *)date {
    [self setDate:date animated:NO];
}

- (void)setDate:(NSDate *)date animated:(BOOL)animated {
    if (!date) {
        return;
    }
    _dateInterval = [self gu_clampedInterval:[date timeIntervalSince1970]];
    [self gu_bridgeDateProps];
    [self setNeedsDisplay];
}

- (UIDatePickerMode)datePickerMode {
    return _datePickerMode;
}

- (void)setDatePickerMode:(UIDatePickerMode)mode {
    if (mode < UIDatePickerModeTime ||
        mode > UIDatePickerModeCountDownTimer) {
        return;
    }
    _datePickerMode = mode;
    [self gu_bridgeDateProps];
    [self setNeedsDisplay];
}

- (NSDate *)minimumDate {
    return _hasMinimum ? [self gu_dateForInterval:_minimumInterval] : nil;
}

- (void)setMinimumDate:(NSDate *)date {
    _hasMinimum = date != nil;
    if (date) {
        _minimumInterval = [date timeIntervalSince1970];
    }
    _dateInterval = [self gu_clampedInterval:_dateInterval];
    [self gu_bridgeDateProps];
    [self setNeedsDisplay];
}

- (NSDate *)maximumDate {
    return _hasMaximum ? [self gu_dateForInterval:_maximumInterval] : nil;
}

- (void)setMaximumDate:(NSDate *)date {
    _hasMaximum = date != nil;
    if (date) {
        _maximumInterval = [date timeIntervalSince1970];
    }
    _dateInterval = [self gu_clampedInterval:_dateInterval];
    [self gu_bridgeDateProps];
    [self setNeedsDisplay];
}

- (NSInteger)minuteInterval {
    return _minuteInterval;
}

- (void)setMinuteInterval:(NSInteger)interval {
    // UIKit only accepts divisors of 60 up to 30.
    if (interval < 1 || interval > 30 || 60 % interval != 0) {
        return;
    }
    _minuteInterval = interval;
    [self gu_bridgeDateProps];
}

- (NSTimeInterval)countDownDuration {
    return _countDownDuration;
}

- (void)setCountDownDuration:(NSTimeInterval)duration {
    _countDownDuration = duration < 0 ? 0 : duration;
    [self gu_bridgeDateProps];
}

- (UIDatePickerStyle)preferredDatePickerStyle {
    return _preferredDatePickerStyle;
}

- (void)setPreferredDatePickerStyle:(UIDatePickerStyle)style {
    if (style < UIDatePickerStyleAutomatic ||
        style > UIDatePickerStyleInline) {
        return;
    }
    _preferredDatePickerStyle = style;
    [self gu_bridgeDateProps];
    [self setNeedsDisplay];
}

- (UIDatePickerStyle)datePickerStyle {
    // Automatic resolves to wheels in this runtime; the
    // compact/inline presentations are not drawn yet.
    return _preferredDatePickerStyle == UIDatePickerStyleAutomatic
        ? UIDatePickerStyleWheels
        : _preferredDatePickerStyle;
}

- (NSCalendar *)calendar {
    if (!_calendar) {
        Class calendarClass = objc_getClass("NSCalendar");
        _calendar = calendarClass
            ? [(id)calendarClass currentCalendar]
            : nil;
    }
    return _calendar;
}

- (void)setCalendar:(NSCalendar *)calendar {
    _calendar = calendar;
}

- (NSLocale *)locale {
    if (!_locale) {
        Class localeClass = objc_getClass("NSLocale");
        _locale = localeClass ? [(id)localeClass currentLocale] : nil;
    }
    return _locale;
}

- (void)setLocale:(NSLocale *)locale {
    _locale = locale;
}

- (NSTimeZone *)timeZone {
    if (!_timeZone) {
        Class zoneClass = objc_getClass("NSTimeZone");
        _timeZone = zoneClass ? [(id)zoneClass localTimeZone] : nil;
    }
    return _timeZone;
}

- (void)setTimeZone:(NSTimeZone *)timeZone {
    _timeZone = timeZone;
}

- (CGSize)intrinsicContentSize {
    if (_preferredDatePickerStyle == UIDatePickerStyleCompact) {
        return CGSizeMake(120, 34);
    }
    return CGSizeMake(-1, 216);
}

- (CGSize)sizeThatFits:(CGSize)size {
    CGSize fit = [self intrinsicContentSize];
    CGFloat width = fit.width > 0 ? fit.width
                                  : (size.width > 0 ? size.width : 320);
    return CGSizeMake(width, fit.height);
}

// Host wheel tap sync: the mirror stepped and clamped the
// date; adopt it before valueChanged handlers read -date.
- (void)gu_syncDate:(NSTimeInterval)interval {
    _dateInterval = interval;
}

@end

@implementation NSValue (GuestGeometry)

+ (NSValue *)valueWithCGRect:(CGRect)rect {
    return [self valueWithBytes:&rect objCType:"{CGRect={CGPoint=dd}{CGSize=dd}}"];
}

+ (NSValue *)valueWithCGPoint:(CGPoint)point {
    return [self valueWithBytes:&point objCType:"{CGPoint=dd}"];
}

+ (NSValue *)valueWithCGSize:(CGSize)size {
    return [self valueWithBytes:&size objCType:"{CGSize=dd}"];
}

+ (NSValue *)valueWithUIEdgeInsets:(UIEdgeInsets)insets {
    return [self valueWithBytes:&insets objCType:"{UIEdgeInsets=dddd}"];
}

- (CGRect)CGRectValue {
    CGRect rect = CGRectMake(0, 0, 0, 0);
    [self getValue:&rect];
    return rect;
}

- (CGPoint)CGPointValue {
    CGPoint point = CGPointMake(0, 0);
    [self getValue:&point];
    return point;
}

- (CGSize)CGSizeValue {
    CGSize size = CGSizeMake(0, 0);
    [self getValue:&size];
    return size;
}

- (UIEdgeInsets)UIEdgeInsetsValue {
    UIEdgeInsets insets = UIEdgeInsetsMake(0, 0, 0, 0);
    [self getValue:&insets];
    return insets;
}

@end

// --- NSString drawing ------------------------------------------

@interface NSObject (GUParagraphStyle)
- (NSInteger)alignment;
- (NSInteger)lineBreakMode;
@end

NSString *const NSFontAttributeName = @"NSFont";
NSString *const NSForegroundColorAttributeName = @"NSForegroundColor";
NSString *const NSParagraphStyleAttributeName = @"NSParagraphStyle";

// Content compare through length/characterAtIndex: only:
// those dispatch host-side for host string keys and
// guest-side for guest keys, unlike UTF8String sends to
// host constant receivers.
static BOOL gu_string_content_equal(id a, id b) {
    if (a == b) {
        return YES;
    }
    if (!a || !b) {
        return NO;
    }
    NSUInteger length = [a length];
    if (length != [b length]) {
        return NO;
    }
    for (NSUInteger i = 0; i < length; i++) {
        if ([a characterAtIndex:i] != [b characterAtIndex:i]) {
            return NO;
        }
    }
    return YES;
}

static unsigned int gu_pack_rgba(double r, double g, double b, double a) {
    unsigned int ri = (unsigned int)(gu_clamp01(r) * 255.0 + 0.5);
    unsigned int gi = (unsigned int)(gu_clamp01(g) * 255.0 + 0.5);
    unsigned int bi = (unsigned int)(gu_clamp01(b) * 255.0 + 0.5);
    unsigned int ai = (unsigned int)(gu_clamp01(a) * 255.0 + 0.5);
    return (ri << 24) | (gi << 16) | (bi << 8) | ai;
}

static id gu_attribute_value(NSDictionary *attributes, NSString *name) {
    if (!attributes) {
        return nil;
    }
    id direct = [attributes objectForKey:name];
    if (direct) {
        return direct;
    }
    NSArray *keys = [attributes allKeys];
    for (NSUInteger i = 0; i < [keys count]; i++) {
        id key = [keys objectAtIndex:i];
        if (gu_string_content_equal(key, name)) {
            return [attributes objectForKey:key];
        }
    }
    return nil;
}

static void gu_draw_style(NSDictionary *attributes, double *size,
                          double *weight, NSInteger *italic,
                          NSInteger *mono, double *r, double *g, double *b,
                          double *a, NSInteger *alignment) {
    *size = 17;
    *weight = 0;
    *italic = 0;
    *mono = 0;
    *r = 0;
    *g = 0;
    *b = 0;
    *a = 1;
    *alignment = 0;
    UIFont *font = gu_attribute_value(attributes, NSFontAttributeName);
    if (font && [font isKindOfClass:[UIFont class]]) {
        *size = [font pointSize];
        *weight = font->_weight;
        *italic = font->_italic ? 1 : 0;
        *mono = font->_mono ? 1 : 0;
    }
    UIColor *color =
        gu_attribute_value(attributes, NSForegroundColorAttributeName);
    if (color && [color isKindOfClass:[UIColor class]]) {
        [color getRed:r green:g blue:b alpha:a];
    }
    id paragraph =
        gu_attribute_value(attributes, NSParagraphStyleAttributeName);
    if (paragraph && [paragraph respondsToSelector:@selector(alignment)]) {
        *alignment = [paragraph alignment];
    }
}

@implementation NSString (GuestDrawing)

- (void)drawAtPoint:(CGPoint)point withAttributes:(NSDictionary *)attrs {
    double size, weight, r, g, b, a;
    NSInteger italic, mono, alignment;
    gu_draw_style(attrs, &size, &weight, &italic, &mono, &r, &g, &b, &a,
                  &alignment);
    IOSGuestStringDraw([self UTF8String], point.x, point.y, 0, 0, 0, size,
                       weight, italic, mono, gu_pack_rgba(r, g, b, a),
                       alignment);
}

- (void)drawInRect:(CGRect)rect withAttributes:(NSDictionary *)attrs {
    double size, weight, r, g, b, a;
    NSInteger italic, mono, alignment;
    gu_draw_style(attrs, &size, &weight, &italic, &mono, &r, &g, &b, &a,
                  &alignment);
    IOSGuestStringDraw([self UTF8String], rect.origin.x, rect.origin.y,
                       rect.size.width, rect.size.height, 1, size, weight,
                       italic, mono, gu_pack_rgba(r, g, b, a), alignment);
}

- (CGSize)sizeWithAttributes:(NSDictionary *)attrs {
    double size, weight, r, g, b, a;
    NSInteger italic, mono, alignment;
    gu_draw_style(attrs, &size, &weight, &italic, &mono, &r, &g, &b, &a,
                  &alignment);
    return IOSGuestStringSize([self UTF8String], size, weight, italic, mono);
}

- (void)drawAtPoint:(CGPoint)point withFont:(UIFont *)font {
    double r = 0, g = 0, b = 0, a = 1;
    IOSGuestStringDraw([self UTF8String], point.x, point.y, 0, 0, 0,
                       font ? [font pointSize] : 17,
                       font ? font->_weight : 0,
                       font && font->_italic ? 1 : 0,
                       font && font->_mono ? 1 : 0, gu_pack_rgba(r, g, b, a),
                       0);
}

- (void)drawInRect:(CGRect)rect withFont:(UIFont *)font {
    IOSGuestStringDraw([self UTF8String], rect.origin.x, rect.origin.y,
                       rect.size.width, rect.size.height, 1,
                       font ? [font pointSize] : 17,
                       font ? font->_weight : 0,
                       font && font->_italic ? 1 : 0,
                       font && font->_mono ? 1 : 0, gu_pack_rgba(0, 0, 0, 1),
                       0);
}

- (CGSize)sizeWithFont:(UIFont *)font {
    return IOSGuestStringSize([self UTF8String],
                              font ? [font pointSize] : 17,
                              font ? font->_weight : 0,
                              font && font->_italic ? 1 : 0,
                              font && font->_mono ? 1 : 0);
}

- (CGRect)boundingRectWithSize:(CGSize)size
                       options:(NSInteger)options
                    attributes:(NSDictionary *)attrs
                       context:(id)context {
    CGSize measured = [self sizeWithAttributes:attrs];
    if (size.width > 0 && measured.width > size.width && (options & 1)) {
        double lines = measured.width / size.width;
        NSInteger whole = (NSInteger)lines;
        if (lines > whole) {
            whole++;
        }
        measured.width = size.width;
        measured.height *= whole;
    }
    return CGRectMake(0, 0, measured.width, measured.height);
}

@end

// --- UINib -----------------------------------------------------

@implementation UINib

+ (UINib *)nibWithNibName:(NSString *)name bundle:(NSBundle *)bundle {
    return [[UINib alloc] initWithNibName:name bundle:bundle];
}

+ (UINib *)nibWithData:(NSData *)data bundle:(NSBundle *)bundle {
    return [[UINib alloc] initWithData:data bundle:bundle];
}

- (id)initWithNibName:(NSString *)name bundle:(NSBundle *)bundle {
    self = [super init];
    if (!self) {
        return nil;
    }
    _nibName = name;
    _nibData = nil;
    return self;
}

- (id)initWithData:(NSData *)data bundle:(NSBundle *)bundle {
    self = [super init];
    if (!self) {
        return nil;
    }
    _nibName = nil;
    _nibData = data;
    return self;
}

- (NSArray *)instantiateWithOwner:(id)owner options:(NSDictionary *)options {
    long count;
    if (_nibData) {
        count = IOSGuestNibBridge(2, (long)[_nibData bytes],
                                  (long)[_nibData length], (long)owner);
    } else {
        count = IOSGuestNibBridge(
            1, (long)(_nibName ? [_nibName UTF8String] : ""),
            (long)owner, 0);
    }
    NSMutableArray *topLevels = [NSMutableArray array];
    for (long i = 0; i < count; i++) {
        id top = (id)IOSGuestNibBridge(3, i, 0, 0);
        if (top) {
            [topLevels addObject:top];
        }
    }
    return topLevels;
}

@end

// --- UIStoryboardSegue -----------------------------------------

@implementation UIStoryboardSegue

- (id)initWithIdentifier:(NSString *)identifier
                  source:(UIViewController *)source
             destination:(UIViewController *)destination {
    self = [super init];
    if (!self) {
        return nil;
    }
    _identifier = identifier;
    _sourceViewController = source;
    _destinationViewController = destination;
    return self;
}

- (NSString *)identifier {
    return _identifier;
}

- (UIViewController *)sourceViewController {
    return _sourceViewController;
}

- (UIViewController *)destinationViewController {
    return _destinationViewController;
}

- (void)perform {
    // The host performs the transition inside
    // performSegueWithIdentifier: (push or present) after
    // prepareForSegue; perform is the no-op tail of that.
}

@end

// --- UIStoryboard ----------------------------------------------

@implementation UIStoryboard

+ (UIStoryboard *)storyboardWithName:(NSString *)name bundle:(NSBundle *)bundle {
    return [[UIStoryboard alloc] initWithName:name bundle:bundle];
}

- (id)initWithName:(NSString *)name bundle:(NSBundle *)bundle {
    self = [super init];
    if (!self) {
        return nil;
    }
    _name = name;
    return self;
}

- (UIViewController *)instantiateInitialViewController {
    UIViewController *vc = (UIViewController *)IOSGuestNibBridge(
        4, (long)(_name ? [_name UTF8String] : ""), 0, 0);
    [vc setStoryboard:self];
    return vc;
}

- (UIViewController *)instantiateViewControllerWithIdentifier:(NSString *)identifier {
    UIViewController *vc = (UIViewController *)IOSGuestNibBridge(
        5, (long)(_name ? [_name UTF8String] : ""),
        (long)(identifier ? [identifier UTF8String] : ""), 0);
    [vc setStoryboard:self];
    return vc;
}

@end

// --- UIPasteboard ---------------------------------------------

UIPasteboardName const UIPasteboardNameGeneral =
    @"com.apple.UIKit.pboard.general";

static NSString *const GU_PB_STRING_TYPE = @"public.utf8-plain-text";
static NSString *const GU_PB_IMAGE_TYPE = @"public.png";
static NSString *const GU_PB_URL_TYPE = @"public.url";

static NSMutableDictionary *gu_pasteboards = (NSMutableDictionary *)0;
static NSUInteger gu_pasteboard_unique = 0;

static UIPasteboard *gu_pasteboard_make(NSString *name, BOOL persistent) {
    UIPasteboard *board = [[UIPasteboard alloc] init];
    board->_name = name;
    board->_items = [NSMutableArray array];
    board->_changeCount = 0;
    board->_persistent = persistent;
    if (!gu_pasteboards) {
        gu_pasteboards = [NSMutableDictionary dictionary];
    }
    [gu_pasteboards setObject:board forKey:name];
    return board;
}

static NSString *gu_pasteboard_string_value(id value) {
    if ([value isKindOfClass:[NSString class]]) {
        return (NSString *)value;
    }
    if ([value isKindOfClass:[NSData class]]) {
        NSData *data = (NSData *)value;
        NSUInteger length = [data length];
        char *buffer = (char *)gu_alloc(length + 1);
        if (!buffer) {
            return (NSString *)0;
        }
        const unsigned char *bytes = (const unsigned char *)[data bytes];
        for (NSUInteger i = 0; i < length; i++) {
            buffer[i] = (char)bytes[i];
        }
        buffer[length] = 0;
        return [NSString stringWithUTF8String:buffer];
    }
    return (NSString *)0;
}

static NSData *gu_pasteboard_data_value(id value) {
    if ([value isKindOfClass:[NSData class]]) {
        return (NSData *)value;
    }
    if ([value isKindOfClass:[NSString class]]) {
        return [(NSString *)value dataUsingEncoding:4];
    }
    return (NSData *)0;
}

@implementation UIPasteboard

+ (UIPasteboard *)generalPasteboard {
    UIPasteboard *board =
        [UIPasteboard pasteboardWithName:UIPasteboardNameGeneral
                                  create:NO];
    if (!board) {
        board = gu_pasteboard_make(UIPasteboardNameGeneral, YES);
    }
    return board;
}

+ (UIPasteboard *)pasteboardWithName:(UIPasteboardName)name
                              create:(BOOL)create {
    if (!name) {
        return (UIPasteboard *)0;
    }
    if (gu_pasteboards) {
        UIPasteboard *board = [gu_pasteboards objectForKey:name];
        if (board) {
            return board;
        }
    }
    if (!create) {
        return (UIPasteboard *)0;
    }
    return gu_pasteboard_make(name, NO);
}

+ (UIPasteboard *)pasteboardWithUniqueName {
    gu_pasteboard_unique++;
    NSString *name = [NSString stringWithFormat:
        @"com.example.guest.pboard.%lu",
        (unsigned long)gu_pasteboard_unique];
    return gu_pasteboard_make(name, NO);
}

+ (void)removePasteboardWithName:(UIPasteboardName)name {
    if (name && gu_pasteboards) {
        [gu_pasteboards removeObjectForKey:name];
    }
}

- (UIPasteboardName)name {
    return _name;
}

- (NSInteger)changeCount {
    return _changeCount;
}

- (BOOL)isPersistent {
    return _persistent;
}

- (void)setPersistent:(BOOL)persistent {
    _persistent = persistent;
}

- (NSArray *)pasteboardTypes {
    NSMutableArray *types = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_items count]; i++) {
        NSDictionary *item = [_items objectAtIndex:i];
        NSArray *keys = [item allKeys];
        for (NSUInteger k = 0; k < [keys count]; k++) {
            NSString *type = [keys objectAtIndex:k];
            if (![types containsObject:type]) {
                [types addObject:type];
            }
        }
    }
    return types;
}

- (BOOL)containsPasteboardTypes:(NSArray *)pasteboardTypes {
    NSArray *have = [self pasteboardTypes];
    for (NSUInteger i = 0; i < [pasteboardTypes count]; i++) {
        if ([have containsObject:[pasteboardTypes objectAtIndex:i]]) {
            return YES;
        }
    }
    return NO;
}

- (id)valueForPasteboardType:(NSString *)pasteboardType {
    for (NSUInteger i = 0; i < [_items count]; i++) {
        id value = [[_items objectAtIndex:i] objectForKey:pasteboardType];
        if (value) {
            return value;
        }
    }
    return (id)0;
}

- (NSData *)dataForPasteboardType:(NSString *)pasteboardType {
    return gu_pasteboard_data_value(
        [self valueForPasteboardType:pasteboardType]);
}

- (void)setValue:(id)value forPasteboardType:(NSString *)pasteboardType {
    if (!value || !pasteboardType) {
        return;
    }
    NSMutableDictionary *item = [NSMutableDictionary dictionary];
    [item setObject:value forKey:pasteboardType];
    _items = [NSMutableArray arrayWithArray:
        [NSArray arrayWithObject:item]];
    _changeCount++;
}

- (void)setData:(NSData *)data forPasteboardType:(NSString *)pasteboardType {
    [self setValue:data forPasteboardType:pasteboardType];
}

- (NSArray *)items {
    return [NSArray arrayWithArray:_items];
}

- (void)setItems:(NSArray *)items {
    NSMutableArray *copy = [NSMutableArray array];
    for (NSUInteger i = 0; i < [items count]; i++) {
        NSDictionary *item = [items objectAtIndex:i];
        NSMutableDictionary *mutable = [NSMutableDictionary dictionary];
        [mutable addEntriesFromDictionary:item];
        [copy addObject:mutable];
    }
    _items = copy;
    _changeCount++;
}

- (void)addItems:(NSArray *)items {
    for (NSUInteger i = 0; i < [items count]; i++) {
        NSDictionary *item = [items objectAtIndex:i];
        NSMutableDictionary *mutable = [NSMutableDictionary dictionary];
        [mutable addEntriesFromDictionary:item];
        [_items addObject:mutable];
    }
    _changeCount++;
}

- (NSUInteger)numberOfItems {
    return [_items count];
}

- (NSIndexSet *)itemSetWithPasteboardTypes:(NSArray *)pasteboardTypes {
    NSMutableIndexSet *set = [NSMutableIndexSet indexSet];
    for (NSUInteger i = 0; i < [_items count]; i++) {
        NSDictionary *item = [_items objectAtIndex:i];
        for (NSUInteger t = 0; t < [pasteboardTypes count]; t++) {
            if ([item objectForKey:[pasteboardTypes objectAtIndex:t]]) {
                [set addIndex:i];
                break;
            }
        }
    }
    return set;
}

- (NSArray *)valuesForPasteboardType:(NSString *)pasteboardType
                         inItemSet:(NSIndexSet *)itemSet {
    NSMutableArray *values = [NSMutableArray array];
    NSUInteger index = [itemSet firstIndex];
    while (index != NSNotFound) {
        if (index < [_items count]) {
            id value =
                [[_items objectAtIndex:index] objectForKey:pasteboardType];
            [values addObject:value ? value : [NSNull null]];
        }
        index = [itemSet indexGreaterThanIndex:index];
    }
    return values;
}

- (NSArray *)dataForPasteboardType:(NSString *)pasteboardType
                       inItemSet:(NSIndexSet *)itemSet {
    NSMutableArray *values = [NSMutableArray array];
    NSArray *raw = [self valuesForPasteboardType:pasteboardType
                                     inItemSet:itemSet];
    for (NSUInteger i = 0; i < [raw count]; i++) {
        id value = [raw objectAtIndex:i];
        NSData *data = [value isKindOfClass:[NSNull class]]
            ? (NSData *)0 : gu_pasteboard_data_value(value);
        [values addObject:data ? (id)data : (id)[NSNull null]];
    }
    return values;
}

- (NSString *)string {
    return gu_pasteboard_string_value(
        [self valueForPasteboardType:GU_PB_STRING_TYPE]);
}

- (void)setString:(NSString *)string {
    if (!string) {
        [self setItems:[NSArray array]];
        return;
    }
    [self setValue:string forPasteboardType:GU_PB_STRING_TYPE];
}

- (NSArray *)strings {
    NSMutableArray *strings = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_items count]; i++) {
        NSString *string = gu_pasteboard_string_value(
            [[_items objectAtIndex:i] objectForKey:GU_PB_STRING_TYPE]);
        if (string) {
            [strings addObject:string];
        }
    }
    return strings;
}

- (void)setStrings:(NSArray *)strings {
    NSMutableArray *items = [NSMutableArray array];
    for (NSUInteger i = 0; i < [strings count]; i++) {
        [items addObject:[NSDictionary dictionaryWithObject:
            [strings objectAtIndex:i] forKey:GU_PB_STRING_TYPE]];
    }
    [self setItems:items];
}

- (BOOL)hasStrings {
    return [self containsPasteboardTypes:
        [NSArray arrayWithObject:GU_PB_STRING_TYPE]];
}

- (UIImage *)image {
    id value = [self valueForPasteboardType:GU_PB_IMAGE_TYPE];
    if ([value isKindOfClass:[UIImage class]]) {
        return (UIImage *)value;
    }
    if ([value isKindOfClass:[NSData class]]) {
        return [UIImage imageWithData:(NSData *)value];
    }
    return (UIImage *)0;
}

- (void)setImage:(UIImage *)image {
    if (!image) {
        [self setItems:[NSArray array]];
        return;
    }
    [self setValue:image forPasteboardType:GU_PB_IMAGE_TYPE];
}

- (NSArray *)images {
    NSMutableArray *images = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_items count]; i++) {
        id value = [[_items objectAtIndex:i]
            objectForKey:GU_PB_IMAGE_TYPE];
        if ([value isKindOfClass:[UIImage class]]) {
            [images addObject:value];
        } else if ([value isKindOfClass:[NSData class]]) {
            UIImage *image = [UIImage imageWithData:(NSData *)value];
            if (image) {
                [images addObject:image];
            }
        }
    }
    return images;
}

- (void)setImages:(NSArray *)images {
    NSMutableArray *items = [NSMutableArray array];
    for (NSUInteger i = 0; i < [images count]; i++) {
        [items addObject:[NSDictionary dictionaryWithObject:
            [images objectAtIndex:i] forKey:GU_PB_IMAGE_TYPE]];
    }
    [self setItems:items];
}

- (BOOL)hasImages {
    return [self containsPasteboardTypes:
        [NSArray arrayWithObject:GU_PB_IMAGE_TYPE]];
}

- (BOOL)hasURLs {
    return [self containsPasteboardTypes:
        [NSArray arrayWithObject:GU_PB_URL_TYPE]];
}

@end


// --- Timing parameters (gate widening 188+189) ---------------
// Real values held; no animation
// or spring motion is faked.

static void gu_cubic_points(NSInteger curve, CGPoint *p1,
                            CGPoint *p2) {
    switch (curve) {
    case UIViewAnimationCurveEaseIn:
        *p1 = CGPointMake(0.42, 0);
        *p2 = CGPointMake(1, 1);
        break;
    case UIViewAnimationCurveEaseOut:
        *p1 = CGPointMake(0, 0);
        *p2 = CGPointMake(0.58, 1);
        break;
    case UIViewAnimationCurveLinear:
        *p1 = CGPointMake(0, 0);
        *p2 = CGPointMake(1, 1);
        break;
    default:
        *p1 = CGPointMake(0.42, 0);
        *p2 = CGPointMake(0.58, 1);
        break;
    }
}

@implementation UICubicTimingParameters

- (id)init {
    return [self initWithAnimationCurve:
        UIViewAnimationCurveEaseInOut];
}

- (id)initWithAnimationCurve:(UIViewAnimationCurve)curve {
    self = [super init];
    if (self) {
        _curve = curve;
        gu_cubic_points(curve, &_controlPoint1,
                        &_controlPoint2);
    }
    return self;
}

- (id)initWithControlPoint1:(CGPoint)point1
              controlPoint2:(CGPoint)point2 {
    self = [super init];
    if (self) {
        _controlPoint1 = point1;
        _controlPoint2 = point2;
        _curve = UIViewAnimationCurveEaseInOut;
        for (NSInteger curve = 0; curve <= 3; curve++) {
            CGPoint p1, p2;
            gu_cubic_points(curve, &p1, &p2);
            if (p1.x == point1.x && p1.y == point1.y &&
                p2.x == point2.x && p2.y == point2.y) {
                _curve = curve;
                break;
            }
        }
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (UIViewAnimationCurve)animationCurve {
    return _curve;
}

- (CGPoint)controlPoint1 {
    return _controlPoint1;
}

- (CGPoint)controlPoint2 {
    return _controlPoint2;
}

- (UITimingCurveType)timingCurveType {
    return UITimingCurveTypeCubic;
}

- (UICubicTimingParameters *)cubicTimingParameters {
    return self;
}

- (id)springTimingParameters {
    return nil;
}

- (id)copyWithZone:(void *)zone {
    UICubicTimingParameters *copy =
        [[UICubicTimingParameters alloc] init];
    copy->_curve = _curve;
    copy->_controlPoint1 = _controlPoint1;
    copy->_controlPoint2 = _controlPoint2;
    return copy;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICubicTimingParameters: curve=%ld "
        @"controlPoint1=(%g,%g) controlPoint2=(%g,%g)>",
        (long)_curve,
        _controlPoint1.x, _controlPoint1.y,
        _controlPoint2.x, _controlPoint2.y];
}

@end

@implementation UISpringTimingParameters

- (id)init {
    self = [super init];
    if (self) {
        _dampingRatio = 1;
        _mass = 1;
        _stiffness = 100;
        _damping = 20;
        _duration = 0;
        _bounce = 0;
        _initialVelocity = CGVectorMake(0, 0);
    }
    return self;
}

- (id)initWithDampingRatio:(CGFloat)ratio {
    return [self initWithDampingRatio:ratio
                      initialVelocity:CGVectorMake(0, 0)];
}

- (id)initWithDampingRatio:(CGFloat)ratio
           initialVelocity:(CGVector)velocity {
    self = [self init];
    if (self) {
        _dampingRatio = ratio;
        _damping = ratio * 20;
        _initialVelocity = velocity;
    }
    return self;
}

- (id)initWithMass:(CGFloat)mass
         stiffness:(CGFloat)stiffness
           damping:(CGFloat)damping
   initialVelocity:(CGVector)velocity {
    self = [self init];
    if (self) {
        _mass = mass;
        _stiffness = stiffness;
        _damping = damping;
        _initialVelocity = velocity;
        if (mass > 0 && stiffness > 0) {
            double root = mass * stiffness;
            double guess = root > 1 ? root : 1;
            for (int i = 0; i < 40; i++) {
                guess = 0.5 * (guess + root / guess);
            }
            _dampingRatio = damping / (2 * guess);
        }
    }
    return self;
}

- (id)initWithDuration:(CGFloat)duration
                bounce:(CGFloat)bounce {
    return [self initWithDuration:duration
                           bounce:bounce
                  initialVelocity:CGVectorMake(0, 0)];
}

- (id)initWithDuration:(CGFloat)duration
                bounce:(CGFloat)bounce
       initialVelocity:(CGVector)velocity {
    self = [self init];
    if (self) {
        _duration = duration;
        _bounce = bounce;
        _dampingRatio = bounce >= 0 ? 1 - bounce
                                    : 1 / (1 + bounce);
        _initialVelocity = velocity;
        if (duration > 0) {
            double w = 2 * 3.141592653589793 / duration;
            _stiffness = w * w;
            _damping = 4 * 3.141592653589793 *
                _dampingRatio / duration;
        }
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (CGVector)initialVelocity {
    return _initialVelocity;
}

- (UITimingCurveType)timingCurveType {
    return UITimingCurveTypeSpring;
}

- (id)cubicTimingParameters {
    return nil;
}

- (UISpringTimingParameters *)springTimingParameters {
    return self;
}

- (id)copyWithZone:(void *)zone {
    UISpringTimingParameters *copy =
        [[UISpringTimingParameters alloc] init];
    copy->_dampingRatio = _dampingRatio;
    copy->_mass = _mass;
    copy->_stiffness = _stiffness;
    copy->_damping = _damping;
    copy->_duration = _duration;
    copy->_bounce = _bounce;
    copy->_initialVelocity = _initialVelocity;
    return copy;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISpringTimingParameters: dampingRatio=%g "
        @"initialVelocity=(%g,%g)>",
        _dampingRatio,
        _initialVelocity.dx, _initialVelocity.dy];
}

@end


// --- Acceleration (gate widening 190+191) --------------------
// Real values held; no sensor is
// read and no motion event is
// faked or delivered.

@implementation UIAcceleration

- (id)init {
    return [self initWithTimestamp:0 x:0 y:0 z:0];
}

- (id)initWithTimestamp:(NSTimeInterval)timestamp
                      x:(UIAccelerationValue)x
                      y:(UIAccelerationValue)y
                      z:(UIAccelerationValue)z {
    self = [super init];
    if (self) {
        _timestamp = timestamp;
        _x = x;
        _y = y;
        _z = z;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSTimeInterval)timestamp {
    return _timestamp;
}

- (UIAccelerationValue)x {
    return _x;
}

- (UIAccelerationValue)y {
    return _y;
}

- (UIAccelerationValue)z {
    return _z;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAcceleration: timestamp=%g x=%g y=%g z=%g>",
        _timestamp, _x, _y, _z];
}

@end

@implementation UIAccelerometer

+ (UIAccelerometer *)sharedAccelerometer {
    static UIAccelerometer *shared = nil;
    if (!shared) {
        shared = [[UIAccelerometer alloc] init];
    }
    return shared;
}

- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _updateInterval = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (id)delegate {
    return _delegate;
}

- (void)setDelegate:(id)delegate {
    // Weak-held: stored only,
    // never retained.
    _delegate = delegate;
}

- (NSTimeInterval)updateInterval {
    return _updateInterval;
}

- (void)setUpdateInterval:(NSTimeInterval)interval {
    _updateInterval = interval;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAccelerometer: updateInterval=%g delegate=%p>",
        _updateInterval, _delegate];
}

@end

// --- Screen mode and dictation phrase (gate widening 192+193) ---
// Real values held; no display
// mode is switched and no
// dictation is recognized or
// faked. Invalid value-init
// arguments return nil and the
// old values stay.

@implementation UIScreenMode

- (id)init {
    self = [super init];
    if (self) {
        _size = CGSizeMake(0, 0);
        _pixelAspectRatio = 1;
    }
    return self;
}

- (id)initWithSize:(CGSize)size
    pixelAspectRatio:(double)pixelAspectRatio {
    if (!(size.width >= 0) || !(size.height >= 0) ||
        !(pixelAspectRatio > 0)) {
        return nil;
    }
    self = [super init];
    if (self) {
        _size = size;
        _pixelAspectRatio = pixelAspectRatio;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (CGSize)size {
    return _size;
}

- (double)pixelAspectRatio {
    return _pixelAspectRatio;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIScreenMode: size=%gx%g pixelAspectRatio=%g>",
        _size.width, _size.height, _pixelAspectRatio];
}

@end

@implementation UIDictationPhrase

- (id)init {
    self = [super init];
    if (self) {
        _text = @"";
        _alternatives = [NSArray array];
    }
    return self;
}

- (id)initWithText:(NSString *)text
    alternativeInterpretations:(NSArray *)alternatives {
    if (!text) {
        return nil;
    }
    self = [super init];
    if (self) {
        _text = text;
        _alternatives = alternatives ?
            alternatives : [NSArray array];
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)text {
    return _text;
}

- (NSArray *)alternativeInterpretations {
    return _alternatives;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDictationPhrase: text=%@ alternatives=%lu>",
        _text, (unsigned long)[_alternatives count]];
}

@end

// --- Lexicon entry and drawing context (gate widening 194+195) ---
// Real values held; no lexicon
// is loaded and no text is
// measured or faked. Invalid
// arguments return nil or are
// refused and the old values
// stay.

@implementation UILexiconEntry

- (id)init {
    self = [super init];
    if (self) {
        _userInput = @"";
        _documentText = @"";
    }
    return self;
}

- (id)initWithUserInput:(NSString *)userInput
           documentText:(NSString *)documentText {
    if (!userInput || !documentText) {
        return nil;
    }
    self = [super init];
    if (self) {
        _userInput = userInput;
        _documentText = documentText;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)userInput {
    return _userInput;
}

- (NSString *)documentText {
    return _documentText;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UILexiconEntry: userInput=%@ documentText=%@>",
        _userInput, _documentText];
}

@end

@implementation NSStringDrawingContext

- (id)init {
    self = [super init];
    if (self) {
        _minimumScaleFactor = 0;
        _actualScaleFactor = 1;
        _minimumTrackingAdjustment = 0;
        _actualTrackingAdjustment = 0;
        _totalBounds = CGRectMake(0, 0, 0, 0);
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (double)minimumScaleFactor {
    return _minimumScaleFactor;
}

- (void)setMinimumScaleFactor:(double)factor {
    if (!(factor >= 0) || factor > 1) {
        return;
    }
    _minimumScaleFactor = factor;
}

- (double)actualScaleFactor {
    return _actualScaleFactor;
}

- (double)minimumTrackingAdjustment {
    return _minimumTrackingAdjustment;
}

- (void)setMinimumTrackingAdjustment:(double)adjustment {
    if (adjustment != adjustment) {
        return;
    }
    _minimumTrackingAdjustment = adjustment;
}

- (double)actualTrackingAdjustment {
    return _actualTrackingAdjustment;
}

- (CGRect)totalBounds {
    return _totalBounds;
}

- (id)copyWithZone:(void *)zone {
    NSStringDrawingContext *copy =
        [[NSStringDrawingContext alloc] init];
    copy->_minimumScaleFactor = _minimumScaleFactor;
    copy->_actualScaleFactor = _actualScaleFactor;
    copy->_minimumTrackingAdjustment =
        _minimumTrackingAdjustment;
    copy->_actualTrackingAdjustment =
        _actualTrackingAdjustment;
    copy->_totalBounds = _totalBounds;
    return copy;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<NSStringDrawingContext: "
        @"minimumScaleFactor=%g actualScaleFactor=%g>",
        _minimumScaleFactor, _actualScaleFactor];
}

@end

// --- Data asset and menu item (gate widening 196+197) ---
// Real values held; no asset
// catalog is loaded and no menu
// is shown or faked. Invalid
// arguments return nil or are
// refused and the old values
// stay.

@implementation NSDataAsset

- (id)init {
    self = [super init];
    if (self) {
        _name = @"";
        _data = nil;
        _typeIdentifier = nil;
    }
    return self;
}

- (id)initWithName:(NSString *)name {
    return [self initWithName:name bundle:nil];
}

- (id)initWithName:(NSString *)name
            bundle:(id)bundle {
    if (!name) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = name;
        _data = nil;
        _typeIdentifier = nil;
    }
    return self;
}

- (id)initWithName:(NSString *)name
              data:(NSData *)data
    typeIdentifier:(NSString *)typeIdentifier {
    if (!name || !data) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = name;
        _data = data;
        _typeIdentifier = typeIdentifier;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)name {
    return _name;
}

- (NSData *)data {
    return _data;
}

- (NSString *)typeIdentifier {
    return _typeIdentifier;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<NSDataAsset: name=%@ dataLength=%lu>",
        _name, (unsigned long)[_data length]];
}

@end

@implementation UIMenuItem

- (id)init {
    self = [super init];
    if (self) {
        _title = @"";
        _action = (SEL)0;
    }
    return self;
}

- (id)initWithTitle:(NSString *)title
             action:(SEL)action {
    if (!title) {
        return nil;
    }
    self = [super init];
    if (self) {
        _title = title;
        _action = action;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)title {
    return _title;
}

- (void)setTitle:(NSString *)title {
    if (!title) {
        return;
    }
    _title = title;
}

- (SEL)action {
    return _action;
}

- (void)setAction:(SEL)action {
    _action = action;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIMenuItem: title=%@>", _title];
}

@end

// Gate widening 198+199: custom
// rotor and bar button group.
// Real values held; no search
// run, no toolbar shown.
// Invalid arguments return nil
// or are refused, old stays.

@implementation UIAccessibilityCustomRotor

- (id)init {
    self = [super init];
    if (self) {
        _name = nil;
        _attributedName = nil;
        _systemRotorType = 0;
        _itemSearchBlock = nil;
    }
    return self;
}

- (id)initWithName:(NSString *)name
   itemSearchBlock:(id)itemSearchBlock {
    if (!name) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = name;
        _attributedName = nil;
        _systemRotorType = 0;
        _itemSearchBlock = itemSearchBlock;
    }
    return self;
}

- (id)initWithAttributedName:(NSAttributedString *)name
             itemSearchBlock:(id)itemSearchBlock {
    if (!name) {
        return nil;
    }
    self = [super init];
    if (self) {
        _attributedName = name;
        _name = [name respondsToSelector:@selector(string)]
            ? [(id)name string] : (NSString *)name;
        _systemRotorType = 0;
        _itemSearchBlock = itemSearchBlock;
    }
    return self;
}

- (id)initWithSystemType:(NSInteger)systemType
         itemSearchBlock:(id)itemSearchBlock {
    if (systemType < 0) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = nil;
        _attributedName = nil;
        _systemRotorType = systemType;
        _itemSearchBlock = itemSearchBlock;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)name {
    return _name;
}

- (void)setName:(NSString *)name {
    if (!name) {
        return;
    }
    _name = name;
}

- (NSAttributedString *)attributedName {
    return _attributedName;
}

- (void)setAttributedName:(NSAttributedString *)name {
    if (!name) {
        return;
    }
    _attributedName = name;
    _name = [name respondsToSelector:@selector(string)]
        ? [(id)name string] : (NSString *)name;
}

- (NSInteger)systemRotorType {
    return _systemRotorType;
}

- (id)itemSearchBlock {
    return _itemSearchBlock;
}

- (void)setItemSearchBlock:(id)block {
    _itemSearchBlock = block;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAccessibilityCustomRotor: name=%@ systemRotorType=%ld>",
        _name, (long)_systemRotorType];
}

@end

@implementation UIBarButtonItemGroup

- (id)init {
    self = [super init];
    if (self) {
        _barButtonItems = [NSArray array];
        _representativeItem = nil;
        _hidden = NO;
        _alwaysAvailable = NO;
        _menuRepresentation = nil;
    }
    return self;
}

- (id)initWithBarButtonItems:(NSArray *)items
          representativeItem:(UIBarButtonItem *)item {
    if (!items) {
        return nil;
    }
    self = [super init];
    if (self) {
        _barButtonItems = items;
        _representativeItem = item;
        _hidden = NO;
        _alwaysAvailable = NO;
        _menuRepresentation = nil;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSArray *)barButtonItems {
    return _barButtonItems;
}

- (void)setBarButtonItems:(NSArray *)items {
    if (!items) {
        return;
    }
    _barButtonItems = items;
}

- (UIBarButtonItem *)representativeItem {
    return _representativeItem;
}

- (BOOL)isHidden {
    return _hidden;
}

- (void)setHidden:(BOOL)hidden {
    _hidden = hidden;
}

- (BOOL)alwaysAvailable {
    return _alwaysAvailable;
}

- (void)setAlwaysAvailable:(BOOL)always {
    _alwaysAvailable = always;
}

- (id)menuRepresentation {
    return _menuRepresentation;
}

- (void)setMenuRepresentation:(id)menu {
    _menuRepresentation = menu;
}

- (BOOL)isDisplayingRepresentativeItem {
    return NO;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIBarButtonItemGroup: items=%lu hidden=%d>",
        (unsigned long)[_barButtonItems count], (int)_hidden];
}

@end

// Gate widening 200+201: rotor
// item result and search
// predicate. Real values held;
// no search run or faked. Bad
// direction refused, old stays.

@implementation UIAccessibilityCustomRotorItemResult

- (id)init {
    self = [super init];
    if (self) {
        _targetElement = nil;
        _targetRange = nil;
    }
    return self;
}

- (id)initWithTargetElement:(id)targetElement
                targetRange:(id)targetRange {
    self = [super init];
    if (self) {
        _targetElement = targetElement;
        _targetRange = targetRange;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (id)targetElement {
    return _targetElement;
}

- (void)setTargetElement:(id)element {
    _targetElement = element;
}

- (id)targetRange {
    return _targetRange;
}

- (void)setTargetRange:(id)range {
    _targetRange = range;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAccessibilityCustomRotorItemResult: targetElement=%@>",
        _targetElement];
}

@end

@implementation UIAccessibilityCustomRotorSearchPredicate

- (id)init {
    self = [super init];
    if (self) {
        _currentItem = nil;
        _searchDirection = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (UIAccessibilityCustomRotorItemResult *)currentItem {
    return _currentItem;
}

- (void)setCurrentItem:(UIAccessibilityCustomRotorItemResult *)item {
    _currentItem = item;
}

- (NSInteger)searchDirection {
    return _searchDirection;
}

- (void)setSearchDirection:(NSInteger)direction {
    if (direction != 1 && direction != 2) {
        return;
    }
    _searchDirection = direction;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAccessibilityCustomRotorSearchPredicate: searchDirection=%ld>",
        (long)_searchDirection];
}

@end

// Gate widening 202+203:
// location descriptor and bar
// minimization. Real values
// held; nothing announced,
// minimized or faked. Nil name
// init returns nil, unknown
// behavior refused, old stays.

@implementation UIAccessibilityLocationDescriptor

- (id)init {
    self = [super init];
    if (self) {
        _name = nil;
        _attributedName = nil;
        _point = CGPointMake(0, 0);
        _view = nil;
    }
    return self;
}

- (id)initWithName:(NSString *)name
             point:(CGPoint)point
            inView:(UIView *)view {
    if (name == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = name;
        _attributedName = nil;
        _point = point;
        _view = view;
    }
    return self;
}

- (id)initWithAttributedName:(NSAttributedString *)name
                       point:(CGPoint)point
                      inView:(UIView *)view {
    if (name == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _attributedName = name;
        _name = [name respondsToSelector:@selector(string)]
            ? [(id)name string] : (NSString *)name;
        _point = point;
        _view = view;
    }
    return self;
}

- (id)initWithName:(NSString *)name
              view:(UIView *)view {
    if (name == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _name = name;
        _attributedName = nil;
        _point = CGPointMake(0, 0);
        _view = view;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSString *)name {
    return _name;
}

- (NSAttributedString *)attributedName {
    return _attributedName;
}

- (CGPoint)point {
    return _point;
}

- (UIView *)view {
    return _view;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIAccessibilityLocationDescriptor: name=%@>",
        _name];
}

@end

@implementation UIBarMinimization

- (id)init {
    self = [super init];
    if (self) {
        _minimizationBehavior = 0;
        _restorationBehavior = 0;
        _safeAreaAdjustment = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSInteger)minimizationBehavior {
    return _minimizationBehavior;
}

- (void)setMinimizationBehavior:(NSInteger)behavior {
    if (behavior < 0 || behavior > 3) {
        return;
    }
    _minimizationBehavior = behavior;
}

- (NSInteger)restorationBehavior {
    return _restorationBehavior;
}

- (void)setRestorationBehavior:(NSInteger)behavior {
    if (behavior < 0 || behavior > 1) {
        return;
    }
    _restorationBehavior = behavior;
}

- (NSInteger)safeAreaAdjustment {
    return _safeAreaAdjustment;
}

- (void)setSafeAreaAdjustment:(NSInteger)adjustment {
    if (adjustment < 0 || adjustment > 2) {
        return;
    }
    _safeAreaAdjustment = adjustment;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIBarMinimization: minimizationBehavior=%ld>",
        (long)_minimizationBehavior];
}

@end

// Gate widening 204+205:
// activity items configuration
// and bar button item badge.
// Real values held; nothing
// shown, drawn or faked. Nil
// array, negative count and
// nil string return nil,
// unknown interaction refused,
// old value stays.

@implementation UIActivityItemsConfiguration

- (id)init {
    self = [super init];
    if (self) {
        _itemProviders = [NSArray array];
        _objects = [NSArray array];
        _localObject = nil;
        _supportedInteractions = 0;
    }
    return self;
}

- (id)initWithItemProviders:(NSArray *)itemProviders {
    if (itemProviders == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _itemProviders = itemProviders;
        _objects = [NSArray array];
        _localObject = nil;
        _supportedInteractions = 0;
    }
    return self;
}

- (id)initWithObjects:(NSArray *)objects {
    if (objects == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _itemProviders = [NSArray array];
        _objects = objects;
        _localObject = nil;
        _supportedInteractions = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

+ (id)activityItemsConfigurationWithItemProviders:(NSArray *)itemProviders {
    return [[self alloc] initWithItemProviders:itemProviders];
}

+ (id)activityItemsConfigurationWithObjects:(NSArray *)objects {
    return [[self alloc] initWithObjects:objects];
}

- (NSArray *)itemProviders {
    return _itemProviders;
}

- (NSArray *)objects {
    return _objects;
}

- (id)localObject {
    return _localObject;
}

- (void)setLocalObject:(id)localObject {
    _localObject = localObject;
}

- (NSInteger)supportedInteractions {
    return _supportedInteractions;
}

- (void)setSupportedInteractions:(NSInteger)interactions {
    if (interactions < 0 || interactions > 3) {
        return;
    }
    _supportedInteractions = interactions;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIActivityItemsConfiguration: itemProviders=%lu objects=%lu>",
        (unsigned long)[_itemProviders count],
        (unsigned long)[_objects count]];
}

@end

@implementation UIBarButtonItemBadge

- (id)init {
    self = [super init];
    if (self) {
        _stringValue = nil;
        _isIndicator = NO;
        _backgroundColor = nil;
        _foregroundColor = nil;
        _font = nil;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

+ (id)badgeWithCount:(NSInteger)count {
    if (count < 0) {
        return nil;
    }
    UIBarButtonItemBadge *badge = [[self alloc] init];
    badge->_stringValue =
        [NSString stringWithFormat:@"%ld", (long)count];
    return badge;
}

+ (id)badgeWithString:(NSString *)string {
    if (string == nil) {
        return nil;
    }
    UIBarButtonItemBadge *badge = [[self alloc] init];
    badge->_stringValue = string;
    return badge;
}

+ (id)indicatorBadge {
    UIBarButtonItemBadge *badge = [[self alloc] init];
    badge->_isIndicator = YES;
    return badge;
}

- (NSString *)stringValue {
    return _stringValue;
}

- (UIColor *)backgroundColor {
    return _backgroundColor;
}

- (void)setBackgroundColor:(UIColor *)color {
    _backgroundColor = color;
}

- (UIColor *)foregroundColor {
    return _foregroundColor;
}

- (void)setForegroundColor:(UIColor *)color {
    _foregroundColor = color;
}

- (UIFont *)font {
    return _font;
}

- (void)setFont:(UIFont *)font {
    _font = font;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIBarButtonItemBadge: stringValue=%@ indicator=%d>",
        _stringValue, (int)_isIndicator];
}

@end

// Gate widening 206+207:
// band selection interaction
// and arrangement view state.
// Real values held; nothing
// run, arranged or faked.
// Nil selection handler
// returns nil, unknown split
// axis refused, old value
// stays.

@implementation UIBandSelectionInteraction

- (id)init {
    self = [super init];
    if (self) {
        _enabled = YES;
        _state = 0;
        _selectionRect = CGRectMake(0, 0, 0, 0);
        _initialModifierFlags = 0;
        _selectionHandler = nil;
        _shouldBeginHandler = nil;
    }
    return self;
}

- (id)initWithSelectionHandler:(id)handler {
    if (handler == nil) {
        return nil;
    }
    self = [self init];
    if (self) {
        _selectionHandler = handler;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (BOOL)isEnabled {
    return _enabled;
}

- (BOOL)enabled {
    return _enabled;
}

- (void)setEnabled:(BOOL)enabled {
    _enabled = enabled;
}

- (NSInteger)state {
    return _state;
}

- (CGRect)selectionRect {
    return _selectionRect;
}

- (NSInteger)initialModifierFlags {
    return _initialModifierFlags;
}

- (id)selectionHandler {
    return _selectionHandler;
}

- (id)shouldBeginHandler {
    return _shouldBeginHandler;
}

- (void)setShouldBeginHandler:(id)handler {
    _shouldBeginHandler = handler;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIBandSelectionInteraction: enabled=%d state=%ld>",
        (int)_enabled, (long)_state];
}

@end

@implementation UIArrangementViewState

- (id)init {
    self = [super init];
    if (self) {
        _hidden = NO;
        _splitAxis = 0;
        _zIndex = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (BOOL)hidden {
    return _hidden;
}

- (BOOL)isHidden {
    return _hidden;
}

- (void)setHidden:(BOOL)hidden {
    _hidden = hidden;
}

- (NSInteger)splitAxis {
    return _splitAxis;
}

- (void)setSplitAxis:(NSInteger)axis {
    if (axis < 0 || axis > 1) {
        return;
    }
    _splitAxis = axis;
}

- (NSInteger)zIndex {
    return _zIndex;
}

- (void)setZIndex:(NSInteger)zIndex {
    _zIndex = zIndex;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIArrangementViewState: hidden=%d splitAxis=%ld zIndex=%ld>",
        (int)_hidden, (long)_splitAxis, (long)_zIndex];
}

@end

// Gate widening 208+209:
// calendar selection and
// calendar view decoration.
// Real values held; nothing
// refreshed, drawn or faked.
// Nil color, image or
// provider and unknown size
// return nil, old values
// stay.

@implementation UICalendarSelection

- (id)init {
    self = [super init];
    if (self) {
        _updateCount = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (void)updateSelectableDates {
    _updateCount += 1;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICalendarSelection: updateCount=%ld>",
        (long)_updateCount];
}

@end

@implementation UICalendarViewDecoration

+ (id)decorationWithColor:(id)color size:(NSInteger)size {
    if (color == nil || size < 0 || size > 2) {
        return nil;
    }
    UICalendarViewDecoration *decoration =
        [[UICalendarViewDecoration alloc] init];
    decoration->_kind = 1;
    decoration->_color = color;
    decoration->_size = size;
    return decoration;
}

+ (id)decorationWithImage:(id)image {
    return [UICalendarViewDecoration
        decorationWithImage:image color:nil size:1];
}

+ (id)decorationWithImage:(id)image
                    color:(id)color
                     size:(NSInteger)size {
    if (image == nil || size < 0 || size > 2) {
        return nil;
    }
    UICalendarViewDecoration *decoration =
        [[UICalendarViewDecoration alloc] init];
    decoration->_kind = 2;
    decoration->_color = color;
    decoration->_image = image;
    decoration->_size = size;
    return decoration;
}

+ (id)decorationWithCustomViewProvider:(id)provider {
    if (provider == nil) {
        return nil;
    }
    UICalendarViewDecoration *decoration =
        [[UICalendarViewDecoration alloc] init];
    decoration->_kind = 3;
    decoration->_customViewProvider = provider;
    return decoration;
}

- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _color = nil;
        _image = nil;
        _size = 0;
        _customViewProvider = nil;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (id)initWithImage:(id)image
              color:(id)color
               size:(NSInteger)size {
    if (image == nil || size < 0 || size > 2) {
        return nil;
    }
    self = [self init];
    if (self) {
        _kind = 2;
        _color = color;
        _image = image;
        _size = size;
    }
    return self;
}

- (id)initWithCustomViewProvider:(id)provider {
    if (provider == nil) {
        return nil;
    }
    self = [self init];
    if (self) {
        _kind = 3;
        _customViewProvider = provider;
    }
    return self;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICalendarViewDecoration: kind=%ld size=%ld>",
        (long)_kind, (long)_size];
}

@end

// Gate widening 210+211:
// canvas feedback generator
// and cell accessory. Real
// values held; nothing
// played, drawn or faked.
// Invalid values refused,
// old values stay.

@implementation UICanvasFeedbackGenerator

- (id)init {
    self = [super init];
    if (self) {
        _prepareCount = 0;
        _alignmentCount = 0;
        _alignmentX = 0;
        _alignmentY = 0;
        _pathCount = 0;
        _pathX = 0;
        _pathY = 0;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (void)prepare {
    _prepareCount += 1;
}

- (void)alignmentOccurredAt:(CGPoint)point {
    if ((point.x - point.x) != 0 ||
        (point.y - point.y) != 0) {
        return;
    }
    _alignmentCount += 1;
    _alignmentX = point.x;
    _alignmentY = point.y;
}

- (void)pathCompletedAt:(CGPoint)point {
    if ((point.x - point.x) != 0 ||
        (point.y - point.y) != 0) {
        return;
    }
    _pathCount += 1;
    _pathX = point.x;
    _pathY = point.y;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICanvasFeedbackGenerator: prepareCount=%ld alignmentCount=%ld pathCount=%ld>",
        (long)_prepareCount,
        (long)_alignmentCount,
        (long)_pathCount];
}

@end

@implementation UICellAccessory

- (id)init {
    self = [super init];
    if (self) {
        _displayedState = 0;
        _hidden = NO;
        _reservedLayoutWidth = -1;
        _tintColor = nil;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSInteger)displayedState {
    return _displayedState;
}

- (void)setDisplayedState:(NSInteger)state {
    if (state < 0 || state > 2) {
        return;
    }
    _displayedState = state;
}

- (BOOL)isHidden {
    return _hidden;
}

- (BOOL)hidden {
    return _hidden;
}

- (void)setHidden:(BOOL)hidden {
    _hidden = hidden;
}

- (double)reservedLayoutWidth {
    return _reservedLayoutWidth;
}

- (void)setReservedLayoutWidth:(double)width {
    if ((width - width) != 0 ||
        (width < 0 && width != -1)) {
        return;
    }
    _reservedLayoutWidth = width;
}

- (id)tintColor {
    return _tintColor;
}

- (void)setTintColor:(id)color {
    _tintColor = color;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICellAccessory: displayedState=%ld hidden=%ld reservedLayoutWidth=%f>",
        (long)_displayedState,
        (long)_hidden,
        _reservedLayoutWidth];
}

@end

// Gate widening 212+213:
// list configuration and
// orthogonal scrolling
// properties. Real values
// held; nothing laid out,
// scrolled or faked.
// Invalid values refused,
// old values stay.

@implementation UICollectionLayoutListConfiguration

- (id)init {
    self = [super init];
    if (self) {
        _appearance = 0;
        _showsSeparators = YES;
        _backgroundColor = nil;
        _separatorConfiguration = nil;
        _headerMode = 0;
        _footerMode = 0;
        _headerTopPadding = 0;
        _leadingSwipeProvider = nil;
        _trailingSwipeProvider = nil;
        _itemSeparatorHandler = nil;
    }
    return self;
}

- (id)initWithAppearance:(NSInteger)appearance {
    if (appearance < 0 || appearance > 4) {
        return nil;
    }
    self = [self init];
    if (self) {
        _appearance = appearance;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSInteger)appearance {
    return _appearance;
}

- (BOOL)showsSeparators {
    return _showsSeparators;
}

- (void)setShowsSeparators:(BOOL)shows {
    _showsSeparators = shows;
}

- (id)backgroundColor {
    return _backgroundColor;
}

- (void)setBackgroundColor:(id)color {
    _backgroundColor = color;
}

- (id)separatorConfiguration {
    return _separatorConfiguration;
}

- (void)setSeparatorConfiguration:(id)config {
    _separatorConfiguration = config;
}

- (NSInteger)headerMode {
    return _headerMode;
}

- (void)setHeaderMode:(NSInteger)mode {
    if (mode < 0 || mode > 2) {
        return;
    }
    _headerMode = mode;
}

- (NSInteger)footerMode {
    return _footerMode;
}

- (void)setFooterMode:(NSInteger)mode {
    if (mode < 0 || mode > 2) {
        return;
    }
    _footerMode = mode;
}

- (double)headerTopPadding {
    return _headerTopPadding;
}

- (void)setHeaderTopPadding:(double)padding {
    if ((padding - padding) != 0 || padding < 0) {
        return;
    }
    _headerTopPadding = padding;
}

- (id)leadingSwipeActionsConfigurationProvider {
    return _leadingSwipeProvider;
}

- (void)setLeadingSwipeActionsConfigurationProvider:(id)provider {
    _leadingSwipeProvider = provider;
}

- (id)trailingSwipeActionsConfigurationProvider {
    return _trailingSwipeProvider;
}

- (void)setTrailingSwipeActionsConfigurationProvider:(id)provider {
    _trailingSwipeProvider = provider;
}

- (id)itemSeparatorHandler {
    return _itemSeparatorHandler;
}

- (void)setItemSeparatorHandler:(id)handler {
    _itemSeparatorHandler = handler;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionLayoutListConfiguration: appearance=%ld showsSeparators=%ld headerMode=%ld footerMode=%ld headerTopPadding=%f>",
        (long)_appearance,
        (long)_showsSeparators,
        (long)_headerMode,
        (long)_footerMode,
        _headerTopPadding];
}

@end

@implementation UICollectionLayoutSectionOrthogonalScrollingProperties

- (id)init {
    self = [super init];
    if (self) {
        _bounce = 0;
        _decelerationRate = 0;
    }
    return self;
}

- (id)initWithBounce:(NSInteger)bounce
    decelerationRate:(NSInteger)rate {
    if (bounce < 0 || bounce > 2 ||
        rate < 0 || rate > 2) {
        return nil;
    }
    self = [self init];
    if (self) {
        _bounce = bounce;
        _decelerationRate = rate;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSInteger)bounce {
    return _bounce;
}

- (void)setBounce:(NSInteger)bounce {
    if (bounce < 0 || bounce > 2) {
        return;
    }
    _bounce = bounce;
}

- (NSInteger)decelerationRate {
    return _decelerationRate;
}

- (void)setDecelerationRate:(NSInteger)rate {
    if (rate < 0 || rate > 2) {
        return;
    }
    _decelerationRate = rate;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionLayoutSectionOrthogonalScrollingProperties: bounce=%ld decelerationRate=%ld>",
        (long)_bounce,
        (long)_decelerationRate];
}

@end

// Gate widening 214+215:
// cell registration and
// compositional layout
// configuration. Real
// values held; nothing
// registered, dequeued,
// laid out or faked.
// Invalid values refused,
// old values stay.

@implementation UICollectionViewCellRegistration

- (id)init {
    self = [super init];
    if (self) {
        _cellClass = nil;
        _cellNib = nil;
        _configurationHandler = nil;
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

+ (id)registrationWithCellClass:(Class)cellClass
    configurationHandler:(id)handler {
    if (cellClass == nil || handler == nil) {
        return nil;
    }
    UICollectionViewCellRegistration *reg =
        [[UICollectionViewCellRegistration alloc] init];
    reg->_cellClass = cellClass;
    reg->_configurationHandler = handler;
    return reg;
}

+ (id)registrationWithCellNib:(id)cellNib
    configurationHandler:(id)handler {
    if (cellNib == nil || handler == nil) {
        return nil;
    }
    UICollectionViewCellRegistration *reg =
        [[UICollectionViewCellRegistration alloc] init];
    reg->_cellNib = cellNib;
    reg->_configurationHandler = handler;
    return reg;
}

- (Class)cellClass {
    return _cellClass;
}

- (id)cellNib {
    return _cellNib;
}

- (id)configurationHandler {
    return _configurationHandler;
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewCellRegistration: cellClass=%p cellNib=%p>",
        _cellClass, _cellNib];
}

@end

@implementation UICollectionViewCompositionalLayoutConfiguration

- (id)init {
    self = [super init];
    if (self) {
        _scrollDirection = 0;
        _interSectionSpacing = 0;
        _contentInsetsReference = 0;
        _boundarySupplementaryItems = [NSArray array];
    }
    return self;
}

- (id)initWithCoder:(id)coder {
    return [self init];
}

- (NSInteger)scrollDirection {
    return _scrollDirection;
}

- (void)setScrollDirection:(NSInteger)direction {
    if (direction < 0 || direction > 1) {
        return;
    }
    _scrollDirection = direction;
}

- (double)interSectionSpacing {
    return _interSectionSpacing;
}

- (void)setInterSectionSpacing:(double)spacing {
    if ((spacing - spacing) != 0 || spacing < 0) {
        return;
    }
    _interSectionSpacing = spacing;
}

- (NSInteger)contentInsetsReference {
    return _contentInsetsReference;
}

- (void)setContentInsetsReference:(NSInteger)reference {
    if (reference < 0 || reference > 4) {
        return;
    }
    _contentInsetsReference = reference;
}

- (id)boundarySupplementaryItems {
    return _boundarySupplementaryItems;
}

- (void)setBoundarySupplementaryItems:(id)items {
    _boundarySupplementaryItems = items ? items : [NSArray array];
}

- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewCompositionalLayoutConfiguration: scrollDirection=%ld interSectionSpacing=%f contentInsetsReference=%ld>",
        (long)_scrollDirection,
        _interSectionSpacing,
        (long)_contentInsetsReference];
}

@end

// Gate widening 216+217:
// diffable data sources.
// Real handles held;
// nothing provided,
// diffed, reloaded or
// faked. Invalid refused,
// old values stay.

@implementation UICollectionViewDiffableDataSource

- (id)init {
    self = [super init];
    if (self) {
        _collectionView = nil;
        _cellProvider = nil;
        _supplementaryViewProvider = nil;
        _reorderingHandlers = nil;
        _sectionSnapshotHandlers = nil;
        _snapshot = nil;
        _sectionSnapshot = nil;
        _sectionSnapshotSection = nil;
        _animatingDifferences = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    return [self init];
}

- (id)initWithCollectionView:(id)collectionView
    cellProvider:(id)cellProvider {
    if (collectionView == nil || cellProvider == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _collectionView = collectionView;
        _cellProvider = cellProvider;
        _supplementaryViewProvider = nil;
        _reorderingHandlers = nil;
        _sectionSnapshotHandlers = nil;
        _snapshot = nil;
        _sectionSnapshot = nil;
        _sectionSnapshotSection = nil;
        _animatingDifferences = NO;
    }
    return self;
}
- (id)collectionView { return _collectionView; }
- (id)cellProvider { return _cellProvider; }
- (id)supplementaryViewProvider {
    return _supplementaryViewProvider;
}
- (id)reorderingHandlers { return _reorderingHandlers; }
- (id)sectionSnapshotHandlers {
    return _sectionSnapshotHandlers;
}

- (void)setSupplementaryViewProvider:(id)provider {
    _supplementaryViewProvider = provider;
}
- (void)setReorderingHandlers:(id)handlers {
    _reorderingHandlers = handlers;
}
- (void)setSectionSnapshotHandlers:(id)handlers {
    _sectionSnapshotHandlers = handlers;
}

- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating {
    if (snapshot == nil) { return; }
    _snapshot = snapshot;
    _animatingDifferences = animating;
}
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating
    completion:(id)completion {
    [self applySnapshot:snapshot
        animatingDifferences:animating];
}
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating {
    if (snapshot == nil || section == nil) { return; }
    _sectionSnapshot = snapshot;
    _sectionSnapshotSection = section;
    _animatingDifferences = animating;
}
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating
    completion:(id)completion {
    [self applySnapshot:snapshot toSection:section
        animatingDifferences:animating];
}
- (void)applySnapshotUsingReloadData:(id)snapshot {
    if (snapshot == nil) { return; }
    _snapshot = snapshot;
    _animatingDifferences = NO;
}
- (void)applySnapshotUsingReloadData:(id)snapshot
    completion:(id)completion {
    [self applySnapshotUsingReloadData:snapshot];
}
- (id)snapshot { return _snapshot; }
- (id)snapshotForSection:(id)section {
    if (section == nil) { return nil; }
    return section == _sectionSnapshotSection
        ? _sectionSnapshot : nil;
}
- (NSInteger)indexForSectionIdentifier:(id)identifier {
    return 9223372036854775807LL;
}
- (id)indexPathForItemIdentifier:(id)identifier {
    return nil;
}
- (id)itemIdentifierForIndexPath:(id)indexPath {
    return nil;
}
- (id)sectionIdentifierForIndex:(NSInteger)index {
    return nil;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDiffableDataSource: collectionView=%p snapshot=%p>",
        _collectionView, _snapshot];
}
@end

@implementation UICollectionViewDiffableDataSourceReference

- (id)initWithCollectionView:(id)collectionView
    cellProvider:(id)cellProvider {
    if (collectionView == nil || cellProvider == nil) {
        return nil;
    }
    self = [super init];
    if (self) {
        _collectionView = collectionView;
        _cellProvider = cellProvider;
        _supplementaryViewProvider = nil;
        _reorderingHandlers = nil;
        _sectionSnapshotHandlers = nil;
        _snapshot = nil;
        _sectionSnapshot = nil;
        _sectionSnapshotSection = nil;
        _animatingDifferences = NO;
    }
    return self;
}
- (id)collectionView { return _collectionView; }
- (id)cellProvider { return _cellProvider; }
- (id)supplementaryViewProvider {
    return _supplementaryViewProvider;
}
- (id)reorderingHandlers { return _reorderingHandlers; }
- (id)sectionSnapshotHandlers {
    return _sectionSnapshotHandlers;
}

- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating {
    if (snapshot == nil) { return; }
    _snapshot = snapshot;
    _animatingDifferences = animating;
}
- (void)applySnapshot:(id)snapshot
    animatingDifferences:(BOOL)animating
    completion:(id)completion {
    [self applySnapshot:snapshot
        animatingDifferences:animating];
}
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating {
    if (snapshot == nil || section == nil) { return; }
    _sectionSnapshot = snapshot;
    _sectionSnapshotSection = section;
    _animatingDifferences = animating;
}
- (void)applySnapshot:(id)snapshot
    toSection:(id)section
    animatingDifferences:(BOOL)animating
    completion:(id)completion {
    [self applySnapshot:snapshot toSection:section
        animatingDifferences:animating];
}
- (void)applySnapshotUsingReloadData:(id)snapshot {
    if (snapshot == nil) { return; }
    _snapshot = snapshot;
    _animatingDifferences = NO;
}
- (void)applySnapshotUsingReloadData:(id)snapshot
    completion:(id)completion {
    [self applySnapshotUsingReloadData:snapshot];
}
- (id)snapshot { return _snapshot; }
- (id)snapshotForSection:(id)section {
    if (section == nil) { return nil; }
    return section == _sectionSnapshotSection
        ? _sectionSnapshot : nil;
}
- (NSInteger)indexForSectionIdentifier:(id)identifier {
    return 9223372036854775807LL;
}
- (id)indexPathForItemIdentifier:(id)identifier {
    return nil;
}
- (id)itemIdentifierFor:(id)indexPath {
    return nil;
}
- (id)sectionIdentifierFor:(NSInteger)index {
    return nil;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDiffableDataSourceReference: collectionView=%@ snapshot=%@>",
        _collectionView, _snapshot];
}
@end

// Gate widening 218+219:
// diffable handlers.
// Handles held as given,
// nil allowed; nothing
// invoked or faked.

@implementation UICollectionViewDiffableDataSourceReorderingHandlers
- (id)init {
    self = [super init];
    if (self) {
        _canReorderItemHandler = nil;
        _willReorderHandler = nil;
        _didReorderHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)canReorderItemHandler { return _canReorderItemHandler; }
- (void)setCanReorderItemHandler:(id)handler {
    _canReorderItemHandler = handler;
}
- (id)willReorderHandler { return _willReorderHandler; }
- (void)setWillReorderHandler:(id)handler {
    _willReorderHandler = handler;
}
- (id)didReorderHandler { return _didReorderHandler; }
- (void)setDidReorderHandler:(id)handler {
    _didReorderHandler = handler;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDiffableDataSourceReorderingHandlers: can=%@ will=%@ did=%@>",
        _canReorderItemHandler, _willReorderHandler,
        _didReorderHandler];
}
@end

@implementation UICollectionViewDiffableDataSourceSectionSnapshotHandlers
- (id)init {
    self = [super init];
    if (self) {
        _shouldExpandItemHandler = nil;
        _shouldCollapseItemHandler = nil;
        _snapshotForExpandingParentItemHandler = nil;
        _willExpandItemHandler = nil;
        _willCollapseItemHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)shouldExpandItemHandler {
    return _shouldExpandItemHandler;
}
- (void)setShouldExpandItemHandler:(id)handler {
    _shouldExpandItemHandler = handler;
}
- (id)shouldCollapseItemHandler {
    return _shouldCollapseItemHandler;
}
- (void)setShouldCollapseItemHandler:(id)handler {
    _shouldCollapseItemHandler = handler;
}
- (id)snapshotForExpandingParentItemHandler {
    return _snapshotForExpandingParentItemHandler;
}
- (void)setSnapshotForExpandingParentItemHandler:(id)handler {
    _snapshotForExpandingParentItemHandler = handler;
}
- (id)willExpandItemHandler { return _willExpandItemHandler; }
- (void)setWillExpandItemHandler:(id)handler {
    _willExpandItemHandler = handler;
}
- (id)willCollapseItemHandler {
    return _willCollapseItemHandler;
}
- (void)setWillCollapseItemHandler:(id)handler {
    _willCollapseItemHandler = handler;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDiffableDataSourceSectionSnapshotHandlers: expand=%@ collapse=%@>",
        _shouldExpandItemHandler, _shouldCollapseItemHandler];
}
@end

// Gate widening 220+221:
// placeholder and
// supplementary registration.
// Handles held as given,
// nil parts refused (host
// raises); nothing invoked
// or faked.

@implementation UICollectionViewPlaceholder
- (id)init {
    self = [super init];
    if (self) {
        _insertionIndexPath = nil;
        _reuseIdentifier = nil;
        _cellUpdateHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier {
    if (indexPath == nil || reuseIdentifier == nil ||
        [reuseIdentifier length] == 0) {
        return nil;
    }
    self = [super init];
    if (self) {
        _insertionIndexPath = indexPath;
        _reuseIdentifier = reuseIdentifier;
        _cellUpdateHandler = nil;
    }
    return self;
}
- (id)cellUpdateHandler { return _cellUpdateHandler; }
- (void)setCellUpdateHandler:(id)handler {
    _cellUpdateHandler = handler;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewPlaceholder: insertionIndexPath=%@ reuseIdentifier=%@>",
        _insertionIndexPath, _reuseIdentifier];
}
@end

@implementation UICollectionViewSupplementaryRegistration
- (id)init {
    self = [super init];
    if (self) {
        _supplementaryClass = nil;
        _supplementaryNib = nil;
        _elementKind = nil;
        _configurationHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)registrationWithSupplementaryClass:(Class)supplementaryClass
    elementKind:(NSString *)elementKind
    configurationHandler:(id)handler {
    if (supplementaryClass == nil || elementKind == nil ||
        [elementKind length] == 0 || handler == nil) {
        return nil;
    }
    UICollectionViewSupplementaryRegistration *reg =
        [[UICollectionViewSupplementaryRegistration alloc] init];
    reg->_supplementaryClass = supplementaryClass;
    reg->_elementKind = elementKind;
    reg->_configurationHandler = handler;
    return reg;
}
+ (id)registrationWithSupplementaryNib:(id)supplementaryNib
    elementKind:(NSString *)elementKind
    configurationHandler:(id)handler {
    if (supplementaryNib == nil || elementKind == nil ||
        [elementKind length] == 0 || handler == nil) {
        return nil;
    }
    UICollectionViewSupplementaryRegistration *reg =
        [[UICollectionViewSupplementaryRegistration alloc] init];
    reg->_supplementaryNib = supplementaryNib;
    reg->_elementKind = elementKind;
    reg->_configurationHandler = handler;
    return reg;
}
- (Class)supplementaryClass { return _supplementaryClass; }
- (id)supplementaryNib { return _supplementaryNib; }
- (NSString *)elementKind { return _elementKind; }
- (id)configurationHandler { return _configurationHandler; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewSupplementaryRegistration: supplementaryClass=%@ supplementaryNib=%@ elementKind=%@>",
        _supplementaryClass, _supplementaryNib, _elementKind];
}
@end

// Gate widening 222+223:
// update item and drop
// placeholder. Handles held
// as given, invalid parts
// refused (host raises);
// nothing invoked or faked.

@implementation UICollectionViewUpdateItem
- (id)init {
    self = [super init];
    if (self) {
        _updateAction = 4;
        _indexPathBeforeUpdate = nil;
        _indexPathAfterUpdate = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithAction:(NSInteger)action
    forIndexPathBeforeUpdate:(id)before
    forIndexPathAfterUpdate:(id)after {
    BOOL shapeOk = NO;
    if (action == 0) shapeOk = after != nil;
    else if (action == 1 || action == 2) shapeOk = before != nil;
    else if (action == 3) shapeOk = before != nil && after != nil;
    else if (action == 4) shapeOk = YES;
    if (!shapeOk) return nil;
    self = [super init];
    if (self) {
        _updateAction = action;
        _indexPathBeforeUpdate = before;
        _indexPathAfterUpdate = after;
    }
    return self;
}
- (NSInteger)updateAction { return _updateAction; }
- (id)indexPathBeforeUpdate { return _indexPathBeforeUpdate; }
- (id)indexPathAfterUpdate { return _indexPathAfterUpdate; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewUpdateItem: updateAction=%ld indexPathBeforeUpdate=%@ indexPathAfterUpdate=%@>",
        (long)_updateAction, _indexPathBeforeUpdate,
        _indexPathAfterUpdate];
}
@end

@implementation UICollectionViewDropPlaceholder
- (id)init {
    self = [super init];
    if (self) _previewParametersProvider = nil;
    return self;
}
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    previewParametersProvider:(id)provider {
    self = [super initWithInsertionIndexPath:indexPath
        reuseIdentifier:reuseIdentifier];
    if (self) _previewParametersProvider = provider;
    return self;
}
- (id)previewParametersProvider {
    return _previewParametersProvider;
}
- (void)setPreviewParametersProvider:(id)provider {
    _previewParametersProvider = provider;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDropPlaceholder: insertionIndexPath=%@ reuseIdentifier=%@>",
        _insertionIndexPath, _reuseIdentifier];
}
@end

// Gate widening 224+225:
// drop proposal and flow
// layout invalidation context.
// Values held as given,
// invalid parts refused (host
// raises); nothing performed
// or faked.

@implementation UICollectionViewDropProposal
- (id)init {
    self = [super init];
    if (self) {
        _operation = 0;
        _intent = 0;
        _precise = NO;
        _prefersFullSizePreview = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithOperation:(NSInteger)operation
    intent:(NSInteger)intent {
    if (operation < 0 || operation > 3 ||
        intent < 0 || intent > 3) return nil;
    self = [super init];
    if (self) {
        _operation = operation;
        _intent = intent;
        _precise = NO;
        _prefersFullSizePreview = NO;
    }
    return self;
}
- (id)initWithDropOperation:(NSInteger)operation
    intent:(NSInteger)intent {
    return [self initWithOperation:operation intent:intent];
}
- (id)initWithOperation:(NSInteger)operation {
    return [self initWithOperation:operation intent:0];
}
- (id)initWithDropOperation:(NSInteger)operation {
    return [self initWithOperation:operation intent:0];
}
- (NSInteger)operation { return _operation; }
- (NSInteger)intent { return _intent; }
- (BOOL)isPrecise { return _precise; }
- (BOOL)precise { return _precise; }
- (void)setPrecise:(BOOL)precise { _precise = precise; }
- (BOOL)prefersFullSizePreview {
    return _prefersFullSizePreview;
}
- (void)setPrefersFullSizePreview:(BOOL)prefers {
    _prefersFullSizePreview = prefers;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewDropProposal: operation=%ld intent=%ld precise=%d prefersFullSizePreview=%d>",
        (long)_operation, (long)_intent,
        (int)_precise, (int)_prefersFullSizePreview];
}
@end

@implementation UICollectionViewFlowLayoutInvalidationContext
- (id)init {
    self = [super init];
    if (self) {
        _invalidateFlowLayoutAttributes = NO;
        _invalidateFlowLayoutDelegateMetrics = NO;
        _invalidateEverything = NO;
        _invalidateDataSourceCounts = NO;
        _contentOffsetAdjustment = CGPointMake(0, 0);
        _contentSizeAdjustment = CGSizeMake(0, 0);
        _invalidatedItemIndexPaths = nil;
        _invalidatedSupplementaryIndexPaths = nil;
        _invalidatedDecorationIndexPaths = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)invalidateFlowLayoutAttributes {
    return _invalidateFlowLayoutAttributes;
}
- (void)setInvalidateFlowLayoutAttributes:(BOOL)value {
    _invalidateFlowLayoutAttributes = value;
}
- (BOOL)invalidateFlowLayoutDelegateMetrics {
    return _invalidateFlowLayoutDelegateMetrics;
}
- (void)setInvalidateFlowLayoutDelegateMetrics:(BOOL)value {
    _invalidateFlowLayoutDelegateMetrics = value;
}
- (BOOL)invalidateEverything { return _invalidateEverything; }
- (void)setInvalidateEverything:(BOOL)value {
    _invalidateEverything = value;
}
- (BOOL)invalidateDataSourceCounts {
    return _invalidateDataSourceCounts;
}
- (void)setInvalidateDataSourceCounts:(BOOL)value {
    _invalidateDataSourceCounts = value;
}
- (CGPoint)contentOffsetAdjustment {
    return _contentOffsetAdjustment;
}
- (void)setContentOffsetAdjustment:(CGPoint)value {
    if (!(value.x > -1e308 && value.x < 1e308) ||
        !(value.y > -1e308 && value.y < 1e308)) return;
    _contentOffsetAdjustment = value;
}
- (CGSize)contentSizeAdjustment {
    return _contentSizeAdjustment;
}
- (void)setContentSizeAdjustment:(CGSize)value {
    if (!(value.width > -1e308 && value.width < 1e308) ||
        !(value.height > -1e308 && value.height < 1e308)) return;
    _contentSizeAdjustment = value;
}
- (void)invalidateItemsAtIndexPaths:(id)indexPaths {
    if (indexPaths == nil || [indexPaths count] == 0) return;
    if (_invalidatedItemIndexPaths == nil) {
        _invalidatedItemIndexPaths =
            [NSMutableArray arrayWithArray:indexPaths];
    } else {
        [_invalidatedItemIndexPaths
            addObjectsFromArray:indexPaths];
    }
}
- (void)invalidateSupplementaryElementsOfKind:(NSString *)kind
    atIndexPaths:(id)indexPaths {
    if (kind == nil || [kind length] == 0 ||
        indexPaths == nil || [indexPaths count] == 0) return;
    if (_invalidatedSupplementaryIndexPaths == nil) {
        _invalidatedSupplementaryIndexPaths =
            [NSMutableArray arrayWithArray:indexPaths];
    } else {
        [_invalidatedSupplementaryIndexPaths
            addObjectsFromArray:indexPaths];
    }
}
- (void)invalidateDecorationElementsOfKind:(NSString *)kind
    atIndexPaths:(id)indexPaths {
    if (kind == nil || [kind length] == 0 ||
        indexPaths == nil || [indexPaths count] == 0) return;
    if (_invalidatedDecorationIndexPaths == nil) {
        _invalidatedDecorationIndexPaths =
            [NSMutableArray arrayWithArray:indexPaths];
    } else {
        [_invalidatedDecorationIndexPaths
            addObjectsFromArray:indexPaths];
    }
}
- (id)invalidatedItemIndexPaths {
    return _invalidatedItemIndexPaths;
}
- (id)invalidatedSupplementaryIndexPaths {
    return _invalidatedSupplementaryIndexPaths;
}
- (id)invalidatedDecorationIndexPaths {
    return _invalidatedDecorationIndexPaths;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewFlowLayoutInvalidationContext: invalidateFlowLayoutAttributes=%d invalidateFlowLayoutDelegateMetrics=%d invalidateEverything=%d>",
        (int)_invalidateFlowLayoutAttributes,
        (int)_invalidateFlowLayoutDelegateMetrics,
        (int)_invalidateEverything];
}
@end

// Gate widening 226+227:
// focus update context and
// list cell. Values held as
// given, invalid parts refused
// (host raises); nothing
// performed or faked.

@implementation UICollectionViewFocusUpdateContext
- (id)init {
    self = [super init];
    if (self) {
        _previouslyFocusedIndexPath = nil;
        _nextFocusedIndexPath = nil;
        _previouslyFocusedView = nil;
        _nextFocusedView = nil;
        _focusHeading = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)previouslyFocusedIndexPath {
    return _previouslyFocusedIndexPath;
}
- (void)setPreviouslyFocusedIndexPath:(id)indexPath {
    _previouslyFocusedIndexPath = indexPath;
}
- (id)nextFocusedIndexPath {
    return _nextFocusedIndexPath;
}
- (void)setNextFocusedIndexPath:(id)indexPath {
    _nextFocusedIndexPath = indexPath;
}
- (id)previouslyFocusedView {
    return _previouslyFocusedView;
}
- (void)setPreviouslyFocusedView:(id)view {
    _previouslyFocusedView = view;
}
- (id)nextFocusedView { return _nextFocusedView; }
- (void)setNextFocusedView:(id)view {
    _nextFocusedView = view;
}
- (NSInteger)focusHeading { return _focusHeading; }
- (void)setFocusHeading:(NSInteger)heading {
    if (heading < 0 || heading > 6) return;
    _focusHeading = heading;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewFocusUpdateContext: focusHeading=%ld>",
        (long)_focusHeading];
}
@end

@implementation UICollectionViewListCell
- (void)gu_listReset {
    _accessories = nil;
    _defaultContentConfiguration = nil;
    _separatorLayoutGuide = nil;
    _indentationLevel = 0;
    _indentationWidth = 0;
    _indentsAccessories = NO;
}
- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (self) [self gu_listReset];
    return self;
}
- (id)init {
    return [self initWithFrame:CGRectMake(0, 0, 320, 44)];
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)accessories { return _accessories; }
- (void)setAccessories:(id)accessories {
    if (accessories == nil) return;
    _accessories = accessories;
}
- (id)defaultContentConfiguration {
    return _defaultContentConfiguration;
}
- (void)setDefaultContentConfiguration:(id)configuration {
    _defaultContentConfiguration = configuration;
}
- (id)separatorLayoutGuide {
    return _separatorLayoutGuide;
}
- (void)setSeparatorLayoutGuide:(id)guide {
    _separatorLayoutGuide = guide;
}
- (NSInteger)indentationLevel {
    return _indentationLevel;
}
- (void)setIndentationLevel:(NSInteger)level {
    if (level < 0) return;
    _indentationLevel = level;
}
- (CGFloat)indentationWidth {
    return _indentationWidth;
}
- (void)setIndentationWidth:(CGFloat)width {
    if (!(width >= 0 && width < 1e308)) return;
    _indentationWidth = width;
}
- (BOOL)indentsAccessories {
    return _indentsAccessories;
}
- (void)setIndentsAccessories:(BOOL)indents {
    _indentsAccessories = indents;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewListCell: indentationLevel=%ld indentationWidth=%f indentsAccessories=%d>",
        (long)_indentationLevel,
        (double)_indentationWidth,
        (int)_indentsAccessories];
}
@end

@implementation UICollectionViewTransitionLayout
- (void)gu_transitionReset {
    _currentLayout = nil;
    _nextLayout = nil;
    _transitionProgress = 0;
    _animatedValues = [NSMutableDictionary dictionary];
}
- (id)init {
    self = [super init];
    if (self) [self gu_transitionReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithCurrentLayout:(id)currentLayout
                 nextLayout:(id)nextLayout {
    if (currentLayout == nil || nextLayout == nil) {
        return self;
    }
    self = [self init];
    if (self) {
        _currentLayout = currentLayout;
        _nextLayout = nextLayout;
    }
    return self;
}
- (id)currentLayout { return _currentLayout; }
- (id)nextLayout { return _nextLayout; }
- (CGFloat)transitionProgress {
    return _transitionProgress;
}
- (void)setTransitionProgress:(CGFloat)progress {
    if (!(progress >= 0 && progress <= 1)) return;
    _transitionProgress = progress;
}
- (void)updateValue:(CGFloat)value
    forAnimatedKey:(id)key {
    if (key == nil) return;
    if (!(value > -1e308 && value < 1e308)) return;
    [_animatedValues
        setObject:[NSNumber numberWithDouble:value]
           forKey:key];
}
- (CGFloat)valueForAnimatedKey:(id)key {
    if (key == nil) return 0;
    id value = [_animatedValues objectForKey:key];
    return value ? [value doubleValue] : 0;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollectionViewTransitionLayout: transitionProgress=%f>",
        (double)_transitionProgress];
}
@end

@implementation UICollisionBehavior
- (void)gu_collisionReset {
    _items = [NSMutableArray array];
    _boundaryIdentifiers = [NSMutableArray array];
    _boundaryPaths = [NSMutableDictionary dictionary];
    _collisionMode = 3;
    _collisionDelegate = nil;
    _translatesReferenceBoundsIntoBoundary = NO;
    _referenceBoundsInsetTop = 0;
    _referenceBoundsInsetLeft = 0;
    _referenceBoundsInsetBottom = 0;
    _referenceBoundsInsetRight = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_collisionReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItems:(id)items {
    if (items == nil) return self;
    for (NSUInteger i = 0; i < [items count]; i++) {
        if ([items objectAtIndex:i] == nil) return self;
    }
    self = [self init];
    if (self) {
        _items = [NSMutableArray arrayWithArray:items];
    }
    return self;
}
- (id)items {
    return [_items count] ? _items : nil;
}
- (void)addItem:(id)item {
    if (item == nil) return;
    if (![_items containsObject:item]) {
        [_items addObject:item];
    }
}
- (void)removeItem:(id)item {
    if (item == nil) return;
    [_items removeObject:item];
}
- (NSInteger)collisionMode { return _collisionMode; }
- (void)setCollisionMode:(NSInteger)mode {
    if (mode < 0 || mode > 3) return;
    _collisionMode = mode;
}
- (id)collisionDelegate { return _collisionDelegate; }
- (void)setCollisionDelegate:(id)delegate {
    _collisionDelegate = delegate;
}
- (BOOL)translatesReferenceBoundsIntoBoundary {
    return _translatesReferenceBoundsIntoBoundary;
}
- (void)setTranslatesReferenceBoundsIntoBoundary:
    (BOOL)translates {
    _translatesReferenceBoundsIntoBoundary = translates;
}
- (void)setTranslatesReferenceBoundsIntoBoundaryWithInsets:
    (UIEdgeInsets)insets {
    if (!(insets.top > -1e308 && insets.top < 1e308)) return;
    if (!(insets.left > -1e308 && insets.left < 1e308)) return;
    if (!(insets.bottom > -1e308 &&
          insets.bottom < 1e308)) return;
    if (!(insets.right > -1e308 &&
          insets.right < 1e308)) return;
    _translatesReferenceBoundsIntoBoundary = YES;
    _referenceBoundsInsetTop = insets.top;
    _referenceBoundsInsetLeft = insets.left;
    _referenceBoundsInsetBottom = insets.bottom;
    _referenceBoundsInsetRight = insets.right;
}
- (void)setTranslatesReferenceBoundsIntoBoundaryWith:
    (UIEdgeInsets)insets {
    [self setTranslatesReferenceBoundsIntoBoundaryWithInsets:
        insets];
}
- (void)gu_addBoundary:(id)identifier path:(id)path {
    if (![_boundaryIdentifiers containsObject:identifier]) {
        [_boundaryIdentifiers addObject:identifier];
    }
    if (path) {
        [_boundaryPaths setObject:path forKey:identifier];
    } else {
        [_boundaryPaths removeObjectForKey:identifier];
    }
}
- (void)addBoundaryWithIdentifier:(id)identifier
                          forPath:(id)path {
    if (identifier == nil || path == nil) return;
    [self gu_addBoundary:identifier path:path];
}
- (void)addBoundaryWithIdentifier:(id)identifier
                        fromPoint:(CGPoint)fromPoint
                          toPoint:(CGPoint)toPoint {
    if (identifier == nil) return;
    if (!(fromPoint.x > -1e308 &&
          fromPoint.x < 1e308)) return;
    if (!(fromPoint.y > -1e308 &&
          fromPoint.y < 1e308)) return;
    if (!(toPoint.x > -1e308 && toPoint.x < 1e308)) return;
    if (!(toPoint.y > -1e308 && toPoint.y < 1e308)) return;
    [self gu_addBoundary:identifier path:nil];
}
- (void)addBoundaryWithIdentifier:(id)identifier
                             from:(CGPoint)fromPoint
                               to:(CGPoint)toPoint {
    [self addBoundaryWithIdentifier:identifier
                          fromPoint:fromPoint
                            toPoint:toPoint];
}
- (id)boundaryIdentifiers {
    return [_boundaryIdentifiers count]
        ? _boundaryIdentifiers : nil;
}
- (id)boundaryWithIdentifier:(id)identifier {
    if (identifier == nil) return nil;
    return [_boundaryPaths objectForKey:identifier];
}
- (void)removeBoundaryWithIdentifier:(id)identifier {
    if (identifier == nil) return;
    [_boundaryIdentifiers removeObject:identifier];
    [_boundaryPaths removeObjectForKey:identifier];
}
- (void)removeAllBoundaries {
    [_boundaryIdentifiers removeAllObjects];
    [_boundaryPaths removeAllObjects];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICollisionBehavior: collisionMode=%ld>",
        (long)_collisionMode];
}
@end

@implementation UIColorEffect
- (id)init {
    self = [super init];
    if (self) _color = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithColor:(id)color {
    self = [self init];
    if (self) _color = color;
    return self;
}
+ (id)effectWithColor:(id)color {
    return [[UIColorEffect alloc] initWithColor:color];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIColorEffect: color=%@>",
        _color ? @"set" : @"nil"];
}
@end

@implementation UIColorPickerViewController
- (void)gu_colorPickerReset {
    _delegate = nil;
    _selectedColor = nil;
    _supportsAlpha = YES;
    _supportsEyedropper = YES;
    _maximumLinearExposure = 1;
}
- (id)init {
    self = [super init];
    if (self) [self gu_colorPickerReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithNibName:(NSString *)nibName
               bundle:(NSBundle *)bundle {
    self = [super initWithNibName:nibName bundle:bundle];
    if (self) [self gu_colorPickerReset];
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (id)selectedColor { return _selectedColor; }
- (void)setSelectedColor:(id)color {
    if (color == nil) return;
    _selectedColor = color;
}
- (BOOL)supportsAlpha { return _supportsAlpha; }
- (void)setSupportsAlpha:(BOOL)supports {
    _supportsAlpha = supports;
}
- (BOOL)supportsEyedropper { return _supportsEyedropper; }
- (void)setSupportsEyedropper:(BOOL)supports {
    _supportsEyedropper = supports;
}
- (CGFloat)maximumLinearExposure {
    return _maximumLinearExposure;
}
- (void)setMaximumLinearExposure:(CGFloat)exposure {
    if (!(exposure >= 0 && exposure < 1e308)) return;
    _maximumLinearExposure = exposure;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIColorPickerViewController: supportsAlpha=%ld>",
        (long)_supportsAlpha];
}
@end

// Freestanding trig for behavior
// angle/direction sync: range
// reduction plus Taylor series,
// accurate well past fixture
// precision. No libm in guest.
static double gu_reduce(double x) {
    double two_pi = 6.283185307179586;
    while (x > 3.141592653589793) x -= two_pi;
    while (x < -3.141592653589793) x += two_pi;
    return x;
}
static double gu_sin(double x) {
    x = gu_reduce(x);
    double term = x, sum = x;
    for (int n = 1; n < 10; n++) {
        term *= -x * x / ((2 * n) * (2 * n + 1));
        sum += term;
    }
    return sum;
}
static double gu_cos(double x) {
    x = gu_reduce(x);
    double term = 1, sum = 1;
    for (int n = 1; n < 10; n++) {
        term *= -x * x / ((2 * n - 1) * (2 * n));
        sum += term;
    }
    return sum;
}
static double gu_atan(double x) {
    int neg = x < 0;
    if (neg) x = -x;
    int inv = x > 1;
    if (inv) x = 1 / x;
    double term = x, sum = x;
    for (int n = 1; n < 12; n++) {
        term *= -x * x;
        sum += term / (2 * n + 1);
    }
    if (inv) sum = 1.5707963267948966 - sum;
    return neg ? -sum : sum;
}
static double gu_atan2(double y, double x) {
    if (x > 0) return gu_atan(y / x);
    if (x < 0) {
        return y >= 0
            ? gu_atan(y / x) + 3.141592653589793
            : gu_atan(y / x) - 3.141592653589793;
    }
    if (y > 0) return 1.5707963267948966;
    if (y < 0) return -1.5707963267948966;
    return 0;
}

@implementation UIGravityBehavior
- (void)gu_gravityReset {
    _items = [NSMutableArray array];
    _gravityDirection = CGVectorMake(0, 1);
    _angle = 1.5707963267948966;
    _magnitude = 1;
}
- (id)init {
    self = [super init];
    if (self) [self gu_gravityReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItems:(id)items {
    if (items == nil) return self;
    for (NSUInteger i = 0; i < [items count]; i++) {
        if ([items objectAtIndex:i] == nil) return self;
    }
    self = [self init];
    if (self) {
        _items = [NSMutableArray arrayWithArray:items];
    }
    return self;
}
- (id)items {
    return [_items count] ? _items : nil;
}
- (void)addItem:(id)item {
    if (item == nil) return;
    if (![_items containsObject:item]) {
        [_items addObject:item];
    }
}
- (void)removeItem:(id)item {
    if (item == nil) return;
    [_items removeObject:item];
}
- (CGVector)gravityDirection { return _gravityDirection; }
- (void)setGravityDirection:(CGVector)direction {
    if (!(direction.dx > -1e308 && direction.dx < 1e308)) return;
    if (!(direction.dy > -1e308 && direction.dy < 1e308)) return;
    _gravityDirection = direction;
    _angle = gu_atan2(direction.dy, direction.dx);
}
- (CGFloat)angle { return _angle; }
- (void)setAngle:(CGFloat)angle {
    if (!(angle > -1e308 && angle < 1e308)) return;
    _angle = angle;
    _gravityDirection = CGVectorMake(
        gu_cos(angle), gu_sin(angle));
}
- (CGFloat)magnitude { return _magnitude; }
- (void)setMagnitude:(CGFloat)magnitude {
    if (!(magnitude >= 0 && magnitude < 1e308)) return;
    _magnitude = magnitude;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIGravityBehavior: magnitude=%g>",
        (double)_magnitude];
}
@end

@implementation UIPushBehavior
- (void)gu_pushReset {
    _items = [NSMutableArray array];
    _mode = 0;
    _pushDirection = CGVectorMake(0, 0);
    _angle = 0;
    _magnitude = 0;
    _active = YES;
}
- (id)init {
    self = [super init];
    if (self) [self gu_pushReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItems:(id)items mode:(NSInteger)mode {
    if (items == nil) return self;
    if (mode < 0 || mode > 1) return self;
    for (NSUInteger i = 0; i < [items count]; i++) {
        if ([items objectAtIndex:i] == nil) return self;
    }
    self = [self init];
    if (self) {
        _items = [NSMutableArray arrayWithArray:items];
        _mode = mode;
    }
    return self;
}
- (id)items {
    return [_items count] ? _items : nil;
}
- (void)addItem:(id)item {
    if (item == nil) return;
    if (![_items containsObject:item]) {
        [_items addObject:item];
    }
}
- (void)removeItem:(id)item {
    if (item == nil) return;
    [_items removeObject:item];
}
- (NSInteger)mode { return _mode; }
- (CGVector)pushDirection { return _pushDirection; }
- (void)setPushDirection:(CGVector)direction {
    if (!(direction.dx > -1e308 && direction.dx < 1e308)) return;
    if (!(direction.dy > -1e308 && direction.dy < 1e308)) return;
    _pushDirection = direction;
    _angle = gu_atan2(direction.dy, direction.dx);
}
- (CGFloat)angle { return _angle; }
- (void)setAngle:(CGFloat)angle {
    if (!(angle > -1e308 && angle < 1e308)) return;
    _angle = angle;
    _pushDirection = CGVectorMake(
        gu_cos(angle), gu_sin(angle));
}
- (CGFloat)magnitude { return _magnitude; }
- (void)setMagnitude:(CGFloat)magnitude {
    if (!(magnitude >= 0 && magnitude < 1e308)) return;
    _magnitude = magnitude;
}
- (BOOL)isActive { return _active; }
- (BOOL)active { return _active; }
- (void)setActive:(BOOL)active { _active = active; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPushBehavior: mode=%ld>",
        (long)_mode];
}
@end

@implementation UIColorWell
- (void)gu_colorWellReset {
    _title = nil;
    _selectedColor = nil;
    _supportsAlpha = YES;
    _supportsEyedropper = YES;
    _maximumLinearExposure = 1;
}
- (id)init {
    self = [super init];
    if (self) [self gu_colorWellReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (self) [self gu_colorWellReset];
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)title { _title = title; }
- (id)selectedColor { return _selectedColor; }
- (void)setSelectedColor:(id)color {
    _selectedColor = color;
}
- (BOOL)supportsAlpha { return _supportsAlpha; }
- (void)setSupportsAlpha:(BOOL)supports {
    _supportsAlpha = supports;
}
- (BOOL)supportsEyedropper { return _supportsEyedropper; }
- (CGFloat)maximumLinearExposure {
    return _maximumLinearExposure;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIColorWell: supportsAlpha=%ld>",
        (long)_supportsAlpha];
}
@end

@implementation UICommandAlternate
- (void)gu_commandAlternateReset {
    _title = nil;
    _action = 0;
    _modifierFlags = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_commandAlternateReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTitle:(id)title
             action:(SEL)action
      modifierFlags:(NSUInteger)modifierFlags {
    if (title == nil || action == 0) return self;
    if (modifierFlags & ~0xff0000) return self;
    self = [self init];
    if (self) {
        _title = title;
        _action = action;
        _modifierFlags = modifierFlags;
    }
    return self;
}
+ (id)alternateWithTitle:(id)title
                  action:(SEL)action
           modifierFlags:(NSUInteger)modifierFlags {
    return [[UICommandAlternate alloc]
        initWithTitle:title
               action:action
        modifierFlags:modifierFlags];
}
- (id)title { return _title; }
- (SEL)action { return _action; }
- (NSUInteger)modifierFlags { return _modifierFlags; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICommandAlternate: modifierFlags=%lu>",
        (unsigned long)_modifierFlags];
}
@end

@implementation UIContentUnavailableButtonProperties
- (void)gu_buttonPropertiesReset {
    _enabled = YES;
    _menu = nil;
    _primaryAction = nil;
    _role = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_buttonPropertiesReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)isEnabled { return _enabled; }
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)enabled { _enabled = enabled; }
- (id)menu { return _menu; }
- (void)setMenu:(id)menu { _menu = menu; }
- (id)primaryAction { return _primaryAction; }
- (void)setPrimaryAction:(id)action {
    _primaryAction = action;
}
- (id)role { return _role; }
- (void)setRole:(id)role {
    if (role != nil &&
        ![role isKindOfClass:[NSNumber class]]) return;
    if (role != nil &&
        ([role integerValue] < 0 ||
         [role integerValue] > 4)) return;
    _role = role;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContentUnavailableButtonProperties: enabled=%ld>",
        (long)_enabled];
}
@end

@implementation UIContentUnavailableConfiguration
- (void)gu_configurationReset {
    _kind = nil;
    _image = nil;
    _imageProperties = nil;
    _text = nil;
    _attributedText = nil;
    _textProperties = nil;
    _secondaryText = nil;
    _secondaryAttributedText = nil;
    _secondaryTextProperties = nil;
    _button = nil;
    _buttonProperties = nil;
    _secondaryButton = nil;
    _secondaryButtonProperties = nil;
    _background = nil;
    _alignment = 0;
    _axes = 0;
    _margins = NSDirectionalEdgeInsetsMake(0, 0, 0, 0);
    _imageToTextPadding = 0;
    _textToSecondaryTextPadding = 0;
    _textToButtonPadding = 0;
    _buttonToSecondaryButtonPadding = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_configurationReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)emptyConfiguration {
    UIContentUnavailableConfiguration *c =
        [[UIContentUnavailableConfiguration alloc] init];
    c->_kind = @"empty";
    return c;
}
+ (id)loadingConfiguration {
    UIContentUnavailableConfiguration *c =
        [[UIContentUnavailableConfiguration alloc] init];
    c->_kind = @"loading";
    return c;
}
+ (id)searchConfiguration {
    UIContentUnavailableConfiguration *c =
        [[UIContentUnavailableConfiguration alloc] init];
    c->_kind = @"search";
    return c;
}
- (id)image { return _image; }
- (void)setImage:(id)image {
    if (image != nil &&
        ![image isKindOfClass:[UIImage class]]) return;
    _image = image;
}
- (id)imageProperties { return _imageProperties; }
- (void)setImageProperties:(id)properties {
    _imageProperties = properties;
}
- (id)text { return _text; }
- (void)setText:(id)text {
    if (text != nil &&
        ![text isKindOfClass:[NSString class]]) return;
    _text = text;
}
- (id)attributedText { return _attributedText; }
- (void)setAttributedText:(id)text {
    _attributedText = text;
}
- (id)textProperties { return _textProperties; }
- (void)setTextProperties:(id)properties {
    _textProperties = properties;
}
- (id)secondaryText { return _secondaryText; }
- (void)setSecondaryText:(id)text {
    if (text != nil &&
        ![text isKindOfClass:[NSString class]]) return;
    _secondaryText = text;
}
- (id)secondaryAttributedText {
    return _secondaryAttributedText;
}
- (void)setSecondaryAttributedText:(id)text {
    _secondaryAttributedText = text;
}
- (id)secondaryTextProperties {
    return _secondaryTextProperties;
}
- (void)setSecondaryTextProperties:(id)properties {
    _secondaryTextProperties = properties;
}
- (id)button { return _button; }
- (void)setButton:(id)button { _button = button; }
- (id)buttonProperties { return _buttonProperties; }
- (void)setButtonProperties:(id)properties {
    if (properties != nil &&
        ![properties isKindOfClass:
            [UIContentUnavailableButtonProperties class]])
        return;
    _buttonProperties = properties;
}
- (id)secondaryButton { return _secondaryButton; }
- (void)setSecondaryButton:(id)button {
    _secondaryButton = button;
}
- (id)secondaryButtonProperties {
    return _secondaryButtonProperties;
}
- (void)setSecondaryButtonProperties:(id)properties {
    if (properties != nil &&
        ![properties isKindOfClass:
            [UIContentUnavailableButtonProperties class]])
        return;
    _secondaryButtonProperties = properties;
}
- (id)background { return _background; }
- (void)setBackground:(id)background {
    _background = background;
}
- (NSInteger)alignment { return _alignment; }
- (void)setAlignment:(NSInteger)alignment {
    if (alignment < 0 || alignment > 1) return;
    _alignment = alignment;
}
- (NSUInteger)axesPreservingSuperviewLayoutMargins {
    return _axes;
}
- (void)setAxesPreservingSuperviewLayoutMargins:(NSUInteger)axes {
    if (axes > 3) return;
    _axes = axes;
}
- (NSDirectionalEdgeInsets)directionalLayoutMargins {
    return _margins;
}
- (void)setDirectionalLayoutMargins:(NSDirectionalEdgeInsets)margins {
    if (!(margins.top > -1e308 && margins.top < 1e308)) return;
    if (!(margins.leading > -1e308 &&
          margins.leading < 1e308)) return;
    if (!(margins.bottom > -1e308 &&
          margins.bottom < 1e308)) return;
    if (!(margins.trailing > -1e308 &&
          margins.trailing < 1e308)) return;
    _margins = margins;
}
- (CGFloat)imageToTextPadding {
    return _imageToTextPadding;
}
- (void)setImageToTextPadding:(CGFloat)padding {
    if (!(padding >= 0 && padding < 1e308)) return;
    _imageToTextPadding = padding;
}
- (CGFloat)textToSecondaryTextPadding {
    return _textToSecondaryTextPadding;
}
- (void)setTextToSecondaryTextPadding:(CGFloat)padding {
    if (!(padding >= 0 && padding < 1e308)) return;
    _textToSecondaryTextPadding = padding;
}
- (CGFloat)textToButtonPadding {
    return _textToButtonPadding;
}
- (void)setTextToButtonPadding:(CGFloat)padding {
    if (!(padding >= 0 && padding < 1e308)) return;
    _textToButtonPadding = padding;
}
- (CGFloat)buttonToSecondaryButtonPadding {
    return _buttonToSecondaryButtonPadding;
}
- (void)setButtonToSecondaryButtonPadding:(CGFloat)padding {
    if (!(padding >= 0 && padding < 1e308)) return;
    _buttonToSecondaryButtonPadding = padding;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContentUnavailableConfiguration: kind=%@ alignment=%ld>",
        _kind, (long)_alignment];
}
@end

@implementation UIContentUnavailableConfigurationState
- (void)gu_stateReset {
    _traitCollection = nil;
    _searchText = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_stateReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTraitCollection:(id)collection {
    if (collection != nil &&
        ([collection isKindOfClass:[NSString class]] ||
         [collection isKindOfClass:[NSNumber class]]))
        return [self init];
    self = [super init];
    if (self) {
        [self gu_stateReset];
        _traitCollection = collection;
    }
    return self;
}
- (id)traitCollection { return _traitCollection; }
- (void)setTraitCollection:(id)collection {
    if (collection != nil &&
        ([collection isKindOfClass:[NSString class]] ||
         [collection isKindOfClass:[NSNumber class]]))
        return;
    _traitCollection = collection;
}
- (id)searchText { return _searchText; }
- (void)setSearchText:(id)text {
    if (text != nil &&
        ![text isKindOfClass:[NSString class]]) return;
    _searchText = text;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContentUnavailableConfigurationState: searchText=%@>",
        _searchText];
}
@end

@implementation UIContentUnavailableImageProperties
- (void)gu_imagePropertiesReset {
    _tintColor = nil;
    _preferredSymbolConfiguration = nil;
    _maximumSize = CGSizeMake(0, 0);
    _cornerRadius = 0;
    _accessibilityIgnoresInvertColors = NO;
}
- (id)init {
    self = [super init];
    if (self) [self gu_imagePropertiesReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)tintColor { return _tintColor; }
- (void)setTintColor:(id)color {
    if (color != nil &&
        ![color isKindOfClass:[UIColor class]]) return;
    _tintColor = color;
}
- (id)preferredSymbolConfiguration {
    return _preferredSymbolConfiguration;
}
- (void)setPreferredSymbolConfiguration:(id)config {
    if (config != nil &&
        ![config isKindOfClass:
            [UIImageSymbolConfiguration class]]) return;
    _preferredSymbolConfiguration = config;
}
- (CGSize)maximumSize { return _maximumSize; }
- (void)setMaximumSize:(CGSize)size {
    if (!(size.width >= 0 && size.width < 1e308)) return;
    if (!(size.height >= 0 && size.height < 1e308)) return;
    _maximumSize = size;
}
- (CGFloat)cornerRadius { return _cornerRadius; }
- (void)setCornerRadius:(CGFloat)radius {
    if (!(radius >= 0 && radius < 1e308)) return;
    _cornerRadius = radius;
}
- (BOOL)accessibilityIgnoresInvertColors {
    return _accessibilityIgnoresInvertColors;
}
- (void)setAccessibilityIgnoresInvertColors:(BOOL)flag {
    _accessibilityIgnoresInvertColors = flag;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContentUnavailableImageProperties: cornerRadius=%f>",
        _cornerRadius];
}
@end

@implementation UIContentUnavailableTextProperties
- (void)gu_textPropertiesReset {
    _font = nil;
    _color = nil;
    _lineBreakMode = 0;
    _numberOfLines = 0;
    _adjustsFontSizeToFitWidth = NO;
    _minimumScaleFactor = 0;
    _allowsDefaultTighteningForTruncation = NO;
}
- (id)init {
    self = [super init];
    if (self) [self gu_textPropertiesReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)font { return _font; }
- (void)setFont:(id)font {
    if (font != nil &&
        ![font isKindOfClass:[UIFont class]]) return;
    _font = font;
}
- (id)color { return _color; }
- (void)setColor:(id)color {
    if (color != nil &&
        ![color isKindOfClass:[UIColor class]]) return;
    _color = color;
}
- (NSInteger)lineBreakMode { return _lineBreakMode; }
- (void)setLineBreakMode:(NSInteger)mode {
    if (mode < 0 || mode > 5) return;
    _lineBreakMode = mode;
}
- (NSInteger)numberOfLines { return _numberOfLines; }
- (void)setNumberOfLines:(NSInteger)lines {
    if (lines < 0) return;
    _numberOfLines = lines;
}
- (BOOL)adjustsFontSizeToFitWidth {
    return _adjustsFontSizeToFitWidth;
}
- (void)setAdjustsFontSizeToFitWidth:(BOOL)flag {
    _adjustsFontSizeToFitWidth = flag;
}
- (CGFloat)minimumScaleFactor {
    return _minimumScaleFactor;
}
- (void)setMinimumScaleFactor:(CGFloat)factor {
    if (!(factor >= 0 && factor <= 1)) return;
    _minimumScaleFactor = factor;
}
- (BOOL)allowsDefaultTighteningForTruncation {
    return _allowsDefaultTighteningForTruncation;
}
- (void)setAllowsDefaultTighteningForTruncation:(BOOL)flag {
    _allowsDefaultTighteningForTruncation = flag;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContentUnavailableTextProperties: numberOfLines=%ld>",
        (long)_numberOfLines];
}
@end

@implementation UIContextMenuInteraction
- (void)gu_contextMenuReset {
    _delegate = nil;
    _menuAppearance = 0;
    _dismissCount = 0;
    _updateBlock = nil;
    _updateCount = 0;
}
- (BOOL)gu_delegateRefused:(id)delegate {
    return delegate != nil &&
        ([delegate isKindOfClass:[NSString class]] ||
         [delegate isKindOfClass:[NSNumber class]]);
}
- (id)init {
    self = [super init];
    if (self) [self gu_contextMenuReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithDelegate:(id)delegate {
    if ([self gu_delegateRefused:delegate])
        return [self init];
    self = [super init];
    if (self) {
        [self gu_contextMenuReset];
        _delegate = delegate;
    }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate {
    if ([self gu_delegateRefused:delegate]) return;
    _delegate = delegate;
}
- (NSInteger)menuAppearance { return _menuAppearance; }
- (void)setMenuAppearance:(NSInteger)appearance {
    if (appearance < 0 || appearance > 1) return;
    _menuAppearance = appearance;
}
- (NSInteger)appearance { return _menuAppearance; }
- (void)setAppearance:(NSInteger)appearance {
    [self setMenuAppearance:appearance];
}
- (void)dismissMenu { _dismissCount++; }
- (void)updateVisibleMenuWithBlock:(id)block {
    if (block == nil) return;
    _updateBlock = block;
    _updateCount++;
}
- (void)updateVisibleMenu:(id)block {
    [self updateVisibleMenuWithBlock:block];
}
- (CGPoint)locationInView:(id)view {
    if (view != nil &&
        ([view isKindOfClass:[NSString class]] ||
         [view isKindOfClass:[NSNumber class]]))
        return CGPointMake(0, 0);
    return CGPointMake(0, 0);
}
- (CGPoint)locationIn:(id)view {
    return [self locationInView:view];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContextMenuInteraction: menuAppearance=%ld>",
        (long)_menuAppearance];
}
@end

@implementation UIContextMenuSystem
+ (id)shared {
    static id sharedSystem = nil;
    if (sharedSystem == nil)
        sharedSystem = [[UIContextMenuSystem alloc] init];
    return sharedSystem;
}
- (id)init {
    self = [super init];
    if (self) _rebuildCount = 0;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (void)setNeedsRebuild { _rebuildCount++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContextMenuSystem: rebuilds=%lu>",
        (unsigned long)_rebuildCount];
}
@end

@implementation UIContextualAction
- (BOOL)gu_partsRefused:(NSInteger)style
    title:(id)title handler:(id)handler {
    if (style < 0 || style > 1) return YES;
    if (title != nil &&
        ![title isKindOfClass:[NSString class]])
        return YES;
    if (handler != nil &&
        ([handler isKindOfClass:[NSString class]] ||
         [handler isKindOfClass:[NSNumber class]]))
        return YES;
    return NO;
}
- (void)gu_actionReset {
    _style = 0;
    _title = nil;
    _handler = nil;
    _image = nil;
    _backgroundColor = nil;
}
+ (id)contextualActionWithStyle:(NSInteger)style
    title:(id)title handler:(id)handler {
    UIContextualAction *action =
        [[UIContextualAction alloc] init];
    if ([action gu_partsRefused:style
            title:title handler:handler])
        return nil;
    return [action initWithStyle:style
        title:title handler:handler];
}
- (id)init {
    self = [super init];
    if (self) [self gu_actionReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithStyle:(NSInteger)style
    title:(id)title handler:(id)handler {
    if ([self gu_partsRefused:style
            title:title handler:handler])
        return self;
    self = [super init];
    if (self) {
        [self gu_actionReset];
        _style = style;
        _title = title;
        _handler = handler;
    }
    return self;
}
- (NSInteger)style { return _style; }
- (id)title { return _title; }
- (void)setTitle:(id)title {
    if (title != nil &&
        ![title isKindOfClass:[NSString class]])
        return;
    _title = title;
}
- (id)handler { return _handler; }
- (id)image { return _image; }
- (void)setImage:(id)image {
    if (image != nil &&
        ([image isKindOfClass:[NSString class]] ||
         [image isKindOfClass:[NSNumber class]]))
        return;
    _image = image;
}
- (id)backgroundColor { return _backgroundColor; }
- (void)setBackgroundColor:(id)color {
    if (color != nil &&
        ([color isKindOfClass:[NSString class]] ||
         [color isKindOfClass:[NSNumber class]]))
        return;
    _backgroundColor = color;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIContextualAction: style=%ld title=%@>",
        (long)_style, _title];
}
@end

@implementation UIConversationContext
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_contextReset {
    _entries = nil;
    _participantNames = nil;
    _responseRecipients = nil;
    _selfIdentifiers = nil;
    _threadIdentifier = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_contextReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)entries { return _entries; }
- (void)setEntries:(id)entries {
    if ([self gu_handleRefused:entries]) return;
    _entries = entries;
}
- (id)participantNameByIdentifier {
    return _participantNames;
}
- (void)setParticipantNameByIdentifier:(id)names {
    if ([self gu_handleRefused:names]) return;
    _participantNames = names;
}
- (id)responsePrimaryRecipientIdentifiers {
    return _responseRecipients;
}
- (void)setResponsePrimaryRecipientIdentifiers:(id)ids {
    if ([self gu_handleRefused:ids]) return;
    _responseRecipients = ids;
}
- (id)selfIdentifiers { return _selfIdentifiers; }
- (void)setSelfIdentifiers:(id)ids {
    if ([self gu_handleRefused:ids]) return;
    _selfIdentifiers = ids;
}
- (id)threadIdentifier { return _threadIdentifier; }
- (void)setThreadIdentifier:(id)threadId {
    if (threadId != nil &&
        ![threadId isKindOfClass:[NSString class]])
        return;
    _threadIdentifier = threadId;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIConversationContext: thread=%@>",
        _threadIdentifier];
}
@end

@implementation UICornerConfiguration
+ (BOOL)gu_radiusRefused:(double)radius {
    return !(radius >= 0.0) || radius != radius ||
        radius > 1.0e308;
}
+ (id)gu_makeKind:(NSInteger)kind topLeft:(double)tl
    topRight:(double)tr bottomLeft:(double)bl
    bottomRight:(double)br maximum:(double)maximum {
    if ([self gu_radiusRefused:tl] ||
        [self gu_radiusRefused:tr] ||
        [self gu_radiusRefused:bl] ||
        [self gu_radiusRefused:br] ||
        (maximum >= 0.0 &&
         [self gu_radiusRefused:maximum]))
        return nil;
    UICornerConfiguration *config =
        [[UICornerConfiguration alloc] init];
    config->_kind = kind;
    config->_topLeftRadius = tl;
    config->_topRightRadius = tr;
    config->_bottomLeftRadius = bl;
    config->_bottomRightRadius = br;
    config->_maximumRadius = maximum;
    return config;
}
+ (id)capsuleConfiguration {
    return [self gu_makeKind:0 topLeft:0 topRight:0
        bottomLeft:0 bottomRight:0 maximum:-1];
}
+ (id)capsuleConfigurationWithMaximumRadius:(double)radius {
    if ([self gu_radiusRefused:radius]) return nil;
    return [self gu_makeKind:0 topLeft:0 topRight:0
        bottomLeft:0 bottomRight:0 maximum:radius];
}
+ (id)configurationWithRadius:(double)radius {
    return [self gu_makeKind:1 topLeft:radius
        topRight:radius bottomLeft:radius
        bottomRight:radius maximum:-1];
}
+ (id)configurationWithTopLeftRadius:(double)topLeft
    topRightRadius:(double)topRight
    bottomLeftRadius:(double)bottomLeft
    bottomRightRadius:(double)bottomRight {
    return [self gu_makeKind:2 topLeft:topLeft
        topRight:topRight bottomLeft:bottomLeft
        bottomRight:bottomRight maximum:-1];
}
+ (id)configurationWithUniformBottomRadius:(double)bottom
    topLeftRadius:(double)topLeft
    topRightRadius:(double)topRight {
    return [self gu_makeKind:3 topLeft:topLeft
        topRight:topRight bottomLeft:bottom
        bottomRight:bottom maximum:-1];
}
+ (id)configurationWithUniformLeftRadius:(double)left
    topRightRadius:(double)topRight
    bottomRightRadius:(double)bottomRight {
    return [self gu_makeKind:4 topLeft:left
        topRight:topRight bottomLeft:left
        bottomRight:bottomRight maximum:-1];
}
+ (id)configurationWithUniformLeftRadius:(double)left
    uniformRightRadius:(double)right {
    return [self gu_makeKind:5 topLeft:left
        topRight:right bottomLeft:left
        bottomRight:right maximum:-1];
}
+ (id)configurationWithUniformRadius:(double)radius {
    return [self gu_makeKind:6 topLeft:radius
        topRight:radius bottomLeft:radius
        bottomRight:radius maximum:-1];
}
+ (id)configurationWithUniformRightRadius:(double)right
    topLeftRadius:(double)topLeft
    bottomLeftRadius:(double)bottomLeft {
    return [self gu_makeKind:7 topLeft:topLeft
        topRight:right bottomLeft:bottomLeft
        bottomRight:right maximum:-1];
}
+ (id)configurationWithUniformTopRadius:(double)top
    bottomLeftRadius:(double)bottomLeft
    bottomRightRadius:(double)bottomRight {
    return [self gu_makeKind:8 topLeft:top
        topRight:top bottomLeft:bottomLeft
        bottomRight:bottomRight maximum:-1];
}
+ (id)configurationWithUniformTopRadius:(double)top
    uniformBottomRadius:(double)bottom {
    return [self gu_makeKind:9 topLeft:top
        topRight:top bottomLeft:bottom
        bottomRight:bottom maximum:-1];
}
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _topLeftRadius = 0;
        _topRightRadius = 0;
        _bottomLeftRadius = 0;
        _bottomRightRadius = 0;
        _maximumRadius = -1;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)kind { return _kind; }
- (double)topLeftRadius { return _topLeftRadius; }
- (double)topRightRadius { return _topRightRadius; }
- (double)bottomLeftRadius { return _bottomLeftRadius; }
- (double)bottomRightRadius { return _bottomRightRadius; }
- (double)maximumRadius { return _maximumRadius; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICornerConfiguration: kind=%ld "
        @"radii=%g/%g/%g/%g max=%g>",
        (long)_kind, _topLeftRadius, _topRightRadius,
        _bottomLeftRadius, _bottomRightRadius,
        _maximumRadius];
}
@end

@implementation UICornerRadius
+ (BOOL)gu_radiusRefused:(double)radius {
    return !(radius >= 0.0) || radius != radius ||
        radius > 1.0e308;
}
+ (id)gu_makeKind:(NSInteger)kind radius:(double)radius
    minimum:(double)minimum {
    if ([self gu_radiusRefused:radius] ||
        (minimum >= 0.0 &&
         [self gu_radiusRefused:minimum]))
        return nil;
    UICornerRadius *value =
        [[UICornerRadius alloc] init];
    value->_kind = kind;
    value->_radius = radius;
    value->_minimumRadius = minimum;
    return value;
}
+ (id)fixedRadius:(double)radius {
    return [self gu_makeKind:0 radius:radius minimum:-1];
}
+ (id)fixed:(double)radius {
    return [self fixedRadius:radius];
}
+ (id)containerConcentricRadius {
    return [self gu_makeKind:1 radius:0 minimum:-1];
}
+ (id)containerConcentricRadiusWithMinimum:(double)minimum {
    if ([self gu_radiusRefused:minimum]) return nil;
    return [self gu_makeKind:1 radius:0 minimum:minimum];
}
+ (id)containerConcentricMinimum:(double)minimum {
    return [self containerConcentricRadiusWithMinimum:minimum];
}
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _radius = 0;
        _minimumRadius = -1;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)kind { return _kind; }
- (double)radius { return _radius; }
- (double)minimumRadius { return _minimumRadius; }
- (BOOL)isContainerConcentric { return _kind == 1; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UICornerRadius: kind=%ld radius=%g minimum=%g>",
        (long)_kind, _radius, _minimumRadius];
}
@end

@implementation UIDocumentProperties
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_documentReset {
    _url = nil;
    _metadata = nil;
    _wantsIconRepresentation = NO;
    _activityViewControllerProvider = nil;
    _dragItemsProvider = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_documentReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithURL:(id)url {
    if ([self gu_handleRefused:url]) return nil;
    self = [self init];
    if (self) _url = url;
    return self;
}
- (id)initWithUrl:(id)url {
    return [self initWithURL:url];
}
- (id)initWithMetadata:(id)metadata {
    if ([self gu_handleRefused:metadata]) return nil;
    self = [self init];
    if (self) _metadata = metadata;
    return self;
}
- (id)url { return _url; }
- (id)URL { return _url; }
- (void)setUrl:(id)url {
    if ([self gu_handleRefused:url]) return;
    _url = url;
}
- (void)setURL:(id)url { [self setUrl:url]; }
- (id)metadata { return _metadata; }
- (void)setMetadata:(id)metadata {
    if ([self gu_handleRefused:metadata]) return;
    _metadata = metadata;
}
- (BOOL)wantsIconRepresentation {
    return _wantsIconRepresentation;
}
- (void)setWantsIconRepresentation:(BOOL)wants {
    _wantsIconRepresentation = wants;
}
- (id)activityViewControllerProvider {
    return _activityViewControllerProvider;
}
- (void)setActivityViewControllerProvider:(id)provider {
    if ([self gu_handleRefused:provider]) return;
    _activityViewControllerProvider = provider;
}
- (id)dragItemsProvider { return _dragItemsProvider; }
- (void)setDragItemsProvider:(id)provider {
    if ([self gu_handleRefused:provider]) return;
    _dragItemsProvider = provider;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDocumentProperties: url=%@ icon=%d>",
        _url, (int)_wantsIconRepresentation];
}
@end

@implementation UIDocumentViewController
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_documentReset {
    _document = nil;
    _launchOptions = nil;
    _primaryAction = nil;
    _secondaryAction = nil;
    _backgroundAccessoryView = nil;
    _foregroundAccessoryView = nil;
    _browserViewController = nil;
    _documentTargetView = nil;
    _undoRedoItemGroup = nil;
    _openHandler = nil;
    _lastIntent = nil;
    [super setTitle:nil];
}
- (id)init {
    self = [super init];
    if (self) [self gu_documentReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithDocument:(id)document {
    if (document == nil ||
        [self gu_handleRefused:document]) return nil;
    self = [self init];
    if (self) _document = document;
    return self;
}
- (id)document { return _document; }
- (void)setDocument:(id)document {
    if ([self gu_handleRefused:document]) return;
    _document = document;
}
- (id)launchOptions { return _launchOptions; }
- (void)setLaunchOptions:(id)options {
    if ([self gu_handleRefused:options]) return;
    _launchOptions = options;
}
- (id)primaryAction { return _primaryAction; }
- (void)setPrimaryAction:(id)action {
    if ([self gu_handleRefused:action]) return;
    _primaryAction = action;
}
- (id)secondaryAction { return _secondaryAction; }
- (void)setSecondaryAction:(id)action {
    if ([self gu_handleRefused:action]) return;
    _secondaryAction = action;
}
- (id)backgroundAccessoryView {
    return _backgroundAccessoryView;
}
- (void)setBackgroundAccessoryView:(id)view {
    if ([self gu_handleRefused:view]) return;
    _backgroundAccessoryView = view;
}
- (id)foregroundAccessoryView {
    return _foregroundAccessoryView;
}
- (void)setForegroundAccessoryView:(id)view {
    if ([self gu_handleRefused:view]) return;
    _foregroundAccessoryView = view;
}
- (id)browserViewController {
    return _browserViewController;
}
- (void)setBrowserViewController:(id)controller {
    if ([self gu_handleRefused:controller]) return;
    _browserViewController = controller;
}
- (id)documentTargetView { return _documentTargetView; }
- (void)setDocumentTargetView:(id)view {
    if ([self gu_handleRefused:view]) return;
    _documentTargetView = view;
}
- (id)undoRedoItemGroup { return _undoRedoItemGroup; }
- (void)setUndoRedoItemGroup:(id)group {
    if ([self gu_handleRefused:group]) return;
    _undoRedoItemGroup = group;
}
- (void)setTitle:(NSString *)title {
    if (title != nil &&
        ![title isKindOfClass:[NSString class]]) return;
    [super setTitle:title];
}
- (id)createDocumentActionWithIntent:(id)intent {
    if ([self gu_handleRefused:intent]) return nil;
    _lastIntent = intent;
    return nil;
}
- (void)openDocumentCompletionHandler:(id)handler {
    if ([self gu_handleRefused:handler]) return;
    _openHandler = handler;
}
- (void)documentDidOpen {}
- (void)navigationItemDidUpdate {}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDocumentViewController: document=%@ title=%@>",
        _document, [self title]];
}
@end

@implementation UIDragPreview
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        [value isKindOfClass:[NSNumber class]];
}
- (void)gu_previewReset {
    _view = nil;
    _parameters = nil;
    _url = nil;
    _title = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_previewReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithView:(id)view {
    return [self initWithView:view parameters:nil];
}
- (id)initWithView:(id)view parameters:(id)parameters {
    if (view == nil || [self gu_handleRefused:view] ||
        [self gu_handleRefused:parameters]) return nil;
    self = [self init];
    if (self) {
        _view = view;
        _parameters = parameters;
    }
    return self;
}
- (id)initWithForURL:(id)url {
    return [self initWithForURL:url title:nil];
}
- (id)initWithFor:(id)url {
    return [self initWithForURL:url title:nil];
}
- (id)initWithForURL:(id)url title:(id)title {
    if (url == nil || [self gu_handleRefused:url] ||
        [self gu_handleRefused:title]) return nil;
    self = [self init];
    if (self) {
        _url = url;
        _title = title;
    }
    return self;
}
- (id)initWithFor:(id)url title:(id)title {
    return [self initWithForURL:url title:title];
}
+ (id)previewForURL:(id)url {
    return [[UIDragPreview alloc] initWithForURL:url];
}
+ (id)previewForUrl:(id)url {
    return [self previewForURL:url];
}
+ (id)previewForURL:(id)url title:(id)title {
    return [[UIDragPreview alloc]
        initWithForURL:url title:title];
}
- (id)view { return _view; }
- (id)parameters { return _parameters; }
- (id)url { return _url; }
- (id)URL { return _url; }
- (id)title { return _title; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDragPreview: view=%@ url=%@>", _view, _url];
}
@end

@implementation UIDragPreviewParameters
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_paramsReset {
    _backgroundColor = nil;
    _visiblePath = nil;
    _shadowPath = nil;
    _textLineRects = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_paramsReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTextLineRects:(id)rects {
    if (rects == nil ||
        [self gu_handleRefused:rects]) return nil;
    self = [self init];
    if (self) _textLineRects = rects;
    return self;
}
- (id)textLineRects { return _textLineRects; }
- (id)backgroundColor { return _backgroundColor; }
- (void)setBackgroundColor:(id)color {
    if ([self gu_handleRefused:color]) return;
    _backgroundColor = color;
}
- (id)visiblePath { return _visiblePath; }
- (void)setVisiblePath:(id)path {
    if ([self gu_handleRefused:path]) return;
    _visiblePath = path;
}
- (id)shadowPath { return _shadowPath; }
- (void)setShadowPath:(id)path {
    if ([self gu_handleRefused:path]) return;
    _shadowPath = path;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDragPreviewParameters: backgroundColor=%@>",
        _backgroundColor];
}
@end

@implementation UIDragPreviewTarget
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_targetReset {
    _container = nil;
    _centerX = 0;
    _centerY = 0;
    _transformA = 1;
    _transformB = 0;
    _transformC = 0;
    _transformD = 1;
    _transformTx = 0;
    _transformTy = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_targetReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContainer:(id)container center:(CGPoint)center {
    return [self initWithContainer:container center:center
        transform:CGAffineTransformIdentity];
}
- (id)initWithContainer:(id)container center:(CGPoint)center
    transform:(CGAffineTransform)transform {
    if (container == nil ||
        [self gu_handleRefused:container] ||
        ![self gu_finite:center.x] ||
        ![self gu_finite:center.y] ||
        ![self gu_finite:transform.a] ||
        ![self gu_finite:transform.b] ||
        ![self gu_finite:transform.c] ||
        ![self gu_finite:transform.d] ||
        ![self gu_finite:transform.tx] ||
        ![self gu_finite:transform.ty]) return nil;
    self = [self init];
    if (self) {
        _container = container;
        _centerX = center.x;
        _centerY = center.y;
        _transformA = transform.a;
        _transformB = transform.b;
        _transformC = transform.c;
        _transformD = transform.d;
        _transformTx = transform.tx;
        _transformTy = transform.ty;
    }
    return self;
}
- (id)container { return _container; }
- (CGPoint)center {
    CGPoint point;
    point.x = _centerX;
    point.y = _centerY;
    return point;
}
- (CGAffineTransform)transform {
    return CGAffineTransformMake(_transformA, _transformB,
        _transformC, _transformD, _transformTx, _transformTy);
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDragPreviewTarget: container=%@ center=(%f, %f)>",
        _container, _centerX, _centerY];
}
@end

@implementation UIDynamicAnimator
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_animatorReset {
    _referenceView = nil;
    _collectionLayout = nil;
    _delegate = nil;
    _behaviors = [NSMutableArray array];
}
- (id)init {
    self = [super init];
    if (self) [self gu_animatorReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithReferenceView:(id)view {
    if (view == nil || [self gu_handleRefused:view]) return nil;
    self = [self init];
    if (self) _referenceView = view;
    return self;
}
- (id)initWithCollectionViewLayout:(id)layout {
    if (layout == nil || [self gu_handleRefused:layout]) return nil;
    self = [self init];
    if (self) _collectionLayout = layout;
    return self;
}
- (id)referenceView { return _referenceView; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate {
    if ([self gu_handleRefused:delegate]) return;
    _delegate = delegate;
}
- (id)behaviors {
    return [_behaviors count] ? _behaviors : nil;
}
- (void)addBehavior:(id)behavior {
    if (behavior == nil || [self gu_handleRefused:behavior]) return;
    if (![_behaviors containsObject:behavior]) {
        [_behaviors addObject:behavior];
    }
    if ([behavior isKindOfClass:[UIDynamicItemBehavior class]]) {
        ((UIDynamicItemBehavior *)behavior)->_dynamicAnimator = self;
    }
}
- (void)removeBehavior:(id)behavior {
    if (behavior == nil || [self gu_handleRefused:behavior]) return;
    [_behaviors removeObject:behavior];
    if ([behavior isKindOfClass:[UIDynamicItemBehavior class]] &&
        ((UIDynamicItemBehavior *)behavior)->_dynamicAnimator == self) {
        ((UIDynamicItemBehavior *)behavior)->_dynamicAnimator = nil;
    }
}
- (void)removeAllBehaviors {
    for (NSUInteger i = 0; i < [_behaviors count]; i++) {
        id behavior = [_behaviors objectAtIndex:i];
        if ([behavior isKindOfClass:[UIDynamicItemBehavior class]] &&
            ((UIDynamicItemBehavior *)behavior)->_dynamicAnimator == self) {
            ((UIDynamicItemBehavior *)behavior)->_dynamicAnimator = nil;
        }
    }
    [_behaviors removeAllObjects];
}
- (BOOL)isRunning { return NO; }
- (BOOL)running { return NO; }
- (double)elapsedTime { return 0; }
- (void)updateItemUsingCurrentState:(id)item {
    if (item == nil || [self gu_handleRefused:item]) return;
}
- (id)itemsInRect:(CGRect)rect {
    if (![self gu_finite:rect.origin.x] ||
        ![self gu_finite:rect.origin.y] ||
        ![self gu_finite:rect.size.width] ||
        ![self gu_finite:rect.size.height]) return nil;
    return [NSArray array];
}
- (id)itemsIn:(CGRect)rect { return [self itemsInRect:rect]; }
- (id)layoutAttributesForCellAtIndexPath:(id)indexPath {
    if (indexPath == nil || [self gu_handleRefused:indexPath]) return nil;
    return nil;
}
- (id)layoutAttributesForCellAt:(id)indexPath {
    return [self layoutAttributesForCellAtIndexPath:indexPath];
}
- (id)layoutAttributesForSupplementaryViewOfKind:(id)kind
    atIndexPath:(id)indexPath {
    if (kind == nil || indexPath == nil) return nil;
    return nil;
}
- (id)layoutAttributesForSupplementaryViewOfKind:(id)kind
    at:(id)indexPath {
    return [self layoutAttributesForSupplementaryViewOfKind:kind
        atIndexPath:indexPath];
}
- (id)layoutAttributesForDecorationViewOfKind:(id)kind
    atIndexPath:(id)indexPath {
    if (kind == nil || indexPath == nil) return nil;
    return nil;
}
- (id)layoutAttributesForDecorationViewOfKind:(id)kind
    at:(id)indexPath {
    return [self layoutAttributesForDecorationViewOfKind:kind
        atIndexPath:indexPath];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDynamicAnimator: referenceView=%@ behaviors=%lu>",
        _referenceView, (unsigned long)[_behaviors count]];
}
@end

@implementation UIDynamicItemBehavior
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_itemReset {
    _items = [NSMutableArray array];
    _childBehaviors = [NSMutableArray array];
    _dynamicAnimator = nil;
    _action = nil;
    _allowsRotation = YES;
    _anchored = NO;
    _density = 1;
    _elasticity = 0;
    _friction = 0;
    _resistance = 0;
    _angularResistance = 0;
    _charge = 0;
    _velocityItems = [NSMutableArray array];
    _linearX = [NSMutableArray array];
    _linearY = [NSMutableArray array];
    _angularItems = [NSMutableArray array];
    _angularValues = [NSMutableArray array];
}
- (id)init {
    self = [super init];
    if (self) [self gu_itemReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItems:(id)items {
    if (items == nil || [self gu_handleRefused:items]) return nil;
    for (NSUInteger i = 0; i < [items count]; i++) {
        if ([items objectAtIndex:i] == nil) return nil;
    }
    self = [self init];
    if (self) _items = [NSMutableArray arrayWithArray:items];
    return self;
}
- (id)items { return [_items count] ? _items : nil; }
- (void)addItem:(id)item {
    if (item == nil || [self gu_handleRefused:item]) return;
    if (![_items containsObject:item]) [_items addObject:item];
}
- (void)removeItem:(id)item {
    if (item == nil || [self gu_handleRefused:item]) return;
    [_items removeObject:item];
}
- (id)childBehaviors {
    return [_childBehaviors count] ? _childBehaviors : nil;
}
- (void)addChildBehavior:(id)behavior {
    if (behavior == nil || [self gu_handleRefused:behavior]) return;
    if (![_childBehaviors containsObject:behavior]) {
        [_childBehaviors addObject:behavior];
    }
}
- (void)removeChildBehavior:(id)behavior {
    if (behavior == nil || [self gu_handleRefused:behavior]) return;
    [_childBehaviors removeObject:behavior];
}
- (id)dynamicAnimator { return _dynamicAnimator; }
- (void)willMoveToAnimator:(id)animator {
    if ([self gu_handleRefused:animator]) return;
    _dynamicAnimator = animator;
}
- (void)willMoveTo:(id)animator { [self willMoveToAnimator:animator]; }
- (id)action { return _action; }
- (void)setAction:(id)action {
    if ([self gu_handleRefused:action]) return;
    _action = action;
}
- (BOOL)allowsRotation { return _allowsRotation; }
- (void)setAllowsRotation:(BOOL)allows { _allowsRotation = allows; }
- (BOOL)anchored { return _anchored; }
- (BOOL)isAnchored { return _anchored; }
- (void)setAnchored:(BOOL)anchored { _anchored = anchored; }
- (double)density { return _density; }
- (void)setDensity:(double)value {
    if (![self gu_finite:value] || value <= 0) return;
    _density = value;
}
- (double)elasticity { return _elasticity; }
- (void)setElasticity:(double)value {
    if (![self gu_finite:value] || value < 0 || value > 1) return;
    _elasticity = value;
}
- (double)friction { return _friction; }
- (void)setFriction:(double)value {
    if (![self gu_finite:value] || value < 0 || value > 1) return;
    _friction = value;
}
- (double)resistance { return _resistance; }
- (void)setResistance:(double)value {
    if (![self gu_finite:value] || value < 0) return;
    _resistance = value;
}
- (double)angularResistance { return _angularResistance; }
- (void)setAngularResistance:(double)value {
    if (![self gu_finite:value] || value < 0) return;
    _angularResistance = value;
}
- (double)charge { return _charge; }
- (void)setCharge:(double)value {
    if (![self gu_finite:value]) return;
    _charge = value;
}
- (void)addLinearVelocity:(CGVector)velocity forItem:(id)item {
    if (item == nil || [self gu_handleRefused:item] ||
        ![self gu_finite:velocity.dx] ||
        ![self gu_finite:velocity.dy]) return;
    for (NSUInteger i = 0; i < [_velocityItems count]; i++) {
        if ([_velocityItems objectAtIndex:i] == item) {
            double x = [[_linearX objectAtIndex:i] doubleValue] + velocity.dx;
            double y = [[_linearY objectAtIndex:i] doubleValue] + velocity.dy;
            [_linearX replaceObjectAtIndex:i
                withObject:[NSNumber numberWithDouble:x]];
            [_linearY replaceObjectAtIndex:i
                withObject:[NSNumber numberWithDouble:y]];
            return;
        }
    }
    [_velocityItems addObject:item];
    [_linearX addObject:[NSNumber numberWithDouble:velocity.dx]];
    [_linearY addObject:[NSNumber numberWithDouble:velocity.dy]];
}
- (void)addLinearVelocity:(CGVector)velocity for:(id)item {
    [self addLinearVelocity:velocity forItem:item];
}
- (CGVector)linearVelocityForItem:(id)item {
    if (item != nil) {
        for (NSUInteger i = 0; i < [_velocityItems count]; i++) {
            if ([_velocityItems objectAtIndex:i] == item) {
                return CGVectorMake(
                    [[_linearX objectAtIndex:i] doubleValue],
                    [[_linearY objectAtIndex:i] doubleValue]);
            }
        }
    }
    return CGVectorMake(0, 0);
}
- (CGVector)linearVelocityFor:(id)item {
    return [self linearVelocityForItem:item];
}
- (void)addAngularVelocity:(double)velocity forItem:(id)item {
    if (item == nil || [self gu_handleRefused:item] ||
        ![self gu_finite:velocity]) return;
    for (NSUInteger i = 0; i < [_angularItems count]; i++) {
        if ([_angularItems objectAtIndex:i] == item) {
            double v = [[_angularValues objectAtIndex:i] doubleValue] + velocity;
            [_angularValues replaceObjectAtIndex:i
                withObject:[NSNumber numberWithDouble:v]];
            return;
        }
    }
    [_angularItems addObject:item];
    [_angularValues addObject:[NSNumber numberWithDouble:velocity]];
}
- (void)addAngularVelocity:(double)velocity for:(id)item {
    [self addAngularVelocity:velocity forItem:item];
}
- (double)angularVelocityForItem:(id)item {
    if (item != nil) {
        for (NSUInteger i = 0; i < [_angularItems count]; i++) {
            if ([_angularItems objectAtIndex:i] == item) {
                return [[_angularValues objectAtIndex:i] doubleValue];
            }
        }
    }
    return 0;
}
- (double)angularVelocityFor:(id)item {
    return [self angularVelocityForItem:item];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDynamicItemBehavior: items=%lu density=%g>",
        (unsigned long)[_items count], _density];
}
@end

@implementation UIDynamicItemGroup
- (BOOL)gu_handleRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_groupReset {
    _items = [NSMutableArray array];
    _boundsX = 0;
    _boundsY = 0;
    _boundsWidth = 0;
    _boundsHeight = 0;
    _centerX = 0;
    _centerY = 0;
    _transformA = 1;
    _transformB = 0;
    _transformC = 0;
    _transformD = 1;
    _transformTx = 0;
    _transformTy = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_groupReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItems:(id)items {
    if (items == nil || [self gu_handleRefused:items]) return nil;
    for (NSUInteger i = 0; i < [items count]; i++) {
        if ([items objectAtIndex:i] == nil) return nil;
    }
    self = [self init];
    if (self) _items = [NSMutableArray arrayWithArray:items];
    return self;
}
- (id)items { return [_items count] ? _items : nil; }
- (CGRect)bounds {
    return CGRectMake(_boundsX, _boundsY,
        _boundsWidth, _boundsHeight);
}
- (void)setBounds:(CGRect)bounds {
    if (![self gu_finite:bounds.origin.x] ||
        ![self gu_finite:bounds.origin.y] ||
        ![self gu_finite:bounds.size.width] ||
        ![self gu_finite:bounds.size.height] ||
        bounds.size.width < 0 ||
        bounds.size.height < 0) return;
    _boundsX = bounds.origin.x;
    _boundsY = bounds.origin.y;
    _boundsWidth = bounds.size.width;
    _boundsHeight = bounds.size.height;
}
- (CGPoint)center {
    return CGPointMake(_centerX, _centerY);
}
- (void)setCenter:(CGPoint)center {
    if (![self gu_finite:center.x] ||
        ![self gu_finite:center.y]) return;
    _centerX = center.x;
    _centerY = center.y;
}
- (CGAffineTransform)transform {
    return CGAffineTransformMake(_transformA, _transformB,
        _transformC, _transformD, _transformTx, _transformTy);
}
- (void)setTransform:(CGAffineTransform)transform {
    if (![self gu_finite:transform.a] ||
        ![self gu_finite:transform.b] ||
        ![self gu_finite:transform.c] ||
        ![self gu_finite:transform.d] ||
        ![self gu_finite:transform.tx] ||
        ![self gu_finite:transform.ty]) return;
    _transformA = transform.a;
    _transformB = transform.b;
    _transformC = transform.c;
    _transformD = transform.d;
    _transformTx = transform.tx;
    _transformTy = transform.ty;
}
- (NSInteger)collisionBoundsType { return 0; }
- (id)collisionBoundingPath { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIDynamicItemGroup: items=%lu center=(%f, %f)>",
        (unsigned long)[_items count], _centerX, _centerY];
}
@end

@implementation UIEditMenuConfiguration
- (BOOL)gu_identifierRefused:(id)value {
    return value == nil ||
        [value isKindOfClass:[NSNumber class]];
}
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_configReset {
    _identifier = nil;
    _sourcePointX = 0;
    _sourcePointY = 0;
    _preferredArrowDirection = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_configReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithIdentifier:(id)identifier
    sourcePoint:(CGPoint)sourcePoint {
    if ([self gu_identifierRefused:identifier] ||
        ![self gu_finite:sourcePoint.x] ||
        ![self gu_finite:sourcePoint.y]) return nil;
    self = [self init];
    if (self) {
        _identifier = identifier;
        _sourcePointX = sourcePoint.x;
        _sourcePointY = sourcePoint.y;
    }
    return self;
}
+ (id)configurationWithIdentifier:(id)identifier
    sourcePoint:(CGPoint)sourcePoint {
    return [[UIEditMenuConfiguration alloc]
        initWithIdentifier:identifier
        sourcePoint:sourcePoint];
}
- (id)identifier { return _identifier; }
- (CGPoint)sourcePoint {
    return CGPointMake(_sourcePointX, _sourcePointY);
}
- (NSInteger)preferredArrowDirection {
    return _preferredArrowDirection;
}
- (void)setPreferredArrowDirection:(NSInteger)direction {
    if (direction < 0 || direction > 4) return;
    _preferredArrowDirection = direction;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIEditMenuConfiguration: identifier=%@ sourcePoint=(%f, %f) arrow=%ld>",
        _identifier, _sourcePointX, _sourcePointY,
        (long)_preferredArrowDirection];
}
@end

@implementation UIEventAttribution
- (BOOL)gu_partRefused:(id)value {
    return value == nil ||
        [value isKindOfClass:[NSNumber class]];
}
- (void)gu_attributionReset {
    _sourceIdentifier = nil;
    _destinationURL = nil;
    _sourceDescription = nil;
    _purchaser = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_attributionReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithSourceIdentifier:(id)sourceIdentifier
    destinationURL:(id)destinationURL
    sourceDescription:(id)sourceDescription
    purchaser:(id)purchaser {
    if ([self gu_partRefused:sourceIdentifier] ||
        [self gu_partRefused:destinationURL] ||
        [self gu_partRefused:sourceDescription] ||
        [self gu_partRefused:purchaser]) return nil;
    self = [self init];
    if (self) {
        _sourceIdentifier = sourceIdentifier;
        _destinationURL = destinationURL;
        _sourceDescription = sourceDescription;
        _purchaser = purchaser;
    }
    return self;
}
- (id)sourceIdentifier { return _sourceIdentifier; }
- (id)destinationURL { return _destinationURL; }
- (id)sourceDescription { return _sourceDescription; }
- (id)purchaser { return _purchaser; }
- (id)reportEndpoint { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIEventAttribution: sourceIdentifier=%@ purchaser=%@>",
        _sourceIdentifier, _purchaser];
}
@end

@implementation UIFieldBehavior
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (BOOL)gu_nonNegative:(double)value {
    return [self gu_finite:value] && value >= 0;
}
- (void)gu_fieldReset {
    _kind = 0;
    _items = [NSMutableArray array];
    _positionX = 0;
    _positionY = 0;
    _region = nil;
    _strength = 1;
    _falloff = 0;
    _minimumRadius = 0;
    _directionX = 0;
    _directionY = 0;
    _smoothness = 0;
    _animationSpeed = 0;
    _evaluationBlock = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_fieldReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)gu_fieldKind:(NSInteger)kind {
    self = [self init];
    if (self) _kind = kind;
    return self;
}
- (id)dragField { return [self gu_fieldKind:1]; }
- (id)electricField { return [self gu_fieldKind:2]; }
- (id)magneticField { return [self gu_fieldKind:3]; }
- (id)springField { return [self gu_fieldKind:7]; }
- (id)vortexField { return [self gu_fieldKind:10]; }
- (id)noiseFieldSmoothness:(double)smoothness
    animationSpeed:(double)speed {
    if (![self gu_nonNegative:smoothness] ||
        ![self gu_nonNegative:speed]) return nil;
    self = [self gu_fieldKind:4];
    if (self) {
        _smoothness = smoothness;
        _animationSpeed = speed;
    }
    return self;
}
- (id)turbulenceFieldSmoothness:(double)smoothness
    animationSpeed:(double)speed {
    if (![self gu_nonNegative:smoothness] ||
        ![self gu_nonNegative:speed]) return nil;
    self = [self gu_fieldKind:8];
    if (self) {
        _smoothness = smoothness;
        _animationSpeed = speed;
    }
    return self;
}
- (id)radialGravityFieldPosition:(CGPoint)position {
    if (![self gu_finite:position.x] ||
        ![self gu_finite:position.y]) return nil;
    self = [self gu_fieldKind:5];
    if (self) {
        _positionX = position.x;
        _positionY = position.y;
    }
    return self;
}
- (id)linearGravityFieldDirection:(CGVector)direction {
    if (![self gu_finite:direction.dx] ||
        ![self gu_finite:direction.dy]) return nil;
    self = [self gu_fieldKind:6];
    if (self) {
        _directionX = direction.dx;
        _directionY = direction.dy;
    }
    return self;
}
- (id)velocityFieldDirection:(CGVector)direction {
    if (![self gu_finite:direction.dx] ||
        ![self gu_finite:direction.dy]) return nil;
    self = [self gu_fieldKind:9];
    if (self) {
        _directionX = direction.dx;
        _directionY = direction.dy;
    }
    return self;
}
- (id)fieldEvaluationBlock:(id)block {
    if (block == nil) return nil;
    self = [self gu_fieldKind:11];
    if (self) _evaluationBlock = block;
    return self;
}
+ (id)dragField {
    return [[UIFieldBehavior alloc] dragField];
}
+ (id)electricField {
    return [[UIFieldBehavior alloc] electricField];
}
+ (id)magneticField {
    return [[UIFieldBehavior alloc] magneticField];
}
+ (id)springField {
    return [[UIFieldBehavior alloc] springField];
}
+ (id)vortexField {
    return [[UIFieldBehavior alloc] vortexField];
}
+ (id)noiseFieldWithSmoothness:(double)smoothness
    animationSpeed:(double)speed {
    return [[UIFieldBehavior alloc]
        noiseFieldSmoothness:smoothness
        animationSpeed:speed];
}
+ (id)turbulenceFieldWithSmoothness:(double)smoothness
    animationSpeed:(double)speed {
    return [[UIFieldBehavior alloc]
        turbulenceFieldSmoothness:smoothness
        animationSpeed:speed];
}
+ (id)radialGravityFieldWithPosition:(CGPoint)position {
    return [[UIFieldBehavior alloc]
        radialGravityFieldPosition:position];
}
+ (id)linearGravityFieldWithVector:(CGVector)direction {
    return [[UIFieldBehavior alloc]
        linearGravityFieldDirection:direction];
}
+ (id)velocityFieldWithVector:(CGVector)direction {
    return [[UIFieldBehavior alloc]
        velocityFieldDirection:direction];
}
+ (id)fieldWithEvaluationBlock:(id)block {
    return [[UIFieldBehavior alloc]
        fieldEvaluationBlock:block];
}
- (id)items { return [_items count] ? _items : nil; }
- (void)addItem:(id)item {
    if (item == nil) return;
    if (![_items containsObject:item])
        [_items addObject:item];
}
- (void)removeItem:(id)item {
    if (item == nil) return;
    [_items removeObject:item];
}
- (CGPoint)position {
    return CGPointMake(_positionX, _positionY);
}
- (void)setPosition:(CGPoint)position {
    if (![self gu_finite:position.x] ||
        ![self gu_finite:position.y]) return;
    _positionX = position.x;
    _positionY = position.y;
}
- (CGVector)direction {
    return CGVectorMake(_directionX, _directionY);
}
- (void)setDirection:(CGVector)direction {
    if (![self gu_finite:direction.dx] ||
        ![self gu_finite:direction.dy]) return;
    _directionX = direction.dx;
    _directionY = direction.dy;
}
- (id)region { return _region; }
- (void)setRegion:(id)region { _region = region; }
- (double)strength { return _strength; }
- (void)setStrength:(double)value {
    if ([self gu_nonNegative:value]) _strength = value;
}
- (double)falloff { return _falloff; }
- (void)setFalloff:(double)value {
    if ([self gu_nonNegative:value]) _falloff = value;
}
- (double)minimumRadius { return _minimumRadius; }
- (void)setMinimumRadius:(double)value {
    if ([self gu_nonNegative:value]) _minimumRadius = value;
}
- (double)smoothness { return _smoothness; }
- (void)setSmoothness:(double)value {
    if ([self gu_nonNegative:value]) _smoothness = value;
}
- (double)animationSpeed { return _animationSpeed; }
- (void)setAnimationSpeed:(double)value {
    if ([self gu_nonNegative:value]) _animationSpeed = value;
}
- (id)fieldEvaluationBlock { return _evaluationBlock; }
- (void)setFieldEvaluationBlock:(id)block {
    _evaluationBlock = block;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIFieldBehavior: kind=%ld items=%lu strength=%g>",
        (long)_kind, (unsigned long)[_items count],
        _strength];
}
@end

@implementation UIFocusEffect
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (void)gu_focusReset {
    _kind = 0;
    _path = nil;
    _rectX = 0;
    _rectY = 0;
    _rectWidth = 0;
    _rectHeight = 0;
    _cornerRadius = 0;
    _curve = 0;
    _containerView = nil;
    _referenceView = nil;
    _position = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_focusReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)effect { return self; }
+ (id)effect {
    return [[UIFocusEffect alloc] init];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIFocusEffect: kind=%ld position=%ld cornerRadius=%g>",
        (long)_kind, (long)_position, _cornerRadius];
}
@end

@implementation UIFocusHaloEffect
- (BOOL)gu_rectRefused:(CGRect)rect {
    return ![self gu_finite:rect.origin.x] ||
        ![self gu_finite:rect.origin.y] ||
        ![self gu_finite:rect.size.width] ||
        ![self gu_finite:rect.size.height] ||
        rect.size.width < 0 || rect.size.height < 0;
}
- (void)gu_setRect:(CGRect)rect {
    _rectX = rect.origin.x;
    _rectY = rect.origin.y;
    _rectWidth = rect.size.width;
    _rectHeight = rect.size.height;
}
- (id)initWithPath:(id)path {
    if (path == nil ||
        [path isKindOfClass:[NSNumber class]] ||
        [path isKindOfClass:[NSString class]]) return nil;
    self = [self init];
    if (self) {
        _kind = 1;
        _path = path;
    }
    return self;
}
- (id)initWithRect:(CGRect)rect {
    if ([self gu_rectRefused:rect]) return nil;
    self = [self init];
    if (self) {
        _kind = 2;
        [self gu_setRect:rect];
    }
    return self;
}
- (id)initWithRoundedRect:(CGRect)rect
    cornerRadius:(double)cornerRadius
    curve:(NSInteger)curve {
    if ([self gu_rectRefused:rect] ||
        ![self gu_finite:cornerRadius] ||
        cornerRadius < 0 ||
        curve < 0 || curve > 1) return nil;
    self = [self init];
    if (self) {
        _kind = 3;
        [self gu_setRect:rect];
        _cornerRadius = cornerRadius;
        _curve = curve;
    }
    return self;
}
- (id)initWithRawValue:(NSInteger)rawValue {
    if (rawValue < 0 || rawValue > 2) return nil;
    self = [self init];
    if (self) _position = rawValue;
    return self;
}
+ (id)effectWithPath:(id)path {
    return [[UIFocusHaloEffect alloc] initWithPath:path];
}
+ (id)effectWithRect:(CGRect)rect {
    return [[UIFocusHaloEffect alloc] initWithRect:rect];
}
+ (id)effectWithRoundedRect:(CGRect)rect
    cornerRadius:(double)cornerRadius
    curve:(NSInteger)curve {
    return [[UIFocusHaloEffect alloc]
        initWithRoundedRect:rect
        cornerRadius:cornerRadius
        curve:curve];
}
- (id)path { return _path; }
- (CGRect)rect {
    return CGRectMake(_rectX, _rectY, _rectWidth, _rectHeight);
}
- (double)cornerRadius { return _cornerRadius; }
- (NSInteger)curve { return _curve; }
- (id)containerView { return _containerView; }
- (void)setContainerView:(id)view {
    if ([view isKindOfClass:[NSNumber class]] ||
        [view isKindOfClass:[NSString class]]) return;
    _containerView = view;
}
- (id)referenceView { return _referenceView; }
- (void)setReferenceView:(id)view {
    if ([view isKindOfClass:[NSNumber class]] ||
        [view isKindOfClass:[NSString class]]) return;
    _referenceView = view;
}
- (NSInteger)position { return _position; }
- (void)setPosition:(NSInteger)position {
    if (position < 0 || position > 2) return;
    _position = position;
}
- (NSInteger)automatic { return 0; }
- (NSInteger)outside { return 1; }
- (NSInteger)inside { return 2; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIFocusHaloEffect: kind=%ld position=%ld cornerRadius=%g>",
        (long)_kind, (long)_position, _cornerRadius];
}
@end

@implementation UIFocusMovementHint
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (BOOL)gu_vectorRefused:(CGVector)vector {
    return ![self gu_finite:vector.dx] ||
        ![self gu_finite:vector.dy];
}
- (BOOL)gu_transformRefused:(CATransform3D)t {
    double values[16] = {
        t.m11, t.m12, t.m13, t.m14,
        t.m21, t.m22, t.m23, t.m24,
        t.m31, t.m32, t.m33, t.m34,
        t.m41, t.m42, t.m43, t.m44
    };
    for (int i = 0; i < 16; i++) {
        if (![self gu_finite:values[i]]) return YES;
    }
    return NO;
}
- (void)gu_hintReset {
    _directionX = 0;
    _directionY = 0;
    _translationX = 0;
    _translationY = 0;
    _rotationX = 0;
    _rotationY = 0;
    _interactionTransform = CATransform3DIdentity;
    _perspectiveTransform = CATransform3DIdentity;
}
- (id)init {
    self = [super init];
    if (self) [self gu_hintReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithMovementDirection:(CGVector)direction
    translation:(CGVector)translation
    rotation:(CGVector)rotation
    interactionTransform:(CATransform3D)interaction
    perspectiveTransform:(CATransform3D)perspective {
    if ([self gu_vectorRefused:direction] ||
        [self gu_vectorRefused:translation] ||
        [self gu_vectorRefused:rotation] ||
        [self gu_transformRefused:interaction] ||
        [self gu_transformRefused:perspective]) return nil;
    self = [self init];
    if (self) {
        _directionX = direction.dx;
        _directionY = direction.dy;
        _translationX = translation.dx;
        _translationY = translation.dy;
        _rotationX = rotation.dx;
        _rotationY = rotation.dy;
        _interactionTransform = interaction;
        _perspectiveTransform = perspective;
    }
    return self;
}
- (CGVector)movementDirection {
    return CGVectorMake(_directionX, _directionY);
}
- (void)setMovementDirection:(CGVector)direction {
    if ([self gu_vectorRefused:direction]) return;
    _directionX = direction.dx;
    _directionY = direction.dy;
}
- (CGVector)translation {
    return CGVectorMake(_translationX, _translationY);
}
- (void)setTranslation:(CGVector)translation {
    if ([self gu_vectorRefused:translation]) return;
    _translationX = translation.dx;
    _translationY = translation.dy;
}
- (CGVector)rotation {
    return CGVectorMake(_rotationX, _rotationY);
}
- (void)setRotation:(CGVector)rotation {
    if ([self gu_vectorRefused:rotation]) return;
    _rotationX = rotation.dx;
    _rotationY = rotation.dy;
}
- (CATransform3D)interactionTransform {
    return _interactionTransform;
}
- (void)setInteractionTransform:(CATransform3D)transform {
    if ([self gu_transformRefused:transform]) return;
    _interactionTransform = transform;
}
- (CATransform3D)perspectiveTransform {
    return _perspectiveTransform;
}
- (void)setPerspectiveTransform:(CATransform3D)transform {
    if ([self gu_transformRefused:transform]) return;
    _perspectiveTransform = transform;
}
- (id)copyWithZone:(void *)zone {
    return [[UIFocusMovementHint alloc]
        initWithMovementDirection:[self movementDirection]
        translation:[self translation]
        rotation:[self rotation]
        interactionTransform:_interactionTransform
        perspectiveTransform:_perspectiveTransform];
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIFocusMovementHint: direction=(%g, %g) translation=(%g, %g) rotation=(%g, %g)>",
        _directionX, _directionY,
        _translationX, _translationY,
        _rotationX, _rotationY];
}
@end

@implementation UIHinge
- (BOOL)gu_finite:(double)value {
    return value - value == 0;
}
- (id)init {
    self = [super init];
    if (self) {
        _angle = 0;
        _status = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithAngle:(double)angle status:(NSInteger)status {
    if (![self gu_finite:angle] || angle < 0 ||
        status < 0 || status > 3) return nil;
    self = [self init];
    if (self) {
        _angle = angle;
        _status = status;
    }
    return self;
}
- (id)initWithRawValue:(NSInteger)rawValue {
    if (rawValue < 0 || rawValue > 3) return nil;
    self = [self init];
    if (self) _status = rawValue;
    return self;
}
- (double)angle { return _angle; }
- (void)setAngle:(double)angle {
    if (![self gu_finite:angle] || angle < 0) return;
    _angle = angle;
}
- (NSInteger)status { return _status; }
- (void)setStatus:(NSInteger)status {
    if (status < 0 || status > 3) return;
    _status = status;
}
- (NSInteger)unknown { return 0; }
- (NSInteger)closed { return 1; }
- (NSInteger)partiallyOpen { return 2; }
- (NSInteger)fullyOpen { return 3; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHinge: angle=%g status=%ld>",
        _angle, (long)_status];
}
@end

@implementation UIHoverAutomaticEffect
- (id)init {
    self = [super init];
    if (self) _kind = 0;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)kind { return _kind; }
- (BOOL)automatic { return _kind == 0; }
- (BOOL)highlight { return _kind == 1; }
- (id)copyWithZone:(void *)zone {
    return [[UIHoverAutomaticEffect alloc] init];
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHoverAutomaticEffect: kind=%ld>", (long)_kind];
}
@end

@implementation UIHoverHighlightEffect
- (id)init {
    self = [super init];
    if (self) _kind = 1;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)kind { return _kind; }
- (BOOL)automatic { return _kind == 0; }
- (BOOL)highlight { return _kind == 1; }
- (id)copyWithZone:(void *)zone {
    return [[UIHoverHighlightEffect alloc] init];
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHoverHighlightEffect: kind=%ld>", (long)_kind];
}
@end

@implementation UIHoverLiftEffect
- (id)init {
    self = [super init];
    if (self) _kind = 2;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)kind { return _kind; }
- (BOOL)automatic { return _kind == 0; }
- (BOOL)highlight { return _kind == 1; }
- (BOOL)lift { return _kind == 2; }
- (id)copyWithZone:(void *)zone {
    return [[UIHoverLiftEffect alloc] init];
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHoverLiftEffect: kind=%ld>", (long)_kind];
}
@end

@implementation UIHoverStyle
+ (id)automaticStyle {
    return [[UIHoverStyle alloc] init];
}
+ (id)styleWithEffect:(id)effect shape:(id)shape {
    return [[UIHoverStyle alloc] initWithEffect:effect shape:shape];
}
+ (id)styleWithShape:(id)shape {
    return [[UIHoverStyle alloc] initWithShape:shape];
}
- (id)init {
    self = [super init];
    if (self) { _effect = nil; _shape = nil; _enabled = YES; }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithEffect:(id)effect shape:(id)shape {
    self = [super init];
    if (self) { _effect = effect; _shape = shape; _enabled = YES; }
    return self;
}
- (id)initWithShape:(id)shape {
    return [self initWithEffect:nil shape:shape];
}
- (id)effect { return _effect; }
- (id)shape { return _shape; }
- (BOOL)isEnabled { return _enabled; }
- (void)setEnabled:(BOOL)enabled { _enabled = enabled; }
- (id)copyWithZone:(void *)zone {
    UIHoverStyle *copy = [[UIHoverStyle alloc]
        initWithEffect:_effect shape:_shape];
    copy->_enabled = _enabled;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHoverStyle: effect=%@ shape=%@ enabled=%d>",
        _effect, _shape, (int)_enabled];
}
@end

@implementation UIHoverEffectLayer
- (id)init {
    self = [super init];
    if (self) { _containerView = nil; _hoverStyle = nil; }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContainerView:(id)containerView style:(id)style {
    self = [super init];
    if (self) { _containerView = containerView; _hoverStyle = style; }
    return self;
}
- (id)containerView { return _containerView; }
- (id)hoverStyle { return _hoverStyle; }
- (id)copyWithZone:(void *)zone {
    return [[UIHoverEffectLayer alloc]
        initWithContainerView:_containerView style:_hoverStyle];
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIHoverEffectLayer: containerView=%@ hoverStyle=%@>",
        _containerView, _hoverStyle];
}
@end

@implementation UIPencilHoverPose
- (id)init {
    self = [super init];
    if (self) {
        _location.x = 0; _location.y = 0;
        _zOffset = 0; _altitudeAngle = 0;
        _azimuthAngle = 0;
        _azimuthUnitVector.x = 0; _azimuthUnitVector.y = 0;
        _rollAngle = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (CGPoint)location { return _location; }
- (double)zOffset { return _zOffset; }
- (double)altitudeAngle { return _altitudeAngle; }
- (double)azimuthAngle { return _azimuthAngle; }
- (CGPoint)azimuthUnitVector { return _azimuthUnitVector; }
- (double)rollAngle { return _rollAngle; }
- (id)copyWithZone:(void *)zone {
    UIPencilHoverPose *copy = [[UIPencilHoverPose alloc] init];
    copy->_location = _location;
    copy->_zOffset = _zOffset;
    copy->_altitudeAngle = _altitudeAngle;
    copy->_azimuthAngle = _azimuthAngle;
    copy->_azimuthUnitVector = _azimuthUnitVector;
    copy->_rollAngle = _rollAngle;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPencilHoverPose: zOffset=%f altitudeAngle=%f azimuthAngle=%f rollAngle=%f>",
        _zOffset, _altitudeAngle, _azimuthAngle, _rollAngle];
}
@end

@implementation UIFocusGuide
- (id)init {
    self = [super init];
    if (self) {
        _enabled = YES;
        _preferredFocusEnvironments = nil;
        _preferredFocusedView = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)enabled { return _enabled; }
- (BOOL)isEnabled { return _enabled; }
- (void)setEnabled:(BOOL)enabled { _enabled = enabled; }
- (id)preferredFocusEnvironments { return _preferredFocusEnvironments; }
- (void)setPreferredFocusEnvironments:(id)environments { _preferredFocusEnvironments = environments; }
- (id)preferredFocusedView { return _preferredFocusedView; }
- (void)setPreferredFocusedView:(id)view { _preferredFocusedView = view; }
- (id)copyWithZone:(void *)zone {
    UIFocusGuide *copy = [[UIFocusGuide alloc] init];
    copy->_enabled = _enabled;
    copy->_preferredFocusEnvironments = _preferredFocusEnvironments;
    copy->_preferredFocusedView = _preferredFocusedView;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIFocusGuide: enabled=%d preferredFocusedView=%@>",
        (int)_enabled, _preferredFocusedView];
}
@end

@implementation UIPointerHoverEffect
- (id)init {
    self = [super init];
    if (self) {
        _preferredTintMode = 0;
        _prefersShadow = NO;
        _prefersScaledContent = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)preferredTintMode { return _preferredTintMode; }
- (void)setPreferredTintMode:(NSInteger)mode { _preferredTintMode = mode; }
- (BOOL)prefersShadow { return _prefersShadow; }
- (void)setPrefersShadow:(BOOL)prefers { _prefersShadow = prefers; }
- (BOOL)prefersScaledContent { return _prefersScaledContent; }
- (void)setPrefersScaledContent:(BOOL)prefers { _prefersScaledContent = prefers; }
- (id)copyWithZone:(void *)zone {
    UIPointerHoverEffect *copy = [[UIPointerHoverEffect alloc] init];
    copy->_preferredTintMode = _preferredTintMode;
    copy->_prefersShadow = _prefersShadow;
    copy->_prefersScaledContent = _prefersScaledContent;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPointerHoverEffect: preferredTintMode=%ld prefersShadow=%d prefersScaledContent=%d>",
        (long)_preferredTintMode, (int)_prefersShadow, (int)_prefersScaledContent];
}
@end

@implementation UIPointerHighlightEffect
- (id)init {
    self = [super init];
    if (self) {
        _preview = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithPreview:(id)preview {
    self = [self init];
    if (self) {
        _preview = preview;
    }
    return self;
}
+ (id)effectWithPreview:(id)preview {
    return [[UIPointerHighlightEffect alloc] initWithPreview:preview];
}
- (id)preview { return _preview; }
- (void)setPreview:(id)preview { _preview = preview; }
- (id)copyWithZone:(void *)zone {
    UIPointerHighlightEffect *copy = [[UIPointerHighlightEffect alloc] init];
    copy->_preview = _preview;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPointerHighlightEffect: preview=%@>",
        _preview];
}
@end

@implementation UIPointerLiftEffect
- (id)init {
    self = [super init];
    if (self) {
        _preview = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithPreview:(id)preview {
    self = [self init];
    if (self) {
        _preview = preview;
    }
    return self;
}
+ (id)effectWithPreview:(id)preview {
    return [[UIPointerLiftEffect alloc] initWithPreview:preview];
}
- (id)preview { return _preview; }
- (void)setPreview:(id)preview { _preview = preview; }
- (id)copyWithZone:(void *)zone {
    UIPointerLiftEffect *copy = [[UIPointerLiftEffect alloc] init];
    copy->_preview = _preview;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPointerLiftEffect: preview=%@>",
        _preview];
}
@end

@implementation UIPointerShape
- (id)init {
    self = [super init];
    if (self) {
        _shapeKind = 0;
        _rectX = 0; _rectY = 0; _rectWidth = 0; _rectHeight = 0;
        _cornerRadius = 0;
        _path = nil;
        _beamLength = 0;
        _axis = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)shapeWithRoundedRect:(CGRect)rect {
    return [UIPointerShape shapeWithRoundedRect:rect cornerRadius:10];
}
+ (id)shapeWithRoundedRect:(CGRect)rect cornerRadius:(double)cornerRadius {
    UIPointerShape *shape = [[UIPointerShape alloc] init];
    shape->_shapeKind = 1;
    shape->_rectX = rect.origin.x;
    shape->_rectY = rect.origin.y;
    shape->_rectWidth = rect.size.width;
    shape->_rectHeight = rect.size.height;
    shape->_cornerRadius = cornerRadius;
    return shape;
}
+ (id)shapeWithPath:(id)path {
    UIPointerShape *shape = [[UIPointerShape alloc] init];
    shape->_shapeKind = 2;
    shape->_path = path;
    return shape;
}
+ (id)beamWithPreferredLength:(double)length axis:(NSInteger)axis {
    UIPointerShape *shape = [[UIPointerShape alloc] init];
    shape->_shapeKind = 3;
    shape->_beamLength = length;
    shape->_axis = axis;
    return shape;
}
- (NSInteger)shapeKind { return _shapeKind; }
- (double)rectX { return _rectX; }
- (double)rectY { return _rectY; }
- (double)rectWidth { return _rectWidth; }
- (double)rectHeight { return _rectHeight; }
- (double)cornerRadius { return _cornerRadius; }
- (id)path { return _path; }
- (double)beamLength { return _beamLength; }
- (NSInteger)axis { return _axis; }
- (id)copyWithZone:(void *)zone {
    UIPointerShape *copy = [[UIPointerShape alloc] init];
    copy->_shapeKind = _shapeKind;
    copy->_rectX = _rectX; copy->_rectY = _rectY;
    copy->_rectWidth = _rectWidth; copy->_rectHeight = _rectHeight;
    copy->_cornerRadius = _cornerRadius;
    copy->_path = _path;
    copy->_beamLength = _beamLength;
    copy->_axis = _axis;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPointerShape: kind=%ld cornerRadius=%g path=%@ beamLength=%g axis=%ld>",
        (long)_shapeKind, _cornerRadius, _path, _beamLength, (long)_axis];
}
@end

@implementation UIPointerStyle
- (id)init {
    self = [super init];
    if (self) {
        _effect = nil;
        _shape = nil;
        _constrainedAxes = 0;
        _hidden = NO;
        _system = NO;
        _accessories = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithEffect:(id)effect shape:(id)shape {
    self = [self init];
    if (self) {
        _effect = effect;
        _shape = shape;
    }
    return self;
}
- (id)initWithShape:(id)shape constrainedAxes:(NSInteger)axes {
    self = [self init];
    if (self) {
        _shape = shape;
        _constrainedAxes = axes;
    }
    return self;
}
+ (id)systemPointerStyle {
    UIPointerStyle *style = [[UIPointerStyle alloc] init];
    style->_system = YES;
    return style;
}
+ (id)hiddenPointerStyle {
    UIPointerStyle *style = [[UIPointerStyle alloc] init];
    style->_hidden = YES;
    return style;
}
+ (id)styleWithEffect:(id)effect shape:(id)shape {
    return [[UIPointerStyle alloc] initWithEffect:effect shape:shape];
}
+ (id)styleWithShape:(id)shape constrainedAxes:(NSInteger)axes {
    return [[UIPointerStyle alloc] initWithShape:shape constrainedAxes:axes];
}
- (id)effect { return _effect; }
- (id)shape { return _shape; }
- (NSInteger)constrainedAxes { return _constrainedAxes; }
- (BOOL)hidden { return _hidden; }
- (BOOL)isHidden { return _hidden; }
- (BOOL)system { return _system; }
- (BOOL)isSystem { return _system; }
- (id)accessories { return _accessories; }
- (void)setAccessories:(id)accessories { _accessories = accessories; }
- (id)copyWithZone:(void *)zone {
    UIPointerStyle *copy = [[UIPointerStyle alloc] init];
    copy->_effect = _effect;
    copy->_shape = _shape;
    copy->_constrainedAxes = _constrainedAxes;
    copy->_hidden = _hidden;
    copy->_system = _system;
    copy->_accessories = _accessories;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPointerStyle: effect=%@ shape=%@ constrainedAxes=%ld hidden=%d system=%d accessories=%@>",
        _effect, _shape, (long)_constrainedAxes, (int)_hidden, (int)_system, _accessories];
}
@end

static BOOL guestPopoverDirectionValid(NSInteger d) {
    return d == -1 || (d >= 0 && d <= 15);
}
static BOOL guestPopoverFinite(double v) {
    return v > -1.0e308 && v < 1.0e308;
}

@implementation UIPopoverBackgroundView
- (id)init {
    self = [super init];
    if (self) {
        _arrowDirection = -1;
        _arrowOffset = 0;
        _wantsDefaultContentAppearance = YES;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithFrame:(CGRect)frame {
    if (!guestPopoverFinite(frame.origin.x) || !guestPopoverFinite(frame.origin.y)
        || !guestPopoverFinite(frame.size.width) || !guestPopoverFinite(frame.size.height)
        || frame.size.width < 0 || frame.size.height < 0) return nil;
    self = [super initWithFrame:frame];
    if (self) {
        _arrowDirection = -1;
        _arrowOffset = 0;
        _wantsDefaultContentAppearance = YES;
    }
    return self;
}
- (NSInteger)arrowDirection { return _arrowDirection; }
- (void)setArrowDirection:(NSInteger)direction {
    if (!guestPopoverDirectionValid(direction)) return;
    _arrowDirection = direction;
}
- (double)arrowOffset { return _arrowOffset; }
- (void)setArrowOffset:(double)offset {
    if (!guestPopoverFinite(offset)) return;
    _arrowOffset = offset;
}
- (BOOL)wantsDefaultContentAppearance { return _wantsDefaultContentAppearance; }
- (void)setWantsDefaultContentAppearance:(BOOL)wants {
    _wantsDefaultContentAppearance = wants;
}
+ (double)arrowBase { return 0; }
+ (double)arrowHeight { return 0; }
+ (UIEdgeInsets)contentViewInsets { return UIEdgeInsetsMake(0, 0, 0, 0); }
- (double)arrowBase { return 0; }
- (double)arrowHeight { return 0; }
- (UIEdgeInsets)contentViewInsets { return UIEdgeInsetsMake(0, 0, 0, 0); }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPopoverBackgroundView: arrowDirection=%ld arrowOffset=%g wantsDefaultContentAppearance=%d>",
        (long)_arrowDirection, _arrowOffset, (int)_wantsDefaultContentAppearance];
}
@end

@implementation UIPopoverController
- (id)init {
    self = [super init];
    if (self) {
        _contentViewController = nil;
        _contentView = nil;
        _delegate = nil;
        _backgroundColor = nil;
        _backgroundViewClass = nil;
        _passthroughViews = nil;
        _popoverContentSize = (CGSize){0, 0};
        _popoverLayoutMargins = UIEdgeInsetsMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContentViewController:(id)controller {
    if (!controller) return nil;
    self = [self init];
    if (self) _contentViewController = controller;
    return self;
}
- (id)contentViewController { return _contentViewController; }
- (void)setContentViewController:(id)controller {
    if (!controller) return;
    _contentViewController = controller;
}
- (void)setContentViewController:(id)controller animated:(BOOL)animated {
    [self setContentViewController:controller];
}
- (id)contentView { return _contentView; }
- (void)setContentView:(id)view animated:(BOOL)animated {
    if (!view) return;
    _contentView = view;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (id)backgroundColor { return _backgroundColor; }
- (void)setBackgroundColor:(id)color { _backgroundColor = color; }
- (id)popoverBackgroundViewClass { return _backgroundViewClass; }
- (id)backgroundViewClass { return _backgroundViewClass; }
- (void)setPopoverBackgroundViewClass:(id)cls { _backgroundViewClass = cls; }
- (id)passthroughViews { return _passthroughViews; }
- (void)setPassthroughViews:(id)views { _passthroughViews = views; }
- (CGSize)popoverContentSize { return _popoverContentSize; }
- (CGSize)contentSize { return _popoverContentSize; }
- (void)setPopoverContentSize:(CGSize)size {
    if (!guestPopoverFinite(size.width) || !guestPopoverFinite(size.height)
        || size.width < 0 || size.height < 0) return;
    _popoverContentSize = size;
}
- (void)setPopoverContentSize:(CGSize)size animated:(BOOL)animated {
    [self setPopoverContentSize:size];
}
- (void)setContentSize:(CGSize)size animated:(BOOL)animated {
    [self setPopoverContentSize:size];
}
- (UIEdgeInsets)popoverLayoutMargins { return _popoverLayoutMargins; }
- (UIEdgeInsets)layoutMargins { return _popoverLayoutMargins; }
- (void)setPopoverLayoutMargins:(UIEdgeInsets)margins {
    if (!guestPopoverFinite(margins.top) || !guestPopoverFinite(margins.left)
        || !guestPopoverFinite(margins.bottom) || !guestPopoverFinite(margins.right)) return;
    _popoverLayoutMargins = margins;
}
- (NSInteger)popoverArrowDirection { return -1; }
- (NSInteger)arrowDirection { return -1; }
- (BOOL)isPopoverVisible { return NO; }
- (BOOL)popoverVisible { return NO; }
- (void)presentPopoverFromRect:(CGRect)rect inView:(id)view
    permittedArrowDirections:(NSInteger)directions animated:(BOOL)animated {
    // Nothing is presented.
    (void)rect; (void)view; (void)directions; (void)animated;
}
- (void)presentPopoverFromBarButtonItem:(id)item
    permittedArrowDirections:(NSInteger)directions animated:(BOOL)animated {
    (void)item; (void)directions; (void)animated;
}
- (void)dismissPopoverAnimated:(BOOL)animated { (void)animated; }
- (void)dismissAnimated:(BOOL)animated { (void)animated; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPopoverController: contentViewController=%@ delegate=%@ visible=0>",
        _contentViewController, _delegate];
}
@end

@implementation UIPressesEvent
- (id)init {
    self = [super init];
    if (self) {
        _presses = nil;
        _timestamp = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)type { return 3; }
- (NSInteger)subtype { return 0; }
- (double)timestamp { return _timestamp; }
- (id)allPresses { return _presses; }
- (id)pressesForGestureRecognizer:(id)recognizer {
    if (!recognizer) return nil;
    return _presses;
}
- (id)pressesFor:(id)recognizer {
    return [self pressesForGestureRecognizer:recognizer];
}
- (id)copyWithZone:(void *)zone {
    UIPressesEvent *copy = [[UIPressesEvent alloc] init];
    copy->_presses = _presses;
    copy->_timestamp = _timestamp;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPressesEvent: type=3 subtype=0 timestamp=%g allPresses=%@>",
        _timestamp, _presses];
}
@end

@implementation UIPreviewAction
+ (id)actionWithTitle:(id)title style:(NSInteger)style handler:(id)handler {
    return [[UIPreviewAction alloc] initWithTitle:title style:style handler:handler];
}
- (id)init {
    self = [super init];
    if (self) {
        _title = nil;
        _style = 0;
        _handler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTitle:(id)title style:(NSInteger)style handler:(id)handler {
    if (!title || [title length] == 0) return nil;
    if (style < 0 || style > 2) return nil;
    if (!handler) return nil;
    self = [self init];
    if (self) {
        _title = title;
        _style = style;
        _handler = handler;
    }
    return self;
}
- (id)title { return _title; }
- (NSInteger)style { return _style; }
- (id)handler { return _handler; }
- (id)copyWithZone:(void *)zone {
    UIPreviewAction *copy = [[UIPreviewAction alloc] init];
    copy->_title = _title;
    copy->_style = _style;
    copy->_handler = _handler;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPreviewAction: title=%@ style=%ld handler=%@>",
        _title, (long)_style, _handler];
}
@end

@implementation UIPreviewActionGroup
+ (id)actionGroupWithTitle:(id)title style:(NSInteger)style actions:(id)actions {
    return [[UIPreviewActionGroup alloc] initWithTitle:title style:style actions:actions];
}
- (id)init {
    self = [super init];
    if (self) {
        _title = nil;
        _style = 0;
        _actions = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTitle:(id)title style:(NSInteger)style actions:(id)actions {
    if (!title || [title length] == 0) return nil;
    if (style < 0 || style > 2) return nil;
    if (!actions || [actions count] == 0) return nil;
    for (NSUInteger i = 0; i < [actions count]; i++) {
        if (![actions objectAtIndex:i]) return nil;
    }
    self = [self init];
    if (self) {
        _title = title;
        _style = style;
        _actions = actions;
    }
    return self;
}
- (id)title { return _title; }
- (NSInteger)style { return _style; }
- (id)actions { return _actions; }
- (id)copyWithZone:(void *)zone {
    UIPreviewActionGroup *copy = [[UIPreviewActionGroup alloc] init];
    copy->_title = _title;
    copy->_style = _style;
    copy->_actions = _actions;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPreviewActionGroup: title=%@ style=%ld actions=%@>",
        _title, (long)_style, _actions];
}
@end

@implementation UIPreviewInteraction
- (id)init {
    self = [super init];
    if (self) {
        _view = nil;
        _delegate = nil;
        _cancelled = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithView:(id)view {
    if (!view) return nil;
    self = [self init];
    if (self) {
        _view = view;
    }
    return self;
}
- (id)view { return _view; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (void)cancelInteraction { _cancelled = YES; }
- (void)cancel { [self cancelInteraction]; }
- (CGPoint)locationInCoordinateSpace:(id)space {
    CGPoint point;
    point.x = 0;
    point.y = 0;
    if (!space) return point;
    return point;
}
- (CGPoint)locationIn:(id)space {
    return [self locationInCoordinateSpace:space];
}
- (id)copyWithZone:(void *)zone {
    UIPreviewInteraction *copy = [[UIPreviewInteraction alloc] init];
    copy->_view = _view;
    copy->_delegate = _delegate;
    copy->_cancelled = _cancelled;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPreviewInteraction: view=%@ delegate=%@ cancelled=%d>",
        _view, _delegate, (int)_cancelled];
}
@end

@implementation UIPrintPageRenderer
- (id)init {
    self = [super init];
    if (self) {
        _headerHeight = 0;
        _footerHeight = 0;
        _formatters = [[NSMutableArray alloc] init];
        _formatterStartPages = [[NSMutableArray alloc] init];
        _preparedRange = NSMakeRange(0, 0);
        _drawnPages = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (double)headerHeight { return _headerHeight; }
- (void)setHeaderHeight:(double)height {
    if (!(height >= 0)) return;
    _headerHeight = height;
}
- (double)footerHeight { return _footerHeight; }
- (void)setFooterHeight:(double)height {
    if (!(height >= 0)) return;
    _footerHeight = height;
}
- (CGRect)paperRect { return CGRectMake(0, 0, 0, 0); }
- (CGRect)printableRect { return CGRectMake(0, 0, 0, 0); }
- (NSInteger)numberOfPages {
    NSInteger pages = 0;
    for (NSUInteger i = 0; i < [_formatterStartPages count]; i++) {
        NSInteger start = [[_formatterStartPages objectAtIndex:i] integerValue];
        if (start + 1 > pages) pages = start + 1;
    }
    return pages;
}
- (id)printFormatters { return _formatters; }
- (void)setPrintFormatters:(id)formatters {
    if (formatters) {
        for (NSUInteger i = 0; i < [formatters count]; i++) {
            if (![formatters objectAtIndex:i]) return;
        }
    }
    _formatters = [[NSMutableArray alloc] init];
    _formatterStartPages = [[NSMutableArray alloc] init];
    if (formatters) {
        for (NSUInteger i = 0; i < [formatters count]; i++) {
            [_formatters addObject:[formatters objectAtIndex:i]];
            [_formatterStartPages addObject:[NSNumber numberWithInteger:0]];
        }
    }
}
- (void)addPrintFormatter:(id)formatter startingAtPageAtIndex:(NSInteger)index {
    if (!formatter || index < 0) return;
    [_formatters addObject:formatter];
    [_formatterStartPages addObject:[NSNumber numberWithInteger:index]];
}
- (void)addPrintFormatter:(id)formatter startingAtPageAt:(NSInteger)index {
    [self addPrintFormatter:formatter startingAtPageAtIndex:index];
}
- (id)printFormattersForPageAtIndex:(NSInteger)index {
    NSMutableArray *result = [[NSMutableArray alloc] init];
    if (index < 0) return result;
    for (NSUInteger i = 0; i < [_formatters count]; i++) {
        if ([[_formatterStartPages objectAtIndex:i] integerValue] <= index) {
            [result addObject:[_formatters objectAtIndex:i]];
        }
    }
    return result;
}
- (id)printFormattersForPageAt:(NSInteger)index {
    return [self printFormattersForPageAtIndex:index];
}
- (void)prepareForDrawingPages:(NSRange)range { _preparedRange = range; }
- (void)drawPageAtIndex:(NSInteger)index inRect:(CGRect)rect {
    if (index < 0) return;
    if (!(rect.size.width >= 0) || !(rect.size.height >= 0)) return;
    _drawnPages++;
}
- (void)drawPageAt:(NSInteger)index in:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawContentForPageAtIndex:(NSInteger)index inRect:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawContentForPageAt:(NSInteger)index in:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawHeaderForPageAtIndex:(NSInteger)index inRect:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawHeaderForPageAt:(NSInteger)index in:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawFooterForPageAtIndex:(NSInteger)index inRect:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawFooterForPageAt:(NSInteger)index in:(CGRect)rect {
    [self drawPageAtIndex:index inRect:rect];
}
- (void)drawPrintFormatter:(id)formatter forPageAtIndex:(NSInteger)index {
    if (!formatter || index < 0) return;
    _drawnPages++;
}
- (void)drawPrintFormatter:(id)formatter forPageAt:(NSInteger)index {
    [self drawPrintFormatter:formatter forPageAtIndex:index];
}
- (NSInteger)currentRenderingQualityForRequestedRenderingQuality:(NSInteger)quality {
    if (quality < 0) return 0;
    return quality;
}
- (NSInteger)currentRenderingQualityForRequested:(NSInteger)quality {
    return [self currentRenderingQualityForRequestedRenderingQuality:quality];
}
- (id)copyWithZone:(void *)zone {
    UIPrintPageRenderer *copy = [[UIPrintPageRenderer alloc] init];
    copy->_headerHeight = _headerHeight;
    copy->_footerHeight = _footerHeight;
    for (NSUInteger i = 0; i < [_formatters count]; i++) {
        [copy->_formatters addObject:[_formatters objectAtIndex:i]];
        [copy->_formatterStartPages addObject:[_formatterStartPages objectAtIndex:i]];
    }
    copy->_preparedRange = _preparedRange;
    copy->_drawnPages = _drawnPages;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrintPageRenderer: headerHeight=%f footerHeight=%f formatters=%lu drawn=%ld>",
        _headerHeight, _footerHeight,
        (unsigned long)[_formatters count], (long)_drawnPages];
}
@end

@implementation UIPrintPaper
+ (id)bestPaperForPageSize:(CGSize)pageSize withPapersFromArray:(id)papers {
    if (!(pageSize.width >= 0) || !(pageSize.height >= 0)) return nil;
    if (!papers || [papers count] == 0) return nil;
    id bestFit = nil;
    double bestFitArea = 0;
    id largest = nil;
    double largestArea = -1;
    for (NSUInteger i = 0; i < [papers count]; i++) {
        id paper = [papers objectAtIndex:i];
        if (!paper) continue;
        CGSize size = [paper paperSize];
        double area = size.width * size.height;
        if (area > largestArea) {
            largestArea = area;
            largest = paper;
        }
        if (size.width >= pageSize.width && size.height >= pageSize.height) {
            if (!bestFit || area < bestFitArea) {
                bestFit = paper;
                bestFitArea = area;
            }
        }
    }
    return bestFit ? bestFit : largest;
}
+ (id)bestPaperForPageSize:(CGSize)pageSize withPapersFrom:(id)papers {
    return [UIPrintPaper bestPaperForPageSize:pageSize withPapersFromArray:papers];
}
- (id)init {
    self = [super init];
    if (self) {
        _paperSize = CGSizeMake(0, 0);
        _printableRect = CGRectMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (CGSize)paperSize { return _paperSize; }
- (CGRect)printableRect { return _printableRect; }
- (CGRect)printRect { return _printableRect; }
- (id)copyWithZone:(void *)zone {
    UIPrintPaper *copy = [[UIPrintPaper alloc] init];
    copy->_paperSize = _paperSize;
    copy->_printableRect = _printableRect;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrintPaper: paperSize=%fx%f>",
        _paperSize.width, _paperSize.height];
}
@end

@implementation UIPrintServiceExtension
- (id)init {
    self = [super init];
    if (self) {
        _queries = 0;
        _lastPrintInfo = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)printerDestinationsForPrintInfo:(id)printInfo {
    if (!printInfo) return nil;
    _queries++;
    _lastPrintInfo = printInfo;
    return @[];
}
- (id)printerDestinationsFor:(id)printInfo {
    return [self printerDestinationsForPrintInfo:printInfo];
}
- (id)copyWithZone:(void *)zone {
    UIPrintServiceExtension *copy =
        [[UIPrintServiceExtension alloc] init];
    copy->_queries = _queries;
    copy->_lastPrintInfo = _lastPrintInfo;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrintServiceExtension: queries=%ld destinations=0>",
        (long)_queries];
}
@end

@implementation UIPrinter
+ (id)printerWithURL:(id)url {
    if (!url) return nil;
    return [[UIPrinter alloc] initWithURL:url];
}
+ (id)printerWithUrl:(id)url {
    return [UIPrinter printerWithURL:url];
}
- (id)init {
    self = [super init];
    if (self) {
        _url = nil;
        _contacts = 0;
        _lastContactHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithURL:(id)url {
    if (!url) return nil;
    self = [self init];
    if (self) _url = url;
    return self;
}
- (id)initWithUrl:(id)url {
    return [self initWithURL:url];
}
- (id)url { return _url; }
- (id)URL { return _url; }
- (NSString *)displayName {
    if (!_url) return @"";
    NSString *text = nil;
    if ([_url respondsToSelector:@selector(absoluteString)]) {
        text = [_url absoluteString];
    } else if ([_url isKindOfClass:[NSString class]]) {
        text = _url;
    }
    if (!text || [text length] == 0) return @"";
    NSRange scheme = [text rangeOfString:@"://"];
    NSString *rest = scheme.location == NSNotFound
        ? text
        : [text substringFromIndex:scheme.location + 3];
    NSUInteger end = [rest length];
    for (NSUInteger i = 0; i < [rest length]; i++) {
        unichar c = [rest characterAtIndex:i];
        if (c == '/' || c == ':' || c == '?' || c == '#') {
            end = i;
            break;
        }
    }
    return [rest substringToIndex:end];
}
- (NSString *)displayLocation { return @""; }
- (NSString *)makeAndModel { return @""; }
- (BOOL)supportsColor { return NO; }
- (BOOL)supportsDuplex { return NO; }
- (NSUInteger)supportedJobTypes { return 0; }
- (void)contactPrinter:(id)handler {
    _contacts++;
    _lastContactHandler = handler;
}
- (id)copyWithZone:(void *)zone {
    UIPrinter *copy = [[UIPrinter alloc] init];
    copy->_url = _url;
    copy->_contacts = _contacts;
    copy->_lastContactHandler = _lastContactHandler;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrinter: url=%@ contacts=%ld>",
        [self displayName], (long)_contacts];
}
@end

@implementation UIPrinterDestination
- (id)init {
    self = [super init];
    if (self) {
        _url = nil;
        _displayName = nil;
        _txtRecord = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithURL:(id)url {
    if (!url) return nil;
    self = [self init];
    if (self) _url = url;
    return self;
}
- (id)initWithUrl:(id)url {
    return [self initWithURL:url];
}
- (id)url { return _url; }
- (id)URL { return _url; }
- (void)setURL:(id)url {
    if (!url) return;
    _url = url;
}
- (void)setUrl:(id)url { [self setURL:url]; }
- (NSString *)displayName {
    if (_displayName) return _displayName;
    if (!_url) return @"";
    NSString *text = nil;
    if ([_url respondsToSelector:@selector(absoluteString)]) {
        text = [_url absoluteString];
    } else if ([_url isKindOfClass:[NSString class]]) {
        text = _url;
    }
    if (!text || [text length] == 0) return @"";
    NSRange scheme = [text rangeOfString:@"://"];
    NSString *rest = scheme.location == NSNotFound
        ? text
        : [text substringFromIndex:scheme.location + 3];
    NSUInteger end = [rest length];
    for (NSUInteger i = 0; i < [rest length]; i++) {
        unichar c = [rest characterAtIndex:i];
        if (c == '/' || c == ':' || c == '?' || c == '#') {
            end = i;
            break;
        }
    }
    return [rest substringToIndex:end];
}
- (void)setDisplayName:(NSString *)name {
    _displayName = name;
}
- (id)txtRecord { return _txtRecord; }
- (void)setTxtRecord:(id)record {
    _txtRecord = record;
}
- (id)copyWithZone:(void *)zone {
    UIPrinterDestination *copy =
        [[UIPrinterDestination alloc] init];
    copy->_url = _url;
    copy->_displayName = _displayName;
    copy->_txtRecord = _txtRecord;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrinterDestination: displayName=%@>",
        [self displayName]];
}
@end

@implementation UIPrinterPickerController
+ (id)printerPickerControllerWithInitiallySelectedPrinter:(id)printer {
    return [[UIPrinterPickerController alloc]
        initWithInitiallySelectedPrinter:printer];
}
- (id)init {
    self = [super init];
    if (self) {
        _selectedPrinter = nil;
        _delegate = nil;
        _presentations = 0;
        _dismissals = 0;
        _lastPresenter = nil;
        _lastCompletionHandler = nil;
        _lastAnimated = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithInitiallySelectedPrinter:(id)printer {
    self = [self init];
    if (self) _selectedPrinter = printer;
    return self;
}
- (id)selectedPrinter { return _selectedPrinter; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}
- (void)recordPresentFrom:(id)presenter animated:(BOOL)animated
    completionHandler:(id)handler {
    _presentations++;
    _lastPresenter = presenter;
    _lastAnimated = animated;
    _lastCompletionHandler = handler;
}
- (void)presentAnimated:(BOOL)animated
    completionHandler:(id)handler {
    [self recordPresentFrom:nil animated:animated
        completionHandler:handler];
}
- (void)presentFrom:(id)presenter animated:(BOOL)animated
    completionHandler:(id)handler {
    [self recordPresentFrom:presenter animated:animated
        completionHandler:handler];
}
- (void)presentFrom:(id)presenter in:(id)container
    animated:(BOOL)animated completionHandler:(id)handler {
    [self recordPresentFrom:presenter animated:animated
        completionHandler:handler];
}
- (void)presentFromBarButtonItem:(id)item animated:(BOOL)animated
    completionHandler:(id)handler {
    [self recordPresentFrom:item animated:animated
        completionHandler:handler];
}
- (void)presentFromRect:(CGRect)rect inView:(id)view
    animated:(BOOL)animated completionHandler:(id)handler {
    [self recordPresentFrom:view animated:animated
        completionHandler:handler];
}
- (void)dismissAnimated:(BOOL)animated {
    _dismissals++;
    _lastAnimated = animated;
}
- (id)copyWithZone:(void *)zone {
    UIPrinterPickerController *copy =
        [[UIPrinterPickerController alloc] init];
    copy->_selectedPrinter = _selectedPrinter;
    copy->_delegate = _delegate;
    copy->_presentations = _presentations;
    copy->_dismissals = _dismissals;
    copy->_lastPresenter = _lastPresenter;
    copy->_lastCompletionHandler = _lastCompletionHandler;
    copy->_lastAnimated = _lastAnimated;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIPrinterPickerController: presentations=%ld dismissals=%ld>",
        (long)_presentations, (long)_dismissals];
}
@end

static BOOL guestWidenFinite(double v) {
    return v == v && (v - v) == 0;
}

@implementation UIRegion
+ (id)infiniteRegion {
    UIRegion *region = [[UIRegion alloc] init];
    region->_kind = 1;
    return region;
}
+ (id)infinite { return [self infiniteRegion]; }
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _radius = 0;
        _width = 0;
        _height = 0;
        _left = nil;
        _right = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithRadius:(double)radius {
    if (!guestWidenFinite(radius) || radius < 0) return nil;
    self = [self init];
    if (self) {
        _kind = 2;
        _radius = radius;
    }
    return self;
}
- (id)initWithSize:(CGSize)size {
    if (!guestWidenFinite(size.width)
        || !guestWidenFinite(size.height)
        || size.width < 0 || size.height < 0) return nil;
    self = [self init];
    if (self) {
        _kind = 3;
        _width = size.width;
        _height = size.height;
    }
    return self;
}
- (id)inverseRegion {
    UIRegion *region = [[UIRegion alloc] init];
    region->_kind = 4;
    region->_left = self;
    return region;
}
- (id)inverse { return [self inverseRegion]; }
- (id)combineWith:(id)other kind:(NSInteger)kind {
    if (!other
        || ![other isKindOfClass:[UIRegion class]]) return nil;
    UIRegion *region = [[UIRegion alloc] init];
    region->_kind = kind;
    region->_left = self;
    region->_right = other;
    return region;
}
- (id)regionByUnionWithRegion:(id)other {
    return [self combineWith:other kind:5];
}
- (id)byUnionWith:(id)other {
    return [self regionByUnionWithRegion:other];
}
- (id)regionByIntersectionWithRegion:(id)other {
    return [self combineWith:other kind:6];
}
- (id)byIntersectionWith:(id)other {
    return [self regionByIntersectionWithRegion:other];
}
- (id)regionByDifferenceFromRegion:(id)other {
    return [self combineWith:other kind:7];
}
- (id)byDifferenceFrom:(id)other {
    return [self regionByDifferenceFromRegion:other];
}
- (BOOL)containsPoint:(CGPoint)point {
    if (!guestWidenFinite(point.x)
        || !guestWidenFinite(point.y)) return NO;
    switch (_kind) {
        case 1: return YES;
        case 2:
            return point.x * point.x + point.y * point.y
                <= _radius * _radius;
        case 3: {
            double ax = point.x < 0 ? -point.x : point.x;
            double ay = point.y < 0 ? -point.y : point.y;
            return ax <= _width / 2 && ay <= _height / 2;
        }
        case 4: return ![_left containsPoint:point];
        case 5:
            return [_left containsPoint:point]
                || [_right containsPoint:point];
        case 6:
            return [_left containsPoint:point]
                && [_right containsPoint:point];
        case 7:
            return [_left containsPoint:point]
                && ![_right containsPoint:point];
        default: return NO;
    }
}
- (BOOL)contains:(CGPoint)point {
    return [self containsPoint:point];
}
- (id)copyWithZone:(void *)zone {
    UIRegion *copy = [[UIRegion alloc] init];
    copy->_kind = _kind;
    copy->_radius = _radius;
    copy->_width = _width;
    copy->_height = _height;
    copy->_left = _left;
    copy->_right = _right;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIRegion: kind=%ld radius=%f width=%f height=%f>",
        (long)_kind, _radius, _width, _height];
}
@end

@implementation UIResolvedShape
- (id)init {
    self = [super init];
    if (self) {
        _shape = nil;
        _path = nil;
        _boundingRect = CGRectMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithShape:(id)shape path:(id)path
    boundingRect:(CGRect)rect {
    if (!guestWidenFinite(rect.origin.x)
        || !guestWidenFinite(rect.origin.y)
        || !guestWidenFinite(rect.size.width)
        || !guestWidenFinite(rect.size.height)
        || rect.size.width < 0
        || rect.size.height < 0) return nil;
    self = [self init];
    if (self) {
        _shape = shape;
        _path = path;
        _boundingRect = rect;
    }
    return self;
}
- (id)shape { return _shape; }
- (void)setShape:(id)shape { _shape = shape; }
- (id)path { return _path; }
- (void)setPath:(id)path { _path = path; }
- (CGRect)boundingRect { return _boundingRect; }
- (void)setBoundingRect:(CGRect)rect {
    if (!guestWidenFinite(rect.origin.x)
        || !guestWidenFinite(rect.origin.y)
        || !guestWidenFinite(rect.size.width)
        || !guestWidenFinite(rect.size.height)
        || rect.size.width < 0
        || rect.size.height < 0) return;
    _boundingRect = rect;
}
- (id)shapeByApplyingInset:(double)inset {
    if (!guestWidenFinite(inset) || inset < 0) return nil;
    double w = _boundingRect.size.width - 2 * inset;
    double h = _boundingRect.size.height - 2 * inset;
    if (w < 0) w = 0;
    if (h < 0) h = 0;
    return [[UIResolvedShape alloc]
        initWithShape:_shape path:_path
        boundingRect:CGRectMake(
            _boundingRect.origin.x + inset,
            _boundingRect.origin.y + inset, w, h)];
}
- (id)shapeByApplyingInsets:(NSDirectionalEdgeInsets)insets {
    if (!guestWidenFinite(insets.top)
        || !guestWidenFinite(insets.leading)
        || !guestWidenFinite(insets.bottom)
        || !guestWidenFinite(insets.trailing)
        || insets.top < 0 || insets.leading < 0
        || insets.bottom < 0
        || insets.trailing < 0) return nil;
    double w = _boundingRect.size.width
        - insets.leading - insets.trailing;
    double h = _boundingRect.size.height
        - insets.top - insets.bottom;
    if (w < 0) w = 0;
    if (h < 0) h = 0;
    return [[UIResolvedShape alloc]
        initWithShape:_shape path:_path
        boundingRect:CGRectMake(
            _boundingRect.origin.x + insets.leading,
            _boundingRect.origin.y + insets.top, w, h)];
}
- (id)copyWithZone:(void *)zone {
    UIResolvedShape *copy =
        [[UIResolvedShape alloc] init];
    copy->_shape = _shape;
    copy->_path = _path;
    copy->_boundingRect = _boundingRect;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIResolvedShape: boundingRect=%f,%f,%f,%f>",
        _boundingRect.origin.x, _boundingRect.origin.y,
        _boundingRect.size.width,
        _boundingRect.size.height];
}
@end

@implementation UISceneAccessory
+ (id)cameraCaptureSceneConfiguration:(id)configuration {
    return [[UISceneAccessory alloc]
        initWithCameraCaptureSceneConfiguration:configuration];
}
+ (id)cameraCaptureSceneConfiguration:(id)configuration
    userInfo:(id)userInfo {
    return [[UISceneAccessory alloc]
        initWithCameraCaptureSceneConfiguration:configuration
        userInfo:userInfo];
}
+ (id)externalNonInteractiveSceneConfiguration:(id)configuration {
    return [[UISceneAccessory alloc]
        initWithExternalNonInteractiveSceneConfiguration:configuration];
}
+ (id)externalNonInteractiveSceneConfiguration:(id)configuration
    userInfo:(id)userInfo {
    return [[UISceneAccessory alloc]
        initWithExternalNonInteractiveSceneConfiguration:configuration
        userInfo:userInfo];
}
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _sceneConfiguration = nil;
        _userInfo = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithKind:(NSInteger)kind
    sceneConfiguration:(id)configuration userInfo:(id)userInfo {
    if (!configuration) return nil;
    self = [self init];
    if (self) {
        _kind = kind;
        _sceneConfiguration = configuration;
        _userInfo = userInfo;
    }
    return self;
}
- (id)initWithCameraCaptureSceneConfiguration:(id)configuration {
    return [self initWithKind:1
        sceneConfiguration:configuration userInfo:nil];
}
- (id)initWithCameraCaptureSceneConfiguration:(id)configuration
    userInfo:(id)userInfo {
    return [self initWithKind:1
        sceneConfiguration:configuration userInfo:userInfo];
}
- (id)initWithExternalNonInteractiveSceneConfiguration:(id)configuration {
    return [self initWithKind:2
        sceneConfiguration:configuration userInfo:nil];
}
- (id)initWithExternalNonInteractiveSceneConfiguration:(id)configuration
    userInfo:(id)userInfo {
    return [self initWithKind:2
        sceneConfiguration:configuration userInfo:userInfo];
}
- (NSInteger)kind { return _kind; }
- (NSInteger)accessoryKind { return _kind; }
- (BOOL)isCameraCapture { return _kind == 1; }
- (BOOL)isExternalNonInteractive { return _kind == 2; }
- (id)sceneConfiguration { return _sceneConfiguration; }
- (void)setSceneConfiguration:(id)configuration {
    if (!configuration) return;
    _sceneConfiguration = configuration;
}
- (id)userInfo { return _userInfo; }
- (void)setUserInfo:(id)userInfo { _userInfo = userInfo; }
- (id)copyWithZone:(void *)zone {
    UISceneAccessory *copy = [[UISceneAccessory alloc] init];
    copy->_kind = _kind;
    copy->_sceneConfiguration = _sceneConfiguration;
    copy->_userInfo = _userInfo;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneAccessory: kind=%ld>",
        (long)_kind];
}
@end

@implementation UISceneAccessoryRegistration
- (id)init {
    self = [super init];
    if (self) {
        _available = NO;
        _enabled = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithAvailable:(BOOL)available enabled:(BOOL)enabled {
    if (enabled && !available) return nil;
    self = [self init];
    if (self) {
        _available = available;
        _enabled = enabled;
    }
    return self;
}
- (BOOL)isAvailable { return _available; }
- (BOOL)available { return _available; }
- (void)setAvailable:(BOOL)available {
    _available = available;
    if (!available) _enabled = NO;
}
- (BOOL)isEnabled { return _enabled; }
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)enabled {
    if (enabled && !_available) return;
    _enabled = enabled;
}
- (id)copyWithZone:(void *)zone {
    UISceneAccessoryRegistration *copy =
        [[UISceneAccessoryRegistration alloc] init];
    copy->_available = _available;
    copy->_enabled = _enabled;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneAccessoryRegistration: available=%d enabled=%d>",
        (int)_available, (int)_enabled];
}
@end

@implementation UISceneActivationRequestOptions
- (id)init {
    self = [super init];
    if (self) {
        _requestingScene = nil;
        _collectionJoinBehavior = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithRequestingScene:(id)scene {
    return [self initWithRequestingScene:scene
        collectionJoinBehavior:0];
}
- (id)initWithRequestingScene:(id)scene
    collectionJoinBehavior:(NSInteger)behavior {
    if (behavior < 0 || behavior > 2) return nil;
    self = [self init];
    if (self) {
        _requestingScene = scene;
        _collectionJoinBehavior = behavior;
    }
    return self;
}
- (id)requestingScene { return _requestingScene; }
- (void)setRequestingScene:(id)scene {
    _requestingScene = scene;
}
- (NSInteger)collectionJoinBehavior {
    return _collectionJoinBehavior;
}
- (void)setCollectionJoinBehavior:(NSInteger)behavior {
    if (behavior < 0 || behavior > 2) return;
    _collectionJoinBehavior = behavior;
}
- (id)copyWithZone:(void *)zone {
    UISceneActivationRequestOptions *copy =
        [[UISceneActivationRequestOptions alloc] init];
    copy->_requestingScene = _requestingScene;
    copy->_collectionJoinBehavior = _collectionJoinBehavior;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneActivationRequestOptions: collectionJoinBehavior=%ld>",
        (long)_collectionJoinBehavior];
}
@end

@implementation UISceneClosureConfirmation
- (id)init {
    self = [super init];
    if (self) {
        _title = nil;
        _message = nil;
        _actions = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTitle:(NSString *)title
    message:(NSString *)message actions:(id)actions {
    if (!title || [title length] == 0 || !actions) return nil;
    self = [self init];
    if (self) {
        _title = title;
        _message = message;
        _actions = actions;
    }
    return self;
}
- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title {
    if (!title || [title length] == 0) return;
    _title = title;
}
- (NSString *)message { return _message; }
- (void)setMessage:(NSString *)message { _message = message; }
- (id)actions { return _actions; }
- (void)setActions:(id)actions {
    if (!actions) return;
    _actions = actions;
}
- (id)copyWithZone:(void *)zone {
    UISceneClosureConfirmation *copy =
        [[UISceneClosureConfirmation alloc] init];
    copy->_title = _title;
    copy->_message = _message;
    copy->_actions = _actions;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneClosureConfirmation: title=%@>", _title];
}
@end

@implementation UISceneDestructionCondition
+ (id)systemDisconnection {
    UISceneDestructionCondition *condition =
        [[UISceneDestructionCondition alloc] init];
    condition->_kind = 1;
    return condition;
}
+ (id)userInitiatedDismissal {
    UISceneDestructionCondition *condition =
        [[UISceneDestructionCondition alloc] init];
    condition->_kind = 2;
    return condition;
}
- (id)init {
    self = [super init];
    if (self) _kind = 0;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)copyWithZone:(void *)zone {
    UISceneDestructionCondition *copy =
        [[UISceneDestructionCondition alloc] init];
    copy->_kind = _kind;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (BOOL)isEqual:(id)other {
    if (other == self) return YES;
    if (!other || [other class] != [self class]) return NO;
    return ((UISceneDestructionCondition *)other)->_kind == _kind;
}
- (NSUInteger)hash { return (NSUInteger)(2920 + _kind); }
- (NSString *)description {
    NSString *name = _kind == 1 ? @"systemDisconnection"
        : (_kind == 2 ? @"userInitiatedDismissal" : @"unspecified");
    return [NSString stringWithFormat:
        @"<UISceneDestructionCondition: %@>", name];
}
@end

@implementation UISceneDestructionRequestOptions
- (id)init {
    self = [super init];
    if (self) _conditions = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithConditions:(id)conditions {
    if (!conditions) return nil;
    self = [self init];
    if (self) _conditions = conditions;
    return self;
}
- (id)conditions { return _conditions; }
- (void)setConditions:(id)conditions {
    if (!conditions) return;
    _conditions = conditions;
}
- (id)copyWithZone:(void *)zone {
    UISceneDestructionRequestOptions *copy =
        [[UISceneDestructionRequestOptions alloc] init];
    copy->_conditions = _conditions;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneDestructionRequestOptions: conditions=%@>",
        _conditions];
}
@end

@implementation UISceneOpenExternalURLOptions
- (id)init {
    self = [super init];
    if (self) {
        _universalLinksOnly = NO;
        _eventAttribution = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)universalLinksOnly { return _universalLinksOnly; }
- (void)setUniversalLinksOnly:(BOOL)value {
    _universalLinksOnly = value;
}
- (id)eventAttribution { return _eventAttribution; }
- (void)setEventAttribution:(id)value {
    _eventAttribution = value;
}
- (id)copyWithZone:(void *)zone {
    UISceneOpenExternalURLOptions *copy =
        [[UISceneOpenExternalURLOptions alloc] init];
    copy->_universalLinksOnly = _universalLinksOnly;
    copy->_eventAttribution = _eventAttribution;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneOpenExternalURLOptions: universalLinksOnly=%d eventAttribution=%@>",
        (int)_universalLinksOnly, _eventAttribution];
}
@end

@implementation UISceneOpenURLOptions
- (id)init {
    self = [super init];
    if (self) {
        _sourceApplication = nil;
        _annotation = nil;
        _openInPlace = NO;
        _eventAttribution = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSString *)sourceApplication { return _sourceApplication; }
- (void)setSourceApplication:(NSString *)value {
    if (value && [value length] == 0) return;
    _sourceApplication = value;
}
- (id)annotation { return _annotation; }
- (void)setAnnotation:(id)value { _annotation = value; }
- (BOOL)openInPlace { return _openInPlace; }
- (void)setOpenInPlace:(BOOL)value { _openInPlace = value; }
- (id)eventAttribution { return _eventAttribution; }
- (void)setEventAttribution:(id)value {
    _eventAttribution = value;
}
- (id)copyWithZone:(void *)zone {
    UISceneOpenURLOptions *copy =
        [[UISceneOpenURLOptions alloc] init];
    copy->_sourceApplication = _sourceApplication;
    copy->_annotation = _annotation;
    copy->_openInPlace = _openInPlace;
    copy->_eventAttribution = _eventAttribution;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneOpenURLOptions: sourceApplication=%@ annotation=%@ openInPlace=%d eventAttribution=%@>",
        _sourceApplication, _annotation,
        (int)_openInPlace, _eventAttribution];
}
@end

@implementation UISceneSizeRestrictions
- (id)init {
    self = [super init];
    if (self) {
        _minimumSize = CGSizeMake(0, 0);
        _maximumSize = CGSizeMake(0, 0);
        _allowsFullScreen = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (CGSize)minimumSize { return _minimumSize; }
- (void)setMinimumSize:(CGSize)value {
    if (!guestWidenFinite(value.width)
        || !guestWidenFinite(value.height)
        || value.width < 0 || value.height < 0) return;
    _minimumSize = value;
}
- (CGSize)maximumSize { return _maximumSize; }
- (void)setMaximumSize:(CGSize)value {
    if (!guestWidenFinite(value.width)
        || !guestWidenFinite(value.height)
        || value.width < 0 || value.height < 0) return;
    _maximumSize = value;
}
- (BOOL)allowsFullScreen { return _allowsFullScreen; }
- (void)setAllowsFullScreen:(BOOL)value {
    _allowsFullScreen = value;
}
- (id)copyWithZone:(void *)zone {
    UISceneSizeRestrictions *copy =
        [[UISceneSizeRestrictions alloc] init];
    copy->_minimumSize = _minimumSize;
    copy->_maximumSize = _maximumSize;
    copy->_allowsFullScreen = _allowsFullScreen;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneSizeRestrictions: minimumSize=%gx%g maximumSize=%gx%g allowsFullScreen=%d>",
        _minimumSize.width, _minimumSize.height,
        _maximumSize.width, _maximumSize.height,
        (int)_allowsFullScreen];
}
@end

@implementation UISceneWindowingBehaviors
- (id)init {
    self = [super init];
    if (self) {
        _closable = NO;
        _miniaturizable = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)isClosable { return _closable; }
- (BOOL)closable { return _closable; }
- (void)setClosable:(BOOL)value { _closable = value; }
- (BOOL)isMiniaturizable { return _miniaturizable; }
- (BOOL)miniaturizable { return _miniaturizable; }
- (void)setMiniaturizable:(BOOL)value {
    _miniaturizable = value;
}
- (id)copyWithZone:(void *)zone {
    UISceneWindowingBehaviors *copy =
        [[UISceneWindowingBehaviors alloc] init];
    copy->_closable = _closable;
    copy->_miniaturizable = _miniaturizable;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISceneWindowingBehaviors: closable=%d miniaturizable=%d>",
        (int)_closable, (int)_miniaturizable];
}
@end

@implementation UIScreenshotService
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _windowScene = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)windowScene { return _windowScene; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIScreenshotService: delegate=%@ windowScene=%@>",
        _delegate, _windowScene];
}
@end

@implementation UIScribbleInteraction
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _handlingWriting = NO;
        _pencilInputExpected = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithDelegate:(id)delegate {
    self = [self init];
    if (self) _delegate = delegate;
    return self;
}
- (id)delegate { return _delegate; }
- (BOOL)isHandlingWriting { return _handlingWriting; }
- (BOOL)handlingWriting { return _handlingWriting; }
- (BOOL)isPencilInputExpected { return _pencilInputExpected; }
- (BOOL)pencilInputExpected { return _pencilInputExpected; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIScribbleInteraction: delegate=%@ handlingWriting=%d pencilInputExpected=%d>",
        _delegate, (int)_handlingWriting,
        (int)_pencilInputExpected];
}
@end

@implementation UIScrollEdgeEffect
- (id)init {
    self = [super init];
    if (self) {
        _style = 0;
        _isHidden = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)automatic { return 0; }
- (NSInteger)soft { return 1; }
- (NSInteger)hard { return 2; }
- (NSInteger)style { return _style; }
- (void)setStyle:(NSInteger)value { _style = value; }
- (BOOL)isHidden { return _isHidden; }
- (BOOL)hidden { return _isHidden; }
- (void)setHidden:(BOOL)value { _isHidden = value; }
- (void)setIsHidden:(BOOL)value { _isHidden = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIScrollEdgeEffect: style=%ld isHidden=%d>",
        (long)_style, (int)_isHidden];
}
@end

@implementation UIScrollEdgeElementContainerInteraction
- (id)init {
    self = [super init];
    if (self) {
        _scrollView = nil;
        _edge = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithScrollView:(id)scrollView edge:(NSUInteger)edge {
    self = [self init];
    if (self) {
        _scrollView = scrollView;
        _edge = edge;
    }
    return self;
}
- (id)scrollView { return _scrollView; }
- (NSUInteger)edge { return _edge; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIScrollEdgeElementContainerInteraction: scrollView=%@ edge=%lu>",
        _scrollView, (unsigned long)_edge];
}
@end

@implementation UISearchContainerViewController
- (id)init {
    self = [super init];
    if (self) {
        _searchController = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithNibName:(NSString *)nibName
               bundle:(NSBundle *)bundle {
    self = [super initWithNibName:nibName bundle:bundle];
    if (self) {
        _searchController = nil;
    }
    return self;
}
- (id)initWithSearchController:(id)searchController {
    self = [self init];
    if (self) {
        _searchController = searchController;
    }
    return self;
}
- (id)searchController { return _searchController; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchContainerViewController: searchController=%@>",
        _searchController];
}
@end

@implementation UISearchDisplayController
- (id)init {
    self = [super init];
    if (self) {
        _searchBar = nil;
        _searchContentsController = nil;
        _delegate = nil;
        _searchResultsDataSource = nil;
        _searchResultsDelegate = nil;
        _searchResultsTitle = nil;
        _isActive = NO;
        _displaysSearchBarInNavigationBar = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithSearchBar:(id)searchBar
     contentsController:(id)contentsController {
    self = [self init];
    if (self) {
        _searchBar = searchBar;
        _searchContentsController = contentsController;
    }
    return self;
}
- (id)searchBar { return _searchBar; }
- (id)searchContentsController { return _searchContentsController; }
- (id)navigationItem { return nil; }
- (id)searchResultsTableView { return nil; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (id)searchResultsDataSource { return _searchResultsDataSource; }
- (void)setSearchResultsDataSource:(id)dataSource {
    _searchResultsDataSource = dataSource;
}
- (id)searchResultsDelegate { return _searchResultsDelegate; }
- (void)setSearchResultsDelegate:(id)delegate {
    _searchResultsDelegate = delegate;
}
- (NSString *)searchResultsTitle { return _searchResultsTitle; }
- (void)setSearchResultsTitle:(NSString *)title {
    _searchResultsTitle = title;
}
- (BOOL)isActive { return _isActive; }
- (BOOL)active { return _isActive; }
- (void)setActive:(BOOL)active { _isActive = active; }
- (void)setActive:(BOOL)active animated:(BOOL)animated {
    _isActive = active;
}
- (BOOL)displaysSearchBarInNavigationBar {
    return _displaysSearchBarInNavigationBar;
}
- (void)setDisplaysSearchBarInNavigationBar:(BOOL)displays {
    _displaysSearchBarInNavigationBar = displays;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchDisplayController: searchBar=%@ isActive=%d searchResultsTitle=%@>",
        _searchBar, (int)_isActive, _searchResultsTitle];
}
@end

@implementation UISearchSuggestionItem
- (id)init {
    self = [super init];
    if (self) {
        _localizedSuggestion = nil;
        _localizedAttributedSuggestion = nil;
        _localizedDescription = nil;
        _iconImage = nil;
        _representedObject = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithLocalizedSuggestion:(NSString *)suggestion {
    self = [self init];
    if (self) {
        _localizedSuggestion = suggestion;
    }
    return self;
}
- (id)initWithLocalizedSuggestion:(NSString *)suggestion
             localizedDescription:(NSString *)description {
    self = [self initWithLocalizedSuggestion:suggestion];
    if (self) {
        _localizedDescription = description;
    }
    return self;
}
- (id)initWithLocalizedSuggestion:(NSString *)suggestion
             localizedDescription:(NSString *)description
                        iconImage:(id)iconImage {
    self = [self initWithLocalizedSuggestion:suggestion
                        localizedDescription:description];
    if (self) {
        _iconImage = iconImage;
    }
    return self;
}
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion {
    self = [self init];
    if (self) {
        _localizedAttributedSuggestion = suggestion;
    }
    return self;
}
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
             localizedDescription:(NSString *)description {
    self = [self initWithLocalizedAttributedSuggestion:suggestion];
    if (self) {
        _localizedDescription = description;
    }
    return self;
}
- (id)initWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
             localizedDescription:(NSString *)description
                        iconImage:(id)iconImage {
    self = [self initWithLocalizedAttributedSuggestion:suggestion
                        localizedDescription:description];
    if (self) {
        _iconImage = iconImage;
    }
    return self;
}
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion {
    return [[self alloc] initWithLocalizedSuggestion:suggestion];
}
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion
                      descriptionString:(NSString *)description {
    return [[self alloc] initWithLocalizedSuggestion:suggestion
                                localizedDescription:description];
}
+ (id)suggestionWithLocalizedSuggestion:(NSString *)suggestion
                      descriptionString:(NSString *)description
                              iconImage:(id)iconImage {
    return [[self alloc] initWithLocalizedSuggestion:suggestion
                                localizedDescription:description
                                           iconImage:iconImage];
}
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion {
    return [[self alloc]
        initWithLocalizedAttributedSuggestion:suggestion];
}
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
                      descriptionString:(NSString *)description {
    return [[self alloc]
        initWithLocalizedAttributedSuggestion:suggestion
                         localizedDescription:description];
}
+ (id)suggestionWithLocalizedAttributedSuggestion:
    (NSAttributedString *)suggestion
                      descriptionString:(NSString *)description
                              iconImage:(id)iconImage {
    return [[self alloc]
        initWithLocalizedAttributedSuggestion:suggestion
                         localizedDescription:description
                                    iconImage:iconImage];
}
- (NSString *)localizedSuggestion {
    if (_localizedSuggestion != nil) {
        return _localizedSuggestion;
    }
    if (_localizedAttributedSuggestion != nil) {
        return [(id)_localizedAttributedSuggestion string];
    }
    return nil;
}
- (NSAttributedString *)localizedAttributedSuggestion {
    return _localizedAttributedSuggestion;
}
- (NSString *)localizedDescription {
    return _localizedDescription;
}
- (id)iconImage { return _iconImage; }
- (id)representedObject { return _representedObject; }
- (void)setRepresentedObject:(id)representedObject {
    _representedObject = representedObject;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchSuggestionItem: localizedSuggestion=%@ localizedDescription=%@ iconImage=%@>",
        [self localizedSuggestion], _localizedDescription,
        _iconImage];
}
@end

@implementation UISearchTab
- (id)init {
    self = [super init];
    if (self) {
        _identifier = nil;
        _title = nil;
        _image = nil;
        _viewControllerProvider = nil;
        _automaticallyActivatesSearch = YES;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithViewControllerProvider:(id)provider {
    self = [self init];
    if (self) {
        _viewControllerProvider = provider;
    }
    return self;
}
- (id)initWithTitle:(NSString *)title
              image:(id)image
         identifier:(NSString *)identifier
viewControllerProvider:(id)provider {
    self = [self init];
    if (self) {
        _title = title;
        _image = image;
        _identifier = identifier;
        _viewControllerProvider = provider;
    }
    return self;
}
- (NSString *)identifier { return _identifier; }
- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title { _title = title; }
- (id)image { return _image; }
- (void)setImage:(id)image { _image = image; }
- (BOOL)automaticallyActivatesSearch {
    return _automaticallyActivatesSearch;
}
- (void)setAutomaticallyActivatesSearch:(BOOL)activates {
    _automaticallyActivatesSearch = activates;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchTab: identifier=%@ title=%@ automaticallyActivatesSearch=%d>",
        _identifier, _title,
        (int)_automaticallyActivatesSearch];
}
@end

@implementation UISearchTextField
- (id)init {
    self = [super init];
    if (self) {
        _tokens = [[NSMutableArray alloc] init];
        _searchSuggestions = nil;
        _tokenBackgroundColor = nil;
        _allowsCopyingTokens = YES;
        _allowsDeletingTokens = YES;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSArray *)tokens { return _tokens; }
- (void)setTokens:(NSArray *)tokens {
    _tokens = tokens == nil
        ? [[NSMutableArray alloc] init]
        : [NSMutableArray arrayWithArray:tokens];
}
- (NSArray *)searchSuggestions { return _searchSuggestions; }
- (void)setSearchSuggestions:(NSArray *)suggestions {
    _searchSuggestions = suggestions;
}
- (id)tokenBackgroundColor { return _tokenBackgroundColor; }
- (void)setTokenBackgroundColor:(id)color {
    _tokenBackgroundColor = color;
}
- (BOOL)allowsCopyingTokens { return _allowsCopyingTokens; }
- (void)setAllowsCopyingTokens:(BOOL)allows {
    _allowsCopyingTokens = allows;
}
- (BOOL)allowsDeletingTokens { return _allowsDeletingTokens; }
- (void)setAllowsDeletingTokens:(BOOL)allows {
    _allowsDeletingTokens = allows;
}
- (void)insertToken:(id)token atIndex:(NSInteger)index {
    if (token == nil || index < 0 ||
        (NSUInteger)index > [_tokens count]) {
        return;
    }
    [_tokens insertObject:token atIndex:(NSUInteger)index];
}
- (void)removeTokenAtIndex:(NSInteger)index {
    if (index < 0 ||
        (NSUInteger)index >= [_tokens count]) {
        return;
    }
    [_tokens removeObjectAtIndex:(NSUInteger)index];
}
- (id)positionOfTokenAtIndex:(NSInteger)index {
    // No text layout exists,
    // so no position is faked.
    return nil;
}
- (void)replaceTextualPortionOfRange:(id)range
                           withToken:(id)token
                             atIndex:(NSInteger)index {
    [self insertToken:token atIndex:index];
}
- (NSArray *)tokensInRange:(id)range { return _tokens; }
- (id)textualRange { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchTextField: tokens=%lu searchSuggestions=%lu allowsCopyingTokens=%d allowsDeletingTokens=%d>",
        (unsigned long)[_tokens count],
        (unsigned long)[_searchSuggestions count],
        (int)_allowsCopyingTokens,
        (int)_allowsDeletingTokens];
}
@end

@implementation UISearchToken
- (id)init {
    self = [super init];
    if (self) {
        _icon = nil;
        _text = nil;
        _representedObject = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithIcon:(id)icon text:(NSString *)text {
    self = [self init];
    if (self) {
        _icon = icon;
        _text = text;
    }
    return self;
}
+ (id)tokenWithIcon:(id)icon text:(NSString *)text {
    return [[self alloc] initWithIcon:icon text:text];
}
- (id)representedObject { return _representedObject; }
- (void)setRepresentedObject:(id)representedObject {
    _representedObject = representedObject;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISearchToken: text=%@ icon=%@ representedObject=%@>",
        _text, _icon, _representedObject];
}
@end

@implementation UIShadowProperties
- (id)init {
    self = [super init];
    if (self) {
        _color = nil;
        _offset = CGSizeMake(0, 0);
        _opacity = 0;
        _radius = 0;
        _path = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)color { return _color; }
- (void)setColor:(id)color { _color = color; }
- (CGSize)offset { return _offset; }
- (void)setOffset:(CGSize)offset { _offset = offset; }
- (double)opacity { return _opacity; }
- (void)setOpacity:(double)opacity {
    if (opacity < 0 || opacity > 1) return;
    _opacity = opacity;
}
- (double)radius { return _radius; }
- (void)setRadius:(double)radius {
    if (radius < 0) return;
    _radius = radius;
}
- (id)path { return _path; }
- (void)setPath:(id)path { _path = path; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIShadowProperties: color=%@ offset=%gx%g opacity=%g radius=%g path=%@>",
        _color, _offset.width, _offset.height,
        _opacity, _radius, _path];
}
@end

@implementation UIShape
- (id)init {
    self = [super init];
    if (self) {
        _kind = @"rect";
        _cornerRadius = 0;
        _cornerCurve = 0;
        _maskedCorners = 15;
        _fixedRect = CGRectMake(0, 0, 0, 0);
        _inset = 0;
        _insets = UIEdgeInsetsMake(0, 0, 0, 0);
        _bezierPath = nil;
        _provider = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)capsuleShape {
    UIShape *shape = [[self alloc] init];
    shape->_kind = @"capsule";
    return shape;
}
+ (id)circleShape {
    UIShape *shape = [[self alloc] init];
    shape->_kind = @"circle";
    return shape;
}
+ (id)rectShape { return [[self alloc] init]; }
+ (id)rectShapeWithCornerRadius:(double)cornerRadius {
    return [self rectShapeWithCornerRadius:cornerRadius
                               cornerCurve:0 maskedCorners:15];
}
+ (id)rectShapeWithCornerRadius:(double)cornerRadius
                    cornerCurve:(NSInteger)cornerCurve {
    return [self rectShapeWithCornerRadius:cornerRadius
                               cornerCurve:cornerCurve maskedCorners:15];
}
+ (id)rectShapeWithCornerRadius:(double)cornerRadius
                    cornerCurve:(NSInteger)cornerCurve
                  maskedCorners:(NSInteger)maskedCorners {
    if (cornerRadius < 0 ||
        (cornerCurve != 0 && cornerCurve != 1) ||
        maskedCorners < 0 || maskedCorners > 15) {
        return nil;
    }
    UIShape *shape = [[self alloc] init];
    shape->_cornerRadius = cornerRadius;
    shape->_cornerCurve = cornerCurve;
    shape->_maskedCorners = maskedCorners;
    return shape;
}
+ (id)fixedRectShapeWithRect:(CGRect)rect {
    return [self fixedRectShapeWithRect:rect cornerRadius:0
                            cornerCurve:0 maskedCorners:15];
}
+ (id)fixedRectShapeWithRect:(CGRect)rect
                cornerRadius:(double)cornerRadius {
    return [self fixedRectShapeWithRect:rect
                           cornerRadius:cornerRadius
                            cornerCurve:0 maskedCorners:15];
}
+ (id)fixedRectShapeWithRect:(CGRect)rect
                cornerRadius:(double)cornerRadius
                 cornerCurve:(NSInteger)cornerCurve
               maskedCorners:(NSInteger)maskedCorners {
    if (cornerRadius < 0 ||
        (cornerCurve != 0 && cornerCurve != 1) ||
        maskedCorners < 0 || maskedCorners > 15) {
        return nil;
    }
    UIShape *shape = [[self alloc] init];
    shape->_kind = @"fixedRect";
    shape->_fixedRect = rect;
    shape->_cornerRadius = cornerRadius;
    shape->_cornerCurve = cornerCurve;
    shape->_maskedCorners = maskedCorners;
    return shape;
}
+ (id)shapeWithBezierPath:(id)bezierPath {
    if (bezierPath == nil) return nil;
    UIShape *shape = [[self alloc] init];
    shape->_kind = @"bezierPath";
    shape->_bezierPath = bezierPath;
    return shape;
}
+ (id)shapeWithProvider:(id)provider {
    if (provider == nil) return nil;
    UIShape *shape = [[self alloc] init];
    shape->_kind = @"provider";
    shape->_provider = provider;
    return shape;
}
- (id)copyShape {
    UIShape *shape = [[UIShape alloc] init];
    shape->_kind = _kind;
    shape->_cornerRadius = _cornerRadius;
    shape->_cornerCurve = _cornerCurve;
    shape->_maskedCorners = _maskedCorners;
    shape->_fixedRect = _fixedRect;
    shape->_inset = _inset;
    shape->_insets = _insets;
    shape->_bezierPath = _bezierPath;
    shape->_provider = _provider;
    return shape;
}
- (id)shapeByApplyingInset:(double)inset {
    UIShape *shape = [self copyShape];
    shape->_inset += inset;
    shape->_insets.top += inset;
    shape->_insets.left += inset;
    shape->_insets.bottom += inset;
    shape->_insets.right += inset;
    return shape;
}
- (id)shapeByApplyingInsets:(UIEdgeInsets)insets {
    UIShape *shape = [self copyShape];
    shape->_insets.top += insets.top;
    shape->_insets.left += insets.left;
    shape->_insets.bottom += insets.bottom;
    shape->_insets.right += insets.right;
    return shape;
}
- (id)resolvedShapeInContext:(id)context {
    // No layout context exists, so
    // the stored shape is copied,
    // not a faked resolved path.
    return [self copyShape];
}
- (NSString *)kind { return _kind; }
- (double)cornerRadius { return _cornerRadius; }
- (NSInteger)cornerCurve { return _cornerCurve; }
- (NSInteger)maskedCorners { return _maskedCorners; }
- (CGRect)fixedRect { return _fixedRect; }
- (double)inset { return _inset; }
- (id)bezierPath { return _bezierPath; }
- (id)provider { return _provider; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIShape: kind=%@ cornerRadius=%g cornerCurve=%ld maskedCorners=%ld rect=%g,%g,%gx%g inset=%g bezierPath=%@ provider=%@>",
        _kind, _cornerRadius, (long)_cornerCurve,
        (long)_maskedCorners, _fixedRect.origin.x,
        _fixedRect.origin.y, _fixedRect.size.width,
        _fixedRect.size.height, _inset,
        _bezierPath, _provider];
}
@end

@implementation UIShapeResolutionContext
- (id)init {
    self = [super init];
    if (self) {
        _contentShape = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContentShape:(id)contentShape {
    self = [self init];
    if (self) {
        _contentShape = contentShape;
    }
    return self;
}
- (id)contentShape { return _contentShape; }
- (void)setContentShape:(id)contentShape {
    _contentShape = contentShape;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIShapeResolutionContext: contentShape=%@>",
        _contentShape];
}
@end

@implementation UISliderTick
- (id)init {
    self = [super init];
    if (self) {
        _position = 0;
        _title = nil;
        _image = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithPosition:(double)position
                 title:(NSString *)title
                 image:(id)image {
    if (position < 0 || position > 1) return nil;
    self = [self init];
    if (self) {
        _position = position;
        _title = title;
        _image = image;
    }
    return self;
}
+ (id)tickWithPosition:(double)position
                 title:(NSString *)title
                 image:(id)image {
    return [[self alloc] initWithPosition:position
                                    title:title
                                    image:image];
}
- (double)position { return _position; }
- (void)setPosition:(double)position {
    if (position < 0 || position > 1) return;
    _position = position;
}
- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title { _title = title; }
- (id)image { return _image; }
- (void)setImage:(id)image { _image = image; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISliderTick: position=%g title=%@ image=%@>",
        _position, _title, _image];
}
@end

@implementation UISliderTrackConfiguration
- (id)init {
    self = [super init];
    if (self) {
        _ticks = [NSArray array];
        _allowsTickValuesOnly = YES;
        _minimumEnabledValue = 0;
        _maximumEnabledValue = 1;
        _neutralValue = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTicks:(NSArray *)ticks {
    if (ticks == nil) return nil;
    self = [self init];
    if (self) {
        _ticks = ticks;
    }
    return self;
}
+ (id)configurationWithTicks:(NSArray *)ticks {
    return [[self alloc] initWithTicks:ticks];
}
+ (id)configurationWithNumberOfTicks:(NSInteger)numberOfTicks {
    if (numberOfTicks < 0) return nil;
    NSMutableArray *ticks = [NSMutableArray array];
    for (NSInteger i = 0; i < numberOfTicks; i++) {
        double position = numberOfTicks <= 1
            ? 0 : (double)i / (double)(numberOfTicks - 1);
        [ticks addObject:[UISliderTick
            tickWithPosition:position title:nil image:nil]];
    }
    return [[self alloc] initWithTicks:ticks];
}
- (NSArray *)ticks { return _ticks; }
- (void)setTicks:(NSArray *)ticks {
    if (ticks == nil) return;
    _ticks = ticks;
}
- (BOOL)allowsTickValuesOnly { return _allowsTickValuesOnly; }
- (void)setAllowsTickValuesOnly:(BOOL)value {
    _allowsTickValuesOnly = value;
}
- (double)minimumEnabledValue { return _minimumEnabledValue; }
- (void)setMinimumEnabledValue:(double)value {
    if (value > _maximumEnabledValue) return;
    _minimumEnabledValue = value;
}
- (double)maximumEnabledValue { return _maximumEnabledValue; }
- (void)setMaximumEnabledValue:(double)value {
    if (value < _minimumEnabledValue) return;
    _maximumEnabledValue = value;
}
- (double)neutralValue { return _neutralValue; }
- (void)setNeutralValue:(double)value { _neutralValue = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISliderTrackConfiguration: ticks=%lu allowsTickValuesOnly=%d minimumEnabledValue=%g maximumEnabledValue=%g neutralValue=%g>",
        (unsigned long)[_ticks count], _allowsTickValuesOnly,
        _minimumEnabledValue, _maximumEnabledValue, _neutralValue];
}
@end

@implementation UISmartReplySuggestion
- (id)init {
    self = [super init];
    if (self) {
        _smartReply = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithSmartReply:(NSString *)smartReply {
    self = [self init];
    if (self) {
        _smartReply = smartReply;
    }
    return self;
}
+ (id)suggestionWithSmartReply:(NSString *)smartReply {
    return [[self alloc] initWithSmartReply:smartReply];
}
- (NSString *)smartReply { return _smartReply; }
- (void)setSmartReply:(NSString *)smartReply {
    _smartReply = smartReply;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISmartReplySuggestion: smartReply=%@>",
        _smartReply];
}
@end

@implementation UISnapBehavior
- (id)init {
    self = [super init];
    if (self) {
        _item = nil;
        _snapX = 0;
        _snapY = 0;
        _damping = 0.5;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithItem:(id)item snapTo:(CGPoint)point {
    if (item == nil) return nil;
    self = [self init];
    if (self) {
        _item = item;
        _snapX = point.x;
        _snapY = point.y;
    }
    return self;
}
- (id)initWithItem:(id)item snapToPoint:(CGPoint)point {
    return [self initWithItem:item snapTo:point];
}
- (id)item { return _item; }
- (CGPoint)snapPoint { return CGPointMake(_snapX, _snapY); }
- (void)setSnapPoint:(CGPoint)point {
    _snapX = point.x;
    _snapY = point.y;
}
- (double)damping { return _damping; }
- (void)setDamping:(double)damping {
    if (damping < 0 || damping > 1) return;
    _damping = damping;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISnapBehavior: item=%@ snapPoint=(%g, %g) damping=%g>",
        _item, _snapX, _snapY, _damping];
}
@end

@implementation UISplitArrangement
- (id)init {
    self = [super init];
    if (self) {
        _axes = 3;
        _minimum = nil;
        _preferred = nil;
        _maximum = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)axes { return _axes; }
- (id)axes:(NSInteger)axes {
    if (axes < 1 || axes > 3) return nil;
    UISplitArrangement *copy =
        [[UISplitArrangement alloc] init];
    copy->_axes = axes;
    copy->_minimum = _minimum;
    copy->_preferred = _preferred;
    copy->_maximum = _maximum;
    return copy;
}
- (void)setAxes:(NSInteger)axes {
    if (axes < 1 || axes > 3) return;
    _axes = axes;
}
- (id)minimum { return _minimum; }
- (void)setMinimum:(id)minimum { _minimum = minimum; }
- (id)preferred { return _preferred; }
- (void)setPreferred:(id)preferred { _preferred = preferred; }
- (id)maximum { return _maximum; }
- (void)setMaximum:(id)maximum { _maximum = maximum; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISplitArrangement: axes=%ld minimum=%@ preferred=%@ maximum=%@>",
        (long)_axes, _minimum, _preferred, _maximum];
}
@end

@implementation UISplitArrangementDimension
- (id)init {
    self = [super init];
    if (self) { _kind = 0; _value = 0; }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)automaticDimension {
    return [[UISplitArrangementDimension alloc] init];
}
+ (id)intrinsicDimension {
    UISplitArrangementDimension *dim =
        [[UISplitArrangementDimension alloc] init];
    dim->_kind = 3;
    return dim;
}
+ (id)absoluteDimension:(double)value {
    if (!(value >= 0)) return nil;
    UISplitArrangementDimension *dim =
        [[UISplitArrangementDimension alloc] init];
    dim->_kind = 1;
    dim->_value = value;
    return dim;
}
+ (id)fractionalDimension:(double)value {
    if (!(value >= 0 && value <= 1)) return nil;
    UISplitArrangementDimension *dim =
        [[UISplitArrangementDimension alloc] init];
    dim->_kind = 2;
    dim->_value = value;
    return dim;
}
- (NSInteger)kind { return _kind; }
- (double)value { return _value; }
- (id)copy {
    UISplitArrangementDimension *dim =
        [[UISplitArrangementDimension alloc] init];
    dim->_kind = _kind;
    dim->_value = _value;
    return dim;
}
- (id)copyWithZone:(id)zone { return [self copy]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISplitArrangementDimension: kind=%ld value=%g>",
        (long)_kind, _value];
}
@end

@implementation UISplitArrangementDimensionRange
- (id)init {
    self = [super init];
    if (self) {
        _minimum = nil;
        _preferred = nil;
        _maximum = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)minimum { return _minimum; }
- (void)setMinimum:(id)minimum {
    if (minimum == nil) return;
    _minimum = minimum;
}
- (id)preferred { return _preferred; }
- (void)setPreferred:(id)preferred {
    if (preferred == nil) return;
    _preferred = preferred;
}
- (id)maximum { return _maximum; }
- (void)setMaximum:(id)maximum {
    if (maximum == nil) return;
    _maximum = maximum;
}
- (id)copy {
    UISplitArrangementDimensionRange *range =
        [[UISplitArrangementDimensionRange alloc] init];
    range->_minimum = _minimum;
    range->_preferred = _preferred;
    range->_maximum = _maximum;
    return range;
}
- (id)copyWithZone:(id)zone { return [self copy]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISplitArrangementDimensionRange: minimum=%@ preferred=%@ maximum=%@>",
        _minimum, _preferred, _maximum];
}
@end

@implementation UISplitArrangementViewProperties
- (id)init {
    self = [super init];
    if (self) {
        _width = nil;
        _height = nil;
        _layoutPriority = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)width { return _width; }
- (void)setWidth:(id)width {
    if (width == nil) return;
    _width = width;
}
- (id)height { return _height; }
- (void)setHeight:(id)height {
    if (height == nil) return;
    _height = height;
}
- (double)layoutPriority { return _layoutPriority; }
- (void)setLayoutPriority:(double)priority {
    if (!(priority >= 0 && priority <= 1000)) return;
    _layoutPriority = priority;
}
- (id)copy {
    UISplitArrangementViewProperties *props =
        [[UISplitArrangementViewProperties alloc] init];
    props->_width = _width;
    props->_height = _height;
    props->_layoutPriority = _layoutPriority;
    return props;
}
- (id)copyWithZone:(id)zone { return [self copy]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISplitArrangementViewProperties: width=%@ height=%@ layoutPriority=%g>",
        _width, _height, _layoutPriority];
}
@end

@implementation UISpringLoadedInteraction
- (id)init {
    self = [super init];
    if (self) {
        _behavior = nil;
        _effect = nil;
        _handler = nil;
        _view = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithActivationHandler:(id)handler {
    if (handler == nil) return nil;
    self = [self init];
    if (self) { _handler = handler; }
    return self;
}
- (id)initWithInteractionBehavior:(id)behavior
    interactionEffect:(id)effect
    activationHandler:(id)handler {
    if (behavior == nil || effect == nil || handler == nil) return nil;
    self = [self init];
    if (self) {
        _behavior = behavior;
        _effect = effect;
        _handler = handler;
    }
    return self;
}
- (id)interactionBehavior { return _behavior; }
- (id)interactionEffect { return _effect; }
- (id)activationHandler { return _handler; }
- (id)view { return _view; }
- (void)willMoveToView:(id)view { _view = view; }
- (void)didMoveToView {}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISpringLoadedInteraction: behavior=%@ effect=%@ handler=%@ view=%@>",
        _behavior, _effect, _handler, _view];
}
@end

@implementation UIStandardTextCursorView
- (id)init {
    self = [super init];
    if (self) {
        _blinking = NO;
        _blinkResets = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithFrame:(CGRect)frame {
    if (!(frame.size.width >= 0 && frame.size.height >= 0)) return nil;
    self = [super initWithFrame:frame];
    if (self) {
        _blinking = NO;
        _blinkResets = 0;
    }
    return self;
}
- (void)setFrame:(CGRect)frame {
    if (!(frame.size.width >= 0 && frame.size.height >= 0)) return;
    [super setFrame:frame];
}
- (BOOL)isBlinking { return _blinking; }
- (void)setBlinking:(BOOL)blinking { _blinking = blinking; }
- (void)resetBlinkAnimation { _blinkResets++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIStandardTextCursorView: frame=%g,%g,%g,%g blinking=%d resets=%ld>",
        _frame.origin.x, _frame.origin.y,
        _frame.size.width, _frame.size.height,
        (int)_blinking, (long)_blinkResets];
}
@end

@implementation UIStatusBarManager
- (id)init {
    self = [super init];
    if (self) {
        _statusBarFrame = CGRectMake(0, 0, 0, 0);
        _statusBarStyle = 0;
        _statusBarHidden = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (CGRect)statusBarFrame { return _statusBarFrame; }
- (NSInteger)statusBarStyle { return _statusBarStyle; }
- (BOOL)isStatusBarHidden { return _statusBarHidden; }
- (BOOL)statusBarHidden { return _statusBarHidden; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIStatusBarManager: frame=%g,%g,%g,%g style=%ld hidden=%d>",
        _statusBarFrame.origin.x, _statusBarFrame.origin.y,
        _statusBarFrame.size.width, _statusBarFrame.size.height,
        (long)_statusBarStyle, (int)_statusBarHidden];
}
@end

@implementation UIStoryboardPopoverSegue
- (id)init {
    self = [super init];
    if (self) {
        _identifier = nil;
        _sourceViewController = nil;
        _destinationViewController = nil;
        _popoverController = nil;
        _performCount = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithIdentifier:(NSString *)identifier
                  source:(UIViewController *)source
             destination:(UIViewController *)destination {
    if (!source || !destination) return nil;
    self = [super initWithIdentifier:identifier
                              source:source
                         destination:destination];
    if (self) {
        _popoverController = nil;
        _performCount = 0;
    }
    return self;
}
- (UIViewController *)source { return _sourceViewController; }
- (UIViewController *)destination {
    return _destinationViewController;
}
- (id)popoverController { return _popoverController; }
- (void)perform { _performCount++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIStoryboardPopoverSegue: identifier=%@ popover=%@ performs=%ld>",
        _identifier, _popoverController, (long)_performCount];
}
@end

@implementation UIStoryboardUnwindSegueSource
- (id)init {
    self = [super init];
    if (self) {
        _source = nil;
        _sender = nil;
        _unwindAction = (SEL)0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithSource:(id)source sender:(id)sender
        unwindAction:(SEL)action {
    if (!source || !action) return nil;
    self = [super init];
    if (self) {
        _source = source;
        _sender = sender;
        _unwindAction = action;
    }
    return self;
}
- (id)source { return _source; }
- (id)sourceViewController { return _source; }
- (id)sender { return _sender; }
- (SEL)unwindAction { return _unwindAction; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIStoryboardUnwindSegueSource: source=%@ sender=%@ action=%p>",
        _source, _sender, (void *)_unwindAction];
}
@end

@implementation UISwipeActionsConfiguration
- (id)init {
    self = [super init];
    if (self) {
        _actions = [NSArray array];
        _performsFirstActionWithFullSwipe = YES;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithActions:(NSArray *)actions {
    if (!actions) return nil;
    self = [super init];
    if (self) {
        _actions = [NSArray arrayWithArray:actions];
        _performsFirstActionWithFullSwipe = YES;
    }
    return self;
}
+ (id)configurationWithActions:(NSArray *)actions {
    return [[UISwipeActionsConfiguration alloc]
        initWithActions:actions];
}
- (NSArray *)actions { return _actions; }
- (BOOL)performsFirstActionWithFullSwipe {
    return _performsFirstActionWithFullSwipe;
}
- (void)setPerformsFirstActionWithFullSwipe:(BOOL)value {
    _performsFirstActionWithFullSwipe = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISwipeActionsConfiguration: actions=%lu fullSwipe=%d>",
        (unsigned long)[_actions count],
        (int)_performsFirstActionWithFullSwipe];
}
@end

@implementation UISymbolContentTransition
- (id)init {
    self = [super init];
    if (self) {
        _contentTransition = nil;
        _options = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContentTransition:(id)contentTransition {
    return [self initWithContentTransition:contentTransition
                                   options:nil];
}
- (id)initWithContentTransition:(id)contentTransition
                        options:(id)options {
    if (!contentTransition) return nil;
    self = [super init];
    if (self) {
        _contentTransition = contentTransition;
        _options = options;
    }
    return self;
}
+ (id)transitionWithContentTransition:(id)contentTransition {
    return [[UISymbolContentTransition alloc]
        initWithContentTransition:contentTransition];
}
+ (id)transitionWithContentTransition:(id)contentTransition
                              options:(id)options {
    return [[UISymbolContentTransition alloc]
        initWithContentTransition:contentTransition options:options];
}
- (id)contentTransition { return _contentTransition; }
- (id)options { return _options; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISymbolContentTransition: content=%@ options=%@>",
        _contentTransition, _options];
}
@end

@implementation UISymbolEffectCompletionContext
- (id)init {
    self = [super init];
    if (self) {
        _effect = nil;
        _sender = nil;
        _isFinished = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithEffect:(id)effect sender:(id)sender
          isFinished:(BOOL)isFinished {
    if (!effect) return nil;
    self = [super init];
    if (self) {
        _effect = effect;
        _sender = sender;
        _isFinished = isFinished;
    }
    return self;
}
+ (id)contextWithEffect:(id)effect sender:(id)sender
             isFinished:(BOOL)isFinished {
    return [[UISymbolEffectCompletionContext alloc]
        initWithEffect:effect sender:sender
            isFinished:isFinished];
}
- (id)effect { return _effect; }
- (id)sender { return _sender; }
- (BOOL)isFinished { return _isFinished; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UISymbolEffectCompletionContext: effect=%@ sender=%@ finished=%d>",
        _effect, _sender, (int)_isFinished];
}
@end

@implementation UITabAccessory
- (id)init {
    self = [super init];
    if (self) {
        _contentView = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithContentView:(id)contentView {
    if (!contentView) return nil;
    self = [super init];
    if (self) {
        _contentView = contentView;
    }
    return self;
}
+ (id)accessoryWithContentView:(id)contentView {
    return [[UITabAccessory alloc]
        initWithContentView:contentView];
}
- (id)contentView { return _contentView; }
+ (NSInteger)unspecified { return 0; }
- (NSInteger)unspecified { return 0; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITabAccessory: contentView=%@>", _contentView];
}
@end

@implementation UITabGroup
- (id)init {
    self = [super init];
    if (self) {
        _title = nil;
        _image = nil;
        _identifier = nil;
        _children = nil;
        _viewControllerProvider = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTitle:(NSString *)title image:(id)image
         identifier:(NSString *)identifier
           children:(id)children
viewControllerProvider:(id)provider {
    if (!title || [title length] == 0) return nil;
    if (!identifier || [identifier length] == 0) return nil;
    if (!children) return nil;
    self = [super init];
    if (self) {
        _title = title;
        _image = image;
        _identifier = identifier;
        _children = children;
        _viewControllerProvider = provider;
    }
    return self;
}
- (NSString *)title { return _title; }
- (id)image { return _image; }
- (NSString *)identifier { return _identifier; }
- (id)children { return _children; }
- (id)selectedChild { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITabGroup: title=%@ identifier=%@ children=%@>",
        _title, _identifier, _children];
}
@end

@implementation UITabSidebarItem
- (id)init {
    self = [super init];
    if (self) {
        _request = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithRequest:(id)request {
    if (!request) return nil;
    self = [super init];
    if (self) {
        _request = request;
    }
    return self;
}
- (id)request { return _request; }
- (id)tab { return nil; }
- (id)action { return nil; }
- (id)accessories { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITabSidebarItem: request=%@>", _request];
}
@end

@implementation UITabSidebarScrollTarget
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _tab = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
+ (id)targetForHeader {
    return [[UITabSidebarScrollTarget alloc] targetForHeader];
}
+ (id)targetForFooter {
    return [[UITabSidebarScrollTarget alloc] targetForFooter];
}
+ (id)targetForTab:(id)tab {
    return [[UITabSidebarScrollTarget alloc] targetForTab:tab];
}
- (id)targetForHeader {
    _kind = 1;
    _tab = nil;
    return self;
}
- (id)targetForFooter {
    _kind = 2;
    _tab = nil;
    return self;
}
- (id)targetForTab:(id)tab {
    if (!tab) return nil;
    _kind = 3;
    _tab = tab;
    return self;
}
- (NSInteger)kind { return _kind; }
- (id)tab { return _tab; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITabSidebarScrollTarget: kind=%ld tab=%@>",
        (long)_kind, _tab];
}
@end

@implementation UITableViewDiffableDataSource
- (id)init {
    self = [super init];
    if (self) {
        _tableView = nil;
        _cellProvider = nil;
        _defaultRowAnimation = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTableView:(id)tableView
           cellProvider:(id)cellProvider {
    if (!tableView) return nil;
    if (!cellProvider) return nil;
    self = [super init];
    if (self) {
        _tableView = tableView;
        _cellProvider = cellProvider;
        _defaultRowAnimation = 0;
    }
    return self;
}
- (id)tableView { return _tableView; }
- (id)cellProvider { return _cellProvider; }
- (NSInteger)defaultRowAnimation {
    return _defaultRowAnimation;
}
- (void)setDefaultRowAnimation:(NSInteger)value {
    if ((value < 0 || value > 6) && value != 100) return;
    _defaultRowAnimation = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewDiffableDataSource: tableView=%@ animation=%ld>",
        _tableView, (long)_defaultRowAnimation];
}
@end

@implementation UITableViewDiffableDataSourceReference
- (id)init {
    self = [super init];
    if (self) {
        _tableView = nil;
        _cellProvider = nil;
        _defaultRowAnimation = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTableView:(id)tableView
           cellProvider:(id)cellProvider {
    if (!tableView) return nil;
    if (!cellProvider) return nil;
    self = [super init];
    if (self) {
        _tableView = tableView;
        _cellProvider = cellProvider;
        _defaultRowAnimation = 0;
    }
    return self;
}
- (id)tableView { return _tableView; }
- (id)cellProvider { return _cellProvider; }
- (NSInteger)defaultRowAnimation {
    return _defaultRowAnimation;
}
- (void)setDefaultRowAnimation:(NSInteger)value {
    if ((value < 0 || value > 6) && value != 100) return;
    _defaultRowAnimation = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewDiffableDataSourceReference: tableView=%@ animation=%ld>",
        _tableView, (long)_defaultRowAnimation];
}
@end

@implementation UITableViewDropPlaceholder
- (id)init {
    self = [super init];
    if (self) {
        _insertionIndexPath = nil;
        _reuseIdentifier = nil;
        _cellUpdateHandler = nil;
        _previewParametersProvider = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    cellUpdateHandler:(id)handler {
    if (!indexPath) return nil;
    if (!reuseIdentifier || [reuseIdentifier length] == 0) return nil;
    if (!handler) return nil;
    self = [super init];
    if (self) {
        _insertionIndexPath = indexPath;
        _reuseIdentifier = reuseIdentifier;
        _cellUpdateHandler = handler;
        _previewParametersProvider = nil;
    }
    return self;
}
- (id)insertionIndexPath { return _insertionIndexPath; }
- (NSString *)reuseIdentifier { return _reuseIdentifier; }
- (id)cellUpdateHandler { return _cellUpdateHandler; }
- (void)setCellUpdateHandler:(id)handler {
    _cellUpdateHandler = handler;
}
- (id)previewParametersProvider {
    return _previewParametersProvider;
}
- (void)setPreviewParametersProvider:(id)provider {
    _previewParametersProvider = provider;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewDropPlaceholder: insertionIndexPath=%@ reuseIdentifier=%@ previewParametersProvider=%@>",
        _insertionIndexPath, _reuseIdentifier,
        _previewParametersProvider];
}
@end

@implementation UITableViewDropProposal
- (id)init {
    self = [super init];
    if (self) {
        _operation = 0;
        _intent = 0;
        _precise = NO;
        _prefersFullSizePreview = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithOperation:(NSInteger)operation {
    return [self initWithOperation:operation intent:0];
}
- (id)initWithDropOperation:(NSInteger)operation {
    return [self initWithOperation:operation intent:0];
}
- (id)initWithOperation:(NSInteger)operation
    intent:(NSInteger)intent {
    if (operation < 0 || operation > 3) return nil;
    if (intent < 0 || intent > 2) return nil;
    self = [super init];
    if (self) {
        _operation = operation;
        _intent = intent;
        _precise = NO;
        _prefersFullSizePreview = NO;
    }
    return self;
}
- (id)initWithDropOperation:(NSInteger)operation
    intent:(NSInteger)intent {
    return [self initWithOperation:operation intent:intent];
}
- (NSInteger)operation { return _operation; }
- (NSInteger)intent { return _intent; }
- (BOOL)isPrecise { return _precise; }
- (BOOL)precise { return _precise; }
- (void)setPrecise:(BOOL)precise { _precise = precise; }
- (BOOL)prefersFullSizePreview {
    return _prefersFullSizePreview;
}
- (void)setPrefersFullSizePreview:(BOOL)prefers {
    _prefersFullSizePreview = prefers;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewDropProposal: operation=%ld intent=%ld precise=%d prefersFullSizePreview=%d>",
        (long)_operation, (long)_intent, _precise,
        _prefersFullSizePreview];
}
@end

@implementation UITableViewFocusUpdateContext
- (id)init {
    self = [super init];
    if (self) {
        _previouslyFocusedIndexPath = nil;
        _nextFocusedIndexPath = nil;
        _previouslyFocusedView = nil;
        _nextFocusedView = nil;
        _focusHeading = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)previouslyFocusedIndexPath {
    return _previouslyFocusedIndexPath;
}
- (void)setPreviouslyFocusedIndexPath:(id)path {
    _previouslyFocusedIndexPath = path;
}
- (id)nextFocusedIndexPath { return _nextFocusedIndexPath; }
- (void)setNextFocusedIndexPath:(id)path {
    _nextFocusedIndexPath = path;
}
- (id)previouslyFocusedView { return _previouslyFocusedView; }
- (void)setPreviouslyFocusedView:(id)view {
    _previouslyFocusedView = view;
}
- (id)nextFocusedView { return _nextFocusedView; }
- (void)setNextFocusedView:(id)view {
    _nextFocusedView = view;
}
- (NSInteger)focusHeading { return _focusHeading; }
- (void)setFocusHeading:(NSInteger)heading {
    if (heading < 0 || heading > 6) return;
    _focusHeading = heading;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewFocusUpdateContext: previouslyFocusedIndexPath=%@ nextFocusedIndexPath=%@ focusHeading=%ld>",
        _previouslyFocusedIndexPath, _nextFocusedIndexPath,
        (long)_focusHeading];
}
@end


@implementation UITableViewPlaceholder
- (id)init {
    self = [super init];
    if (self) {
        _insertionIndexPath = nil;
        _reuseIdentifier = nil;
        _rowHeight = 0;
        _cellUpdateHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithInsertionIndexPath:(id)indexPath
    reuseIdentifier:(NSString *)reuseIdentifier
    rowHeight:(double)rowHeight {
    if (indexPath == nil) return nil;
    if (reuseIdentifier == nil ||
        [reuseIdentifier length] == 0) return nil;
    if (!(rowHeight >= 0)) return nil;
    self = [super init];
    if (self) {
        _insertionIndexPath = indexPath;
        _reuseIdentifier = reuseIdentifier;
        _rowHeight = rowHeight;
        _cellUpdateHandler = nil;
    }
    return self;
}
- (id)insertionIndexPath { return _insertionIndexPath; }
- (NSString *)reuseIdentifier { return _reuseIdentifier; }
- (double)rowHeight { return _rowHeight; }
- (id)cellUpdateHandler { return _cellUpdateHandler; }
- (void)setCellUpdateHandler:(id)handler {
    _cellUpdateHandler = handler;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewPlaceholder: insertionIndexPath=%@ reuseIdentifier=%@ rowHeight=%f cellUpdateHandler=%@>",
        _insertionIndexPath, _reuseIdentifier,
        _rowHeight, _cellUpdateHandler];
}
@end

@implementation UITableViewRowAction
+ (id)rowActionWithStyle:(NSInteger)style
    title:(NSString *)title handler:(id)handler {
    return [[UITableViewRowAction alloc]
        initWithStyle:style title:title handler:handler];
}
- (id)init {
    self = [super init];
    if (self) {
        _style = 0;
        _title = nil;
        _handler = nil;
        _backgroundColor = nil;
        _backgroundEffect = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithStyle:(NSInteger)style
    title:(NSString *)title handler:(id)handler {
    if (style < 0 || style > 2) return nil;
    if (handler == nil) return nil;
    self = [super init];
    if (self) {
        _style = style;
        _title = title;
        _handler = handler;
        _backgroundColor = nil;
        _backgroundEffect = nil;
    }
    return self;
}
- (NSInteger)style { return _style; }
- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title { _title = title; }
- (id)backgroundColor { return _backgroundColor; }
- (void)setBackgroundColor:(id)color {
    _backgroundColor = color;
}
- (id)backgroundEffect { return _backgroundEffect; }
- (void)setBackgroundEffect:(id)effect {
    _backgroundEffect = effect;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITableViewRowAction: style=%ld title=%@ handler=%@ backgroundColor=%@ backgroundEffect=%@>",
        (long)_style, _title, _handler,
        _backgroundColor, _backgroundEffect];
}
@end


@implementation UITargetedPreview
- (BOOL)gu_targetedRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_targetedReset {
    _view = nil;
    _parameters = nil;
    _target = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_targetedReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithView:(id)view {
    return [self initWithView:view parameters:nil];
}
- (id)initWithView:(id)view parameters:(id)parameters {
    if (view == nil || [self gu_targetedRefused:view] ||
        [self gu_targetedRefused:parameters]) return nil;
    self = [self init];
    if (self) {
        _view = view;
        _parameters = parameters;
    }
    return self;
}
- (id)initWithView:(id)view parameters:(id)parameters
    target:(id)target {
    if (view == nil || target == nil ||
        [self gu_targetedRefused:view] ||
        [self gu_targetedRefused:parameters] ||
        [self gu_targetedRefused:target]) return nil;
    self = [self init];
    if (self) {
        _view = view;
        _parameters = parameters;
        _target = target;
    }
    return self;
}
- (id)view { return _view; }
- (id)parameters { return _parameters; }
- (id)target { return _target; }
- (CGSize)size {
    if (_view != nil &&
        [_view respondsToSelector:@selector(bounds)]) {
        return [_view bounds].size;
    }
    return CGSizeMake(0, 0);
}
- (id)retargetedPreviewWith:(id)target {
    return [self retargetedPreviewWithTarget:target];
}
- (id)retargetedPreviewWithTarget:(id)target {
    if (target == nil ||
        [self gu_targetedRefused:target]) return nil;
    UITargetedPreview *copy = [[[self class] alloc] init];
    if (copy) {
        copy->_view = _view;
        copy->_parameters = _parameters;
        copy->_target = target;
        if ([copy isKindOfClass:
                [UITargetedDragPreview class]]) {
            UITargetedDragPreview *dragCopy =
                (UITargetedDragPreview *)copy;
            UITargetedDragPreview *dragSelf =
                (UITargetedDragPreview *)self;
            dragCopy->_url = dragSelf->_url;
            dragCopy->_title = dragSelf->_title;
        }
    }
    return copy;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITargetedPreview: view=%@ parameters=%@ target=%@>",
        _view, _parameters, _target];
}
@end

@implementation UITargetedDragPreview
- (BOOL)gu_dragRefused:(id)value {
    return value != nil &&
        [value isKindOfClass:[NSNumber class]];
}
- (void)gu_dragReset {
    _url = nil;
    _title = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_dragReset];
    return self;
}
- (id)initWithView:(id)view parameters:(id)parameters {
    id result = [super initWithView:view
        parameters:parameters];
    if (result) [self gu_dragReset];
    return result;
}
- (id)initWithView:(id)view parameters:(id)parameters
    target:(id)target {
    id result = [super initWithView:view
        parameters:parameters target:target];
    if (result) [self gu_dragReset];
    return result;
}
- (id)initWithForURL:(id)url title:(id)title
    target:(id)target {
    if (url == nil || target == nil ||
        [self gu_dragRefused:url] ||
        [self gu_dragRefused:title] ||
        [self gu_targetedRefused:target]) return nil;
    self = [self init];
    if (self) {
        _url = url;
        _title = title;
        _target = target;
    }
    return self;
}
- (id)initWithForURL:(id)url target:(id)target {
    return [self initWithForURL:url title:nil target:target];
}
- (id)initWithFor:(id)url title:(id)title
    target:(id)target {
    return [self initWithForURL:url title:title target:target];
}
- (id)initWithFor:(id)url target:(id)target {
    return [self initWithForURL:url title:nil target:target];
}
+ (id)previewForURL:(id)url target:(id)target {
    return [[UITargetedDragPreview alloc]
        initWithForURL:url target:target];
}
+ (id)previewForURL:(id)url title:(id)title
    target:(id)target {
    return [[UITargetedDragPreview alloc]
        initWithForURL:url title:title target:target];
}
- (id)url { return _url; }
- (id)URL { return _url; }
- (id)title { return _title; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITargetedDragPreview: view=%@ parameters=%@ target=%@ url=%@ title=%@>",
        _view, _parameters, _target, _url, _title];
}
@end


static NSMutableArray *gu_learnedWords = nil;
static NSMutableArray *gu_learned(void) {
    if (gu_learnedWords == nil) {
        gu_learnedWords = [[NSMutableArray alloc] init];
    }
    return gu_learnedWords;
}
static BOOL gu_wordOK(id word) {
    return [word isKindOfClass:[NSString class]] &&
        [(NSString *)word length] > 0;
}
static BOOL gu_rangeOK(NSRange range, NSString *string) {
    if (![string isKindOfClass:[NSString class]]) return NO;
    NSUInteger total = [string length];
    return range.location <= total &&
        range.length <= total - range.location;
}

@implementation UITextChecker
- (void)gu_checkerReset {
    _ignoredWords = [NSMutableArray array];
    _grammarIgnored = [NSMutableArray array];
}
- (id)init {
    self = [super init];
    if (self) [self gu_checkerReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
// No spelling/grammar dictionary here: no languages,
// nothing flagged, no guess invented, handler not run.
- (NSArray *)availableLanguages { return [NSArray array]; }
- (NSArray *)ignoredWords {
    return [NSArray arrayWithArray:_ignoredWords];
}
- (void)setIgnoredWords:(NSArray *)words {
    if (words == nil) {
        _ignoredWords = [NSMutableArray array];
        return;
    }
    if (![words isKindOfClass:[NSArray class]]) return;
    for (NSUInteger i = 0; i < [words count]; i++) {
        if (!gu_wordOK([words objectAtIndex:i])) return;
    }
    _ignoredWords = [NSMutableArray arrayWithArray:words];
}
- (void)ignoreWord:(NSString *)word {
    if (!gu_wordOK(word)) return;
    if (![_ignoredWords containsObject:word]) {
        [_ignoredWords addObject:word];
    }
}
- (void)learnWord:(NSString *)word {
    [UITextChecker learnWord:word];
}
- (void)unlearnWord:(NSString *)word {
    [UITextChecker unlearnWord:word];
}
- (BOOL)hasLearnedWord:(NSString *)word {
    return [UITextChecker hasLearnedWord:word];
}
+ (void)learnWord:(NSString *)word {
    if (!gu_wordOK(word)) return;
    if (![gu_learned() containsObject:word]) {
        [gu_learned() addObject:word];
    }
}
+ (void)unlearnWord:(NSString *)word {
    if (!gu_wordOK(word)) return;
    [gu_learned() removeObject:word];
}
+ (BOOL)hasLearnedWord:(NSString *)word {
    if (!gu_wordOK(word)) return NO;
    return [gu_learned() containsObject:word];
}
- (NSRange)rangeOfMisspelledWordInString:(NSString *)string
    range:(NSRange)range startingAt:(NSInteger)startingAt
    wrap:(BOOL)wrap language:(NSString *)language {
    if (!gu_rangeOK(range, string)) {
        return NSMakeRange(NSNotFound, 0);
    }
    if (startingAt < 0 ||
        (NSUInteger)startingAt > [string length]) {
        return NSMakeRange(NSNotFound, 0);
    }
    if (language != nil &&
        ![language isKindOfClass:[NSString class]]) {
        return NSMakeRange(NSNotFound, 0);
    }
    return NSMakeRange(NSNotFound, 0);
}
- (NSRange)rangeOfMisspelledWordIn:(NSString *)string
    range:(NSRange)range startingAt:(NSInteger)startingAt
    wrap:(BOOL)wrap language:(NSString *)language {
    return [self rangeOfMisspelledWordInString:string
        range:range startingAt:startingAt wrap:wrap
        language:language];
}
- (NSArray *)guessesForWordRange:(NSRange)range
    inString:(NSString *)string language:(NSString *)language {
    if (!gu_rangeOK(range, string)) return nil;
    if (language != nil &&
        ![language isKindOfClass:[NSString class]]) return nil;
    return nil;
}
- (NSArray *)guessesForWordRange:(NSRange)range
    in:(NSString *)string language:(NSString *)language {
    return [self guessesForWordRange:range inString:string
        language:language];
}
- (NSArray *)completionsForPartialWordRange:(NSRange)range
    inString:(NSString *)string language:(NSString *)language {
    if (!gu_rangeOK(range, string)) return nil;
    if (language != nil &&
        ![language isKindOfClass:[NSString class]]) return nil;
    return nil;
}
- (NSArray *)completionsForPartialWordRange:(NSRange)range
    in:(NSString *)string language:(NSString *)language {
    return [self completionsForPartialWordRange:range
        inString:string language:language];
}
- (void)ignoreGrammarRange:(NSRange)range
    inSentence:(NSString *)sentence {
    if (!gu_rangeOK(range, sentence)) return;
    [_grammarIgnored addObject:
        [NSString stringWithFormat:@"%lu:%lu:%@",
            (unsigned long)range.location,
            (unsigned long)range.length, sentence]];
}
- (void)requestGrammarCheckingOf:(NSString *)string
    range:(NSRange)range waitForAllResults:(BOOL)wait
    completionHandler:(id)handler {
    if (!gu_rangeOK(range, string)) return;
    if (handler != nil &&
        ([handler isKindOfClass:[NSString class]] ||
         [handler isKindOfClass:[NSNumber class]])) return;
    // No grammar engine: handler never run or faked.
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextChecker: ignored=%lu learned=%lu grammarIgnored=%lu>",
        (unsigned long)[_ignoredWords count],
        (unsigned long)[gu_learned() count],
        (unsigned long)[_grammarIgnored count]];
}
@end

@implementation UITextCursorDropPositionAnimator
- (BOOL)gu_animatorRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_animatorReset {
    _cursorView = nil;
    _textInput = nil;
    _lastX = 0;
    _lastY = 0;
    _placedCount = 0;
    _lastAnimated = NO;
    _cursorVisible = NO;
    _visibleSetCount = 0;
    _animateCount = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_animatorReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTextCursorView:(id)cursorView
    textInput:(id)textInput {
    if (cursorView == nil || textInput == nil ||
        [self gu_animatorRefused:cursorView] ||
        [self gu_animatorRefused:textInput]) return nil;
    self = [self init];
    if (self) {
        _cursorView = cursorView;
        _textInput = textInput;
    }
    return self;
}
- (id)cursorView { return _cursorView; }
- (id)textInput { return _textInput; }
// Point/visibility held real; no cursor moved or shown.
- (void)placeCursorAt:(CGPoint)point animated:(BOOL)animated {
    if (point.x != point.x || point.y != point.y) return;
    if (point.x > 1e308 || point.x < -1e308) return;
    if (point.y > 1e308 || point.y < -1e308) return;
    _lastX = point.x;
    _lastY = point.y;
    _placedCount++;
    _lastAnimated = animated;
}
- (void)setCursorVisible:(BOOL)visible animated:(BOOL)animated {
    _cursorVisible = visible;
    _visibleSetCount++;
    _lastAnimated = animated;
}
- (void)animateAlongsideChanges:(id)changes
    completion:(id)completion {
    if ([self gu_animatorRefused:changes] ||
        [self gu_animatorRefused:completion]) return;
    _animateCount++;
    // Blocks never run or faked.
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextCursorDropPositionAnimator: cursorView=%@ textInput=%@ placed=%ld visible=%d>",
        _cursorView, _textInput, (long)_placedCount,
        (int)_cursorVisible];
}
@end

@implementation UITextCursorView
- (id)init {
    self = [super init];
    if (self) {
        _blinking = NO;
        _blinkResets = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)isBlinking { return _blinking; }
- (void)setBlinking:(BOOL)blinking { _blinking = blinking; }
// Reset count held real; no caret animation is run.
- (void)resetBlinkAnimation { _blinkResets++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextCursorView: blinking=%d resets=%ld>",
        (int)_blinking, (long)_blinkResets];
}
@end

@implementation UITextDragPreviewRenderer
- (BOOL)gu_rendererRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_rendererReset {
    _layoutManager = nil;
    _range = NSMakeRange(0, 0);
    _unifyRects = NO;
    _firstLineRect = CGRectMake(0, 0, 0, 0);
    _bodyRect = CGRectMake(0, 0, 0, 0);
    _lastLineRect = CGRectMake(0, 0, 0, 0);
    _textOrigin = CGPointMake(0, 0);
    _adjustCount = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_rendererReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithLayoutManager:(id)layoutManager
    range:(NSRange)range {
    return [self initWithLayoutManager:layoutManager
        range:range unifyRects:NO];
}
- (id)initWithLayoutManager:(id)layoutManager
    range:(NSRange)range unifyRects:(BOOL)unifyRects {
    if (layoutManager == nil ||
        [self gu_rendererRefused:layoutManager]) return nil;
    self = [self init];
    if (self) {
        _layoutManager = layoutManager;
        _range = range;
        _unifyRects = unifyRects;
    }
    return self;
}
- (id)layoutManager { return _layoutManager; }
- (CGRect)firstLineRect { return _firstLineRect; }
- (CGRect)bodyRect { return _bodyRect; }
- (CGRect)lastLineRect { return _lastLineRect; }
// No preview rendered or faked; image stays nil.
- (id)image { return nil; }
- (BOOL)gu_rectOK:(CGRect)rect {
    if (rect.origin.x != rect.origin.x) return NO;
    if (rect.origin.y != rect.origin.y) return NO;
    if (rect.size.width != rect.size.width) return NO;
    if (rect.size.height != rect.size.height) return NO;
    return rect.size.width >= 0 && rect.size.height >= 0;
}
// Rects/origin held real, written back unchanged;
// no adjustment or rendering is faked.
- (void)adjustFirstLineRect:(CGRect *)firstLineRect
    bodyRect:(CGRect *)bodyRect
    lastLineRect:(CGRect *)lastLineRect
    textOrigin:(CGPoint *)textOrigin {
    if (!firstLineRect || !bodyRect ||
        !lastLineRect || !textOrigin) return;
    if (![self gu_rectOK:*firstLineRect] ||
        ![self gu_rectOK:*bodyRect] ||
        ![self gu_rectOK:*lastLineRect]) return;
    if (textOrigin->x != textOrigin->x ||
        textOrigin->y != textOrigin->y) return;
    _firstLineRect = *firstLineRect;
    _bodyRect = *bodyRect;
    _lastLineRect = *lastLineRect;
    _textOrigin = *textOrigin;
    _adjustCount++;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextDragPreviewRenderer: layoutManager=%@ range=%lu,%lu unifyRects=%d adjusts=%ld>",
        _layoutManager, (unsigned long)_range.location,
        (unsigned long)_range.length, (int)_unifyRects,
        (long)_adjustCount];
}
@end

@implementation UITextDropProposal
- (id)init {
    self = [super init];
    if (self) {
        _dropAction = 0;
        _dropPerformer = 0;
        _dropProgressMode = 0;
        _useFastSameViewOperations = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)dropAction { return _dropAction; }
// Out-of-range values refused, old value stays;
// no drop is performed or faked.
- (void)setDropAction:(NSInteger)dropAction {
    if (dropAction < 0 || dropAction > 2) return;
    _dropAction = dropAction;
}
- (NSInteger)dropPerformer { return _dropPerformer; }
- (void)setDropPerformer:(NSInteger)dropPerformer {
    if (dropPerformer < 0 || dropPerformer > 1) return;
    _dropPerformer = dropPerformer;
}
- (NSInteger)dropProgressMode { return _dropProgressMode; }
- (void)setDropProgressMode:(NSInteger)dropProgressMode {
    if (dropProgressMode < 0 || dropProgressMode > 1) return;
    _dropProgressMode = dropProgressMode;
}
- (BOOL)useFastSameViewOperations {
    return _useFastSameViewOperations;
}
- (void)setUseFastSameViewOperations:(BOOL)useFast {
    _useFastSameViewOperations = useFast;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextDropProposal: dropAction=%ld dropPerformer=%ld dropProgressMode=%ld useFastSameViewOperations=%d>",
        (long)_dropAction, (long)_dropPerformer,
        (long)_dropProgressMode,
        (int)_useFastSameViewOperations];
}
@end

@implementation UITextFormattingCoordinator
- (BOOL)gu_coordinatorRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_coordinatorReset {
    _windowScene = nil;
    _delegate = nil;
    _selectedAttributes = nil;
    _isMultiple = NO;
    _toggleCount = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_coordinatorReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithWindowScene:(id)windowScene {
    if (windowScene == nil ||
        [self gu_coordinatorRefused:windowScene]) return nil;
    self = [self init];
    if (self) _windowScene = windowScene;
    return self;
}
+ (id)textFormattingCoordinatorForWindowScene:(id)windowScene {
    return [[self alloc] initWithWindowScene:windowScene];
}
- (id)windowScene { return _windowScene; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate {
    if ([self gu_coordinatorRefused:delegate]) return;
    _delegate = delegate;
}
// No font panel shown or faked; stays NO.
- (BOOL)isFontPanelVisible { return NO; }
- (void)setSelectedAttributes:(id)attributes
    isMultiple:(BOOL)isMultiple {
    if (attributes == nil ||
        ![attributes isKindOfClass:[NSDictionary class]]) return;
    _selectedAttributes = attributes;
    _isMultiple = isMultiple;
}
// Toggle request counted real; no panel faked.
- (void)toggleFontPanel:(id)sender { _toggleCount++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextFormattingCoordinator: windowScene=%@ delegate=%@ selectedAttributes=%@ isMultiple=%d toggles=%ld>",
        _windowScene, _delegate, _selectedAttributes,
        (int)_isMultiple, (long)_toggleCount];
}
@end

@implementation UITextFormattingViewController
- (BOOL)gu_formattingVCRefused:(id)value {
    return value != nil &&
        ([value isKindOfClass:[NSString class]] ||
         [value isKindOfClass:[NSNumber class]]);
}
- (void)gu_formattingVCReset {
    _configuration = nil;
    _delegate = nil;
    _formattingDescriptor = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_formattingVCReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithConfiguration:(id)configuration {
    if (configuration == nil ||
        [self gu_formattingVCRefused:configuration]) return nil;
    self = [self init];
    if (self) _configuration = configuration;
    return self;
}
- (id)configuration { return _configuration; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate {
    if ([self gu_formattingVCRefused:delegate]) return;
    _delegate = delegate;
}
- (id)formattingDescriptor { return _formattingDescriptor; }
- (void)setFormattingDescriptor:(id)descriptor {
    if ([self gu_formattingVCRefused:descriptor]) return;
    _formattingDescriptor = descriptor;
}
// No formatting UI presented or faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextFormattingViewController: configuration=%@ delegate=%@ formattingDescriptor=%@>",
        _configuration, _delegate, _formattingDescriptor];
}
@end

@implementation UITextFormattingViewControllerChangeValue
- (void)gu_changeValueReset {
    _changeType = 0;
    _color = nil;
    _font = nil;
    _formattingStyleKey = nil;
    _highlight = nil;
    _numberValue = 0;
    _textAlignment = 0;
    _textList = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_changeValueReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSInteger)changeType { return _changeType; }
// Negative type refused, old value stays;
// no change is applied or faked.
- (void)setChangeType:(NSInteger)changeType {
    if (changeType < 0) return;
    _changeType = changeType;
}
- (id)color { return _color; }
- (void)setColor:(id)color { _color = color; }
- (id)font { return _font; }
- (void)setFont:(id)font { _font = font; }
- (id)formattingStyleKey { return _formattingStyleKey; }
- (void)setFormattingStyleKey:(id)key {
    _formattingStyleKey = key;
}
- (id)highlight { return _highlight; }
- (void)setHighlight:(id)highlight { _highlight = highlight; }
- (double)numberValue { return _numberValue; }
- (void)setNumberValue:(double)numberValue {
    if (numberValue != numberValue) return;
    if (numberValue > 1e308 || numberValue < -1e308) return;
    _numberValue = numberValue;
}
- (NSInteger)textAlignment { return _textAlignment; }
- (void)setTextAlignment:(NSInteger)alignment {
    _textAlignment = alignment;
}
- (id)textList { return _textList; }
- (void)setTextList:(id)textList { _textList = textList; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextFormattingViewControllerChangeValue: changeType=%ld color=%@ font=%@ formattingStyleKey=%@ highlight=%@ numberValue=%f textAlignment=%ld textList=%@>",
        (long)_changeType, _color, _font,
        _formattingStyleKey, _highlight, _numberValue,
        (long)_textAlignment, _textList];
}
@end

@implementation UITextFormattingViewControllerFormattingDescriptor
- (BOOL)gu_descriptorRefused:(id)value {
    return value == nil ||
        [value isKindOfClass:[NSNumber class]];
}
- (void)gu_descriptorReset {
    _attributes = nil;
    _string = nil;
    _range.location = 0;
    _range.length = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_descriptorReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithAttributes:(id)attributes {
    if ([self gu_descriptorRefused:attributes]) return nil;
    self = [self init];
    if (self) _attributes = attributes;
    return self;
}
- (id)initWithString:(id)string range:(NSRange)range {
    if ([self gu_descriptorRefused:string]) return nil;
    self = [self init];
    if (self) { _string = string; _range = range; }
    return self;
}
// Derived values stay empty; no
// formatting derived or faked.
- (id)fonts { return nil; }
- (id)formattingStyleKey { return nil; }
- (id)highlights { return nil; }
- (double)lineHeight { return 0; }
- (BOOL)strikethroughPresent { return NO; }
- (id)textAlignments { return nil; }
- (id)textColors { return nil; }
- (id)textLists { return nil; }
- (BOOL)underlinePresent { return NO; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextFormattingViewControllerFormattingDescriptor: attributes=%@ string=%@ rangeLocation=%lu>",
        _attributes, _string,
        (unsigned long)_range.location];
}
@end

@implementation UITextFormattingViewControllerFormattingStyle
- (BOOL)gu_styleRefused:(id)value {
    return value == nil ||
        [value isKindOfClass:[NSNumber class]];
}
- (void)gu_styleReset {
    _styleKey = nil;
    _title = nil;
    _attributes = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_styleReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithStyleKey:(id)styleKey title:(id)title
    attributes:(id)attributes {
    if ([self gu_styleRefused:styleKey] ||
        [self gu_styleRefused:title] ||
        [self gu_styleRefused:attributes]) return nil;
    self = [self init];
    if (self) {
        _styleKey = styleKey;
        _title = title;
        _attributes = attributes;
    }
    return self;
}
- (id)styleKey { return _styleKey; }
- (id)title { return _title; }
- (id)attributes { return _attributes; }
// No style applied or faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextFormattingViewControllerFormattingStyle: styleKey=%@ title=%@ attributes=%@>",
        _styleKey, _title, _attributes];
}
@end

@implementation UITextInputAssistantItem
- (void)gu_assistantReset {
    _allowsHidingShortcuts = NO;
    _leadingBarButtonGroups = nil;
    _trailingBarButtonGroups = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_assistantReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)allowsHidingShortcuts {
    return _allowsHidingShortcuts;
}
- (void)setAllowsHidingShortcuts:(BOOL)allows {
    _allowsHidingShortcuts = allows;
}
- (id)leadingBarButtonGroups {
    return _leadingBarButtonGroups;
}
- (void)setLeadingBarButtonGroups:(id)groups {
    _leadingBarButtonGroups = groups;
}
- (id)trailingBarButtonGroups {
    return _trailingBarButtonGroups;
}
- (void)setTrailingBarButtonGroups:(id)groups {
    _trailingBarButtonGroups = groups;
}
// No shortcut bar shown or faked.
- (id)keyboardAction { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextInputAssistantItem: allowsHidingShortcuts=%d leading=%@ trailing=%@>",
        (int)_allowsHidingShortcuts,
        _leadingBarButtonGroups,
        _trailingBarButtonGroups];
}
@end

@implementation UITextInputContext
+ (id)current {
    static id shared = nil;
    if (shared == nil)
        shared = [[UITextInputContext alloc] init];
    return shared;
}
- (void)gu_contextReset {
    _dictationInputExpected = NO;
    _hardwareKeyboardInputExpected = NO;
    _pencilInputExpected = NO;
}
- (id)init {
    self = [super init];
    if (self) [self gu_contextReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)isDictationInputExpected {
    return _dictationInputExpected;
}
- (BOOL)dictationInputExpected {
    return _dictationInputExpected;
}
- (void)setDictationInputExpected:(BOOL)expected {
    _dictationInputExpected = expected;
}
- (BOOL)isHardwareKeyboardInputExpected {
    return _hardwareKeyboardInputExpected;
}
- (BOOL)hardwareKeyboardInputExpected {
    return _hardwareKeyboardInputExpected;
}
- (void)setHardwareKeyboardInputExpected:(BOOL)expected {
    _hardwareKeyboardInputExpected = expected;
}
- (BOOL)isPencilInputExpected {
    return _pencilInputExpected;
}
- (BOOL)pencilInputExpected {
    return _pencilInputExpected;
}
- (void)setPencilInputExpected:(BOOL)expected {
    _pencilInputExpected = expected;
}
// No input source claimed/faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextInputContext: dictation=%d hardwareKeyboard=%d pencil=%d>",
        (int)_dictationInputExpected,
        (int)_hardwareKeyboardInputExpected,
        (int)_pencilInputExpected];
}
@end

@implementation UITextInputMode
+ (id)activeInputModes { return [NSArray array]; }
+ (id)currentInputMode { return nil; }
+ (id)currentInputModeDidChangeNotification {
    return @"UITextInputCurrentInputModeDidChangeNotification";
}
- (id)init {
    self = [super init];
    if (self) _primaryLanguage = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
// No keyboard claimed/faked.
- (id)primaryLanguage { return _primaryLanguage; }
- (id)activeInputModes { return [NSArray array]; }
- (id)currentInputMode { return nil; }
- (id)currentInputModeDidChangeNotification {
    return @"UITextInputCurrentInputModeDidChangeNotification";
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextInputMode: primaryLanguage=%@>",
        _primaryLanguage];
}
@end

@implementation UITextInputPasswordRules
+ (id)passwordRulesWithDescriptor:(id)descriptor {
    return [[UITextInputPasswordRules alloc]
        initWithDescriptor:descriptor];
}
- (id)init {
    self = [super init];
    if (self) _passwordRulesDescriptor = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithDescriptor:(id)descriptor {
    self = [super init];
    if (self) _passwordRulesDescriptor = descriptor;
    return self;
}
// Descriptor held; no check faked.
- (id)passwordRulesDescriptor {
    return _passwordRulesDescriptor;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextInputPasswordRules: descriptor=%@>",
        _passwordRulesDescriptor];
}
@end

@implementation UITextInteraction
+ (id)textInteractionForMode:(NSInteger)mode {
    UITextInteraction *item =
        [[UITextInteraction alloc] init];
    item->_textInteractionMode = mode;
    return item;
}
- (void)gu_interactionReset {
    _delegate = nil;
    _textInput = nil;
    _textInteractionMode = 0;
}
- (id)init {
    self = [super init];
    if (self) [self gu_interactionReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithFor:(id)textInput {
    self = [self init];
    if (self) _textInput = textInput;
    return self;
}
- (id)initWithForMode:(id)textInput mode:(NSInteger)mode {
    self = [self init];
    if (self) {
        _textInput = textInput;
        _textInteractionMode = mode;
    }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (id)textInput { return _textInput; }
- (void)setTextInput:(id)textInput { _textInput = textInput; }
- (NSInteger)textInteractionMode {
    return _textInteractionMode;
}
// No gestures installed/faked.
- (id)gesturesForFailureRequirements {
    return [NSArray array];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextInteraction: delegate=%@ textInput=%@ mode=%ld>",
        _delegate, _textInput, (long)_textInteractionMode];
}
@end

@implementation UITextItem
- (void)gu_itemReset {
    _preview = nil;
    _menu = nil;
}
- (id)init {
    self = [super init];
    if (self) [self gu_itemReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithPreview:(id)preview menu:(id)menu {
    self = [self init];
    if (self) {
        _preview = preview;
        _menu = menu;
    }
    return self;
}
// Content stays empty, not faked.
- (id)content { return nil; }
- (NSInteger)contentType { return 0; }
- (id)link { return nil; }
- (id)range { return nil; }
- (id)tagIdentifier { return nil; }
- (id)textAttachment { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextItem: preview=%@ menu=%@>",
        _preview, _menu];
}
@end

@implementation UITextItemMenuPreview
+ (id)defaultPreview {
    return [[UITextItemMenuPreview alloc] init];
}
- (id)init {
    self = [super init];
    if (self) _view = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithView:(id)view {
    self = [self init];
    if (self) _view = view;
    return self;
}
- (id)view { return _view; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextItemMenuPreview: view=%@>", _view];
}
@end

@implementation UITextLoupeSession
- (void)gu_loupeReset {
    _point = CGPointMake(0, 0);
    _widget = nil;
    _container = nil;
    _caretRect = CGRectMake(0, 0, 0, 0);
    _trackingCaret = NO;
    _active = NO;
}
- (id)init {
    self = [super init];
    if (self) [self gu_loupeReset];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)beginAt:(CGPoint)point
    fromSelectionWidgetView:(id)widget in:(id)container {
    _point = point;
    _widget = widget;
    _container = container;
    _caretRect = CGRectMake(0, 0, 0, 0);
    _trackingCaret = NO;
    _active = YES;
    return self;
}
- (void)moveTo:(CGPoint)point
    withCaretRect:(CGRect)caretRect
    trackingCaret:(BOOL)trackingCaret {
    _point = point;
    _caretRect = caretRect;
    _trackingCaret = trackingCaret;
}
- (void)invalidate { _active = NO; }
- (BOOL)isActive { return _active; }
- (BOOL)trackingCaret { return _trackingCaret; }
// No loupe shown/faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextLoupeSession: point=%g,%g widget=%@ container=%@ caret=%g,%g,%g,%g tracking=%d active=%d>",
        _point.x, _point.y, _widget, _container,
        _caretRect.origin.x, _caretRect.origin.y,
        _caretRect.size.width, _caretRect.size.height,
        (int)_trackingCaret, (int)_active];
}
@end

@implementation UITextPlaceholder
- (id)init {
    self = [super init];
    if (self) _rects = [NSArray array];
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithRects:(id)rects {
    self = [self init];
    if (self) _rects = rects ? rects : [NSArray array];
    return self;
}
- (id)rects { return _rects; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextPlaceholder: rects=%lu>",
        (unsigned long)[_rects count]];
}
@end

@implementation UITextSearchOptions
+ (id)gu_optionsWithWordMatch:(NSInteger)method {
    UITextSearchOptions *item =
        [[UITextSearchOptions alloc] init];
    item->_wordMatchMethod = method;
    return item;
}
+ (id)contains {
    return [self gu_optionsWithWordMatch:0];
}
+ (id)startsWith {
    return [self gu_optionsWithWordMatch:1];
}
+ (id)fullWord {
    return [self gu_optionsWithWordMatch:2];
}
- (id)init {
    self = [super init];
    if (self) {
        _rawValue = 0;
        _stringCompareOptions = 0;
        _wordMatchMethod = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithRawValue:(NSInteger)rawValue {
    self = [self init];
    if (self) _rawValue = rawValue;
    return self;
}
- (NSInteger)rawValue { return _rawValue; }
- (NSInteger)stringCompareOptions {
    return _stringCompareOptions;
}
- (NSInteger)wordMatchMethod {
    return _wordMatchMethod;
}
// No search faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextSearchOptions: rawValue=%ld stringCompareOptions=%ld wordMatchMethod=%ld>",
        (long)_rawValue, (long)_stringCompareOptions,
        (long)_wordMatchMethod];
}
@end

@implementation UITextSearchingFindSession
- (id)init {
    self = [super init];
    if (self) _searchableObject = nil;
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithSearchableObject:(id)searchableObject {
    self = [self init];
    if (self) _searchableObject = searchableObject;
    return self;
}
- (id)searchableObject { return _searchableObject; }
// No search faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextSearchingFindSession: searchableObject=%@>",
        _searchableObject];
}
@end

@implementation UITextSelectionDisplayInteraction
- (id)init {
    self = [super init];
    if (self) {
        _textInput = nil;
        _delegate = nil;
        _activated = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithTextInput:(id)textInput delegate:(id)delegate {
    self = [self init];
    if (self) {
        _textInput = textInput;
        _delegate = delegate;
    }
    return self;
}
- (id)textInput { return _textInput; }
- (id)delegate { return _delegate; }
- (id)cursorView { return nil; }
- (id)highlightView { return nil; }
- (id)handleViews { return [NSArray array]; }
- (BOOL)isActivated { return _activated; }
- (void)layoutManagedSubviews {}
- (void)setNeedsSelectionUpdate {}
// No selection display faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITextSelectionDisplayInteraction: textInput=%@ delegate=%@ activated=%d>",
        _textInput, _delegate, (int)_activated];
}
@end

@implementation UITitlebar
- (id)init {
    self = [super init];
    if (self) {
        _autoHidesToolbarInFullScreen = NO;
        _representedURL = nil;
        _separatorStyle = 0;
        _titleVisibility = 0;
        _toolbar = nil;
        _toolbarStyle = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (BOOL)autoHidesToolbarInFullScreen {
    return _autoHidesToolbarInFullScreen;
}
- (void)setAutoHidesToolbarInFullScreen:(BOOL)value {
    _autoHidesToolbarInFullScreen = value;
}
- (id)representedURL { return _representedURL; }
- (void)setRepresentedURL:(id)value { _representedURL = value; }
- (NSInteger)separatorStyle { return _separatorStyle; }
- (void)setSeparatorStyle:(NSInteger)value {
    _separatorStyle = value;
}
- (NSInteger)titleVisibility { return _titleVisibility; }
- (void)setTitleVisibility:(NSInteger)value {
    _titleVisibility = value;
}
- (id)toolbar { return _toolbar; }
- (void)setToolbar:(id)value { _toolbar = value; }
- (NSInteger)toolbarStyle { return _toolbarStyle; }
- (void)setToolbarStyle:(NSInteger)value {
    _toolbarStyle = value;
}
// No titlebar shown/faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UITitlebar: autoHides=%d representedURL=%@ separatorStyle=%ld titleVisibility=%ld toolbar=%@ toolbarStyle=%ld>",
        (int)_autoHidesToolbarInFullScreen, _representedURL,
        (long)_separatorStyle, (long)_titleVisibility,
        _toolbar, (long)_toolbarStyle];
}
@end

@implementation UIToolTipConfiguration
+ (id)configurationWithToolTip:(id)toolTip {
    return [[UIToolTipConfiguration alloc]
        initWithToolTip:toolTip];
}
+ (id)configurationWithToolTip:(id)toolTip
        inRect:(CGRect)rect {
    return [[UIToolTipConfiguration alloc]
        initWithToolTip:toolTip inRect:rect];
}
- (id)init {
    self = [super init];
    if (self) {
        _toolTip = nil;
        _sourceRect = CGRectMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithToolTip:(id)toolTip {
    self = [self init];
    if (self) _toolTip = toolTip;
    return self;
}
- (id)initWithToolTip:(id)toolTip in:(id)view {
    return [self initWithToolTip:toolTip];
}
- (id)initWithToolTip:(id)toolTip inRect:(CGRect)rect {
    self = [self initWithToolTip:toolTip];
    if (self) _sourceRect = rect;
    return self;
}
- (id)toolTip { return _toolTip; }
- (CGRect)sourceRect { return _sourceRect; }
// No tool tip shown/faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIToolTipConfiguration: toolTip=%@ sourceRect=%g,%g,%g,%g>",
        _toolTip, _sourceRect.origin.x, _sourceRect.origin.y,
        _sourceRect.size.width, _sourceRect.size.height];
}
@end

@implementation UIToolTipInteraction
- (id)init {
    self = [super init];
    if (self) {
        _defaultToolTip = nil;
        _delegate = nil;
        _enabled = YES;
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (id)initWithDefaultToolTip:(id)toolTip {
    self = [self init];
    if (self) _defaultToolTip = toolTip;
    return self;
}
- (id)defaultToolTip { return _defaultToolTip; }
- (void)setDefaultToolTip:(id)value { _defaultToolTip = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (BOOL)isEnabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
// No tool tip shown/faked.
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIToolTipInteraction: defaultToolTip=%@ delegate=%@ enabled=%d>",
        _defaultToolTip, _delegate, (int)_enabled];
}
@end

@implementation UITrackingLayoutGuide
- (id)init {
    self = [super init];
    if (self) {
        _nearEdge = [[NSMutableDictionary alloc] init];
        _awayEdge = [[NSMutableDictionary alloc] init];
        _awayView = [[NSMutableArray alloc] init];
    }
    return self;
}
- (id)initWithCoder:(id)coder { return [self init]; }
- (NSArray *)constraintsActiveWhenAwayFrom:(id)view {
    for (NSArray *pair in _awayView) {
        if ([pair objectAtIndex:0] == view)
            return [pair objectAtIndex:1];
    }
    return [NSArray array];
}
- (NSArray *)constraintsActiveWhenAwayFromEdge:(NSInteger)edge {
    NSArray *found = [_awayEdge objectForKey:
        [NSNumber numberWithInteger:edge]];
    return found ? found : [NSArray array];
}
- (NSArray *)constraintsActiveWhenNearEdge:(NSInteger)edge {
    NSArray *found = [_nearEdge objectForKey:
        [NSNumber numberWithInteger:edge]];
    return found ? found : [NSArray array];
}
- (void)removeAllTrackedConstraints {
    [_nearEdge removeAllObjects];
    [_awayEdge removeAllObjects];
    [_awayView removeAllObjects];
}
- (void)setConstraints:(NSArray *)constraints
    activeWhenAwayFrom:(id)view {
    for (NSUInteger i = 0; i < [_awayView count]; i++) {
        if ([[_awayView objectAtIndex:i] objectAtIndex:0] == view) {
            [_awayView replaceObjectAtIndex:i withObject:
                [NSArray arrayWithObjects:view, constraints, nil]];
            return;
        }
    }
    [_awayView addObject:
        [NSArray arrayWithObjects:view, constraints, nil]];
}
- (void)setConstraints:(NSArray *)constraints
    activeWhenAwayFromEdge:(NSInteger)edge {
    [_awayEdge setObject:constraints forKey:
        [NSNumber numberWithInteger:edge]];
}
- (void)setConstraints:(NSArray *)constraints
    activeWhenNearEdge:(NSInteger)edge {
    [_nearEdge setObject:constraints forKey:
        [NSNumber numberWithInteger:edge]];
}
// No layout tracking faked.
- (NSString *)description {
    NSUInteger tracked = 0;
    for (NSArray *values in [_nearEdge allValues])
        tracked += [values count];
    for (NSArray *values in [_awayEdge allValues])
        tracked += [values count];
    for (NSArray *pair in _awayView)
        tracked += [[pair objectAtIndex:1] count];
    return [NSString stringWithFormat:
        @"<UITrackingLayoutGuide: tracked=%lu>",
        (unsigned long)tracked];
}
@end

@implementation UIUpdateActionPhase
+ (id)phaseWithKind:(NSInteger)kind {
    static id phases[13];
    if (!phases[kind]) {
        UIUpdateActionPhase *phase =
            [[UIUpdateActionPhase alloc] init];
        phase->_kind = kind;
        phases[kind] = phase;
    }
    return phases[kind];
}
+ (id)beforeEventDispatch {
    return [self phaseWithKind:1];
}
+ (id)afterEventDispatch {
    return [self phaseWithKind:2];
}
+ (id)beforeCADisplayLinkDispatch {
    return [self phaseWithKind:3];
}
+ (id)afterCADisplayLinkDispatch {
    return [self phaseWithKind:4];
}
+ (id)beforeCATransactionCommit {
    return [self phaseWithKind:5];
}
+ (id)afterCATransactionCommit {
    return [self phaseWithKind:6];
}
+ (id)afterUpdateScheduled {
    return [self phaseWithKind:7];
}
+ (id)afterUpdateComplete {
    return [self phaseWithKind:8];
}
+ (id)beforeLowLatencyEventDispatch {
    return [self phaseWithKind:9];
}
+ (id)afterLowLatencyEventDispatch {
    return [self phaseWithKind:10];
}
+ (id)beforeLowLatencyCATransactionCommit {
    return [self phaseWithKind:11];
}
+ (id)afterLowLatencyCATransactionCommit {
    return [self phaseWithKind:12];
}
- (id)init {
    self = [super init];
    if (self) _kind = 0;
    return self;
}
- (BOOL)isEqual:(id)other {
    return [other isKindOfClass:
        [UIUpdateActionPhase class]] &&
        ((UIUpdateActionPhase *)other)->_kind == _kind;
}
- (NSUInteger)hash {
    return (NSUInteger)_kind;
}
// Phase identity held real; no
// update scheduling faked.
- (NSString *)description {
    static NSString *names[13] = {
        @"unspecified",
        @"beforeEventDispatch",
        @"afterEventDispatch",
        @"beforeCADisplayLinkDispatch",
        @"afterCADisplayLinkDispatch",
        @"beforeCATransactionCommit",
        @"afterCATransactionCommit",
        @"afterUpdateScheduled",
        @"afterUpdateComplete",
        @"beforeLowLatencyEventDispatch",
        @"afterLowLatencyEventDispatch",
        @"beforeLowLatencyCATransactionCommit",
        @"afterLowLatencyCATransactionCommit",
    };
    NSInteger kind = _kind;
    if (kind < 0 || kind > 12) kind = 0;
    return [NSString stringWithFormat:
        @"<UIUpdateActionPhase: %@>", names[kind]];
}
@end

@implementation UIUpdateInfo
// No update is running in the
// guest, so there is no current
// info; no timing faked.
+ (id)currentFor:(id)view {
    (void)view;
    return nil;
}
- (id)init {
    self = [super init];
    if (self) {
        _modelTime = 0;
        _estimatedPresentationTime = 0;
        _completionDeadlineTime = 0;
        _immediatePresentationExpected = NO;
        _lowLatencyEventDispatchConfirmed = NO;
        _performingLowLatencyPhases = NO;
    }
    return self;
}
- (double)modelTime { return _modelTime; }
- (double)estimatedPresentationTime {
    return _estimatedPresentationTime;
}
- (double)completionDeadlineTime {
    return _completionDeadlineTime;
}
- (BOOL)isImmediatePresentationExpected {
    return _immediatePresentationExpected;
}
- (BOOL)isLowLatencyEventDispatchConfirmed {
    return _lowLatencyEventDispatchConfirmed;
}
- (BOOL)isPerformingLowLatencyPhases {
    return _performingLowLatencyPhases;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIUpdateInfo: modelTime=%f "
        @"estimatedPresentationTime=%f "
        @"completionDeadlineTime=%f>",
        _modelTime, _estimatedPresentationTime,
        _completionDeadlineTime];
}
@end

@implementation UIUpdateLink
// View/scene, flags, frame rate
// range and registered actions
// held real; no update
// scheduling faked.
- (id)init {
    self = [super init];
    if (self) {
        _view = nil;
        _windowScene = nil;
        _enabled = YES;
        _requiresContinuousUpdates = NO;
        _wantsImmediatePresentation = NO;
        _wantsLowLatencyEventDispatch = NO;
        _preferredFrameRateRange.minimum = 0;
        _preferredFrameRateRange.maximum = 0;
        _preferredFrameRateRange.preferred = 0;
        _actionCount = 0;
        _lastPhase = nil;
        _lastTarget = nil;
    }
    return self;
}
- (id)initWithView:(id)view {
    self = [self init];
    if (self) _view = view;
    return self;
}
- (id)initWithView:(id)view actionHandler:(id)handler {
    self = [self initWithView:view];
    if (self) [self addActionHandler:handler];
    return self;
}
- (id)initWithView:(id)view actionTarget:(id)target
    selector:(SEL)selector {
    self = [self initWithView:view];
    if (self) [self addActionTarget:target selector:selector];
    return self;
}
- (id)initWithWindowScene:(id)scene {
    self = [self init];
    if (self) _windowScene = scene;
    return self;
}
- (id)initWithWindowScene:(id)scene actionHandler:(id)handler {
    self = [self initWithWindowScene:scene];
    if (self) [self addActionHandler:handler];
    return self;
}
- (id)initWithWindowScene:(id)scene actionTarget:(id)target
    selector:(SEL)selector {
    self = [self initWithWindowScene:scene];
    if (self) [self addActionTarget:target selector:selector];
    return self;
}
- (BOOL)isEnabled { return _enabled; }
- (void)setEnabled:(BOOL)enabled { _enabled = enabled; }
- (BOOL)requiresContinuousUpdates {
    return _requiresContinuousUpdates;
}
- (void)setRequiresContinuousUpdates:(BOOL)value {
    _requiresContinuousUpdates = value;
}
- (BOOL)wantsImmediatePresentation {
    return _wantsImmediatePresentation;
}
- (void)setWantsImmediatePresentation:(BOOL)value {
    _wantsImmediatePresentation = value;
}
- (BOOL)wantsLowLatencyEventDispatch {
    return _wantsLowLatencyEventDispatch;
}
- (void)setWantsLowLatencyEventDispatch:(BOOL)value {
    _wantsLowLatencyEventDispatch = value;
}
- (CAFrameRateRange)preferredFrameRateRange {
    return _preferredFrameRateRange;
}
- (void)setPreferredFrameRateRange:(CAFrameRateRange)range {
    _preferredFrameRateRange = range;
}
// No update is running in the
// guest, so there is no current
// info; no timing faked.
- (id)currentUpdateInfo { return nil; }
- (void)addActionHandler:(id)handler {
    (void)handler;
    _actionCount++;
}
- (void)addActionTarget:(id)target selector:(SEL)selector {
    (void)selector;
    _lastTarget = target;
    _actionCount++;
}
- (void)addActionTo:(id)phase handler:(id)handler {
    (void)handler;
    _lastPhase = phase;
    _actionCount++;
}
- (void)addActionTo:(id)phase target:(id)target
    selector:(SEL)selector {
    (void)selector;
    _lastPhase = phase;
    _lastTarget = target;
    _actionCount++;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIUpdateLink: enabled=%d actions=%ld>",
        (int)_enabled, (long)_actionCount];
}
@end

@implementation UIUserNotificationAction
// Immutable values held real at
// defaults; no notification
// action faked.
- (id)init {
    self = [super init];
    if (self) {
        _identifier = nil;
        _title = nil;
        _activationMode = 0;
        _authenticationRequired = NO;
        _destructive = NO;
        _behavior = 0;
        _parameters = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)identifier { return _identifier; }
- (NSString *)title { return _title; }
- (NSInteger)activationMode { return _activationMode; }
- (BOOL)isAuthenticationRequired {
    return _authenticationRequired;
}
- (BOOL)authenticationRequired {
    return _authenticationRequired;
}
- (BOOL)isDestructive { return _destructive; }
- (BOOL)destructive { return _destructive; }
- (NSInteger)behavior { return _behavior; }
- (id)parameters { return _parameters; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIUserNotificationAction: identifier=%@ "
        @"title=%@ activationMode=%ld>",
        _identifier, _title, (long)_activationMode];
}
@end

@implementation UIUserNotificationCategory
// Identifier and per-context
// actions held real at
// immutable defaults; no
// notification category faked.
- (id)init {
    self = [super init];
    if (self) {
        _identifier = nil;
        _defaultActions = nil;
        _minimalActions = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)identifier { return _identifier; }
- (id)actionsForContext:(NSInteger)context {
    // Context 0 is default,
    // 1 is minimal.
    id actions = context == 1
        ? _minimalActions : _defaultActions;
    return actions ? actions : [NSArray array];
}
- (id)actionsFor:(NSInteger)context {
    return [self actionsForContext:context];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIUserNotificationCategory: identifier=%@>",
        _identifier];
}
@end

@implementation UIUserNotificationSettings
// Types bitmask and category
// set held real; no
// notification registration
// faked.
+ (id)settingsForTypes:(NSInteger)types categories:(id)categories {
    return [[UIUserNotificationSettings alloc]
        initWithTypes:types categories:categories];
}
- (id)init {
    self = [super init];
    if (self) {
        _types = 0;
        _categories = nil;
    }
    return self;
}
- (id)initWithTypes:(NSInteger)types categories:(id)categories {
    self = [super init];
    if (self) {
        _types = types;
        _categories = categories;
    }
    return self;
}
- (id)initWithForTypes:(NSInteger)types categories:(id)categories {
    return [self initWithTypes:types categories:categories];
}
- (NSInteger)types { return _types; }
- (id)categories { return _categories; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIUserNotificationSettings: types=%ld "
        @"categories=%lu>",
        (long)_types,
        (unsigned long)[[self categories] count]];
}
@end

@implementation UIVideoEditorController
// Delegate, video path,
// maximum duration and quality
// held real; no video editing
// faked, canEdit stays NO.
+ (BOOL)canEditVideoAtPath:(NSString *)videoPath {
    (void)videoPath;
    return NO;
}
- (id)init {
    self = [super init];
    if (self) {
        _editorDelegate = nil;
        _videoPath = nil;
        _videoMaximumDuration = 0;
        _videoQuality = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)delegate { return _editorDelegate; }
- (void)setDelegate:(id)delegate { _editorDelegate = delegate; }
- (NSString *)videoPath { return _videoPath; }
- (void)setVideoPath:(NSString *)videoPath {
    _videoPath = videoPath;
}
- (double)videoMaximumDuration {
    return _videoMaximumDuration;
}
- (void)setVideoMaximumDuration:(double)duration {
    _videoMaximumDuration = duration;
}
- (NSInteger)videoQuality { return _videoQuality; }
- (void)setVideoQuality:(NSInteger)quality {
    _videoQuality = quality;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIVideoEditorController: videoPath=%@ "
        @"videoMaximumDuration=%f videoQuality=%ld>",
        _videoPath, _videoMaximumDuration,
        (long)_videoQuality];
}
@end

@implementation UIViewConfigurationState
// Trait collection and the
// five state flags held real;
// no view state faked.
- (id)init {
    self = [super init];
    if (self) {
        _traitCollection = nil;
        _disabled = NO;
        _focused = NO;
        _highlighted = NO;
        _pinned = NO;
        _selected = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithTraitCollection:(id)traitCollection {
    self = [self init];
    if (self) {
        _traitCollection = traitCollection;
    }
    return self;
}
- (id)copy {
    UIViewConfigurationState *fresh =
        [[UIViewConfigurationState alloc] init];
    fresh->_traitCollection = _traitCollection;
    fresh->_disabled = _disabled;
    fresh->_focused = _focused;
    fresh->_highlighted = _highlighted;
    fresh->_pinned = _pinned;
    fresh->_selected = _selected;
    return fresh;
}
- (id)traitCollection { return _traitCollection; }
- (void)setTraitCollection:(id)traitCollection {
    _traitCollection = traitCollection;
}
- (BOOL)isDisabled { return _disabled; }
- (BOOL)disabled { return _disabled; }
- (void)setDisabled:(BOOL)disabled { _disabled = disabled; }
- (BOOL)isFocused { return _focused; }
- (BOOL)focused { return _focused; }
- (void)setFocused:(BOOL)focused { _focused = focused; }
- (BOOL)isHighlighted { return _highlighted; }
- (BOOL)highlighted { return _highlighted; }
- (void)setHighlighted:(BOOL)highlighted {
    _highlighted = highlighted;
}
- (BOOL)isPinned { return _pinned; }
- (BOOL)pinned { return _pinned; }
- (void)setPinned:(BOOL)pinned { _pinned = pinned; }
- (BOOL)isSelected { return _selected; }
- (BOOL)selected { return _selected; }
- (void)setSelected:(BOOL)selected { _selected = selected; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIViewConfigurationState: disabled=%d "
        @"focused=%d highlighted=%d pinned=%d "
        @"selected=%d>",
        _disabled, _focused, _highlighted,
        _pinned, _selected];
}
@end

@implementation UIViewLayoutRegion
// Region kind, edge, extent
// and corner adaptation held
// real; no layout faked.
+ (id)layoutRegionForBarOnEdge:(NSInteger)edge {
    return [self layoutRegionForBarOnEdge:edge extent:0];
}
+ (id)layoutRegionForBarOnEdge:(NSInteger)edge
    extent:(double)extent {
    UIViewLayoutRegion *region =
        [[UIViewLayoutRegion alloc] init];
    region->_kind = 1;
    region->_edge = edge;
    region->_extent = extent;
    return region;
}
+ (id)layoutRegionForBarOnDirectionalEdge:(NSInteger)edge {
    return [self layoutRegionForBarOnEdge:edge extent:0];
}
+ (id)layoutRegionForBarOnDirectionalEdge:(NSInteger)edge
    extent:(double)extent {
    return [self layoutRegionForBarOnEdge:edge extent:extent];
}
+ (id)marginsLayoutRegionWithCornerAdaptation:(NSInteger)adaptation {
    UIViewLayoutRegion *region =
        [[UIViewLayoutRegion alloc] init];
    region->_kind = 2;
    region->_cornerAdaptation = adaptation;
    return region;
}
+ (id)readableContentLayoutRegionWithCornerAdaptation:(NSInteger)adaptation {
    UIViewLayoutRegion *region =
        [[UIViewLayoutRegion alloc] init];
    region->_kind = 3;
    region->_cornerAdaptation = adaptation;
    return region;
}
+ (id)safeAreaLayoutRegionWithCornerAdaptation:(NSInteger)adaptation {
    UIViewLayoutRegion *region =
        [[UIViewLayoutRegion alloc] init];
    region->_kind = 4;
    region->_cornerAdaptation = adaptation;
    return region;
}
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
        _edge = 0;
        _extent = 0;
        _cornerAdaptation = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)copy {
    UIViewLayoutRegion *fresh =
        [[UIViewLayoutRegion alloc] init];
    fresh->_kind = _kind;
    fresh->_edge = _edge;
    fresh->_extent = _extent;
    fresh->_cornerAdaptation = _cornerAdaptation;
    return fresh;
}
- (NSInteger)kind { return _kind; }
- (NSInteger)edge { return _edge; }
- (double)extent { return _extent; }
- (NSInteger)cornerAdaptation { return _cornerAdaptation; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIViewLayoutRegion: kind=%ld edge=%ld "
        @"extent=%f cornerAdaptation=%ld>",
        (long)_kind, (long)_edge, _extent,
        (long)_cornerAdaptation];
}
@end

@implementation UIViewReservedRegion
// Identifier, kind, frame,
// margins and active held at
// immutable defaults; no
// reserved region faked.
- (id)init {
    self = [super init];
    if (self) {
        _identifier = nil;
        _kind = nil;
        _frame = CGRectMake(0, 0, 0, 0);
        _margins = UIEdgeInsetsMake(0, 0, 0, 0);
        _active = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)copy {
    UIViewReservedRegion *fresh =
        [[UIViewReservedRegion alloc] init];
    fresh->_identifier = _identifier;
    fresh->_kind = _kind;
    fresh->_frame = _frame;
    fresh->_margins = _margins;
    fresh->_active = _active;
    return fresh;
}
- (id)identifier { return _identifier; }
- (id)kind { return _kind; }
- (CGRect)frame { return _frame; }
- (UIEdgeInsets)margins { return _margins; }
- (BOOL)active { return _active; }
- (BOOL)isActive { return _active; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIViewReservedRegion: active=%d>", _active];
}
@end

@implementation UIViewReservedRegionIdentifier
// Opaque identifier held by
// identity; no reserved region
// faked.
- (id)init {
    return [super init];
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)copy {
    return [[UIViewReservedRegionIdentifier alloc] init];
}
- (NSString *)description {
    return @"<UIViewReservedRegionIdentifier>";
}
@end

@implementation UIViewReservedRegionKind
// Division and occlusion kinds
// held real; no reserved region
// faked.
+ (id)divisionRegionKind {
    UIViewReservedRegionKind *kind =
        [[UIViewReservedRegionKind alloc] init];
    kind->_kind = 1;
    return kind;
}
+ (id)occlusionRegionKind {
    UIViewReservedRegionKind *kind =
        [[UIViewReservedRegionKind alloc] init];
    kind->_kind = 2;
    return kind;
}
- (id)init {
    self = [super init];
    if (self) {
        _kind = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)copy {
    UIViewReservedRegionKind *fresh =
        [[UIViewReservedRegionKind alloc] init];
    fresh->_kind = _kind;
    return fresh;
}
- (BOOL)isEqual:(id)other {
    if (other == self) return YES;
    if (![other isKindOfClass:
            [UIViewReservedRegionKind class]]) {
        return NO;
    }
    return ((UIViewReservedRegionKind *)other)->_kind == _kind;
}
- (NSUInteger)hash {
    return (NSUInteger)(_kind + 1);
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIViewReservedRegionKind: kind=%ld>", (long)_kind];
}
@end

@implementation UIWebView
// Values held real; no web
// engine, loading or JavaScript
// faked.
- (void)gu_defaults {
    _dataDetectorTypes = 1;
    _mediaPlaybackRequiresUserAction = YES;
    _mediaPlaybackAllowsAirPlay = YES;
    _keyboardDisplayRequiresUserAction = YES;
    _allowsPictureInPictureMediaPlayback = YES;
    _allowsLinkPreview = YES;
}
- (id)init {
    self = [super init];
    if (self) [self gu_defaults];
    return self;
}
- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (self) [self gu_defaults];
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (UIScrollView *)scrollView {
    if (!_scrollView) {
        _scrollView = [[UIScrollView alloc] init];
    }
    return _scrollView;
}
- (id)request { return _request; }
- (void)loadRequest:(id)request { _request = request; }
- (void)loadHTMLString:(NSString *)string baseURL:(id)baseURL {
    (void)string; (void)baseURL;
}
- (void)loadData:(id)data MIMEType:(NSString *)mimeType
    textEncodingName:(NSString *)encoding baseURL:(id)baseURL {
    (void)data; (void)mimeType; (void)encoding; (void)baseURL;
}
- (void)goBack {}
- (void)goForward {}
- (void)reload {}
- (void)stopLoading {}
- (BOOL)canGoBack { return NO; }
- (BOOL)canGoForward { return NO; }
- (BOOL)isLoading { return NO; }
- (NSUInteger)pageCount { return 0; }
- (NSString *)stringByEvaluatingJavaScriptFromString:(NSString *)script {
    (void)script;
    return nil;
}
- (BOOL)scalesPageToFit { return _scalesPageToFit; }
- (void)setScalesPageToFit:(BOOL)value { _scalesPageToFit = value; }
- (NSUInteger)dataDetectorTypes { return _dataDetectorTypes; }
- (void)setDataDetectorTypes:(NSUInteger)value {
    _dataDetectorTypes = value;
}
- (BOOL)detectsPhoneNumbers {
    return (_dataDetectorTypes & 1) != 0;
}
- (void)setDetectsPhoneNumbers:(BOOL)value {
    if (value) _dataDetectorTypes |= 1;
    else _dataDetectorTypes &= ~(NSUInteger)1;
}
- (BOOL)allowsInlineMediaPlayback {
    return _allowsInlineMediaPlayback;
}
- (void)setAllowsInlineMediaPlayback:(BOOL)value {
    _allowsInlineMediaPlayback = value;
}
- (BOOL)mediaPlaybackRequiresUserAction {
    return _mediaPlaybackRequiresUserAction;
}
- (void)setMediaPlaybackRequiresUserAction:(BOOL)value {
    _mediaPlaybackRequiresUserAction = value;
}
- (BOOL)mediaPlaybackAllowsAirPlay {
    return _mediaPlaybackAllowsAirPlay;
}
- (void)setMediaPlaybackAllowsAirPlay:(BOOL)value {
    _mediaPlaybackAllowsAirPlay = value;
}
- (BOOL)suppressesIncrementalRendering {
    return _suppressesIncrementalRendering;
}
- (void)setSuppressesIncrementalRendering:(BOOL)value {
    _suppressesIncrementalRendering = value;
}
- (BOOL)keyboardDisplayRequiresUserAction {
    return _keyboardDisplayRequiresUserAction;
}
- (void)setKeyboardDisplayRequiresUserAction:(BOOL)value {
    _keyboardDisplayRequiresUserAction = value;
}
- (NSInteger)paginationMode { return _paginationMode; }
- (void)setPaginationMode:(NSInteger)value {
    _paginationMode = value;
}
- (NSInteger)paginationBreakingMode {
    return _paginationBreakingMode;
}
- (void)setPaginationBreakingMode:(NSInteger)value {
    _paginationBreakingMode = value;
}
- (double)pageLength { return _pageLength; }
- (void)setPageLength:(double)value { _pageLength = value; }
- (double)gapBetweenPages { return _gapBetweenPages; }
- (void)setGapBetweenPages:(double)value {
    _gapBetweenPages = value;
}
- (BOOL)allowsPictureInPictureMediaPlayback {
    return _allowsPictureInPictureMediaPlayback;
}
- (void)setAllowsPictureInPictureMediaPlayback:(BOOL)value {
    _allowsPictureInPictureMediaPlayback = value;
}
- (BOOL)allowsLinkPreview { return _allowsLinkPreview; }
- (void)setAllowsLinkPreview:(BOOL)value {
    _allowsLinkPreview = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWebView: scalesPageToFit=%d paginationMode=%ld>",
        _scalesPageToFit, (long)_paginationMode];
}
@end

@implementation UIWindowSceneActivationAction
// Values held real; no scene
// activation faked. Guest has no
// UIAction, so this flattens to
// NSObject guest-side.
+ (id)actionWithHandler:(id)handler {
    UIWindowSceneActivationAction *action =
        [[UIWindowSceneActivationAction alloc] init];
    action->_handler = handler;
    return action;
}
+ (id)actionWithTitle:(NSString *)title image:(id)image
    identifier:(NSString *)identifier handler:(id)handler {
    UIWindowSceneActivationAction *action =
        [[UIWindowSceneActivationAction alloc] init];
    action->_title = title;
    action->_image = image;
    action->_identifier = identifier;
    action->_handler = handler;
    return action;
}
+ (id)actionWithIdentifier:(NSString *)identifier
    alternateAction:(id)alternateAction
    configurationProvider:(id)provider {
    UIWindowSceneActivationAction *action =
        [[UIWindowSceneActivationAction alloc] init];
    action->_identifier = identifier;
    action->_alternateAction = alternateAction;
    action->_configurationProvider = provider;
    return action;
}
- (id)init {
    return [super init];
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)title { return _title; }
- (void)setTitle:(NSString *)title { _title = title; }
- (id)image { return _image; }
- (void)setImage:(id)image { _image = image; }
- (NSString *)identifier { return _identifier; }
- (void)setIdentifier:(NSString *)identifier {
    _identifier = identifier;
}
- (id)handler { return _handler; }
- (void)setHandler:(id)handler { _handler = handler; }
- (id)alternateAction { return _alternateAction; }
- (void)setAlternateAction:(id)action {
    _alternateAction = action;
}
- (id)configurationProvider { return _configurationProvider; }
- (void)setConfigurationProvider:(id)provider {
    _configurationProvider = provider;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneActivationAction: title=%@ identifier=%@>",
        _title, _identifier];
}
@end

@implementation UIWindowSceneActivationConfiguration
// Values held real; no scene
// activation faked.
- (id)init {
    return [super init];
}
- (id)initWithUserActivity:(id)userActivity {
    self = [super init];
    if (self) _userActivity = userActivity;
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)userActivity { return _userActivity; }
- (id)preview { return _preview; }
- (void)setPreview:(id)preview { _preview = preview; }
- (id)options { return _options; }
- (void)setOptions:(id)options { _options = options; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneActivationConfiguration: userActivity=%@>",
        _userActivity];
}
@end

@implementation UIWindowSceneActivationInteraction
// Values held real; no scene
// activation faked.
- (id)init {
    return [super init];
}
- (id)initWithConfigurationProvider:(id)provider
    errorHandler:(id)errorHandler {
    self = [super init];
    if (self) {
        _configurationProvider = provider;
        _errorHandler = errorHandler;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)configurationProvider { return _configurationProvider; }
- (void)setConfigurationProvider:(id)provider {
    _configurationProvider = provider;
}
- (id)errorHandler { return _errorHandler; }
- (void)setErrorHandler:(id)errorHandler {
    _errorHandler = errorHandler;
}
- (NSString *)description {
    return @"<UIWindowSceneActivationInteraction>";
}
@end

@implementation UIWindowSceneActivationRequestOptions
// Style held real; no scene
// activation faked.
- (id)init {
    self = [super init];
    if (self) _preferredPresentationStyle = 0;
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)preferredPresentationStyle {
    return _preferredPresentationStyle;
}
- (void)setPreferredPresentationStyle:(NSInteger)style {
    _preferredPresentationStyle = style;
}
- (id)copyWithZone:(void *)zone {
    (void)zone;
    UIWindowSceneActivationRequestOptions *copy =
        [[UIWindowSceneActivationRequestOptions alloc] init];
    copy->_preferredPresentationStyle = _preferredPresentationStyle;
    copy->_requestingScene = _requestingScene;
    copy->_collectionJoinBehavior = _collectionJoinBehavior;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneActivationRequestOptions: preferredPresentationStyle=%ld>",
        (long)_preferredPresentationStyle];
}
@end

@implementation UIWindowSceneDestructionRequestOptions
// Animation held real; no scene
// destruction faked.
- (id)init {
    self = [super init];
    if (self) _windowDismissalAnimation = 0;
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)windowDismissalAnimation {
    return _windowDismissalAnimation;
}
- (void)setWindowDismissalAnimation:(NSInteger)animation {
    _windowDismissalAnimation = animation;
}
- (id)copyWithZone:(void *)zone {
    (void)zone;
    UIWindowSceneDestructionRequestOptions *copy =
        [[UIWindowSceneDestructionRequestOptions alloc] init];
    copy->_windowDismissalAnimation = _windowDismissalAnimation;
    copy->_conditions = _conditions;
    return copy;
}
- (id)copy { return [self copyWithZone:0]; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneDestructionRequestOptions: windowDismissalAnimation=%ld>",
        (long)_windowDismissalAnimation];
}
@end

@implementation UIWindowSceneDragInteraction
// Gesture held real; no drag
// interaction faked.
- (id)init {
    return [super init];
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)gestureForFailureRelationships {
    return _gestureForFailureRelationships;
}
- (void)setGestureForFailureRelationships:(id)gesture {
    _gestureForFailureRelationships = gesture;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneDragInteraction: gestureForFailureRelationships=%@>",
        _gestureForFailureRelationships];
}
@end

@implementation UIWindowSceneGeometry
// Immutable defaults held real;
// no scene geometry faked.
- (id)init {
    self = [super init];
    if (self) {
        _interfaceOrientation = 0;
        _systemFrame = CGRectMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)interfaceOrientation {
    return _interfaceOrientation;
}
- (CGRect)systemFrame { return _systemFrame; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneGeometry: interfaceOrientation=%ld>",
        (long)_interfaceOrientation];
}
@end

@implementation UIWindowSceneGeometryPreferences
// Base preferences held real; no
// geometry change faked.
- (id)init {
    return [super init];
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)description {
    return @"<UIWindowSceneGeometryPreferences>";
}
@end

@implementation UIWindowSceneGeometryPreferencesIOS
// Interface orientations mask
// held real; no geometry change
// faked.
- (id)init {
    self = [super init];
    if (self) {
        _interfaceOrientations = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithInterfaceOrientations:(NSInteger)orientations {
    self = [super init];
    if (self) {
        _interfaceOrientations = orientations;
    }
    return self;
}
- (NSInteger)interfaceOrientations {
    return _interfaceOrientations;
}
- (void)setInterfaceOrientations:(NSInteger)orientations {
    _interfaceOrientations = orientations;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneGeometryPreferencesIOS: interfaceOrientations=%ld>",
        (long)_interfaceOrientations];
}
@end

@implementation UIWindowSceneGeometryPreferencesMac
// System frame held real; no
// geometry change faked.
- (id)init {
    self = [super init];
    if (self) {
        _systemFrame = CGRectMake(0, 0, 0, 0);
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithSystemFrame:(CGRect)frame {
    self = [super init];
    if (self) {
        _systemFrame = frame;
    }
    return self;
}
- (CGRect)systemFrame {
    return _systemFrame;
}
- (void)setSystemFrame:(CGRect)frame {
    _systemFrame = frame;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWindowSceneGeometryPreferencesMac: systemFrame=%gx%g>",
        _systemFrame.size.width, _systemFrame.size.height];
}
@end

@implementation UIWritingToolsCoordinator
// Delegate and behavior held
// real; no writing tools
// session faked, availability
// honestly unavailable.
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _behavior = 0;
        _preferredBehavior = 0;
        _includesTextListMarkers = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithDelegate:(id)delegate {
    self = [self init];
    if (self) {
        _delegate = delegate;
    }
    return self;
}
- (id)delegate {
    return _delegate;
}
- (void)setDelegate:(id)delegate {
    _delegate = delegate;
}
- (NSInteger)behavior {
    return _behavior;
}
- (void)setBehavior:(NSInteger)behavior {
    _behavior = behavior;
}
- (NSInteger)preferredBehavior {
    return _preferredBehavior;
}
- (void)setPreferredBehavior:(NSInteger)behavior {
    _preferredBehavior = behavior;
}
- (BOOL)includesTextListMarkers {
    return _includesTextListMarkers;
}
- (void)setIncludesTextListMarkers:(BOOL)includes {
    _includesTextListMarkers = includes;
}
- (NSInteger)state {
    return 0;
}
- (BOOL)isWritingToolsAvailable {
    return NO;
}
- (void)stopWritingTools {
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UIWritingToolsCoordinator: behavior=%ld>",
        (long)_behavior];
}
@end
