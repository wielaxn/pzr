//! The recipes a character knows: learning one, asking whether one is known, and the check that learns the recipes a skill level unlocks
//! (spec/sim/player-creation.md PS5).

use pz_actors::creation::auto_learn::SkillLevels;
use pz_actors::ecs::components::known_recipes::KnownRecipes;
use pz_actors::ecs::components::skills::Skills;
use pz_actors::perks::Perk;
use pz_entities::hecs::Entity;
use pz_lua::{Exception, Return, Value};

use crate::support::builder::ClassBuilder;
use crate::support::character_calls::player;
use crate::support::host::{Host, fail};
use crate::support::params::{TEXT, nothing};

/// A character's skills as the auto-learn rule reads them.
struct CharacterLevels {
	skills: Skills,
	inventive: bool,
}

impl SkillLevels for CharacterLevels {
	fn level(
		&self,
		perk: Perk,
	) -> i32 {
		i32::from(self.skills.level(perk))
	}

	fn is_inventive(&self) -> bool {
		self.inventive
	}
}

/// Learns every recipe the character's skill levels unlock and the character does not know yet.
pub fn check_auto_learn(
	host: &Host,
	character: Entity,
) -> Result<(), Exception> {
	let levels = CharacterLevels {
		skills: host.world()?.part(character).map_err(fail)?,
		inventive: ["base:inventive", "base:inventive_prof"]
			.iter()
			.any(|id| host.has_trait(character, id).unwrap_or(false)),
	};
	let table = host.client().auto_learn.borrow();
	let mut world = host.world_mut()?;
	for name in table.learnable(&levels) {
		world.change_part(character, |known: &mut KnownRecipes| known.learn(name)).map_err(fail)?;
	}
	Ok(())
}

/// Adds the recipe members to `IsoGameCharacter`.
pub fn recipe_members(b: ClassBuilder) -> ClassBuilder {
	b.method("learnRecipe", &[TEXT], "void", |c| {
		let (handle, name) = (player(c)?, c.text(0)?.to_owned());
		c.host
			.world_mut()?
			.change_part(handle, |known: &mut KnownRecipes| known.learn(&name))
			.map_err(fail)?;
		nothing()
	})
	.method("isRecipeActuallyKnown", &[TEXT], "boolean", |c| {
		let known: KnownRecipes = c.host.world()?.part(player(c)?).map_err(fail)?;
		Ok(Return::Bool(known.knows(c.text(0)?)))
	})
		// pzr:dev D301 getKnownRecipes and the known traits list answer a copy of the list: adding to it teaches nothing
	.method("getKnownRecipes", &[], "ArrayList", |c| {
		let known: KnownRecipes = c.host.world()?.part(player(c)?).map_err(fail)?;
		let names = known.names().iter().map(|name| Value::text(name)).collect();
		Ok(c.host.client().lists.make("ArrayList", names))
	})
}
