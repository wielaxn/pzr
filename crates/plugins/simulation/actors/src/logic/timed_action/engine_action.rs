//! The engine action: a maximum time, a current time, a job delta and the flags the Lua sets (spec timed-actions TA1, TA8 to TA10, TA17).
//!
//! Times are counted in the game's update multiplier, not in seconds: the current time grows by the multiplier of each update. They are 32-bit
//! floats, as the game keeps them, so an update multiplier a hair under 1 makes an action of n take n + 1 updates.

/// The maximum time that means "never finishes by time".
pub const NO_MAXIMUM: i32 = -1;

/// What the Lua's table gives the engine action at the moment it is made (TA1). A value the table lacks keeps the engine's own default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActionSettings {
	/// The maximum time; the engine keeps its whole-number part.
	pub max_time: f64,
	pub stop_on_walk: bool,
	pub stop_on_run: bool,
	pub stop_on_aim: bool,
	pub calories_modifier: f32,
	pub use_progress_bar: bool,
	pub force_progress_bar: bool,
	pub looped: bool,
	pub allowed_while_dragging_corpses: bool,
}

impl Default for ActionSettings {
	fn default() -> ActionSettings {
		ActionSettings {
			max_time: 0.0,
			stop_on_walk: true,
			stop_on_run: true,
			stop_on_aim: false,
			calories_modifier: 1.0,
			use_progress_bar: true,
			force_progress_bar: false,
			looped: false,
			allowed_while_dragging_corpses: false,
		}
	}
}

use super::hand_override::HandOverride;

/// One engine action.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineAction {
	max_time: i32,
	current_time: f32,
	last_time: f32,
	job_delta: f32,
	started: bool,
	/// Set by the Lua (`forceComplete`): the action performs at the next update.
	pub force_complete: bool,
	/// Set by the Lua (`forceStop`): the action stops at the next update.
	pub force_stop: bool,
	/// A looped action that finished is not removed: it performs again at every update while the flag stays set.
	pub looped: bool,
	/// An action that waits for finished never ends by its time.
	pub wait_for_finished: bool,
	pub stop_on_walk: bool,
	pub stop_on_run: bool,
	pub stop_on_aim: bool,
	pub calories_modifier: f32,
	pub use_progress_bar: bool,
	pub force_progress_bar: bool,
	pub allowed_while_dragging_corpses: bool,
	/// The action is a walk to a place: the character does not count as busy and the game speed is not reset for it.
	pub pathfinding: bool,
	/// While the action runs the character's input update stops early.
	pub block_movement_etc: bool,
	/// The player update treats the character as animation-overridden.
	pub override_animation: bool,
	/// The animation variables the action set, once each, in the order it set them (TA11): `stopTimedActionAnim` clears them.
	pub animation_variables: Vec<String>,
	/// The hand models the action shows instead of the real hands (TA12).
	pub hand_override: Option<HandOverride>,
}

impl EngineAction {
	/// A new action: not started, current time 0.
	pub fn new(settings: ActionSettings) -> EngineAction {
		EngineAction {
			max_time: whole_part(settings.max_time),
			current_time: 0.0,
			last_time: 0.0,
			job_delta: 0.0,
			started: false,
			force_complete: false,
			force_stop: false,
			looped: settings.looped,
			wait_for_finished: false,
			stop_on_walk: settings.stop_on_walk,
			stop_on_run: settings.stop_on_run,
			stop_on_aim: settings.stop_on_aim,
			calories_modifier: settings.calories_modifier,
			use_progress_bar: settings.use_progress_bar,
			force_progress_bar: settings.force_progress_bar,
			allowed_while_dragging_corpses: settings.allowed_while_dragging_corpses,
			pathfinding: false,
			block_movement_etc: false,
			override_animation: false,
			animation_variables: Vec::new(),
			hand_override: None,
		}
	}

	/// `setAnimVariable` remembers a name once, so that the animation can be taken off again.
	pub fn remember_animation_variable(
		&mut self,
		name: &str,
	) {
		if !self.animation_variables.iter().any(|held| held == name) {
			self.animation_variables.push(name.to_owned());
		}
	}

	/// The maximum time (`getTime`).
	pub fn max_time(&self) -> i32 {
		self.max_time
	}

	/// `setTime`: the maximum, a whole number (a fraction is cut towards zero); the current time and the delta stay.
	pub fn set_max_time(
		&mut self,
		time: f64,
	) {
		self.max_time = whole_part(time);
	}

	pub fn current_time(&self) -> f32 {
		self.current_time
	}

	/// `setCurrentTime`: the current time, kept between 0 and the maximum.
	pub fn set_current_time(
		&mut self,
		time: f32,
	) {
		self.current_time = time.min(self.max_time as f32).max(0.0);
	}

	/// The job delta as of the last update (`getJobDelta`).
	pub fn job_delta(&self) -> f32 {
		self.job_delta
	}

	/// `setJobDelta`: the delta, and the current time that goes with it.
	pub fn set_job_delta(
		&mut self,
		delta: f32,
	) {
		self.current_time = self.max_time as f32 * delta;
		self.job_delta = delta;
	}

	/// `resetJobDelta`.
	pub fn reset_job_delta(&mut self) {
		self.job_delta = 0.0;
		self.current_time = 0.0;
	}

	/// `reset`: the current time back to 0 and both force flags cleared.
	pub fn reset(&mut self) {
		self.current_time = 0.0;
		self.clear_force_flags();
	}

	pub fn clear_force_flags(&mut self) {
		self.force_complete = false;
		self.force_stop = false;
	}

	/// `isStarted`: true from the start on.
	pub fn is_started(&self) -> bool {
		self.started
	}

	/// The engine starts the action (TA4): both force flags and the current time are cleared first, so a `forceComplete` the Lua's `start` makes
	/// stands.
	pub fn begin(&mut self) {
		self.clear_force_flags();
		self.current_time = 0.0;
		self.started = true;
	}

	/// One update's count (PJ2): the time before is kept, the current time grows by the game's multiplier of the update and is not below 0, and
	/// the job delta is the current time over the maximum, at most 1 (0 when there is no positive maximum).
	pub fn count(
		&mut self,
		multiplier: f32,
	) {
		self.last_time = self.current_time;
		self.current_time = (self.current_time + multiplier).max(0.0);
		self.job_delta = self.progress();
	}

	fn progress(&self) -> f32 {
		if self.max_time <= 0 {
			return 0.0;
		}
		(self.current_time / self.max_time as f32).min(1.0)
	}

	/// Whether the time is used up: the current time is at the maximum or past it, unless the action waits for finished, and never for a maximum of -1.
	pub fn is_finished(&self) -> bool {
		!self.wait_for_finished
			&& self.max_time != NO_MAXIMUM
			&& self.current_time >= self.max_time as f32
	}

	/// TA17: the action has started and its time is below 0, or has stayed at the same value for two updates while below 0. The count keeps the
	/// time at 0 or more, so this is false for every action the engine counts.
	pub fn has_stalled(&self) -> bool {
		self.started
			&& (self.current_time < 0.0
				|| (self.current_time == self.last_time && self.current_time < 0.0))
	}
}

/// The whole-number part of a Lua number, cut towards zero (4.8 is 4, -0.5 is 0).
fn whole_part(time: f64) -> i32 {
	time.trunc() as i32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn action(max_time: f64) -> EngineAction {
		EngineAction::new(ActionSettings {
			max_time,
			..ActionSettings::default()
		})
	}

	#[test]
	fn the_maximum_is_the_whole_part_of_the_lua_value() {
		assert_eq!(action(4.8).max_time(), 4);
		assert_eq!(action(7.5).max_time(), 7);
		assert_eq!(action(0.5).max_time(), 0);
		assert_eq!(action(-0.5).max_time(), 0);
		assert_eq!(action(87.5).max_time(), 87);
		assert_eq!(action(-1.0).max_time(), -1);
	}

	#[test]
	fn an_absent_field_keeps_the_engine_default() {
		let fresh = action(10.0);
		assert!(fresh.stop_on_walk && fresh.stop_on_run && !fresh.stop_on_aim);
		assert_eq!(fresh.calories_modifier, 1.0);
		assert!(fresh.use_progress_bar && !fresh.force_progress_bar && !fresh.looped);
	}

	#[test]
	fn the_time_grows_by_the_multiplier_and_the_delta_follows() {
		let mut counting = action(100.0);
		counting.begin();
		counting.count(4.5);
		assert_eq!(counting.current_time(), 4.5);
		assert_eq!(counting.job_delta(), 0.045);
		assert!(!counting.is_finished());
	}

	#[test]
	fn an_action_is_finished_when_the_time_reaches_the_maximum() {
		let mut counting = action(3.0);
		counting.begin();
		counting.count(1.0);
		counting.count(1.0);
		assert!(!counting.is_finished());
		counting.count(1.0);
		assert!(counting.is_finished());
		assert_eq!(counting.job_delta(), 1.0);
	}

	#[test]
	fn a_multiplier_a_hair_under_one_takes_one_update_more() {
		let mut counting = action(50.0);
		counting.begin();
		let mut updates = 0;
		while !counting.is_finished() {
			counting.count(0.99999994);
			updates += 1;
		}
		assert_eq!(updates, 51);
	}

	#[test]
	fn a_maximum_of_zero_is_finished_at_the_first_count_with_delta_zero() {
		let mut counting = action(0.0);
		counting.begin();
		counting.count(1.0);
		assert!(counting.is_finished());
		assert_eq!(counting.job_delta(), 0.0);
	}

	#[test]
	fn a_maximum_of_minus_one_never_finishes_and_keeps_delta_zero() {
		let mut counting = action(-1.0);
		counting.begin();
		for _ in 0..40 {
			counting.count(1.0);
		}
		assert!(!counting.is_finished());
		assert_eq!(counting.job_delta(), 0.0);
		assert_eq!(counting.current_time(), 40.0);
	}

	#[test]
	fn waiting_for_finished_never_ends_by_time() {
		let mut counting = action(2.0);
		counting.wait_for_finished = true;
		counting.begin();
		counting.count(5.0);
		assert!(!counting.is_finished());
	}

	#[test]
	fn the_start_clears_the_force_flags_and_the_time() {
		let mut started = action(10.0);
		started.force_complete = true;
		started.force_stop = true;
		started.set_current_time(4.0);
		started.begin();
		assert!(!started.force_complete && !started.force_stop);
		assert_eq!(started.current_time(), 0.0);
		assert!(started.is_started());
	}

	#[test]
	fn the_setters_follow_the_spec() {
		let mut set = action(100.0);
		set.set_current_time(250.0);
		assert_eq!(set.current_time(), 100.0);
		set.set_current_time(-3.0);
		assert_eq!(set.current_time(), 0.0);
		set.set_job_delta(0.25);
		assert_eq!(set.current_time(), 25.0);
		assert_eq!(set.job_delta(), 0.25);
		set.reset_job_delta();
		assert_eq!((set.current_time(), set.job_delta()), (0.0, 0.0));
		set.set_max_time(30.9);
		assert_eq!(set.max_time(), 30);
		set.force_stop = true;
		set.reset();
		assert!(!set.force_stop);
	}

	#[test]
	fn the_engine_clamp_keeps_an_action_from_stalling() {
		let mut counting = action(10.0);
		assert!(!counting.has_stalled(), "not before it has started");
		counting.begin();
		counting.count(-5.0);
		assert_eq!(counting.current_time(), 0.0);
		assert!(!counting.has_stalled());
	}
}
