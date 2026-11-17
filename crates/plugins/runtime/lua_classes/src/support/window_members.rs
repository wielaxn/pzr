//! The members of the Lua class `IsoWindow`: the toggle a character makes, the locks, and what a script reads of a window's state (spec:
//! sim/world-interaction.md WI11, WI12; sim/doors-windows.md W1).

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_events::fire_container_update;
use crate::support::params::{BOOLEAN, class, nothing};
use crate::support::target::{Square, Target};
use crate::support::window_calls::{WindowPlace, change_state, read_window, toggle};

/// Adds the window members to the class builder.
pub fn window_members(b: ClassBuilder) -> ClassBuilder {
	let b = acting(b);
	let b = locks(b);
	let b = squares(b);
	reads(b)
}

fn this_place(c: &Ctx<'_, '_>) -> Result<WindowPlace, Exception> {
	WindowPlace::of_target(c.host, c.this()?)
}

/// `ToggleWindow(character)`.
fn acting(b: ClassBuilder) -> ClassBuilder {
	let character = class("IsoGameCharacter");
	b.method("ToggleWindow", &[character], "void", |c| {
		let character = c.character_arg(0)?;
		let result = toggle(c.host, this_place(c)?, character)?;
		if result.flipped {
			fire_container_update(c)?;
		}
		nothing()
	})
}

/// The lock flags. The permanent lock is the one the map's windows keep (doors-windows W3).
fn locks(b: ClassBuilder) -> ClassBuilder {
	b.method("isLocked", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.locked))
	})
	.method("setIsLocked", &[BOOLEAN], "void", |c| {
		let locked = c.bool(0);
		change_state(c.host, this_place(c)?, |state| pz_world::WindowState {
			locked,
			..state
		})?;
		nothing()
	})
	.method("setSmashed", &[BOOLEAN], "void", |c| {
		let smashed = c.bool(0);
		change_state(c.host, this_place(c)?, |state| pz_world::WindowState {
			smashed,
			..state
		})?;
		nothing()
	})
	.method("setGlassRemoved", &[BOOLEAN], "void", |c| {
		let glass_removed = c.bool(0);
		change_state(c.host, this_place(c)?, |state| pz_world::WindowState {
			glass_removed,
			..state
		})?;
		nothing()
	})
	.method("isPermaLocked", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.permanently_locked))
	})
	.method("setPermaLocked", &[BOOLEAN], "void", |c| {
		let permanently_locked = c.bool(0);
		change_state(c.host, this_place(c)?, |state| pz_world::WindowState {
			permanently_locked,
			..state
		})?;
		nothing()
	})
}

/// The squares of a window: the one that holds its edge and the one across it, and which of them is inside.
fn squares(b: ClassBuilder) -> ClassBuilder {
	b.method("getOppositeSquare", &[], "IsoGridSquare", |c| {
		let window = read_window(c.host, this_place(c)?)?;
		square_object(c, window_squares(&window).1)
	})
	// pzr:dev D565 the indoor square of a window is the one of its two squares that has a room, the window's own when both or neither do
	.method("getIndoorSquare", &[], "IsoGridSquare", |c| {
		let window = read_window(c.host, this_place(c)?)?;
		let (own, across) = window_squares(&window);
		let indoors = indoor_square(c.host, own, across)?;
		square_object(c, indoors)
	})
}

/// The window's own square and the square across its edge.
fn window_squares(window: &pz_world::WindowFound) -> (pz_world::SquarePos, pz_world::SquarePos) {
	let own = window.site.square;
	let across = if window.site.north {
		pz_world::SquarePos::new(own.x, own.y - 1, own.z)
	} else {
		pz_world::SquarePos::new(own.x - 1, own.y, own.z)
	};
	(own, across)
}

fn indoor_square(
	host: &crate::support::host::Host,
	own: pz_world::SquarePos,
	across: pz_world::SquarePos,
) -> Result<pz_world::SquarePos, Exception> {
	let has_room = |square| crate::support::door_calls::with_view(host, |world| world.room_at(square).is_some());
	Ok(if !has_room(own)? && has_room(across)? {
		across
	} else {
		own
	})
}

fn square_object(
	c: &Ctx<'_, '_>,
	square: pz_world::SquarePos,
) -> Result<Return, Exception> {
	let world = c.host.world()?;
	Ok(c.host.object(
		&world,
		Target::Square(Square {
			x: square.x,
			y: square.y,
			z: square.z,
		}),
	))
}

/// What a window is.
fn reads(b: ClassBuilder) -> ClassBuilder {
	b.method("IsOpen", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.open))
	})
	.method("getNorth", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.site.north))
	})
	.method("isSmashed", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.smashed))
	})
	.method("isDestroyed", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.smashed))
	})
	.method("isGlassRemoved", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.glass_removed))
	})
	.method("isBarricaded", &[], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.barricade.is_some()))
	})
	// pzr:dev D562 no window is invincible: the map flag that makes one is not read, so the question answers false
	.method("isInvincible", &[], "boolean", |_| Ok(Return::Bool(false)))
	// pzr:dev D563 whether a character can climb through a window is the window's state alone: open, smashed or with the glass out, and nothing barricaded; the safety of the square beyond is the traversal's (TRV3)
	.method("canClimbThrough", &[class("IsoGameCharacter")], "boolean", |c| {
		Ok(Return::Bool(read_window(c.host, this_place(c)?)?.state.is_passable()))
	})
}
