//! Bullet tracer effect files, `effects/bullet_tracer_effect_<ammo>.txt`. spec: data.misc.formats.001 O1, T1 to T4.

/// The version name in an options file (O1).
const VERSION_KEY: &str = "Version";

/// One number of the effect: its name, accepted range and the value used when the file lacks it (T3).
pub struct TracerKey {
    pub name: &'static str,
    pub min: f64,
    pub max: f64,
    pub default: f64,
}

const fn key(name: &'static str, min: f64, max: f64, default: f64) -> TracerKey {
    TracerKey {
        name,
        min,
        max,
        default,
    }
}

/// The 24 keys in the order the stock files write them (T3). The defaults are source only (spec T3).
pub const TRACER_KEYS: [TracerKey; 24] = [
    key("ProjectileRed", 0.0, 1.0, 1.0),
    key("ProjectileGreen", 0.0, 1.0, 0.84),
    key("ProjectileBlue", 0.0, 1.0, 0.53),
    key("ProjectileAlpha", 0.0, 1.0, 0.81),
    key("ProjectileLength", 0.01, 1.0, 0.2475),
    key("ProjectileStartThickness", 0.01, 5.0, 0.8982),
    key("ProjectileEndThickness", 0.01, 5.0, 0.9481),
    key("ProjectileFadeRate", 0.0, 1.0, 0.06),
    key("ProjectileTrailRed", 0.0, 1.0, 1.0),
    key("ProjectileTrailGreen", 0.0, 1.0, 0.84),
    key("ProjectileTrailBlue", 0.0, 1.0, 0.61),
    key("ProjectileTrailAlpha", 0.0, 1.0, 0.36),
    key("ProjectileTrailLength", 0.01, 5.0, 0.8982),
    key("ProjectileTrailStartThickness", 0.01, 5.0, 0.0499),
    key("ProjectileTrailEndThickness", 0.01, 5.0, 1.1477),
    key("ProjectilePathRed", 0.0, 1.0, 1.0),
    key("ProjectilePathGreen", 0.0, 1.0, 1.0),
    key("ProjectilePathBlue", 0.0, 1.0, 1.0),
    key("ProjectilePathAlpha", 0.0, 1.0, 0.44),
    key("ProjectilePathStartThickness", 0.01, 5.0, 0.01),
    key("ProjectilePathEndThickness", 0.01, 5.0, 0.55),
    key("ProjectilePathFadeRate", 0.0, 2.0, 0.86),
    key("ProjectilePathTime", 0.0, 10.0, 5.0),
    key("ProjectileSpeed", 1.0, 4000.0, 1679.58),
];

/// The values of one tracer effect, in the order of [`TRACER_KEYS`].
#[derive(Debug, Clone, PartialEq)]
pub struct TracerEffect {
    pub values: [f64; 24],
}

impl Default for TracerEffect {
    fn default() -> Self {
        TracerEffect {
            values: TRACER_KEYS.map(|k| k.default),
        }
    }
}

/// T1: the file name for an ammunition registry name: every `.` and `:` becomes `_`.
pub fn tracer_file_name(ammo_registry_name: &str) -> String {
    let safe = ammo_registry_name.replace(['.', ':'], "_");
    format!("bullet_tracer_effect_{safe}.txt")
}

/// O1, T2, T4: reads the effect from a file's text. A missing file is the default effect; bad numbers, numbers out of
/// range and unknown names are skipped. `NaN` passes both range tests and is stored.
pub fn read_tracer_effect(text: &str) -> TracerEffect {
    let mut effect = TracerEffect::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name == VERSION_KEY {
            continue;
        }
        let Some(position) = TRACER_KEYS.iter().position(|k| k.name == name) else {
            continue;
        };
        let Some(number) = parse_double(value) else {
            continue;
        };
        let key = &TRACER_KEYS[position];
        if number.is_nan() || (number >= key.min && number <= key.max) {
            effect.values[position] = number;
        }
    }
    effect
}

/// A 64-bit decimal number (`1`, `1.0`, `1e-1`, `NaN`).
fn parse_double(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed == "NaN" {
        return Some(f64::NAN);
    }
    let starts_like_number = trimmed
        .trim_start_matches(['+', '-'])
        .starts_with(|c: char| c.is_ascii_digit() || c == '.');
    starts_like_number
        .then(|| trimmed.parse::<f64>().ok())
        .flatten()
        .filter(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_in_range_replace_defaults_and_the_rest_are_skipped() {
        let effect = read_tracer_effect(
            "Version=1\n# c\nProjectileRed=0.5\nProjectileGreen=2\nProjectileBlue=abc\nProjectileLength=1e-1\nUnknown=3\nnoequals\nProjectileSpeed=NaN\n",
        );
        assert_eq!(effect.values[0], 0.5);
        assert_eq!(
            effect.values[1], 0.84,
            "above the maximum keeps the default"
        );
        assert_eq!(effect.values[2], 0.53);
        assert_eq!(effect.values[4], 0.1);
        assert!(effect.values[23].is_nan());
    }

    #[test]
    fn the_file_name_replaces_dots_and_colons() {
        assert_eq!(
            tracer_file_name("base:bullets_9mm"),
            "bullet_tracer_effect_base_bullets_9mm.txt"
        );
        assert_eq!(
            tracer_file_name("mod.ammo"),
            "bullet_tracer_effect_mod_ammo.txt"
        );
    }

    #[test]
    fn range_ends_are_accepted() {
        let effect = read_tracer_effect(
            "ProjectileLength=0.01\nProjectileSpeed=4000\nProjectilePathTime=10.000001\n",
        );
        assert_eq!(
            (effect.values[4], effect.values[23], effect.values[22]),
            (0.01, 4000.0, 5.0)
        );
    }
}
