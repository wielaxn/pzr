//! The custom air time a line's text may start with, `${t:3.5}`. spec: data.radio.data.001 G9.

/// The token a text starts with (compared ignoring case) for the edit to apply.
const TOKEN_START: &str = "${t:";
/// Only the lower case token is removed.
const LOWER_TOKEN_START: &str = "${t:";
const TOKEN_END: char = '}';

/// The text and air time after the edit.
#[derive(Debug, Clone, PartialEq)]
pub struct AirTimeEdit {
    pub text: String,
    /// Set only when the number was greater than 0.
    pub custom_air_time: Option<f32>,
    /// The number read when it was 0 or more, else [`NO_AIR_TIME`].
    pub air_time: f32,
}

/// The air time of a line without a (valid) token.
pub const NO_AIR_TIME: f32 = -1.0;

/// G9: edits a line's text. Returns the text unchanged when the trimmed text does not start with the token.
pub fn apply_custom_air_time(text: &str) -> AirTimeEdit {
    let trimmed = text.trim();
    let starts_with_token = trimmed
        .get(..TOKEN_START.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(TOKEN_START));
    if !starts_with_token {
        return unchanged(text);
    }
    let Some(token_at) = text.find(LOWER_TOKEN_START) else {
        return unchanged(trimmed);
    };
    let after = &text[token_at + LOWER_TOKEN_START.len()..];
    let Some(end) = after.find(TOKEN_END) else {
        return unchanged(trimmed);
    };
    let number = parse_air_time(&after[..end]);
    let without_token = format!("{}{}", &text[..token_at], &after[end + 1..]);
    let edited = without_token.trim();
    match number {
        Some(seconds) if seconds >= 0.0 => AirTimeEdit {
            text: format!("[cdt={}]{edited}", float_text(seconds)),
            custom_air_time: (seconds > 0.0).then_some(seconds),
            air_time: seconds,
        },
        _ => AirTimeEdit {
            text: edited.to_owned(),
            custom_air_time: None,
            air_time: NO_AIR_TIME,
        },
    }
}

fn unchanged(text: &str) -> AirTimeEdit {
    AirTimeEdit {
        text: text.to_owned(),
        custom_air_time: None,
        air_time: NO_AIR_TIME,
    }
}

/// A number in Java float syntax, trimmed: a decimal with optional exponent and an optional `f` or `d` suffix.
fn parse_air_time(text: &str) -> Option<f32> {
    let trimmed = text.trim();
    let body = trimmed.trim_end_matches(['f', 'F', 'd', 'D']);
    if body.is_empty()
        || !body.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))
    {
        return None;
    }
    body.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// A float as Java prints it: shortest digits, at least one decimal, an exponent form below 0.001 and from 10^7.
fn float_text(value: f32) -> String {
    let magnitude = value.abs();
    if value == 0.0 || (1e-3..1e7).contains(&magnitude) {
        let text = format!("{value}");
        return if text.contains('.') {
            text
        } else {
            format!("{text}.0")
        };
    }
    let text = format!("{value:e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = if mantissa.contains('.') {
        mantissa.to_owned()
    } else {
        format!("{mantissa}.0")
    };
    format!("{mantissa}E{exponent}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(text: &str) -> (String, Option<f32>) {
        let e = apply_custom_air_time(text);
        (e.text, e.custom_air_time)
    }

    #[test]
    fn measured_forms_of_the_token() {
        assert_eq!(
            edit("${t:3.5} Hello"),
            ("[cdt=3.5]Hello".to_owned(), Some(3.5))
        );
        assert_eq!(edit("${T:2}  upper"), ("${T:2}  upper".to_owned(), None));
        assert_eq!(edit("${t:abc} bad number"), ("bad number".to_owned(), None));
        assert_eq!(edit("${t:-1} negative"), ("negative".to_owned(), None));
        assert_eq!(edit("${t:0} zero"), ("[cdt=0.0]zero".to_owned(), None));
        assert_eq!(edit("x ${t:4} mid"), ("x ${t:4} mid".to_owned(), None));
        assert_eq!(
            edit("${t:4}${t:5} two"),
            ("[cdt=4.0]${t:5} two".to_owned(), Some(4.0))
        );
        assert_eq!(edit("${t: 6 }"), ("[cdt=6.0]".to_owned(), Some(6.0)));
        assert_eq!(edit("${t:3"), ("${t:3".to_owned(), None));
        assert_eq!(edit("plain text  "), ("plain text  ".to_owned(), None));
        assert_eq!(edit("café ${t:2}"), ("café ${t:2}".to_owned(), None));
        assert_eq!(
            edit("${t:0.0001} tiny"),
            ("[cdt=1.0E-4]tiny".to_owned(), Some(0.0001))
        );
    }
}
