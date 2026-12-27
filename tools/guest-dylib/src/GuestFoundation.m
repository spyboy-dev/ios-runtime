// GuestFoundation implementation: real string and number
// behavior in guest code. Freestanding: no libc imports, a
// bump arena stands in for malloc, and every method computes
// its result from the receiver's bytes.
#import "GuestFoundation.h"
#include <stdarg.h>

// Ivar offsets are read through the runtime's offset
// variables so the C helpers below stay correct whatever
// instance layout the host realizes. Offset variables are
// 32-bit ints in the Mach-O; reading them as long would
// pick up the neighboring variable in the high half.
extern int gs_off_flags __asm__("_OBJC_IVAR_$_NSString._flags");
extern int gs_off_cstr __asm__("_OBJC_IVAR_$_NSString._cstr");
extern int gs_off_len __asm__("_OBJC_IVAR_$_NSString._len");
extern int gs_off_buf __asm__("_OBJC_IVAR_$_NSMutableString._buf");
extern int gs_off_cap __asm__("_OBJC_IVAR_$_NSMutableString._cap");
extern int gs_off_num_d __asm__("_OBJC_IVAR_$_NSNumber._d");
extern int gs_off_num_i __asm__("_OBJC_IVAR_$_NSNumber._i");
extern int gs_off_num_bool __asm__("_OBJC_IVAR_$_NSNumber._isBool");

#define GS_ARENA_SIZE (1024 * 1024)
static unsigned char gs_arena[GS_ARENA_SIZE];
static NSUInteger gs_arena_next = 0;
static int gs_initialized = 0;

__attribute__((constructor))
static void gs_initialize(void) {
    gs_initialized = 1;
}

static void *gs_alloc(NSUInteger size) {
    NSUInteger aligned = (gs_arena_next + 15) & ~(NSUInteger)15;
    if (aligned + size > GS_ARENA_SIZE) {
        return (void *)0;
    }
    gs_arena_next = aligned + size;
    return gs_arena + aligned;
}

static NSUInteger gs_strlen(const char *s) {
    NSUInteger n = 0;
    if (s) {
        while (s[n]) {
            n++;
        }
    }
    return n;
}

// Receiver layout shared by CFConstantString structs and
// guest NSString instances: flags at +8, byte pointer at
// +16, character count at +24. flags bit 4 (0x10) marks
// UTF-16 storage (CFConstantString 0x7d0); anything else is
// treated as 8-bit storage (0x7c8).
static unsigned long gs_flags(id self) {
    return *(unsigned long *)((char *)self + gs_off_flags);
}

static const void *gs_bytes(id self) {
    return *(const void **)((char *)self + gs_off_cstr);
}

static NSUInteger gs_length(id self) {
    return *(NSUInteger *)((char *)self + gs_off_len);
}

static BOOL gs_is16(id self) {
    return (gs_flags(self) & 0x10) != 0;
}

static unichar gs_unit(id self, NSUInteger index) {
    if (gs_is16(self)) {
        return ((const unichar *)gs_bytes(self))[index];
    }
    return ((const unsigned char *)gs_bytes(self))[index];
}

static void gs_set(id self, const char *bytes, NSUInteger len) {
    *(unsigned long *)((char *)self + gs_off_flags) = 0x7c8;
    *(const char **)((char *)self + gs_off_cstr) = bytes;
    *(NSUInteger *)((char *)self + gs_off_len) = len;
}

// Copy the receiver's units into a fresh arena buffer as
// UTF-8. ASCII and Latin-1 units encode directly; higher
// units encode as two or three byte sequences.
static char *gs_utf8_copy(id self, NSUInteger *out_len) {
    NSUInteger len = gs_length(self);
    char *buf = gs_alloc(len * 3 + 1);
    if (!buf) {
        return (char *)0;
    }
    NSUInteger at = 0;
    for (NSUInteger i = 0; i < len; i++) {
        unichar u = gs_unit(self, i);
        // A surrogate pair is one code point: encode it as
        // a single 4-byte UTF-8 sequence, not two 3-byte
        // halves.
        if (u >= 0xd800 && u <= 0xdbff && i + 1 < len) {
            unichar low = gs_unit(self, i + 1);
            if (low >= 0xdc00 && low <= 0xdfff) {
                unsigned int cp = 0x10000 +
                    (((unsigned int)u - 0xd800) << 10) +
                    ((unsigned int)low - 0xdc00);
                buf[at++] = (char)(0xf0 | (cp >> 18));
                buf[at++] = (char)(0x80 | ((cp >> 12) & 0x3f));
                buf[at++] = (char)(0x80 | ((cp >> 6) & 0x3f));
                buf[at++] = (char)(0x80 | (cp & 0x3f));
                i++;
                continue;
            }
        }
        if (u < 0x80) {
            buf[at++] = (char)u;
        } else if (u < 0x800) {
            buf[at++] = (char)(0xc0 | (u >> 6));
            buf[at++] = (char)(0x80 | (u & 0x3f));
        } else {
            buf[at++] = (char)(0xe0 | (u >> 12));
            buf[at++] = (char)(0x80 | ((u >> 6) & 0x3f));
            buf[at++] = (char)(0x80 | (u & 0x3f));
        }
    }
    buf[at] = 0;
    if (out_len) {
        *out_len = at;
    }
    return buf;
}

static NSString *gs_new_with_units(const unichar *units, NSUInteger len) {
    NSString *result = [[NSString alloc] init];
    if (!result) {
        return (NSString *)0;
    }
    // 8-bit storage is raw bytes, which UTF8String returns
    // as-is, so it only holds ASCII. Any non-ASCII unit
    // stores as UTF-16 so UTF8String encodes it properly.
    BOOL wide = NO;
    for (NSUInteger i = 0; i < len; i++) {
        if (units[i] >= 0x80) {
            wide = YES;
            break;
        }
    }
    if (wide) {
        unichar *copy = gs_alloc((len + 1) * sizeof(unichar));
        if (!copy) {
            return (NSString *)0;
        }
        for (NSUInteger i = 0; i < len; i++) {
            copy[i] = units[i];
        }
        copy[len] = 0;
        *(unsigned long *)((char *)result + gs_off_flags) = 0x7d0;
        *(const void **)((char *)result + gs_off_cstr) = copy;
        *(NSUInteger *)((char *)result + gs_off_len) = len;
        return result;
    }
    char *copy = gs_alloc(len + 1);
    if (!copy) {
        return (NSString *)0;
    }
    for (NSUInteger i = 0; i < len; i++) {
        copy[i] = (char)units[i];
    }
    copy[len] = 0;
    gs_set(result, copy, len);
    return result;
}

static unichar gs_fold(unichar u, BOOL upper) {
    if (upper) {
        if (u >= 'a' && u <= 'z') {
            return (unichar)(u - 'a' + 'A');
        }
        if (u >= 0xe0 && u <= 0xfe && u != 0xf7) {
            return (unichar)(u - 0x20);
        }
    } else {
        if (u >= 'A' && u <= 'Z') {
            return (unichar)(u - 'A' + 'a');
        }
        if (u >= 0xc0 && u <= 0xde && u != 0xd7) {
            return (unichar)(u + 0x20);
        }
    }
    return u;
}

// --- printf-style formatting ---------------------------------
//
// stringWithFormat: and friends run a small formatter over
// the format's UTF-8 bytes. Supported conversions: %% %@ %d
// %i %u %x %X %o %c %s %p %f %F %e %E %g %G with the l, ll,
// z, and h length modifiers, width, precision, and the -, 0,
// +, space, and # flags. Float rendering rounds half away
// from zero at the requested precision.

typedef struct {
    char *out;
    NSUInteger cap;
    NSUInteger len;
} GsSink;

static void gs_sink_put(GsSink *sink, char ch) {
    if (sink->len + 1 < sink->cap) {
        sink->out[sink->len] = ch;
    }
    sink->len++;
}

static void gs_sink_write(GsSink *sink, const char *bytes, NSUInteger count) {
    for (NSUInteger i = 0; i < count; i++) {
        gs_sink_put(sink, bytes[i]);
    }
}

static void gs_sink_repeat(GsSink *sink, char ch, NSUInteger count) {
    for (NSUInteger i = 0; i < count; i++) {
        gs_sink_put(sink, ch);
    }
}

static NSUInteger gs_uint_digits(unsigned long long value, unsigned base, BOOL upper,
                                 char *digits) {
    const char *alphabet = upper ? "0123456789ABCDEF" : "0123456789abcdef";
    NSUInteger count = 0;
    if (value == 0) {
        digits[count++] = '0';
        return count;
    }
    char reversed[24];
    NSUInteger rev = 0;
    while (value > 0) {
        reversed[rev++] = alphabet[value % base];
        value /= base;
    }
    while (rev > 0) {
        digits[count++] = reversed[--rev];
    }
    return count;
}

// Render a non-negative double in fixed notation with the
// given fractional precision into `digits` (no sign). Values
// beyond 1e18 fall back to scientific notation.
static NSUInteger gs_fixed_digits(double value, int precision, char *digits) {
    if (value != value) {
        digits[0] = 'n'; digits[1] = 'a'; digits[2] = 'n';
        return 3;
    }
    if (value > 1e18) {
        digits[0] = 'i'; digits[1] = 'n'; digits[2] = 'f';
        return 3;
    }
    double scale = 1.0;
    for (int i = 0; i < precision; i++) {
        scale *= 10.0;
    }
    double rounded = value * scale + 0.5;
    unsigned long long total = (unsigned long long)rounded;
    unsigned long long whole = precision > 0 ? total / (unsigned long long)scale : total;
    unsigned long long frac = precision > 0 ? total % (unsigned long long)scale : 0;
    NSUInteger at = gs_uint_digits(whole, 10, NO, digits);
    if (precision > 0) {
        digits[at++] = '.';
        char frac_digits[24];
        NSUInteger count = gs_uint_digits(frac, 10, NO, frac_digits);
        for (int i = (int)count; i < precision; i++) {
            digits[at++] = '0';
        }
        for (NSUInteger i = 0; i < count; i++) {
            digits[at++] = frac_digits[i];
        }
    }
    return at;
}

static NSUInteger gs_sci_digits(double value, int precision, BOOL upper, char *digits) {
    if (value != value) {
        digits[0] = 'n'; digits[1] = 'a'; digits[2] = 'n';
        return 3;
    }
    if (value > 1e300) {
        digits[0] = 'i'; digits[1] = 'n'; digits[2] = 'f';
        return 3;
    }
    int exponent = 0;
    double mantissa = value;
    if (mantissa > 0) {
        while (mantissa >= 10.0) {
            mantissa /= 10.0;
            exponent++;
        }
        while (mantissa < 1.0) {
            mantissa *= 10.0;
            exponent--;
        }
    }
    NSUInteger at = gs_fixed_digits(mantissa, precision, digits);
    // Rounding can push the mantissa to 10.000; renormalize.
    if (at >= 2 && digits[0] == '1' && digits[1] == '0') {
        exponent++;
        digits[0] = '1';
        digits[1] = '.';
        for (int i = 0; i < precision; i++) {
            digits[2 + i] = '0';
        }
        at = (NSUInteger)(2 + precision);
        if (precision == 0) {
            at = 1;
        }
    }
    digits[at++] = upper ? 'E' : 'e';
    digits[at++] = exponent < 0 ? '-' : '+';
    int magnitude = exponent < 0 ? -exponent : exponent;
    if (magnitude < 10) {
        digits[at++] = '0';
    }
    at += gs_uint_digits((unsigned long long)magnitude, 10, NO, digits + at);
    return at;
}

static NSUInteger gs_g_digits(double value, int precision, BOOL upper, char *digits) {
    if (precision <= 0) {
        precision = 6;
    }
    if (value == 0) {
        digits[0] = '0';
        return 1;
    }
    int exponent = 0;
    double probe = value;
    while (probe >= 10.0) {
        probe /= 10.0;
        exponent++;
    }
    while (probe < 1.0) {
        probe *= 10.0;
        exponent--;
    }
    NSUInteger at;
    if (exponent < -4 || exponent >= precision) {
        at = gs_sci_digits(value, precision - 1, upper, digits);
        // Trim trailing zeros in the mantissa.
        NSUInteger epos = 0;
        while (epos < at && digits[epos] != 'e' && digits[epos] != 'E') {
            epos++;
        }
        NSUInteger end = epos;
        while (end > 1 && digits[end - 1] == '0') {
            end--;
        }
        if (end > 1 && digits[end - 1] == '.') {
            end--;
        }
        for (NSUInteger i = 0; i < at - epos; i++) {
            digits[end + i] = digits[epos + i];
        }
        return end + (at - epos);
    }
    int frac_precision = precision - 1 - exponent;
    at = gs_fixed_digits(value, frac_precision, digits);
    while (at > 1 && digits[at - 1] == '0') {
        at--;
    }
    if (at > 1 && digits[at - 1] == '.') {
        at--;
    }
    return at;
}

static const char *gs_object_utf8(id object) {
    if (!object) {
        return "(null)";
    }
    if ([object respondsToSelector:@selector(UTF8String)]) {
        const char *utf8 = [(NSString *)object UTF8String];
        return utf8 ? utf8 : "";
    }
    if ([object respondsToSelector:@selector(stringValue)]) {
        NSString *text = [(NSNumber *)object stringValue];
        const char *utf8 = text ? [text UTF8String] : (const char *)0;
        return utf8 ? utf8 : "";
    }
    id described = [object description];
    if (described && described != object &&
        [described respondsToSelector:@selector(UTF8String)]) {
        const char *utf8 = [(NSString *)described UTF8String];
        return utf8 ? utf8 : "";
    }
    return "<object>";
}

static NSUInteger gs_format(GsSink *sink, const char *fmt, va_list ap) {
    NSUInteger i = 0;
    while (fmt[i]) {
        if (fmt[i] != '%') {
            gs_sink_put(sink, fmt[i++]);
            continue;
        }
        i++;
        if (fmt[i] == '%') {
            gs_sink_put(sink, '%');
            i++;
            continue;
        }
        BOOL left = NO, zero_pad = NO, plus = NO, space = NO, alternate = NO;
        BOOL flagging = YES;
        while (flagging) {
            switch (fmt[i]) {
                case '-': left = YES; i++; break;
                case '0': zero_pad = YES; i++; break;
                case '+': plus = YES; i++; break;
                case ' ': space = YES; i++; break;
                case '#': alternate = YES; i++; break;
                default: flagging = NO; break;
            }
        }
        int width = -1;
        if (fmt[i] == '*') {
            width = va_arg(ap, int);
            i++;
        } else {
            while (fmt[i] >= '0' && fmt[i] <= '9') {
                width = (width < 0 ? 0 : width) * 10 + (fmt[i] - '0');
                i++;
            }
        }
        int precision = -1;
        if (fmt[i] == '.') {
            i++;
            precision = 0;
            if (fmt[i] == '*') {
                precision = va_arg(ap, int);
                i++;
            } else {
                while (fmt[i] >= '0' && fmt[i] <= '9') {
                    precision = precision * 10 + (fmt[i] - '0');
                    i++;
                }
            }
        }
        int length_kind = 0; // 0 int, 1 long, 2 long long, 3 size_t
        if (fmt[i] == 'l') {
            length_kind = 1;
            i++;
            if (fmt[i] == 'l') {
                length_kind = 2;
                i++;
            }
        } else if (fmt[i] == 'z' || fmt[i] == 't') {
            length_kind = 3;
            i++;
        } else if (fmt[i] == 'h') {
            i++;
            if (fmt[i] == 'h') {
                i++;
            }
        } else if (fmt[i] == 'q') {
            length_kind = 2;
            i++;
        }
        char conversion = fmt[i];
        if (conversion) {
            i++;
        }
        char body[64];
        NSUInteger body_len = 0;
        char sign = 0;
        const char *prefix = "";
        NSUInteger prefix_len = 0;
        const char *text = (const char *)0;
        NSUInteger text_len = 0;
        BOOL numeric = NO;
        switch (conversion) {
            case '@': {
                id object = va_arg(ap, id);
                text = gs_object_utf8(object);
                text_len = gs_strlen(text);
                break;
            }
            case 's': {
                text = va_arg(ap, const char *);
                if (!text) {
                    text = "(null)";
                }
                text_len = gs_strlen(text);
                if (precision >= 0 && text_len > (NSUInteger)precision) {
                    text_len = (NSUInteger)precision;
                }
                break;
            }
            case 'c': {
                body[0] = (char)va_arg(ap, int);
                body_len = 1;
                break;
            }
            case 'p': {
                void *pointer = va_arg(ap, void *);
                prefix = "0x";
                prefix_len = 2;
                body_len = gs_uint_digits((unsigned long long)(unsigned long)pointer,
                                          16, NO, body);
                numeric = YES;
                break;
            }
            case 'd':
            case 'i': {
                long long value;
                if (length_kind == 2) {
                    value = va_arg(ap, long long);
                } else if (length_kind == 1 || length_kind == 3) {
                    value = va_arg(ap, long);
                } else {
                    value = va_arg(ap, int);
                }
                unsigned long long magnitude = value < 0
                    ? (unsigned long long)(-value)
                    : (unsigned long long)value;
                if (value < 0) {
                    sign = '-';
                } else if (plus) {
                    sign = '+';
                } else if (space) {
                    sign = ' ';
                }
                body_len = gs_uint_digits(magnitude, 10, NO, body);
                numeric = YES;
                break;
            }
            case 'u':
            case 'x':
            case 'X':
            case 'o': {
                unsigned long long value;
                if (length_kind == 2) {
                    value = va_arg(ap, unsigned long long);
                } else if (length_kind == 1 || length_kind == 3) {
                    value = va_arg(ap, unsigned long);
                } else {
                    value = va_arg(ap, unsigned int);
                }
                unsigned base = conversion == 'u' ? 10 : (conversion == 'o' ? 8 : 16);
                if (alternate && conversion == 'x') {
                    prefix = "0x";
                    prefix_len = 2;
                } else if (alternate && conversion == 'X') {
                    prefix = "0X";
                    prefix_len = 2;
                } else if (alternate && conversion == 'o') {
                    prefix = "0";
                    prefix_len = 1;
                }
                body_len = gs_uint_digits(value, base, conversion == 'X', body);
                numeric = YES;
                break;
            }
            case 'f':
            case 'F':
            case 'e':
            case 'E':
            case 'g':
            case 'G': {
                double value = va_arg(ap, double);
                if (value < 0) {
                    sign = '-';
                    value = -value;
                } else if (plus) {
                    sign = '+';
                } else if (space) {
                    sign = ' ';
                }
                int prec = precision < 0 ? 6 : precision;
                if (conversion == 'f' || conversion == 'F') {
                    body_len = gs_fixed_digits(value, prec, body);
                } else if (conversion == 'e' || conversion == 'E') {
                    body_len = gs_sci_digits(value, prec, conversion == 'E', body);
                } else {
                    body_len = gs_g_digits(value, prec, conversion == 'G', body);
                }
                numeric = YES;
                break;
            }
            default: {
                body[0] = '%';
                body[1] = conversion ? conversion : '?';
                body_len = 2;
                break;
            }
        }
        NSUInteger content = (sign ? 1 : 0) + prefix_len + (text ? text_len : body_len);
        NSUInteger pad = 0;
        if (width > 0 && content < (NSUInteger)width) {
            pad = (NSUInteger)width - content;
        }
        if (!left && !(zero_pad && numeric)) {
            gs_sink_repeat(sink, ' ', pad);
        }
        if (sign) {
            gs_sink_put(sink, sign);
        }
        if (prefix_len) {
            gs_sink_write(sink, prefix, prefix_len);
        }
        if (!left && zero_pad && numeric) {
            gs_sink_repeat(sink, '0', pad);
        }
        if (text) {
            gs_sink_write(sink, text, text_len);
        } else {
            gs_sink_write(sink, body, body_len);
        }
        if (left) {
            gs_sink_repeat(sink, ' ', pad);
        }
    }
    if (sink->cap > 0) {
        sink->out[sink->len < sink->cap ? sink->len : sink->cap - 1] = 0;
    }
    return sink->len;
}

static NSString *gs_formatted_string(NSString *format, va_list ap) {
    const char *fmt = format ? [format UTF8String] : "";
    char *buffer = gs_alloc(8192);
    if (!buffer) {
        return (NSString *)0;
    }
    GsSink sink = {buffer, 8192, 0};
    gs_format(&sink, fmt ? fmt : "", ap);
    return [NSString stringWithUTF8String:buffer];
}

@implementation NSString {
    unsigned long _flags;
    const char *_cstr;
    NSUInteger _len;
}

+ (NSString *)stringWithUTF8String:(const char *)bytes {
    return [[self alloc] initWithUTF8String:bytes];
}

- (id)initWithUTF8String:(const char *)bytes {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    NSUInteger len = gs_strlen(bytes);
    // Decode UTF-8 into UTF-16 units: a parsed JSON string
    // ending in U+00E9 must equal the constant string for
    // the same text (one unit), not hold the two raw UTF-8
    // bytes as two units. ASCII keeps the 8-bit storage.
    // Invalid UTF-8 keeps the legacy raw-byte storage;
    // internal callers pass single bytes and Latin-1-ish
    // buffers through here.
    BOOL non_ascii = NO;
    for (NSUInteger i = 0; i < len; i++) {
        if ((unsigned char)bytes[i] >= 0x80) {
            non_ascii = YES;
            break;
        }
    }
    if (non_ascii) {
        unichar *units = gs_alloc((len + 1) * sizeof(unichar));
        if (!units) {
            return (id)0;
        }
        NSUInteger at = 0;
        BOOL valid = YES;
        for (NSUInteger i = 0; i < len && valid;) {
            unsigned char c = (unsigned char)bytes[i];
            unsigned int cp;
            NSUInteger extra;
            if (c < 0x80) {
                cp = c;
                extra = 0;
            } else if ((c & 0xe0) == 0xc0) {
                cp = c & 0x1f;
                extra = 1;
            } else if ((c & 0xf0) == 0xe0) {
                cp = c & 0x0f;
                extra = 2;
            } else if ((c & 0xf8) == 0xf0) {
                cp = c & 0x07;
                extra = 3;
            } else {
                valid = NO;
                break;
            }
            if (extra && i + extra >= len) {
                valid = NO;
                break;
            }
            for (NSUInteger k = 1; k <= extra; k++) {
                unsigned char cont = (unsigned char)bytes[i + k];
                if ((cont & 0xc0) != 0x80) {
                    valid = NO;
                    break;
                }
                cp = (cp << 6) | (cont & 0x3f);
            }
            if (!valid) {
                break;
            }
            // Reject overlong forms, encoded surrogates,
            // and code points past U+10FFFF.
            if ((extra == 1 && cp < 0x80) ||
                (extra == 2 && cp < 0x800) ||
                (extra == 3 && cp < 0x10000) ||
                cp > 0x10ffff ||
                (cp >= 0xd800 && cp <= 0xdfff)) {
                valid = NO;
                break;
            }
            i += extra + 1;
            if (cp >= 0x10000) {
                cp -= 0x10000;
                units[at++] = (unichar)(0xd800 + (cp >> 10));
                units[at++] = (unichar)(0xdc00 + (cp & 0x3ff));
            } else {
                units[at++] = (unichar)cp;
            }
        }
        if (valid) {
            units[at] = 0;
            *(unsigned long *)((char *)self + gs_off_flags) = 0x7d0;
            *(const void **)((char *)self + gs_off_cstr) = units;
            *(NSUInteger *)((char *)self + gs_off_len) = at;
            return self;
        }
    }
    char *copy = gs_alloc(len + 1);
    if (!copy) {
        return (id)0;
    }
    for (NSUInteger i = 0; i < len; i++) {
        copy[i] = bytes[i];
    }
    copy[len] = 0;
    gs_set(self, copy, len);
    return self;
}

- (NSUInteger)length {
    return gs_length(self);
}

- (unichar)characterAtIndex:(NSUInteger)index {
    if (index >= gs_length(self)) {
        return 0;
    }
    return gs_unit(self, index);
}

- (const char *)UTF8String {
    if (!gs_is16(self)) {
        const char *bytes = gs_bytes(self);
        return bytes ? bytes : "";
    }
    char *copy = gs_utf8_copy(self, (NSUInteger *)0);
    return copy ? copy : "";
}

- (NSData *)dataUsingEncoding:(NSUInteger)encoding {
    // 4 = NSUTF8StringEncoding, 1 = NSASCIIStringEncoding.
    // Other encodings return nil rather than wrong bytes.
    if (encoding != 4 && encoding != 1) {
        return (NSData *)0;
    }
    const char *utf8 = [self UTF8String];
    return [NSData dataWithBytes:utf8 length:gs_strlen(utf8)];
}

- (id)initWithData:(NSData *)data encoding:(NSUInteger)encoding {
    if (!data || (encoding != 4 && encoding != 1)) {
        return (id)0;
    }
    // Copy into a NUL-terminated buffer; embedded NULs
    // truncate, matching the guest string storage.
    NSUInteger length = [data length];
    char *buf = gs_alloc(length + 1);
    const unsigned char *src = (const unsigned char *)[data bytes];
    for (NSUInteger i = 0; i < length; i++) {
        buf[i] = (char)src[i];
    }
    buf[length] = 0;
    return [self initWithUTF8String:buf];
}

- (BOOL)isEqualToString:(NSString *)string {
    if (!string) {
        return NO;
    }
    NSUInteger len = gs_length(self);
    if (len != gs_length(string)) {
        return NO;
    }
    for (NSUInteger i = 0; i < len; i++) {
        if (gs_unit(self, i) != gs_unit(string, i)) {
            return NO;
        }
    }
    return YES;
}

- (NSString *)stringByAppendingString:(NSString *)string {
    NSUInteger a = gs_length(self);
    NSUInteger b = string ? gs_length(string) : 0;
    unichar units[1024];
    if (a + b > 1024) {
        return (NSString *)0;
    }
    for (NSUInteger i = 0; i < a; i++) {
        units[i] = gs_unit(self, i);
    }
    for (NSUInteger i = 0; i < b; i++) {
        units[a + i] = gs_unit(string, i);
    }
    return gs_new_with_units(units, a + b);
}

- (NSRange)rangeOfString:(NSString *)string {
    NSUInteger len = gs_length(self);
    NSUInteger needle = string ? gs_length(string) : 0;
    if (needle == 0) {
        return NSMakeRange(0, 0);
    }
    if (needle > len) {
        return NSMakeRange(NSNotFound, 0);
    }
    for (NSUInteger start = 0; start + needle <= len; start++) {
        BOOL match = YES;
        for (NSUInteger i = 0; i < needle; i++) {
            if (gs_unit(self, start + i) != gs_unit(string, i)) {
                match = NO;
                break;
            }
        }
        if (match) {
            return NSMakeRange(start, needle);
        }
    }
    return NSMakeRange(NSNotFound, 0);
}

- (BOOL)hasPrefix:(NSString *)string {
    NSUInteger needle = string ? gs_length(string) : 0;
    if (needle > gs_length(self)) {
        return NO;
    }
    for (NSUInteger i = 0; i < needle; i++) {
        if (gs_unit(self, i) != gs_unit(string, i)) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)hasSuffix:(NSString *)string {
    NSUInteger len = gs_length(self);
    NSUInteger needle = string ? gs_length(string) : 0;
    if (needle > len) {
        return NO;
    }
    for (NSUInteger i = 0; i < needle; i++) {
        if (gs_unit(self, len - needle + i) != gs_unit(string, i)) {
            return NO;
        }
    }
    return YES;
}

- (NSString *)uppercaseString {
    NSUInteger len = gs_length(self);
    unichar units[1024];
    if (len > 1024) {
        return (NSString *)0;
    }
    for (NSUInteger i = 0; i < len; i++) {
        units[i] = gs_fold(gs_unit(self, i), YES);
    }
    return gs_new_with_units(units, len);
}

- (NSString *)lowercaseString {
    NSUInteger len = gs_length(self);
    unichar units[1024];
    if (len > 1024) {
        return (NSString *)0;
    }
    for (NSUInteger i = 0; i < len; i++) {
        units[i] = gs_fold(gs_unit(self, i), NO);
    }
    return gs_new_with_units(units, len);
}

- (NSString *)substringFromIndex:(NSUInteger)index {
    NSUInteger len = gs_length(self);
    if (index > len) {
        return (NSString *)0;
    }
    return [self substringWithRange:NSMakeRange(index, len - index)];
}

- (NSString *)substringToIndex:(NSUInteger)index {
    if (index > gs_length(self)) {
        return (NSString *)0;
    }
    return [self substringWithRange:NSMakeRange(0, index)];
}

- (NSString *)substringWithRange:(NSRange)range {
    NSUInteger len = gs_length(self);
    if (range.location > len || range.length > len - range.location) {
        return (NSString *)0;
    }
    unichar units[1024];
    if (range.length > 1024) {
        return (NSString *)0;
    }
    for (NSUInteger i = 0; i < range.length; i++) {
        units[i] = gs_unit(self, range.location + i);
    }
    return gs_new_with_units(units, range.length);
}

- (NSInteger)intValue {
    NSUInteger len = gs_length(self);
    NSUInteger i = 0;
    while (i < len && (gs_unit(self, i) == ' ' || gs_unit(self, i) == '\t')) {
        i++;
    }
    BOOL negative = NO;
    if (i < len && (gs_unit(self, i) == '-' || gs_unit(self, i) == '+')) {
        negative = gs_unit(self, i) == '-';
        i++;
    }
    NSInteger value = 0;
    BOOL any = NO;
    while (i < len) {
        unichar u = gs_unit(self, i);
        if (u < '0' || u > '9') {
            break;
        }
        value = value * 10 + (u - '0');
        any = YES;
        i++;
    }
    if (!any) {
        return 0;
    }
    return negative ? -value : value;
}

- (double)doubleValue {
    NSUInteger len = gs_length(self);
    NSUInteger i = 0;
    while (i < len && (gs_unit(self, i) == ' ' || gs_unit(self, i) == '\t')) {
        i++;
    }
    BOOL negative = NO;
    if (i < len && (gs_unit(self, i) == '-' || gs_unit(self, i) == '+')) {
        negative = gs_unit(self, i) == '-';
        i++;
    }
    double value = 0;
    BOOL any = NO;
    while (i < len) {
        unichar u = gs_unit(self, i);
        if (u < '0' || u > '9') {
            break;
        }
        value = value * 10 + (u - '0');
        any = YES;
        i++;
    }
    if (i < len && gs_unit(self, i) == '.') {
        i++;
        double place = 0.1;
        while (i < len) {
            unichar u = gs_unit(self, i);
            if (u < '0' || u > '9') {
                break;
            }
            value += (u - '0') * place;
            place *= 0.1;
            any = YES;
            i++;
        }
    }
    if (!any) {
        return 0;
    }
    // Exponent part (JSON numbers like 1.5e2, NSString
    // doubleValue semantics): e/E, optional sign, digits.
    // A bare e with no digits is not part of the number.
    if (i < len && (gs_unit(self, i) == 'e' || gs_unit(self, i) == 'E')) {
        NSUInteger j = i + 1;
        BOOL exp_negative = NO;
        if (j < len && (gs_unit(self, j) == '-' || gs_unit(self, j) == '+')) {
            exp_negative = gs_unit(self, j) == '-';
            j++;
        }
        NSInteger exponent = 0;
        BOOL exp_any = NO;
        while (j < len) {
            unichar u = gs_unit(self, j);
            if (u < '0' || u > '9') {
                break;
            }
            if (exponent < 400) {
                exponent = exponent * 10 + (u - '0');
            }
            exp_any = YES;
            j++;
        }
        if (exp_any) {
            if (exponent > 400) {
                exponent = 400;
            }
            for (NSInteger k = 0; k < exponent; k++) {
                value = exp_negative ? value / 10 : value * 10;
            }
        }
    }
    return negative ? -value : value;
}

+ (NSString *)string {
    return [self stringWithUTF8String:""];
}

+ (NSString *)stringWithString:(NSString *)string {
    return [[self alloc] initWithString:string];
}

- (id)initWithString:(NSString *)string {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    NSUInteger len = string ? gs_length(string) : 0;
    unichar units[1024];
    if (len > 1024) {
        return (id)0;
    }
    for (NSUInteger i = 0; i < len; i++) {
        units[i] = gs_unit(string, i);
    }
    NSString *built = gs_new_with_units(units, len);
    if (!built) {
        return (id)0;
    }
    gs_set(self, gs_bytes(built), gs_length(built));
    *(unsigned long *)((char *)self + gs_off_flags) = gs_flags(built);
    return self;
}

+ (NSString *)stringWithCharacters:(const unichar *)characters length:(NSUInteger)length {
    return gs_new_with_units(characters, length);
}

- (id)initWithCharacters:(const unichar *)characters length:(NSUInteger)length {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    NSString *built = gs_new_with_units(characters, length);
    if (!built) {
        return (id)0;
    }
    gs_set(self, gs_bytes(built), gs_length(built));
    *(unsigned long *)((char *)self + gs_off_flags) = gs_flags(built);
    return self;
}

+ (NSString *)stringWithFormat:(NSString *)format, ... {
    va_list ap;
    va_start(ap, format);
    NSString *result = gs_formatted_string(format, ap);
    va_end(ap);
    return result;
}

- (id)initWithFormat:(NSString *)format arguments:(va_list)arguments {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    NSString *built = gs_formatted_string(format, arguments);
    if (!built) {
        return (id)0;
    }
    gs_set(self, gs_bytes(built), gs_length(built));
    *(unsigned long *)((char *)self + gs_off_flags) = gs_flags(built);
    return self;
}

- (NSString *)stringByAppendingFormat:(NSString *)format, ... {
    va_list ap;
    va_start(ap, format);
    NSString *tail = gs_formatted_string(format, ap);
    va_end(ap);
    return [self stringByAppendingString:tail];
}

- (BOOL)containsString:(NSString *)string {
    return [self rangeOfString:string].location != NSNotFound;
}

- (NSString *)stringByReplacingOccurrencesOfString:(NSString *)target
                                        withString:(NSString *)replacement {
    if (!target || [target length] == 0) {
        return [NSString stringWithString:self];
    }
    NSMutableString *result = [NSMutableString stringWithString:@""];
    NSUInteger len = [self length];
    NSUInteger at = 0;
    while (at < len) {
        NSString *rest = [self substringFromIndex:at];
        NSRange found = [rest rangeOfString:target];
        if (found.location == NSNotFound) {
            [result appendString:rest];
            break;
        }
        [result appendString:[rest substringToIndex:found.location]];
        [result appendString:replacement ? replacement : @""];
        at += found.location + found.length;
    }
    return [NSString stringWithString:result];
}

- (NSArray *)componentsSeparatedByString:(NSString *)separator {
    NSMutableArray *parts = [NSMutableArray array];
    if (!separator || [separator length] == 0) {
        [parts addObject:[NSString stringWithString:self]];
        return parts;
    }
    NSUInteger len = [self length];
    NSUInteger at = 0;
    while (at <= len) {
        NSString *rest = [self substringFromIndex:at];
        NSRange found = [rest rangeOfString:separator];
        if (found.location == NSNotFound) {
            [parts addObject:rest];
            break;
        }
        [parts addObject:[rest substringToIndex:found.location]];
        at += found.location + found.length;
    }
    return parts;
}

- (void)getCharacters:(unichar *)buffer range:(NSRange)range {
    NSUInteger len = gs_length(self);
    for (NSUInteger i = 0; i < range.length; i++) {
        NSUInteger at = range.location + i;
        buffer[i] = at < len ? gs_unit(self, at) : 0;
    }
}

- (NSUInteger)lengthOfBytesUsingEncoding:(NSUInteger)encoding {
    NSUInteger len = 0;
    gs_utf8_copy(self, &len);
    return len;
}

- (BOOL)boolValue {
    NSUInteger len = gs_length(self);
    NSUInteger i = 0;
    while (i < len && (gs_unit(self, i) == ' ' || gs_unit(self, i) == '\t')) {
        i++;
    }
    if (i >= len) {
        return NO;
    }
    unichar u = gs_unit(self, i);
    return u == 'y' || u == 'Y' || u == 't' || u == 'T' ||
           (u >= '1' && u <= '9') || u == '-';
}

- (NSInteger)integerValue {
    return [self intValue];
}

- (long long)longLongValue {
    return (long long)[self intValue];
}

- (float)floatValue {
    return (float)[self doubleValue];
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[NSString class]]) {
        return NO;
    }
    return [self isEqualToString:(NSString *)other];
}

- (NSUInteger)hash {
    NSUInteger len = gs_length(self);
    NSUInteger hash = 5381;
    for (NSUInteger i = 0; i < len; i++) {
        hash = hash * 33 + gs_unit(self, i);
    }
    return hash;
}

- (id)copyWithZone:(void *)zone {
    return [NSString stringWithString:self];
}

- (id)copy {
    return [NSString stringWithString:self];
}

- (id)mutableCopyWithZone:(void *)zone {
    return [NSMutableString stringWithString:self];
}

- (id)mutableCopy {
    return [NSMutableString stringWithString:self];
}

- (NSString *)description {
    return self;
}

@end

@implementation NSMutableString {
    char *_buf;
    NSUInteger _cap;
}

+ (NSMutableString *)stringWithString:(NSString *)string {
    NSMutableString *result = [[self alloc] init];
    if (!result) {
        return (NSMutableString *)0;
    }
    [result setString:string];
    return result;
}

- (void)setString:(NSString *)string {
    NSUInteger len = string ? gs_length(string) : 0;
    BOOL wide = NO;
    for (NSUInteger i = 0; i < len; i++) {
        if (gs_unit(string, i) >= 0x80) {
            wide = YES;
            break;
        }
    }
    if (wide) {
        unichar *buf = gs_alloc((len + 64) * sizeof(unichar));
        if (!buf) {
            return;
        }
        for (NSUInteger i = 0; i < len; i++) {
            buf[i] = gs_unit(string, i);
        }
        buf[len] = 0;
        *(unichar **)((char *)self + gs_off_buf) = buf;
        *(NSUInteger *)((char *)self + gs_off_cap) = len + 64;
        *(unsigned long *)((char *)self + gs_off_flags) = 0x7d0;
        *(const void **)((char *)self + gs_off_cstr) = buf;
        *(NSUInteger *)((char *)self + gs_off_len) = len;
        return;
    }
    char *buf = gs_alloc(len + 64);
    if (!buf) {
        return;
    }
    for (NSUInteger i = 0; i < len; i++) {
        buf[i] = (char)gs_unit(string, i);
    }
    buf[len] = 0;
    *(char **)((char *)self + gs_off_buf) = buf;
    *(NSUInteger *)((char *)self + gs_off_cap) = len + 64;
    gs_set(self, buf, len);
}

- (void)appendString:(NSString *)string {
    if (!string) {
        return;
    }
    NSUInteger add = gs_length(string);
    NSUInteger len = gs_length(self);
    // Wide when either side holds a non-ASCII unit; the
    // buffer then stores UTF-16 units (cap counts units).
    // Pure ASCII keeps the 8-bit buffer (cap counts bytes,
    // which is the same number).
    BOOL wide = gs_is16(self);
    for (NSUInteger i = 0; i < add && !wide; i++) {
        if (gs_unit(string, i) >= 0x80) {
            wide = YES;
        }
    }
    if (wide) {
        unichar *buf = gs_is16(self)
            ? *(unichar **)((char *)self + gs_off_buf) : (unichar *)0;
        NSUInteger cap = buf
            ? *(NSUInteger *)((char *)self + gs_off_cap) : 0;
        if (!buf || len + add + 1 > cap) {
            NSUInteger new_cap = (len + add + 1) * 2 + 64;
            unichar *grown = gs_alloc(new_cap * sizeof(unichar));
            if (!grown) {
                return;
            }
            for (NSUInteger i = 0; i < len; i++) {
                grown[i] = gs_unit(self, i);
            }
            buf = grown;
            cap = new_cap;
            *(unichar **)((char *)self + gs_off_buf) = buf;
            *(NSUInteger *)((char *)self + gs_off_cap) = cap;
        }
        for (NSUInteger i = 0; i < add; i++) {
            buf[len + i] = gs_unit(string, i);
        }
        buf[len + add] = 0;
        *(unsigned long *)((char *)self + gs_off_flags) = 0x7d0;
        *(const void **)((char *)self + gs_off_cstr) = buf;
        *(NSUInteger *)((char *)self + gs_off_len) = len + add;
        return;
    }
    char *buf = *(char **)((char *)self + gs_off_buf);
    NSUInteger cap = *(NSUInteger *)((char *)self + gs_off_cap);
    if (!buf || len + add + 1 > cap) {
        NSUInteger new_cap = (len + add + 1) * 2 + 64;
        char *grown = gs_alloc(new_cap);
        if (!grown) {
            return;
        }
        for (NSUInteger i = 0; i < len; i++) {
            grown[i] = buf ? buf[i] : (char)gs_unit(self, i);
        }
        buf = grown;
        cap = new_cap;
        *(char **)((char *)self + gs_off_buf) = buf;
        *(NSUInteger *)((char *)self + gs_off_cap) = cap;
    }
    for (NSUInteger i = 0; i < add; i++) {
        buf[len + i] = (char)gs_unit(string, i);
    }
    buf[len + add] = 0;
    gs_set(self, buf, len + add);
}

+ (NSMutableString *)stringWithFormat:(NSString *)format, ... {
    va_list ap;
    va_start(ap, format);
    NSString *built = gs_formatted_string(format, ap);
    va_end(ap);
    return [self stringWithString:built];
}

+ (NSMutableString *)stringWithCapacity:(NSUInteger)capacity {
    return [self stringWithString:@""];
}

- (id)initWithCapacity:(NSUInteger)capacity {
    self = [super init];
    if (self) {
        [self setString:@""];
    }
    return self;
}

- (id)initWithString:(NSString *)string {
    self = [super init];
    if (self) {
        [self setString:string];
    }
    return self;
}

- (void)appendFormat:(NSString *)format, ... {
    va_list ap;
    va_start(ap, format);
    NSString *tail = gs_formatted_string(format, ap);
    va_end(ap);
    [self appendString:tail];
}

- (void)replaceCharactersInRange:(NSRange)range withString:(NSString *)string {
    NSUInteger len = gs_length(self);
    if (range.location > len || range.length > len - range.location) {
        return;
    }
    NSUInteger add = string ? gs_length(string) : 0;
    NSUInteger total = len - range.length + add;
    unichar units[2048];
    if (total > 2048) {
        return;
    }
    NSUInteger at = 0;
    for (NSUInteger i = 0; i < range.location; i++) {
        units[at++] = gs_unit(self, i);
    }
    for (NSUInteger i = 0; i < add; i++) {
        units[at++] = gs_unit(string, i);
    }
    for (NSUInteger i = range.location + range.length; i < len; i++) {
        units[at++] = gs_unit(self, i);
    }
    [self setString:gs_new_with_units(units, total)];
}

- (void)insertString:(NSString *)string atIndex:(NSUInteger)index {
    [self replaceCharactersInRange:NSMakeRange(index, 0) withString:string];
}

- (void)deleteCharactersInRange:(NSRange)range {
    [self replaceCharactersInRange:range withString:@""];
}

- (id)copy {
    return [NSString stringWithString:self];
}

- (id)copyWithZone:(void *)zone {
    return [NSString stringWithString:self];
}

@end

@implementation NSNumber {
    double _d;
    NSInteger _i;
    // Bool tag: JSON round-trips true/false only when the
    // number remembers it was created as a bool, the same
    // distinction objCType "c" carries on Apple platforms.
    NSInteger _isBool;
}

+ (NSNumber *)numberWithInt:(int)value {
    NSNumber *result = [[self alloc] init];
    if (!result) {
        return (NSNumber *)0;
    }
    *(NSInteger *)((char *)result + gs_off_num_i) = value;
    *(double *)((char *)result + gs_off_num_d) = (double)value;
    *(NSInteger *)((char *)result + gs_off_num_bool) = 0;
    return result;
}

+ (NSNumber *)numberWithDouble:(double)value {
    NSNumber *result = [[self alloc] init];
    if (!result) {
        return (NSNumber *)0;
    }
    *(double *)((char *)result + gs_off_num_d) = value;
    *(NSInteger *)((char *)result + gs_off_num_i) = (NSInteger)value;
    *(NSInteger *)((char *)result + gs_off_num_bool) = 0;
    return result;
}

- (NSInteger)intValue {
    return *(NSInteger *)((char *)self + gs_off_num_i);
}

- (double)doubleValue {
    return *(double *)((char *)self + gs_off_num_d);
}

- (BOOL)boolValue {
    return [self doubleValue] != 0;
}

- (NSString *)stringValue {
    double d = [self doubleValue];
    NSInteger i = [self intValue];
    char buf[40];
    NSUInteger at = 0;
    if (d == (double)i) {
        BOOL negative = i < 0;
        unsigned long magnitude = negative ? (unsigned long)(-i) : (unsigned long)i;
        char digits[24];
        NSUInteger count = 0;
        if (magnitude == 0) {
            digits[count++] = '0';
        }
        while (magnitude > 0) {
            digits[count++] = (char)('0' + (magnitude % 10));
            magnitude /= 10;
        }
        if (negative) {
            buf[at++] = '-';
        }
        while (count > 0) {
            buf[at++] = digits[--count];
        }
    } else {
        // Fixed six-decimal rendering with trailing zeros
        // trimmed; enough for the fixture's values.
        BOOL negative = d < 0;
        double magnitude = negative ? -d : d;
        unsigned long whole = (unsigned long)magnitude;
        double fraction = magnitude - (double)whole;
        if (negative) {
            buf[at++] = '-';
        }
        char digits[24];
        NSUInteger count = 0;
        if (whole == 0) {
            digits[count++] = '0';
        }
        while (whole > 0) {
            digits[count++] = (char)('0' + (whole % 10));
            whole /= 10;
        }
        while (count > 0) {
            buf[at++] = digits[--count];
        }
        buf[at++] = '.';
        NSUInteger frac_start = at;
        for (int digit = 0; digit < 6; digit++) {
            fraction *= 10;
            unsigned long value = (unsigned long)fraction;
            buf[at++] = (char)('0' + value);
            fraction -= (double)value;
        }
        while (at > frac_start + 1 && buf[at - 1] == '0') {
            at--;
        }
    }
    buf[at] = 0;
    return [NSString stringWithUTF8String:buf];
}

- (BOOL)isEqualToNumber:(NSNumber *)number {
    return number && [self doubleValue] == [number doubleValue];
}

- (NSInteger)compare:(NSNumber *)number {
    double a = [self doubleValue];
    double b = number ? [number doubleValue] : 0;
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

+ (NSNumber *)numberWithBool:(BOOL)value {
    NSNumber *result = [self numberWithInt:value ? 1 : 0];
    if (result) {
        *(NSInteger *)((char *)result + gs_off_num_bool) = 1;
    }
    return result;
}

- (id)initWithBool:(BOOL)value {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    *(NSInteger *)((char *)self + gs_off_num_i) = value ? 1 : 0;
    *(double *)((char *)self + gs_off_num_d) = value ? 1.0 : 0.0;
    *(NSInteger *)((char *)self + gs_off_num_bool) = 1;
    return self;
}

- (id)initWithInt:(int)value {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    *(NSInteger *)((char *)self + gs_off_num_i) = value;
    *(double *)((char *)self + gs_off_num_d) = (double)value;
    *(NSInteger *)((char *)self + gs_off_num_bool) = 0;
    return self;
}

- (id)initWithDouble:(double)value {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    *(double *)((char *)self + gs_off_num_d) = value;
    *(NSInteger *)((char *)self + gs_off_num_i) = (NSInteger)value;
    *(NSInteger *)((char *)self + gs_off_num_bool) = 0;
    return self;
}

- (const char *)objCType {
    if (*(NSInteger *)((char *)self + gs_off_num_bool)) {
        return "c";
    }
    return [self doubleValue] == (double)[self intValue] ? "q" : "d";
}

+ (NSNumber *)numberWithLong:(long)value {
    return [self numberWithInt:(int)value];
}

+ (NSNumber *)numberWithInteger:(NSInteger)value {
    return [self numberWithInt:(int)value];
}

+ (NSNumber *)numberWithUnsignedLong:(unsigned long)value {
    return [self numberWithDouble:(double)value];
}

+ (NSNumber *)numberWithLongLong:(long long)value {
    return [self numberWithDouble:(double)value];
}

+ (NSNumber *)numberWithFloat:(float)value {
    return [self numberWithDouble:(double)value];
}

- (long)longValue {
    return (long)[self intValue];
}

- (NSInteger)integerValue {
    return [self intValue];
}

- (unsigned long)unsignedLongValue {
    return (unsigned long)[self doubleValue];
}

- (long long)longLongValue {
    return (long long)[self doubleValue];
}

- (float)floatValue {
    return (float)[self doubleValue];
}

+ (NSNumber *)numberWithUnsignedInteger:(NSUInteger)value {
    return [self numberWithDouble:(double)value];
}

- (NSUInteger)unsignedIntegerValue {
    return (NSUInteger)[self doubleValue];
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[NSNumber class]]) {
        return NO;
    }
    return [self isEqualToNumber:(NSNumber *)other];
}

- (NSString *)description {
    return [self stringValue];
}

@end

@implementation GuestFoundationInfo

+ (NSInteger)version {
    return guest_foundation_version();
}

+ (BOOL)initializerRan {
    return gs_initialized != 0;
}

+ (NSUInteger)arenaUsed {
    return gs_arena_next;
}

@end

NSInteger guest_foundation_version(void) {
    // 1.2 encoded as major * 100 + minor, computed so the
    // fixture can tell a real call from a stubbed zero.
    NSInteger major = 1;
    NSInteger minor = 2;
    return major * 100 + minor;
}

NSUInteger guest_string_checksum(const char *bytes) {
    NSUInteger hash = 5381;
    NSUInteger len = gs_strlen(bytes);
    for (NSUInteger i = 0; i < len; i++) {
        hash = hash * 33 + (unsigned char)bytes[i];
    }
    return hash;
}

// --- Collections ---------------------------------------------
//
// Linear storage in the arena: an object pointer array plus
// count and capacity. Dictionaries keep parallel key/value
// arrays and compare keys with isEqual:, which is plenty for
// the slice-1 UIKit surface (subviews, targets, attributes).

extern int gs_off_arr_items __asm__("_OBJC_IVAR_$_NSArray._items");
extern int gs_off_arr_count __asm__("_OBJC_IVAR_$_NSArray._count");
extern int gs_off_arr_cap __asm__("_OBJC_IVAR_$_NSArray._cap");
extern int gs_off_arr_mutation __asm__("_OBJC_IVAR_$_NSArray._mutation");
extern int gs_off_dict_keys __asm__("_OBJC_IVAR_$_NSDictionary._keys");
extern int gs_off_dict_values __asm__("_OBJC_IVAR_$_NSDictionary._values");
extern int gs_off_dict_count __asm__("_OBJC_IVAR_$_NSDictionary._count");
extern int gs_off_dict_cap __asm__("_OBJC_IVAR_$_NSDictionary._cap");

static id *gs_arr_items(id self) {
    return *(id **)((char *)self + gs_off_arr_items);
}

static NSUInteger gs_arr_count(id self) {
    return *(NSUInteger *)((char *)self + gs_off_arr_count);
}

static void gs_arr_store(id self, id *items, NSUInteger count, NSUInteger cap) {
    *(id **)((char *)self + gs_off_arr_items) = items;
    *(NSUInteger *)((char *)self + gs_off_arr_count) = count;
    *(NSUInteger *)((char *)self + gs_off_arr_cap) = cap;
    *(unsigned long *)((char *)self + gs_off_arr_mutation) += 1;
}

static void gs_arr_reserve(id self, NSUInteger needed) {
    NSUInteger cap = *(NSUInteger *)((char *)self + gs_off_arr_cap);
    if (cap >= needed) {
        return;
    }
    NSUInteger new_cap = cap > 0 ? cap : 4;
    while (new_cap < needed) {
        new_cap *= 2;
    }
    id *grown = gs_alloc(new_cap * sizeof(id));
    if (!grown) {
        return;
    }
    id *old = gs_arr_items(self);
    NSUInteger count = gs_arr_count(self);
    for (NSUInteger i = 0; i < count; i++) {
        grown[i] = old[i];
    }
    *(id **)((char *)self + gs_off_arr_items) = grown;
    *(NSUInteger *)((char *)self + gs_off_arr_cap) = new_cap;
}


// Descriptor sort runs in guest code so element identity
// and in-place mutation stay on the guest objects; each
// descriptor's compareObject:toObject: still routes to
// the host implementation.
@interface NSSortDescriptor
- (NSInteger)compareObject:(id)object1 toObject:(id)object2;
@end
@interface NSPredicate
- (BOOL)evaluateWithObject:(id)object;
@end
static NSInteger gs_compare_descriptors(NSArray *descriptors, id a, id b) {
    for (NSUInteger i = 0; i < [descriptors count]; i++) {
        NSSortDescriptor *descriptor =
            (NSSortDescriptor *)[descriptors objectAtIndex:i];
        NSInteger order = [descriptor compareObject:a toObject:b];
        if (order != 0) {
            return order;
        }
    }
    return 0;
}
static void gs_sort_items(id *items, NSUInteger count, NSArray *descriptors) {
    for (NSUInteger i = 1; i < count; i++) {
        id item = items[i];
        NSUInteger at = i;
        while (at > 0 &&
               gs_compare_descriptors(descriptors, items[at - 1], item) > 0) {
            items[at] = items[at - 1];
            at--;
        }
        items[at] = item;
    }
}

@implementation NSArray {
    id *_items;
    NSUInteger _count;
    NSUInteger _cap;
    unsigned long _mutation;
}

+ (NSArray *)array {
    return [[self alloc] initWithObjects:(id *)0 count:0];
}

+ (NSArray *)arrayWithObject:(id)object {
    return [self arrayWithObjects:&object count:object ? 1 : 0];
}

+ (NSArray *)arrayWithObjects:(const id *)objects count:(NSUInteger)count {
    return [[self alloc] initWithObjects:objects count:count];
}

+ (NSArray *)arrayWithObjects:(id)firstObject, ... {
    id objects[64];
    NSUInteger count = 0;
    if (firstObject) {
        objects[count++] = firstObject;
        va_list ap;
        va_start(ap, firstObject);
        id next;
        while (count < 64 && (next = va_arg(ap, id)) != (id)0) {
            objects[count++] = next;
        }
        va_end(ap);
    }
    return [self arrayWithObjects:objects count:count];
}

+ (NSArray *)arrayWithArray:(NSArray *)array {
    return [[self alloc] initWithArray:array];
}

- (id)initWithObjects:(const id *)objects count:(NSUInteger)count {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    gs_arr_reserve(self, count);
    id *items = gs_arr_items(self);
    for (NSUInteger i = 0; i < count; i++) {
        items[i] = objects[i];
    }
    gs_arr_store(self, items, count, *(NSUInteger *)((char *)self + gs_off_arr_cap));
    return self;
}

- (id)initWithArray:(NSArray *)array {
    NSUInteger count = array ? [array count] : 0;
    id objects[256];
    if (count > 256) {
        count = 256;
    }
    for (NSUInteger i = 0; i < count; i++) {
        objects[i] = [array objectAtIndex:i];
    }
    return [self initWithObjects:objects count:count];
}

- (NSUInteger)count {
    return gs_arr_count(self);
}

- (id)objectAtIndex:(NSUInteger)index {
    if (index >= gs_arr_count(self)) {
        return (id)0;
    }
    return gs_arr_items(self)[index];
}

- (id)objectAtIndexedSubscript:(NSUInteger)index {
    return [self objectAtIndex:index];
}

- (id)firstObject {
    return [self count] > 0 ? [self objectAtIndex:0] : (id)0;
}

- (id)lastObject {
    NSUInteger count = [self count];
    return count > 0 ? [self objectAtIndex:count - 1] : (id)0;
}

- (NSUInteger)indexOfObject:(id)object {
    NSUInteger count = gs_arr_count(self);
    id *items = gs_arr_items(self);
    for (NSUInteger i = 0; i < count; i++) {
        if (items[i] == object || [items[i] isEqual:object]) {
            return i;
        }
    }
    return NSNotFound;
}

- (BOOL)containsObject:(id)object {
    return [self indexOfObject:object] != NSNotFound;
}

- (BOOL)isEqualToArray:(NSArray *)array {
    if (!array || [self count] != [array count]) {
        return NO;
    }
    for (NSUInteger i = 0; i < [self count]; i++) {
        id mine = [self objectAtIndex:i];
        id theirs = [array objectAtIndex:i];
        if (mine != theirs && ![mine isEqual:theirs]) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[NSArray class]]) {
        return NO;
    }
    return [self isEqualToArray:(NSArray *)other];
}

- (NSArray *)subarrayWithRange:(NSRange)range {
    NSUInteger count = [self count];
    if (range.location > count || range.length > count - range.location) {
        return [NSArray array];
    }
    id objects[256];
    NSUInteger take = range.length > 256 ? 256 : range.length;
    for (NSUInteger i = 0; i < take; i++) {
        objects[i] = [self objectAtIndex:range.location + i];
    }
    return [NSArray arrayWithObjects:objects count:take];
}

- (NSArray *)objectsAtIndexes:(NSIndexSet *)indexes {
    NSMutableArray *result = [NSMutableArray array];
    NSUInteger index = [indexes firstIndex];
    while (index != NSNotFound) {
        if (index < [self count]) {
            [result addObject:[self objectAtIndex:index]];
        }
        index = [indexes indexGreaterThanIndex:index];
    }
    return result;
}

- (NSIndexSet *)indexesOfObjectsWithOptions:(NSUInteger)options
                                passingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate {
    NSMutableIndexSet *kept = [NSMutableIndexSet indexSet];
    BOOL reverse = (options & 2) != 0;
    NSUInteger total = [self count];
    for (NSUInteger n = 0; n < total; n++) {
        NSUInteger index = reverse ? total - 1 - n : n;
        BOOL stop = NO;
        if (predicate([self objectAtIndex:index], index, &stop)) {
            [kept addIndex:index];
        }
        if (stop) {
            break;
        }
    }
    return kept;
}

- (NSIndexSet *)indexesOfObjectsPassingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate {
    return [self indexesOfObjectsWithOptions:0 passingTest:predicate];
}

- (NSUInteger)indexOfObjectPassingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate {
    for (NSUInteger i = 0; i < [self count]; i++) {
        BOOL stop = NO;
        if (predicate([self objectAtIndex:i], i, &stop)) {
            return i;
        }
        if (stop) {
            break;
        }
    }
    return NSNotFound;
}

- (void)enumerateObjectsAtIndexes:(NSIndexSet *)indexes
                          options:(NSUInteger)options
                       usingBlock:
    (void (^)(id object, NSUInteger index, BOOL *stop))block {
    BOOL reverse = (options & 2) != 0;
    NSUInteger index = reverse
        ? [indexes lastIndex] : [indexes firstIndex];
    while (index != NSNotFound) {
        if (index < [self count]) {
            BOOL stop = NO;
            block([self objectAtIndex:index], index, &stop);
            if (stop) {
                break;
            }
        }
        index = reverse
            ? [indexes indexLessThanIndex:index]
            : [indexes indexGreaterThanIndex:index];
    }
}

- (NSString *)componentsJoinedByString:(NSString *)separator {
    NSMutableString *result = [NSMutableString stringWithString:@""];
    for (NSUInteger i = 0; i < [self count]; i++) {
        if (i > 0 && separator) {
            [result appendString:separator];
        }
        id item = [self objectAtIndex:i];
        [result appendString:[NSString stringWithUTF8String:gs_object_utf8(item)]];
    }
    return [NSString stringWithString:result];
}

- (NSArray *)arrayByAddingObject:(id)object {
    NSMutableArray *result = [NSMutableArray arrayWithArray:self];
    if (object) {
        [result addObject:object];
    }
    return [NSArray arrayWithArray:result];
}

- (NSUInteger)countByEnumeratingWithState:(void *)state
                                  objects:(id *)buffer
                                    count:(NSUInteger)len {
    unsigned long *fields = (unsigned long *)state;
    if (fields[0] != 0) {
        return 0;
    }
    fields[0] = 1;
    fields[1] = (unsigned long)gs_arr_items(self);
    fields[2] = (unsigned long)((char *)self + gs_off_arr_mutation);
    return gs_arr_count(self);
}

- (NSArray *)sortedArrayUsingDescriptors:(NSArray *)descriptors {
    NSMutableArray *result = [NSMutableArray arrayWithArray:self];
    [result sortUsingDescriptors:descriptors];
    return [NSArray arrayWithArray:result];
}

- (id)copy {
    return [NSArray arrayWithArray:self];
}

- (id)copyWithZone:(void *)zone {
    return [NSArray arrayWithArray:self];
}

- (id)mutableCopy {
    return [NSMutableArray arrayWithArray:self];
}

- (id)mutableCopyWithZone:(void *)zone {
    return [NSMutableArray arrayWithArray:self];
}

- (NSString *)description {
    NSMutableString *result = [NSMutableString stringWithString:@"("];
    for (NSUInteger i = 0; i < [self count]; i++) {
        if (i > 0) {
            [result appendString:@", "];
        }
        [result appendString:[NSString stringWithUTF8String:
            gs_object_utf8([self objectAtIndex:i])]];
    }
    [result appendString:@")"];
    return [NSString stringWithString:result];
}

@end

@implementation NSMutableArray

+ (NSMutableArray *)array {
    return [[self alloc] initWithCapacity:0];
}

+ (NSMutableArray *)arrayWithArray:(NSArray *)array {
    NSMutableArray *result = [[self alloc] initWithCapacity:[array count]];
    [result addObjectsFromArray:array];
    return result;
}

+ (NSMutableArray *)arrayWithCapacity:(NSUInteger)capacity {
    return [[self alloc] initWithCapacity:capacity];
}

- (id)initWithCapacity:(NSUInteger)capacity {
    self = [super initWithObjects:(id *)0 count:0];
    if (self) {
        gs_arr_reserve(self, capacity);
    }
    return self;
}

- (void)sortUsingDescriptors:(NSArray *)descriptors {
    gs_sort_items(gs_arr_items(self), gs_arr_count(self), descriptors);
}

// In-place filter runs in guest code so the mutation lands
// on the guest array; evaluateWithObject: still routes to
// the host predicate.
- (void)filterUsingPredicate:(NSPredicate *)predicate {
    NSUInteger count = gs_arr_count(self);
    for (NSUInteger i = count; i > 0; i--) {
        if (![predicate evaluateWithObject:[self objectAtIndex:i - 1]]) {
            [self removeObjectAtIndex:i - 1];
        }
    }
}

- (void)addObject:(id)object {
    if (!object) {
        return;
    }
    NSUInteger count = gs_arr_count(self);
    gs_arr_reserve(self, count + 1);
    gs_arr_items(self)[count] = object;
    gs_arr_store(self, gs_arr_items(self), count + 1,
                 *(NSUInteger *)((char *)self + gs_off_arr_cap));
}

- (void)insertObject:(id)object atIndex:(NSUInteger)index {
    if (!object) {
        return;
    }
    NSUInteger count = gs_arr_count(self);
    if (index > count) {
        index = count;
    }
    gs_arr_reserve(self, count + 1);
    id *items = gs_arr_items(self);
    for (NSUInteger i = count; i > index; i--) {
        items[i] = items[i - 1];
    }
    items[index] = object;
    gs_arr_store(self, items, count + 1,
                 *(NSUInteger *)((char *)self + gs_off_arr_cap));
}

- (void)removeObjectAtIndex:(NSUInteger)index {
    NSUInteger count = gs_arr_count(self);
    if (index >= count) {
        return;
    }
    id *items = gs_arr_items(self);
    for (NSUInteger i = index; i + 1 < count; i++) {
        items[i] = items[i + 1];
    }
    gs_arr_store(self, items, count - 1,
                 *(NSUInteger *)((char *)self + gs_off_arr_cap));
}

- (void)removeLastObject {
    NSUInteger count = gs_arr_count(self);
    if (count > 0) {
        [self removeObjectAtIndex:count - 1];
    }
}

- (void)removeAllObjects {
    gs_arr_store(self, gs_arr_items(self), 0,
                 *(NSUInteger *)((char *)self + gs_off_arr_cap));
}

- (void)removeObject:(id)object {
    NSUInteger index = [self indexOfObject:object];
    if (index != NSNotFound) {
        [self removeObjectAtIndex:index];
    }
}

- (void)replaceObjectAtIndex:(NSUInteger)index withObject:(id)object {
    if (!object || index >= gs_arr_count(self)) {
        return;
    }
    gs_arr_items(self)[index] = object;
    *(unsigned long *)((char *)self + gs_off_arr_mutation) += 1;
}

- (void)setObject:(id)object atIndexedSubscript:(NSUInteger)index {
    if (index < gs_arr_count(self)) {
        [self replaceObjectAtIndex:index withObject:object];
    } else {
        [self addObject:object];
    }
}

- (void)addObjectsFromArray:(NSArray *)array {
    for (NSUInteger i = 0; i < [array count]; i++) {
        [self addObject:[array objectAtIndex:i]];
    }
}

- (void)insertObjects:(NSArray *)objects atIndexes:(NSIndexSet *)indexes {
    NSUInteger index = [indexes firstIndex];
    NSUInteger at = 0;
    while (index != NSNotFound && at < [objects count]) {
        [self insertObject:[objects objectAtIndex:at] atIndex:index];
        at++;
        index = [indexes indexGreaterThanIndex:index];
    }
}

- (void)removeObjectsAtIndexes:(NSIndexSet *)indexes {
    NSUInteger index = [indexes lastIndex];
    while (index != NSNotFound) {
        if (index < [self count]) {
            [self removeObjectAtIndex:index];
        }
        index = [indexes indexLessThanIndex:index];
    }
}

- (void)replaceObjectsAtIndexes:(NSIndexSet *)indexes
                    withObjects:(NSArray *)objects {
    NSUInteger index = [indexes firstIndex];
    NSUInteger at = 0;
    while (index != NSNotFound && at < [objects count]) {
        [self replaceObjectAtIndex:index
                        withObject:[objects objectAtIndex:at]];
        at++;
        index = [indexes indexGreaterThanIndex:index];
    }
}

- (id)copy {
    return [NSArray arrayWithArray:self];
}

- (id)copyWithZone:(void *)zone {
    return [NSArray arrayWithArray:self];
}

@end

static id *gs_dict_keys(id self) {
    return *(id **)((char *)self + gs_off_dict_keys);
}

static id *gs_dict_values(id self) {
    return *(id **)((char *)self + gs_off_dict_values);
}

static NSUInteger gs_dict_count(id self) {
    return *(NSUInteger *)((char *)self + gs_off_dict_count);
}

static void gs_dict_reserve(id self, NSUInteger needed) {
    NSUInteger cap = *(NSUInteger *)((char *)self + gs_off_dict_cap);
    if (cap >= needed) {
        return;
    }
    NSUInteger new_cap = cap > 0 ? cap : 4;
    while (new_cap < needed) {
        new_cap *= 2;
    }
    id *keys = gs_alloc(new_cap * sizeof(id));
    id *values = gs_alloc(new_cap * sizeof(id));
    if (!keys || !values) {
        return;
    }
    NSUInteger count = gs_dict_count(self);
    for (NSUInteger i = 0; i < count; i++) {
        keys[i] = gs_dict_keys(self)[i];
        values[i] = gs_dict_values(self)[i];
    }
    *(id **)((char *)self + gs_off_dict_keys) = keys;
    *(id **)((char *)self + gs_off_dict_values) = values;
    *(NSUInteger *)((char *)self + gs_off_dict_cap) = new_cap;
}

static NSUInteger gs_dict_index(id self, id key) {
    NSUInteger count = gs_dict_count(self);
    id *keys = gs_dict_keys(self);
    for (NSUInteger i = 0; i < count; i++) {
        if (keys[i] == key || [keys[i] isEqual:key]) {
            return i;
        }
    }
    return NSNotFound;
}

static void gs_dict_set(id self, id object, id key) {
    if (!key) {
        return;
    }
    NSUInteger index = gs_dict_index(self, key);
    if (!object) {
        if (index != NSNotFound) {
            NSUInteger count = gs_dict_count(self);
            id *keys = gs_dict_keys(self);
            id *values = gs_dict_values(self);
            for (NSUInteger i = index; i + 1 < count; i++) {
                keys[i] = keys[i + 1];
                values[i] = values[i + 1];
            }
            *(NSUInteger *)((char *)self + gs_off_dict_count) = count - 1;
        }
        return;
    }
    if (index != NSNotFound) {
        gs_dict_values(self)[index] = object;
        return;
    }
    NSUInteger count = gs_dict_count(self);
    gs_dict_reserve(self, count + 1);
    gs_dict_keys(self)[count] = key;
    gs_dict_values(self)[count] = object;
    *(NSUInteger *)((char *)self + gs_off_dict_count) = count + 1;
}

@implementation NSDictionary {
    id *_keys;
    id *_values;
    NSUInteger _count;
    NSUInteger _cap;
}

+ (NSDictionary *)dictionary {
    return [[self alloc] initWithObjects:(id *)0 forKeys:(id *)0 count:0];
}

+ (NSDictionary *)dictionaryWithObject:(id)object forKey:(id)key {
    return [self dictionaryWithObjects:&object forKeys:&key count:1];
}

+ (NSDictionary *)dictionaryWithObjects:(const id *)objects
                                forKeys:(const id *)keys
                                  count:(NSUInteger)count {
    return [[self alloc] initWithObjects:objects forKeys:keys count:count];
}

+ (NSDictionary *)dictionaryWithObjectsAndKeys:(id)firstObject, ... {
    id objects[32];
    id keys[32];
    NSUInteger count = 0;
    if (firstObject) {
        va_list ap;
        va_start(ap, firstObject);
        id object = firstObject;
        while (object && count < 32) {
            id key = va_arg(ap, id);
            if (!key) {
                break;
            }
            objects[count] = object;
            keys[count] = key;
            count++;
            object = va_arg(ap, id);
        }
        va_end(ap);
    }
    return [self dictionaryWithObjects:objects forKeys:keys count:count];
}

- (id)initWithObjects:(const id *)objects
              forKeys:(const id *)keys
                count:(NSUInteger)count {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    for (NSUInteger i = 0; i < count; i++) {
        gs_dict_set(self, objects[i], keys[i]);
    }
    return self;
}

- (NSUInteger)count {
    return gs_dict_count(self);
}

- (id)objectForKey:(id)key {
    NSUInteger index = gs_dict_index(self, key);
    return index == NSNotFound ? (id)0 : gs_dict_values(self)[index];
}

- (id)objectForKeyedSubscript:(id)key {
    return [self objectForKey:key];
}

- (NSArray *)allKeys {
    return [NSArray arrayWithObjects:gs_dict_keys(self) count:gs_dict_count(self)];
}

- (NSArray *)allValues {
    return [NSArray arrayWithObjects:gs_dict_values(self) count:gs_dict_count(self)];
}

- (BOOL)isEqualToDictionary:(NSDictionary *)dictionary {
    if (!dictionary || [self count] != [dictionary count]) {
        return NO;
    }
    NSArray *keys = [self allKeys];
    for (NSUInteger i = 0; i < [keys count]; i++) {
        id key = [keys objectAtIndex:i];
        id mine = [self objectForKey:key];
        id theirs = [dictionary objectForKey:key];
        if (mine != theirs && ![mine isEqual:theirs]) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[NSDictionary class]]) {
        return NO;
    }
    return [self isEqualToDictionary:(NSDictionary *)other];
}

- (id)copy {
    return [NSDictionary dictionaryWithObjects:gs_dict_values(self)
                                       forKeys:gs_dict_keys(self)
                                         count:gs_dict_count(self)];
}

- (id)copyWithZone:(void *)zone {
    return [self copy];
}

- (id)mutableCopy {
    NSMutableDictionary *result = [NSMutableDictionary dictionary];
    for (NSUInteger i = 0; i < gs_dict_count(self); i++) {
        [result setObject:gs_dict_values(self)[i] forKey:gs_dict_keys(self)[i]];
    }
    return result;
}

- (NSString *)description {
    NSMutableString *result = [NSMutableString stringWithString:@"{"];
    for (NSUInteger i = 0; i < gs_dict_count(self); i++) {
        if (i > 0) {
            [result appendString:@"; "];
        }
        [result appendString:[NSString stringWithUTF8String:
            gs_object_utf8(gs_dict_keys(self)[i])]];
        [result appendString:@" = "];
        [result appendString:[NSString stringWithUTF8String:
            gs_object_utf8(gs_dict_values(self)[i])]];
    }
    [result appendString:@"}"];
    return [NSString stringWithString:result];
}

@end

@implementation NSMutableDictionary

+ (NSMutableDictionary *)dictionary {
    return [self dictionaryWithCapacity:0];
}

+ (NSMutableDictionary *)dictionaryWithCapacity:(NSUInteger)capacity {
    NSMutableDictionary *result = [[self alloc]
        initWithObjects:(id *)0 forKeys:(id *)0 count:0];
    if (result) {
        gs_dict_reserve(result, capacity);
    }
    return result;
}

- (void)setObject:(id)object forKey:(id)key {
    gs_dict_set(self, object, key);
}

- (void)removeObjectForKey:(id)key {
    gs_dict_set(self, (id)0, key);
}

- (void)removeAllObjects {
    *(NSUInteger *)((char *)self + gs_off_dict_count) = 0;
}

- (void)setObject:(id)object forKeyedSubscript:(id)key {
    gs_dict_set(self, object, key);
}

- (void)addEntriesFromDictionary:(NSDictionary *)dictionary {
    NSArray *keys = [dictionary allKeys];
    for (NSUInteger i = 0; i < [keys count]; i++) {
        id key = [keys objectAtIndex:i];
        [self setObject:[dictionary objectForKey:key] forKey:key];
    }
}

- (id)copy {
    return [NSDictionary dictionaryWithObjects:gs_dict_values(self)
                                       forKeys:gs_dict_keys(self)
                                         count:gs_dict_count(self)];
}

- (id)copyWithZone:(void *)zone {
    return [self copy];
}

@end

// --- NSUUID ---------------------------------------------------

extern int gs_off_uuid_hi __asm__("_OBJC_IVAR_$_NSUUID._hi");
extern int gs_off_uuid_lo __asm__("_OBJC_IVAR_$_NSUUID._lo");

static unsigned long gs_uuid_counter = 0;

static int gs_hex_value(unichar u) {
    if (u >= '0' && u <= '9') {
        return u - '0';
    }
    if (u >= 'a' && u <= 'f') {
        return u - 'a' + 10;
    }
    if (u >= 'A' && u <= 'F') {
        return u - 'A' + 10;
    }
    return -1;
}

@implementation NSUUID {
    unsigned long _hi;
    unsigned long _lo;
}

+ (NSUUID *)UUID {
    NSUUID *result = [[self alloc] init];
    if (!result) {
        return (NSUUID *)0;
    }
    gs_uuid_counter++;
    unsigned long mix = gs_uuid_counter * 0x9e3779b97f4a7c15UL;
    mix ^= mix >> 29;
    mix *= 0xbf58476d1ce4e5b9UL;
    mix ^= mix >> 32;
    unsigned long hi = mix;
    unsigned long lo = mix * 0x94d049bb133111ebUL;
    lo ^= lo >> 29;
    // Version 4 and variant 10xx, as +UUID generates.
    hi = (hi & ~0xf000UL) | 0x4000UL;
    lo = (lo & 0x3fffffffffffffffUL) | 0x8000000000000000UL;
    *(unsigned long *)((char *)result + gs_off_uuid_hi) = hi;
    *(unsigned long *)((char *)result + gs_off_uuid_lo) = lo;
    return result;
}

- (id)initWithUUIDString:(NSString *)string {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    // Canonical 8-4-4-4-12 shape only: hyphen-less,
    // misplaced-hyphen and braced strings are nil.
    NSUInteger len = string ? gs_length(string) : 0;
    if (len != 36) {
        return (id)0;
    }
    unsigned long hi = 0;
    unsigned long lo = 0;
    NSUInteger nibble = 0;
    for (NSUInteger i = 0; i < len; i++) {
        unichar unit = gs_unit(string, i);
        if (i == 8 || i == 13 || i == 18 || i == 23) {
            if (unit != '-') {
                return (id)0;
            }
            continue;
        }
        int value = gs_hex_value(unit);
        if (value < 0) {
            return (id)0;
        }
        if (nibble < 16) {
            hi = (hi << 4) | (unsigned long)value;
        } else {
            lo = (lo << 4) | (unsigned long)value;
        }
        nibble++;
    }
    *(unsigned long *)((char *)self + gs_off_uuid_hi) = hi;
    *(unsigned long *)((char *)self + gs_off_uuid_lo) = lo;
    return self;
}

- (id)initWithUUIDBytes:(const unsigned char *)bytes {
    self = [super init];
    if (!self || !bytes) {
        return (id)0;
    }
    unsigned long hi = 0;
    unsigned long lo = 0;
    for (NSUInteger i = 0; i < 8; i++) {
        hi = (hi << 8) | bytes[i];
        lo = (lo << 8) | bytes[i + 8];
    }
    *(unsigned long *)((char *)self + gs_off_uuid_hi) = hi;
    *(unsigned long *)((char *)self + gs_off_uuid_lo) = lo;
    return self;
}

- (void)getUUIDBytes:(unsigned char *)buffer {
    if (!buffer) {
        return;
    }
    unsigned long hi = *(unsigned long *)((char *)self + gs_off_uuid_hi);
    unsigned long lo = *(unsigned long *)((char *)self + gs_off_uuid_lo);
    for (NSUInteger i = 0; i < 8; i++) {
        buffer[i] = (unsigned char)(hi >> (56 - i * 8));
        buffer[i + 8] = (unsigned char)(lo >> (56 - i * 8));
    }
}

- (NSString *)UUIDString {
    unsigned long hi = *(unsigned long *)((char *)self + gs_off_uuid_hi);
    unsigned long lo = *(unsigned long *)((char *)self + gs_off_uuid_lo);
    return [NSString stringWithFormat:@"%08lX-%04lX-%04lX-%04lX-%012lX",
        (hi >> 32) & 0xffffffffUL, (hi >> 16) & 0xffffUL, hi & 0xffffUL,
        (lo >> 48) & 0xffffUL, lo & 0xffffffffffffUL];
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (!other || ![other isKindOfClass:[NSUUID class]]) {
        return NO;
    }
    return *(unsigned long *)((char *)self + gs_off_uuid_hi) ==
               *(unsigned long *)((char *)other + gs_off_uuid_hi) &&
           *(unsigned long *)((char *)self + gs_off_uuid_lo) ==
               *(unsigned long *)((char *)other + gs_off_uuid_lo);
}

- (NSUInteger)hash {
    // FNV-1a over the canonical string, matching the host
    // Foundation hash so equal UUIDs hash equal across the
    // guest and host representations.
    NSString *text = [self UUIDString];
    unsigned long hash = 0xcbf29ce484222325UL;
    NSUInteger len = gs_length(text);
    for (NSUInteger i = 0; i < len; i++) {
        hash ^= (unsigned long)gs_unit(text, i);
        hash *= 0x100000001b3UL;
    }
    return hash;
}

- (NSString *)description {
    return [self UUIDString];
}

@end

@implementation NSNull

+ (NSNull *)null {
    static NSNull *shared = (NSNull *)0;
    if (!shared) {
        shared = [[NSNull alloc] init];
    }
    return shared;
}

- (id)copy {
    return self;
}

- (id)copyWithZone:(void *)zone {
    return self;
}

- (NSString *)description {
    return @"<null>";
}

@end

extern int gs_off_ip_indexes __asm__("_OBJC_IVAR_$_NSIndexPath._indexes");
extern int gs_off_ip_length __asm__("_OBJC_IVAR_$_NSIndexPath._length");

@implementation NSIndexPath {
    NSUInteger *_indexes;
    NSUInteger _length;
}

- (id)initWithIndexes:(const NSUInteger *)indexes length:(NSUInteger)length {
    self = [super init];
    if (!self) {
        return self;
    }
    NSUInteger *copy = (NSUInteger *)0;
    if (length > 0) {
        copy = (NSUInteger *)gs_alloc(length * sizeof(NSUInteger));
        if (!copy) {
            return (id)0;
        }
        for (NSUInteger i = 0; i < length; i++) {
            copy[i] = indexes[i];
        }
    }
    *(NSUInteger **)((char *)self + gs_off_ip_indexes) = copy;
    *(NSUInteger *)((char *)self + gs_off_ip_length) = length;
    return self;
}

- (id)initWithIndex:(NSUInteger)index {
    return [self initWithIndexes:&index length:1];
}

+ (NSIndexPath *)indexPathWithIndexes:(const NSUInteger *)indexes
                               length:(NSUInteger)length {
    return [[self alloc] initWithIndexes:indexes length:length];
}

+ (NSIndexPath *)indexPathWithIndex:(NSUInteger)index {
    return [self indexPathWithIndexes:&index length:1];
}

+ (NSIndexPath *)indexPathForRow:(NSInteger)row inSection:(NSInteger)section {
    NSUInteger indexes[2] = {(NSUInteger)section, (NSUInteger)row};
    return [self indexPathWithIndexes:indexes length:2];
}

+ (NSIndexPath *)indexPathForItem:(NSInteger)item inSection:(NSInteger)section {
    NSUInteger indexes[2] = {(NSUInteger)section, (NSUInteger)item};
    return [self indexPathWithIndexes:indexes length:2];
}

- (NSUInteger)length {
    return *(NSUInteger *)((char *)self + gs_off_ip_length);
}

- (NSUInteger)indexAtPosition:(NSUInteger)position {
    if (position >= [self length]) {
        return (NSUInteger)-1;
    }
    NSUInteger *indexes = *(NSUInteger **)((char *)self + gs_off_ip_indexes);
    return indexes[position];
}

- (void)getIndexes:(NSUInteger *)indexes {
    [self getIndexes:indexes
               range:NSMakeRange(0, [self length])];
}

- (void)getIndexes:(NSUInteger *)indexes range:(NSRange)range {
    NSUInteger length = [self length];
    NSUInteger start = range.location < length ? range.location : length;
    NSUInteger count = range.length < length - start
        ? range.length : length - start;
    NSUInteger *mine =
        *(NSUInteger **)((char *)self + gs_off_ip_indexes);
    for (NSUInteger i = 0; i < count; i++) {
        indexes[i] = mine[start + i];
    }
}

- (NSInteger)section {
    return [self length] > 0 ? (NSInteger)[self indexAtPosition:0] : 0;
}

- (NSInteger)row {
    return [self length] > 1 ? (NSInteger)[self indexAtPosition:1] : 0;
}

- (NSInteger)item {
    return [self row];
}

- (NSIndexPath *)indexPathByAddingIndex:(NSUInteger)index {
    NSUInteger length = [self length];
    NSUInteger *indexes = *(NSUInteger **)((char *)self + gs_off_ip_indexes);
    NSUInteger *grown = (NSUInteger *)gs_alloc((length + 1) * sizeof(NSUInteger));
    if (!grown) {
        return (NSIndexPath *)0;
    }
    for (NSUInteger i = 0; i < length; i++) {
        grown[i] = indexes[i];
    }
    grown[length] = index;
    return [NSIndexPath indexPathWithIndexes:grown length:length + 1];
}

- (NSIndexPath *)indexPathByRemovingLastIndex {
    NSUInteger length = [self length];
    if (length == 0) {
        return self;
    }
    NSUInteger *indexes = *(NSUInteger **)((char *)self + gs_off_ip_indexes);
    return [NSIndexPath indexPathWithIndexes:indexes length:length - 1];
}

- (NSInteger)compare:(NSIndexPath *)other {
    NSUInteger mine = [self length];
    NSUInteger theirs = other ? [other length] : 0;
    NSUInteger shared = mine < theirs ? mine : theirs;
    for (NSUInteger i = 0; i < shared; i++) {
        NSUInteger a = [self indexAtPosition:i];
        NSUInteger b = [other indexAtPosition:i];
        if (a < b) {
            return -1;
        }
        if (a > b) {
            return 1;
        }
    }
    if (mine < theirs) {
        return -1;
    }
    if (mine > theirs) {
        return 1;
    }
    return 0;
}

- (BOOL)isEqual:(id)object {
    if (object == self) {
        return YES;
    }
    if (!object || ![object isKindOfClass:[NSIndexPath class]]) {
        return NO;
    }
    return [self compare:(NSIndexPath *)object] == 0;
}

- (NSUInteger)hash {
    NSUInteger result = [self length] * 31;
    NSUInteger *indexes = *(NSUInteger **)((char *)self + gs_off_ip_indexes);
    for (NSUInteger i = 0; i < [self length]; i++) {
        result = result * 31 + indexes[i];
    }
    return result;
}

- (id)copy {
    // Immutable value class: copy is self, as on iOS.
    return self;
}

- (id)copyWithZone:(void *)zone {
    return [self copy];
}

- (NSString *)description {
    NSMutableString *path = (NSMutableString *)[NSMutableString string];
    for (NSUInteger i = 0; i < [self length]; i++) {
        if (i > 0) {
            [path appendString:@" - "];
        }
        [path appendFormat:@"%lu",
            (unsigned long)[self indexAtPosition:i]];
    }
    return [NSString stringWithFormat:
        @"<NSIndexPath: %p>{length = %lu, path = %@}",
        self, (unsigned long)[self length], path];
}

@end

extern int gs_off_val_bytes __asm__("_OBJC_IVAR_$_NSValue._bytes");
extern int gs_off_val_size __asm__("_OBJC_IVAR_$_NSValue._size");
extern int gs_off_val_type __asm__("_OBJC_IVAR_$_NSValue._type");

@implementation NSValue {
    void *_bytes;
    NSUInteger _size;
    const char *_type;
}

+ (NSValue *)valueWithBytes:(const void *)value objCType:(const char *)type {
    NSValue *result = [[self alloc] init];
    if (!result) {
        return (NSValue *)0;
    }
    NSUInteger size = 0;
    if (type) {
        // Sizes for the geometry encodings the guest uses:
        // {CGRect={CGPoint=dd}{CGSize=dd}}, {CGPoint=dd},
        // {CGSize=dd}, {UIEdgeInsets=dddd}.
        NSUInteger doubles = 0;
        for (NSUInteger i = 0; type[i]; i++) {
            if (type[i] == 'd') {
                doubles++;
            }
        }
        size = doubles * sizeof(double);
        if (size == 0) {
            size = 8;
        }
    }
    void *copy = gs_alloc(size > 0 ? size : 8);
    if (!copy) {
        return (NSValue *)0;
    }
    const unsigned char *source = (const unsigned char *)value;
    unsigned char *dest = (unsigned char *)copy;
    for (NSUInteger i = 0; i < size; i++) {
        dest[i] = source[i];
    }
    *(void **)((char *)result + gs_off_val_bytes) = copy;
    *(NSUInteger *)((char *)result + gs_off_val_size) = size;
    *(const char **)((char *)result + gs_off_val_type) = type;
    return result;
}

- (void)getValue:(void *)value {
    void *bytes = *(void **)((char *)self + gs_off_val_bytes);
    NSUInteger size = *(NSUInteger *)((char *)self + gs_off_val_size);
    unsigned char *dest = (unsigned char *)value;
    const unsigned char *source = (const unsigned char *)bytes;
    for (NSUInteger i = 0; i < size; i++) {
        dest[i] = source[i];
    }
}

- (const char *)objCType {
    return *(const char **)((char *)self + gs_off_val_type);
}

@end

// ---- NSXPC slice ----

static long gx_strlen(const char *text) {
    long length = 0;
    while (text[length]) {
        length++;
    }
    return length;
}

@implementation IOSXPCProxy

- (id)initWithConnection:(long)conn {
    self = [super init];
    if (self) {
        _conn = conn;
        IOSGuestXPCBridge(5, conn, (long)self, 0, 0, 0, 0, 0, 0);
    }
    return self;
}

@end

@implementation NSXPCInterface

+ (NSXPCInterface *)interfaceWithProtocol:(void *)protocol {
    NSXPCInterface *interface = [[NSXPCInterface alloc] init];
    interface->_protocol = protocol;
    return interface;
}

@end

@implementation NSXPCConnection

- (id)initWithServiceName:(NSString *)serviceName {
    self = [super init];
    if (self) {
        _serviceName = serviceName;
        _conn = 0;
    }
    return self;
}

- (void)setRemoteObjectInterface:(NSXPCInterface *)interface {
    _remoteInterface = interface;
}

- (void)setExportedObject:(id)object {
    _exportedObject = object;
}

- (void)setExportedInterface:(NSXPCInterface *)interface {
    _exportedInterface = interface;
}

- (void)resume {
    if (_conn == 0 && _serviceName) {
        const char *name = [_serviceName UTF8String];
        _conn = IOSGuestXPCBridge(2, (long)name, gx_strlen(name), 0, 0, 0, 0, 0, 0);
    }
}

- (void)invalidate {
    _conn = 0;
}

- (id)remoteObjectProxyWithErrorHandler:(void (^)(id error))handler {
    (void)handler;
    [self resume];
    if (!_proxy) {
        _proxy = [[IOSXPCProxy alloc] initWithConnection:_conn];
    }
    return _proxy;
}

- (id)synchronousRemoteObjectProxyWithErrorHandler:(void (^)(id error))handler {
    return [self remoteObjectProxyWithErrorHandler:handler];
}

+ (void)prewarmServiceNamed:(NSString *)serviceName {
    const char *name = [serviceName UTF8String];
    IOSGuestXPCBridge(1, (long)name, gx_strlen(name), 0, 0, 0, 0, 0, 0);
}

+ (long)processIdentifier {
    return IOSGuestXPCBridge(8, 0, 0, 0, 0, 0, 0, 0, 0);
}

@end

@implementation NSXPCListener

- (id)initWithMachServiceName:(NSString *)serviceName {
    self = [super init];
    if (self) {
        _serviceName = serviceName;
    }
    return self;
}

- (void)setExportedObject:(id)object {
    _exportedObject = object;
}

- (void)setExportedInterface:(NSXPCInterface *)interface {
    _exportedInterface = interface;
}

- (void)resume {
    IOSGuestXPCBridge(6, (long)_exportedObject, 0, 0, 0, 0, 0, 0, 0);
    IOSGuestXPCBridge(7, 0, 0, 0, 0, 0, 0, 0, 0);
}

@end

// --- NSData + NSJSONSerialization ---------------------------
// Real guest implementations: apps fetching JSON over guest
// sockets parse it here. Parser covers objects, arrays,
// strings (escapes incl. \u BMP), numbers, true/false/null.
// Serializer covers the same graph. NSNumber carries a
// bool tag so true/false round-trip; reading/writing
// options (mutable containers/leaves, fragments, pretty,
// sorted keys, slash escaping) and NSError out-params
// follow Apple semantics.

@implementation NSData {
    unsigned char *_bytes;
    NSUInteger _length;
}

+ (NSData *)data {
    return [[self alloc] initWithBytes:(const void *)0 length:0];
}

+ (NSData *)dataWithBytes:(const void *)bytes length:(NSUInteger)length {
    return [[self alloc] initWithBytes:bytes length:length];
}

- (id)initWithBytes:(const void *)bytes length:(NSUInteger)length {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    _length = length;
    _bytes = gs_alloc(length ? length : 1);
    const unsigned char *src = (const unsigned char *)bytes;
    for (NSUInteger i = 0; i < length; i++) {
        _bytes[i] = src[i];
    }
    return self;
}

- (const void *)bytes {
    return _bytes;
}

- (NSUInteger)length {
    return _length;
}

@end

@implementation NSError

+ (NSError *)errorWithDomain:(NSString *)domain
                        code:(NSInteger)code
                    userInfo:(NSDictionary *)userInfo {
    return [[self alloc] initWithDomain:domain code:code userInfo:userInfo];
}

- (id)initWithDomain:(NSString *)domain
                code:(NSInteger)code
            userInfo:(NSDictionary *)userInfo {
    self = [super init];
    if (!self) {
        return (id)0;
    }
    _domain = domain ? domain : @"";
    _code = code;
    _userInfo = userInfo;
    return self;
}

- (NSString *)domain {
    return _domain;
}

- (NSInteger)code {
    return _code;
}

- (NSDictionary *)userInfo {
    return _userInfo;
}

- (NSString *)localizedDescription {
    NSString *text = _userInfo
        ? [_userInfo objectForKey:@"NSLocalizedDescription"]
        : (NSString *)0;
    if (text) {
        return text;
    }
    return [NSString stringWithFormat:@"%@ error %ld",
            _domain, (long)_code];
}

- (NSString *)description {
    return [NSString stringWithFormat:@"Error Domain=%@ Code=%ld \"%@\"",
            _domain, (long)_code, [self localizedDescription]];
}

@end

static void gs_json_set_error(id *error, NSString *message) {
    if (!error) {
        return;
    }
    NSDictionary *info = [NSDictionary
        dictionaryWithObject:message
                      forKey:@"NSLocalizedDescription"];
    *error = [NSError errorWithDomain:@"NSCocoaErrorDomain"
                                 code:3840
                             userInfo:info];
}

typedef struct {
    const unsigned char *p;
    const unsigned char *end;
    int failed;
    NSUInteger options;
} GSJSONParser;

static void gs_json_skip_ws(GSJSONParser *j) {
    while (j->p < j->end &&
           (*j->p == ' ' || *j->p == '\t' || *j->p == '\n' || *j->p == '\r')) {
        j->p++;
    }
}

static id gs_json_value(GSJSONParser *j);

static int gs_json_hex4(GSJSONParser *j, unsigned int *out) {
    unsigned int cp = 0;
    for (int i = 0; i < 4; i++) {
        if (j->p >= j->end) {
            return 0;
        }
        unsigned char c = *j->p++;
        cp <<= 4;
        if (c >= '0' && c <= '9') cp |= (unsigned int)(c - '0');
        else if (c >= 'a' && c <= 'f') cp |= (unsigned int)(c - 'a' + 10);
        else if (c >= 'A' && c <= 'F') cp |= (unsigned int)(c - 'A' + 10);
        else return 0;
    }
    *out = cp;
    return 1;
}

static NSString *gs_json_string(GSJSONParser *j) {
    if (j->p >= j->end || *j->p != '"') {
        j->failed = 1;
        return (NSString *)0;
    }
    j->p++;
    // Decode into UTF-8 bytes; \u escapes encode as UTF-8,
    // surrogate pairs combine into one code point.
    NSUInteger cap = 64, len = 0;
    char *buf = gs_alloc(cap);
    while (j->p < j->end && *j->p != '"') {
        unsigned int cp;
        if (*j->p == '\\') {
            j->p++;
            if (j->p >= j->end) {
                j->failed = 1;
                return (NSString *)0;
            }
            unsigned char esc = *j->p++;
            switch (esc) {
            case '"': cp = '"'; break;
            case '\\': cp = '\\'; break;
            case '/': cp = '/'; break;
            case 'b': cp = '\b'; break;
            case 'f': cp = '\f'; break;
            case 'n': cp = '\n'; break;
            case 'r': cp = '\r'; break;
            case 't': cp = '\t'; break;
            case 'u': {
                if (!gs_json_hex4(j, &cp)) {
                    j->failed = 1;
                    return (NSString *)0;
                }
                if (cp >= 0xD800 && cp <= 0xDBFF) {
                    unsigned int low = 0;
                    if (j->end - j->p < 6 || j->p[0] != '\\' ||
                        j->p[1] != 'u') {
                        j->failed = 1;
                        return (NSString *)0;
                    }
                    j->p += 2;
                    if (!gs_json_hex4(j, &low) ||
                        low < 0xDC00 || low > 0xDFFF) {
                        j->failed = 1;
                        return (NSString *)0;
                    }
                    cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00);
                } else if (cp >= 0xDC00 && cp <= 0xDFFF) {
                    j->failed = 1;
                    return (NSString *)0;
                }
                break;
            }
            default:
                j->failed = 1;
                return (NSString *)0;
            }
        } else {
            if (*j->p < 0x20) {
                // Raw control characters are not valid JSON.
                j->failed = 1;
                return (NSString *)0;
            }
            cp = *j->p++;
            // Pass UTF-8 continuation bytes through raw.
            if (len + 4 >= cap) {
                cap *= 2;
                char *grown = gs_alloc(cap);
                for (NSUInteger i = 0; i < len; i++) grown[i] = buf[i];
                buf = grown;
            }
            buf[len++] = (char)cp;
            continue;
        }
        if (len + 4 >= cap) {
            cap *= 2;
            char *grown = gs_alloc(cap);
            for (NSUInteger i = 0; i < len; i++) grown[i] = buf[i];
            buf = grown;
        }
        if (cp < 0x80) {
            buf[len++] = (char)cp;
        } else if (cp < 0x800) {
            buf[len++] = (char)(0xC0 | (cp >> 6));
            buf[len++] = (char)(0x80 | (cp & 0x3F));
        } else if (cp < 0x10000) {
            buf[len++] = (char)(0xE0 | (cp >> 12));
            buf[len++] = (char)(0x80 | ((cp >> 6) & 0x3F));
            buf[len++] = (char)(0x80 | (cp & 0x3F));
        } else {
            buf[len++] = (char)(0xF0 | (cp >> 18));
            buf[len++] = (char)(0x80 | ((cp >> 12) & 0x3F));
            buf[len++] = (char)(0x80 | ((cp >> 6) & 0x3F));
            buf[len++] = (char)(0x80 | (cp & 0x3F));
        }
    }
    if (j->p >= j->end) {
        j->failed = 1;
        return (NSString *)0;
    }
    j->p++; // closing quote
    buf[len] = 0;
    return [NSString stringWithUTF8String:buf];
}

static id gs_json_number(GSJSONParser *j) {
    const unsigned char *start = j->p;
    int is_double = 0;
    if (j->p < j->end && *j->p == '-') j->p++;
    // Leading zeros are not valid JSON numbers.
    if (j->p + 1 < j->end && *j->p == '0' &&
        j->p[1] >= '0' && j->p[1] <= '9') {
        j->failed = 1;
        return (id)0;
    }
    while (j->p < j->end) {
        unsigned char c = *j->p;
        if (c >= '0' && c <= '9') {
            j->p++;
        } else if (c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-') {
            if (c == '.' || c == 'e' || c == 'E') is_double = 1;
            j->p++;
        } else {
            break;
        }
    }
    if (j->p == start || j->p[-1] < '0' || j->p[-1] > '9') {
        j->failed = 1;
        return (id)0;
    }
    char buf[64];
    NSUInteger n = (NSUInteger)(j->p - start);
    if (n >= sizeof(buf)) n = sizeof(buf) - 1;
    for (NSUInteger i = 0; i < n; i++) buf[i] = (char)start[i];
    buf[n] = 0;
    NSString *text = [NSString stringWithUTF8String:buf];
    if (is_double) {
        return [NSNumber numberWithDouble:[text doubleValue]];
    }
    return [NSNumber numberWithLongLong:[text longLongValue]];
}

static int gs_json_literal(GSJSONParser *j, const char *word) {
    NSUInteger n = gs_strlen(word);
    if ((NSUInteger)(j->end - j->p) < n) return 0;
    for (NSUInteger i = 0; i < n; i++) {
        if (j->p[i] != (unsigned char)word[i]) return 0;
    }
    j->p += n;
    return 1;
}

static id gs_json_finish_dict(GSJSONParser *j, NSMutableDictionary *dict) {
    if (j->options & 1) {
        return dict;
    }
    NSArray *keys = [dict allKeys];
    NSUInteger count = [keys count];
    id *objects = gs_alloc(sizeof(id) * (count ? count : 1));
    id *key_list = gs_alloc(sizeof(id) * (count ? count : 1));
    for (NSUInteger i = 0; i < count; i++) {
        key_list[i] = [keys objectAtIndex:i];
        objects[i] = [dict objectForKey:key_list[i]];
    }
    return [[NSDictionary alloc] initWithObjects:objects
                                         forKeys:key_list
                                           count:count];
}

static id gs_json_value(GSJSONParser *j) {
    gs_json_skip_ws(j);
    if (j->p >= j->end) {
        j->failed = 1;
        return (id)0;
    }
    unsigned char c = *j->p;
    if (c == '{') {
        j->p++;
        NSMutableDictionary *dict = [NSMutableDictionary dictionary];
        gs_json_skip_ws(j);
        if (j->p < j->end && *j->p == '}') {
            j->p++;
            return gs_json_finish_dict(j, dict);
        }
        for (;;) {
            gs_json_skip_ws(j);
            NSString *key = gs_json_string(j);
            if (j->failed) return (id)0;
            gs_json_skip_ws(j);
            if (j->p >= j->end || *j->p != ':') {
                j->failed = 1;
                return (id)0;
            }
            j->p++;
            id value = gs_json_value(j);
            if (j->failed) return (id)0;
            [dict setObject:value forKey:key];
            gs_json_skip_ws(j);
            if (j->p < j->end && *j->p == ',') {
                j->p++;
                continue;
            }
            if (j->p < j->end && *j->p == '}') {
                j->p++;
                return gs_json_finish_dict(j, dict);
            }
            j->failed = 1;
            return (id)0;
        }
    }
    if (c == '[') {
        j->p++;
        NSMutableArray *array = [NSMutableArray array];
        gs_json_skip_ws(j);
        if (j->p < j->end && *j->p == ']') {
            j->p++;
            return (j->options & 1) ? (id)array
                                    : (id)[NSArray arrayWithArray:array];
        }
        for (;;) {
            id value = gs_json_value(j);
            if (j->failed) return (id)0;
            [array addObject:value];
            gs_json_skip_ws(j);
            if (j->p < j->end && *j->p == ',') {
                j->p++;
                continue;
            }
            if (j->p < j->end && *j->p == ']') {
                j->p++;
                return (j->options & 1) ? (id)array
                                        : (id)[NSArray arrayWithArray:array];
            }
            j->failed = 1;
            return (id)0;
        }
    }
    if (c == '"') {
        NSString *string = gs_json_string(j);
        if (j->failed) return (id)0;
        if (j->options & 2) {
            return [NSMutableString stringWithString:string];
        }
        return string;
    }
    if (gs_json_literal(j, "true")) {
        return [NSNumber numberWithBool:YES];
    }
    if (gs_json_literal(j, "false")) {
        return [NSNumber numberWithBool:NO];
    }
    if (gs_json_literal(j, "null")) {
        return [NSNull null];
    }
    return gs_json_number(j);
}

static int gs_json_number_finite(NSNumber *number) {
    double d = [number doubleValue];
    unsigned long long bits = *(unsigned long long *)&d;
    // Exponent all ones means NaN or infinity.
    return ((bits >> 52) & 0x7FF) != 0x7FF;
}

static int gs_json_valid_value(id obj) {
    if (!obj || obj == [NSNull null]) {
        return obj != (id)0;
    }
    if ([obj isKindOfClass:[NSString class]]) {
        return 1;
    }
    if ([obj isKindOfClass:[NSNumber class]]) {
        return gs_json_number_finite((NSNumber *)obj);
    }
    if ([obj isKindOfClass:[NSArray class]]) {
        NSUInteger count = [(NSArray *)obj count];
        for (NSUInteger i = 0; i < count; i++) {
            if (!gs_json_valid_value([(NSArray *)obj objectAtIndex:i])) {
                return 0;
            }
        }
        return 1;
    }
    if ([obj isKindOfClass:[NSDictionary class]]) {
        NSArray *keys = [(NSDictionary *)obj allKeys];
        NSUInteger count = [keys count];
        for (NSUInteger i = 0; i < count; i++) {
            id key = [keys objectAtIndex:i];
            if (![key isKindOfClass:[NSString class]]) {
                return 0;
            }
            if (!gs_json_valid_value(
                    [(NSDictionary *)obj objectForKey:key])) {
                return 0;
            }
        }
        return 1;
    }
    return 0;
}

static void gs_json_write(id obj, NSMutableString *out, int *failed,
                          NSUInteger options, NSUInteger depth);

static void gs_json_write_indent(NSMutableString *out, NSUInteger depth) {
    for (NSUInteger i = 0; i < depth * 2; i++) {
        [out appendString:@" "];
    }
}

static void gs_json_write_string(NSString *string, NSMutableString *out,
                                 NSUInteger options) {
    static const char hex[] = "0123456789abcdef";
    [out appendString:@"\""];
    NSUInteger len = gs_length(string);
    for (NSUInteger i = 0; i < len; i++) {
        unichar c = gs_unit(string, i);
        if (c == '"' || c == '\\') {
            char esc[3] = {'\\', (char)c, 0};
            [out appendString:[NSString stringWithUTF8String:esc]];
        } else if (c == '/' && !(options & 8)) {
            [out appendString:@"\\/"];
        } else if (c == '\b') {
            [out appendString:@"\\b"];
        } else if (c == '\f') {
            [out appendString:@"\\f"];
        } else if (c == '\n') {
            [out appendString:@"\\n"];
        } else if (c == '\r') {
            [out appendString:@"\\r"];
        } else if (c == '\t') {
            [out appendString:@"\\t"];
        } else if (c < 0x20) {
            char esc[7] = {'\\', 'u', '0', '0',
                           hex[(c >> 4) & 0xF], hex[c & 0xF], 0};
            [out appendString:[NSString stringWithUTF8String:esc]];
        } else {
            [out appendString:
                [NSString stringWithCharacters:&c length:1]];
        }
    }
    [out appendString:@"\""];
}

static int gs_json_key_before(NSString *a, NSString *b) {
    const unsigned char *x = (const unsigned char *)[a UTF8String];
    const unsigned char *y = (const unsigned char *)[b UTF8String];
    NSUInteger i = 0;
    while (x[i] && y[i]) {
        if (x[i] != y[i]) {
            return x[i] < y[i];
        }
        i++;
    }
    return x[i] == 0 && y[i] != 0;
}

static void gs_json_write(id obj, NSMutableString *out, int *failed,
                          NSUInteger options, NSUInteger depth) {
    int pretty = (options & 1) != 0;
    if (!obj || obj == [NSNull null]) {
        [out appendString:@"null"];
    } else if ([obj isKindOfClass:[NSString class]]) {
        gs_json_write_string((NSString *)obj, out, options);
    } else if ([obj isKindOfClass:[NSNumber class]]) {
        NSNumber *number = (NSNumber *)obj;
        const char *type = [number objCType];
        if (type && type[0] == 'c' && type[1] == 0) {
            [out appendString:[number boolValue] ? @"true" : @"false"];
        } else if (!gs_json_number_finite(number)) {
            *failed = 1;
        } else {
            [out appendString:[number stringValue]];
        }
    } else if ([obj isKindOfClass:[NSArray class]]) {
        NSUInteger count = [(NSArray *)obj count];
        [out appendString:@"["];
        for (NSUInteger i = 0; i < count; i++) {
            if (i) [out appendString:@","];
            if (pretty) {
                [out appendString:@"\n"];
                gs_json_write_indent(out, depth + 1);
            }
            gs_json_write([(NSArray *)obj objectAtIndex:i], out, failed,
                          options, depth + 1);
        }
        if (pretty) {
            [out appendString:count ? @"\n" : @"\n\n"];
            gs_json_write_indent(out, depth);
        }
        [out appendString:@"]"];
    } else if ([obj isKindOfClass:[NSDictionary class]]) {
        NSArray *all = [(NSDictionary *)obj allKeys];
        NSUInteger count = [all count];
        id *keys = gs_alloc(sizeof(id) * (count ? count : 1));
        for (NSUInteger i = 0; i < count; i++) {
            keys[i] = [all objectAtIndex:i];
            if (![keys[i] isKindOfClass:[NSString class]]) {
                *failed = 1;
                return;
            }
        }
        if (options & 2) {
            for (NSUInteger i = 1; i < count; i++) {
                id key = keys[i];
                NSUInteger at = i;
                while (at > 0 &&
                       gs_json_key_before(key, keys[at - 1])) {
                    keys[at] = keys[at - 1];
                    at--;
                }
                keys[at] = key;
            }
        }
        [out appendString:@"{"];
        for (NSUInteger i = 0; i < count; i++) {
            if (i) [out appendString:@","];
            if (pretty) {
                [out appendString:@"\n"];
                gs_json_write_indent(out, depth + 1);
            }
            gs_json_write_string((NSString *)keys[i], out, options);
            [out appendString:pretty ? @" : " : @":"];
            gs_json_write([(NSDictionary *)obj objectForKey:keys[i]],
                          out, failed, options, depth + 1);
        }
        if (pretty) {
            [out appendString:count ? @"\n" : @"\n\n"];
            gs_json_write_indent(out, depth);
        }
        [out appendString:@"}"];
    } else {
        *failed = 1;
    }
}

@implementation NSJSONSerialization

+ (id)JSONObjectWithData:(NSData *)data options:(NSUInteger)opt error:(id *)error {
    if (error) *error = (id)0;
    if (!data || [data length] == 0) {
        gs_json_set_error(error, @"JSON text did not start with array or object and option to allow fragments not set.");
        return (id)0;
    }
    GSJSONParser parser;
    parser.p = (const unsigned char *)[data bytes];
    parser.end = parser.p + [data length];
    parser.failed = 0;
    parser.options = opt;
    id value = gs_json_value(&parser);
    gs_json_skip_ws(&parser);
    if (parser.failed || parser.p != parser.end) {
        gs_json_set_error(error, @"Unable to parse JSON data.");
        return (id)0;
    }
    if (!(opt & 4) &&
        ![value isKindOfClass:[NSDictionary class]] &&
        ![value isKindOfClass:[NSArray class]]) {
        gs_json_set_error(error, @"JSON text did not start with array or object and option to allow fragments not set.");
        return (id)0;
    }
    return value;
}

+ (NSData *)dataWithJSONObject:(id)obj options:(NSUInteger)opt error:(id *)error {
    if (error) *error = (id)0;
    int top_container = [obj isKindOfClass:[NSDictionary class]] ||
                        [obj isKindOfClass:[NSArray class]];
    if (!obj || !gs_json_valid_value(obj) ||
        (!top_container && !(opt & 4))) {
        gs_json_set_error(error, @"Invalid top-level type in JSON write.");
        return (NSData *)0;
    }
    NSMutableString *out = [NSMutableString stringWithCapacity:256];
    int failed = 0;
    gs_json_write(obj, out, &failed, opt, 0);
    if (failed) {
        gs_json_set_error(error, @"Invalid top-level type in JSON write.");
        return (NSData *)0;
    }
    return [out dataUsingEncoding:4];
}

+ (BOOL)isValidJSONObject:(id)obj {
    if (![obj isKindOfClass:[NSDictionary class]] &&
        ![obj isKindOfClass:[NSArray class]]) {
        return NO;
    }
    return gs_json_valid_value(obj) ? YES : NO;
}

@end

@implementation NSIndexSet

+ (NSIndexSet *)indexSet {
    return [[self alloc] init];
}

+ (NSIndexSet *)indexSetWithIndex:(NSUInteger)index {
    return [[self alloc] initWithIndex:index];
}

+ (NSIndexSet *)indexSetWithIndexesInRange:(NSRange)range {
    return [[self alloc] initWithIndexesInRange:range];
}

- (id)init {
    self = [super init];
    _indexes = [NSMutableArray array];
    return self;
}

- (id)initWithIndex:(NSUInteger)index {
    self = [self init];
    [_indexes addObject:[NSNumber numberWithUnsignedInteger:index]];
    return self;
}

- (id)initWithIndexesInRange:(NSRange)range {
    self = [self init];
    for (NSUInteger i = 0; i < range.length; i++) {
        [_indexes addObject:
            [NSNumber numberWithUnsignedInteger:range.location + i]];
    }
    return self;
}

- (id)initWithIndexSet:(NSIndexSet *)indexSet {
    self = [self init];
    for (NSUInteger i = 0; i < [indexSet count]; i++) {
        [_indexes addObject:[NSNumber numberWithUnsignedInteger:
            [indexSet gu_indexAt:i]]];
    }
    return self;
}

- (NSUInteger)gu_indexAt:(NSUInteger)position {
    return [[_indexes objectAtIndex:position] unsignedIntegerValue];
}

- (NSUInteger)count {
    return [_indexes count];
}

- (BOOL)containsIndex:(NSUInteger)index {
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        if ([self gu_indexAt:i] == index) {
            return YES;
        }
    }
    return NO;
}

- (BOOL)containsIndexesInRange:(NSRange)range {
    for (NSUInteger i = 0; i < range.length; i++) {
        if (![self containsIndex:range.location + i]) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)containsIndexes:(NSIndexSet *)indexSet {
    for (NSUInteger i = 0; i < [indexSet count]; i++) {
        if (![self containsIndex:[indexSet gu_indexAt:i]]) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)intersectsIndexesInRange:(NSRange)range {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value >= range.location && value < end) {
            return YES;
        }
    }
    return NO;
}

- (NSUInteger)countOfIndexesInRange:(NSRange)range {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    NSUInteger total = 0;
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value >= range.location && value < end) {
            total++;
        }
    }
    return total;
}

- (NSUInteger)firstIndex {
    if ([_indexes count] == 0) {
        return NSNotFound;
    }
    return [self gu_indexAt:0];
}

- (NSUInteger)lastIndex {
    if ([_indexes count] == 0) {
        return NSNotFound;
    }
    return [[_indexes lastObject] unsignedIntegerValue];
}

- (NSUInteger)indexGreaterThanIndex:(NSUInteger)index {
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value > index) {
            return value;
        }
    }
    return NSNotFound;
}

- (NSUInteger)indexGreaterThanOrEqualToIndex:(NSUInteger)index {
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value >= index) {
            return value;
        }
    }
    return NSNotFound;
}

- (NSUInteger)indexLessThanIndex:(NSUInteger)index {
    NSUInteger found = NSNotFound;
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value < index) {
            found = value;
        }
    }
    return found;
}

- (NSUInteger)indexLessThanOrEqualToIndex:(NSUInteger)index {
    NSUInteger found = NSNotFound;
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value <= index) {
            found = value;
        }
    }
    return found;
}

- (BOOL)isEqualToIndexSet:(NSIndexSet *)indexSet {
    if ([self count] != [indexSet count]) {
        return NO;
    }
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        if ([self gu_indexAt:i] != [indexSet gu_indexAt:i]) {
            return NO;
        }
    }
    return YES;
}

- (BOOL)isEqual:(id)other {
    if (other == self) {
        return YES;
    }
    if (![other isKindOfClass:[NSIndexSet class]]) {
        return NO;
    }
    return [self isEqualToIndexSet:(NSIndexSet *)other];
}

- (NSUInteger)hash {
    // FNV-1a over the coalesced ranges, matching the host
    // Foundation index-set hash so equal sets hash equal
    // on both sides of the bridge.
    unsigned long hash = 0xcbf29ce484222325UL;
    NSUInteger i = 0;
    while (i < [_indexes count]) {
        NSUInteger start = [self gu_indexAt:i];
        NSUInteger end = start;
        while (i + 1 < [_indexes count] &&
               [self gu_indexAt:i + 1] == end + 1) {
            i++;
            end = [self gu_indexAt:i];
        }
        unsigned long fields[2] = {start, end - start + 1};
        unsigned char *bytes = (unsigned char *)fields;
        for (int b = 0; b < 16; b++) {
            hash ^= bytes[b];
            hash *= 0x100000001b3UL;
        }
        i++;
    }
    return hash;
}

- (NSString *)description {
    NSMutableString *ranges = (NSMutableString *)[NSMutableString string];
    NSUInteger rangeCount = 0;
    NSUInteger i = 0;
    while (i < [_indexes count]) {
        NSUInteger start = [self gu_indexAt:i];
        NSUInteger end = start;
        while (i + 1 < [_indexes count] &&
               [self gu_indexAt:i + 1] == end + 1) {
            i++;
            end = [self gu_indexAt:i];
        }
        if (rangeCount > 0) {
            [ranges appendString:@" "];
        }
        if (end > start) {
            [ranges appendFormat:@"%lu-%lu",
                (unsigned long)start, (unsigned long)end];
        } else {
            [ranges appendFormat:@"%lu", (unsigned long)start];
        }
        rangeCount++;
        i++;
    }
    return [NSString stringWithFormat:
        @"<%@: %p> [number of indexes: %lu (in %lu ranges), indexes: (%@)]",
        [self isKindOfClass:[NSMutableIndexSet class]]
            ? @"NSMutableIndexSet" : @"NSIndexSet", self, (unsigned long)[self count],
        (unsigned long)rangeCount, ranges];
}

- (id)copy {
    return [[NSIndexSet alloc] initWithIndexSet:self];
}

- (id)copyWithZone:(void *)zone {
    return [self copy];
}

- (id)mutableCopy {
    return [[NSMutableIndexSet alloc] initWithIndexSet:self];
}

- (id)mutableCopyWithZone:(void *)zone {
    return [self mutableCopy];
}

- (NSUInteger)getIndexes:(NSUInteger *)buffer
                maxCount:(NSUInteger)maxCount
            inIndexRange:(NSRange *)range {
    NSUInteger start = 0;
    NSUInteger end = (NSUInteger)-1;
    if (range) {
        start = range->location;
        end = range->location + range->length;
        if (end < range->location) {
            end = (NSUInteger)-1;
        }
    }
    NSUInteger copied = 0;
    for (NSUInteger i = 0; i < [_indexes count] && copied < maxCount; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value >= start && value < end) {
            buffer[copied++] = value;
        }
    }
    if (range) {
        if (copied == 0) {
            range->location = NSNotFound;
            range->length = 0;
        } else {
            range->location = buffer[copied - 1] + 1;
            range->length = end - range->location;
        }
    }
    return copied;
}

- (void)enumerateIndexesInRange:(NSRange)range
                        options:(NSUInteger)options
                     usingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    BOOL reverse = (options & 2) != 0;
    NSUInteger total = [_indexes count];
    for (NSUInteger n = 0; n < total; n++) {
        NSUInteger value = [self gu_indexAt:reverse ? total - 1 - n : n];
        if (value < range.location || value >= end) {
            continue;
        }
        BOOL stop = NO;
        block(value, &stop);
        if (stop) {
            break;
        }
    }
}

- (void)enumerateIndexesWithOptions:(NSUInteger)options
                         usingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block {
    [self enumerateIndexesInRange:NSMakeRange(0, (NSUInteger)-1)
                          options:options
                       usingBlock:block];
}

- (void)enumerateIndexesUsingBlock:
    (void (^)(NSUInteger index, BOOL *stop))block {
    [self enumerateIndexesWithOptions:0 usingBlock:block];
}

- (void)enumerateRangesInRange:(NSRange)range
                       options:(NSUInteger)options
                    usingBlock:
    (void (^)(NSRange range, BOOL *stop))block {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    // Collect clipped coalesced ranges, then walk in order.
    NSMutableArray *starts = [NSMutableArray array];
    NSMutableArray *lengths = [NSMutableArray array];
    NSUInteger i = 0;
    while (i < [_indexes count]) {
        NSUInteger start = [self gu_indexAt:i];
        NSUInteger last = start;
        while (i + 1 < [_indexes count] &&
               [self gu_indexAt:i + 1] == last + 1) {
            i++;
            last = [self gu_indexAt:i];
        }
        NSUInteger clippedStart = start < range.location
            ? range.location : start;
        NSUInteger clippedEnd = last + 1 > end ? end : last + 1;
        if (clippedStart < clippedEnd) {
            [starts addObject:
                [NSNumber numberWithUnsignedInteger:clippedStart]];
            [lengths addObject:[NSNumber numberWithUnsignedInteger:
                clippedEnd - clippedStart]];
        }
        i++;
    }
    BOOL reverse = (options & 2) != 0;
    NSUInteger total = [starts count];
    for (NSUInteger n = 0; n < total; n++) {
        NSUInteger at = reverse ? total - 1 - n : n;
        BOOL stop = NO;
        block(NSMakeRange(
            [[starts objectAtIndex:at] unsignedIntegerValue],
            [[lengths objectAtIndex:at] unsignedIntegerValue]), &stop);
        if (stop) {
            break;
        }
    }
}

- (void)enumerateRangesWithOptions:(NSUInteger)options
                        usingBlock:
    (void (^)(NSRange range, BOOL *stop))block {
    [self enumerateRangesInRange:NSMakeRange(0, (NSUInteger)-1)
                         options:options
                      usingBlock:block];
}

- (void)enumerateRangesUsingBlock:
    (void (^)(NSRange range, BOOL *stop))block {
    [self enumerateRangesWithOptions:0 usingBlock:block];
}

- (NSIndexSet *)indexesInRange:(NSRange)range
                       options:(NSUInteger)options
                   passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    NSMutableIndexSet *kept = [NSMutableIndexSet indexSet];
    [self enumerateIndexesInRange:range
                          options:options
                       usingBlock:^(NSUInteger index, BOOL *stop) {
        BOOL innerStop = NO;
        if (predicate(index, &innerStop)) {
            [kept addIndex:index];
        }
        if (innerStop) {
            *stop = YES;
        }
    }];
    return kept;
}

- (NSIndexSet *)indexesWithOptions:(NSUInteger)options
                       passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    return [self indexesInRange:NSMakeRange(0, (NSUInteger)-1)
                        options:options
                    passingTest:predicate];
}

- (NSIndexSet *)indexesPassingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    return [self indexesWithOptions:0 passingTest:predicate];
}

- (NSUInteger)indexInRange:(NSRange)range
                   options:(NSUInteger)options
               passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    BOOL reverse = (options & 2) != 0;
    NSUInteger total = [_indexes count];
    for (NSUInteger n = 0; n < total; n++) {
        NSUInteger value = [self gu_indexAt:reverse ? total - 1 - n : n];
        if (value < range.location || value >= end) {
            continue;
        }
        BOOL stop = NO;
        if (predicate(value, &stop)) {
            return value;
        }
        if (stop) {
            break;
        }
    }
    return NSNotFound;
}

- (NSUInteger)indexWithOptions:(NSUInteger)options
                   passingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    return [self indexInRange:NSMakeRange(0, (NSUInteger)-1)
                      options:options
                  passingTest:predicate];
}

- (NSUInteger)indexPassingTest:
    (BOOL (^)(NSUInteger index, BOOL *stop))predicate {
    return [self indexWithOptions:0 passingTest:predicate];
}

- (NSUInteger)countByEnumeratingWithState:(void *)state
                                  objects:(id *)buffer
                                    count:(NSUInteger)len {
    unsigned long *fields = (unsigned long *)state;
    if (fields[0] == 0) {
        _boxed = [NSMutableArray array];
        for (NSUInteger i = 0; i < [_indexes count]; i++) {
            [_boxed addObject:[NSNumber numberWithUnsignedInteger:
                [self gu_indexAt:i]]];
        }
    }
    return [_boxed countByEnumeratingWithState:state
                                       objects:buffer
                                         count:len];
}

- (void)gu_addIndex:(NSUInteger)index {
    if ([self containsIndex:index]) {
        return;
    }
    NSUInteger at = [_indexes count];
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        if ([self gu_indexAt:i] > index) {
            at = i;
            break;
        }
    }
    [_indexes insertObject:[NSNumber numberWithUnsignedInteger:index]
                   atIndex:at];
}

@end

@implementation NSMutableIndexSet

+ (NSMutableIndexSet *)indexSet {
    return [[self alloc] init];
}

+ (NSMutableIndexSet *)indexSetWithIndex:(NSUInteger)index {
    return [[self alloc] initWithIndex:index];
}

+ (NSMutableIndexSet *)indexSetWithIndexesInRange:(NSRange)range {
    return [[self alloc] initWithIndexesInRange:range];
}

- (void)addIndex:(NSUInteger)index {
    [self gu_addIndex:index];
}

- (void)addIndexes:(NSIndexSet *)indexSet {
    for (NSUInteger i = 0; i < [indexSet count]; i++) {
        [self gu_addIndex:[indexSet gu_indexAt:i]];
    }
}

- (void)addIndexesInRange:(NSRange)range {
    for (NSUInteger i = 0; i < range.length; i++) {
        [self gu_addIndex:range.location + i];
    }
}

- (void)removeIndex:(NSUInteger)index {
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        if ([self gu_indexAt:i] == index) {
            [_indexes removeObjectAtIndex:i];
            return;
        }
    }
}

- (void)removeIndexes:(NSIndexSet *)indexSet {
    for (NSUInteger i = 0; i < [indexSet count]; i++) {
        [self removeIndex:[indexSet gu_indexAt:i]];
    }
}

- (void)removeIndexesInRange:(NSRange)range {
    NSUInteger end = range.location + range.length;
    if (end < range.location) {
        end = (NSUInteger)-1;
    }
    NSUInteger i = 0;
    while (i < [_indexes count]) {
        NSUInteger value = [self gu_indexAt:i];
        if (value >= range.location && value < end) {
            [_indexes removeObjectAtIndex:i];
        } else {
            i++;
        }
    }
}

- (void)removeAllIndexes {
    [_indexes removeAllObjects];
}

- (void)shiftIndexesStartingAtIndex:(NSUInteger)index
                                 by:(NSInteger)delta {
    if (delta == 0) {
        return;
    }
    NSMutableArray *shifted = [NSMutableArray array];
    for (NSUInteger i = 0; i < [_indexes count]; i++) {
        NSUInteger value = [self gu_indexAt:i];
        if (value < index) {
            [shifted addObject:
                [NSNumber numberWithUnsignedInteger:value]];
            continue;
        }
        NSInteger moved = (NSInteger)value + delta;
        // A negative shift removes indexes that would land
        // below the starting index; the rest move and merge.
        if (moved < (NSInteger)index) {
            continue;
        }
        NSNumber *boxed =
            [NSNumber numberWithUnsignedInteger:(NSUInteger)moved];
        if (![shifted containsObject:boxed]) {
            [shifted addObject:boxed];
        }
    }
    _indexes = shifted;
}

@end

// --- NSNotification / NSNotificationCenter ------------------
//
// Real guest delivery: post walks a snapshot of the
// observer entries in registration order, so an observer
// may add or remove registrations inside its handler
// without corrupting the walk; a registration removed
// mid-post still receives that post. Duplicate
// registrations each deliver. The queue argument of
// addObserverForName:object:queue:usingBlock: is accepted
// and delivery stays synchronous on the posting thread
// (the nil-queue contract); there is no guest
// NSOperationQueue to enqueue on yet.

extern void *_Block_copy(const void *block);
extern void _Block_release(const void *block);

@interface IOSNotificationObserverEntry : NSObject {
@public
    id _observer;
    SEL _selector;
    NSNotificationName _name;
    id _object;
    void (^_block)(NSNotification *note);
}
@end

@implementation IOSNotificationObserverEntry
@end

@implementation NSNotification

+ (NSNotification *)notificationWithName:(NSNotificationName)name
                                  object:(id)object {
    return [self notificationWithName:name object:object userInfo:(NSDictionary *)0];
}

+ (NSNotification *)notificationWithName:(NSNotificationName)name
                                  object:(id)object
                                userInfo:(NSDictionary *)userInfo {
    return [[self alloc] initWithName:name object:object userInfo:userInfo];
}

- (id)initWithName:(NSNotificationName)name
            object:(id)object
          userInfo:(NSDictionary *)userInfo {
    self = [super init];
    if (!self) {
        return self;
    }
    _name = name;
    _object = object;
    _userInfo = userInfo;
    return self;
}

- (NSNotificationName)name {
    return _name;
}

- (id)object {
    return _object;
}

- (NSDictionary *)userInfo {
    return _userInfo;
}

@end

@implementation NSNotificationCenter

+ (NSNotificationCenter *)defaultCenter {
    static NSNotificationCenter *center = (NSNotificationCenter *)0;
    if (!center) {
        center = [[NSNotificationCenter alloc] init];
    }
    return center;
}

- (id)init {
    self = [super init];
    if (!self) {
        return self;
    }
    _observers = [NSMutableArray array];
    return self;
}

- (void)addObserver:(id)observer
           selector:(SEL)selector
               name:(NSNotificationName)name
             object:(id)object {
    if (!observer || !selector) {
        return;
    }
    IOSNotificationObserverEntry *entry =
        [[IOSNotificationObserverEntry alloc] init];
    entry->_observer = observer;
    entry->_selector = selector;
    entry->_name = name;
    entry->_object = object;
    [_observers addObject:entry];
}

- (id)addObserverForName:(NSNotificationName)name
                  object:(id)object
                   queue:(id)queue
              usingBlock:(void (^)(NSNotification *note))block {
    (void)queue;
    if (!block) {
        return (id)0;
    }
    IOSNotificationObserverEntry *entry =
        [[IOSNotificationObserverEntry alloc] init];
    entry->_name = name;
    entry->_object = object;
    entry->_block = _Block_copy(block);
    [_observers addObject:entry];
    return entry;
}

- (void)postNotification:(NSNotification *)notification {
    if (!notification) {
        return;
    }
    NSArray *snapshot = [NSArray arrayWithArray:_observers];
    NSUInteger count = [snapshot count];
    for (NSUInteger i = 0; i < count; i++) {
        IOSNotificationObserverEntry *entry = [snapshot objectAtIndex:i];
        if (entry->_name &&
            ![entry->_name isEqualToString:[notification name]]) {
            continue;
        }
        if (entry->_object && entry->_object != [notification object]) {
            continue;
        }
        if (entry->_block) {
            entry->_block(notification);
        } else if (entry->_observer) {
            [entry->_observer performSelector:entry->_selector
                                   withObject:notification];
        }
    }
}

- (void)postNotificationName:(NSNotificationName)name object:(id)object {
    [self postNotificationName:name object:object userInfo:(NSDictionary *)0];
}

- (void)postNotificationName:(NSNotificationName)name
                      object:(id)object
                    userInfo:(NSDictionary *)userInfo {
    [self postNotification:
        [NSNotification notificationWithName:name
                                      object:object
                                    userInfo:userInfo]];
}

- (void)removeObserver:(id)observer {
    [self removeObserver:observer name:(NSNotificationName)0 object:(id)0];
}

- (void)removeObserver:(id)observer
                  name:(NSNotificationName)name
                object:(id)object {
    if (!observer) {
        return;
    }
    NSUInteger i = [_observers count];
    while (i > 0) {
        i--;
        IOSNotificationObserverEntry *entry = [_observers objectAtIndex:i];
        // The block token is the entry itself; selector
        // registrations match on the observer pointer.
        if (entry != observer && entry->_observer != observer) {
            continue;
        }
        if (name && !(entry->_name &&
                      [entry->_name isEqualToString:name])) {
            continue;
        }
        if (object && entry->_object != object) {
            continue;
        }
        if (entry->_block) {
            _Block_release(entry->_block);
        }
        [_observers removeObjectAtIndex:i];
    }
}

@end
