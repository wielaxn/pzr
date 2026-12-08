//! The wounds a script call makes on a part: the same numbers as the wounds the game makes, one function per kind (spec injury-medicine W1, W4;
//! measured by the draws of probes i5 and i16: 150 draws of each maker on each of the 17 parts).

use pz_core::WorldRng;

use crate::logic::body_health::danger_options::Transmission;
use crate::logic::body_health::new_wound::{
	TIME_BY_SEVERITY, WoundSetting, between, make_bite, make_laceration, make_scratch,
	severity_slot,
};
use crate::logic::body_parts::{BodyPart, PartInjury};

/// W1: a scratch from a weapon heals in this time and bleeds for the part's factor times the time times a draw in `WEAPON_SCRATCH_BLEEDING`.
const WEAPON_SCRATCH_TIME: (f32, f32) = (5.0, 10.0);
const WEAPON_SCRATCH_BLEEDING: (f32, f32) = (0.06, 0.12);
/// W1: a scratch on window glass heals in this time; it is a glass deep wound instead in this share of the cases.
const WINDOW_SCRATCH_TIME: (f32, f32) = (12.0, 20.0);
const WINDOW_GLASS_DEEP_WOUND_SHARE: f64 = 0.15;
/// W1, W4: a deep wound heals in this time by healing trait (none, Fast Healer, Slow Healer), and bleeds for the part's factor times the severity
/// times the time times a draw in `DEEP_WOUND_BLEEDING`; one with a glass shard bleeds half as long again.
const DEEP_WOUND_TIME: [(f32, f32); 3] = [(15.0, 20.0), (11.0, 15.0), (20.0, 32.0)];
const DEEP_WOUND_BLEEDING: (f32, f32) = (0.14, 0.20);
const GLASS_BLEEDING_FACTOR: f32 = 1.5;
/// W1: a bullet bleeds for the part's factor times the severity time times a draw in this interval.
const BULLET_BLEEDING: (f32, f32) = (1.0, 2.0);
/// F2: taking a bullet out leaves a deep wound that heals in about 20 minus half a doctor level: 100 removals per level gave means of 20.1, 19.96, 19.0,
/// ... 14.8 at levels 0 to 10, a spread of about 3 per removal. fitted: a draw from `U(15, 25)` less 0.5 per level (the mean line 20.2 - 0.51 L
/// of the 11 means); the spread is the width that gives the 100-trial means their scatter.
// pzr:dev D1733 a bullet's removal leaves a deep wound of `U(15, 25)` less half a Doctor level, fitted to the means of 100 removals per level; the stock's per-removal draw is not known
const BULLET_REMOVAL_TIME: (f32, f32) = (15.0, 25.0);
const BULLET_REMOVAL_TIME_PER_LEVEL: f32 = 0.5;
/// W1: a burn heals in this time.
const BURN_TIME: (f32, f32) = (50.0, 100.0);

/// A wound a script makes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScriptWound {
	/// `setScratched(true, false)`: a zombie's scratch, which may infect.
	ZombieScratch,
	/// `setScratched(true, true)` and `BodyDamage:SetScratched`: a scratch that never infects.
	PlainScratch,
	/// `SetScratchedWeapon(true)`: a scratch that bleeds.
	WeaponScratch,
	/// `SetScratchedWindow(true)`.
	WindowScratch,
	/// `setCut(true, false)`: a zombie's laceration, which may infect.
	ZombieCut,
	/// `setCut(true)` and `BodyDamage:SetCut`: a laceration that never infects.
	PlainCut,
	/// `SetBitten(true)`.
	Bite,
	/// `generateDeepWound`.
	DeepWound,
	/// `generateDeepShardWound`.
	DeepShardWound,
	/// `damageFromFirearm` and `setHaveBullet(true, ...)`.
	Bullet,
	/// `setBurned`.
	Burn,
	/// `setHaveBullet(false, level)`: the bullet is out and leaves a bleeding deep wound that heals the faster the better the doctor.
	BulletRemoval { doctor_level: u8 },
	/// `generateFracture(time)`: the fracture time is the one given.
	Fracture(f32),
}

fn never_infecting(setting: &WoundSetting) -> WoundSetting {
	WoundSetting {
		transmission: Transmission::None,
		..*setting
	}
}

/// W1, W3: a bleeding time of the part's factor times `time` times a draw in `interval` (and the severity once more where the table says).
fn bleeding_time_of(part: BodyPart, time: f32, interval: (f32, f32), rng: &mut WorldRng) -> f32 {
	part.bleeding_factor() * time * between(interval, rng.unit_f64())
}

fn make_weapon_scratch(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	let severity = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	let time = severity * between(WEAPON_SCRATCH_TIME, rng.unit_f64());
	injury.scratch_time = time;
	injury.bleeding_time = bleeding_time_of(part, time * severity, WEAPON_SCRATCH_BLEEDING, rng);
	injury.bleeding = true;
	injury.scratched = true;
	injury.bandage_xp_due = true;
}

fn make_window_scratch(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	if rng.unit_f64() < WINDOW_GLASS_DEEP_WOUND_SHARE {
		make_deep_wound(injury, part, setting, true, rng);
		return;
	}
	let severity = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	let time = severity * between(WINDOW_SCRATCH_TIME, rng.unit_f64());
	injury.scratch_time = time;
	injury.bleeding_time = bleeding_time_of(part, time * severity, WEAPON_SCRATCH_BLEEDING, rng);
	injury.bleeding = true;
	injury.scratched = true;
	injury.bandage_xp_due = true;
}

fn make_deep_wound(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	with_glass: bool,
	rng: &mut WorldRng,
) {
	let severity = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	let time = severity * between(DEEP_WOUND_TIME[setting.healer.slot()], rng.unit_f64());
	let glass_factor = if with_glass {
		GLASS_BLEEDING_FACTOR
	} else {
		1.0
	};
	injury.deep_wound_time = time;
	injury.bleeding_time =
		glass_factor * bleeding_time_of(part, time * severity, DEEP_WOUND_BLEEDING, rng);
	injury.bleeding = true;
	injury.deep_wounded = true;
	injury.has_glass |= with_glass;
	injury.bandage_xp_due = true;
	injury.stitch_xp_due = true;
}

fn make_bullet_removal(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	doctor_level: u8,
	rng: &mut WorldRng,
) {
	make_deep_wound(injury, part, setting, false, rng);
	let drawn = between(BULLET_REMOVAL_TIME, rng.unit_f64());
	let time = (drawn - BULLET_REMOVAL_TIME_PER_LEVEL * f32::from(doctor_level)).max(0.0);
	injury.deep_wound_time = time;
	injury.bleeding_time = bleeding_time_of(part, time, DEEP_WOUND_BLEEDING, rng);
	injury.has_bullet = false;
}

fn make_bullet(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	let severity = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	injury.bleeding_time = bleeding_time_of(part, severity, BULLET_BLEEDING, rng);
	injury.bleeding = true;
	injury.has_bullet = true;
	injury.bandage_xp_due = true;
}

fn make_burn(injury: &mut PartInjury, setting: &WoundSetting, rng: &mut WorldRng) {
	injury.burn_time = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)]
		* between(BURN_TIME, rng.unit_f64());
	injury.bandage_xp_due = true;
}

/// Makes `wound` on `injury`, the part being `part`.
pub fn make_script_wound(
	injury: &mut PartInjury,
	part: BodyPart,
	wound: ScriptWound,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	match wound {
		ScriptWound::ZombieScratch => make_scratch(injury, setting, rng),
		ScriptWound::PlainScratch => make_scratch(injury, &never_infecting(setting), rng),
		ScriptWound::WeaponScratch => make_weapon_scratch(injury, part, setting, rng),
		ScriptWound::WindowScratch => make_window_scratch(injury, part, setting, rng),
		ScriptWound::ZombieCut => make_laceration(injury, part, setting, rng),
		ScriptWound::PlainCut => make_laceration(injury, part, &never_infecting(setting), rng),
		ScriptWound::Bite => make_bite(injury, part, setting, rng),
		ScriptWound::DeepWound => make_deep_wound(injury, part, setting, false, rng),
		ScriptWound::DeepShardWound => make_deep_wound(injury, part, setting, true, rng),
		ScriptWound::Bullet => make_bullet(injury, part, setting, rng),
		ScriptWound::Burn => make_burn(injury, setting, rng),
		ScriptWound::BulletRemoval { doctor_level } => {
			make_bullet_removal(injury, part, setting, doctor_level, rng)
		}
		ScriptWound::Fracture(time) => {
			injury.fracture_time = time;
			injury.splint_xp_due = true;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::body_health::new_wound::Healer;
	use crate::logic::body_health::pain_statistic::part_pain;
	use crate::logic::body_parts::BodyPart;

	fn stock() -> WoundSetting {
		WoundSetting {
			healer: Healer::Ordinary,
			injury_severity: 2,
			transmission: Transmission::BloodAndSaliva,
			mortality: 5,
		}
	}

	/// 150 draws of one maker on one part, as the probe took them.
	fn draws(wound: ScriptWound, part: BodyPart, seed: u64) -> Vec<PartInjury> {
		let mut rng = WorldRng::from_seed(seed);
		(0..150)
			.map(|_| {
				let mut injury = PartInjury::default();
				make_script_wound(&mut injury, part, wound, &stock(), &mut rng);
				injury
			})
			.collect()
	}

	fn all_inside(
		injuries: &[PartInjury],
		read: impl Fn(&PartInjury) -> f32,
		(low, high): (f32, f32),
	) -> bool {
		injuries
			.iter()
			.all(|injury| (low..=high).contains(&read(injury)))
	}

	// ledger: sim.body.wound.001
	// spec W1 (probe i5, 150 draws per maker): a weapon scratch 5 to 10 bleeds 0.06 to 0.12 of the part's factor times the time; a deep wound 15 to 20
	// with a bleeding time of 0.14 to 0.20 times factor times time, a shard half as long again and a glass flag; a bullet bleeds factor times 1 to 2
	// with the flag; a burn is 50 to 100 and its pain is its time.
	#[test]
	fn the_makers_draw_inside_the_intervals_of_w1() {
		let part = BodyPart::TorsoUpper;
		let factor = part.bleeding_factor();
		let weapon = draws(ScriptWound::WeaponScratch, part, 1);
		assert!(all_inside(&weapon, |i| i.scratch_time, (5.0, 10.0)));
		assert!(all_inside(
			&weapon,
			|i| i.bleeding_time / (factor * i.scratch_time),
			(0.06, 0.12)
		));
		assert!(
			weapon
				.iter()
				.all(|i| i.scratched && i.bleeding && !i.zombie_infected)
		);
		let deep = draws(ScriptWound::DeepWound, part, 2);
		assert!(all_inside(&deep, |i| i.deep_wound_time, (15.0, 20.0)));
		assert!(all_inside(
			&deep,
			|i| i.bleeding_time / (factor * i.deep_wound_time),
			(0.14, 0.20)
		));
		assert!(
			deep.iter()
				.all(|i| i.deep_wounded && i.bleeding && !i.has_glass)
		);
		let shard = draws(ScriptWound::DeepShardWound, part, 3);
		assert!(all_inside(
			&shard,
			|i| i.bleeding_time / (factor * i.deep_wound_time),
			(0.21, 0.30)
		));
		assert!(shard.iter().all(|i| i.has_glass && i.deep_wounded));
		let bullet = draws(ScriptWound::Bullet, part, 4);
		assert!(all_inside(
			&bullet,
			|i| i.bleeding_time / factor,
			(1.0, 2.0)
		));
		assert!(bullet.iter().all(|i| i.has_bullet && i.bleeding));
		let burn = draws(ScriptWound::Burn, part, 5);
		assert!(all_inside(&burn, |i| i.burn_time, (50.0, 100.0)));
		assert!(
			burn.iter()
				.all(|i| (part_pain(i) - f64::from(i.burn_time)).abs() < 1e-3)
		);
	}

	// ledger: sim.body.wound.001
	// spec W1, probe i5: the pain of a deep wound is 3.7 times its time, a shard adds 10, a bullet 50 and a glass flag alone 10.
	#[test]
	fn the_pain_of_the_lodged_objects_follows_the_table() {
		let part = BodyPart::HandLeft;
		for injury in draws(ScriptWound::DeepShardWound, part, 6) {
			let expected = 3.7 * f64::from(injury.deep_wound_time) + 10.0;
			assert!((part_pain(&injury) - expected).abs() < 1e-3);
		}
		for injury in draws(ScriptWound::Bullet, part, 7) {
			assert!((part_pain(&injury) - 50.0).abs() < 1e-3);
		}
		let glass = PartInjury {
			has_glass: true,
			..PartInjury::default()
		};
		assert!((part_pain(&glass) - 10.0).abs() < 1e-3);
	}

	// ledger: sim.body.wound.001
	// spec W1: a scratch on window glass is a glass deep wound in 15 percent of the cases (24 of 150 in probe i5) and a bleeding scratch otherwise.
	#[test]
	fn a_window_scratch_is_a_glass_deep_wound_in_fifteen_percent() {
		let part = BodyPart::HandLeft;
		let mut rng = WorldRng::from_seed(8);
		let (mut deep, trials) = (0, 20_000);
		for _ in 0..trials {
			let mut injury = PartInjury::default();
			make_script_wound(
				&mut injury,
				part,
				ScriptWound::WindowScratch,
				&stock(),
				&mut rng,
			);
			assert!(injury.bleeding);
			if injury.deep_wounded {
				deep += 1;
				assert!(injury.has_glass && !injury.scratched);
			} else {
				assert!(injury.scratched && (12.0..=20.0).contains(&injury.scratch_time));
			}
		}
		let share = f64::from(deep) / f64::from(trials);
		assert!(
			(share - 0.15).abs() < 5.0 * (0.15_f64 * 0.85 / f64::from(trials)).sqrt(),
			"{share}"
		);
	}

	// ledger: sim.body.wound.001
	// spec W1, probe i5: the plain variants never infect; the zombie variants do, a scratch 7 percent and a cut 25 percent of the time.
	#[test]
	fn only_the_zombie_variants_infect() {
		let mut rng = WorldRng::from_seed(9);
		let (mut zombie_scratch, mut zombie_cut) = (0, 0);
		for _ in 0..20_000 {
			for (wound, count) in [
				(ScriptWound::ZombieScratch, &mut zombie_scratch),
				(ScriptWound::ZombieCut, &mut zombie_cut),
			] {
				let mut injury = PartInjury::default();
				make_script_wound(&mut injury, BodyPart::HandLeft, wound, &stock(), &mut rng);
				*count += i32::from(injury.zombie_infected);
			}
			for wound in [ScriptWound::PlainScratch, ScriptWound::PlainCut] {
				let mut injury = PartInjury::default();
				make_script_wound(&mut injury, BodyPart::HandLeft, wound, &stock(), &mut rng);
				assert!(!injury.zombie_infected);
			}
		}
		assert!((1_200..1_600).contains(&zombie_scratch), "{zombie_scratch}");
		assert!((4_700..5_300).contains(&zombie_cut), "{zombie_cut}");
	}

	// spec W1: a laceration's pain is 2.5 times its time.
	#[test]
	fn a_cuts_pain_follows_its_time() {
		let mut cut = PartInjury::default();
		let mut rng = WorldRng::from_seed(10);
		make_script_wound(
			&mut cut,
			BodyPart::TorsoUpper,
			ScriptWound::PlainCut,
			&stock(),
			&mut rng,
		);
		assert!((part_pain(&cut) - 2.5 * f64::from(cut.cut_time)).abs() < 1e-3);
	}
}
