//! `openWindow`, `closeWindow`, `climbThroughWindow` and `faceThisObject` of a character: what the shipped open-window, close-window and climb-through actions
//! ask of the engine (spec: sim/world-interaction.md WI12, WI16; sim/player-traversal.md TV10).

use pz_actors::WindowTaskKind;
use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::params::nothing;
use crate::support::target::Target;
use crate::support::window_calls::{WindowPlace, face_window, give_climb, give_task};

/// Adds the calls to `IsoGameCharacter`.
pub fn window_task_members(b: ClassBuilder) -> ClassBuilder {
	b.method("openWindow", &[ParamType::Object], "void", |c| start(c, WindowTaskKind::Open))
		.method("closeWindow", &[ParamType::Object], "void", |c| start(c, WindowTaskKind::Close))
		.method("climbThroughWindow", &[ParamType::Object], "void", |c| {
			give_climb(c.host, player(c)?, window_arg(c)?)?;
			nothing()
		})
}

/// The window the first argument names.
fn window_arg(c: &Ctx<'_, '_>) -> Result<WindowPlace, Exception> {
	match c.target_arg(0)? {
		Some(target) => WindowPlace::of_target(c.host, target),
		None => Err(crate::support::host::fail("the window is missing")),
	}
}

/// `openWindow(window)` and `closeWindow(window)`: the character is given the window to work at; the open-window or close-window state starts in the
/// animation's next update and the character faces the window.
fn start(
	c: &Ctx<'_, '_>,
	kind: WindowTaskKind,
) -> Result<Return, Exception> {
	give_task(c.host, player(c)?, window_arg(c)?, kind)?;
	nothing()
}

// pzr:dev D412 a character is made to face an object only when it is a window of the map (it turns across the window's edge); for every other object the call turns nothing and the turn is the animation's
/// `faceThisObject(object)`.
pub fn face_this_object(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	if let Some(Target::Object(object)) = c.target_arg(0)?
		&& let Ok(place) = WindowPlace::of_object(c.host, object)
	{
		face_window(c.host, player(c)?, place)?;
	}
	nothing()
}
