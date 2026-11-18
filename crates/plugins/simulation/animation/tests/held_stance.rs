//! What the hands hold reaches the animation (held-items HI1 to HI5): through the scheduler, a player with a two-handed bat in both hands stands
//! in the bat's idle, a rifle, a handgun and a sledgehammer in theirs, and a bag in the hand plays the bag's arm clip over the idle.

mod support;

use pz_actors::logic::held_hands::{HandsHeld, RANGED_WEAPON_VARIABLE, WEAPON_VARIABLE};
use pz_actors::{CharacterVariables, Inventory};
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_facing};

const SETTLE_UPDATES: usize = 40;

/// A settled game whose player holds `primary`, and `secondary` (`same` for the primary item again), with the weapon variables the hand events
/// write.
fn game_holding(
	primary: &str,
	secondary: Option<&str>,
) -> Option<Game> {
	let mut game = game_facing(PlayerSpeedSource::ClipTravel, 0.0)?;
	let scripts = ItemEnvironment::load_install(&oracle_install().ok()?).ok()?;
	let inventory =
		game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let weapon = {
		let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
		let first = scripts.make_item(&mut items, primary).expect("a script");
		let second = match secondary {
			Some("same") => Some(first),
			Some(name) => Some(scripts.make_item(&mut items, name).expect("a script")),
			None => None,
		};
		items.set_hand(inventory, Hand::Primary, Some(first));
		items.set_hand(inventory, Hand::Secondary, second);
		HandsHeld::of_inventory(&items, inventory).weapon_type(&items)
	};
	let mut script = CharacterVariables::default();
	script.set_text(WEAPON_VARIABLE, weapon.map_or("", |kind| kind.as_text()));
	script.set_flag(RANGED_WEAPON_VARIABLE, weapon.is_some_and(|kind| kind.is_ranged()));
	game.runner.world.insert_one(game.player, script).expect("the script variables");
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	Some(game)
}

/// The clips the animator plays with a weight above a tenth, over every layer.
fn heavy_clips(game: &Game) -> Vec<String> {
	let animator = game.runner.world.get::<&pz_animation::Animator>(game.player).expect("animator");
	let mut clips = Vec::new();
	for live in animator.layers.iter().flat_map(|layer| &layer.nodes) {
		for track in &live.tracks {
			if live.weight() * track.share > 0.1 {
				clips.push(track.clip.clone());
			}
		}
	}
	clips
}

fn text(
	game: &Game,
	name: &str,
) -> String {
	game.runner
		.world
		.get::<&pz_animation::AnimationVariables>(game.player)
		.expect("variables")
		.text(name)
}

#[test]
fn bare_hands_play_the_plain_idle_with_empty_weapon_and_masks() {
	let Some(game) = game_facing(PlayerSpeedSource::ClipTravel, 0.0).map(|mut game| {
		for _ in 0..SETTLE_UPDATES {
			game.tick();
		}
		game
	}) else {
		return;
	};
	assert_eq!(text(&game, "Weapon"), "");
	assert_eq!(
		(text(&game, "RightHandMask"), text(&game, "LeftHandMask")),
		(String::new(), String::new())
	);
	assert!(game.flag("canShoveWPrimary") && game.flag("canShoveWSecondary"));
	assert!(heavy_clips(&game).iter().any(|clip| clip == "Bob_Idle"));
}

#[test]
fn a_typed_weapon_stance_plays_its_own_idle() {
	let cases = [
		("Base.BaseballBat", Some("same"), "2handed", "Bob_IdleBat"),
		("Base.Sledgehammer", Some("same"), "heavy", "Bob_Idle2H_Heavy"),
		("Base.Pistol", None, "handgun", "Bob_IdleHandgun"),
		("Base.HuntingRifle", Some("same"), "firearm", "Bob_IdleRifle"),
		("Base.SpearCrafted", Some("same"), "spear", "Bob_IdleBat"),
		("Base.BaseballBat", None, "1handed", "Bob_Idle"),
	];
	for (item, secondary, weapon, clip) in cases {
		let Some(game) = game_holding(item, secondary) else {
			return;
		};
		assert_eq!(text(&game, "Weapon"), weapon, "{item}");
		assert!(
			heavy_clips(&game).iter().any(|played| played == clip),
			"{item}: {:?}",
			heavy_clips(&game)
		);
	}
}

#[test]
fn a_bag_in_the_hand_sets_the_arm_mask_and_plays_the_bag_clip_over_the_idle() {
	let Some(game) = game_holding("Base.Bag_DuffelBag", None) else {
		return;
	};
	assert_eq!(text(&game, "Weapon"), "");
	assert_eq!(text(&game, "RightHandMask"), "holdingbagright");
	assert!(!game.flag("canShoveWPrimary") && game.flag("canShoveWSecondary"));
	let clips = heavy_clips(&game);
	assert!(
		clips.iter().any(|clip| clip == "Bob_Idle_Bag")
			&& clips.iter().any(|clip| clip == "Bob_Idle"),
		"{clips:?}"
	);
}

#[test]
fn a_torch_in_the_hand_plays_the_torch_arm_clip() {
	let Some(game) = game_holding("Base.Torch", None) else {
		return;
	};
	assert_eq!(text(&game, "RightHandMask"), "HoldingTorchRight");
	assert!(
		heavy_clips(&game).iter().any(|clip| clip == "Bob_IdleFlashLight"),
		"{:?}",
		heavy_clips(&game)
	);
}

/// HI-M: the clip of largest weight after 40 updates of a walk and of a sprint, for each typed stance.
#[test]
fn a_typed_weapon_stance_plays_its_own_walk_and_sprint_clips() {
	let cases = [
		("Base.BaseballBat", Some("same"), "Bob_WalkBat", "Bob_Sprint_Bat"),
		("Base.Sledgehammer", Some("same"), "Bob_Walk2H_Heavy", "Bob_Sprint2H_Heavy"),
		("Base.Pistol", None, "Bob_WalkHandgun", "Bob_Sprint_Handgun"),
		("Base.HuntingRifle", Some("same"), "Bob_WalkRifle", "Bob_Sprint_Rifle"),
		("Base.SpearCrafted", Some("same"), "Bob_WalkBat", "Bob_Sprint_Bat"),
	];
	for (item, secondary, walk, sprint) in cases {
		for (gait_clip, run, sprinting) in [(walk, false, false), (sprint, false, true)] {
			let Some(mut game) = game_holding(item, secondary) else {
				return;
			};
			game.keys("E", run, sprinting);
			for _ in 0..SETTLE_UPDATES {
				game.tick();
			}
			assert!(
				heavy_clips(&game).iter().any(|clip| clip == gait_clip),
				"{item}: {gait_clip} in {:?}",
				heavy_clips(&game)
			);
		}
	}
}
