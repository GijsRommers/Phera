//! Translate Ruby-syntax constructs whose meaning differs in PCRE2.
//! Only runs on a pattern-cache miss.
use std::borrow::Cow;

pub(super) fn translate(pattern: &str) -> Result<Cow<'_, str>, &'static str> {
    let mut output = String::new();
    let mut copied = 0;
    let mut class = false;
    let mut chars = pattern.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        let rest = &pattern[index..];
        let (width, replacement) = match ch {
            '\\' => match chars.next() {
                Some((_, 'h')) => (2, r"\p{ASCII_Hex_Digit}"),
                Some((_, 'H')) => (2, r"\P{ASCII_Hex_Digit}"),
                Some((_, 'v')) => (2, r"\x0b"),
                Some((_, 'V')) => (2, "V"),
                Some((_, 'Q')) => (2, "Q"),
                Some((_, 'N')) => (2, "N"),
                Some((_, 'C')) if rest.len() == 2 => return Err("end pattern at control"),
                Some((_, 'C')) if !rest.starts_with(r"\C-") => {
                    return Err("invalid control-code syntax");
                }
                Some((_, 'C')) => (3, r"\c"),
                _ => continue,
            },
            '[' => {
                class = true;
                continue;
            }
            ']' => {
                class = false;
                continue;
            }
            _ if class => continue,
            '(' if rest.starts_with("(?P<")
                || rest.starts_with("(?s:")
                || rest.starts_with("(?s)") =>
            {
                return Err("undefined group option");
            }
            '(' if rest.starts_with("(?m:") || rest.starts_with("(?m)") => (3, "(?s"),
            '(' if rest.starts_with("(?-m:") || rest.starts_with("(?-m)") => (4, "(?-s"),
            '*' | '+' | '?'
                if rest.starts_with("**") || rest.starts_with("+*") || rest.starts_with("?*") =>
            {
                (2, "*")
            }
            '{' => {
                // Oniguruma accepts reversed intervals and swaps their bounds.
                let lower = rest[1..].trim_start_matches(|c: char| c.is_ascii_digit());
                let Some(upper) = lower.strip_prefix(',') else {
                    continue;
                };
                let after = upper.trim_start_matches(|c: char| c.is_ascii_digit());
                if !after.starts_with('}') {
                    continue;
                }
                let lower = &rest[1..rest.len() - lower.len()];
                let upper = &upper[..upper.len() - after.len()];
                let (Ok(min), Ok(max)) = (lower.parse::<u32>(), upper.parse::<u32>()) else {
                    continue;
                };
                if min <= max {
                    continue;
                }
                output.push_str(&pattern[copied..index]);
                output.push('{');
                output.push_str(upper);
                output.push(',');
                output.push_str(lower);
                output.push('}');
                copied = index + lower.len() + upper.len() + 3;
                while chars.next_if(|(i, _)| *i < copied).is_some() {}
                continue;
            }
            _ => continue,
        };
        output.push_str(&pattern[copied..index]);
        output.push_str(replacement);
        copied = index + width;
        while chars.next_if(|(i, _)| *i < copied).is_some() {}
    }
    if copied == 0 {
        return Ok(Cow::Borrowed(pattern));
    }
    output.push_str(&pattern[copied..]);
    Ok(Cow::Owned(output))
}
