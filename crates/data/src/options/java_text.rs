//! Number text the way the option files write and read it: doubles in the shortest form with at least one
//! decimal (`1.0`, `0.65`, `1.0E10`), and decimal numbers cut toward zero for whole-number options.
//! spec: data.options.sandbox.001 V1, F8; data.options.server.001 I5.

/// Doubles at or above this size, or below the small limit, are written with an exponent.
const PLAIN_TEXT_LARGEST: f64 = 10_000_000.0;
const PLAIN_TEXT_SMALLEST: f64 = 0.001;

/// A double as the option files write it.
pub fn double_text(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        }
        .to_owned();
    }
    let magnitude = value.abs();
    if (PLAIN_TEXT_SMALLEST..PLAIN_TEXT_LARGEST).contains(&magnitude) {
        return with_decimal_point(format!("{value}"));
    }
    exponent_text(value)
}

fn with_decimal_point(text: String) -> String {
    if text.contains('.') {
        text
    } else {
        format!("{text}.0")
    }
}

fn exponent_text(value: f64) -> String {
    let text = format!("{value:e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    format!("{}E{exponent}", with_decimal_point(mantissa.to_owned()))
}

/// A decimal number (a point or an exponent is allowed), or nothing when the text is not one. Blanks around the
/// number are ignored; names such as `inf` or `nan` are not numbers here.
pub fn parse_decimal(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let starts_like_number = trimmed
        .trim_start_matches(['+', '-'])
        .starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if !starts_like_number {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A whole number from decimal text, cut toward zero (`4.9` is 4, `-4.9` is -4).
pub fn parse_whole(text: &str) -> Option<i64> {
    let value = parse_decimal(text)?;
    Some(value.trunc() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_are_written_with_a_decimal_and_exponents_when_large() {
        assert_eq!(double_text(1.0), "1.0");
        assert_eq!(double_text(0.65), "0.65");
        assert_eq!(double_text(-0.5), "-0.5");
        assert_eq!(double_text(216.0), "216.0");
        assert_eq!(double_text(2_147_483_647.0), "2.147483647E9");
        assert_eq!(double_text(1.0e10), "1.0E10");
        assert_eq!(double_text(0.0001), "1.0E-4");
        assert_eq!(double_text(0.0), "0.0");
    }

    #[test]
    fn whole_numbers_are_cut_toward_zero() {
        assert_eq!(parse_whole("4.9"), Some(4));
        assert_eq!(parse_whole("-4.9"), Some(-4));
        assert_eq!(parse_whole("1e3"), Some(1000));
        assert_eq!(parse_whole("abc"), None);
        assert_eq!(parse_whole("inf"), None);
        assert_eq!(parse_whole(""), None);
    }
}
