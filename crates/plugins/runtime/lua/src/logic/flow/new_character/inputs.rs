//! What the new character is made from: the start place, the description the screens filled, the traits they chose and the profession
//! (spec/sim/player-creation.md PS1, PS2).

use pz_actors::experience::ProfessionBoosts;
use pz_data_characters::character_definitions::{CharacterDefinition, DefinitionKind};
use pz_lua::Value;
use pz_lua_classes::support::client::class_constants::identifier_of;
use pz_lua_classes::support::client::started_world::StartPlace;

use crate::logic::flow::context::FlowContext;

/// The inputs of the new-game step.
pub struct CreationInputs {
	pub place: StartPlace,
	/// The survivor description object the screens filled (`getWorld():getLuaPlayerDesc()`); nil when no screen made one.
	pub description: Value,
	/// The definitions of the traits the screens chose (the screen's list: the player's choices and the free traits of the profession), in order.
	pub trait_definitions: Vec<CharacterDefinition>,
	pub profession: Option<CharacterDefinition>,
	/// The description's boost map (PS2): what the profession boosts.
	pub description_boosts: ProfessionBoosts,
}

impl CreationInputs {
	/// The registered identifiers of the chosen traits, in order.
	pub fn trait_ids(&self) -> Vec<String> {
		self.trait_definitions.iter().map(|definition| definition.type_id.clone()).collect()
	}
}

/// Reads the inputs from the client state: the place is the one the Lua wrote at `OnInitWorld`.
pub fn read_inputs(cx: &FlowContext<'_>) -> CreationInputs {
	let setup = cx.client.setup.borrow();
	let survivor = cx.client.survivor.borrow();
	CreationInputs {
		place: StartPlace::from_position(setup.position),
		description: setup.player_description.clone().unwrap_or(Value::Nil),
		trait_definitions: chosen_traits(cx, &setup.traits),
		profession: chosen_profession(cx, survivor.profession.as_ref().map(|(_, text)| text)),
		description_boosts: survivor.boosts.clone(),
	}
}

fn chosen_traits(
	cx: &FlowContext<'_>,
	values: &[Value],
) -> Vec<CharacterDefinition> {
	let book = cx.client.definitions.borrow();
	values
		.iter()
		.filter_map(|value| identifier_of(cx.lua, value))
		.filter_map(|text| book.position_of_text(DefinitionKind::Trait, &text))
		.map(|at| book.traits[at].definition.clone())
		.collect()
}

fn chosen_profession(
	cx: &FlowContext<'_>,
	printed: Option<&String>,
) -> Option<CharacterDefinition> {
	let book = cx.client.definitions.borrow();
	let at = book.position_of_text(DefinitionKind::Profession, printed?)?;
	Some(book.professions[at].definition.clone())
}
