//! The chance lists of the hair definitions: `text:number;text:number;...`. spec: data.hair.styles.001 C2, C4.

use pz_core::rng::WorldRng;

/// The percentages a list is drawn from.
const PERCENT_TOTAL: i64 = 100;
/// The entry that takes the rest of the percentages, and the one that means "none".
const RANDOM_TEXT: &str = "random";
const NULL_TEXT: &str = "null";

/// Why a chance list cannot be read (C2: this breaks the reading of the whole table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChanceError {
    /// An entry without a colon.
    NoColon(String),
    /// An entry whose number is not a number.
    NotANumber(String),
}

/// One entry: the text to use and its percentage (whole number).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chance {
    pub text: String,
    pub percent: i64,
}

/// What a draw from a list gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drawn<'a> {
    /// `null` in any case: the empty name.
    Nothing,
    /// `random`: draw again from the valid candidates.
    Random,
    /// The text as written.
    Text(&'a str),
}

/// C2: a list of chances; `None` for a missing or whitespace-only text ("no entry").
pub fn parse_chances(text: &str) -> Result<Option<Vec<Chance>>, ChanceError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let mut parts: Vec<&str> = text.split(';').collect();
    while parts.last().is_some_and(|part| part.is_empty()) {
        parts.pop();
    }
    parts
        .into_iter()
        .map(parse_chance)
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn parse_chance(part: &str) -> Result<Chance, ChanceError> {
    let (text, number) = part
        .split_once(':')
        .ok_or_else(|| ChanceError::NoColon(part.to_owned()))?;
    let percent = number
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| ChanceError::NotANumber(part.to_owned()))?;
    Ok(Chance {
        text: text.to_owned(),
        percent: percent.trunc() as i64,
    })
}

/// C4: draws one entry: a whole number from 0 to 99 and the first entry whose running total is above it. When the
/// percentages add up to less than 100, a `random` entry takes the rest.
pub fn draw_from<'c>(chances: &'c [Chance], rng: &mut WorldRng) -> Drawn<'c> {
    let number = rng.below(PERCENT_TOTAL as u64) as i64;
    let mut running_total = 0;
    for chance in chances {
        running_total += chance.percent;
        if running_total > number {
            return classify(&chance.text);
        }
    }
    Drawn::Random
}

fn classify(text: &str) -> Drawn<'_> {
    if text.eq_ignore_ascii_case(NULL_TEXT) {
        Drawn::Nothing
    } else if text == RANDOM_TEXT {
        Drawn::Random
    } else {
        Drawn::Text(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chances(text: &str) -> Vec<Chance> {
        parse_chances(text).unwrap().unwrap()
    }

    #[test]
    fn a_list_is_read_entry_by_entry_and_blank_text_is_no_entry() {
        assert_eq!(
            chances("A:20;B:10"),
            [
                Chance {
                    text: "A".into(),
                    percent: 20
                },
                Chance {
                    text: "B".into(),
                    percent: 10
                }
            ]
        );
        assert_eq!(chances("0.1,0.2,0.3:40")[0].text, "0.1,0.2,0.3");
        assert_eq!(chances("A:5;").len(), 1);
        assert_eq!(chances("A:12.9")[0].percent, 12);
        assert_eq!(parse_chances(""), Ok(None));
        assert_eq!(parse_chances("  \t"), Ok(None));
    }

    #[test]
    fn a_missing_colon_or_a_bad_number_is_an_error() {
        assert_eq!(parse_chances("A"), Err(ChanceError::NoColon("A".into())));
        assert_eq!(
            parse_chances("A:x"),
            Err(ChanceError::NotANumber("A:x".into()))
        );
        assert_eq!(
            parse_chances("A:10;;B:5"),
            Err(ChanceError::NoColon(String::new()))
        );
        assert_eq!(
            parse_chances("A:NaN"),
            Err(ChanceError::NotANumber("A:NaN".into()))
        );
    }

    fn shares(list: &[Chance], draws: usize) -> (usize, usize, usize, usize) {
        let mut rng = WorldRng::from_seed(11);
        let (mut a, mut nothing, mut random, mut b) = (0, 0, 0, 0);
        for _ in 0..draws {
            match draw_from(list, &mut rng) {
                Drawn::Text("A") => a += 1,
                Drawn::Text(_) => b += 1,
                Drawn::Nothing => nothing += 1,
                Drawn::Random => random += 1,
            }
        }
        (a, nothing, random, b)
    }

    #[test]
    fn the_rest_of_the_hundred_percent_is_random() {
        let (a, nothing, random, _) = shares(&chances("A:20;NULL:10"), 10_000);
        assert!((1850..2150).contains(&a), "{a}");
        assert!((850..1150).contains(&nothing), "{nothing}");
        assert!((6650..7350).contains(&random), "{random}");
    }

    #[test]
    fn totals_above_a_hundred_cut_later_entries_short() {
        let (a, _, random, b) = shares(&chances("A:70;B:50"), 10_000);
        assert!((6700..7300).contains(&a), "{a}");
        assert!((2700..3300).contains(&b), "{b}");
        assert_eq!(random, 0);
    }
}
