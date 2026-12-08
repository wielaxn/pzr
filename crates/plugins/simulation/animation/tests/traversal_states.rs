//! The action machine enters and leaves the traversal states on the install's data, with the variables they set and clear, ignored movement
//! and the events of their nodes (player-traversal TV5, TV16, TV30 to TV37, TV40, TV42; player-states PS2 to PS6, PS15).

mod support;

use pz_animation::{
	ActionMachine, AnimationEvent, AnimationVariables, FiredEvents, ReportedEvents,
};
use pz_actors::body_health::body_state::BodyHealth;
use pz_entities::{In, Plugin, PluginCtx, ResMut};
use pz_player::{HandDropCause, HandRequest, HandRequests, Locomotion, PlayerSpeedSource, Separation};
use pz_stages::SimStage;
use support::player_game::{Game, game_with_plugins};

/// Every update's events, as `(tick, event)`.
#[derive(Default)]
struct Heard(Vec<(usize, AnimationEvent)>);

#[derive(Default)]
struct Ticks(usize);

fn listen(
	fired: In<FiredEvents>,
	mut heard: ResMut<Heard>,
	mut ticks: ResMut<Ticks>,
) {
	let tick = ticks.0;
	ticks.0 += 1;
	heard.0.extend(fired.0.iter().cloned().map(|event| (tick, event)));
}

struct Listener;

impl Plugin for Listener {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Heard::default());
		ctx.resources.insert(Ticks::default());
		ctx.add_system(SimStage::Vision, listen);
	}
}

struct Trial {
	game: Game,
}

impl Trial {
	fn new() -> Option<Trial> {
		let game = game_with_plugins(PlayerSpeedSource::ClipTravel, 0.0, None, |app| {
			app.add_plugin(Listener);
		})?;
		Some(Trial {
			game,
		})
	}

	fn tick(&mut self) {
		self.game.tick();
	}

	fn ticks(
		&mut self,
		count: usize,
	) {
		for _ in 0..count {
			self.tick();
		}
	}

	fn state(&self) -> String {
		self.game
			.runner
			.world
			.get::<&ActionMachine>(self.game.player)
			.expect("machine")
			.0
			.current
			.clone()
	}

	fn variables(&self) -> AnimationVariables {
		(*self.game.runner.world.get::<&AnimationVariables>(self.game.player).expect("variables"))
			.clone()
	}

	fn set_flag(
		&mut self,
		name: &str,
		value: bool,
	) {
		self.game
			.runner
			.world
			.get::<&mut AnimationVariables>(self.game.player)
			.expect("variables")
			.set_flag(name, value);
	}

	/// The player's body dies; the animation's dead flag follows the body each update.
	fn kill(&mut self) {
		self.game
			.runner
			.world
			.get::<&mut BodyHealth>(self.game.player)
			.expect("body health")
			.death
			.dead = true;
	}

	fn set_text(
		&mut self,
		name: &str,
		value: &str,
	) {
		self.game
			.runner
			.world
			.get::<&mut AnimationVariables>(self.game.player)
			.expect("variables")
			.set_text(name, value);
	}

	fn report(
		&mut self,
		event: &str,
	) {
		self.game
			.runner
			.world
			.get::<&mut ReportedEvents>(self.game.player)
			.expect("events")
			.report(event);
	}

	fn ignores_movement(&self) -> bool {
		self.game
			.runner
			.world
			.get::<&Locomotion>(self.game.player)
			.expect("locomotion")
			.movement_ignored
	}

	fn force_sprint(
		&mut self,
		on: bool,
	) {
		self.game
			.runner
			.world
			.get::<&mut Locomotion>(self.game.player)
			.expect("locomotion")
			.toggles
			.force_sprint = on;
	}

	fn force_sprint_on(&self) -> bool {
		self.game
			.runner
			.world
			.get::<&Locomotion>(self.game.player)
			.expect("locomotion")
			.toggles
			.force_sprint
	}

	fn solid(&self) -> bool {
		self.game.runner.world.get::<&Separation>(self.game.player).expect("separation").solid
	}

	/// Holds a gait going east until the machine has settled in its state.
	fn run_east(
		&mut self,
		run: bool,
		sprint: bool,
	) {
		self.game.keys("E", run, sprint);
		self.ticks(90);
	}

	/// Ticks until the state is `state`, at most `limit` updates; the number of updates it took.
	fn until_state(
		&mut self,
		state: &str,
		limit: usize,
	) -> usize {
		for count in 1..=limit {
			self.tick();
			if self.state().eq_ignore_ascii_case(state) {
				return count;
			}
		}
		panic!("never in {state} in {limit} updates: {} {:?}", self.state(), self.variables());
	}

	/// How many updates the machine stays in `state` once it is in it, counting the update it entered in.
	fn stay_in(
		&mut self,
		state: &str,
		limit: usize,
	) -> usize {
		let mut count = 1;
		while self.state().eq_ignore_ascii_case(state) {
			assert!(
				count <= limit,
				"still in {state} after {limit} updates: {:?}",
				self.variables()
			);
			self.tick();
			count += 1;
		}
		count - 1
	}

	fn heard(
		&self,
		name: &str,
	) -> Vec<usize> {
		let heard = self.game.runner.resources.read::<Heard>().expect("the listener");
		heard.0.iter().filter(|(_, event)| event.name == name).map(|(tick, _)| *tick).collect()
	}

	fn place(&self) -> (f64, f64) {
		self.game.place()
	}

	/// What the movement and the events asked of the hands so far.
	fn hand_requests(&self) -> Vec<HandRequest> {
		self.game.runner.resources.read::<HandRequests>().expect("the requests").0.clone()
	}
}

fn trial() -> Option<Trial> {
	Trial::new()
}

#[test]
fn a_run_into_a_fence_vaults_for_26_or_27_updates_and_goes_on_running() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(true, false);
	assert_eq!(trial.state(), "run");
	trial.report("EventClimbFence");
	assert_eq!(trial.until_state("climbFence", 2), 1);
	let variables = trial.variables();
	assert!(variables.flag("ClimbingFence") && variables.flag("VaultOverRun"));
	assert!(!variables.flag("VaultOverSprint") && !variables.flag("ClimbFenceStarted"));
	assert_eq!(variables.text("ClimbFenceOutcome"), "success");
	assert!(trial.ignores_movement(), "the keys move nothing in the vault");
	assert!(!trial.solid(), "not collidable until the half of the clip");
	let entry_place = trial.place();
	let updates = trial.stay_in("climbFence", 40);
	assert!((26..=27).contains(&updates), "{updates} updates");
	assert_eq!(trial.place(), entry_place, "nothing but the clip's own travel moves it (TRV2)");
	assert_eq!(trial.state(), "run", "the gait goes on");
	let variables = trial.variables();
	assert!(!variables.flag("ClimbingFence") && !variables.flag("VaultOverRun"));
	assert!(
		!variables.flag("ClimbFenceFinished") && variables.text("ClimbFenceOutcome").is_empty()
	);
	assert!(!trial.ignores_movement() && trial.solid());
	assert_eq!(
		trial.heard("SetCollidable").len(),
		1,
		"the half of the clip says it is collidable again"
	);
}

#[test]
fn a_sprint_into_a_fence_vaults_for_20_updates_and_goes_on_sprinting() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(false, true);
	assert_eq!(trial.state(), "sprint");
	trial.report("EventClimbFence");
	trial.until_state("climbFence", 2);
	let variables = trial.variables();
	assert!(variables.flag("VaultOverSprint") && !variables.flag("VaultOverRun"));
	let updates = trial.stay_in("climbFence", 40);
	// The rule gives 20 and the stock's vaults are within one update of it (TV3, F2); the update the clip's first step is taken in is the
	// open point (TRV2 checks it against the stock's logs).
	assert!((19..=20).contains(&updates), "{updates} updates");
	assert_eq!(trial.state(), "sprint");
	assert_eq!(trial.hand_requests(), vec![], "a successful vault drops nothing (weapon-equip WE17)");
}

#[test]
fn a_walk_with_the_interact_key_hops_in_90_updates_by_the_start_and_end_clips() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(false, false);
	assert_eq!(trial.state(), "movement");
	trial.report("EventClimbFence");
	trial.until_state("climbFence", 2);
	let variables = trial.variables();
	assert!(!variables.flag("VaultOverRun") && !variables.flag("VaultOverSprint"));
	trial.ticks(10);
	assert_eq!(trial.state(), "climbFence", "the start clip plays first");
	assert!(!trial.variables().flag("ClimbFenceStarted"));
	let updates = 10 + 1 + trial.stay_in("climbFence", 120);
	assert!((89..=91).contains(&updates), "{updates} updates");
	assert_eq!(trial.state(), "movement", "the walk goes on");
	assert_eq!(trial.hand_requests(), vec![], "a successful vault drops nothing (weapon-equip WE17)");
}

#[test]
fn the_stumble_of_a_sprint_ends_in_a_get_up_and_switches_the_sprint_off() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(false, true);
	trial.set_text("ClimbFenceOutcome", "fall");
	trial.report("EventClimbFence");
	trial.until_state("climbFence", 2);
	trial.force_sprint(true);
	trial.ticks(2);
	assert!(trial.force_sprint_on(), "the sprint is on until the stumble lands");
	trial.ticks(28);
	assert_eq!(trial.heard("VaultSprintFallLanded").len(), 1, "a tenth of the stumble clip");
	assert!(!trial.force_sprint_on(), "the stumble costs the sprint");
	trial.set_flag("fallOnFront", true);
	trial.set_flag("ClimbFenceFinished", true);
	trial.tick();
	assert_eq!(trial.state(), "getup", "the finished stumble on the front");
}

/// A stumble over a fence at `attempt` updates after the start: whether it dropped the hands, and the update (counted from the report of the fence) of the
/// request and of the landing of a sprint stumble.
struct Stumble {
	drops: usize,
	request_at: Option<usize>,
	landed_at: Option<usize>,
}

/// Runs one sprint stumble; the update it starts at differs by `attempt`, so the draws differ (the draws are seeded by the update).
fn sprint_stumble(attempt: usize) -> Option<Stumble> {
	let mut trial = trial()?;
	trial.ticks(attempt);
	trial.run_east(false, true);
	trial.set_text("ClimbFenceOutcome", "fall");
	trial.report("EventClimbFence");
	let mut stumble = Stumble {
		drops: 0,
		request_at: None,
		landed_at: None,
	};
	for update in 0..40 {
		trial.tick();
		if stumble.request_at.is_none() && !trial.hand_requests().is_empty() {
			stumble.request_at = Some(update);
		}
		if stumble.landed_at.is_none() && !trial.heard("VaultSprintFallLanded").is_empty() {
			stumble.landed_at = Some(update);
		}
	}
	stumble.drops = trial.hand_requests().iter().filter(|request| is_stumble_drop(request)).count();
	Some(stumble)
}

/// The most attempts the search for a stumble that drops the hands takes (the odds are 1 in 16 each).
const MOST_ATTEMPTS: usize = 150;

/// The hands are dropped at the start of the climb, never at the landing of a sprint stumble (weapon-equip WE16, measured: 21 of 22 sprint stumbles kept them;
/// the drop is 1 in (4 + Nimble) then 1 in 4; the rate over many draws is the test of `stumble_drops_hands`).
#[test]
fn a_stumble_drops_the_hands_at_the_start_of_the_climb_and_not_at_the_landing() {
	for attempt in 0..MOST_ATTEMPTS {
		let Some(stumble) = sprint_stumble(attempt) else {
			return;
		};
		let landed = stumble.landed_at.expect("a tenth of the stumble clip");
		match stumble.request_at {
			None => assert_eq!(stumble.drops, 0, "a stumble that does not drop asks nothing, not even at the landing"),
			Some(at) => {
				assert_eq!(stumble.drops, 1, "one request");
				assert!(at < landed, "the request at update {at} comes before the landing at {landed}");
				return;
			}
		}
	}
	panic!("no stumble in {MOST_ATTEMPTS} dropped the hands");
}

fn is_stumble_drop(request: &HandRequest) -> bool {
	matches!(
		request,
		HandRequest::DropHands {
			cause: HandDropCause::Stumble,
			..
		}
	)
}

#[test]
fn a_vault_over_a_drop_leaves_by_the_gait_and_falls_on_the_next_update() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(true, false);
	trial.set_text("ClimbFenceOutcome", "falling");
	trial.report("EventClimbFence");
	trial.until_state("climbFence", 2);
	trial.set_flag("bFalling", true);
	trial.ticks(5);
	assert_eq!(trial.state(), "climbFence", "the state is left on the finish flag only");
	trial.set_flag("ClimbFenceFinished", true);
	trial.until_state("falling", 3);
}

#[test]
fn a_vault_with_a_rope_beyond_climbs_down_it() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbFence");
	trial.until_state("climbFence", 2);
	trial.set_flag("ClimbFenceFinished", true);
	trial.set_flag("CanClimbDownRope", true);
	trial.tick();
	assert_eq!(trial.state(), "climbdownrope");
	assert!(trial.variables().flag("ClimbRope") && trial.ignores_movement());
}

#[test]
fn a_window_climb_takes_83_updates_and_ends_standing() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbWindow");
	trial.until_state("climbwindow", 2);
	assert!(trial.ignores_movement() && trial.solid(), "ignored, and still collidable");
	let variables = trial.variables();
	assert_eq!(variables.text("ClimbWindowOutcome"), "success");
	assert!(!variables.flag("ClimbWindowStarted"));
	let updates = trial.stay_in("climbwindow", 120);
	assert!((82..=84).contains(&updates), "{updates} updates");
	assert_eq!(trial.state(), "idle");
	assert!(trial.variables().text("ClimbWindowOutcome").is_empty());
}

#[test]
fn a_tall_wall_takes_150_updates_to_climb_and_113_to_fail() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbWall");
	trial.until_state("climbwall", 2);
	let updates = trial.stay_in("climbwall", 200);
	assert!((149..=151).contains(&updates), "{updates} updates for a success");
	assert_eq!(trial.state(), "idle");
	trial.set_text("ClimbFenceOutcome", "fail");
	trial.report("EventClimbWall");
	trial.until_state("climbwall", 2);
	let updates = trial.stay_in("climbwall", 200);
	assert!((112..=114).contains(&updates), "{updates} updates for a fail");
}

#[test]
fn a_ladder_climb_gets_on_loops_and_gets_off_by_its_own_event() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbLadder");
	trial.until_state("climbLadder", 2);
	assert_eq!(trial.variables().text("ladderDirection"), "Up");
	assert!(trial.ignores_movement() && !trial.solid());
	let mut updates = 1;
	while !trial.variables().flag("climbLadderLoop") {
		trial.tick();
		updates += 1;
		assert!(updates < 60, "the get-on clip never ended");
	}
	assert!((36..=37).contains(&updates), "{updates} updates of the get-on clip");
	trial.ticks(10);
	assert_eq!(trial.state(), "climbLadder", "the loop goes on while the climb has height to rise");
	trial.set_flag("climbLadderLoop", false);
	trial.set_flag("climbLadderEnd", true);
	let mut off = 0;
	while trial.state() == "climbLadder" {
		trial.tick();
		off += 1;
		assert!(off < 200, "the get-off clip never ended");
	}
	assert!((130..=133).contains(&off), "{off} updates of the get-off clip");
	assert_eq!(trial.state(), "idle");
	assert_eq!(trial.heard("EventClimbLadderStop").len(), 1);
	assert!(trial.solid() && !trial.ignores_movement());
	assert!(trial.variables().text("ladderDirection").is_empty());
}

#[test]
fn the_direction_keys_swap_the_ladder_states_and_keep_the_climb() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbLadder");
	trial.until_state("climbLadder", 2);
	trial.ticks(40);
	assert!(trial.variables().flag("climbLadderLoop"));
	trial.report("EventClimbDown");
	trial.until_state("climbLadderDown", 2);
	assert_eq!(trial.variables().text("ladderDirection"), "Down");
	assert!(trial.variables().flag("climbLadderLoop"), "the height is kept");
	assert!(!trial.solid() && trial.ignores_movement());
	trial.report("EventClimb");
	trial.until_state("climbLadder", 2);
	assert_eq!(trial.variables().text("ladderDirection"), "Up");
}

#[test]
fn a_rope_climb_swaps_up_and_down_and_ends_when_the_rope_is_gone() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.report("EventClimbRope");
	trial.until_state("climbrope", 2);
	assert!(trial.variables().flag("ClimbRope") && trial.ignores_movement() && !trial.solid());
	trial.ticks(20);
	trial.report("EventClimbDown");
	trial.until_state("climbdownrope", 2);
	assert!(trial.variables().flag("ClimbRope"));
	trial.report("EventClimb");
	trial.until_state("climbrope", 2);
	trial.set_flag("ClimbRope", false);
	trial.until_state("idle", 2);
	assert!(trial.solid() && !trial.ignores_movement());
}

#[test]
fn no_floor_starts_a_fall_and_the_landing_ends_it_by_the_flags_the_landing_sets() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.set_flag("bFalling", true);
	trial.until_state("falling", 2);
	assert_eq!(trial.variables().text("FallSpeedSeverity"), "None");
	trial.set_text("FallSpeedSeverity", "Hard");
	trial.ticks(5);
	trial.set_flag("bFalling", false);
	trial.set_flag("bHardFall", true);
	trial.set_flag("bLandAnimFinished", true);
	trial.until_state("knockeddown", 2);
	assert!(trial.ignores_movement(), "a knocked down player takes no keys");
	let mut light = Trial::new().expect("the install was there a moment ago");
	light.set_flag("bFalling", true);
	light.until_state("falling", 2);
	light.set_flag("bFalling", false);
	light.set_flag("bLandAnimFinished", true);
	light.until_state("idle", 2);
	let mut dead = Trial::new().expect("the install was there a moment ago");
	dead.set_flag("bFalling", true);
	dead.until_state("falling", 2);
	dead.set_flag("bFalling", false);
	dead.set_flag("bLandAnimFinished", true);
	dead.kill();
	dead.until_state("onground", 2);
}

#[test]
fn a_player_knocked_down_by_the_flag_gets_up_on_the_finish_of_the_animation() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.set_flag("bKnockedDown", true);
	trial.until_state("knockeddown", 2);
	trial.set_flag("bKnockedDown", false);
	trial.report("ActiveAnimFinishing");
	trial.until_state("getup", 2);
	assert!(trial.ignores_movement());
	trial.report("ActiveAnimFinishing");
	trial.until_state("idle", 2);
	assert!(!trial.ignores_movement());
}

#[test]
fn a_wall_hit_plays_the_collision_and_then_the_get_up() {
	let Some(mut trial) = trial() else {
		return;
	};
	trial.run_east(false, true);
	trial.set_text("collideType", "wall");
	trial.report("collideWithWall");
	trial.until_state("collide", 2);
	trial.ticks(30);
	trial.report("ActiveAnimFinishing");
	trial.until_state("getup", 2);
}
