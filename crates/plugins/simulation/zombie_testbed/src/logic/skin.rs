//! The skin of a zombie's body: which texture file it wears and which rot stage it is in (spec `render/models-materials.md` MM1, MM2).

/// MM1: a zombie has this many skins to draw from (0 to 3).
pub const ZOMBIE_SKINS: u8 = 4;
/// MM2: the rot stages (1 fresh, 3 the most decayed).
pub const FIRST_ROT_STAGE: u8 = 1;
pub const LAST_ROT_STAGE: u8 = 3;

/// MM2: the world age in days at which the chances of a stage start to change, and the number of days over which they change fully.
const ROT_STARTS_AT_DAY: f64 = 20.0;
const ROT_SPAN_DAYS: f64 = 70.0;
/// MM2: from this day on the second set of end chances applies.
const LATE_ROT_FROM_DAY: f64 = 180.0;
/// MM2: the chance, in percent, of stage 1 at the start (before day 20) and of stage 2.
const STAGE_ONE_CHANCE_AT_START: f64 = 100.0;
const STAGE_TWO_CHANCE_AT_START: f64 = 10.0;
/// MM2: the chances of stages 1 and 2 after the span, before day 180 and from day 180.
const CHANCES_AFTER_SPAN: (f64, f64) = (20.0, 30.0);
const CHANCES_AFTER_SPAN_LATE: (f64, f64) = (0.0, 10.0);

/// MM1: the name of the skin texture file (without the folder and the extension): `M_ZedBody01_level1` to `F_ZedBody04_level3`.
/// A skin index beyond the list is held to its last entry and a rot stage to 1 to 3.
pub fn zombie_skin_texture_name(
	female: bool,
	skin_index: u8,
	rot_stage: u8,
) -> String {
	let sex = if female {
		'F'
	} else {
		'M'
	};
	let number = skin_index.min(ZOMBIE_SKINS - 1) + 1;
	let stage = rot_stage.clamp(FIRST_ROT_STAGE, LAST_ROT_STAGE);
	format!("{sex}_ZedBody{number:02}_level{stage}")
}

/// MM2: the rot stage a zombie made at world age `days` is in, from `roll`, one uniform draw of 0 to 99. Stage 1 has the chance
/// `100 + (S1 - 100) t` percent and stage 2 `10 + (S2 - 10) t`, with `t = (days - 20) / 70` and `(S1, S2)` = (20, 30) before day 180 and
/// (0, 10) from day 180; a chance below 0 counts as 0 and stage 3 is the rest.
pub fn rot_stage_at_age(
	days: f64,
	roll: u8,
) -> u8 {
	let t = (days - ROT_STARTS_AT_DAY) / ROT_SPAN_DAYS;
	let (end_one, end_two) = if days < LATE_ROT_FROM_DAY {
		CHANCES_AFTER_SPAN
	} else {
		CHANCES_AFTER_SPAN_LATE
	};
	let stage_one =
		(STAGE_ONE_CHANCE_AT_START + (end_one - STAGE_ONE_CHANCE_AT_START) * t).max(0.0);
	let stage_two =
		(STAGE_TWO_CHANCE_AT_START + (end_two - STAGE_TWO_CHANCE_AT_START) * t).max(0.0);
	let roll = f64::from(roll);
	if roll < stage_one {
		1
	} else if roll < stage_one + stage_two {
		2
	} else {
		3
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec MM1: the names of the zombie skins, male and female, and the clamps.
	#[test]
	fn the_texture_names_follow_the_sex_skin_and_stage() {
		assert_eq!(zombie_skin_texture_name(false, 0, 1), "M_ZedBody01_level1");
		assert_eq!(zombie_skin_texture_name(true, 3, 3), "F_ZedBody04_level3");
		assert_eq!(zombie_skin_texture_name(true, 9, 7), "F_ZedBody04_level3");
		assert_eq!(zombie_skin_texture_name(false, 1, 0), "M_ZedBody02_level1");
	}

	fn shares(days: f64) -> [f64; 3] {
		let mut counts = [0.0; 3];
		for roll in 0..100 {
			counts[usize::from(rot_stage_at_age(days, roll)) - 1] += 1.0;
		}
		counts
	}

	// spec MM2 (oracle at days 30, 90 and 180): the chances of the stages.
	#[test]
	fn the_rot_stage_chances_follow_the_world_age() {
		assert_eq!(shares(0.0), [100.0, 0.0, 0.0], "day 0 to 20 is always stage 1");
		assert_eq!(shares(90.0), [20.0, 30.0, 50.0]);
		let day_30 = shares(30.0);
		assert!((day_30[0] - 88.5).abs() <= 1.0 && day_30[2] == 0.0, "{day_30:?}");
		assert_eq!(shares(180.0), [0.0, 10.0, 90.0]);
		assert_eq!(shares(400.0), [0.0, 10.0, 90.0]);
	}
}
