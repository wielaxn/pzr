//! Random hue and random colour for a worn garment. spec: data.clothing.outfits.001 O5, O10.

use pz_core::rng::WorldRng;

/// O5: hues are whole hundredths from -1.00 to 0.99.
const HUE_STEPS: u64 = 200;
const HUE_STEPS_BELOW_ZERO: f32 = 100.0;
const HUE_STEP_SIZE: f32 = 100.0;
/// O10: saturation is drawn below this.
const MOST_SATURATION: f32 = 0.6;
/// O10: brightness is drawn from this (`NoBlackClothes` on) or the lower bound (off), up to the upper bound.
const BRIGHTNESS_FLOOR_NO_BLACK: f32 = 0.2;
const BRIGHTNESS_FLOOR: f32 = 0.1;
const BRIGHTNESS_CEILING: f32 = 0.9;
/// O10: colour channels are rounded to multiples of one over this.
const CHANNEL_LEVELS: f32 = 255.0;
const SECTORS_OF_THE_HUE_WHEEL: f32 = 6.0;

/// A colour with channels from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

impl Tint {
    /// The tint of an item that allows none.
    pub const WHITE: Tint = Tint {
        red: 1.0,
        green: 1.0,
        blue: 1.0,
    };

    /// The largest channel (the colour's brightness).
    pub fn brightness(&self) -> f32 {
        self.red.max(self.green).max(self.blue)
    }

    /// The colour's saturation: how far the smallest channel is below the largest.
    pub fn saturation(&self) -> f32 {
        let brightest = self.brightness();
        if brightest <= 0.0 {
            return 0.0;
        }
        (brightest - self.red.min(self.green).min(self.blue)) / brightest
    }
}

/// O5: a hue from -1.00 to 0.99 in steps of 0.01, all equally likely.
pub fn random_hue(rng: &mut WorldRng) -> f32 {
    let step = rng.below(HUE_STEPS) as f32;
    (step - HUE_STEPS_BELOW_ZERO) / HUE_STEP_SIZE
}

/// O10: a random colour: hue uniform, saturation below 0.6, brightness from 0.2 (or 0.1) to below 0.9.
pub fn random_tint(rng: &mut WorldRng, no_black_clothes: bool) -> Tint {
    let hue = rng.unit_f64() as f32;
    let saturation = rng.unit_f64() as f32 * MOST_SATURATION;
    let floor = if no_black_clothes {
        BRIGHTNESS_FLOOR_NO_BLACK
    } else {
        BRIGHTNESS_FLOOR
    };
    let brightness = floor + rng.unit_f64() as f32 * (BRIGHTNESS_CEILING - floor);
    tint_from_hsb(hue, saturation, brightness)
}

/// The colour of a hue, saturation and brightness, each channel rounded to a multiple of 1/255.
pub fn tint_from_hsb(hue: f32, saturation: f32, brightness: f32) -> Tint {
    if saturation <= 0.0 {
        let grey = rounded_channel(brightness);
        return Tint {
            red: grey,
            green: grey,
            blue: grey,
        };
    }
    let position = (hue - hue.floor()) * SECTORS_OF_THE_HUE_WHEEL;
    let sector = position.floor();
    let fraction = position - sector;
    let low = brightness * (1.0 - saturation);
    let falling = brightness * (1.0 - saturation * fraction);
    let rising = brightness * (1.0 - saturation * (1.0 - fraction));
    let (red, green, blue) = match sector as i32 {
        0 => (brightness, rising, low),
        1 => (falling, brightness, low),
        2 => (low, brightness, rising),
        3 => (low, falling, brightness),
        4 => (rising, low, brightness),
        _ => (brightness, low, falling),
    };
    Tint {
        red: rounded_channel(red),
        green: rounded_channel(green),
        blue: rounded_channel(blue),
    }
}

fn rounded_channel(value: f32) -> f32 {
    (value * CHANNEL_LEVELS + 0.5).floor() / CHANNEL_LEVELS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hues_are_two_hundred_hundredths_from_minus_one() {
        let mut rng = WorldRng::from_seed(7);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..20_000 {
            let hue = random_hue(&mut rng);
            assert!((-1.0..=0.99).contains(&hue));
            seen.insert((hue * 100.0).round() as i32);
        }
        assert_eq!(seen.len(), 200);
        assert_eq!((*seen.first().unwrap(), *seen.last().unwrap()), (-100, 99));
    }

    #[test]
    fn random_tints_stay_in_the_brightness_and_saturation_ranges() {
        let mut rng = WorldRng::from_seed(9);
        let draws: Vec<Tint> = (0..20_000).map(|_| random_tint(&mut rng, true)).collect();
        let brightest = draws.iter().map(Tint::brightness).fold(0.0f32, f32::max);
        let darkest = draws.iter().map(Tint::brightness).fold(1.0f32, f32::min);
        assert!((0.19..=0.2).contains(&darkest), "{darkest}");
        assert!(brightest <= 0.9 && brightest > 0.89, "{brightest}");
        assert!(draws.iter().all(|t| t.saturation() <= 0.62));
        let mean = draws.iter().map(Tint::brightness).sum::<f32>() / draws.len() as f32;
        assert!((mean - 0.55).abs() < 0.01, "{mean}");
        let dark = (0..5000).map(|_| random_tint(&mut rng, false).brightness());
        assert!(dark.fold(1.0f32, f32::min) < 0.15);
    }

    #[test]
    fn the_primary_colours_come_out_as_expected() {
        assert_eq!(
            tint_from_hsb(0.0, 1.0, 1.0),
            Tint {
                red: 1.0,
                green: 0.0,
                blue: 0.0
            }
        );
        assert_eq!(
            tint_from_hsb(1.0 / 3.0, 1.0, 1.0),
            Tint {
                red: 0.0,
                green: 1.0,
                blue: 0.0
            }
        );
        assert_eq!(
            tint_from_hsb(0.5, 0.0, 0.5).red,
            tint_from_hsb(0.5, 0.0, 0.5).blue
        );
    }
}
