//! How much fluid a new fluid container holds (spec item-derived-properties.md C5b): the range the amount is
//! drawn from, and the draw.

use pz_core::WorldRng;
use pz_data::items::{Component, read_number};

/// C5b: the keys that set the initial amount as fractions of the capacity.
const INITIAL_PERCENT_KEY: &str = "InitialPercent";
const INITIAL_PERCENT_MIN_KEY: &str = "InitialPercentMin";
const INITIAL_PERCENT_MAX_KEY: &str = "InitialPercentMax";
/// C5b: unset bounds.
const DEFAULT_MIN_FRACTION: f32 = 0.0;
const DEFAULT_MAX_FRACTION: f32 = 1.0;

/// C5b: the range a new instance's initial fluid amount is drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InitialAmountRange {
    pub min: f32,
    pub max: f32,
}

impl InitialAmountRange {
    /// One draw, uniform between the bounds; equal bounds give exactly that amount. Randomness comes from the
    /// world's generator (docs/design/time-and-determinism.md).
    pub fn draw(self, rng: &mut WorldRng) -> f32 {
        if self.min == self.max {
            return self.min;
        }
        self.min + (self.max - self.min) * rng.unit_f64() as f32
    }
}

/// C5b: `InitialPercent` sets both bounds; `InitialPercentMin` and `InitialPercentMax` one each (unset: 0 and
/// 1); bounds in the wrong order are swapped and each limited to 0..1; with none of the keys the amount is the
/// capacity.
pub fn initial_amount_range(container: &Component) -> InitialAmountRange {
    let capacity = container.fluid_container_settings().capacity;
    let fraction = |key: &str| container.setting(key).and_then(read_number);
    let both = fraction(INITIAL_PERCENT_KEY);
    let (min, max) = (
        fraction(INITIAL_PERCENT_MIN_KEY),
        fraction(INITIAL_PERCENT_MAX_KEY),
    );
    if both.is_none() && min.is_none() && max.is_none() {
        return InitialAmountRange {
            min: capacity,
            max: capacity,
        };
    }
    let low = both.or(min).unwrap_or(DEFAULT_MIN_FRACTION).clamp(0.0, 1.0);
    let high = both.or(max).unwrap_or(DEFAULT_MAX_FRACTION).clamp(0.0, 1.0);
    let (low, high) = if low <= high {
        (low, high)
    } else {
        (high, low)
    };
    InitialAmountRange {
        min: low * capacity,
        max: high * capacity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one;

    fn range(component_body: &str) -> InitialAmountRange {
        let text =
            format!("module T {{ item A {{ component FluidContainer {{ {component_body} }} }} }}");
        let loaded = one(&text);
        initial_amount_range(&loaded.catalog.get("T.A").unwrap().components()[0])
    }

    #[test]
    fn initial_amount_bounds_follow_the_keys() {
        assert_eq!(
            range("Capacity = 4,"),
            InitialAmountRange { min: 4.0, max: 4.0 }
        );
        assert_eq!(
            range("Capacity = 4, InitialPercent = 0.5,"),
            InitialAmountRange { min: 2.0, max: 2.0 }
        );
        assert_eq!(
            range("Capacity = 4, InitialPercentMin = 0.25,"),
            InitialAmountRange { min: 1.0, max: 4.0 }
        );
        assert_eq!(
            range("Capacity = 4, InitialPercentMin = 0.75, InitialPercentMax = 0.25,"),
            InitialAmountRange { min: 1.0, max: 3.0 }
        );
        assert_eq!(
            range("Capacity = 4, InitialPercentMax = 3,"),
            InitialAmountRange { min: 0.0, max: 4.0 }
        );
    }

    #[test]
    fn draws_are_uniform_between_the_bounds() {
        let span = InitialAmountRange { min: 1.0, max: 3.0 };
        let mut rng = WorldRng::from_seed(19);
        let mut draws: Vec<f32> = (0..4000).map(|_| span.draw(&mut rng)).collect();
        assert!(draws.iter().all(|d| (1.0..3.0).contains(d)));
        draws.sort_by(f32::total_cmp);
        // Kolmogorov-Smirnov against the uniform distribution; 1.36 is the 5 percent critical value of sqrt(n) D.
        let n = draws.len() as f64;
        let largest_gap = draws
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let expected = f64::from(d - 1.0) / 2.0;
                (expected - i as f64 / n)
                    .abs()
                    .max(((i + 1) as f64 / n - expected).abs())
            })
            .fold(0.0, f64::max);
        assert!(largest_gap * n.sqrt() < 1.36, "{}", largest_gap * n.sqrt());
        assert_eq!(
            InitialAmountRange { min: 2.0, max: 2.0 }.draw(&mut rng),
            2.0
        );
    }
}
