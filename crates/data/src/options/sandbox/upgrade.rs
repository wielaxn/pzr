//! Old files hold values of older meanings; reading them moves a few values up. spec: data.options.sandbox.001 F5.

use crate::options::java_text::{parse_decimal, parse_whole};

const DAY_LENGTH: &str = "DayLength";
const CAR_SPAWN_RATE: &str = "CarSpawnRate";
const RECENTLY_SURVIVOR_VEHICLES: &str = "RecentlySurvivorVehicles";

/// Files below this version used the old day length scale.
const DAY_LENGTH_FIXED_IN: i64 = 3;
const CAR_SPAWN_RATE_FIXED_IN: i64 = 4;
const SURVIVOR_VEHICLES_FIXED_IN: i64 = 5;

/// The old day length choices 8 and 9 and what they became.
const OLD_DAY_LENGTH_8: f64 = 8.0;
const NEW_DAY_LENGTH_FOR_8: i64 = 14;
const OLD_DAY_LENGTH_9: f64 = 9.0;
const NEW_DAY_LENGTH_FOR_9: i64 = 26;

/// F5: the text of a value read from a file of the given version, upgraded when the option name matches.
pub fn upgrade_value(version: i64, name: &str, text: &str) -> String {
    let Some(number) = parse_decimal(text) else {
        return text.to_owned();
    };
    match name {
        DAY_LENGTH if version < DAY_LENGTH_FIXED_IN => upgrade_day_length(number, text),
        CAR_SPAWN_RATE if version < CAR_SPAWN_RATE_FIXED_IN => {
            moved_up_when_above(number, 1.0, text)
        }
        RECENTLY_SURVIVOR_VEHICLES if version < SURVIVOR_VEHICLES_FIXED_IN => {
            moved_up_when_above(number, 0.0, text)
        }
        _ => text.to_owned(),
    }
}

fn upgrade_day_length(number: f64, text: &str) -> String {
    if number == OLD_DAY_LENGTH_8 {
        NEW_DAY_LENGTH_FOR_8.to_string()
    } else if number == OLD_DAY_LENGTH_9 {
        NEW_DAY_LENGTH_FOR_9.to_string()
    } else {
        text.to_owned()
    }
}

fn moved_up_when_above(number: f64, threshold: f64, text: &str) -> String {
    if number > threshold {
        let whole = parse_whole(text).unwrap_or(number as i64);
        (whole + 1).to_string()
    } else {
        text.to_owned()
    }
}

/// F5: the version a file states: a number cut toward zero, anything else 0.
pub fn version_from_text(text: &str) -> i64 {
    parse_whole(text).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_values_move_up_only_below_the_fixing_version() {
        assert_eq!(upgrade_value(2, "DayLength", "8.0"), "14");
        assert_eq!(upgrade_value(1, "DayLength", "9"), "26");
        assert_eq!(upgrade_value(3, "DayLength", "8"), "8");
        assert_eq!(upgrade_value(2, "DayLength", "5"), "5");
        assert_eq!(upgrade_value(0, "CarSpawnRate", "3.0"), "4");
        assert_eq!(upgrade_value(0, "CarSpawnRate", "1"), "1");
        assert_eq!(upgrade_value(4, "CarSpawnRate", "3"), "3");
        assert_eq!(upgrade_value(4, "RecentlySurvivorVehicles", "2"), "3");
        assert_eq!(upgrade_value(5, "RecentlySurvivorVehicles", "2"), "2");
        assert_eq!(upgrade_value(0, "CarSpawnRate", "abc"), "abc");
    }

    #[test]
    fn versions_read_as_whole_numbers_or_zero() {
        assert_eq!(version_from_text("6.0"), 6);
        assert_eq!(version_from_text("abc"), 0);
    }
}
