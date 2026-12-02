//! Converting one value for its specifier, and padding it to the width.

use phera_extension_api::value::{float_repr, push_integer, to_float, to_int};
use phera_extension_api::{NativeEnv, NativeError, Value};

use super::super::{decimal, reserve};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Alignment {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Always,
    NegativeOnly,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PrecisionSource {
    Implicit,
    Explicit,
}

#[derive(Clone, Copy)]
pub(super) struct Specifier {
    pub(super) padding: u8,
    pub(super) left: Alignment,
    pub(super) sign: Sign,
    pub(super) width: usize,
    pub(super) precision: Option<i64>,
    pub(super) explicit: PrecisionSource,
    pub(super) conversion: u8,
}

impl Specifier {
    /// Writes the text of `value` for this conversion into `text` (empty
    /// on entry) and says whether it still needs padding to the width.
    /// Characters, percent signs and non-finite floats bypass PHP field
    /// padding: those go straight to `result`.
    pub(super) fn convert(
        &self,
        context: &mut dyn NativeEnv,
        value: &Value,
        name: &str,
        (result, text): (&mut Vec<u8>, &mut Vec<u8>),
    ) -> Result<bool, NativeError> {
        let conversion = self.conversion;
        match conversion {
            b'd' => {
                let number = to_int(value, context.diagnostics())?;
                if self.sign == Sign::Always && number >= 0 {
                    text.push(b'+');
                }
                push_integer(text, number);
            }
            b'u' | b'b' | b'o' | b'x' | b'X' => {
                let number = to_int(value, context.diagnostics())? as u64;
                push_unsigned(text, number, conversion);
            }
            b'c' => {
                result.push(to_int(value, context.diagnostics())? as u8);
                return Ok(false);
            }
            b'%' => {
                result.push(b'%');
                return Ok(false);
            }
            b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'h' | b'H' => {
                return self.convert_float(context, value, name, (result, text));
            }
            0 => return Err(NativeError::value_error("Unknown format specifier \"")),
            _ => {
                return Err(NativeError::value_error(format!(
                    "Unknown format specifier \"{}\"",
                    char::from(conversion)
                )));
            }
        }
        Ok(true)
    }

    pub(super) fn append_string(
        &self,
        result: &mut Vec<u8>,
        bytes: &[u8],
    ) -> Result<(), NativeError> {
        let length = if self.explicit == PrecisionSource::Explicit {
            bytes.len().min(self.precision.unwrap_or(0) as usize)
        } else {
            bytes.len()
        };
        self.append(result, &bytes[..length])
    }

    /// Numeric zero padding follows the sign; left-aligned decimal integers use spaces.
    pub(super) fn append(&self, result: &mut Vec<u8>, mut text: &[u8]) -> Result<(), NativeError> {
        let Self {
            explicit,
            conversion,
            left,
            mut padding,
            width,
            ..
        } = *self;
        if explicit == PrecisionSource::Explicit && matches!(conversion, b'b' | b'o' | b'x' | b'X')
        {
            text = &[];
        }
        if left == Alignment::Left && padding == b'0' && matches!(conversion, b'd' | b'u') {
            padding = b' ';
        }
        let count = width.saturating_sub(text.len());
        reserve(result, text.len().saturating_add(count))?;
        if left == Alignment::Right
            && padding == b'0'
            && matches!(
                conversion,
                b'd' | b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'h' | b'H'
            )
            && text.first().is_some_and(|byte| matches!(byte, b'-' | b'+'))
        {
            result.push(text[0]);
            text = &text[1..];
        }
        if left == Alignment::Right {
            result.resize(result.len() + count, padding);
        }
        result.extend_from_slice(text);
        if left == Alignment::Left {
            result.resize(result.len() + count, padding);
        }
        Ok(())
    }

    /// PHP preserves negative zero for general formats and caps requested precision.
    fn format_finite_float(&self, number: f64, precision: i64, text: &mut Vec<u8>) {
        let Self {
            conversion, sign, ..
        } = *self;
        if number < 0.0
            || (number == 0.0
                && number.is_sign_negative()
                && matches!(conversion, b'g' | b'G' | b'h' | b'H'))
        {
            text.push(b'-');
        } else if sign == Sign::Always {
            text.push(b'+');
        }
        if precision == -1 {
            text.extend_from_slice(float_repr(number.abs()).as_bytes());
        } else if matches!(conversion, b'f' | b'F') {
            decimal::push_fixed(text, number, precision as usize);
        } else {
            text.extend(decimal::significant(number, precision as usize, conversion));
        }
    }

    /// Non-finite floats bypass padding, but still emit precision notices first.
    fn convert_float(
        &self,
        context: &mut dyn NativeEnv,
        value: &Value,
        name: &str,
        (result, text): (&mut Vec<u8>, &mut Vec<u8>),
    ) -> Result<bool, NativeError> {
        let precision = self.precision;
        let number = to_float(value, context.diagnostics())?;
        let mut precision = precision.unwrap_or(6);
        if precision > 53 {
            context.notice(format!("{name}(): Requested precision of {precision} digits was truncated to PHP maximum of 53 digits"));
            precision = 53;
        }
        if !number.is_finite() {
            result.extend_from_slice(if number.is_nan() {
                b"NaN"
            } else if number < 0.0 {
                b"-INF"
            } else {
                b"INF"
            });
            return Ok(false);
        }
        self.format_finite_float(number, precision, text);
        Ok(true)
    }
}

/// `%u`, `%b`, `%o`, `%x` and `%X` of the integer's 64 bits, unsigned.
fn push_unsigned(text: &mut Vec<u8>, number: u64, conversion: u8) {
    if conversion == b'u' {
        let mut digits = [0u8; 20];
        let mut at = digits.len();
        let mut rest = number;
        loop {
            at -= 1;
            digits[at] = b'0' + (rest % 10) as u8;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        text.extend_from_slice(&digits[at..]);
        return;
    }
    let (shift, alphabet): (u32, &[u8; 16]) = match conversion {
        b'b' => (1, b"0123456789abcdef"),
        b'o' => (3, b"0123456789abcdef"),
        b'X' => (4, b"0123456789ABCDEF"),
        _ => (4, b"0123456789abcdef"),
    };
    let mask = (1u64 << shift) - 1;
    let mut digits = [0u8; 64];
    let mut at = digits.len();
    let mut rest = number;
    loop {
        at -= 1;
        digits[at] = alphabet[(rest & mask) as usize];
        rest >>= shift;
        if rest == 0 {
            break;
        }
    }
    text.extend_from_slice(&digits[at..]);
}
