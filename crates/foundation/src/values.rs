//! Foundation value and collection types: exact decimal numbers,
//! index sets, ordered and counted sets, map and hash tables,
//! pointer arrays, boxed values, null, and UUIDs.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueError {
    Overflow,
    InvalidString(String),
    InvalidUUID(String),
    IndexOutOfBounds(usize),
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "decimal overflow"),
            Self::InvalidString(s) => write!(f, "invalid decimal string {s}"),
            Self::InvalidUUID(s) => write!(f, "invalid UUID string {s}"),
            Self::IndexOutOfBounds(i) => write!(f, "index out of bounds {i}"),
        }
    }
}

impl std::error::Error for ValueError {}

fn pow10(exp: u32) -> Option<i128> {
    10i128.checked_pow(exp)
}

/// An exact decimal number: `mantissa * 10^exponent`. Arithmetic
/// is exact in base 10; overflow is a typed error, never a wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NSDecimalNumber {
    pub mantissa: i128,
    pub exponent: i32,
    /// The not-a-number value (+notANumber); mantissa and
    /// exponent are meaningless when set.
    pub nan: bool,
}

impl NSDecimalNumber {
    pub fn new(mantissa: i128, exponent: i32) -> Self {
        Self {
            mantissa,
            exponent,
            nan: false,
        }
        .normalized()
    }

    pub fn not_a_number() -> Self {
        Self {
            mantissa: 0,
            exponent: 0,
            nan: true,
        }
    }

    pub fn is_nan(&self) -> bool {
        self.nan
    }

    pub fn zero() -> Self {
        Self {
            mantissa: 0,
            exponent: 0,
            nan: false,
        }
    }

    pub fn one() -> Self {
        Self {
            mantissa: 1,
            exponent: 0,
            nan: false,
        }
    }

    pub fn from_i64(value: i64) -> Self {
        Self {
            mantissa: value as i128,
            exponent: 0,
            nan: false,
        }
    }

    fn normalized(mut self) -> Self {
        if self.nan {
            return self;
        }
        if self.mantissa == 0 {
            self.exponent = 0;
            return self;
        }
        while self.exponent < 0 && self.mantissa % 10 == 0 {
            self.mantissa /= 10;
            self.exponent += 1;
        }
        self
    }

    /// Parse "123", "-0.001", "1.5e3". Rejects anything else.
    pub fn from_string(s: &str) -> Result<Self, ValueError> {
        let s = s.trim();
        if s.is_empty() {
            return Err(ValueError::InvalidString(s.to_string()));
        }
        let (neg, rest) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s.strip_prefix('+').unwrap_or(s)),
        };
        let (digits, exp_part) = match rest.split_once(['e', 'E']) {
            Some((d, e)) => (d, Some(e)),
            None => (rest, None),
        };
        let exp_from_e: i32 = match exp_part {
            None => 0,
            Some(e) => e
                .parse::<i32>()
                .map_err(|_| ValueError::InvalidString(s.to_string()))?,
        };
        let (int_part, frac_part) = match digits.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (digits, None),
        };
        if int_part.is_empty() && frac_part.map_or(true, |f| f.is_empty()) {
            return Err(ValueError::InvalidString(s.to_string()));
        }
        let mut text = String::with_capacity(int_part.len() + frac_part.map_or(0, |f| f.len()));
        text.push_str(int_part);
        let mut exponent = exp_from_e;
        if let Some(frac) = frac_part {
            if !frac.chars().all(|c| c.is_ascii_digit()) {
                return Err(ValueError::InvalidString(s.to_string()));
            }
            text.push_str(frac);
            exponent -= frac.len() as i32;
        }
        if !text.chars().all(|c| c.is_ascii_digit()) || text.is_empty() {
            return Err(ValueError::InvalidString(s.to_string()));
        }
        Ok(Self::from_digits(neg, &text, exponent))
    }

    /// Build from a digit string, rounding to the 38
    /// significant digits an NSDecimal mantissa holds
    /// instead of failing on longer input.
    fn from_digits(neg: bool, digits: &str, mut exponent: i32) -> Self {
        let digits = digits.trim_start_matches('0');
        if digits.is_empty() {
            return Self::zero();
        }
        let mut kept: Vec<u8> = digits.bytes().map(|b| b - b'0').collect();
        if kept.len() > 38 {
            let dropped = kept.split_off(38);
            exponent += dropped.len() as i32;
            if dropped[0] >= 5 {
                let mut i = kept.len();
                loop {
                    if i == 0 {
                        kept.insert(0, 1);
                        break;
                    }
                    i -= 1;
                    if kept[i] == 9 {
                        kept[i] = 0;
                    } else {
                        kept[i] += 1;
                        break;
                    }
                }
            }
        }
        let mut mantissa: i128 = 0;
        for d in kept {
            mantissa = mantissa * 10 + d as i128;
        }
        Self {
            mantissa: if neg { -mantissa } else { mantissa },
            exponent,
            nan: false,
        }
        .normalized()
    }

    /// NSDecimalNumber string scanning: leading whitespace
    /// and sign, digits, an optional locale decimal
    /// separator and fraction, an optional exponent; the
    /// scan stops at the first character that does not fit
    /// ("12abc" is 12, "1.2.3" is 1.2). No digits at all
    /// is not-a-number.
    pub fn from_string_scanning(s: &str, separator: char) -> Self {
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let mut neg = false;
        if i < chars.len() && (chars[i] == '-' || chars[i] == '+') {
            neg = chars[i] == '-';
            i += 1;
        }
        let mut digits = String::new();
        while i < chars.len() && chars[i].is_ascii_digit() {
            digits.push(chars[i]);
            i += 1;
        }
        let mut exponent: i32 = 0;
        if i < chars.len() && chars[i] == separator {
            let mut j = i + 1;
            let mut frac = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                frac.push(chars[j]);
                j += 1;
            }
            if !frac.is_empty() || !digits.is_empty() {
                exponent -= frac.len() as i32;
                digits.push_str(&frac);
                i = j;
            }
        }
        if digits.is_empty() {
            return Self::not_a_number();
        }
        if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
            let mut j = i + 1;
            let mut exp_neg = false;
            if j < chars.len() && (chars[j] == '-' || chars[j] == '+') {
                exp_neg = chars[j] == '-';
                j += 1;
            }
            let start = j;
            let mut value: i64 = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                value = (value * 10 + (chars[j] as i64 - '0' as i64)).min(100_000);
                j += 1;
            }
            if j > start {
                exponent += if exp_neg { -(value as i32) } else { value as i32 };
            }
        }
        Self::from_digits(neg, &digits, exponent)
    }

    /// Exact truncation toward zero, saturating at the
    /// i128 bounds. Integer accessors cast from this, so
    /// values past f64 precision keep their low digits.
    pub fn trunc_i128(&self) -> i128 {
        if self.nan || self.mantissa == 0 {
            return 0;
        }
        if self.exponent >= 0 {
            match pow10(self.exponent as u32) {
                Some(factor) => self.mantissa.saturating_mul(factor),
                None => {
                    if self.mantissa < 0 {
                        i128::MIN
                    } else {
                        i128::MAX
                    }
                }
            }
        } else {
            match pow10((-self.exponent) as u32) {
                Some(divisor) => self.mantissa / divisor,
                None => 0,
            }
        }
    }

    pub fn to_string(&self) -> String {
        if self.nan {
            return "NaN".to_string();
        }
        if self.mantissa == 0 {
            return "0".to_string();
        }
        let sign = if self.mantissa < 0 { "-" } else { "" };
        let digits = self.mantissa.unsigned_abs().to_string();
        if self.exponent >= 0 {
            let zeros = "0".repeat(self.exponent as usize);
            format!("{sign}{digits}{zeros}")
        } else {
            let point_at = digits.len() as i32 + self.exponent;
            if point_at > 0 {
                let (int, frac) = digits.split_at(point_at as usize);
                format!("{sign}{int}.{frac}")
            } else {
                let zeros = "0".repeat((-point_at) as usize);
                format!("{sign}0.{zeros}{digits}")
            }
        }
    }

    pub fn double_value(&self) -> f64 {
        if self.nan {
            return f64::NAN;
        }
        self.mantissa as f64 * 10f64.powi(self.exponent)
    }

    pub fn add(&self, other: &Self) -> Result<Self, ValueError> {
        if self.nan || other.nan {
            return Ok(Self::not_a_number());
        }
        if self.mantissa == 0 {
            return Ok(*other);
        }
        if other.mantissa == 0 {
            return Ok(*self);
        }
        // Exact digit-string addition, rounded to the 38
        // digits an NSDecimal holds on the way back: sums
        // spanning more digits than an i128 mantissa
        // (1e30 + 1e-30) round like Apple's instead of
        // overflowing. Past an 80-digit span the smaller
        // operand cannot move the 38-digit result.
        let span = (self.exponent - other.exponent).abs();
        if span > 80 {
            let mag = |n: &Self| n.mantissa.unsigned_abs().to_string().len() as i32 + n.exponent;
            return Ok(if mag(self) >= mag(other) { *self } else { *other });
        }
        let common = self.exponent.min(other.exponent);
        let digits = |n: &Self| {
            let mut d = n.mantissa.unsigned_abs().to_string();
            d.push_str(&"0".repeat((n.exponent - common) as usize));
            d
        };
        let (da, db) = (digits(self), digits(other));
        let (neg, result) = if (self.mantissa < 0) == (other.mantissa < 0) {
            (self.mantissa < 0, add_digit_strings(&da, &db))
        } else {
            match compare_digit_strings(&da, &db) {
                std::cmp::Ordering::Equal => return Ok(Self::zero()),
                std::cmp::Ordering::Greater => {
                    (self.mantissa < 0, subtract_digit_strings(&da, &db))
                }
                std::cmp::Ordering::Less => {
                    (other.mantissa < 0, subtract_digit_strings(&db, &da))
                }
            }
        };
        Ok(Self::from_digits(neg, &result, common))
    }

    /// Drop the last mantissa digit, rounding half away
    /// from zero, raising the exponent to compensate.
    fn rounded_down_digit(&self) -> Self {
        if self.mantissa == 0 {
            return Self {
                mantissa: 0,
                exponent: self.exponent + 1,
                nan: false,
            };
        }
        let mut mantissa = self.mantissa / 10;
        if (self.mantissa % 10).abs() >= 5 {
            mantissa += self.mantissa.signum();
        }
        Self {
            mantissa,
            exponent: self.exponent + 1,
            nan: false,
        }
    }

    pub fn subtract(&self, other: &Self) -> Result<Self, ValueError> {
        let neg = Self {
            mantissa: other.mantissa.checked_neg().ok_or(ValueError::Overflow)?,
            exponent: other.exponent,
            nan: other.nan,
        };
        self.add(&neg)
    }

    pub fn multiply(&self, other: &Self) -> Result<Self, ValueError> {
        if self.nan || other.nan {
            return Ok(Self::not_a_number());
        }
        // A product needing more than 38 digits rounds to
        // 38 like Apple's: drop a rounded digit from the
        // longer mantissa and retry instead of overflowing.
        let mut a = *self;
        let mut b = *other;
        for _ in 0..80 {
            if let Some(mantissa) = a.mantissa.checked_mul(b.mantissa) {
                let exponent = a
                    .exponent
                    .checked_add(b.exponent)
                    .ok_or(ValueError::Overflow)?;
                return Ok(Self {
                    mantissa,
                    exponent,
                    nan: false,
                }
                .normalized());
            }
            let digits = |n: &Self| n.mantissa.unsigned_abs().to_string().len();
            if digits(&a) >= digits(&b) {
                a = a.rounded_down_digit();
            } else {
                b = b.rounded_down_digit();
            }
        }
        Err(ValueError::Overflow)
    }

    /// Divide to the 38 significant digits an NSDecimal
    /// mantissa holds (1/3 keeps 38 threes), rounding the
    /// last kept digit half up.
    pub fn divide(&self, other: &Self) -> Result<Self, ValueError> {
        if self.nan || other.nan {
            return Ok(Self::not_a_number());
        }
        if other.mantissa == 0 {
            return Err(ValueError::Overflow);
        }
        if self.mantissa == 0 {
            return Ok(Self::zero());
        }
        let neg = (self.mantissa < 0) != (other.mantissa < 0);
        let dividend = self.mantissa.unsigned_abs().to_string();
        let divisor = other.mantissa.unsigned_abs().to_string();
        // Long division over the dividend digits, then
        // zeros; each zero past the dividend lowers the
        // quotient exponent by one.
        let mut quotient = String::new();
        let mut remainder = String::from("0");
        let mut extra = 0i32;
        let mut index = 0usize;
        loop {
            let digit = if index < dividend.len() {
                dividend.as_bytes()[index] - b'0'
            } else {
                extra += 1;
                0
            };
            index += 1;
            remainder = format!("{remainder}{digit}");
            let mut q = 0u8;
            for candidate in (0..=9u8).rev() {
                if compare_digit_strings(&multiply_digit_string(&divisor, candidate), &remainder)
                    != std::cmp::Ordering::Greater
                {
                    q = candidate;
                    break;
                }
            }
            remainder = subtract_digit_strings(
                &remainder,
                &multiply_digit_string(&divisor, q),
            );
            quotient.push((b'0' + q) as char);
            let significant = quotient.trim_start_matches('0').len();
            if significant >= 39 {
                break;
            }
            if remainder.trim_start_matches('0').is_empty() && index >= dividend.len() {
                break;
            }
        }
        let exponent = self
            .exponent
            .checked_sub(other.exponent)
            .and_then(|e| e.checked_sub(extra))
            .ok_or(ValueError::Overflow)?;
        Ok(Self::from_digits(neg, &quotient, exponent))
    }

    pub fn compare(&self, other: &Self) -> std::cmp::Ordering {
        match (self.nan, other.nan) {
            (true, true) => return std::cmp::Ordering::Equal,
            (true, false) => return std::cmp::Ordering::Greater,
            (false, true) => return std::cmp::Ordering::Less,
            (false, false) => {}
        }
        // Exact comparison by sign, magnitude, then digits:
        // no subtraction, so close values at any exponent
        // order correctly.
        let sign = |n: &Self| n.mantissa.signum();
        if sign(self) != sign(other) {
            return sign(self).cmp(&sign(other));
        }
        if self.mantissa == 0 {
            return std::cmp::Ordering::Equal;
        }
        let magnitude = |n: &Self| {
            n.mantissa.unsigned_abs().to_string().len() as i32 + n.exponent
        };
        let order = magnitude(self).cmp(&magnitude(other)).then_with(|| {
            let da = self.mantissa.unsigned_abs().to_string();
            let db = other.mantissa.unsigned_abs().to_string();
            let width = da.len().max(db.len());
            format!("{da:0<width$}").cmp(&format!("{db:0<width$}"))
        });
        if self.mantissa < 0 {
            order.reverse()
        } else {
            order
        }
    }
}

/// Compare two non-negative digit strings numerically.
fn compare_digit_strings(a: &str, b: &str) -> std::cmp::Ordering {
    let a = a.trim_start_matches('0');
    let b = b.trim_start_matches('0');
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn add_digit_strings(a: &str, b: &str) -> String {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut out = Vec::new();
    let mut carry = 0u8;
    for i in 0..a.len().max(b.len()) {
        let da = if i < a.len() { a[a.len() - 1 - i] - b'0' } else { 0 };
        let db = if i < b.len() { b[b.len() - 1 - i] - b'0' } else { 0 };
        let sum = da + db + carry;
        out.push(b'0' + sum % 10);
        carry = sum / 10;
    }
    if carry > 0 {
        out.push(b'0' + carry);
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_else(|_| "0".to_string())
}

/// Subtract b from a; caller guarantees a >= b.
fn subtract_digit_strings(a: &str, b: &str) -> String {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut out = Vec::new();
    let mut borrow = 0i16;
    for i in 0..a.len() {
        let da = a[a.len() - 1 - i] as i16 - '0' as i16 - borrow;
        let db = if i < b.len() {
            b[b.len() - 1 - i] as i16 - '0' as i16
        } else {
            0
        };
        if da < db {
            out.push(b'0' + (da + 10 - db) as u8);
            borrow = 1;
        } else {
            out.push(b'0' + (da - db) as u8);
            borrow = 0;
        }
    }
    out.reverse();
    let text = String::from_utf8(out).unwrap_or_else(|_| "0".to_string());
    let trimmed = text.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

fn multiply_digit_string(a: &str, factor: u8) -> String {
    if factor == 0 {
        return "0".to_string();
    }
    let bytes = a.as_bytes();
    let mut out = Vec::new();
    let mut carry = 0u16;
    for i in (0..bytes.len()).rev() {
        let product = (bytes[i] - b'0') as u16 * factor as u16 + carry;
        out.push(b'0' + (product % 10) as u8);
        carry = product / 10;
    }
    while carry > 0 {
        out.push(b'0' + (carry % 10) as u8);
        carry /= 10;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_else(|_| "0".to_string())
}

/// The C `NSDecimal` struct: a signed magnitude decimal,
/// `mantissa * 10^exponent` with the sign kept apart from the
/// digits, as the `NSDecimalAdd` / `NSDecimalSubtract` /
/// `NSDecimalMultiply` / `NSDecimalCompare` C functions use it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSDecimal {
    pub mantissa: u128,
    pub exponent: i32,
    pub negative: bool,
}

impl NSDecimal {
    pub fn new(mantissa: u128, exponent: i32, negative: bool) -> Self {
        // Zero is always exponent 0 and positive, so zero
        // results compare equal no matter how they were made.
        if mantissa == 0 {
            return Self {
                mantissa: 0,
                exponent: 0,
                negative: false,
            };
        }
        Self {
            mantissa,
            exponent,
            negative,
        }
    }

    pub fn zero() -> Self {
        Self {
            mantissa: 0,
            exponent: 0,
            negative: false,
        }
    }

    /// Parse "123", "-0.001", "1.5e3". Rejects anything else.
    pub fn from_string(s: &str) -> Result<Self, ValueError> {
        let n = NSDecimalNumber::from_string(s)?;
        Ok(Self {
            mantissa: n.mantissa.unsigned_abs(),
            exponent: n.exponent,
            negative: n.mantissa < 0,
        })
    }

    pub fn to_string(&self) -> String {
        let sign = if self.negative { "-" } else { "" };
        let digits = self.mantissa.to_string();
        if self.exponent >= 0 {
            let zeros = "0".repeat(self.exponent as usize);
            format!("{sign}{digits}{zeros}")
        } else {
            let point_at = digits.len() as i32 + self.exponent;
            if point_at > 0 {
                let (int, frac) = digits.split_at(point_at as usize);
                format!("{sign}{int}.{frac}")
            } else {
                let zeros = "0".repeat((-point_at) as usize);
                format!("{sign}0.{zeros}{digits}")
            }
        }
    }

    fn signed(&self) -> i128 {
        let m: i128 = self
            .mantissa
            .try_into()
            .unwrap_or(i128::MAX);
        if self.negative {
            -m
        } else {
            m
        }
    }

    fn from_signed(value: i128, exponent: i32) -> Self {
        // Routes through new() so a zero result normalizes to
        // exponent 0 and a positive sign.
        Self::new(value.unsigned_abs(), exponent, value < 0)
    }

    pub fn add(&self, other: &Self) -> Result<Self, ValueError> {
        let exp = self.exponent.min(other.exponent);
        let scale = |n: &Self| -> Result<i128, ValueError> {
            let shift = (n.exponent - exp) as u32;
            let factor = pow10(shift).ok_or(ValueError::Overflow)?;
            n.signed().checked_mul(factor).ok_or(ValueError::Overflow)
        };
        let sum = scale(self)?.checked_add(scale(other)?).ok_or(ValueError::Overflow)?;
        Ok(Self::from_signed(sum, exp))
    }

    pub fn subtract(&self, other: &Self) -> Result<Self, ValueError> {
        let neg = Self {
            negative: !other.negative && other.mantissa != 0,
            ..*other
        };
        self.add(&neg)
    }

    pub fn multiply(&self, other: &Self) -> Result<Self, ValueError> {
        let mantissa = self
            .mantissa
            .checked_mul(other.mantissa)
            .ok_or(ValueError::Overflow)?;
        let exponent = self
            .exponent
            .checked_add(other.exponent)
            .ok_or(ValueError::Overflow)?;
        Ok(Self::new(mantissa, exponent, self.negative != other.negative))
    }

    pub fn compare(&self, other: &Self) -> std::cmp::Ordering {
        match self.subtract(other) {
            Ok(diff) => diff.signed().cmp(&0),
            Err(_) => {
                // Overflowed the exact path; fall back to an
                // f64 comparison.
                let a = self.signed() as f64 * 10f64.powi(self.exponent);
                let b = other.signed() as f64 * 10f64.powi(other.exponent);
                a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
            }
        }
    }

    /// Round to `scale` fractional digits under `mode`.
    pub fn rounded(&self, scale: i16, mode: NSRoundingMode) -> Result<Self, ValueError> {
        let target_exp = -(scale as i32);
        if self.exponent >= target_exp || self.mantissa == 0 {
            return Ok(Self {
                mantissa: self.mantissa,
                exponent: self.exponent,
                negative: self.negative,
            });
        }
        let digits = (target_exp - self.exponent) as u32;
        // More digits to drop than an i128 can hold: the value
        // is below one unit of the target scale.
        if digits > 38 {
            return Ok(match mode {
                NSRoundingMode::Up if self.mantissa != 0 => Self::new(1, target_exp, self.negative),
                _ => Self::zero(),
            });
        }
        let divisor = pow10(digits).ok_or(ValueError::Overflow)?;
        let divisor = divisor as u128;
        let mut q = self.mantissa / divisor;
        let r = self.mantissa % divisor;
        let bump = match mode {
            NSRoundingMode::Plain => r * 2 >= divisor,
            NSRoundingMode::Down => false,
            NSRoundingMode::Up => r != 0,
            NSRoundingMode::Bankers => {
                r * 2 > divisor || (r * 2 == divisor && q % 2 == 1)
            }
        };
        if bump {
            q = q.checked_add(1).ok_or(ValueError::Overflow)?;
        }
        Ok(Self::new(q, target_exp, self.negative))
    }
}

/// How `NSDecimalNumberHandler` rounds, matching
/// `NSRoundingMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NSRoundingMode {
    /// Round half away from zero.
    Plain,
    /// Round toward zero.
    Down,
    /// Round away from zero.
    Up,
    /// Round half to the even neighbor.
    Bankers,
}

/// A decimal number handler: a rounding mode, a scale in
/// fractional digits, and the raise-on-error flags. The flags
/// are recorded; rounding itself returns the typed error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSDecimalNumberHandler {
    pub rounding_mode: NSRoundingMode,
    pub scale: i16,
    pub raise_on_exactness: bool,
    pub raise_on_overflow: bool,
    pub raise_on_underflow: bool,
    pub raise_on_divide_by_zero: bool,
}

impl NSDecimalNumberHandler {
    pub fn new(rounding_mode: NSRoundingMode, scale: i16) -> Self {
        Self {
            rounding_mode,
            scale,
            raise_on_exactness: false,
            raise_on_overflow: false,
            raise_on_underflow: false,
            raise_on_divide_by_zero: false,
        }
    }

    /// The default handler: plain rounding, NSDecimalNoScale
    /// (32767), raising on overflow, underflow and divide
    /// by zero but not exactness.
    pub fn default_handler() -> Self {
        Self {
            rounding_mode: NSRoundingMode::Plain,
            scale: 32767,
            raise_on_exactness: false,
            raise_on_overflow: true,
            raise_on_underflow: true,
            raise_on_divide_by_zero: true,
        }
    }

    /// Round `decimal` to this handler's scale and mode.
    pub fn round(&self, decimal: &NSDecimal) -> Result<NSDecimal, ValueError> {
        decimal.rounded(self.scale, self.rounding_mode)
    }
}

/// A sorted set of indexes, stored in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NSIndexSet {
    indexes: BTreeSet<u64>,
}

impl NSIndexSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, index: u64) {
        self.indexes.insert(index);
    }

    pub fn remove(&mut self, index: u64) -> bool {
        self.indexes.remove(&index)
    }

    pub fn contains(&self, index: u64) -> bool {
        self.indexes.contains(&index)
    }

    pub fn count(&self) -> usize {
        self.indexes.len()
    }

    pub fn first_index(&self) -> Option<u64> {
        self.indexes.iter().next().copied()
    }

    pub fn last_index(&self) -> Option<u64> {
        self.indexes.iter().next_back().copied()
    }

    /// Insert a half-open range of indexes.
    pub fn add_range(&mut self, start: u64, len: u64) {
        for i in start..start.saturating_add(len) {
            self.indexes.insert(i);
        }
    }

    pub fn intersects(&self, other: &NSIndexSet) -> bool {
        self.indexes.iter().any(|i| other.indexes.contains(i))
    }

    pub fn is_subset_of(&self, other: &NSIndexSet) -> bool {
        self.indexes.iter().all(|i| other.indexes.contains(i))
    }

    pub fn to_vec(&self) -> Vec<u64> {
        self.indexes.iter().copied().collect()
    }
}

/// An ordered set: each value appears once, in insertion order.
#[derive(Debug, Clone, Default)]
pub struct NSOrderedSet<T: Clone + Eq + Hash> {
    items: Vec<T>,
    present: HashSet<T>,
}

impl<T: Clone + Eq + Hash> NSOrderedSet<T> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            present: HashSet::new(),
        }
    }

    pub fn insert(&mut self, item: T) {
        if self.present.insert(item.clone()) {
            self.items.push(item);
        }
    }

    pub fn contains(&self, item: &T) -> bool {
        self.present.contains(item)
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }

    pub fn object_at(&self, index: usize) -> Result<&T, ValueError> {
        self.items
            .get(index)
            .ok_or(ValueError::IndexOutOfBounds(index))
    }

    pub fn index_of(&self, item: &T) -> Option<usize> {
        self.items.iter().position(|i| i == item)
    }

    pub fn remove(&mut self, item: &T) -> bool {
        if self.present.remove(item) {
            self.items.retain(|i| i != item);
            true
        } else {
            false
        }
    }

    pub fn first(&self) -> Option<&T> {
        self.items.first()
    }

    pub fn last(&self) -> Option<&T> {
        self.items.last()
    }
}

/// A set that counts how many times each value was added.
#[derive(Debug, Clone, Default)]
pub struct NSCountedSet<T: Clone + Eq + Hash> {
    counts: HashMap<T, usize>,
}

impl<T: Clone + Eq + Hash> NSCountedSet<T> {
    pub fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    pub fn add(&mut self, item: T) {
        *self.counts.entry(item).or_insert(0) += 1;
    }

    /// Remove one occurrence; returns false when absent.
    pub fn remove(&mut self, item: &T) -> bool {
        match self.counts.get_mut(item) {
            Some(c) if *c > 1 => {
                *c -= 1;
                true
            }
            Some(_) => {
                self.counts.remove(item);
                true
            }
            None => false,
        }
    }

    pub fn count_for(&self, item: &T) -> usize {
        self.counts.get(item).copied().unwrap_or(0)
    }

    /// Total occurrences across all distinct values.
    pub fn count(&self) -> usize {
        self.counts.values().sum()
    }

    pub fn distinct_count(&self) -> usize {
        self.counts.len()
    }
}

/// How a map table holds its keys and values. Weak entries are
/// recorded as policy only: this runtime holds strong references,
/// because zeroing weak references need the ObjC runtime's
/// deallocation hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PointerFunctionsOptions {
    #[default]
    StrongMemory,
    WeakMemory,
}

/// A map with configurable key/value memory policy.
#[derive(Debug, Clone, Default)]
pub struct NSMapTable<K: Clone + Eq + Hash, V: Clone> {
    map: HashMap<K, V>,
    pub key_options: PointerFunctionsOptions,
    pub value_options: PointerFunctionsOptions,
}

impl<K: Clone + Eq + Hash, V: Clone> NSMapTable<K, V> {
    pub fn new(
        key_options: PointerFunctionsOptions,
        value_options: PointerFunctionsOptions,
    ) -> Self {
        Self {
            map: HashMap::new(),
            key_options,
            value_options,
        }
    }

    pub fn set_object(&mut self, key: K, value: V) {
        self.map.insert(key, value);
    }

    pub fn object_for_key(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn remove_object(&mut self, key: &K) -> bool {
        self.map.remove(key).is_some()
    }

    pub fn count(&self) -> usize {
        self.map.len()
    }
}

/// A set with configurable memory policy, same caveat as
/// `NSMapTable`: entries are held strongly here.
#[derive(Debug, Clone, Default)]
pub struct NSHashTable<T: Clone + Eq + Hash> {
    set: HashSet<T>,
    pub options: PointerFunctionsOptions,
}

impl<T: Clone + Eq + Hash> NSHashTable<T> {
    pub fn new(options: PointerFunctionsOptions) -> Self {
        Self {
            set: HashSet::new(),
            options,
        }
    }

    pub fn add(&mut self, item: T) {
        self.set.insert(item);
    }

    pub fn contains(&self, item: &T) -> bool {
        self.set.contains(item)
    }

    pub fn remove(&mut self, item: &T) -> bool {
        self.set.remove(item)
    }

    pub fn count(&self) -> usize {
        self.set.len()
    }
}

/// An array of raw pointers, with nulls. Pointers are opaque
/// addresses; the array never dereferences them.
#[derive(Debug, Clone, Default)]
pub struct NSPointerArray {
    pointers: Vec<Option<u64>>,
}

impl NSPointerArray {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_pointer(&mut self, pointer: Option<u64>) {
        self.pointers.push(pointer);
    }

    pub fn pointer_at(&self, index: usize) -> Result<Option<u64>, ValueError> {
        self.pointers
            .get(index)
            .copied()
            .ok_or(ValueError::IndexOutOfBounds(index))
    }

    pub fn set_pointer_at(&mut self, index: usize, pointer: Option<u64>) -> Result<(), ValueError> {
        let slot = self
            .pointers
            .get_mut(index)
            .ok_or(ValueError::IndexOutOfBounds(index))?;
        *slot = pointer;
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.pointers.len()
    }

    /// Drop null entries, keeping the rest in order.
    pub fn compact(&mut self) {
        self.pointers.retain(|p| p.is_some());
    }
}

/// A boxed value: a point, size, rect, range, integer, double,
/// or bool, carried as one type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NSValue {
    Point(f32, f32),
    Size(f32, f32),
    Rect(f32, f32, f32, f32),
    Range(u64, u64),
    Integer(i64),
    Unsigned(u64),
    Double(f64),
    Bool(bool),
}

impl NSValue {
    pub fn point_value(&self) -> Option<(f32, f32)> {
        match self {
            Self::Point(x, y) => Some((*x, *y)),
            _ => None,
        }
    }

    pub fn size_value(&self) -> Option<(f32, f32)> {
        match self {
            Self::Size(w, h) => Some((*w, *h)),
            _ => None,
        }
    }

    pub fn rect_value(&self) -> Option<(f32, f32, f32, f32)> {
        match self {
            Self::Rect(x, y, w, h) => Some((*x, *y, *w, *h)),
            _ => None,
        }
    }

    pub fn range_value(&self) -> Option<(u64, u64)> {
        match self {
            Self::Range(loc, len) => Some((*loc, *len)),
            _ => None,
        }
    }

    pub fn integer_value(&self) -> Option<i64> {
        match self {
            Self::Integer(i) => Some(*i),
            _ => None,
        }
    }

    pub fn double_value(&self) -> Option<f64> {
        match self {
            Self::Double(d) => Some(*d),
            Self::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn bool_value(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// The null singleton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NSNull;

impl NSNull {
    pub fn null() -> Self {
        Self
    }

    pub fn is_null(&self) -> bool {
        true
    }
}

/// A 128-bit universally unique identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NSUUID {
    pub bytes: [u8; 16],
}

impl NSUUID {
    pub fn from_bytes(bytes: [u8; 16]) -> Self {
        Self { bytes }
    }

    /// Parse "XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX" (either case).
    pub fn from_string(s: &str) -> Result<Self, ValueError> {
        let hex: String = s.chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ValueError::InvalidUUID(s.to_string()));
        }
        let mut bytes = [0u8; 16];
        for i in 0..16 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|_| ValueError::InvalidUUID(s.to_string()))?;
        }
        Ok(Self { bytes })
    }

    /// Uppercase hyphenated form.
    pub fn to_string(&self) -> String {
        let h: Vec<String> = self.bytes.iter().map(|b| format!("{b:02X}")).collect();
        let s = h.concat();
        format!(
            "{}-{}-{}-{}-{}",
            &s[0..8],
            &s[8..12],
            &s[12..16],
            &s[16..20],
            &s[20..32]
        )
    }

    /// A version 4 UUID. The randomness comes from the system
    /// clock and a process-wide counter, so two calls never repeat
    /// in one run; tests should use `from_string` for fixed values.
    pub fn new_v4() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let pid = std::process::id() as u64;
        let mut bytes = [0u8; 16];
        let mix = t ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ pid.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bytes[0..8].copy_from_slice(&mix.to_le_bytes());
        bytes[8..16].copy_from_slice(&(mix ^ t.rotate_left(13)).to_le_bytes());
        bytes[6] = (bytes[6] & 0x0F) | 0x40;
        bytes[8] = (bytes[8] & 0x3F) | 0x80;
        Self { bytes }
    }

    pub fn is_equal(&self, other: &NSUUID) -> bool {
        self.bytes == other.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_exact_arithmetic() {
        let a = NSDecimalNumber::from_string("0.1").unwrap();
        let b = NSDecimalNumber::from_string("0.2").unwrap();
        assert_eq!(a.add(&b).unwrap().to_string(), "0.3");
        assert_eq!(b.subtract(&a).unwrap().to_string(), "0.1");
        assert_eq!(a.multiply(&b).unwrap().to_string(), "0.02");
        assert_eq!(b.divide(&a).unwrap().to_string(), "2");
        assert_eq!(
            NSDecimalNumber::from_string("1.5e3").unwrap().to_string(),
            "1500"
        );
        assert_eq!(
            NSDecimalNumber::from_string("-0.001").unwrap().to_string(),
            "-0.001"
        );
        assert!(NSDecimalNumber::from_string("abc").is_err());
        assert!(NSDecimalNumber::from_string("").is_err());
        assert!(NSDecimalNumber::from_string("1.2.3").is_err());
        // Past 38 digits the sum rounds, it does not overflow.
        let big = NSDecimalNumber::new(i128::MAX, 0);
        assert_eq!(
            big.add(&NSDecimalNumber::one()).unwrap().to_string(),
            "170141183460469231731687303715884105730"
        );
        // Scanning parse stops at junk, honours the locale
        // separator, and rounds past 38 digits.
        assert_eq!(NSDecimalNumber::from_string_scanning("12abc", '.').to_string(), "12");
        assert_eq!(NSDecimalNumber::from_string_scanning("1.2.3", '.').to_string(), "1.2");
        assert_eq!(NSDecimalNumber::from_string_scanning("  -1,5x", ',').to_string(), "-1.5");
        assert_eq!(NSDecimalNumber::from_string_scanning(".5", '.').to_string(), "0.5");
        assert!(NSDecimalNumber::from_string_scanning("abc", '.').is_nan());
        assert_eq!(
            NSDecimalNumber::from_string_scanning("123456789012345678901234567890123456789", '.')
                .to_string(),
            "123456789012345678901234567890123456790"
        );
        // Division keeps 38 significant digits.
        let third = NSDecimalNumber::one()
            .divide(&NSDecimalNumber::from_i64(3))
            .unwrap();
        assert_eq!(third.to_string(), format!("0.{}", "3".repeat(38)));
        let two_thirds = NSDecimalNumber::from_i64(2)
            .divide(&NSDecimalNumber::from_i64(3))
            .unwrap();
        assert_eq!(two_thirds.to_string(), format!("0.{}7", "6".repeat(37)));
        // A sum spanning 60 digits rounds to the big operand.
        let huge = NSDecimalNumber::from_string("1e30").unwrap();
        let tiny = NSDecimalNumber::from_string("1e-30").unwrap();
        assert_eq!(huge.add(&tiny).unwrap().to_string(), format!("1{}", "0".repeat(30)));
        assert_eq!(huge.compare(&tiny), std::cmp::Ordering::Greater);
        assert_eq!(
            NSDecimalNumber::from_string("-2").unwrap().compare(&NSDecimalNumber::from_string("-10").unwrap()),
            std::cmp::Ordering::Greater
        );
        assert_eq!(NSDecimalNumber::from_string("9007199254740993").unwrap().trunc_i128(), 9007199254740993);
        assert_eq!(NSDecimalNumber::from_string("-1.9").unwrap().trunc_i128(), -1);
        assert!(NSDecimalNumber::from_i64(21)
            .multiply(&NSDecimalNumber::from_i64(2))
            .unwrap()
            .to_string()
            == "42");
    }

    #[test]
    fn decimal_compare() {
        let a = NSDecimalNumber::from_string("1.5").unwrap();
        let b = NSDecimalNumber::from_string("1.50").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.compare(&b), std::cmp::Ordering::Equal);
        assert_eq!(
            a.compare(&NSDecimalNumber::from_string("2").unwrap()),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn index_set_ranges_and_subsets() {
        let mut set = NSIndexSet::new();
        set.insert(5);
        set.add_range(10, 3);
        assert_eq!(set.count(), 4);
        assert!(set.contains(11));
        assert_eq!(set.first_index(), Some(5));
        assert_eq!(set.last_index(), Some(12));
        assert_eq!(set.to_vec(), vec![5, 10, 11, 12]);
        let mut other = NSIndexSet::new();
        other.add_range(10, 3);
        assert!(set.intersects(&other));
        assert!(other.is_subset_of(&set));
        assert!(!set.is_subset_of(&other));
        assert!(set.remove(5));
        assert!(!set.remove(5));
    }

    #[test]
    fn ordered_set_keeps_insertion_order_once() {
        let mut set = NSOrderedSet::new();
        set.insert("b".to_string());
        set.insert("a".to_string());
        set.insert("b".to_string());
        assert_eq!(set.count(), 2);
        assert_eq!(set.object_at(0).unwrap(), "b");
        assert_eq!(set.index_of(&"a".to_string()), Some(1));
        assert_eq!(set.first().unwrap(), "b");
        assert_eq!(set.last().unwrap(), "a");
        assert!(set.remove(&"b".to_string()));
        assert_eq!(set.count(), 1);
        assert!(set.object_at(5).is_err());
    }

    #[test]
    fn counted_set_counts_occurrences() {
        let mut set = NSCountedSet::new();
        set.add("x");
        set.add("x");
        set.add("y");
        assert_eq!(set.count_for(&"x"), 2);
        assert_eq!(set.count(), 3);
        assert_eq!(set.distinct_count(), 2);
        assert!(set.remove(&"x"));
        assert_eq!(set.count_for(&"x"), 1);
        assert!(set.remove(&"x"));
        assert_eq!(set.count_for(&"x"), 0);
        assert!(!set.remove(&"x"));
    }

    #[test]
    fn map_and_hash_tables_hold_entries() {
        let mut map = NSMapTable::new(
            PointerFunctionsOptions::StrongMemory,
            PointerFunctionsOptions::WeakMemory,
        );
        map.set_object("k".to_string(), 42);
        assert_eq!(map.object_for_key(&"k".to_string()), Some(&42));
        assert_eq!(map.count(), 1);
        assert!(map.remove_object(&"k".to_string()));
        assert_eq!(map.count(), 0);
        let mut table = NSHashTable::new(PointerFunctionsOptions::StrongMemory);
        table.add(7);
        table.add(7);
        assert_eq!(table.count(), 1);
        assert!(table.contains(&7));
        assert!(table.remove(&7));
        assert!(!table.contains(&7));
    }

    #[test]
    fn pointer_array_compacts_nulls() {
        let mut arr = NSPointerArray::new();
        arr.add_pointer(Some(0x1000));
        arr.add_pointer(None);
        arr.add_pointer(Some(0x2000));
        assert_eq!(arr.count(), 3);
        assert_eq!(arr.pointer_at(1).unwrap(), None);
        arr.set_pointer_at(1, Some(0x3000)).unwrap();
        assert!(arr.set_pointer_at(9, None).is_err());
        arr.set_pointer_at(0, None).unwrap();
        arr.compact();
        assert_eq!(arr.count(), 2);
        assert_eq!(arr.pointer_at(0).unwrap(), Some(0x3000));
    }

    #[test]
    fn values_box_and_unbox() {
        let p = NSValue::Point(1.0, 2.0);
        assert_eq!(p.point_value(), Some((1.0, 2.0)));
        assert!(p.double_value().is_none());
        let d = NSValue::Double(3.5);
        assert_eq!(d.double_value(), Some(3.5));
        let i = NSValue::Integer(21);
        assert_eq!(i.integer_value(), Some(21));
        assert_eq!(i.double_value(), Some(21.0));
        let r = NSValue::Range(3, 4);
        assert_eq!(r.range_value(), Some((3, 4)));
        assert!(NSNull::null().is_null());
    }

    #[test]
    fn decimal_struct_arithmetic_is_exact() {
        let a = NSDecimal::from_string("1.25").unwrap();
        let b = NSDecimal::from_string("2.5").unwrap();
        assert_eq!(a.add(&b).unwrap().to_string(), "3.75");
        assert_eq!(b.subtract(&a).unwrap().to_string(), "1.25");
        assert_eq!(a.multiply(&b).unwrap().to_string(), "3.125");
        assert_eq!(a.compare(&b), std::cmp::Ordering::Less);
        assert_eq!(b.compare(&a), std::cmp::Ordering::Greater);
        assert_eq!(a.compare(&a), std::cmp::Ordering::Equal);
        let neg = NSDecimal::from_string("-1.25").unwrap();
        assert!(neg.negative);
        assert_eq!(neg.add(&a).unwrap(), NSDecimal::zero());
        assert!(NSDecimal::from_string("nope").is_err());
    }

    #[test]
    fn decimal_handler_rounds_by_mode() {
        let v = NSDecimal::from_string("2.5").unwrap();
        let plain = NSDecimalNumberHandler::new(NSRoundingMode::Plain, 0);
        assert_eq!(plain.round(&v).unwrap().to_string(), "3");
        let down = NSDecimalNumberHandler::new(NSRoundingMode::Down, 0);
        assert_eq!(down.round(&v).unwrap().to_string(), "2");
        let up = NSDecimalNumberHandler::new(NSRoundingMode::Up, 0);
        assert_eq!(up.round(&v).unwrap().to_string(), "3");
        // Bankers: half to even, so 2.5 -> 2 and 3.5 -> 4.
        let bankers = NSDecimalNumberHandler::new(NSRoundingMode::Bankers, 0);
        assert_eq!(bankers.round(&v).unwrap().to_string(), "2");
        let three_half = NSDecimal::from_string("3.5").unwrap();
        assert_eq!(bankers.round(&three_half).unwrap().to_string(), "4");
        assert_eq!(plain.round(&three_half).unwrap().to_string(), "4");
        // Scale 2 keeps two fractional digits.
        let pi = NSDecimal::from_string("3.14159").unwrap();
        let scale2 = NSDecimalNumberHandler::new(NSRoundingMode::Plain, 2);
        assert_eq!(scale2.round(&pi).unwrap().to_string(), "3.14");
        let def = NSDecimalNumberHandler::default_handler();
        assert_eq!(def.rounding_mode, NSRoundingMode::Plain);
        assert_eq!(def.scale, 32767);
        assert!(!def.raise_on_exactness);
        assert!(def.raise_on_overflow && def.raise_on_underflow && def.raise_on_divide_by_zero);
    }

    #[test]
    fn uuid_round_trip_and_v4_shape() {
        let s = "6BA7B810-9DAD-11D1-80B4-00C04FD430C8";
        let uuid = NSUUID::from_string(s).unwrap();
        assert_eq!(uuid.to_string(), s);
        assert!(uuid.is_equal(&NSUUID::from_string(s).unwrap()));
        assert!(NSUUID::from_string("not-a-uuid").is_err());
        assert!(NSUUID::from_string("6BA7B810-9DAD-11D1-80B4").is_err());
        let v4 = NSUUID::new_v4();
        assert_eq!(&v4.to_string()[14..15], "4");
        let variant = v4.to_string().chars().nth(19).unwrap();
        assert!(matches!(variant, '8' | '9' | 'A' | 'B'));
        let v4b = NSUUID::new_v4();
        assert_ne!(v4, v4b);
    }
}
