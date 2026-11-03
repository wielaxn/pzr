//! Values computed from sandbox options. spec: data.options.sandbox.001 D1 to D5, D7.

use pz_core::WorldRng;

use super::SandboxOptions;
use crate::options::option::OptionValue;

/// Day lengths for `DayLength` 1 to 4, in minutes (D1).
const SHORT_DAY_MINUTES: [i64; 4] = [15, 30, 60, 90];
/// From `DayLength` 5 up, the day is `(value - DAY_LENGTH_HOURS_OFFSET)` hours (D1).
const DAY_LENGTH_HOURS_OFFSET: i64 = 3;
const MINUTES_PER_HOUR: i64 = 60;
/// Compost hours for `CompostTime` 1 to 8 (D2).
const COMPOST_HOURS: [i64; 8] = [168, 336, 504, 672, 1008, 1344, 1680, 2016];
/// Endurance regeneration for `EndRegen` 1 to 5 (D3).
const ENDURANCE_REGEN: [f64; 5] = [1.8, 1.3, 1.0, 0.7, 0.4];
/// Stats decrease for `StatsDecrease` 1 to 5 (D3).
const STATS_DECREASE: [f64; 5] = [2.0, 1.6, 1.0, 0.8, 0.65];
/// The first year of the game; `StartYear` n starts in `FIRST_YEAR + n - 1` (D4).
pub const FIRST_YEAR: i64 = 1993;
/// The start hour of the day for `StartTime` 1 to 9 (D4).
const START_HOURS: [i64; 9] = [7, 9, 12, 14, 17, 21, 0, 2, 5];
/// The answer for "never" in the shutoff modes (D5).
pub const NEVER_DAYS: i64 = 2_147_483_647;

/// A shutoff mode of water, electricity or alarm decay (D5): a range of days drawn uniformly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutoffKind {
    Water,
    Electricity,
    AlarmDecay,
}

impl SandboxOptions {
    fn whole(&self, name: &str) -> Option<i64> {
        match self.options().value(name)? {
            OptionValue::Whole(n) => Some(*n),
            _ => None,
        }
    }

    /// D1: the length of a game day in real minutes.
    pub fn day_length_minutes(&self) -> Option<i64> {
        self.whole("DayLength").map(day_length_minutes_for)
    }

    /// D2: hours before compost is ready.
    pub fn compost_hours(&self) -> Option<i64> {
        pick(&COMPOST_HOURS, self.whole("CompostTime")?)
    }

    /// D3: endurance regeneration multiplier.
    pub fn endurance_regen_multiplier(&self) -> Option<f64> {
        pick(&ENDURANCE_REGEN, self.whole("EndRegen")?)
    }

    /// D3: stats decrease multiplier.
    pub fn stats_decrease_multiplier(&self) -> Option<f64> {
        pick(&STATS_DECREASE, self.whole("StatsDecrease")?)
    }

    /// D4: the calendar year the game starts in.
    pub fn start_year(&self) -> Option<i64> {
        Some(FIRST_YEAR + self.whole("StartYear")? - 1)
    }

    /// D4: the hour of day the game starts at.
    pub fn start_hour(&self) -> Option<i64> {
        pick(&START_HOURS, self.whole("StartTime")?)
    }

    /// D7: whether an item type is in the comma separated list of an option (`LootItemRemovalList`,
    /// `WorldItemRemovalList`); all white space is removed first.
    pub fn removal_list_contains(&self, option: &str, item: &str) -> bool {
        let Some(OptionValue::Text(list)) = self.options().value(option) else {
            return false;
        };
        let squeezed: String = list.chars().filter(|c| !c.is_whitespace()).collect();
        squeezed.split(',').any(|entry| entry == item)
    }
}

/// D1.
pub fn day_length_minutes_for(value: i64) -> i64 {
    match usize::try_from(value - 1)
        .ok()
        .and_then(|i| SHORT_DAY_MINUTES.get(i))
    {
        Some(minutes) => *minutes,
        None => (value - DAY_LENGTH_HOURS_OFFSET) * MINUTES_PER_HOUR,
    }
}

fn pick<T: Copy>(table: &[T], one_based: i64) -> Option<T> {
    let index = usize::try_from(one_based.checked_sub(1)?).ok()?;
    table.get(index).copied()
}

/// D5: the inclusive range of days a mode draws from, `Some((NEVER, NEVER))` for never, and `None` for the
/// "don't shut off" modes (water and electricity answer -1, alarm decay 0).
pub fn shutoff_range(kind: ShutoffKind, mode: i64) -> Option<(i64, i64)> {
    let low_end = match kind {
        ShutoffKind::Electricity => 14,
        _ => 0,
    };
    match (kind, mode) {
        (_, 2) => Some((low_end, 29)),
        (_, 3) => Some((low_end, 59)),
        (_, 4) => Some((low_end, 179)),
        (_, 5) => Some((low_end, 359)),
        (_, 6) => Some((low_end, 1799)),
        (ShutoffKind::AlarmDecay, _) => None,
        (_, 7) => Some((60, 179)),
        (_, 8) => Some((180, 359)),
        (_, 9) => Some((NEVER_DAYS, NEVER_DAYS)),
        _ => None,
    }
}

/// D5: the number of days until the shutoff, drawn uniformly from the mode's range; -1 (water, electricity) or 0
/// (alarm decay) when the mode has no range.
pub fn random_shutoff_days(kind: ShutoffKind, mode: i64, rng: &mut WorldRng) -> i64 {
    let fallback = if kind == ShutoffKind::AlarmDecay {
        0
    } else {
        -1
    };
    let Some((low, high)) = shutoff_range(kind, mode) else {
        return fallback;
    };
    rng.int_in_range(low, high).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_length_follows_the_two_regimes() {
        assert_eq!(day_length_minutes_for(1), 15);
        assert_eq!(day_length_minutes_for(4), 90);
        assert_eq!(day_length_minutes_for(5), 120);
        assert_eq!(day_length_minutes_for(27), 1440);
    }

    #[test]
    fn removal_list_ignores_white_space() {
        let mut o = SandboxOptions::new();
        o.set_text("LootItemRemovalList", "Base.A, Base.B ,Base.C")
            .unwrap();
        for item in ["Base.A", "Base.B", "Base.C"] {
            assert!(o.removal_list_contains("LootItemRemovalList", item));
        }
        assert!(!o.removal_list_contains("LootItemRemovalList", "Base.D"));
    }

    #[test]
    fn shutoff_draws_stay_inside_the_mode_range() {
        let mut rng = WorldRng::from_seed(7);
        for (kind, mode, low, high) in [
            (ShutoffKind::Water, 2, 0, 29),
            (ShutoffKind::Electricity, 3, 14, 59),
            (ShutoffKind::Water, 7, 60, 179),
            (ShutoffKind::AlarmDecay, 4, 0, 179),
        ] {
            for _ in 0..200 {
                let days = random_shutoff_days(kind, mode, &mut rng);
                assert!((low..=high).contains(&days), "{kind:?} {mode}: {days}");
            }
        }
        assert_eq!(
            random_shutoff_days(ShutoffKind::Water, 9, &mut rng),
            NEVER_DAYS
        );
        assert_eq!(random_shutoff_days(ShutoffKind::Water, 1, &mut rng), -1);
        assert_eq!(random_shutoff_days(ShutoffKind::AlarmDecay, 1, &mut rng), 0);
    }
}
