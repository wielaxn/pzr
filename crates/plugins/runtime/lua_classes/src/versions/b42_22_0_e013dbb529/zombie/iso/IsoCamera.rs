//! The Lua class `zombie.iso.IsoCamera`: the offsets of the picture the played character's camera shows and the rectangle of the player's screen
//! (spec: render/projection.md C1; ui/scaling.md S16, input.md I31).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};
use pz_ui::logic::draw::player_viewport::player_rectangle;

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::INT;
use crate::support::world_view::{FIRST_LOCAL_PLAYER, WorldView};

pub const LONG_NAME: &str = "zombie.iso.IsoCamera";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "IsoCamera", LONG_NAME);
	screen_rectangle(offsets(b)).build()
}

/// The offset of the camera's picture, across or down, of the player the call names (the first player when it names none).
fn offset(
	c: &Ctx<'_, '_>,
	across: bool,
) -> Return {
	let index = if c.call().args.is_empty() {
		FIRST_LOCAL_PLAYER
	} else {
		c.int(0)
	};
	let offsets = WorldView::of_player(c.host, index).map_or((0.0, 0.0), |view| view.offsets);
	Return::Float(if across {
		offsets.0
	} else {
		offsets.1
	})
}

/// The pan the aim or the pan key puts on the picture, across or down; none with no window camera.
fn pan(
	c: &Ctx<'_, '_>,
	across: bool,
) -> Return {
	let pan = WorldView::of_player(c.host, FIRST_LOCAL_PLAYER).map_or((0.0, 0.0), |view| view.pan);
	Return::Float(if across {
		pan.0
	} else {
		pan.1
	})
}

/// `getOffX`, `getOffY` and the right-click pan.
fn offsets(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getOffX", &[], "float", |c| Ok(offset(c, true)))
		.static_fn("getOffX", &[INT], "float", |c| Ok(offset(c, true)))
		.static_fn("getOffY", &[], "float", |c| Ok(offset(c, false)))
		.static_fn("getOffY", &[INT], "float", |c| Ok(offset(c, false)))
		.static_fn("getRightClickOffX", &[], "float", |c| Ok(pan(c, true)))
		.static_fn("getRightClickOffY", &[], "float", |c| Ok(pan(c, false)))
}

/// The rectangle of player `index` on the screen.
fn rectangle(c: &Ctx<'_, '_>) -> pz_ui::PixelRect {
	let client = c.host.client();
	player_rectangle(c.int(0).max(0) as usize, client.input.active_players.get(), client.screen.get())
}

fn screen_rectangle(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getScreenLeft", &[INT], "int", |c| Ok(Return::Int(i64::from(rectangle(c).x))))
		.static_fn("getScreenTop", &[INT], "int", |c| Ok(Return::Int(i64::from(rectangle(c).y))))
		.static_fn("getScreenWidth", &[INT], "int", |c| Ok(Return::Int(i64::from(rectangle(c).width))))
		.static_fn("getScreenHeight", &[INT], "int", |c| Ok(Return::Int(i64::from(rectangle(c).height))))
}
