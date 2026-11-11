use super::fade_counter::FadeCounter;

/// How many local players have a fade of their own (spec/ui/windows-and-widgets.md W12).
pub const PLAYER_FADES: usize = 4;

/// What the overlays of the interface frame depend on: the fade counters and the switches of the paused label (spec/ui/render-stage.md G7, G10,
/// G11, spec/ui/windows-and-widgets.md W3, W10, W11, W12).
#[derive(Clone, Debug, PartialEq)]
pub struct OverlayState {
	/// The fade over the whole screen: the counter starts at 180 of 180.
	pub global_fade: FadeCounter,
	/// The fade over each local player's rectangle: the counter starts at 2 of 2.
	pub player_fades: [FadeCounter; PLAYER_FADES],
	/// The label switch (default on).
	pub show_paused_message: bool,
	/// The "all interface visible" switch (default on).
	pub all_interface_visible: bool,
	/// Whether the game is paused; the game state sets it.
	pub game_paused: bool,
	/// Whether a modal dialog is shown (the label stays away).
	pub modal_visible: bool,
	/// Whether a camera character exists: a fade is drawn only then (there is none at the menu).
	pub camera_character_exists: bool,
}

impl Default for OverlayState {
	fn default() -> OverlayState {
		OverlayState {
			global_fade: FadeCounter::resting(180, 180),
			player_fades: [FadeCounter::resting(2, 2); PLAYER_FADES],
			show_paused_message: true,
			all_interface_visible: true,
			game_paused: false,
			modal_visible: false,
			camera_character_exists: false,
		}
	}
}

impl OverlayState {
	/// One interface update: every counter falls by one (the global one stops at 0).
	pub fn tick(&mut self) {
		self.global_fade.tick(true);
		for fade in &mut self.player_fades {
			fade.tick(false);
		}
	}
}
