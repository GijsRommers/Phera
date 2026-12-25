//! The decimal digits of a double for `%f`, `%e`, `%g` and `number_format`,
//! as PHP's zend_dtoa gives them to php_conv_fp and php_gcvt: the exact
//! value of the double, rounded once to the digits asked for, an exact
//! half to even. Rust's own exact formatting (`{:.N}`, `{:.Ne}`) rounds the
//! same way, so the digits come from it; the tests check them against
//! plain decimal arithmetic on the double's bits.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Notation {
    General,
    Scientific,
}

/// Decimal digits and the number of digits preceding the decimal point,
/// exactly, by decimal arithmetic on the double's bits: the reference the
/// tests hold the formatted digits to.
#[cfg(test)]
fn digits(number: f64) -> (Vec<u8>, i32) {
    let bits = number.abs().to_bits();
    let exponent = ((bits >> 52) & 2047) as i32;
    let mantissa = (bits & ((1u64 << 52) - 1)) | if exponent == 0 { 0 } else { 1u64 << 52 };
    let power = if exponent == 0 {
        -1074
    } else {
        exponent - 1075
    };
    let mut digits = mantissa.to_string().into_bytes();
    digits.reverse();
    for digit in &mut digits {
        *digit -= b'0';
    }
    let factor = if power < 0 { 5 } else { 2 };
    for _ in 0..power.unsigned_abs() {
        let mut carry = 0u16;
        for digit in &mut digits {
            let product = u16::from(*digit) * factor + carry;
            *digit = (product % 10) as u8;
            carry = product / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }
    digits.reverse();
    let point = digits.len() as i32 + power.min(0);
    (digits, point)
}

/// Discard decimal digits only once; an exact halfway value rounds to even.
#[cfg(test)]
fn rounded(mut digits: Vec<u8>, keep: i32, mut point: i32) -> (Vec<u8>, i32) {
    if keep < 0 {
        return (vec![0], 1);
    }
    let keep = keep as usize;
    let next = digits.get(keep).copied().unwrap_or(0);
    let odd = keep
        .checked_sub(1)
        .and_then(|index| digits.get(index))
        .is_some_and(|digit| digit % 2 == 1);
    let up =
        next > 5 || (next == 5 && (odd || digits.iter().skip(keep + 1).any(|digit| *digit != 0)));
    digits.truncate(keep);
    if up {
        let mut carry = true;
        for digit in digits.iter_mut().rev() {
            if *digit == 9 {
                *digit = 0;
            } else {
                *digit += 1;
                carry = false;
                break;
            }
        }
        if carry {
            digits.insert(0, 1);
            point += 1;
        }
    }
    if digits.is_empty() || digits.iter().all(|digit| *digit == 0) {
        return (vec![0], 1);
    }
    (digits, point)
}

/// Rounded decimal digits ready to write, without punctuation.
pub(super) struct FixedDigits {
    digits: Vec<u8>,
    point: i32,
}

impl FixedDigits {
    /// The digits of `number`'s magnitude with `precision` of them after the point.
    pub(super) fn new(number: f64, precision: usize) -> Self {
        let text = format!("{:.*}", precision, number.abs());
        let point = text.find('.').unwrap_or(text.len());
        Self {
            digits: decimal_digits(&text),
            point: i32::try_from(point).unwrap_or(i32::MAX),
        }
    }

    fn at(&self, index: i32) -> u8 {
        b'0' + usize::try_from(index)
            .ok()
            .and_then(|index| self.digits.get(index).copied())
            .unwrap_or(0)
    }

    pub(super) fn whole(&self) -> impl ExactSizeIterator<Item = u8> + '_ {
        (0..self.point.max(1)).map(|index| if self.point > 0 { self.at(index) } else { b'0' })
    }

    pub(super) fn fraction(&self, precision: usize) -> impl ExactSizeIterator<Item = u8> + '_ {
        (0..precision).map(|index| self.at(self.point + index as i32))
    }
}

/// The whole part and the first `places` decimals of a number that is not
/// negative, as two integers: `19.99` with two places is 19 and 99. `None`
/// unless the number is the double nearest to that decimal, as a price or
/// the result of `round()` is; the exact digits then round to it.
pub(super) fn exact_places(number: f64, places: usize) -> Option<(u64, u64)> {
    const POWERS: [f64; 16] = [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
    ];
    let power = *POWERS.get(places)?;
    let scaled = (number * power).round();
    // Below 2^52 the double lies within half a unit of the last place of
    // the decimal it is nearest to. NAN and infinity fail the comparison.
    (scaled < (1u64 << 52) as f64 && scaled / power == number).then(|| {
        let (scaled, power) = (scaled as u64, power as u64);
        (scaled / power, scaled % power)
    })
}

/// The digit values (0 to 9) of formatted text, without its point.
fn decimal_digits(text: &str) -> Vec<u8> {
    text.bytes()
        .filter(u8::is_ascii_digit)
        .map(|digit| digit - b'0')
        .collect()
}

/// The first `count` significant digits of `number`'s magnitude, and how
/// many digits precede the decimal point; zero is `[0]` and 1.
fn significant_digits(number: f64, count: usize) -> (Vec<u8>, i32) {
    let text = format!("{:.*e}", count.saturating_sub(1), number.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = decimal_digits(mantissa);
    if digits.iter().all(|digit| *digit == 0) {
        return (vec![0], 1);
    }
    (digits, exponent.parse::<i32>().unwrap_or(0) + 1)
}

/// Appends `number`'s magnitude with `precision` digits after the point.
/// Fixed formatting suppresses the sign of exact negative zero, like php_fcvt.
pub(super) fn push_fixed(text: &mut Vec<u8>, number: f64, precision: usize) {
    use std::io::Write;
    // Writing into a `Vec` cannot fail.
    let number = number.abs();
    let _ = match exact_places(number, precision) {
        Some((whole, _)) if precision == 0 => write!(text, "{whole}"),
        Some((whole, fraction)) => write!(text, "{whole}.{fraction:0precision$}"),
        None => write!(text, "{number:.precision$}"),
    };
}

/// General formatting switches notation at the same decimal exponent as gcvt.
pub(super) fn significant(number: f64, precision: usize, conversion: u8) -> Vec<u8> {
    let notation = if matches!(conversion, b'g' | b'G' | b'h' | b'H') {
        Notation::General
    } else {
        Notation::Scientific
    };
    let count = if notation == Notation::General {
        precision.max(1)
    } else {
        precision + 1
    };
    let (mut digits, point) = significant_digits(number, count);
    digits.resize(count, 0);
    if notation == Notation::General {
        while digits.len() > 1 && digits.last() == Some(&0) {
            digits.pop();
        }
    }
    let scientific = notation == Notation::Scientific || point > count as i32 || point < -3;
    let mut result = Vec::new();
    if scientific {
        append_scientific(&mut result, &digits, point, conversion, notation);
    } else {
        for index in 0..point.max(1) {
            result.push(
                b'0' + if point <= 0 {
                    0
                } else {
                    digits.get(index as usize).copied().unwrap_or(0)
                },
            );
        }
        if point < digits.len() as i32 {
            result.push(b'.');
            for index in point..digits.len() as i32 {
                result.push(
                    b'0' + if index < 0 {
                        0
                    } else {
                        digits.get(index as usize).copied().unwrap_or(0)
                    },
                );
            }
        }
    }
    result
}

/// General scientific notation retains a fractional zero when only one digit remains.
fn append_scientific(
    result: &mut Vec<u8>,
    digits: &[u8],
    point: i32,
    conversion: u8,
    notation: Notation,
) {
    result.push(b'0' + digits.first().copied().unwrap_or(0));
    if digits.len() > 1 || notation == Notation::General {
        result.push(b'.');
        if digits.len() == 1 {
            result.push(b'0');
        }
        result.extend(digits.iter().skip(1).map(|digit| b'0' + digit));
    }
    result.push(if conversion.is_ascii_uppercase() {
        b'E'
    } else {
        b'e'
    });
    let exponent = point - 1;
    result.push(if exponent < 0 { b'-' } else { b'+' });
    result.extend(exponent.unsigned_abs().to_string().bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `%.{precision}f` of the magnitude, from the exact digits.
    fn reference_fixed(number: f64, precision: usize) -> Vec<u8> {
        let (digits, point) = digits(number);
        let (digits, point) = rounded(digits, point + precision as i32, point);
        let at = |index: i32| {
            b'0' + usize::try_from(index)
                .ok()
                .and_then(|index| digits.get(index).copied())
                .unwrap_or(0)
        };
        let mut text: Vec<u8> = (0..point.max(1))
            .map(|index| if point > 0 { at(index) } else { b'0' })
            .collect();
        if precision > 0 {
            text.push(b'.');
            text.extend((0..precision).map(|index| at(point + index as i32)));
        }
        text
    }

    fn reference_significant(number: f64, count: usize) -> (Vec<u8>, i32) {
        let (digits, point) = digits(number);
        rounded(digits, count as i32, point)
    }

    /// Doubles across the range, with exact halves and the extremes.
    fn samples() -> Vec<f64> {
        let mut samples = vec![
            0.0,
            0.5,
            1.5,
            2.5,
            0.125,
            0.375,
            1.005,
            2.675,
            1e-7,
            0.1,
            0.7,
            1.0 / 3.0,
            123456.789,
            9.995,
            99.5,
            999.5,
            0.05,
            0.15,
            0.25,
            0.35,
            1e15,
            1e16 + 2.0,
            4.35,
            5e-324,
            2.2250738585072014e-308,
            1.7976931348623157e308,
            1e300,
            1e-300,
            f64::from(u32::MAX),
            9007199254740993.0,
            0.000_123_45,
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        for _ in 0..400 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            // Exponents within about 1e-60..1e60, where most numbers live.
            let exponent = 1023 - 200 + (state >> 52) % 400;
            let bits = (exponent << 52) | (state & ((1 << 52) - 1));
            samples.push(f64::from_bits(bits));
        }
        samples
    }

    #[test]
    fn fixed_digits_match_exact_decimal_rounding() {
        for number in samples() {
            for precision in [0, 1, 2, 3, 6, 10, 17, 25, 53] {
                let mut text = Vec::new();
                push_fixed(&mut text, number, precision);
                assert_eq!(
                    text,
                    reference_fixed(number, precision),
                    "{number:e} at {precision}",
                );
                let digits = FixedDigits::new(number, precision);
                let mut text: Vec<u8> = digits.whole().collect();
                if precision > 0 {
                    text.push(b'.');
                    text.extend(digits.fraction(precision));
                }
                assert_eq!(text, reference_fixed(number, precision), "{number:e}");
            }
        }
    }

    #[test]
    fn significant_digits_match_exact_decimal_rounding() {
        for number in samples() {
            for count in [1, 2, 3, 6, 7, 14, 15, 17, 20, 40, 54] {
                let (mut digits, point) = significant_digits(number, count);
                let (mut expected, expected_point) = reference_significant(number, count);
                digits.resize(count, 0);
                expected.resize(count, 0);
                assert_eq!(
                    (digits, point),
                    (expected, expected_point),
                    "{number:e} to {count}"
                );
            }
        }
    }
}
