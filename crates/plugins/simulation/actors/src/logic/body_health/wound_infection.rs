//! The infection of a wound by something other than the zombie infection (spec injury-medicine D14 to D16).
//!
//! An infected wound's level grows, is lowered by alcohol, the character's reduce-infection power, garlic and a clean alcohol
//! bandage, and ends when the wound heals. The level has no effect on health (D15); it dirties a bandage (D13).

use crate::logic::body_health::wound_kinds::WoundKind;
use crate::logic::body_parts::{BodyPart, Injuries, PartInjury};

/// D15: the level is limited to this.
const LEVEL_CAP: f32 = 10.0;
/// D15: the level a wound gains per update and unit of the multiplier.
const GROWTH: f64 = 1.0e-5;
/// D15: with glass in a deep wound.
const GLASS_GROWTH: f64 = 1.0e-4;
/// D15: a bitten part.
const BITE_GROWTH: f64 = 2.0e-4;
/// D16: each source takes this much off the level per update and unit of the multiplier.
const SOURCE_REDUCTION: f64 = 2.0e-4;
/// D16: a clean alcohol bandage takes this much off, net of the growth.
const ALCOHOL_BANDAGE_REDUCTION: f64 = 5.9e-4;
/// D16: how fast the part's alcohol and garlic are used up, per update and unit of the multiplier.
const ALCOHOL_USED_UP: f64 = 2.0e-4;
const GARLIC_USED_UP: f64 = 8.0e-4;

/// Whether the part's wound infection is growing, falling or the wound ends it: the reasons the level moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InfectionSources {
	/// The character's reduce-infection power is above 0 at the start of the update.
	pub power_active: bool,
}

fn growth_rate(part: &PartInjury) -> f64 {
	if part.carries(WoundKind::Bite) {
		BITE_GROWTH
	} else if part.has_glass && part.carries(WoundKind::DeepWound) {
		GLASS_GROWTH
	} else {
		GROWTH
	}
}

fn clean_alcohol_bandage(part: &PartInjury) -> bool {
	part.bandaged && part.bandage_alcoholic && part.bandage_life > 0.0
}

fn sources_active(
	part: &PartInjury,
	sources: InfectionSources,
) -> u32 {
	u32::from(part.alcohol_level > 0.0)
		+ u32::from(sources.power_active)
		+ u32::from(part.garlic_factor > 0.0)
}

/// D15, D16: moves the level of an infected wound by one update, and flags it: a bite is infected; any other wound is while its level
/// is above 0; a part with no wound has neither.
pub fn update_wound_infection(
	part: &mut PartInjury,
	multiplier: f64,
	sources: InfectionSources,
) {
	if !part.is_wounded() {
		part.wound_infected = false;
		part.wound_infection_level = 0.0;
	} else {
		part.wound_infected = part.carries(WoundKind::Bite) || part.wound_infection_level > 0.0;
		if part.wound_infected {
			move_level(part, multiplier, sources);
		}
	}
	use_up_alcohol_and_garlic(part, multiplier);
}

fn move_level(
	part: &mut PartInjury,
	multiplier: f64,
	sources: InfectionSources,
) {
	let change = if clean_alcohol_bandage(part) {
		-ALCOHOL_BANDAGE_REDUCTION
	} else {
		match sources_active(part, sources) {
			0 => growth_rate(part),
			count => -f64::from(count) * SOURCE_REDUCTION,
		}
	};
	let level =
		(f64::from(part.wound_infection_level) + change * multiplier).min(f64::from(LEVEL_CAP));
	part.wound_infection_level = level as f32;
	if level <= 0.0 {
		part.wound_infected = false;
	}
}

fn use_up_alcohol_and_garlic(
	part: &mut PartInjury,
	multiplier: f64,
) {
	part.alcohol_level =
		(f64::from(part.alcohol_level) - ALCOHOL_USED_UP * multiplier).max(0.0) as f32;
	part.garlic_factor =
		(f64::from(part.garlic_factor) - GARLIC_USED_UP * multiplier).max(0.0) as f32;
}

/// D15: the general wound infection reads this many times the level of the most infected part, at most 100.
const GENERAL_INFECTION_PER_LEVEL: f32 = 10.0;
const GENERAL_INFECTION_CAP: f32 = 100.0;

impl Injuries {
	/// D15: the general wound infection read.
	pub fn general_wound_infection(&self) -> f32 {
		let most = BodyPart::ALL
			.iter()
			.map(|&part| self.part(part).wound_infection_level)
			.fold(0.0_f32, f32::max);
		(most * GENERAL_INFECTION_PER_LEVEL).min(GENERAL_INFECTION_CAP)
	}
}

/// The chances per update that a wound gets infected, by what covers it (D14). fitted: pooled counts of 500 samples of 3,000 updates per
/// row; per update, not per unit of the multiplier.
#[derive(Debug, Clone, Copy)]
struct OnsetHazards {
	bare: f64,
	clean_bandage: f64,
	dirty_bandage: f64,
}

/// D14: the row of the table for a wound kind, by whether the wound bleeds (`wet`).
fn hazards(
	kind: WoundKind,
	wet: bool,
	glass: bool,
) -> Option<OnsetHazards> {
	let hazard = |bare, clean_bandage, dirty_bandage| {
		Some(OnsetHazards {
			bare,
			clean_bandage,
			dirty_bandage,
		})
	};
	match (kind, wet, glass) {
		(WoundKind::DeepWound, _, true) => hazard(3.33e-4, 1.88e-4, 3.22e-4),
		(WoundKind::Scratch, false, _) => hazard(2.67e-4, 1.37e-4, 4.96e-4),
		(WoundKind::Scratch, true, _) => hazard(2.76e-4, 1.50e-4, 1.90e-4),
		(WoundKind::Cut, false, _) => hazard(5.90e-4, 2.20e-4, 5.81e-4),
		(WoundKind::Cut, true, _) => hazard(6.16e-4, 2.26e-4, 2.43e-4),
		(WoundKind::DeepWound, false, _) => hazard(6.58e-4, 2.90e-4, 5.92e-4),
		(WoundKind::DeepWound, true, _) => hazard(5.58e-4, 3.25e-4, 3.10e-4),
		_ => None,
	}
}

fn hazard_under_cover(
	hazards: OnsetHazards,
	part: &PartInjury,
) -> f64 {
	if !part.bandaged {
		hazards.bare
	} else if part.bandage_life > 0.0 {
		hazards.clean_bandage
	} else {
		hazards.dirty_bandage
	}
}

/// D14: the chance this update that the part's wound gets infected: the mean over the kinds it carries; 0 under a clean alcohol bandage, for a
/// bite (always infected), a burn, a fracture or a wound already infected.
pub fn onset_chance(part: &PartInjury) -> f64 {
	if part.wound_infected || part.wound_infection_level > 0.0 || clean_alcohol_bandage(part) {
		return 0.0;
	}
	let wet = part.bleeding_time > 0.0;
	let chances: Vec<f64> = part
		.carried_wounds()
		.filter_map(|kind| {
			hazards(kind, wet, part.has_glass).map(|row| hazard_under_cover(row, part))
		})
		.collect();
	if chances.is_empty() {
		return 0.0;
	}
	chances.iter().sum::<f64>() / chances.len() as f64
}

// pzr:dev D1702 a wound whose infection sets in starts at one update's growth, so the flag (level above 0) is not cleared at once; the original's starting level is not measured
/// D14: infects the wound when the draw (0 to 1) falls under the chance. The level starts at one update's growth so the flag is not cleared at once.
pub fn infect_on_onset(
	part: &mut PartInjury,
	draw: f64,
	multiplier: f64,
) {
	if draw < onset_chance(part) {
		part.wound_infected = true;
		part.wound_infection_level = (GROWTH * multiplier) as f32;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn infected_cut() -> PartInjury {
		PartInjury {
			cut_time: 10.0,
			wound_infected: true,
			wound_infection_level: 1.0,
			..PartInjury::default()
		}
	}

	// spec D15: a cut's level grows 1.0e-5 per update and unit of the multiplier.
	#[test]
	fn an_infected_cut_grows() {
		let mut part = infected_cut();
		update_wound_infection(
			&mut part,
			4.5,
			InfectionSources {
				power_active: false,
			},
		);
		assert!((part.wound_infection_level - (1.0 + 4.5e-5)).abs() < 1e-6);
	}

	// spec D16: alcohol on the part takes 2.0e-4 per update and unit and stops the growth.
	#[test]
	fn alcohol_lowers_the_level() {
		let mut part = infected_cut();
		part.alcohol_level = 4.0;
		update_wound_infection(
			&mut part,
			1.0,
			InfectionSources {
				power_active: false,
			},
		);
		assert!((part.wound_infection_level - (1.0 - 2.0e-4)).abs() < 1e-6);
		assert!((part.alcohol_level - (4.0 - 2.0e-4)).abs() < 1e-6);
	}

	// spec D15: a part with no wound resets the infection; a bite is infected from its first update.
	#[test]
	fn the_wound_decides_the_flag() {
		let mut healed = PartInjury {
			wound_infected: true,
			wound_infection_level: 3.0,
			..PartInjury::default()
		};
		update_wound_infection(
			&mut healed,
			1.0,
			InfectionSources {
				power_active: false,
			},
		);
		assert!(!healed.wound_infected && healed.wound_infection_level == 0.0);
		let mut bite = PartInjury {
			bite_time: 60.0,
			..PartInjury::default()
		};
		update_wound_infection(
			&mut bite,
			1.0,
			InfectionSources {
				power_active: false,
			},
		);
		assert!(bite.wound_infected);
	}

	// spec D14: a bare cut 0.60 per 1,000 updates, a clean bandage 0.23, a clean alcohol bandage none.
	#[test]
	fn the_onset_chance_follows_the_cover() {
		let bare = PartInjury {
			cut_time: 10.0,
			..PartInjury::default()
		};
		assert!((onset_chance(&bare) - 5.9e-4).abs() < 1e-9);
		let clean = PartInjury {
			bandaged: true,
			bandage_life: 4.0,
			..bare
		};
		assert!((onset_chance(&clean) - 2.2e-4).abs() < 1e-9);
		let alcohol = PartInjury {
			bandage_alcoholic: true,
			..clean
		};
		assert_eq!(onset_chance(&alcohol), 0.0);
	}
}
