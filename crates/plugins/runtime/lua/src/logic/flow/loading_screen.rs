//! The loading screen's own state: how long it has run, what text it shows and when its prompt asks for the click (spec/ui/boot-and-flow.md B15).
//! Pure logic over the time the screen is given; the drawing is `loading_draw`.

/// Seconds of loading-screen time at which each intro text starts, and where the next begins (B15 c).
const INTRO_STARTS_S: [f64; 3] = [0.0, 7.0, 15.0];
/// Where the last intro text ends.
const INTRO_END_S: f64 = 33.0;
/// How long an intro text fades in and, at its end, fades out.
const INTRO_FADE_IN_S: f64 = 1.0;
const INTRO_FADE_OUT_S: f64 = 2.0;
/// The loading text's dots: how many dots show from which in-menu tick, and the tick at which the dots are cleared (B15 b).
const DOT_TICKS: [f64; 3] = [20.0, 40.0, 60.0];
const DOT_CLEAR_TICK: f64 = 80.0;
/// A quick tip stays this many ticks of the in-menu multiplier (B15 d).
pub const TIP_TICKS: f64 = 720.0;
/// The in-menu multiplier counts thirty ticks for every second of frame time (spec/ui/boot-and-flow.md B4: "thirty-per-second").
const TICKS_PER_SECOND: f64 = 30.0;
/// The prompt pulses between these alphas (B15), one full pulse in this many seconds.
// pzr:dev D248 the prompt's pulse takes one second; the spec gives the two alphas and no rate
const PROMPT_ALPHA_HIGH: f64 = 1.0;
const PROMPT_ALPHA_LOW: f64 = 0.25;
const PROMPT_PULSE_S: f64 = 1.0;

/// The loading screen.
#[derive(Clone, Debug)]
pub struct LoadingScreen {
	/// A new game shows the intro texts; a game that is loaded shows a quick tip (B13).
	pub new_game: bool,
	seconds: f64,
	menu_ticks: f64,
	world_ready: bool,
	prompt_shown: bool,
	debug: bool,
}

impl LoadingScreen {
	pub fn new(new_game: bool) -> LoadingScreen {
		LoadingScreen {
			new_game,
			seconds: 0.0,
			menu_ticks: 0.0,
			world_ready: false,
			prompt_shown: false,
			debug: false,
		}
	}

	/// One update of the screen after `frame_seconds` of frame time.
	pub fn update(
		&mut self,
		frame_seconds: f64,
	) {
		self.seconds += frame_seconds;
		self.menu_ticks += frame_seconds * TICKS_PER_SECOND;
		if self.prompt_due() {
			self.prompt_shown = true;
		}
	}

	/// The world is built and the player exists (the worker thread is done).
	pub fn world_is_ready(&mut self) {
		self.world_ready = true;
	}

	/// Whether the world is built (the worker thread has ended).
	pub fn is_world_ready(&self) -> bool {
		self.world_ready
	}

	/// Loading-screen time in seconds.
	pub fn seconds(&self) -> f64 {
		self.seconds
	}

	/// Whether the prompt shows: the world is ready, and for a new game the intro's 33 seconds are over (or debug is on) (B15).
	pub fn prompt_due(&self) -> bool {
		self.world_ready && (!self.new_game || self.seconds >= INTRO_END_S || self.debug)
	}

	/// Whether a click may end the screen: the prompt was shown at least once (B15).
	pub fn can_end(&self) -> bool {
		self.prompt_shown
	}

	/// The alpha of the prompt's pulse at this moment, between 1 and 0.25 (B15).
	pub fn prompt_alpha(&self) -> f64 {
		let phase = (self.seconds / PROMPT_PULSE_S).fract();
		let wave = 0.5 + 0.5 * (phase * std::f64::consts::TAU).cos();
		PROMPT_ALPHA_LOW + (PROMPT_ALPHA_HIGH - PROMPT_ALPHA_LOW) * wave
	}

	/// Which intro text (0 to 2) shows now and at what alpha: it fades in for a second, holds, and fades out for the last two seconds of its time (B15 c).
	pub fn intro(&self) -> Option<(usize, f64)> {
		if !self.new_game || self.seconds >= INTRO_END_S {
			return None;
		}
		let index = INTRO_STARTS_S.iter().rposition(|start| self.seconds >= *start)?;
		let start = INTRO_STARTS_S[index];
		let end = INTRO_STARTS_S.get(index + 1).copied().unwrap_or(INTRO_END_S);
		let fade_in = ((self.seconds - start) / INTRO_FADE_IN_S).min(1.0);
		let fade_out = ((end - self.seconds) / INTRO_FADE_OUT_S).min(1.0);
		Some((index, fade_in.min(fade_out).max(0.0)))
	}

	/// The dots after the loading text: none, one, two or three (B15 b); cleared at the clearing tick, which starts the count again.
	pub fn dots(&self) -> usize {
		let tick = self.menu_ticks % DOT_CLEAR_TICK;
		DOT_TICKS.iter().filter(|from| tick >= **from).count()
	}

	/// How many quick tips have gone by: the tip changes every `TIP_TICKS` ticks (B15 d).
	pub fn tips_elapsed(&self) -> usize {
		(self.menu_ticks / TIP_TICKS) as usize
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn after(
		new_game: bool,
		seconds: f64,
	) -> LoadingScreen {
		let mut screen = LoadingScreen::new(new_game);
		screen.update(seconds);
		screen
	}

	#[test]
	fn the_first_intro_text_fades_in_holds_and_fades_out_in_its_seven_seconds() {
		assert_eq!(after(true, 0.5).intro(), Some((0, 0.5)));
		assert_eq!(after(true, 3.0).intro(), Some((0, 1.0)));
		assert_eq!(after(true, 6.0).intro(), Some((0, 0.5)));
	}

	#[test]
	fn the_texts_follow_each_other_at_seven_and_fifteen_seconds_and_end_at_thirty_three() {
		assert_eq!(after(true, 7.0).intro().map(|(i, _)| i), Some(1));
		assert_eq!(after(true, 16.5).intro(), Some((2, 1.0)));
		assert_eq!(after(true, 33.0).intro(), None);
		assert_eq!(after(false, 3.0).intro(), None);
	}

	#[test]
	fn the_prompt_waits_for_the_world_and_for_a_new_games_intro() {
		let mut screen = after(true, 10.0);
		screen.world_is_ready();
		assert!(!screen.prompt_due());
		screen.update(24.0);
		assert!(screen.prompt_due());
		let mut loaded = LoadingScreen::new(false);
		assert!(!loaded.prompt_due());
		loaded.world_is_ready();
		assert!(loaded.prompt_due());
	}

	#[test]
	fn a_click_ends_the_screen_only_after_the_prompt_was_shown() {
		let mut screen = LoadingScreen::new(false);
		screen.world_is_ready();
		assert!(!screen.can_end());
		screen.update(0.016);
		assert!(screen.can_end());
	}

	#[test]
	fn the_dots_grow_at_twenty_forty_and_sixty_ticks_and_clear_at_eighty() {
		let ticks = |t: f64| after(true, t / TICKS_PER_SECOND).dots();
		assert_eq!(
			[ticks(10.0), ticks(25.0), ticks(45.0), ticks(65.0), ticks(81.0)],
			[0, 1, 2, 3, 0]
		);
	}

	#[test]
	fn the_prompt_pulses_between_full_and_a_quarter() {
		let alpha: Vec<f64> =
			(0..20).map(|i| after(false, i as f64 / 20.0).prompt_alpha()).collect();
		assert!(alpha.iter().all(|a| (0.25..=1.0).contains(a)));
		assert!(alpha.iter().cloned().fold(f64::MAX, f64::min) < 0.3);
	}
}
