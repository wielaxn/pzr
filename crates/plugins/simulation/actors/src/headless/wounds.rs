//! The wounds and treatments a script makes on a character's parts, with the draws of the host (spec injury-medicine W1, W4, D4, D5, D7).

use pz_entities::hecs::Entity;

use super::{CharacterHost, HostError};
use crate::ecs::components::known_traits::KnownTraits;
use crate::ecs::resources::options::SimOptions;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::new_wound::{Healer, WoundSetting};
use crate::logic::body_health::script_wounds::{ScriptWound, make_script_wound};
use crate::logic::body_health::zombie_infection::{
	Infection, draw_duration_hours, infection_traits_of,
};
use crate::logic::body_parts::{BodyPart, Injuries};

/// The parts a scratch on window glass can land on: the hands, forearms and upper arms.
const WINDOW_SCRATCH_PARTS: [BodyPart; 6] = [
	BodyPart::HandLeft,
	BodyPart::HandRight,
	BodyPart::ForearmLeft,
	BodyPart::ForearmRight,
	BodyPart::UpperArmLeft,
	BodyPart::UpperArmRight,
];

impl CharacterHost {
	/// Makes `wound` on the part of the character, with the severity and transmission options of the world and the character's healing trait.
	pub fn make_wound(
		&mut self,
		character: Entity,
		part: BodyPart,
		wound: ScriptWound,
	) -> Result<(), HostError> {
		let danger = self
			.runner
			.resources
			.read::<SimOptions>()
			.expect("the options")
			.danger;
		let healer = self
			.part::<KnownTraits>(character)
			.map_or(Healer::Ordinary, |known| Healer::of_traits(&known));
		let setting = WoundSetting {
			healer,
			injury_severity: danger.injury_severity,
			transmission: danger.transmission,
			mortality: danger.mortality,
		};
		let mut injuries = self.runner.world.get::<&mut Injuries>(character)?;
		make_script_wound(
			injuries.part_mut(part),
			part,
			wound,
			&setting,
			&mut self.rng,
		);
		Ok(())
	}

	/// `BodyDamage:setScratchedWindow`: a scratch on window glass on one of the character's arms or hands, drawn by the world.
	pub fn make_window_scratch(&mut self, character: Entity) -> Result<(), HostError> {
		let part = WINDOW_SCRATCH_PARTS[self.rng.below(WINDOW_SCRATCH_PARTS.len() as u64) as usize];
		self.make_wound(character, part, ScriptWound::WindowScratch)
	}

	/// `BodyDamage:setInfected`: the character's zombie infection starts now, with a duration drawn by the world's `Mortality` option and the
	/// character's traits, or is taken away.
	pub fn set_infected(&mut self, character: Entity, infected: bool) -> Result<(), HostError> {
		let mortality = self
			.runner
			.resources
			.read::<SimOptions>()
			.expect("the options")
			.danger
			.mortality;
		let known = self.part::<KnownTraits>(character).ok();
		let duration = draw_duration_hours(
			mortality,
			infection_traits_of(known.as_ref()),
			&mut self.rng,
		);
		let mut body = self.runner.world.get::<&mut BodyHealth>(character)?;
		if !infected {
			body.infection = Infection::default();
		} else if !body.infection.infected {
			body.infection = Infection {
				infected: true,
				start_hours: body.hours_survived,
				duration_hours: duration.unwrap_or_default(),
				fever_falling: false,
			};
		}
		Ok(())
	}
}
