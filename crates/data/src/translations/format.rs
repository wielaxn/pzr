//! Text formatting for `getText` arguments: the part of the Java format-string language that translation texts
//! and mods use, and the game's fallback when a format fails. spec: data.translations.001 X1 to X5.
//!
//! Every argument arrives as text. Conversions other than `s`, `S`, `b`, `B`, `h`, `H`, `n` and `%` need a number
//! or character, so they fail for text arguments.

/// How a format failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatFailure {
    /// A needed argument is missing.
    MissingArgument,
    /// Any other problem: a bad specifier, or a conversion that does not take text.
    Other,
}

/// The conversion letters the format language knows.
const KNOWN_CONVERSIONS: &str = "bBhHsScCdoxXeEfgGaAtT%n";
const FLAG_CHARACTERS: &str = "-#+ 0,(<";
/// Flags a general conversion (`s`, `b`, `h`) accepts.
const GENERAL_FLAGS: &str = "-#<";

struct Specifier {
    index: Option<usize>,
    flags: String,
    width: Option<usize>,
    precision: Option<usize>,
    conversion: char,
}

/// Formats `text` with the arguments, the way the Java format language does.
pub fn java_format(text: &str, args: &[String]) -> Result<String, FormatFailure> {
    let pieces = parse(text)?;
    let mut out = String::new();
    let mut next_ordinary = 0;
    let mut last_used: Option<usize> = None;
    for piece in pieces {
        match piece {
            Piece::Literal(literal) => out.push_str(&literal),
            Piece::Spec(spec) => out.push_str(&run_specifier(
                &spec,
                args,
                &mut next_ordinary,
                &mut last_used,
            )?),
        }
    }
    Ok(out)
}

enum Piece {
    Literal(String),
    Spec(Specifier),
}

fn parse(text: &str) -> Result<Vec<Piece>, FormatFailure> {
    let chars: Vec<char> = text.chars().collect();
    let mut pieces = Vec::new();
    let mut literal = String::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] != '%' {
            literal.push(chars[at]);
            at += 1;
            continue;
        }
        if !literal.is_empty() {
            pieces.push(Piece::Literal(std::mem::take(&mut literal)));
        }
        let (spec, next) = parse_specifier(&chars, at + 1)?;
        check_flags(&spec)?;
        pieces.push(Piece::Spec(spec));
        at = next;
    }
    if !literal.is_empty() {
        pieces.push(Piece::Literal(literal));
    }
    Ok(pieces)
}

fn parse_specifier(chars: &[char], start: usize) -> Result<(Specifier, usize), FormatFailure> {
    let mut at = start;
    let index = parse_index(chars, &mut at)?;
    let mut flags = String::new();
    while at < chars.len() && FLAG_CHARACTERS.contains(chars[at]) {
        flags.push(chars[at]);
        at += 1;
    }
    let width = read_digits(chars, &mut at);
    let precision = if chars.get(at) == Some(&'.') {
        at += 1;
        Some(read_digits(chars, &mut at).ok_or(FormatFailure::Other)?)
    } else {
        None
    };
    let conversion = *chars.get(at).ok_or(FormatFailure::Other)?;
    if !KNOWN_CONVERSIONS.contains(conversion) {
        return Err(FormatFailure::Other);
    }
    let spec = Specifier {
        index,
        flags,
        width,
        precision,
        conversion,
    };
    Ok((spec, at + 1))
}

/// `n$` before the flags: the one-based argument index.
fn parse_index(chars: &[char], at: &mut usize) -> Result<Option<usize>, FormatFailure> {
    let mut look = *at;
    let digits = read_digits(chars, &mut look);
    match (digits, chars.get(look)) {
        (Some(number), Some('$')) => {
            *at = look + 1;
            if number == 0 {
                return Err(FormatFailure::Other);
            }
            Ok(Some(number))
        }
        _ => Ok(None),
    }
}

fn read_digits(chars: &[char], at: &mut usize) -> Option<usize> {
    let start = *at;
    while *at < chars.len() && chars[*at].is_ascii_digit() {
        *at += 1;
    }
    if *at == start {
        return None;
    }
    chars[start..*at].iter().collect::<String>().parse().ok()
}

/// Flag combinations the language refuses for the conversions that take text, found before anything is printed.
fn check_flags(spec: &Specifier) -> Result<(), FormatFailure> {
    let general = "sSbBhH".contains(spec.conversion);
    if general {
        if spec.flags.chars().any(|f| !GENERAL_FLAGS.contains(f)) {
            return Err(FormatFailure::Other);
        }
        if spec.flags.contains('#') {
            return Err(FormatFailure::Other);
        }
    }
    if spec.flags.contains('-') && spec.width.is_none() && spec.conversion != 'n' {
        return Err(FormatFailure::Other);
    }
    if spec.conversion == 'n'
        && (!spec.flags.is_empty() || spec.width.is_some() || spec.precision.is_some())
    {
        return Err(FormatFailure::Other);
    }
    Ok(())
}

fn run_specifier(
    spec: &Specifier,
    args: &[String],
    next_ordinary: &mut usize,
    last_used: &mut Option<usize>,
) -> Result<String, FormatFailure> {
    match spec.conversion {
        '%' => return Ok(pad("%".to_owned(), spec)),
        'n' => return Ok("\n".to_owned()),
        _ => {}
    }
    let slot = argument_slot(spec, next_ordinary, last_used)?;
    let argument = args.get(slot).ok_or(FormatFailure::MissingArgument)?;
    let shown = match spec.conversion {
        's' => argument.clone(),
        'S' => argument.to_uppercase(),
        'b' | 'B' => "true".to_owned(),
        'h' | 'H' => format!(
            "{:x}",
            crate::translations::json::java_string_hash(argument) as u32
        ),
        _ => return Err(FormatFailure::Other),
    };
    let shown = if spec.conversion == 'B' || spec.conversion == 'H' {
        shown.to_uppercase()
    } else {
        shown
    };
    Ok(pad(cut_to_precision(shown, spec), spec))
}

fn argument_slot(
    spec: &Specifier,
    next_ordinary: &mut usize,
    last_used: &mut Option<usize>,
) -> Result<usize, FormatFailure> {
    let slot = if spec.flags.contains('<') {
        (*last_used).ok_or(FormatFailure::Other)?
    } else if let Some(index) = spec.index {
        index - 1
    } else {
        let slot = *next_ordinary;
        *next_ordinary += 1;
        slot
    };
    *last_used = Some(slot);
    Ok(slot)
}

fn cut_to_precision(text: String, spec: &Specifier) -> String {
    match spec.precision {
        Some(limit) => text.chars().take(limit).collect(),
        None => text,
    }
}

fn pad(text: String, spec: &Specifier) -> String {
    let Some(width) = spec.width else {
        return text;
    };
    let length = text.chars().count();
    if length >= width {
        return text;
    }
    let fill = " ".repeat(width - length);
    if spec.flags.contains('-') {
        format!("{text}{fill}")
    } else {
        format!("{fill}{text}")
    }
}

/// X4: the text a failed format is tried again as. Every `%` not followed by `d`, `s` or `.` is doubled, then
/// every `%%` followed by digits becomes `%` digits `$s`.
fn edited_for_retry(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut doubled = String::new();
    for (at, &c) in chars.iter().enumerate() {
        doubled.push(c);
        let keeps_single = matches!(chars.get(at + 1), Some('d' | 's' | '.'));
        if c == '%' && !keeps_single {
            doubled.push('%');
        }
    }
    digits_after_double_percent(&doubled)
}

fn digits_after_double_percent(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let digits_follow = chars.get(at + 2).is_some_and(char::is_ascii_digit);
        if chars[at] == '%' && chars.get(at + 1) == Some(&'%') && digits_follow {
            out.push('%');
            at += 2;
            while at < chars.len() && chars[at].is_ascii_digit() {
                out.push(chars[at]);
                at += 1;
            }
            out.push_str("$s");
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

/// X4: formats, and when that fails returns the text as it was (a missing argument) or retries once after the
/// edits above (any other failure).
pub fn format_with_fallback(text: &str, args: &[String]) -> String {
    match java_format(text, args) {
        Ok(done) => done,
        Err(FormatFailure::MissingArgument) => text.to_owned(),
        Err(FormatFailure::Other) => {
            java_format(&edited_for_retry(text), args).unwrap_or_else(|_| text.to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn positions_repeat_and_reorder() {
        assert_eq!(
            format_with_fallback("%2$s then %1$s", &args(&["a", "b"])),
            "b then a"
        );
        assert_eq!(
            format_with_fallback("%1$s %1$s %2$s", &args(&["a", "b"])),
            "a a b"
        );
        assert_eq!(
            format_with_fallback("%s and %s", &args(&["a", "b"])),
            "a and b"
        );
        assert_eq!(
            format_with_fallback("50%% of %1$s", &args(&["7"])),
            "50% of 7"
        );
    }

    #[test]
    fn a_missing_argument_leaves_the_text_untouched() {
        assert_eq!(format_with_fallback("50%% of %1$s", &[]), "50%% of %1$s");
        assert_eq!(
            format_with_fallback("%s and %s", &args(&["a"])),
            "%s and %s"
        );
        assert_eq!(format_with_fallback("100%% sure", &[]), "100% sure");
    }

    #[test]
    fn other_failures_are_retried_with_edits_then_given_up() {
        assert_eq!(format_with_fallback("100% sure", &[]), "100% sure");
        assert_eq!(
            format_with_fallback("50% off %1$s", &args(&["7"])),
            "50% off 7$s"
        );
        assert_eq!(format_with_fallback("n=%d", &args(&["5"])), "n=%d");
        assert_eq!(format_with_fallback("%.2f", &args(&["2.5"])), "%.2f");
        assert_eq!(format_with_fallback("x%0y", &args(&["a"])), "x%0y");
        assert_eq!(format_with_fallback("ends with %", &[]), "ends with %");
        assert_eq!(format_with_fallback("x%1$s0y", &args(&["a"])), "xa0y");
    }

    #[test]
    fn extra_arguments_and_braces_are_harmless() {
        assert_eq!(
            format_with_fallback("a=%1$s b=%2$s", &args(&["x", "y", "z"])),
            "a=x b=y"
        );
        assert_eq!(
            format_with_fallback("{0} {} {1}", &args(&["a", "b"])),
            "{0} {} {1}"
        );
    }

    #[test]
    fn width_precision_and_upper_case_work_for_text() {
        assert_eq!(
            java_format("[%5s][%-5s][%.2s][%S]", &args(&["ab", "cd", "efg", "hi"])),
            Ok("[   ab][cd   ][ef][HI]".to_owned())
        );
    }
}
