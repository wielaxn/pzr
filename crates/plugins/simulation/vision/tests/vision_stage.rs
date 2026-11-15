//! The Vision stage on the scheduler: the client's cone, shape, flags and seen memory for each viewer, and the server's block for each
//! connected player (spec `spec/sim/vision.md` S1 to S3, `spec/render/vision.md` V17, V20).

use pz_core::LocalPlayerId;
use pz_stages::SimStage;
use pz_vision::ecs::components::view_radius::ViewRadius;
use pz_vision::ecs::resources::player_looks::PlayerLooks;
use pz_vision::headless::VisionHost;
use pz_vision::{FlagTimer, LookDirection, LookInputs, ViewerState};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::{FlatWorld, SquarePos};

const RADIUS: ViewRadius = ViewRadius(8);

fn field_world() -> FlatWorld {
	let mut world =
		FlatWorld::new(flat_catalog(&[("grass_0", &[], &[]), ("crate_0", &["solid"], &[])]));
	for y in 0..30 {
		for x in 0..30 {
			world = world.with_square((x, y, 0), &[FlatObject::plain("grass_0")]);
		}
	}
	world
}

fn viewer(
	player: u8,
	x: i32,
	y: i32,
) -> ViewerState {
	let mut viewer = ViewerState::on_foot(LocalPlayerId(player), SquarePos::new(x, y, 0));
	viewer.look = LookDirection::EAST;
	viewer
}

#[test]
fn the_client_chain_runs_in_the_rule_order_and_the_server_block_beside_it() {
	let host = VisionHost::new(field_world());
	assert_eq!(
		host.runner.order(SimStage::Vision),
		[
			"vision::set_look_vector",
			"vision::move_view_cone",
			"vision::remember_view_moment",
			"vision::advance_flag_timer",
			"vision::shape_view",
			"vision::work_out_sight",
			"vision::remember_seen_squares",
			"vision::publish_player_looks",
			"vision::update_server_sight",
		]
	);
}

#[test]
fn v17_the_first_frame_has_the_narrowest_cone_and_a_settled_cone_sees_ahead() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_viewer(viewer(0, 10, 15), RADIUS);
	host.step();
	assert!(host.shape_of(me).cone_degrees < 10.0);
	assert!(
		!host.field_of(me).can_see(18, 15),
		"a cone of a few degrees does not reach the far square east"
	);
	host.settle_cone(me);
	host.step();
	assert!(host.field_of(me).can_see(18, 15));
	assert!((host.shape_of(me).cone_degrees - 144.0).abs() < 0.1);
}

#[test]
fn v20_what_a_player_saw_stays_seen_after_the_player_turns_away() {
	let mut host = VisionHost::new(field_world());
	let mut state = viewer(0, 10, 15);
	let me = host.add_viewer(state.clone(), RADIUS);
	host.settle_cone(me);
	host.step();
	let ahead = SquarePos::new(18, 15, 0);
	assert!(host.is_seen(LocalPlayerId(0), ahead));
	state.look = LookDirection::WEST;
	host.set_viewer_state(me, state);
	host.step();
	assert!(!host.field_of(me).can_see(18, 15));
	assert!(host.is_seen(LocalPlayerId(0), ahead));
}

#[test]
fn two_local_players_keep_their_own_cone_and_their_own_seen_squares() {
	let mut host = VisionHost::new(field_world());
	let first = host.add_viewer(viewer(0, 10, 15), RADIUS);
	let second = host.add_viewer(viewer(1, 20, 15), RADIUS);
	host.settle_cone(first);
	host.step();
	assert!(host.cone_of(first).degrees() > 100.0);
	assert!(host.cone_of(second).degrees() < 10.0);
	assert!(host.is_seen(LocalPlayerId(1), SquarePos::new(22, 15, 0)));
	assert!(!host.is_seen(LocalPlayerId(0), SquarePos::new(28, 15, 0)));
}

#[test]
fn v20_a_player_who_sees_everything_has_every_square_in_the_area_seen() {
	let mut host = VisionHost::new(field_world());
	let mut state = viewer(0, 10, 15);
	state.sees_everything = true;
	let me = host.add_viewer(state, ViewRadius(5));
	host.step();
	assert_eq!(host.field_of(me).can_see_squares().count(), 11 * 11);
	assert!(host.is_seen(LocalPlayerId(0), SquarePos::new(5, 10, 0)));
}

#[test]
fn s2_the_server_block_follows_the_player_and_waits_while_the_map_loads() {
	let mut host = VisionHost::new(field_world());
	let start = SquarePos::new(10, 10, 0);
	let player = host.add_server_player(LocalPlayerId(0), start);
	host.set_map_loading(true);
	host.step();
	assert!(
		!host.server_sees(player, SquarePos::new(12, 10, 0)),
		"nothing is calculated while the map loads"
	);
	host.set_map_loading(false);
	host.step();
	assert!(host.server_sees(player, SquarePos::new(12, 10, 0)));
	assert!(
		!host.server_sees(player, SquarePos::new(12, 10, 1)),
		"only the player's own level is in the block"
	);
	host.move_server_player(player, SquarePos::new(20, 20, 0));
	host.step();
	assert!(host.server_sees(player, SquarePos::new(22, 20, 0)));
}

fn looking_at(look_degrees: f64) -> LookInputs {
	LookInputs {
		look_degrees,
	}
}

#[test]
fn vs1_b_a_turn_made_at_update_10_shows_in_the_shape_of_the_renewal_at_update_16() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	for _ in 0..10 {
		host.step();
	}
	assert!((host.shape_of(me).axis.world_degrees()).abs() < 1e-9, "facing east");
	// The look angle steps to the south at update 10: the renewals are at 12 (from update 7) and 16 (from update 11).
	host.set_look_inputs(me, looking_at(90.0));
	let mut seen_axis = Vec::new();
	for _ in 0..10 {
		host.step();
		seen_axis.push(host.shape_of(me).axis.world_degrees());
	}
	assert!(
		seen_axis[..6].iter().all(|degrees| degrees.abs() < 1e-9),
		"{seen_axis:?}: nothing for 6 updates"
	);
	assert!(
		(seen_axis[6] - 90.0).abs() < 1e-6,
		"{seen_axis:?}: the step shows 6 updates after the update that made it"
	);
}

#[test]
fn vs1_b_the_place_of_the_renewal_is_the_place_of_5_updates_before_it() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	for _ in 0..10 {
		host.step();
	}
	let mut state = viewer(0, 10, 15);
	state.position.x = 14.5;
	host.set_viewer_state(me, state);
	let mut seen_origin = Vec::new();
	for _ in 0..8 {
		host.step();
		seen_origin.push(host.shape_of(me).origin.x);
	}
	assert!((seen_origin[5] - 10.5).abs() < 1e-9, "{seen_origin:?}");
	assert!((seen_origin[6] - 14.5).abs() < 1e-9, "{seen_origin:?}");
}

#[test]
fn v37_f_the_players_look_is_handed_on_unlagged_with_the_lagged_view_beside_it() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	for _ in 0..10 {
		host.step();
	}
	host.set_look_inputs(me, looking_at(90.0));
	host.step();
	let looks = host.runner.resources.read::<PlayerLooks>().expect("the players' looks");
	let look = looks.of(LocalPlayerId(0)).expect("a looking viewer");
	assert!((look.look.world_degrees() - 90.0).abs() < 1e-9, "the look of this update");
	assert!(look.flagged.axis.world_degrees().abs() < 1e-9, "the flags still have the old one");
	assert!(looks.of(LocalPlayerId(1)).is_none());
}

#[test]
fn a_viewer_without_look_inputs_is_shown_its_own_look_at_once() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_viewer(viewer(0, 10, 15), RADIUS);
	host.step();
	assert_eq!(host.shape_of(me).axis, LookDirection::EAST);
}

#[test]
fn vs1_a_the_flags_of_a_looking_viewer_are_renewed_every_4_updates_from_the_first_and_hold_between()
{
	let mut host = VisionHost::new(field_world());
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	let mut renewed = Vec::new();
	for update in 0..13 {
		host.step();
		if host.runner.world.get::<&FlagTimer>(me).expect("a flag timer").is_due() {
			renewed.push(update);
		}
	}
	assert_eq!(renewed, [0, 4, 8, 12]);
}

#[test]
fn vs3_a_turn_changes_the_flags_in_one_step_at_a_renewal_and_nothing_changes_between() {
	let mut host = VisionHost::new(field_world());
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	for _ in 0..10 {
		host.step();
	}
	host.set_look_inputs(me, looking_at(90.0));
	let south = SquarePos::new(10, 21, 0);
	let east = SquarePos::new(16, 15, 0);
	let mut flags = Vec::new();
	for _ in 0..12 {
		host.step();
		let field = host.field_of(me);
		flags.push((field.can_see(east.x, east.y), field.can_see(south.x, south.y)));
	}
	let before = (true, false);
	let after = (false, true);
	assert!(flags[..6].iter().all(|flag| *flag == before), "{flags:?}: no change for 6 updates");
	assert!(flags[6..].iter().all(|flag| *flag == after), "{flags:?}: one step, and it holds");
	assert!(host.is_seen(LocalPlayerId(0), south), "the seen flag came with the can-see flag");
}

#[test]
fn vs1_a_b_at_30_updates_a_second_the_flags_are_renewed_every_2_updates_from_a_view_3_updates_old()
{
	let mut host = VisionHost::new(field_world());
	*host.runner.resources.write::<pz_entities::Time>().expect("the clock") =
		pz_entities::Time::new(30.0);
	let me = host.add_looking_viewer(viewer(0, 10, 15), looking_at(0.0), RADIUS);
	host.settle_cone(me);
	let mut renewed = Vec::new();
	for update in 0..9 {
		host.step();
		if host.runner.world.get::<&FlagTimer>(me).expect("a flag timer").is_due() {
			renewed.push(update);
		}
	}
	assert_eq!(renewed, [0, 2, 4, 6, 8]);
	// a turn made at update 9 (the look input is set before it) is seen by the first renewal that works from update 9 or later: the renewal at 12
	host.set_look_inputs(me, looking_at(90.0));
	let mut axes = Vec::new();
	for _ in 9..15 {
		host.step();
		axes.push(host.shape_of(me).axis.world_degrees());
	}
	assert!(axes[..3].iter().all(|degrees| degrees.abs() < 1e-9), "{axes:?}");
	assert!(
		(axes[3] - 90.0).abs() < 1e-6,
		"{axes:?}: updates 9, 10, 11 hold; the renewal at 12 works from update 9"
	);
}
