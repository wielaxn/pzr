//! The trait questions of a character: which identifier a `CharacterTrait` constant stands for, `hasTrait`, and the trait-based abilities the start
//! path asks (spec/sim/player-creation.md PS3, PS4; spec/data/character-definitions.md).

use pz_data_characters::character_definitions::DefinitionKind;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::definition_calls::type_id_arg;
use crate::support::params::class;

const TRAIT: &str = "CharacterTrait";
const INVENTIVE: [&str; 2] = ["base:inventive", "base:inventive_prof"];

/// The registered identifier of the trait constant given as argument `index`: the simulation's own constants name theirs, the others are found in the
/// definitions of the install.
pub fn trait_identifier_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<String, Exception> {
	if let Some(known) = c.enum_value_arg(index).ok().and_then(|value| value.character_trait()) {
		return Ok(known.identifier().to_owned());
	}
	type_id_arg(c, DefinitionKind::Trait, index)
}

/// Adds the trait members to `IsoGameCharacter`.
pub fn trait_members(b: ClassBuilder) -> ClassBuilder {
	b.method("hasTrait", &[class(TRAIT)], "boolean", |c| {
		let id = trait_identifier_arg(c, 0)?;
		Ok(Return::Bool(c.host.has_trait(player(c)?, &id)?))
	})
	.method("isInventive", &[], "boolean", |c| {
		let handle = player(c)?;
		let has = |id: &&str| c.host.has_trait(handle, id).unwrap_or(false);
		Ok(Return::Bool(INVENTIVE.iter().any(has)))
	})
}
