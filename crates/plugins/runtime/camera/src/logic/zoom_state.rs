//! The stock zoom: a target level, a shown zoom that walks to it, the automatic zoom, the switch, the window size and the zoom reported
//! to everything that draws (spec `camera.zoom.*`, rules Z2 to Z9 of `spec/render/camera.md`).
//!
//! The shown zoom is kept in levels of the list. The zoom everything else uses is the *reported* zoom: the shown level times the
//! scale of Z9 for a window wider than the window at load. (Whether the stock steps the level or the reported value is not observed;
//! the two agree whenever the window is no wider than at load.)

use crate::logic::view_geometry::WindowSize;
use crate::logic::zoom_list::ZoomList;

/// Z3: the manual zoom step per update is this many levels per unit of the frame multiplier.
pub const MANUAL_STEP_PER_MULTIPLIER: f32 = 0.03;
/// Z4: the automatic zoom walks at one fifth of the manual speed.
pub const AUTO_STEP_PER_MULTIPLIER: f32 = 0.006;
/// Z3: closer to the target than this, the shown zoom lands on it.
const LANDING_DISTANCE: f32 = 0.001;
/// Z3: the frame multiplier is this many times the frame time in seconds (0.8 at 60 Hz, 1.6 at 30 Hz): the zoom moves 1.44 levels a second
/// at every frame rate.
pub const MULTIPLIER_PER_SECOND: f32 = 48.0;
/// Z8: after a resize, and with the zoom switch off, the zoom and its target are 1.
const NEUTRAL_ZOOM: f32 = 1.0;

/// The zoom of one local player.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoomState {
	list: ZoomList,
	/// The level the zoom walks toward.
	target: f32,
	/// The zoom as it is now, in levels.
	shown: f32,
	/// The automatic zoom picks the target.
	auto: bool,
	/// The `zoom` option (Z6): off forces 1.0 everywhere.
	enabled: bool,
	/// The window size at world load, remembered once (Z9).
	load_size: Option<WindowSize>,
	/// The window size of the last update, to notice a resize (Z8).
	seen_size: Option<WindowSize>,
	/// Z9 switch: scale the reported zoom for a window wider than at load (the quirk), or report the level.
	scale_for_wide_windows: bool,
}

impl ZoomState {
	/// A zoom on `list` standing at the level nearest `start`.
	pub fn new(
		list: ZoomList,
		start: f32,
	) -> ZoomState {
		let level = nearest_level(&list, start);
		ZoomState {
			list,
			target: level,
			shown: level,
			auto: false,
			enabled: true,
			load_size: None,
			seen_size: None,
			scale_for_wide_windows: true,
		}
	}

	/// A zoom restored to a shown level and a target, as a game that keeps the zoom between runs or a test of the zoom's step needs.
	pub fn restore(
		&mut self,
		shown: f32,
		target: f32,
	) {
		self.shown = shown;
		self.target = target;
	}

	/// Z9: whether the reported zoom is scaled down for a window wider than at load (on in the faithful profile).
	pub fn with_scaling_for_wide_windows(
		mut self,
		scale: bool,
	) -> ZoomState {
		self.scale_for_wide_windows = scale;
		self
	}

	/// The zoom list.
	pub fn list(&self) -> &ZoomList {
		&self.list
	}

	/// The level the zoom walks toward.
	pub fn target(&self) -> f32 {
		self.target
	}

	/// The zoom as it is now, in levels.
	pub fn shown_level(&self) -> f32 {
		self.shown
	}

	/// Whether the zoom is on.
	pub fn is_enabled(&self) -> bool {
		self.enabled
	}

	/// Whether the automatic zoom picks the target.
	pub fn is_automatic(&self) -> bool {
		self.auto
	}

	/// Whether the shown zoom has not reached its target.
	pub fn is_moving(&self) -> bool {
		self.shown != self.target
	}

	/// Z4: turns the automatic zoom on or off.
	pub fn set_automatic(
		&mut self,
		on: bool,
	) {
		self.auto = on;
	}

	/// Z6: turns the zoom on or off; off forces both numbers to 1.0, on leaves them at 1.0 with the list back.
	pub fn set_enabled(
		&mut self,
		on: bool,
	) {
		self.enabled = on;
		if !on {
			self.shown = NEUTRAL_ZOOM;
			self.target = NEUTRAL_ZOOM;
		}
	}

	/// Z1: the options screen changed the list: every zoom and target return to 1.0.
	pub fn replace_list(
		&mut self,
		list: ZoomList,
	) {
		self.list = list;
		self.shown = NEUTRAL_ZOOM;
		self.target = NEUTRAL_ZOOM;
	}

	/// Z2, Z7: a scroll (`del > 0` out, `del < 0` in) moves the target one level from the *target*, not from the shown zoom. Nothing happens
	/// with the zoom off, at the ends of the list, or when the target is not a level of the list.
	pub fn scroll(
		&mut self,
		del: i32,
	) {
		if !self.enabled {
			return;
		}
		if let Some(level) = self.list.step_from(self.target, del) {
			self.target = level;
		}
	}

	/// `getNextZoom(del)`: the level a scroll would pick, the target for 0 and the level 1.0 with the zoom off.
	pub fn next_level(
		&self,
		del: i32,
	) -> f32 {
		if !self.enabled {
			return NEUTRAL_ZOOM;
		}
		self.list.step_from(self.target, del).unwrap_or(self.target)
	}

	/// Z4: the automatic zoom sets the target itself, every update, over any scroll.
	pub fn set_target_from_automatic(
		&mut self,
		target: f32,
	) {
		if self.auto && self.enabled {
			self.target = target;
		}
	}

	/// Z3, Z4: the shown zoom walks toward the target by `0.03` (manual) or `0.006` (automatic) of the frame multiplier, and lands on the
	/// target when it is closer than 0.001 or the step would pass it. With the zoom off it is 1.0.
	pub fn step(
		&mut self,
		frame_multiplier: f32,
	) {
		if !self.enabled {
			self.shown = NEUTRAL_ZOOM;
			self.target = NEUTRAL_ZOOM;
			return;
		}
		let per_multiplier = if self.auto {
			AUTO_STEP_PER_MULTIPLIER
		} else {
			MANUAL_STEP_PER_MULTIPLIER
		};
		self.shown = step_toward(self.shown, self.target, per_multiplier * frame_multiplier);
	}

	/// Z8, Z9: notices the window size. The first size seen is the size at world load. A different size re-creates the picture buffer:
	/// the zoom and its target return to 1.0. Returns whether the size changed.
	pub fn notice_window_size(
		&mut self,
		size: WindowSize,
	) -> bool {
		self.load_size.get_or_insert(size);
		let previous = self.seen_size.replace(size);
		let changed = previous.is_some_and(|seen| seen != size);
		if changed && self.enabled {
			self.shown = NEUTRAL_ZOOM;
			self.target = NEUTRAL_ZOOM;
		}
		changed
	}

	/// Z9: the scale of the reported zoom: the width at load over the window's width for a window wider than at load, else 1.
	pub fn reported_scale(&self) -> f32 {
		let (Some(load), Some(now)) = (self.load_size, self.seen_size) else {
			return 1.0;
		};
		if self.scale_for_wide_windows && now.0 > load.0 {
			load.0 as f32 / now.0 as f32
		} else {
			1.0
		}
	}

	/// Z9: the zoom everything uses and the Lua API reports: the shown level times the scale.
	pub fn reported(&self) -> f32 {
		self.shown * self.reported_scale()
	}

	/// K12: the sound parameter `CameraZoom`, `(Z - min) / (max - min)` with the list's own minimum and maximum (not a number with the zoom off).
	pub fn audio_parameter(&self) -> f32 {
		if !self.enabled {
			return f32::NAN;
		}
		(self.reported() - self.list.min()) / (self.list.max() - self.list.min())
	}
}

fn nearest_level(
	list: &ZoomList,
	wanted: f32,
) -> f32 {
	list.levels()
		.iter()
		.copied()
		.min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs()))
		.unwrap_or(NEUTRAL_ZOOM)
}

/// Z3: one step of `step` levels from `from` toward `target`, landing on it when closer than 0.001 or when the step would pass it.
fn step_toward(
	from: f32,
	target: f32,
	step: f32,
) -> f32 {
	let distance = target - from;
	if distance.abs() < LANDING_DISTANCE || distance.abs() <= step {
		return target;
	}
	from + step.copysign(distance)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The frame multiplier at a frame rate, as the oracle's checker has it: `48 / fps`.
	fn multiplier_at(fps: f32) -> f32 {
		MULTIPLIER_PER_SECOND / fps
	}

	fn state() -> ZoomState {
		let mut state = ZoomState::new(ZoomList::built_in(), 1.0);
		state.notice_window_size((1280, 720));
		state
	}

	fn steps_to_land(
		state: &mut ZoomState,
		fps: f32,
	) -> (usize, Vec<f32>) {
		let mut sizes = Vec::new();
		let mut count = 0;
		while state.is_moving() && count < 1000 {
			let before = state.shown_level();
			state.step(multiplier_at(fps));
			sizes.push((state.shown_level() - before).abs());
			count += 1;
		}
		(count, sizes)
	}

	/// Oracle `check_zoom.py` Z3: 0.024 per update at 60 Hz, 0.048 at 30 Hz, 0.01 at 144 Hz.
	#[test]
	fn the_step_per_update_is_0_03_times_the_frame_multiplier() {
		for (fps, expected) in [(60.0, 0.024), (30.0, 0.048), (144.0, 0.01)] {
			let mut zoom = state();
			zoom.scroll(1);
			zoom.step(multiplier_at(fps));
			assert!((zoom.shown_level() - 1.0 - expected).abs() < 1e-6, "{fps} Hz");
		}
	}

	/// Oracle: 1.44 zoom units per second at every frame rate.
	#[test]
	fn the_zoom_moves_1_44_levels_a_second_at_every_rate() {
		for fps in [30.0_f32, 60.0, 144.0] {
			let mut zoom = ZoomState::new(ZoomList::built_in(), 0.25);
			zoom.scroll(1);
			zoom.scroll(1);
			zoom.scroll(1);
			let mut seconds = 0.0;
			while zoom.is_moving() {
				zoom.step(multiplier_at(fps));
				seconds += 1.0 / fps;
			}
			assert!((0.75 / seconds - 1.44).abs() < 0.12, "{fps} Hz: {}", 0.75 / seconds);
		}
	}

	/// Oracle: a level of 0.25 in 10 frames at 60 Hz; the last step is the remainder that lands on the target (0.01 from 1.0 to 1.25).
	#[test]
	fn the_last_step_lands_on_the_target() {
		let mut zoom = state();
		zoom.scroll(1);
		let (count, sizes) = steps_to_land(&mut zoom, 60.0);
		assert_eq!(count, 11);
		assert!((sizes[10] - 0.01).abs() < 1e-5);
		assert_eq!(zoom.shown_level(), 1.25);
	}

	/// Oracle `z_double`: three quick scrolls end three levels away because each steps from the target.
	#[test]
	fn quick_scrolls_step_from_the_target_not_from_the_shown_zoom() {
		let mut zoom = state();
		for expected in [1.25, 1.5, 1.75] {
			zoom.scroll(1);
			assert_eq!(zoom.target(), expected);
		}
		assert_eq!(zoom.shown_level(), 1.0);
	}

	/// Oracle `w_down_far_end`, `w_up_far_end`: the ends of the list clamp.
	#[test]
	fn the_ends_of_the_list_clamp() {
		let mut zoom = state();
		for _ in 0..12 {
			zoom.scroll(1);
		}
		assert_eq!(zoom.target(), 2.5);
		for _ in 0..12 {
			zoom.scroll(-1);
		}
		assert_eq!(zoom.target(), 0.25);
	}

	/// Oracle `switch_off`, `switch_off_scroll`, `switch_on`: the zoom is 1.0 and a scroll does nothing while the switch is off.
	#[test]
	fn the_zoom_switch_off_forces_one_and_ignores_scrolls() {
		let mut zoom = state();
		zoom.scroll(1);
		zoom.set_enabled(false);
		zoom.scroll(1);
		zoom.step(0.8);
		assert_eq!((zoom.shown_level(), zoom.target(), zoom.next_level(1)), (1.0, 1.0, 1.0));
		zoom.set_enabled(true);
		assert_eq!((zoom.shown_level(), zoom.target()), (1.0, 1.0));
		assert!(zoom.audio_parameter().is_finite());
		zoom.set_enabled(false);
		assert!(zoom.audio_parameter().is_nan());
	}

	/// Oracle `size_*` events: a resize returns the zoom and its target to 1.0; the zoom reported on a wider window is the level times
	/// `1280 / W` (`size_1600_out`: level 1.25 reports 1.0; `size_1920_in`: level 0.75 reports 0.5).
	#[test]
	fn a_resize_resets_the_zoom_and_a_wider_window_reports_a_smaller_zoom() {
		for (width, level, reported) in [
			(1600u32, 1.0f32, 0.8f32),
			(1600, 1.25, 1.0),
			(1600, 0.75, 0.6),
			(1920, 1.0, 0.666_667),
			(1920, 1.25, 0.833_333),
			(1920, 0.75, 0.5),
			(1024, 1.0, 1.0),
			(1024, 1.25, 1.25),
			(1024, 0.75, 0.75),
		] {
			let mut zoom = state();
			zoom.scroll(1);
			zoom.scroll(1);
			assert!(zoom.notice_window_size((width, 720)));
			assert_eq!((zoom.shown_level(), zoom.target()), (1.0, 1.0));
			while zoom.target() != level {
				zoom.scroll(if level > zoom.target() {
					1
				} else {
					-1
				});
			}
			zoom.step(100.0);
			assert!((zoom.reported() - reported).abs() < 1e-5, "{width} wide, level {level}");
		}
	}

	#[test]
	fn the_clean_profile_reports_the_level_on_a_wider_window() {
		let mut zoom = state().with_scaling_for_wide_windows(false);
		zoom.notice_window_size((1920, 1080));
		assert_eq!(zoom.reported(), 1.0);
	}

	#[test]
	fn the_size_at_load_is_the_first_size_seen_and_a_repeat_is_no_resize() {
		let mut zoom = ZoomState::new(ZoomList::built_in(), 1.0);
		assert!(!zoom.notice_window_size((1920, 1080)));
		assert!(!zoom.notice_window_size((1920, 1080)));
		assert_eq!(zoom.reported_scale(), 1.0);
		assert!(zoom.notice_window_size((2560, 1440)));
		assert!((zoom.reported_scale() - 0.75).abs() < 1e-6);
	}

	/// Oracle Z4: the automatic zoom walks at 0.0048 per update at 60 Hz and sets the target over a scroll.
	#[test]
	fn the_automatic_zoom_walks_at_one_fifth_of_the_manual_speed() {
		let mut zoom = ZoomState::new(ZoomList::built_in(), 1.0);
		zoom.set_automatic(true);
		zoom.set_target_from_automatic(2.5);
		zoom.scroll(-1);
		assert_eq!(zoom.target(), 2.25, "a scroll is accepted ...");
		zoom.set_target_from_automatic(2.5);
		assert_eq!(zoom.target(), 2.5, "... and overwritten the same frame");
		zoom.step(multiplier_at(60.0));
		assert!((zoom.shown_level() - 1.0048).abs() < 1e-6);
	}

	/// K12: the audio parameter with the built-in list is `(Z - 0.25) / 2.25`.
	#[test]
	fn the_audio_parameter_runs_from_zero_to_one_over_the_list() {
		let mut zoom = ZoomState::new(ZoomList::built_in(), 0.25);
		assert_eq!(zoom.audio_parameter(), 0.0);
		zoom = ZoomState::new(ZoomList::built_in(), 2.5);
		assert_eq!(zoom.audio_parameter(), 1.0);
		let default_list = ZoomList::from_option_text("50;75;125;150;175;200").expect("a list");
		assert!((ZoomState::new(default_list, 1.0).audio_parameter() - 0.333_333).abs() < 1e-5);
	}

	/// Z1: the options screen changing the list resets the zoom to 1.0.
	#[test]
	fn replacing_the_list_resets_the_zoom() {
		let mut zoom = state();
		zoom.scroll(1);
		zoom.replace_list(ZoomList::from_option_text("50;200").expect("a list"));
		assert_eq!((zoom.shown_level(), zoom.target()), (1.0, 1.0));
	}
}
