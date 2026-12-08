//! The moodle levels the played character has, handed to the client state for the moodle panels (spec/ui/body-and-moodles.md BM1, BM8).

use pz_actors::moodles::MoodleType;
use pz_lua_classes::support::client::moodle_kind::MoodleKind;
use pz_lua_classes::support::client::moodle_levels::MoodleLevels;

use super::context::FlowContext;

/// Reads every modelled moodle of the local player's character from the game and stores the levels for the panels. Before a character is played, or while the game
/// is not in the host (inside an update), nothing is read and the levels stay as they were (a test may put its own there).
pub fn share_moodle_levels(cx: &FlowContext<'_>) {
	if let Some(levels) = read_levels(cx) {
		cx.client.moodle_levels.set(Some(levels));
	}
}

fn read_levels(cx: &FlowContext<'_>) -> Option<MoodleLevels> {
	let player = cx.client.local_player.get()?;
	let host = cx.api?.host();
	let world = host.world().ok()?;
	let mut levels = MoodleLevels::default();
	for moodle in MoodleType::ALL {
		let level = world.moodle_level(player, moodle).ok()?;
		levels.set(MoodleKind::of_actor(moodle), level);
	}
	Some(levels)
}
