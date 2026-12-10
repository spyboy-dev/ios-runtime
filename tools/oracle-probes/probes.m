// Oracle probes: Foundation semantics where documented
// behavior is ambiguous, exercised identically against real
// iOS (via ipswrun) and against this runtime.
//
// Output contract: one line per case, `CASE <id> <value>`,
// written with write(2) so it is unbuffered on both sides.
// Values never contain spaces or newlines: nil prints as
// `nil`, ranges as `loc,len`, doubles as scaled integers
// (value * 1e6, rounded), strings raw (cases are chosen
// space-free). A final `CASE done ok` line and exit 0 mark
// a complete run; a missing tail names the crash point.

#import "FoundationProbe.h"

// --- emit helpers (no libc formatting: identical both sides) ---

static unsigned long p_strlen(const char *s) {
    unsigned long n = 0;
    if (s) {
        while (s[n]) {
            n++;
        }
    }
    return n;
}

static void p_write(const char *s) {
    write(1, s, p_strlen(s));
}

static void p_write_n(const char *s, unsigned long n) {
    write(1, s, n);
}

static void emit_begin(const char *id) {
    p_write("CASE ");
    p_write(id);
    p_write(" ");
}

static void emit_end(void) {
    p_write("\n");
}

static void emit_str(const char *id, NSString *value) {
    emit_begin(id);
    if (!value) {
        p_write("nil");
    } else {
        const char *utf8 = [value UTF8String];
        if (utf8) {
            p_write(utf8);
        } else {
            p_write("(null-utf8)");
        }
    }
    emit_end();
}

static void emit_long(const char *id, long value) {
    char buf[32];
    int at = 0;
    unsigned long mag;
    if (value < 0) {
        buf[at++] = '-';
        mag = (unsigned long)(-(value + 1)) + 1;
    } else {
        mag = (unsigned long)value;
    }
    char digits[24];
    int nd = 0;
    if (mag == 0) {
        digits[nd++] = '0';
    }
    while (mag > 0) {
        digits[nd++] = (char)('0' + (mag % 10));
        mag /= 10;
    }
    while (nd > 0) {
        buf[at++] = digits[--nd];
    }
    buf[at] = 0;
    emit_begin(id);
    p_write(buf);
    emit_end();
}

static void emit_scaled(const char *id, double value) {
    // value * 1e6 rounded half away from zero, as an integer.
    double scaled = value * 1000000.0;
    long rounded = (long)(scaled >= 0 ? scaled + 0.5 : scaled - 0.5);
    emit_long(id, rounded);
}

static void emit_range(const char *id, NSRange range) {
    emit_begin(id);
    if (range.location == NSNotFound) {
        p_write("notfound,");
    } else {
        char buf[32];
        int at = 0;
        unsigned long v = range.location;
        char digits[24];
        int nd = 0;
        if (v == 0) {
            digits[nd++] = '0';
        }
        while (v > 0) {
            digits[nd++] = (char)('0' + (v % 10));
            v /= 10;
        }
        while (nd > 0) {
            buf[at++] = digits[--nd];
        }
        buf[at++] = ',';
        buf[at] = 0;
        p_write(buf);
    }
    {
        char buf[32];
        int at = 0;
        unsigned long v = range.length;
        char digits[24];
        int nd = 0;
        if (v == 0) {
            digits[nd++] = '0';
        }
        while (v > 0) {
            digits[nd++] = (char)('0' + (v % 10));
            v /= 10;
        }
        while (nd > 0) {
            buf[at++] = digits[--nd];
        }
        buf[at] = 0;
        p_write(buf);
    }
    emit_end();
}

static void emit_pair(const char *id, long a, long b) {
    emit_begin(id);
    // reuse emit_long's formatting by hand for "a,b"
    char out[64];
    int at = 0;
    long vals[2] = {a, b};
    for (int k = 0; k < 2; k++) {
        if (k) {
            out[at++] = ',';
        }
        long value = vals[k];
        unsigned long mag;
        if (value < 0) {
            out[at++] = '-';
            mag = (unsigned long)(-(value + 1)) + 1;
        } else {
            mag = (unsigned long)value;
        }
        char digits[24];
        int nd = 0;
        if (mag == 0) {
            digits[nd++] = '0';
        }
        while (mag > 0) {
            digits[nd++] = (char)('0' + (mag % 10));
            mag /= 10;
        }
        while (nd > 0) {
            out[at++] = digits[--nd];
        }
    }
    out[at] = 0;
    p_write(out);
    emit_end();
}

// --- cases ---

static void case_s01(void) {
    emit_long("s01", [@"  -42abc" intValue]);
}

static void case_s02(void) {
    // intValue overflow: clamp, wrap, or zero?
    emit_long("s02", [@"99999999999999999999" intValue]);
}

static void case_s03(void) {
    emit_scaled("s03", [@"1.5e3x" doubleValue]);
}

static void case_s04(void) {
    long yes = [@"YES" boolValue] ? 1 : 0;
    long t = [@"t" boolValue] ? 1 : 0;
    long two = [@"2" boolValue] ? 1 : 0;
    long f = [@"false" boolValue] ? 1 : 0;
    emit_pair("s04", yes * 1000 + t * 100 + two * 10 + f, [@"  y" boolValue] ? 1 : 0);
}

static void case_s05(void) {
    emit_range("s05", [@"abc" rangeOfString:@""]);
}

static void case_s06(void) {
    NSArray *parts = [@"abc" componentsSeparatedByString:@""];
    emit_begin("s06");
    if (!parts) {
        p_write("nil");
    } else {
        NSString *joined = [parts componentsJoinedByString:@"|"];
        const char *utf8 = joined ? [joined UTF8String] : "(null)";
        p_write(utf8 ? utf8 : "(null-utf8)");
    }
    emit_end();
}

static void case_s07(void) {
    NSArray *parts = [@"a,b," componentsSeparatedByString:@","];
    emit_long("s07", parts ? (long)[parts count] : -1);
}

static void case_s08(void) {
    emit_str("s08", [@"aaa" stringByReplacingOccurrencesOfString:@"aa" withString:@"b"]);
}

static void case_s09(void) {
    // U+00DF (sharp s) uppercase: single unit, or "SS"?
    unichar units[1] = {0x00df};
    NSString *sharp = [NSString stringWithCharacters:units length:1];
    NSString *upper = [sharp uppercaseString];
    emit_begin("s09");
    if (!upper) {
        p_write("nil");
    } else {
        char buf[16];
        int at = 0;
        unsigned long len = [upper length];
        char digits[8];
        int nd = 0;
        if (len == 0) {
            digits[nd++] = '0';
        }
        while (len > 0) {
            digits[nd++] = (char)('0' + (len % 10));
            len /= 10;
        }
        while (nd > 0) {
            buf[at++] = digits[--nd];
        }
        buf[at++] = ':';
        buf[at] = 0;
        p_write(buf);
        const char *utf8 = [upper UTF8String];
        p_write(utf8 ? utf8 : "(null-utf8)");
    }
    emit_end();
}

static void case_s10(void) {
    emit_long("s10", [@"abc" caseInsensitiveCompare:@"ABD"]);
}

static void case_s11(void) {
    emit_long("s11", [@"abc" hasPrefix:@""] ? 1 : 0);
}

static void case_s12(void) {
    // Surrogate pair: length counts UTF-16 units; substring
    // from index 2 lands between the pair.
    unichar units[4] = {'a', 0xd83d, 0xde00, 'b'};
    NSString *s = [NSString stringWithCharacters:units length:4];
    NSString *sub = [s substringFromIndex:2];
    long len = sub ? (long)[sub length] : -1;
    long first = (sub && [sub length] > 0) ? (long)[sub characterAtIndex:0] : -1;
    emit_pair("s12", (long)[s length] * 100 + len, first);
}

static void case_n01(void) {
    emit_str("n01", [[NSNumber numberWithDouble:0.1] stringValue]);
}

static void case_n02(void) {
    emit_str("n02", [[NSNumber numberWithDouble:1e20] stringValue]);
}

static void case_n03(void) {
    emit_str("n03", [[NSNumber numberWithFloat:0.1f] stringValue]);
}

static void case_n04(void) {
    emit_str("n04", [[NSNumber numberWithBool:YES] stringValue]);
}

static void case_n05(void) {
    long a = [[NSNumber numberWithInt:2] compare:[NSNumber numberWithDouble:2.5]];
    long b = [[NSNumber numberWithDouble:2.0] compare:[NSNumber numberWithInt:2]];
    emit_pair("n05", a, b);
}

static void case_a01(void) {
    NSString *stored = [NSString stringWithUTF8String:"needle"];
    id objs[3] = {@"hay", stored, @"stack"};
    NSArray *arr = [NSArray arrayWithObjects:objs count:3];
    NSString *probe = [NSString stringWithUTF8String:"needle"];
    NSUInteger idx = [arr indexOfObject:probe];
    emit_long("a01", idx == NSNotFound ? -1 : (long)idx);
}

static void case_a02(void) {
    id first = [[NSArray array] firstObject];
    emit_str("a02", first ? [first description] : (NSString *)0);
}

static void case_a03(void) {
    id objs[3] = {[NSNumber numberWithInt:1], [NSNumber numberWithInt:2],
                  [NSNumber numberWithInt:3]};
    NSArray *arr = [NSArray arrayWithObjects:objs count:3];
    emit_str("a03", [arr componentsJoinedByString:@"-"]);
}

static void case_d01(void) {
    // Duplicate keys: first or last value wins?
    id objs[2] = {@"first", @"second"};
    id keys[2] = {@"k", @"k"};
    NSDictionary *dict = [NSDictionary dictionaryWithObjects:objs forKeys:keys count:2];
    emit_begin("d01");
    if (!dict) {
        p_write("nil");
    } else {
        NSString *v = [dict objectForKey:@"k"];
        const char *utf8 = v ? [v UTF8String] : "nil";
        p_write(utf8 ? utf8 : "(null-utf8)");
    }
    emit_end();
}

static void case_d02(void) {
    id objs[1] = {@"v"};
    id keys[1] = {@"k"};
    NSDictionary *dict = [NSDictionary dictionaryWithObjects:objs forKeys:keys count:1];
    id missing = [dict objectForKey:@"absent"];
    emit_pair("d02", (long)[dict count], missing ? 1 : 0);
}

static NSCalendar *utc_gregorian(void) {
    NSCalendar *cal = [NSCalendar calendarWithIdentifier:NSCalendarIdentifierGregorian];
    [cal setTimeZone:[NSTimeZone timeZoneWithName:@"UTC"]];
    return cal;
}

static void case_t01(void) {
    // 1709208000 = 2024-02-29 12:00:00 UTC (Thursday).
    NSDate *date = [NSDate dateWithTimeIntervalSince1970:1709208000.0];
    NSUInteger units = NSCalendarUnitYear | NSCalendarUnitMonth | NSCalendarUnitDay |
                       NSCalendarUnitWeekday | NSCalendarUnitHour;
    NSDateComponents *c = [utc_gregorian() components:units fromDate:date];
    emit_begin("t01");
    if (!c) {
        p_write("nil");
    } else {
        // yyyymmdd, then weekday,hour packed
        long ymd = [c year] * 10000 + [c month] * 100 + [c day];
        long wh = [c weekday] * 100 + [c hour];
        char buf[48];
        int at = 0;
        long vals[2] = {ymd, wh};
        for (int k = 0; k < 2; k++) {
            if (k) {
                buf[at++] = ',';
            }
            long v = vals[k];
            char digits[24];
            int nd = 0;
            if (v == 0) {
                digits[nd++] = '0';
            }
            while (v > 0) {
                digits[nd++] = (char)('0' + (v % 10));
                v /= 10;
            }
            while (nd > 0) {
                buf[at++] = digits[--nd];
            }
        }
        buf[at] = 0;
        p_write(buf);
    }
    emit_end();
}

static void case_t02(void) {
    // 1706659200 = 2024-01-31 00:00:00 UTC; +1 month clamps
    // to Feb 29 in a leap year, or rolls to Mar 2?
    NSDate *date = [NSDate dateWithTimeIntervalSince1970:1706659200.0];
    NSCalendar *cal = utc_gregorian();
    NSDate *next = [cal dateByAddingUnit:NSCalendarUnitMonth value:1 toDate:date options:0];
    NSUInteger units = NSCalendarUnitYear | NSCalendarUnitMonth | NSCalendarUnitDay;
    NSDateComponents *c = next ? [cal components:units fromDate:next] : (NSDateComponents *)0;
    if (!c) {
        emit_str("t02", (NSString *)0);
        return;
    }
    emit_long("t02", [c year] * 10000 + [c month] * 100 + [c day]);
}

static void case_u01(void) {
    NSURL *url = [NSURL URLWithString:@"HTTPS://User:Pass@EXAMPLE.com:8080/a//b/../c?x=1#frag"];
    emit_begin("u01");
    if (!url) {
        p_write("nil");
    } else {
        const char *scheme = [[url scheme] UTF8String];
        const char *host = [[url host] UTF8String];
        NSNumber *port = [url port];
        const char *port_s = port ? [[port stringValue] UTF8String] : "nil";
        const char *path = [[url path] UTF8String];
        const char *query = [[url query] UTF8String];
        const char *frag = [[url fragment] UTF8String];
        p_write(scheme ? scheme : "nil");
        p_write("|");
        p_write(host ? host : "nil");
        p_write("|");
        p_write(port_s ? port_s : "nil");
        p_write("|");
        p_write(path ? path : "nil");
        p_write("|");
        p_write(query ? query : "nil");
        p_write("|");
        p_write(frag ? frag : "nil");
    }
    emit_end();
}

static void case_u02(void) {
    NSURL *base = [NSURL URLWithString:@"https://e.com/a/b/c.html"];
    NSURL *rel = [NSURL URLWithString:@"../x" relativeToURL:base];
    emit_str("u02", rel ? [rel absoluteString] : (NSString *)0);
}

static void case_u03(void) {
    // A literal space: strict nil, or percent-encoded?
    NSURL *url = [NSURL URLWithString:@"https://e.com/a b"];
    emit_str("u03", url ? [url absoluteString] : (NSString *)0);
}

static void case_c01(void) {
    NSCharacterSet *digits = [NSCharacterSet decimalDigitCharacterSet];
    long sup2 = [digits characterIsMember:0x00b2] ? 1 : 0; // superscript two (No)
    long arabic0 = [digits characterIsMember:0x0660] ? 1 : 0; // Arabic-Indic zero (Nd)
    emit_pair("c01", sup2, arabic0);
}

static void case_c02(void) {
    long sharp = [[NSCharacterSet letterCharacterSet] characterIsMember:0x00df] ? 1 : 0;
    long under = [[NSCharacterSet alphanumericCharacterSet] characterIsMember:0x005f] ? 1 : 0;
    emit_pair("c02", sharp, under);
}

static void case_f01(void) {
    NSNumberFormatter *fmt = [[NSNumberFormatter alloc] init];
    [fmt setNumberStyle:NSNumberFormatterDecimalStyle];
    [fmt setLocale:[NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"]];
    emit_str("f01", [fmt stringFromNumber:[NSNumber numberWithDouble:1234567.891]]);
}

static void case_f02(void) {
    NSNumberFormatter *fmt = [[NSNumberFormatter alloc] init];
    [fmt setNumberStyle:NSNumberFormatterPercentStyle];
    [fmt setLocale:[NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"]];
    emit_str("f02", [fmt stringFromNumber:[NSNumber numberWithDouble:0.255]]);
}

static void case_f03(void) {
    NSDateFormatter *fmt = [[NSDateFormatter alloc] init];
    [fmt setDateFormat:@"yyyy-MM-dd'T'HH:mm:ss"];
    [fmt setLocale:[NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"]];
    [fmt setTimeZone:[NSTimeZone timeZoneWithName:@"UTC"]];
    emit_str("f03", [fmt stringFromDate:[NSDate dateWithTimeIntervalSince1970:1709208000.0]]);
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;
    void *pool = objc_autoreleasePoolPush();

    case_s01();
    case_s02();
    case_s03();
    case_s04();
    case_s05();
    case_s06();
    case_s07();
    case_s08();
    case_s09();
    case_s10();
    case_s11();
    case_a01();
    case_a02();
    case_a03();
    case_d01();
    case_d02();
    case_n01();
    case_n02();
    case_n03();
    case_n04();
    case_n05();
    case_t01();
    case_t02();
    case_u01();
    case_u02();
    case_u03();
    case_c01();
    case_c02();
    case_f01();
    case_f02();
    case_f03();
    case_s12(); // surrogate edge last: likeliest to fault

    emit_str("done", @"ok");
    objc_autoreleasePoolPop(pool);
    return 0;
}
