//! A player whose action state ignores movement takes the gait from the keys and moves nothing (player-states PS15, player-traversal TV4,
//! TV16): the animation reads the held gait, the position stays where it is until the state is left.

mod support;

use support::{PlayerApp, compass, floor_with};

use pz_player::logic::keys::MoveKeys;
use pz_player::{Gait, Locomotion, Side, VaultTravel};

fn set_ignored(
	app: &mut PlayerApp,
	ignored: bool,
) {
	app.runner.world.get::<&mut Locomotion>(app.player).expect("locomotion").movement_ignored =
		ignored;
}

fn gait(app: &PlayerApp) -> Option<Gait> {
	app.runner.world.get::<&Locomotion>(app.player).expect("locomotion").gait
}

#[test]
fn the_keys_give_the_gait_and_move_nothing_while_movement_is_ignored() {
	let mut app = PlayerApp::new(floor_with(&[]), (30.5, 30.5));
	app.hold(compass("E"), true, false);
	for _ in 0..30 {
		app.tick();
	}
	assert_eq!(gait(&app), Some(Gait::Run));
	set_ignored(&mut app, true);
	let held_at = app.place();
	for _ in 0..30 {
		app.tick();
	}
	assert_eq!(app.place(), held_at, "the player did not move");
	assert_eq!(gait(&app), Some(Gait::Run), "the gait is still the keys'");
	set_ignored(&mut app, false);
	for _ in 0..10 {
		app.tick();
	}
	assert!(app.place().0 > held_at.0 + 0.1, "the player moves again once the state is left");
}

/// Measured in a vault whose keys were let go of half way (golden `stop_run_d`): the gait stayed run to the last update of the state, and in the
/// first update outside it the keys were read again.
#[test]
fn a_vault_keeps_its_gait_when_the_keys_are_let_go_of_and_reads_them_after_it() {
	let mut app = PlayerApp::new(floor_with(&[]), (30.5, 30.5));
	app.hold(compass("E"), true, false);
	for _ in 0..30 {
		app.tick();
	}
	{
		let mut locomotion =
			app.runner.world.get::<&mut Locomotion>(app.player).expect("locomotion");
		locomotion.movement_ignored = true;
		locomotion.vault = Some(VaultTravel {
			side: Side::East,
		});
	}
	app.hold(MoveKeys::default(), false, false);
	for _ in 0..30 {
		app.tick();
	}
	assert_eq!(gait(&app), Some(Gait::Run), "the release is not seen in the vault");
	{
		let mut locomotion =
			app.runner.world.get::<&mut Locomotion>(app.player).expect("locomotion");
		locomotion.movement_ignored = false;
		locomotion.vault = None;
	}
	app.tick();
	assert_eq!(gait(&app), None, "the keys are read again in the first update outside it");
}
