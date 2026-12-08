//! The attack button is a state and a swing is played once (BUG-SWING-FIX; weapon-melee PB1 to PB4): a held button swings again when the melee delay has
//! run out, a click let go before the aim state is on starts nothing, a swing is not played again when the player stops running or lets go of the aim
//! input, and a swing at nothing is not critical and finishes once. The numbers are the stock's of the harness `tests/oracle/bug_swing_shove`.

mod support;

use pz_actors::AttackReport;
use pz_animation::Animator;
use pz_player::PlayerAim;
use support::melee_game::{game_holding, let_go, melee_delay, press, reports, swing, variables};
use support::player_game::Game;

const PLUNGER: &str = "Base.Plunger";
/// The clip of a one-hand swing at nothing.
const MISS_CLIP: &str = "Bob_Attack1Hand01_Miss";

fn started(game: &Game) -> usize {
	reports(game).iter().filter(|report| matches!(report, AttackReport::Started { .. })).count()
}

fn finished(game: &Game) -> usize {
	reports(game).iter().filter(|report| matches!(report, AttackReport::Finished { .. })).count()
}

fn aim(
	game: &mut Game,
	held: bool,
) {
	let place = game.place();
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held,
		armed: true,
		point: held.then_some((place.0 + 5.0, place.1)),
	};
}

/// How far the swing's clip has played and how often a track of it started again behind that.
#[derive(Default)]
struct SwingClip {
	furthest: f32,
	restarts: u32,
}

/// A track of the clip that is this much behind the furthest one is a second start of the clip, in seconds.
const RESTART_GAP: f32 = 0.05;

impl SwingClip {
	fn watch(
		&mut self,
		game: &Game,
	) {
		let animator = game.runner.world.get::<&Animator>(game.player).expect("an animator");
		let tracks = animator.layers.iter().flat_map(|layer| &layer.nodes).flat_map(|live| &live.tracks);
		for track in tracks.filter(|track| track.clip == MISS_CLIP) {
			if track.time + RESTART_GAP < self.furthest {
				self.restarts += 1;
			}
			self.furthest = self.furthest.max(track.time);
		}
	}
}

/// Runs `updates` updates and returns the updates (counted from 0) at which a swing started and at which one finished.
fn run_counting(
	game: &mut Game,
	updates: usize,
	clip: &mut SwingClip,
) -> (Vec<usize>, Vec<usize>) {
	let (mut starts, mut finishes) = (Vec::new(), Vec::new());
	for update in 0..updates {
		game.tick();
		clip.watch(game);
		starts.extend(std::iter::repeat_n(update, started(game)));
		finishes.extend(std::iter::repeat_n(update, finished(game)));
	}
	(starts, finishes)
}

// ledger: weapon.melee.press.held.001
#[test]
fn a_button_held_for_150_updates_swings_again_as_soon_as_the_melee_delay_has_run_out() {
	let Some(mut game) = game_holding(PLUNGER, false) else {
		return;
	};
	press(&mut game);
	let (mut starts, mut delay_ran_out) = (Vec::new(), Vec::new());
	for update in 0..300 {
		let before = melee_delay(&game);
		game.tick();
		if started(&game) > 0 {
			starts.push(update);
		}
		if before > 0.0 && melee_delay(&game) == 0.0 {
			delay_ran_out.push(update);
		}
	}
	assert!(starts.len() >= 4, "swing starts at {starts:?}");
	for (start, ran_out) in starts[1..].iter().zip(&delay_ran_out) {
		assert!(start - ran_out <= 1, "the swing starts as the delay runs out: starts {starts:?}, delay out {delay_ran_out:?}");
	}
}

// ledger: weapon.melee.press.held.001
#[test]
fn a_button_let_go_before_the_aim_state_is_on_starts_nothing_then_or_later() {
	let Some(mut game) = game_holding(PLUNGER, false) else {
		return;
	};
	aim(&mut game, false);
	for _ in 0..40 {
		game.tick();
	}
	press(&mut game);
	for _ in 0..5 {
		game.tick();
	}
	let_go(&mut game);
	aim(&mut game, true);
	let (starts, _) = run_counting(&mut game, 80, &mut SwingClip::default());
	assert!(starts.is_empty(), "swing starts at {starts:?}");
}

/// Presses the button with the aim input off, turns the aim input on five updates later and returns the update the aim state came on and the
/// update a swing started at (counted from the aim input).
fn aim_on_and_first_swing(running: bool) -> Option<(Option<usize>, Option<usize>)> {
	let mut game = game_holding(PLUNGER, false)?;
	if running {
		game.keys("E", true, false);
	}
	aim(&mut game, false);
	for _ in 0..40 {
		game.tick();
	}
	press(&mut game);
	for _ in 0..5 {
		game.tick();
	}
	aim(&mut game, true);
	let (mut aim_on, mut first_start) = (None, None);
	for update in 0..40 {
		game.tick();
		let on = game.runner.world.get::<&pz_player::Aiming>(game.player).expect("aiming").0;
		if aim_on.is_none() && on {
			aim_on = Some(update);
		}
		if first_start.is_none() && started(&game) > 0 {
			first_start = Some(update);
		}
	}
	Some((aim_on, first_start))
}

// ledger: weapon.melee.press.held.001
#[test]
fn a_button_that_is_down_when_the_aim_state_turns_on_swings_at_that_update() {
	let Some((aim_on, first_start)) = aim_on_and_first_swing(false) else {
		return;
	};
	assert!(aim_on.is_some(), "the aim state comes on");
	assert_eq!(first_start, aim_on, "the swing starts in the update the aim state comes on");
}

// ledger: weapon.melee.press.held.001
#[test]
fn a_button_that_is_down_when_the_aim_state_turns_on_while_running_swings_at_that_update_too() {
	let Some((aim_on, first_start)) = aim_on_and_first_swing(true) else {
		return;
	};
	assert!(aim_on.is_some(), "the aim state comes on");
	assert_eq!(first_start, aim_on, "the swing starts in the update the aim state comes on");
}

// ledger: weapon.melee.press.once.001
#[test]
fn stopping_the_run_during_the_swing_does_not_play_it_again() {
	let Some(mut game) = game_holding(PLUNGER, false) else {
		return;
	};
	game.keys("E", true, false);
	for _ in 0..40 {
		game.tick();
	}
	press(&mut game);
	let mut clip = SwingClip::default();
	let mut starts = Vec::new();
	let mut finishes = Vec::new();
	for update in 0..120 {
		game.tick();
		let_go(&mut game);
		if update == 12 {
			game.keys("", false, false);
		}
		clip.watch(&game);
		starts.extend(std::iter::repeat_n(update, started(&game)));
		finishes.extend(std::iter::repeat_n(update, finished(&game)));
	}
	assert_eq!(starts, [0], "swing starts");
	assert_eq!(finishes.len(), 1, "finish events at {finishes:?}");
	assert!((33..=40).contains(&finishes[0]), "the swing ends 33 to 37 updates after it began: {finishes:?}");
	assert_eq!(clip.restarts, 0, "the clip of the swing starts once");
}

// ledger: weapon.melee.press.once.001
#[test]
fn letting_go_of_the_aim_input_and_stopping_the_run_long_after_does_not_play_the_swing_again() {
	let Some(mut game) = game_holding(PLUNGER, false) else {
		return;
	};
	game.keys("E", true, false);
	for _ in 0..40 {
		game.tick();
	}
	press(&mut game);
	let mut clip = SwingClip::default();
	let mut starts = Vec::new();
	for update in 0..260 {
		game.tick();
		let_go(&mut game);
		if update == 5 {
			aim(&mut game, false);
		}
		if update == 150 {
			game.keys("", false, false);
		}
		clip.watch(&game);
		starts.extend(std::iter::repeat_n(update, started(&game)));
	}
	assert_eq!(starts, [0], "swing starts");
	assert_eq!(clip.restarts, 0, "the clip of the swing starts once");
}

// ledger: weapon.melee.press.finish.001
#[test]
fn forty_swings_at_nothing_are_never_critical_and_finish_once_each() {
	let Some(mut game) = game_holding(PLUNGER, false) else {
		return;
	};
	for number in 0..40 {
		let seen = swing(&mut game);
		assert!(!seen.critical, "swing {number} is critical: {seen:?}");
		let ends = seen.reports.iter().filter(|report| matches!(report, AttackReport::Finished { .. })).count();
		assert_eq!(ends, 1, "swing {number} finishes {ends} times: {seen:?}");
	}
	assert!(!variables(&game).flag("CriticalHit"));
}
