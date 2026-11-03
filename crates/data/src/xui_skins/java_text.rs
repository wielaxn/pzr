//! Numbers as the platform prints them (spec xui-skins.md K14 and the golden's colour texts): the shortest digits
//! that read back, at least one digit after the point, and scientific notation below 0.001 and from 10 million.

/// Below this magnitude the platform switches to scientific notation.
const DECIMAL_MIN: f64 = 1e-3;
/// From this magnitude the platform switches to scientific notation.
const DECIMAL_MAX: f64 = 1e7;

/// `1.0`, `0.7882353`, `1.0E-4` for a 32-bit float.
pub fn float_text(value: f32) -> String {
    if let Some(special) = special_text(f64::from(value)) {
        return special;
    }
    layout(&format!("{value:e}"), f64::from(value))
}

/// `150.0`, `0.35`, `1.0E7` for a 64-bit float.
pub fn double_text(value: f64) -> String {
    if let Some(special) = special_text(value) {
        return special;
    }
    layout(&format!("{value:e}"), value)
}

fn special_text(value: f64) -> Option<String> {
    if value.is_nan() {
        return Some("NaN".to_owned());
    }
    if value.is_infinite() {
        let sign = if value < 0.0 { "-" } else { "" };
        return Some(format!("{sign}Infinity"));
    }
    if value == 0.0 {
        let sign = if value.is_sign_negative() { "-" } else { "" };
        return Some(format!("{sign}0.0"));
    }
    None
}

/// Lays out the shortest digits (`scientific` is Rust's `1.2345e-5` form) the way the platform does.
fn layout(scientific: &str, value: f64) -> String {
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let negative = mantissa.starts_with('-');
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let sign = if negative { "-" } else { "" };
    let magnitude = value.abs();
    if (DECIMAL_MIN..DECIMAL_MAX).contains(&magnitude) {
        format!("{sign}{}", decimal_layout(&digits, exponent))
    } else {
        format!("{sign}{}", scientific_layout(&digits, exponent))
    }
}

fn decimal_layout(digits: &str, exponent: i32) -> String {
    if exponent >= 0 {
        let whole_len = usize::try_from(exponent).unwrap_or(0) + 1;
        let padded = format!("{digits:0<whole_len$}");
        let (whole, fraction) = padded.split_at(whole_len);
        let fraction = if fraction.is_empty() { "0" } else { fraction };
        format!("{whole}.{fraction}")
    } else {
        let zeros = "0".repeat(usize::try_from(-exponent - 1).unwrap_or(0));
        format!("0.{zeros}{digits}")
    }
}

fn scientific_layout(digits: &str, exponent: i32) -> String {
    let (first, rest) = digits.split_at(1);
    let rest = if rest.is_empty() { "0" } else { rest };
    format!("{first}.{rest}E{exponent}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_print_with_a_digit_after_the_point() {
        assert_eq!(float_text(1.0), "1.0");
        assert_eq!(float_text(0.0), "0.0");
        assert_eq!(float_text(0.1), "0.1");
        assert_eq!(float_text(201.0 / 255.0), "0.7882353");
        assert_eq!(float_text(0.05490196), "0.05490196");
        assert_eq!(float_text(-0.5), "-0.5");
        assert_eq!(float_text(1234.5), "1234.5");
    }

    #[test]
    fn doubles_print_the_shortest_text_that_reads_back() {
        assert_eq!(double_text(150.0), "150.0");
        assert_eq!(double_text(-1.0), "-1.0");
        assert_eq!(double_text(0.35), "0.35");
        assert_eq!(double_text(1234567.0), "1234567.0");
    }

    #[test]
    fn extreme_magnitudes_use_scientific_notation() {
        assert_eq!(double_text(1e7), "1.0E7");
        assert_eq!(double_text(1.5e-4), "1.5E-4");
        assert_eq!(float_text(0.001), "0.001");
        assert_eq!(float_text(0.0009), "9.0E-4");
    }

    #[test]
    fn special_values_use_the_platform_words() {
        assert_eq!(float_text(f32::NAN), "NaN");
        assert_eq!(double_text(f64::NEG_INFINITY), "-Infinity");
        assert_eq!(double_text(-0.0), "-0.0");
    }
}
