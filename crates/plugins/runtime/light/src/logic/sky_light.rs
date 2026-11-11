//! The sky light: the colour of an open square, made of the climate numbers (`spec/render/lighting-sky.md` LS1 to LS3, LS6).

use super::climate_light::{ClimateLight, ExteriorColour, NightDarkness, SkySettings};
use super::light::Light;

/// LS1: what a moonless night keeps of the ambient, by the sandbox option (source of the constants: the ground law of `lighting.md` Li10,
/// whose 0, 0.14, 0.30 and 0.50 are twice these, measured over 66 states).
const NIGHT_FLOOR_PITCH_BLACK: f32 = 0.0;
const NIGHT_FLOOR_DARK: f32 = 0.07;
const NIGHT_FLOOR_NORMAL: f32 = 0.15;
const NIGHT_FLOOR_BRIGHT: f32 = 0.25;
/// LS1: the moon at full float adds this much of the night strength to the floor (Li10: 0.15 times the moon float, halved by the doubling).
const MOON_FLOOR_PER_FLOAT: f32 = 0.075;
/// LS1: the ambient a player with Night Vision never falls below (Li23: 13 of 13 states).
const NIGHT_VISION_AMBIENT: f32 = 0.2;
/// LS2: the weights that turn a colour to its grey (Li13's luminance weights are other ones: this is the sky light's own step).
const GREY_WEIGHTS: [f32; 3] = [0.3086, 0.6094, 0.0820];
/// LS3: the ambient is doubled, so it reaches the cap at 0.5.
const AMBIENT_DOUBLING: f32 = 2.0;

/// LS1: the ambient the sky light reads: the floor of the night option and the moon, then the climate's ambient in what is left above it.
fn effective_ambient(
	climate: &ClimateLight,
	settings: &SkySettings,
) -> f32 {
	let mut ambient = climate.ambient;
	if settings.night_vision && ambient < NIGHT_VISION_AMBIENT {
		ambient = NIGHT_VISION_AMBIENT;
	}
	let base = match settings.night_darkness {
		NightDarkness::PitchBlack => NIGHT_FLOOR_PITCH_BLACK,
		NightDarkness::Dark => NIGHT_FLOOR_DARK,
		NightDarkness::Normal => NIGHT_FLOOR_NORMAL,
		NightDarkness::Bright => NIGHT_FLOOR_BRIGHT,
	};
	let floor = base + MOON_FLOOR_PER_FLOAT * climate.moon * climate.night_strength;
	floor + (1.0 - floor) * ambient
}

/// LS2: the colour factor of each channel: the exterior colour pulled toward its grey by the desaturation times the daylight strength, then
/// the alpha's blend from white toward it. The interior colour is never read (LS4).
fn colour_factor(
	climate: &ClimateLight,
	exterior: ExteriorColour,
) -> [f32; 3] {
	let held = |value: f32| value.clamp(0.0, 1.0);
	let channels = [exterior.red, exterior.green, exterior.blue].map(held);
	let grey =
		GREY_WEIGHTS.iter().zip(channels).map(|(weight, channel)| weight * channel).sum::<f32>();
	let pull = held(climate.desaturation * climate.daylight_strength);
	let alpha = held(exterior.alpha);
	channels.map(|channel| 1.0 - alpha * (1.0 - (grey * pull + channel * (1.0 - pull))))
}

/// The grey a sprite whose tile forces the ambient is drawn with instead of its square's light: the ambient the sky light reads (LS1), not
/// doubled, the same in every channel.
pub fn ambient_light(
	climate: &ClimateLight,
	settings: &SkySettings,
) -> Light {
	let level = (effective_ambient(climate, settings).clamp(0.0, 1.0) * 255.0).round() as u8;
	Light::grey(level)
}

/// The sky light of an open square for the local player: per channel the floor of 255 times the doubled product of the colour factor and the
/// ambient, held at 1 (LS3). With `swaps_red_and_blue` the climate's blue channel becomes the squares' red and the red the blue (LS6, Q290).
pub fn sky_light(
	climate: &ClimateLight,
	settings: &SkySettings,
) -> Light {
	let ambient = effective_ambient(climate, settings);
	let factors = colour_factor(climate, climate.exterior);
	let level = factors.map(|factor| factor * AMBIENT_DOUBLING * ambient);
	let [red, green, blue] = level;
	if settings.swaps_red_and_blue {
		// pzr:quirk Q290 faithful.render.lighting the sky colour reaches the squares with its red and blue channels exchanged
		Light::from_fractions([blue, green, red])
	} else {
		Light::from_fractions([red, green, blue])
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn white_day(ambient: f32) -> ClimateLight {
		ClimateLight {
			ambient,
			night_strength: 0.0,
			daylight_strength: ambient,
			desaturation: 0.0,
			moon: 0.75,
			exterior: ExteriorColour::WHITE,
		}
	}

	fn ground(climate: &ClimateLight) -> u8 {
		sky_light(climate, &SkySettings::default()).red
	}

	#[test]
	fn li10_the_ground_of_a_white_day_at_the_tabled_ambients() {
		// lighting.md Li10, night 0: ambient 0, 0.1, 0.2, 0.25, 0.3, 0.4, 0.5 read 76, 119, 163, 184, 206, 249, 255.
		let expected =
			[(0.0, 76), (0.1, 119), (0.2, 163), (0.25, 184), (0.3, 206), (0.4, 249), (0.5, 255)];
		for (ambient, byte) in expected {
			assert_eq!(ground(&white_day(ambient)), byte, "ambient {ambient}");
		}
	}

	#[test]
	fn li10_the_moon_lifts_the_dark_of_night() {
		// Li10, night 1 with the moon float 0.75: ambient 0, 0.1, 0.2 read 105, 145, 186.
		let night = |ambient| ClimateLight {
			night_strength: 1.0,
			..white_day(ambient)
		};
		assert_eq!(ground(&night(0.0)), 105);
		assert_eq!(ground(&night(0.1)), 145);
		assert_eq!(ground(&night(0.2)), 186);
		// and a new moon gives it no lift: the runs from the start date read 105 with the 0.75 moon, 76 + 0 at a new moon.
		assert_eq!(
			ground(&ClimateLight {
				moon: 0.0,
				..night(0.0)
			}),
			76
		);
	}

	#[test]
	fn li10_the_night_darkness_option_moves_the_floor() {
		// Li10: at ambient 0 and night 0 the options 1, 2, 3, 4 read 0, 35, 76, 127.
		let read = |option| {
			let settings = SkySettings {
				night_darkness: NightDarkness::from_option(option).expect("an option"),
				..SkySettings::default()
			};
			sky_light(&white_day(0.0), &settings).red
		};
		assert_eq!([read(1), read(2), read(3), read(4)], [0, 35, 76, 127]);
	}

	#[test]
	fn li23_night_vision_holds_the_ambient_up_to_a_fifth() {
		let settings = SkySettings {
			night_vision: true,
			..SkySettings::default()
		};
		assert_eq!(sky_light(&white_day(0.0), &settings).red, 163);
		assert_eq!(sky_light(&white_day(0.3), &settings).red, 206, "above 0.2 it changes nothing");
	}

	#[test]
	fn the_games_own_night_reads_47_in_every_channel() {
		// Li11 and the night table: grey 0.31 with alpha 0.8, ambient 0, night 1, moon 0.75: 47.
		let night = ClimateLight {
			ambient: 0.0,
			night_strength: 1.0,
			daylight_strength: 0.0,
			desaturation: 0.04,
			moon: 0.75,
			exterior: ExteriorColour {
				red: 0.31,
				green: 0.31,
				blue: 0.31,
				alpha: 0.8,
			},
		};
		assert_eq!(sky_light(&night, &SkySettings::default()), Light::grey(47));
	}

	#[test]
	fn ls2_a_pure_red_climate_colour_lights_the_ground_blue() {
		// LS2 with ambient 0.2 (ground 163 without colour) and desaturation 0: bytes (0, 0, 163); LS6 is the swap.
		let red = ClimateLight {
			exterior: ExteriorColour {
				red: 1.0,
				green: 0.0,
				blue: 0.0,
				alpha: 1.0,
			},
			..white_day(0.2)
		};
		assert_eq!(sky_light(&red, &SkySettings::default()), Light::new(0, 0, 163));
		let unswapped = SkySettings {
			swaps_red_and_blue: false,
			..SkySettings::default()
		};
		assert_eq!(sky_light(&red, &unswapped), Light::new(163, 0, 0), "clean: red lights red");
	}

	#[test]
	fn ls2_the_five_desaturation_phases() {
		// The red colour at alpha 1, ambient 0.2, as (desaturation, daylight): bytes (0,0,163), (25,25,106), (50,50,50), (25,25,106), (0,0,163).
		let phase = |desaturation, daylight| {
			let climate = ClimateLight {
				desaturation,
				daylight_strength: daylight,
				exterior: ExteriorColour {
					red: 1.0,
					green: 0.0,
					blue: 0.0,
					alpha: 1.0,
				},
				..white_day(0.2)
			};
			sky_light(&climate, &SkySettings::default())
		};
		let within_a_byte = |got: Light, want: Light| {
			got.fractions()
				.iter()
				.zip(want.fractions())
				.all(|(a, b)| (a - b).abs() <= 1.0 / 255.0 + 1e-6)
		};
		assert!(within_a_byte(phase(0.0, 1.0), Light::new(0, 0, 163)));
		assert!(within_a_byte(phase(0.5, 1.0), Light::new(25, 25, 106)));
		assert!(within_a_byte(phase(1.0, 1.0), Light::grey(50)));
		assert!(within_a_byte(phase(1.0, 0.5), Light::new(25, 25, 106)));
		assert!(within_a_byte(phase(1.0, 0.0), Light::new(0, 0, 163)));
	}

	#[test]
	fn a_colour_above_one_and_an_alpha_above_one_act_as_one() {
		let loud = ClimateLight {
			exterior: ExteriorColour {
				red: 1.7,
				green: 1.0,
				blue: 1.0,
				alpha: 1.5,
			},
			..white_day(0.25)
		};
		assert_eq!(
			sky_light(&loud, &SkySettings::default()),
			sky_light(&white_day(0.25), &SkySettings::default())
		);
	}
}
