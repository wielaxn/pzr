//! The recipes of the new character: those its profession and its traits grant, appended after the ones its levels learned
//! (spec/sim/player-creation.md PS5).

use pz_actors::ecs::components::known_recipes::KnownRecipes;
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_data_characters::character_definitions::{CharacterDefinition, DefinitionKind};
use pz_entities::hecs::Entity;
use pz_lua_classes::support::host::Host;

use super::inputs::CreationInputs;
use crate::logic::flow::context::FlowContext;

/// PS5: the profession's recipes first, then those of each trait the character has now, in the order of its traits; none is dropped as a duplicate.
pub fn append_granted_recipes(
	cx: &FlowContext<'_>,
	host: &Host,
	player: Entity,
	inputs: &CreationInputs,
) {
	let Ok(mut world) = host.world_mut() else {
		return;
	};
	let held: KnownTraits = world.part(player).unwrap_or_default();
	let book = cx.client.definitions.borrow();
	let profession = inputs.profession.iter().collect::<Vec<&CharacterDefinition>>();
	let traits = held
		.identifiers()
		.iter()
		.filter_map(|id| book.position_of(DefinitionKind::Trait, id))
		.map(|at| &book.traits[at].definition);
	let granted: Vec<&String> =
		profession.into_iter().chain(traits).flat_map(|d| &d.granted_recipes).collect();
	let _ = world.change_part(player, |known: &mut KnownRecipes| {
		granted.iter().for_each(|name| known.append(name));
	});
}
