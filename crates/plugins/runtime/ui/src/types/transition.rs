/// The length of a fade a fresh transition has, and of one that starts to fade in, in milliseconds (spec/ui/windows-and-widgets.md W14).
pub const FADE_IN_MS: f64 = 100.0;
/// The length of a fade that starts to fade out, in milliseconds (W14).
pub const FADE_OUT_MS: f64 = 200.0;
/// The shortest fade there is, in milliseconds (W14).
pub const SHORTEST_FADE_MS: f64 = 1.0;

/// The hover fade clock of one widget: a number that moves from 0 to 1 over a time when the widget is hovered and back when it is not.
/// The Lua sets the direction, updates it once per draw and reads the fraction as a blend factor (W14).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
	pub duration_ms: f64,
	pub elapsed_ms: f64,
	pub fading_out: bool,
	/// The fraction `update` worked out; what `fraction` answers is this, or one minus it when fading out.
	pub fraction_now: f64,
	/// The clock time of the latest `update`.
	pub last_update_ms: f64,
	pub ignore_update_time: bool,
}

impl Default for Transition {
	/// Duration 100 milliseconds, nothing elapsed, fading in (W14).
	fn default() -> Self {
		Transition {
			duration_ms: FADE_IN_MS,
			elapsed_ms: 0.0,
			fading_out: false,
			fraction_now: 0.0,
			last_update_ms: 0.0,
			ignore_update_time: false,
		}
	}
}
