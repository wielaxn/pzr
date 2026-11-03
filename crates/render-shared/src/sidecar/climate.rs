//! The climate numbers of the camera block. Until the climate exists the sidecar writes the values the scene
//! implies: clear weather and the light of a clear noon, or the scene's own overrides (docs/dev/tool-formats.md,
//! section 1.3).

use crate::scene::Shot;

/// Light of a clear noon as the stock client reported it (golden run rend-g1; other runs of the same scene gave
/// daylight 0.846 to 0.863 and global light 0.352 to 0.359, so this number cannot match them all within 0.01).
const CLEAR_NOON_DAYLIGHT: f64 = 0.8468;
const CLEAR_NOON_GLOBAL_LIGHT: f64 = 0.3522;
const OVERRIDE_NIGHT: &str = "FLOAT_NIGHT_STRENGTH";
const OVERRIDE_DAYLIGHT: &str = "FLOAT_DAYLIGHT_STRENGTH";
const OVERRIDE_GLOBAL_LIGHT: &str = "FLOAT_GLOBAL_LIGHT_INTENSITY";

/// The climate fields of `projection.camera`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimateNumbers {
    pub daylight: f64,
    pub night: f64,
    pub global_light: f64,
    pub fog: f64,
    pub cloud: f64,
    pub precipitation: f64,
    pub wind: f64,
}

impl ClimateNumbers {
    /// Clear weather at noon, with the shot's `climate` overrides applied.
    pub fn for_shot(shot: &Shot) -> ClimateNumbers {
        let pick = |name: &str, default: f64| shot.climate.get(name).copied().unwrap_or(default);
        ClimateNumbers {
            daylight: pick(OVERRIDE_DAYLIGHT, CLEAR_NOON_DAYLIGHT),
            night: pick(OVERRIDE_NIGHT, 0.0),
            global_light: pick(OVERRIDE_GLOBAL_LIGHT, CLEAR_NOON_GLOBAL_LIGHT),
            fog: 0.0,
            cloud: 0.0,
            precipitation: 0.0,
            wind: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::SceneFile;

    #[test]
    fn overrides_replace_the_noon_numbers() {
        let text = r#"{"climate": {"FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0}}"#;
        let shot = SceneFile::parse(text, "n").unwrap().shots().remove(0);
        let numbers = ClimateNumbers::for_shot(&shot);
        assert_eq!((numbers.night, numbers.daylight), (1.0, 0.0));
        assert_eq!(numbers.global_light, CLEAR_NOON_GLOBAL_LIGHT);
    }
}
