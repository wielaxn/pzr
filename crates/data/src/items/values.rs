//! Converting one item entry's value text by the kind of its key.
//!
//! spec: data.items.parse.001 rules I1 to I8. A conversion that fails removes the whole item; the caller decides
//! that. Every function here takes the value already trimmed.

/// Namespace given to an identifier written without one (rule I7).
pub const DEFAULT_NAMESPACE: &str = "base";

/// Separator of list elements (rule I6).
const LIST_SEPARATOR: char = ';';

/// Separator between an identifier's namespace and its name (rule I7).
const NAMESPACE_SEPARATOR: char = ':';

/// Rule I2: `true` in any case is true; anything else is false and never an error.
pub fn read_boolean(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

/// Rule I3: optional sign, decimal digits (leading zeros allowed), fitting a signed 32-bit integer.
pub fn read_integer(value: &str) -> Option<i32> {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

/// Rule I4: a 32-bit float by the platform's decimal rules: optional sign, digits with optional fraction and
/// exponent, an optional `f`/`F`/`d`/`D` suffix, hexadecimal floating point with a `p` exponent, `NaN` and
/// `Infinity`. Values too large for a float become infinite.
pub fn read_number(value: &str) -> Option<f32> {
    let (negative, unsigned) = split_sign(value);
    let magnitude = match unsigned {
        "NaN" => Some(f32::NAN),
        "Infinity" => Some(f32::INFINITY),
        _ => {
            let body = strip_type_suffix(unsigned);
            read_hex_float(body).or_else(|| read_decimal_float(body))
        }
    }?;
    Some(if negative { -magnitude } else { magnitude })
}

fn split_sign(value: &str) -> (bool, &str) {
    match value.as_bytes().first() {
        Some(b'-') => (true, &value[1..]),
        Some(b'+') => (false, &value[1..]),
        _ => (false, value),
    }
}

fn strip_type_suffix(value: &str) -> &str {
    value.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(value)
}

/// Decimal digits with an optional single `.` and an optional exponent; at least one digit before the exponent.
fn read_decimal_float(body: &str) -> Option<f32> {
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    let digit_count = mantissa.bytes().filter(u8::is_ascii_digit).count();
    let dots = mantissa.bytes().filter(|&b| b == b'.').count();
    let mantissa_ok = digit_count > 0 && dots <= 1 && digit_count + dots == mantissa.len();
    let exponent_ok = exponent.is_none_or(|e| {
        let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
    });
    if !(mantissa_ok && exponent_ok) {
        return None;
    }
    // The standard parser rounds correctly to the nearest float and gives infinity on overflow.
    body.parse().ok()
}

/// Hexadecimal floating point: `0x` or `0X`, hex digits with an optional `.`, then a binary exponent `p` or `P`
/// (required). `0x1p3` is 8.
fn read_hex_float(body: &str) -> Option<f32> {
    let hex = body
        .strip_prefix("0x")
        .or_else(|| body.strip_prefix("0X"))?;
    let at = hex.find(['p', 'P'])?;
    let (digits, exponent_text) = (&hex[..at], &hex[at + 1..]);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let exponent = read_integer(exponent_text)?;
    let mut significand = 0f64;
    for c in whole.chars().chain(fraction.chars()) {
        significand = significand * 16.0 + f64::from(c.to_digit(16)?);
    }
    if significand == 0.0 {
        return Some(0.0);
    }
    let fraction_bits = 4 * i32::try_from(fraction.len()).ok()?;
    // Through f64: exact for every hex form of up to 13 digits, which covers any value written as a float.
    Some((significand * 2f64.powi(exponent.saturating_sub(fraction_bits))) as f32)
}

/// Rule I6: elements separated by `;`, each trimmed. An empty element in the middle, or a wholly empty value,
/// is an error; a single trailing `;` is allowed.
pub fn read_list(value: &str) -> Option<Vec<&str>> {
    let without_last = value.strip_suffix(LIST_SEPARATOR).unwrap_or(value);
    let elements: Vec<&str> = without_last
        .split(LIST_SEPARATOR)
        .map(crate::script::trim_script)
        .collect();
    if elements.iter().any(|e| e.is_empty()) {
        return None;
    }
    Some(elements)
}

/// Rule I7: an identifier is lowercased and given the `base` namespace when it has none
/// (`HasMetal`, `BASE:HASMETAL` and `base:hasmetal` are the same identifier).
pub fn normalise_identifier(element: &str) -> String {
    let lower = element.to_lowercase();
    if lower.contains(NAMESPACE_SEPARATOR) {
        lower
    } else {
        format!("{DEFAULT_NAMESPACE}{NAMESPACE_SEPARATOR}{lower}")
    }
}

/// Rule I7 for a whole list: each element normalised, duplicates removed, first occurrence kept.
pub fn read_identifier_set(value: &str) -> Option<Vec<String>> {
    let mut set: Vec<String> = Vec::new();
    for element in read_list(value)? {
        let id = normalise_identifier(element);
        if !set.contains(&id) {
            set.push(id);
        }
    }
    Some(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_is_true_only_for_true_in_any_case() {
        assert!(read_boolean("TRUE") && read_boolean("true") && read_boolean("True"));
        for other in ["1", "yes", "", "abc", "tru"] {
            assert!(!read_boolean(other), "{other}");
        }
    }

    #[test]
    fn integer_accepts_sign_and_leading_zeros() {
        assert_eq!(read_integer("009"), Some(9));
        assert_eq!(read_integer("-12"), Some(-12));
        assert_eq!(read_integer("+3"), Some(3));
        assert_eq!(read_integer("2147483647"), Some(i32::MAX));
    }

    #[test]
    fn integer_rejects_everything_else() {
        for bad in [
            "5.7",
            "1e2",
            "0x10",
            "5.0",
            "abc",
            "",
            "2147483648",
            "1 2",
            "+",
            "-",
            "true",
        ] {
            assert_eq!(read_integer(bad), None, "{bad}");
        }
    }

    #[test]
    fn number_follows_platform_decimal_rules() {
        assert_eq!(read_number(".5"), Some(0.5));
        assert_eq!(read_number("1e2"), Some(100.0));
        assert_eq!(read_number("+3"), Some(3.0));
        assert_eq!(read_number("1."), Some(1.0));
        assert_eq!(read_number("2.5f"), Some(2.5));
        assert_eq!(read_number("-4D"), Some(-4.0));
        assert_eq!(read_number("0x1p3"), Some(8.0));
        assert_eq!(read_number("0x1.8p1"), Some(3.0));
        assert_eq!(read_number("0x0p99999"), Some(0.0));
        assert_eq!(read_number("1e40"), Some(f32::INFINITY));
        assert_eq!(read_number("-Infinity"), Some(f32::NEG_INFINITY));
        assert!(read_number("NaN").is_some_and(f32::is_nan));
    }

    #[test]
    fn number_is_rounded_to_a_32_bit_float() {
        let shown = f64::from(read_number("0.1234567890123").unwrap());
        assert_eq!(shown, 0.12345679104328156);
        assert_eq!(f64::from(read_number("0.2").unwrap()), 0.20000000298023224);
    }

    #[test]
    fn number_rejects_malformed_text() {
        for bad in [
            "abc", "1 2", "3e", "1_000", "1.5.2", "", "0x10", "inf", "nan", "infinity", ".", "e5",
            "true",
        ] {
            assert_eq!(read_number(bad), None, "{bad}");
        }
    }

    #[test]
    fn list_tolerates_one_trailing_separator_only() {
        assert_eq!(read_list("a; b ;c"), Some(vec!["a", "b", "c"]));
        assert_eq!(read_list("a;"), Some(vec!["a"]));
        assert_eq!(read_list("a;;b"), None);
        assert_eq!(read_list(""), None);
        assert_eq!(read_list("a;;"), None);
    }

    #[test]
    fn identifiers_are_lowercased_namespaced_and_deduplicated() {
        assert_eq!(
            read_identifier_set("HasMetal;BASE:HASMETAL;base:hasmetal;mod:Thing"),
            Some(vec!["base:hasmetal".to_owned(), "mod:thing".to_owned()])
        );
    }
}
