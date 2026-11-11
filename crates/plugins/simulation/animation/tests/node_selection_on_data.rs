//! The node a variable set selects in the stock player and zombie sets (animation-state AS11 on the data, before the oracle trace).

mod support;

use pz_animation::AnimationVariables;
use pz_animation::install::load_animation_library;
use pz_animation::logic::node_selection::choose_nodes;
use pz_animation::logic::player_variables::{PlayerFacts, apply_player_variables, player_defaults};
use pz_player::Gait;
use support::media;

fn names(
	library: &pz_animation::AnimationLibrary,
	kind: &str,
	state: &str,
	variables: &AnimationVariables,
) -> Vec<String> {
	let nodes = &library.kind(kind).unwrap().set.state(state).unwrap().nodes;
	choose_nodes(nodes, variables).into_iter().map(|index| nodes[index].name.clone()).collect()
}

fn player(
	gait: Option<Gait>,
	sneaking: bool,
) -> AnimationVariables {
	let mut variables = player_defaults();
	apply_player_variables(
		&mut variables,
		&PlayerFacts {
			gait,
			sneaking,
			walk_variable: 0.8,
			run_variable: 0.65,
			walk_injury: 0.0,
			turning_around: false,
			target_twist: 0.0,
			momentum: 1.0,
		},
	);
	variables
}

#[test]
fn the_unarmed_player_gets_the_default_locomotion_nodes() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["player", "zombie"]).unwrap();
	assert_eq!(names(&library, "player", "idle", &player(None, false)), ["Idle"]);
	assert_eq!(
		names(&library, "player", "movement", &player(Some(Gait::Walk), false)),
		["defaultWalk"]
	);
	assert_eq!(names(&library, "player", "run", &player(Some(Gait::Run), false)), ["defaultRun"]);
	assert_eq!(
		names(&library, "player", "sprint", &player(Some(Gait::Sprint), false)),
		["defaultSprint"]
	);
}

#[test]
fn sneaking_and_a_weapon_choose_other_nodes_and_a_turn_around_chooses_none_of_the_walk() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).unwrap();
	assert_eq!(names(&library, "player", "idle", &player(None, true)), ["sneakidle"]);
	assert_eq!(
		names(&library, "player", "movement", &player(Some(Gait::Walk), true)),
		["sneakWalk"]
	);
	let mut armed = player(Some(Gait::Walk), false);
	armed.set_text("Weapon", "handgun");
	assert_eq!(names(&library, "player", "movement", &armed), ["walkhandgun"]);
	let mut turning = player(Some(Gait::Walk), false);
	turning.set_flag("isTurningAround", true);
	assert!(
		names(&library, "player", "movement", &turning).is_empty(),
		"the walk waits while the turn-around plays"
	);
}

#[test]
fn the_zombie_gait_node_is_named_by_the_walk_type() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["zombie"]).unwrap();
	for (walk_type, node) in
		[("1", "walktoward1"), ("4", "walktoward4"), ("slow2", "zombieWalkSlow2")]
	{
		let mut variables = AnimationVariables::default();
		variables.set_text("zombieWalkType", walk_type);
		assert_eq!(names(&library, "zombie", "walktoward", &variables), [node]);
	}
}

/// PH3: the sneaking walk node plays at the speed of the variable `sneakLimpSpeedScale`: 0.6 for a sneaking walker with a leg injury,
/// 1 for the same walker uninjured.
#[test]
fn the_sneak_walk_node_plays_at_the_limp_scale() {
	let Some(media) = media() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).unwrap();
	let nodes = &library.kind("player").unwrap().set.state("movement").unwrap().nodes;
	let speed_with_injury = |injury: f32| {
		let mut variables = player_defaults();
		apply_player_variables(
			&mut variables,
			&PlayerFacts {
				gait: Some(Gait::Walk),
				sneaking: true,
				walk_variable: 0.8,
				run_variable: 0.65,
				walk_injury: injury,
				turning_around: false,
				target_twist: 0.0,
				momentum: 1.0,
			},
		);
		let chosen = choose_nodes(nodes, &variables);
		assert_eq!(nodes[chosen[0]].name, "sneakWalk");
		pz_animation::logic::node_speed::node_speed(&nodes[chosen[0]], &variables, || 0.5)
	};
	assert_eq!(speed_with_injury(0.0), 1.0);
	assert_eq!(speed_with_injury(0.215), 0.6);
	assert_eq!(speed_with_injury(1.0), 0.6);
}
