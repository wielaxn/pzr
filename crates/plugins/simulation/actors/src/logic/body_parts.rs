//! The injuries of a character's body parts (spec movement-combat V1, V5, V6, V7).
//!
//! Only what the movement rules read is held: the injury times, the flags and the added pain of each of the 17 parts.
//! The Lua names of the parts (`BodyPartType.Torso_Upper`) are the interface scripts call, so [`BodyPart::from_name`]
//! spells them as the game does.

pub mod short_text;

use short_text::ShortText;

/// One of the 17 body parts, in the game's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyPart {
	HandLeft,
	HandRight,
	ForearmLeft,
	ForearmRight,
	UpperArmLeft,
	UpperArmRight,
	TorsoUpper,
	TorsoLower,
	Head,
	Neck,
	Groin,
	UpperLegLeft,
	UpperLegRight,
	LowerLegLeft,
	LowerLegRight,
	FootLeft,
	FootRight,
}

/// How many body parts there are.
pub const BODY_PART_COUNT: usize = 17;

impl BodyPart {
	/// Every part, in the game's order.
	pub const ALL: [BodyPart; BODY_PART_COUNT] = [
		BodyPart::HandLeft,
		BodyPart::HandRight,
		BodyPart::ForearmLeft,
		BodyPart::ForearmRight,
		BodyPart::UpperArmLeft,
		BodyPart::UpperArmRight,
		BodyPart::TorsoUpper,
		BodyPart::TorsoLower,
		BodyPart::Head,
		BodyPart::Neck,
		BodyPart::Groin,
		BodyPart::UpperLegLeft,
		BodyPart::UpperLegRight,
		BodyPart::LowerLegLeft,
		BodyPart::LowerLegRight,
		BodyPart::FootLeft,
		BodyPart::FootRight,
	];

	/// The name Lua uses (`BodyPartType.Hand_L`).
	pub fn name(self) -> &'static str {
		match self {
			BodyPart::HandLeft => "Hand_L",
			BodyPart::HandRight => "Hand_R",
			BodyPart::ForearmLeft => "ForeArm_L",
			BodyPart::ForearmRight => "ForeArm_R",
			BodyPart::UpperArmLeft => "UpperArm_L",
			BodyPart::UpperArmRight => "UpperArm_R",
			BodyPart::TorsoUpper => "Torso_Upper",
			BodyPart::TorsoLower => "Torso_Lower",
			BodyPart::Head => "Head",
			BodyPart::Neck => "Neck",
			BodyPart::Groin => "Groin",
			BodyPart::UpperLegLeft => "UpperLeg_L",
			BodyPart::UpperLegRight => "UpperLeg_R",
			BodyPart::LowerLegLeft => "LowerLeg_L",
			BodyPart::LowerLegRight => "LowerLeg_R",
			BodyPart::FootLeft => "Foot_L",
			BodyPart::FootRight => "Foot_R",
		}
	}

	/// The key of the text that names the part to the player (the data file `IG_UI` has one per part, in the game's order).
	// pzr:dev D481 the player-facing name of each part is the text of the health-panel key for it; which key the original uses for a part is not measured
	pub fn display_text_key(self) -> &'static str {
		match self {
			BodyPart::HandLeft => "IGUI_health_Left_Hand",
			BodyPart::HandRight => "IGUI_health_Right_Hand",
			BodyPart::ForearmLeft => "IGUI_health_Left_Forearm",
			BodyPart::ForearmRight => "IGUI_health_Right_Forearm",
			BodyPart::UpperArmLeft => "IGUI_health_Left_Upper_Arm",
			BodyPart::UpperArmRight => "IGUI_health_Right_Upper_Arm",
			BodyPart::TorsoUpper => "IGUI_health_Upper_Torso",
			BodyPart::TorsoLower => "IGUI_health_Lower_Torso",
			BodyPart::Head => "IGUI_health_Head",
			BodyPart::Neck => "IGUI_health_Neck",
			BodyPart::Groin => "IGUI_health_Groin",
			BodyPart::UpperLegLeft => "IGUI_health_Left_Thigh",
			BodyPart::UpperLegRight => "IGUI_health_Right_Thigh",
			BodyPart::LowerLegLeft => "IGUI_health_Left_Shin",
			BodyPart::LowerLegRight => "IGUI_health_Right_Shin",
			BodyPart::FootLeft => "IGUI_health_Left_Foot",
			BodyPart::FootRight => "IGUI_health_Right_Foot",
		}
	}

	/// The part with this Lua name.
	pub fn from_name(name: &str) -> Option<BodyPart> {
		BodyPart::ALL.into_iter().find(|part| part.name() == name)
	}

	/// The part's place in [`BodyPart::ALL`].
	pub fn index(self) -> usize {
		self as usize
	}
}

/// The health of a part no wound has touched (injury-medicine P1).
pub const FULL_PART_HEALTH: f32 = 100.0;

/// The injury state of one part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartInjury {
	/// The part's own health, 0 to 100 (injury-medicine P1); the body's overall health follows the parts' (P2).
	pub health: f32,
	pub scratch_time: f32,
	pub cut_time: f32,
	pub burn_time: f32,
	pub deep_wound_time: f32,
	pub bite_time: f32,
	pub fracture_time: f32,
	pub stitch_time: f32,
	/// Seconds the part bleeds for; 0 when it does not bleed (zombie-behaviour F6: a laceration and a bite bleed, a scratch does not).
	pub bleeding_time: f32,
	/// The bleeding flag: the Bleeding moodle counts the parts that have it (injury-medicine M3).
	pub bleeding: bool,
	/// The wound is flagged zombie-infected (injury-medicine W1: every bite is, a laceration sometimes, a scratch rarely).
	pub zombie_infected: bool,
	/// A stitched wound has no bleeding time (injury-medicine D5).
	pub stitched: bool,
	/// The wound is infected by something other than the zombie infection (injury-medicine D14 to D16).
	pub wound_infected: bool,
	/// How far the wound infection has grown, 0 to 10 (injury-medicine D15).
	pub wound_infection_level: f32,
	/// Alcohol on the part; it lowers the wound infection and is used up (injury-medicine D16).
	pub alcohol_level: f32,
	/// Garlic on the part; it lowers the wound infection and is used up (injury-medicine D16).
	pub garlic_factor: f32,
	/// What is left of the bandage's life; at 0 it is dirty (injury-medicine D13).
	pub bandage_life: f32,
	/// The bandage was soaked in alcohol (injury-medicine D16).
	pub bandage_alcoholic: bool,
	/// The part carried a wound at an earlier update, so its first update is past (injury-medicine D1, D12).
	pub wound_was_seen: bool,
	/// Pain added by injuries; it falls a little every update (V7).
	pub additional_pain: f32,
	pub bandaged: bool,
	pub splinted: bool,
	/// How well the splint holds (0 to 10 and beyond; V6 limits the use to 8).
	pub splint_factor: f32,
	/// The deep-wound flag (separate from the deep-wound time).
	pub deep_wounded: bool,
	pub has_glass: bool,
	pub has_bullet: bool,
	/// The wound flags, apart from the times: a wound made by a script call or a landing sets its flag, a bandage clears the cut flag while the
	/// cut's time goes on (injury-medicine D4).
	pub scratched: bool,
	pub cut: bool,
	pub bitten: bool,
	/// The part is marked fake-infected (the infection option 7, player-danger DG12).
	pub fake_infected: bool,
	/// The kind of the bandage on the part, and the item of the splint (what the treatment actions put there).
	pub bandage_type: ShortText,
	pub splint_item: ShortText,
	/// Per-part numbers the actions and the update rules share.
	pub stiffness: f32,
	pub wetness: f32,
	pub plantain_factor: f32,
	pub comfrey_factor: f32,
	/// A burn needs washing, and when it was last washed.
	// pzr:dev D1233 no rule of the engine makes a burn dirty: the flag is what a script set
	pub burn_needs_washing: bool,
	pub last_time_burn_washed: f32,
	/// The experience flags: true once for each wound when it is made, cleared when it is treated (player-danger DG13a).
	// pzr:dev D1734 the experience flags are set by kind of wound (bandage: all but a fracture, stitch: a cut and a deep wound, splint: a fracture); the spec says only that a wound sets them once
	pub bandage_xp_due: bool,
	pub stitch_xp_due: bool,
	pub splint_xp_due: bool,
	/// The player treating the part (multiplayer lock; empty in single player).
	pub manipulating_username: ShortText,
}

impl Default for PartInjury {
	fn default() -> Self {
		PartInjury {
			health: FULL_PART_HEALTH,
			scratch_time: 0.0,
			cut_time: 0.0,
			burn_time: 0.0,
			deep_wound_time: 0.0,
			bite_time: 0.0,
			fracture_time: 0.0,
			stitch_time: 0.0,
			bleeding_time: 0.0,
			bleeding: false,
			zombie_infected: false,
			stitched: false,
			wound_infected: false,
			wound_infection_level: 0.0,
			alcohol_level: 0.0,
			garlic_factor: 0.0,
			bandage_life: 0.0,
			bandage_alcoholic: false,
			wound_was_seen: false,
			additional_pain: 0.0,
			bandaged: false,
			splinted: false,
			splint_factor: 0.0,
			deep_wounded: false,
			has_glass: false,
			has_bullet: false,
			scratched: false,
			cut: false,
			bitten: false,
			fake_infected: false,
			bandage_type: ShortText::default(),
			splint_item: ShortText::default(),
			stiffness: 0.0,
			wetness: 0.0,
			plantain_factor: 0.0,
			comfrey_factor: 0.0,
			burn_needs_washing: false,
			last_time_burn_washed: 0.0,
			bandage_xp_due: false,
			stitch_xp_due: false,
			splint_xp_due: false,
			manipulating_username: ShortText::default(),
		}
	}
}

impl PartInjury {
	/// V1: whether the part counts as injured for the torso, head and neck terms: a scratch, cut, burn, bite or fracture
	/// time above 0, a bullet or the deep-wound flag. A deep-wound time alone does not count.
	pub fn counts_as_injured(&self) -> bool {
		self.scratch_time > 0.0
			|| self.cut_time > 0.0
			|| self.burn_time > 0.0
			|| self.bite_time > 0.0
			|| self.fracture_time > 0.0
			|| self.has_bullet
			|| self.deep_wounded
	}
}

/// V6: a deep-wound time between 0 and this is raised to it by the first update.
const DEEP_WOUND_TIME_FLOOR: f32 = 3.0;
/// V7: added pain falls by this much times the update multiplier at every update.
const PAIN_DECAY_PER_MULTIPLIER: f32 = 0.005;

/// The injuries of all 17 parts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Injuries {
	parts: [PartInjury; BODY_PART_COUNT],
}

impl Injuries {
	/// A body with no injuries.
	pub fn new() -> Injuries {
		Injuries::default()
	}

	/// The injuries of one part.
	pub fn part(
		&self,
		part: BodyPart,
	) -> &PartInjury {
		&self.parts[part.index()]
	}

	/// The injuries of one part, to change them.
	pub fn part_mut(
		&mut self,
		part: BodyPart,
	) -> &mut PartInjury {
		&mut self.parts[part.index()]
	}

	/// V6: raises every deep-wound time that is above 0 and below 3 to 3.
	pub fn raise_short_deep_wounds(&mut self) {
		for part in &mut self.parts {
			if part.deep_wound_time > 0.0 && part.deep_wound_time < DEEP_WOUND_TIME_FLOOR {
				part.deep_wound_time = DEEP_WOUND_TIME_FLOOR;
			}
		}
	}

	/// V7: every part's added pain falls by 0.005 times the update multiplier, not below 0 (the floor is not measured:
	/// the cases lose at most 0.0675 of a pain of 10 or more, or start from 0).
	pub fn decay_added_pain(
		&mut self,
		update_multiplier: f32,
	) {
		let decay = PAIN_DECAY_PER_MULTIPLIER * update_multiplier;
		for part in &mut self.parts {
			part.additional_pain = (part.additional_pain - decay).max(0.0);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn lua_names_find_their_parts() {
		assert_eq!(BodyPart::from_name("Torso_Upper"), Some(BodyPart::TorsoUpper));
		assert_eq!(BodyPart::from_name("ForeArm_R"), Some(BodyPart::ForearmRight));
		assert_eq!(BodyPart::from_name("Elbow"), None);
		for part in BodyPart::ALL {
			assert_eq!(BodyPart::from_name(part.name()), Some(part));
		}
	}

	#[test]
	fn every_part_has_its_own_display_text_key() {
		let mut keys: Vec<_> = BodyPart::ALL.iter().map(|part| part.display_text_key()).collect();
		keys.sort_unstable();
		keys.dedup();
		assert_eq!(keys.len(), BODY_PART_COUNT);
		assert_eq!(BodyPart::UpperLegLeft.display_text_key(), "IGUI_health_Left_Thigh");
	}

	#[test]
	fn short_deep_wounds_are_raised_to_three_and_long_ones_stay() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::Groin).deep_wound_time = 0.5;
		injuries.part_mut(BodyPart::Head).deep_wound_time = 5.0;
		injuries.raise_short_deep_wounds();
		assert_eq!(injuries.part(BodyPart::Groin).deep_wound_time, 3.0);
		assert_eq!(injuries.part(BodyPart::Head).deep_wound_time, 5.0);
		assert_eq!(injuries.part(BodyPart::Neck).deep_wound_time, 0.0);
	}

	// Spec V7: three updates at multiplier 4.5 took 0.0675 off the pain.
	#[test]
	fn three_updates_at_4_5_take_0_0675_off_added_pain() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::UpperLegLeft).additional_pain = 50.0;
		for _ in 0..3 {
			injuries.decay_added_pain(4.5);
		}
		let pain = injuries.part(BodyPart::UpperLegLeft).additional_pain;
		assert!((50.0 - pain - 0.0675).abs() < 1e-4, "{pain}");
	}

	#[test]
	fn a_deep_wound_time_alone_does_not_make_a_part_count_as_injured() {
		let timed = PartInjury {
			deep_wound_time: 4.0,
			..PartInjury::default()
		};
		assert!(!timed.counts_as_injured());
		let flagged = PartInjury {
			deep_wounded: true,
			..timed
		};
		assert!(flagged.counts_as_injured());
	}
}
