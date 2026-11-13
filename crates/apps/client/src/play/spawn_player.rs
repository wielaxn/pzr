//! The local player's character: the entity a game plays, in the place its game puts it. A game started from the menu plays the character the creation
//! screens made, the entity the Lua holds ([`give_played_body`] gives it the parts it moves with); the other starts play a default one.

use pz_actors::ecs::components::character::new_character;
use pz_actors::logic::movement::gear::SHOES_LOCATION;
use pz_actors::placement::Position;
use pz_actors::{CharacterSpec, LocalPlayer};
use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{AnimationLibrary, animation_bundle, person_twist};
use pz_audio::LocalListener;
use pz_core::LocalPlayerId;
use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{ContainerId, ItemStore};
use pz_player::player_movement;
use pz_render_shared::projection::FollowedPosition;

use crate::play::animation_data::PLAYER_KIND;

/// The way the player faces when a game starts: the resting direction of a standing player, south-east (client-rates T1).
pub const START_FACING: f64 = std::f64::consts::FRAC_PI_4;

/// The shoes the default player starts in. The speeds of the stock were measured on a shod player (client-rates G2: walk variable 0.8, run 0.65);
/// a barefoot one has 0.629 and 0.5015.
const STARTING_SHOES: &str = "Base.Shoes_Black";

/// The default local player's character, standing at `at` in black shoes, heard from, animated when the app holds the animation data: what a start with no
/// creation screens plays (`pzr play`, `pzr script`, `pzr connect`).
pub fn spawn_default_player(
	runner: &mut Runner,
	at: FollowedPosition,
	install: &std::path::Path,
) -> Entity {
	let bundle = {
		let mut items =
			runner.resources.write::<ItemStore>().expect("the actors plugin's item store");
		let bundle = new_character(&mut items, CharacterSpec::default());
		// pzr:dev D092 a player not made by the creation screens starts in black shoes: the starting clothing is the character creation's
		put_on_default_shoes(&mut items, install, bundle.7.container);
		bundle
	};
	let player = runner.world.spawn(bundle);
	give_played_body(runner, player, at);
	player
}

/// Gives `player` the parts of a played body: where it stands, the ears of the local listener, the player's movement and, when the app holds the animation
/// data, the animation. The character keeps what it is already made of (the creation screens' character brings its own traits, skills and items).
pub fn give_played_body(
	runner: &mut Runner,
	player: Entity,
	at: FollowedPosition,
) {
	let place = Position {
		x: at.x,
		y: at.y,
		level: at.level as i32,
	};
	runner
		.world
		.insert(player, (place, LocalListener(LocalPlayerId(0)), LocalPlayer))
		.expect("the player exists");
	runner.world.insert(player, player_movement(START_FACING)).expect("the player exists");
	let animation = runner
		.resources
		.read::<AnimationLibrary>()
		.and_then(|library| animation_bundle(&library, PLAYER_KIND, player_defaults()));
	if let Some(animation) = animation {
		runner.world.insert(player, animation).expect("the player exists");
		runner.world.insert(player, person_twist()).expect("the player exists");
	}
}

fn put_on_default_shoes(
	items: &mut ItemStore,
	install: &std::path::Path,
	inventory: ContainerId,
) {
	let worn = ItemEnvironment::load_install(install)
		.and_then(|scripts| scripts.make_item(items, STARTING_SHOES));
	match worn {
		Ok(shoes) => items.wear_at(inventory, SHOES_LOCATION, shoes),
		Err(why) => eprintln!("WARNING: the player starts barefoot: {why}"),
	}
}
