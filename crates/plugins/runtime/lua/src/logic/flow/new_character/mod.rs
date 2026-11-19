//! The new character of a solo game, made in the build's character step from the description the screens filled (spec/sim/live-start.md LS7 step 10, LS9,
//! LS15 to LS17; spec/sim/player-creation.md PS1): the player is made and dressed, the traits and boosts become levels (each step fires `LevelPerk`),
//! the profession's and the traits' recipes are added, the player is put at the centre of the start square facing south-east, and `OnNewGame(player,
//! square)` fires, after which the shipped Lua hands out the starting items. The start is also registered as a zombie-free place (LS11).

mod clothes;
mod inputs;
mod recipes;
mod skills;
mod zombie_free;

use pz_actors::CharacterSpec;
use pz_actors::creation::start_weight::start_weight;
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::ecs::components::nutrition::Nutrition;
use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_lua::{LuaError, Value};
use pz_lua_classes::support::client::started_world::StartPlace;
use pz_lua_classes::support::host::Host;
use pz_lua_classes::support::recipe_members::check_auto_learn;
use pz_lua_classes::support::start_arguments::{character_value, square_value};

use self::clothes::dress_from_description;
use self::inputs::{CreationInputs, read_inputs};
use self::recipes::append_granted_recipes;
use self::skills::{plan_for, raise_skills};
use self::zombie_free::register_zombie_free_start;
use super::context::FlowContext;
use crate::logic::host::EventError;

const EVENT_CREATE_LIVING_CHARACTER: &str = "OnCreateLivingCharacter";
const EVENT_NEW_GAME: &str = "OnNewGame";
/// A new character stands at the middle of its square.
const SQUARE_CENTRE: f64 = 0.5;
/// The way a new character faces: south-east (live-start LS9).
const START_FACING: f64 = std::f64::consts::FRAC_PI_4;

// pzr:dev D299 the start building is not marked explored and the berry and mushroom kinds are not drawn
/// Makes the character of local player 0 and fires its events. A host with no sim API (no world for a character to live in) makes none, and `OnNewGame`
/// fires with no player.
pub fn make_new_character(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(api) = cx.api else {
		return cx.fire(EVENT_NEW_GAME, &[]);
	};
	let inputs = read_inputs(cx);
	let host = api.host();
	let player = spawn_player(cx, host, &inputs.place)?;
	register_zombie_free_start(cx, host, &inputs.place);
	let player_value = character_value(host, cx.lua, player)?;
	dress_from_description(host, &cx.client.wardrobe, player);
	give_attached_list(host, player);
	let mut errors = cx
		.fire(EVENT_CREATE_LIVING_CHARACTER, &[player_value.clone(), inputs.description.clone()])?;
	errors.extend(apply_traits(cx, host, player, &player_value, &inputs)?);
	append_granted_recipes(cx, host, player, &inputs);
	let square = square_value(host, cx.lua, inputs.place.x, inputs.place.y, inputs.place.z)?;
	errors.extend(cx.fire(EVENT_NEW_GAME, &[player_value, square])?);
	let _ = check_auto_learn(host, player);
	Ok(errors)
}

/// The character at the centre of the start square, facing south-east; it is local player 0. It is made in the world the game plays in: the entity the
/// Lua holds is the one the simulation moves.
fn spawn_player(
	cx: &FlowContext<'_>,
	host: &Host,
	place: &StartPlace,
) -> Result<Entity, LuaError> {
	let mut world =
		host.world_mut().map_err(|why| LuaError::host(format!("the world is busy: {}", why.0)))?;
	let player = world.spawn_character(CharacterSpec::default());
	let _ = world.insert_part(player, Facing(START_FACING));
	let _ = world.insert_part(
		player,
		Position {
			x: f64::from(place.x) + SQUARE_CENTRE,
			y: f64::from(place.y) + SQUARE_CENTRE,
			level: place.z,
		},
	);
	drop(world);
	cx.client.local_player.set(Some(player));
	Ok(player)
}

/// The group of attached-item locations a person's attached list is made for (belt, holsters, back: the Lua builds its locations).
const PERSON_ATTACHED_GROUP: &str = "Human";

/// The played character has its attached list from the start, so the belt, holster and back slots take items (the stock's player accepts `setAttachedItem` with no
/// call to `initAttachedItems`: spec sim/held-items.md HI13, measured by the states `attach_*` of `held_items.lua`).
fn give_attached_list(
	host: &Host,
	player: Entity,
) {
	let Ok(mut world) = host.world_mut() else {
		return;
	};
	if let Ok(inventory) = world.inventory_of(player) {
		world.items_mut().init_attached(inventory, PERSON_ATTACHED_GROUP);
	}
}

/// PS3, PS6: the traits of the list go on the character, the weight follows them, and the levels are raised step by step.
fn apply_traits(
	cx: &FlowContext<'_>,
	host: &Host,
	player: Entity,
	player_value: &Value,
	inputs: &CreationInputs,
) -> Result<Vec<EventError>, LuaError> {
	let ids = inputs.trait_ids();
	if let Ok(mut world) = host.world_mut() {
		let _ =
			world.change_known_traits(player, |known| *known = KnownTraits::from_identifiers(&ids));
		let weight = start_weight(&ids);
		let _ = world.change_part(player, |held: &mut Nutrition| held.weight_kg = weight);
	}
	raise_skills(cx, host, player, player_value, &plan_for(inputs))
}
