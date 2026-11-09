//! The local player's character: the entity a game plays, in the place its game puts it.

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
use pz_items::food::WorldAgeHours;
use pz_items::inventory::ItemStore;
use pz_player::player_movement;
use pz_render_shared::projection::FollowedPosition;

use crate::play::animation_data::PLAYER_KIND;

/// The way the player faces when a game starts: the resting direction of a standing player, south-east (client-rates T1).
pub const START_FACING: f64 = std::f64::consts::FRAC_PI_4;

/// The shoes the player starts in. The speeds of the stock were measured on a shod player (client-rates G2: walk variable 0.8, run 0.65);
/// a barefoot one has 0.629 and 0.5015.
const STARTING_SHOES: &str = "Base.Shoes_Black";

/// The local player's character, standing at `at`, heard from, in shoes when the install's item scripts can make them, animated when
/// the app holds the animation data.
pub fn spawn_player(
	runner: &mut Runner,
	at: FollowedPosition,
	install: &std::path::Path,
) -> Entity {
	let bundle = {
		let mut items =
			runner.resources.write::<ItemStore>().expect("the actors plugin's item store");
		let bundle = new_character(&mut items, CharacterSpec::default());
		// pzr:dev D092 the player starts in black shoes whatever the profession; the starting clothing is the character creation's, a later slice of the player plugin
		match put_on_shoes(&mut items, install, bundle.7.container) {
			Ok(()) => {}
			Err(why) => eprintln!("WARNING: the player starts barefoot: {why}"),
		}
		bundle
	};
	let place = Position {
		x: at.x,
		y: at.y,
		level: at.level as i32,
	};
	let player = runner.world.spawn(bundle);
	runner
		.world
		.insert(player, (place, LocalListener(LocalPlayerId(0)), LocalPlayer))
		.expect("the player was just made");
	runner.world.insert(player, player_movement(START_FACING)).expect("the player was just made");
	let animation = runner
		.resources
		.read::<AnimationLibrary>()
		.and_then(|library| animation_bundle(&library, PLAYER_KIND, player_defaults()));
	if let Some(animation) = animation {
		runner.world.insert(player, animation).expect("the player was just made");
		runner.world.insert(player, person_twist()).expect("the player was just made");
	}
	player
}

fn put_on_shoes(
	items: &mut ItemStore,
	install: &std::path::Path,
	inventory: pz_items::inventory::ContainerId,
) -> Result<(), String> {
	let scripts = ItemEnvironment::load_install(install)?;
	let shoes = scripts.make_item(items, STARTING_SHOES, WorldAgeHours(0.0))?;
	items.wear_at(inventory, SHOES_LOCATION, shoes);
	Ok(())
}
