//! Exact IEEE 754 binary64 decimal rounding and grouping mirroring JavaScript's
//! `Intl.NumberFormat(locale, { maximumSignificantDigits: 17 })`, `Number.prototype.toFixed`,
//! `Number.prototype.toPrecision`, and `String(number)` decimal-place counting.
//!
//! No external ICU or bigint crate is used; all exact integer arithmetic operates on small
//! base-2^32 unsigned big integers sized for IEEE 754 binary64 exponents (`-1074..=971`).

use std::cmp::Ordering;
use std::fmt::Write as _;

use super::Locale;

/// Little-endian base-2^32 unsigned integer with no trailing zero limbs (`0` is empty).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct BigUint(Vec<u32>);

impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl BigUint {
    fn from_u64(value: u64) -> Self {
        if value == 0 {
            Self(Vec::new())
        } else if value <= u64::from(u32::MAX) {
            Self(vec![value as u32])
        } else {
            Self(vec![value as u32, (value >> 32) as u32])
        }
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn bit_len(&self) -> usize {
        let Some(&top) = self.0.last() else {
            return 0;
        };
        (self.0.len() - 1) * 32 + (32 - top.leading_zeros() as usize)
    }

    fn mul_u32(&mut self, factor: u32) {
        if factor == 0 {
            self.0.clear();
            return;
        }
        if factor == 1 || self.is_zero() {
            return;
        }
        let mut carry = 0u64;
        for limb in &mut self.0 {
            let prod = u64::from(*limb) * u64::from(factor) + carry;
            *limb = prod as u32;
            carry = prod >> 32;
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
    }

    fn mul_pow5(&mut self, mut exp: u32) {
        // 5^13 = 1_220_703_125 is the largest power of 5 fitting in u32.
        const POW5_13: u32 = 1_220_703_125;
        while exp >= 13 {
            self.mul_u32(POW5_13);
            exp -= 13;
        }
        if exp > 0 {
            self.mul_u32(5u32.pow(exp));
        }
    }

    fn shl_assign(&mut self, bits: u32) {
        if self.is_zero() || bits == 0 {
            return;
        }
        let word_shift = (bits / 32) as usize;
        let bit_shift = bits % 32;
        if bit_shift > 0 {
            let mut carry = 0u32;
            for limb in &mut self.0 {
                let next_carry = *limb >> (32 - bit_shift);
                *limb = (*limb << bit_shift) | carry;
                carry = next_carry;
            }
            if carry > 0 {
                self.0.push(carry);
            }
        }
        if word_shift > 0 {
            self.0.splice(0..0, std::iter::repeat_n(0u32, word_shift));
        }
    }

    fn shr_assign(&mut self, bits: u32) {
        if self.is_zero() || bits == 0 {
            return;
        }
        let word_shift = (bits / 32) as usize;
        if word_shift >= self.0.len() {
            self.0.clear();
            return;
        }
        if word_shift > 0 {
            self.0.drain(0..word_shift);
        }
        let bit_shift = bits % 32;
        if bit_shift > 0 {
            let mut carry = 0u32;
            for limb in self.0.iter_mut().rev() {
                let next_carry = *limb << (32 - bit_shift);
                *limb = (*limb >> bit_shift) | carry;
                carry = next_carry;
            }
            self.trim();
        }
    }

    fn add_pow2(&mut self, bit: u32) {
        let word = (bit / 32) as usize;
        let mask = 1u32 << (bit % 32);
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        let mut carry = u64::from(mask);
        for limb in &mut self.0[word..] {
            let sum = u64::from(*limb) + carry;
            *limb = sum as u32;
            carry = sum >> 32;
            if carry == 0 {
                break;
            }
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
        self.trim();
    }

    fn sub_assign(&mut self, rhs: &Self) {
        debug_assert!(*self >= *rhs);
        let mut borrow = 0i64;
        for (i, limb) in self.0.iter_mut().enumerate() {
            let rhs_limb = rhs.0.get(i).copied().map_or(0, i64::from);
            let diff = i64::from(*limb) - rhs_limb - borrow;
            if diff < 0 {
                *limb = (diff + (1i64 << 32)) as u32;
                borrow = 1;
            } else {
                *limb = diff as u32;
                borrow = 0;
            }
        }
        debug_assert_eq!(borrow, 0);
        self.trim();
    }

    fn div_rem_u32(&mut self, divisor: u32) -> u32 {
        let mut rem = 0u64;
        let div = u64::from(divisor);
        for limb in self.0.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*limb);
            *limb = (cur / div) as u32;
            rem = cur % div;
        }
        self.trim();
        rem as u32
    }

    /// Computes `(a / b, a % b)` when the quotient is guaranteed to fit in `u64`.
    fn div_rem_u64(mut a: Self, b: &Self) -> (u64, Self) {
        debug_assert!(!b.is_zero());
        if a < *b {
            return (0, a);
        }
        let shift = (a.bit_len() - b.bit_len()) as u32;
        debug_assert!(shift < 64);
        let mut shifted_b = b.clone();
        shifted_b.shl_assign(shift);
        let mut q = 0u64;
        for bit in (0..=shift).rev() {
            if a >= shifted_b {
                a.sub_assign(&shifted_b);
                q |= 1u64 << bit;
            }
            if bit > 0 {
                shifted_b.shr_assign(1);
            }
        }
        (q, a)
    }

    fn to_decimal_string(&self) -> String {
        if self.is_zero() {
            return String::from("0");
        }
        const BASE: u32 = 1_000_000_000;
        let mut tmp = self.clone();
        let mut chunks = Vec::new();
        while !tmp.is_zero() {
            chunks.push(tmp.div_rem_u32(BASE));
        }
        let mut out = String::with_capacity(chunks.len() * 9);
        if let Some((&top, rest)) = chunks.split_last() {
            let _ = write!(out, "{top}");
            for &chunk in rest.iter().rev() {
                let _ = write!(out, "{chunk:09}");
            }
        }
        out
    }
}

/// Decomposes a finite positive `f64` into `(sig, exp2)` such that `abs_x == sig * 2^exp2` exactly.
fn decompose_positive(abs_x: f64) -> (u64, i32) {
    debug_assert!(abs_x.is_finite() && abs_x > 0.0);
    let bits = abs_x.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let raw_mant = bits & 0x000f_ffff_ffff_ffff;
    if raw_exp == 0 {
        (raw_mant, 1 - 1023 - 52)
    } else {
        ((1u64 << 52) | raw_mant, raw_exp - 1023 - 52)
    }
}

/// Exact comparison of `sig * 2^exp2` against `10^k`.
fn compare_abs_with_pow10(sig: u64, exp2: i32, k: i32) -> Ordering {
    let mut lhs = BigUint::from_u64(sig);
    let mut rhs = BigUint::from_u64(1);
    let diff2 = exp2 - k;
    if diff2 >= 0 {
        lhs.shl_assign(diff2 as u32);
    } else {
        rhs.shl_assign((-diff2) as u32);
    }
    if k >= 0 {
        rhs.mul_pow5(k as u32);
    } else {
        lhs.mul_pow5((-k) as u32);
    }
    lhs.cmp(&rhs)
}

/// Equivalent to JavaScript `Number(x.toFixed(places))` for `places <= 100`.
///
/// Follows ECMA-262 §21.1.3.3 (`Number.prototype.toFixed`): operates on the exact
/// IEEE 754 binary64 value, breaks halfway ties away from zero, normalizes `-0.0`
/// to `+0.0`, and preserves `x` verbatim when `|x| >= 1e21` or `!x.is_finite()`.
pub(super) fn to_fixed_number(x: f64, places: usize) -> f64 {
    debug_assert!(places <= 100);
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return 0.0;
    }
    let neg = x.is_sign_negative();
    let abs_x = x.abs();
    if abs_x >= 1e21 {
        return x;
    }

    let (sig, exp2) = decompose_positive(abs_x);
    let k = exp2 + places as i32;
    if k >= 0 {
        // `abs_x * 10^places` is already an exact integer, so formatting and re-parsing yields `x`.
        return x;
    }

    let s = (-k) as u32;
    let mut num = BigUint::from_u64(sig);
    num.mul_pow5(places as u32);
    // `(num + 2^(s - 1)) >> s == 0` iff `num < 2^(s - 1)`, which holds whenever `bit_len <= s - 1`.
    if num.bit_len() <= (s - 1) as usize {
        return if neg { -0.0 } else { 0.0 };
    }
    num.add_pow2(s - 1);
    num.shr_assign(s);

    let digits = num.to_decimal_string();
    let formatted = if neg {
        format!("-{digits}e-{places}")
    } else {
        format!("{digits}e-{places}")
    };
    formatted.parse::<f64>().unwrap_or(x)
}

/// Equivalent to JavaScript `Number(x.toPrecision(precision))` for `1 <= precision <= 18`.
///
/// Follows ECMA-262 §21.1.3.5 (`Number.prototype.toPrecision`): operates on the exact
/// IEEE 754 binary64 value, breaks halfway ties toward the larger magnitude / exponent,
/// and normalizes `-0.0` to `+0.0`.
pub(super) fn to_precision_number(x: f64, precision: usize) -> f64 {
    debug_assert!((1..=18).contains(&precision));
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return 0.0;
    }
    let neg = x.is_sign_negative();
    let abs_x = x.abs();
    let (sig, exp2) = decompose_positive(abs_x);

    let mut e = abs_x.log10().floor() as i32;
    while compare_abs_with_pow10(sig, exp2, e) == Ordering::Less {
        e -= 1;
    }
    while compare_abs_with_pow10(sig, exp2, e + 1) != Ordering::Less {
        e += 1;
    }

    let scale = (precision as i32) - 1 - e;
    let mut a = BigUint::from_u64(sig);
    let mut b = BigUint::from_u64(1);
    let p2 = exp2 + scale;
    if p2 >= 0 {
        a.shl_assign(p2 as u32);
    } else {
        b.shl_assign((-p2) as u32);
    }
    if scale >= 0 {
        a.mul_pow5(scale as u32);
    } else {
        b.mul_pow5((-scale) as u32);
    }

    let (q, mut rem) = BigUint::div_rem_u64(a, &b);
    rem.shl_assign(1);
    let pow10_p = 10u64.pow(precision as u32);
    let mut n = if rem >= b { q + 1 } else { q };
    if n == pow10_p {
        n = pow10_p / 10;
        e += 1;
    }

    let exp10 = e - (precision as i32 - 1);
    let formatted = if neg {
        format!("-{n}e{exp10}")
    } else {
        format!("{n}e{exp10}")
    };
    formatted.parse::<f64>().unwrap_or(x)
}

/// Shortest round-trip decimal decomposition of a finite non-negative `f64` as `(digits, exp10)`
/// where `abs_x == digits * 10^exp10` and `digits` has no trailing zeros (except `"0"` with `exp10 == 0`).
///
/// Follows IEEE 754-2019 / ECMA-262 §6.1.6.1.20 (`Number::toString`): minimal significant digits
/// that round-trip to the exact binary64 value, with half-to-even tie-breaking.
fn shortest_decimal(abs_x: f64) -> (String, i32) {
    debug_assert!(abs_x.is_finite() && abs_x >= 0.0);
    if abs_x == 0.0 {
        return (String::from("0"), 0);
    }
    let sci = format!("{abs_x:e}");
    let (mantissa, exp_str) = sci
        .split_once('e')
        .expect("Rust {:e} always contains an 'e' exponent separator");
    let exp: i32 = exp_str.parse().expect("valid exponent from {:e}");
    if let Some((int_part, frac_part)) = mantissa.split_once('.') {
        let mut digits = String::with_capacity(int_part.len() + frac_part.len());
        digits.push_str(int_part);
        digits.push_str(frac_part);
        (digits, exp - frac_part.len() as i32)
    } else {
        (mantissa.to_owned(), exp)
    }
}

/// Counts the decimal places in JavaScript's `String(value)` representation (e.g., `1.5e-7` has `8`).
pub(super) fn decimals(value: f64) -> usize {
    if !value.is_finite() || value == 0.0 {
        return 0;
    }
    let (_, exp10) = shortest_decimal(value.abs());
    (-exp10).max(0) as usize
}

/// Subtracts two figures while stripping IEEE 754 binary noise using the inputs' decimal precision.
///
/// Mirrors `subtract` in `byok-sdk`: an exact decimal difference has at most `max(decimals(a), decimals(b))`
/// decimal places; above 100 places (JavaScript's `toFixed` limit), returns the unrounded difference.
pub(super) fn subtract(current: f64, previous: f64) -> f64 {
    let difference = current - previous;
    let places = decimals(current).max(decimals(previous));
    if places > 100 {
        difference
    } else {
        to_fixed_number(difference, places)
    }
}

/// Formats an `f64` identically to `new Intl.NumberFormat(locale, { maximumSignificantDigits: 17 }).format(value)`
/// for `en`, `zh-Hans`, and `zh-Hant`.
///
/// Follows ECMA-402 `Intl.NumberFormat` and CLDR decimal rules for `en`, `zh-Hans`, and `zh-Hant`:
/// - Shortest round-trip decimal digits (at most 17 significant digits for IEEE 754 binary64, so no truncation occurs).
/// - Fixed-point expansion without scientific notation, even for extreme magnitudes (`5e-324` through `f64::MAX`).
/// - 3-digit grouping with `,` and decimal point `.` in all three locales.
/// - Non-finite symbols: `∞` / `-∞`, and `NaN` (`en`, `zh-Hans`) or `非數值` (`zh-Hant`).
pub fn format_number(value: f64, locale: Locale) -> String {
    if value.is_nan() {
        return match locale {
            Locale::En | Locale::ZhHans => String::from("NaN"),
            Locale::ZhHant => String::from("非數值"),
        };
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            String::from("-∞")
        } else {
            String::from("∞")
        };
    }

    let neg = value.is_sign_negative();
    let (digits, exp10) = shortest_decimal(value.abs());

    let (int_part, frac_part) = if exp10 >= 0 {
        let mut int_part = String::with_capacity(digits.len() + exp10 as usize);
        int_part.push_str(&digits);
        for _ in 0..exp10 {
            int_part.push('0');
        }
        (int_part, String::new())
    } else {
        let split = digits.len() as i32 + exp10;
        if split > 0 {
            let split = split as usize;
            (digits[..split].to_owned(), digits[split..].to_owned())
        } else {
            let leading_zeros = (-split) as usize;
            let mut frac = String::with_capacity(leading_zeros + digits.len());
            for _ in 0..leading_zeros {
                frac.push('0');
            }
            frac.push_str(&digits);
            (String::from("0"), frac)
        }
    };

    let group_commas = int_part.len().saturating_sub(1) / 3;
    let extra = usize::from(neg)
        + group_commas
        + if frac_part.is_empty() {
            0
        } else {
            1 + frac_part.len()
        };
    let mut out = String::with_capacity(int_part.len() + extra);
    if neg {
        out.push('-');
    }
    for (idx, ch) in int_part.bytes().enumerate() {
        if idx > 0 && (int_part.len() - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch as char);
    }
    if !frac_part.is_empty() {
        out.push('.');
        out.push_str(&frac_part);
    }
    out
}
