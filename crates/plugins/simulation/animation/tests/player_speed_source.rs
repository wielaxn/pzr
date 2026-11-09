//! The player's step reads the clips' travel behind the `PlayerSpeedSource` switch (animation-clips AC17, client-rates G2): through the
//! scheduler, with the generic and the player's animation plugins. The default stays the fitted lines.

mod support;

use pz_player::PlayerSpeedSource;
use pz_player::logic::gait::Gait;
use support::player_game::game;

#[test]
fn the_clips_move_the_player_as_fast_as_the_fitted_lines_within_three_percent() {
	for (label, run, sprint, gait) in [
		("walk", false, false, Gait::Walk),
		("run", true, false, Gait::Run),
		("sprint", false, true, Gait::Sprint),
	] {
		let Some(mut fitted) = game(PlayerSpeedSource::FittedLines) else {
			return;
		};
		let Some(mut clips) = game(PlayerSpeedSource::ClipTravel) else {
			return;
		};
		fitted.hold(run, sprint);
		clips.hold(run, sprint);
		let line = fitted.speed_after(6);
		let travel = clips.speed_after(6);
		let reference = clips.fitted(gait);
		eprintln!(
			"{label}: fitted lines {line:.4}, clips {travel:.4}, line for the player's variables {reference:.4}"
		);
		assert!((line / reference - 1.0).abs() < 0.03, "{label}: the default is the fitted line");
		assert!(
			(travel / reference - 1.0).abs() < 0.03,
			"{label}: clips {travel} against {reference}"
		);
	}
}
