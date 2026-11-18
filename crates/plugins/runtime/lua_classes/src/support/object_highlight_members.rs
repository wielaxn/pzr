//! The members of `IsoObject` the inventory pane and the world menus ask for: the name, the two questions about fire, and the highlight and outline
//! the pane puts on the object whose container is under the pointer (spec: render/object-highlight.md OH1 to OH6).

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::colour_objects::{COLOR_CLASS, make_colour};
use crate::support::host::fail;
use crate::support::object_highlights::{PLAYER_SLOTS, Players};
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};

/// The colour object of the highlight setters.
const COLOUR_CLASS: &str = "ColorInfo";
/// The player the getters without an index answer for: the first local player.
const FIRST_PLAYER: usize = 0;

// pzr:dev D545 an object has no name and no sprite object of its own, is no fire object and no propane barbecue (the outline and the tint set on an object of the map are drawn, D1553 and D1550)
/// Adds the members to `IsoObject`.
pub fn object_highlight_members(b: ClassBuilder) -> ClassBuilder {
	let b = b
		.method("getName", &[], "String", |_| Ok(Return::Null))
		.method("getSprite", &[], "IsoSprite", |_| Ok(Return::Null))
		.method("isFireInteractionObject", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isPropaneBBQ", &[], "boolean", |_| Ok(Return::Bool(false)));
	let b = highlight_flag_members(b);
	let b = highlight_colour_members(b);
	let b = outline_members(b);
	blink_members(b)
}

/// The blink of the tint and of the outline (spec OH13) and the outline's thickness, which the outline drawn as a silhouette ignores (OH12).
fn blink_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setBlink", &[BOOLEAN], "void", |c| set_blink(c, None, 0, Blinker::Tint))
		.method("setBlink", &[INT, BOOLEAN], "void", |c| {
			set_blink(c, Some(c.int32(0)), 1, Blinker::Tint)
		})
		.method("setOutlineHlBlink", &[BOOLEAN], "void", |c| {
			set_blink(c, None, 0, Blinker::Outline)
		})
		.method("setOutlineHlBlink", &[INT, BOOLEAN], "void", |c| {
			set_blink(c, Some(c.int32(0)), 1, Blinker::Outline)
		})
		.method("setOutlineThickness", &[FLOAT], "void", |_| nothing())
}

/// Which of the two things a blink flag makes blink.
#[derive(Clone, Copy)]
enum Blinker {
	Tint,
	Outline,
}

fn set_blink(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	flag_at: usize,
	blinker: Blinker,
) -> Result<Return, Exception> {
	let target = c.this()?;
	let held = c.host.object_highlights();
	let players = Players::of(player);
	match blinker {
		Blinker::Tint => held.set_blinks(target, players, c.bool(flag_at)),
		Blinker::Outline => held.set_outline_blinks(target, players, c.bool(flag_at)),
	}
	nothing()
}

/// A highlight set without a render count lasts one render, as with the count `true` (measured, tests/oracle/ui/probes/HL_flags.lua).
fn highlight_flag_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setHighlighted", &[BOOLEAN], "void", |c| set_highlighted(c, None, 0, true))
		.method("setHighlighted", &[BOOLEAN, BOOLEAN], "void", |c| {
			set_highlighted(c, None, 0, c.bool(1))
		})
		.method("setHighlighted", &[INT, BOOLEAN], "void", |c| {
			set_highlighted(c, Some(c.int32(0)), 1, true)
		})
		.method("setHighlighted", &[INT, BOOLEAN, BOOLEAN], "void", |c| {
			set_highlighted(c, Some(c.int32(0)), 1, c.bool(2))
		})
		.method("isHighlighted", &[], "boolean", |c| is_highlighted(c, None))
		.method("isHighlighted", &[INT], "boolean", |c| is_highlighted(c, Some(c.int32(0))))
}

/// Sets the highlight flag of the object the call is on (the argument `flag_at` is the flag), for one player or all.
pub fn set_highlighted(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	flag_at: usize,
	for_one_render: bool,
) -> Result<Return, Exception> {
	let target = c.this()?;
	c.host.object_highlights().set_highlighted(
		target,
		Players::of(player),
		c.bool(flag_at),
		for_one_render,
	);
	nothing()
}

fn is_highlighted(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
) -> Result<Return, Exception> {
	let target = c.this()?;
	let player = player.map(slot_of);
	Ok(Return::Bool(c.host.object_highlights().is_highlighted(target, player)))
}

fn highlight_colour_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setHighlightColor", &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
		set_colour(c, None, colour_of_floats(c, 0)?)
	})
	.method("setHighlightColor", &[INT, FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
		set_colour(c, Some(c.int32(0)), colour_of_floats(c, 1)?)
	})
	.method("setHighlightColor", &[INT, class(COLOUR_CLASS)], "void", |c| {
		set_colour(c, Some(c.int32(0)), colour_of_object(c, 1)?)
	})
	.method("setHighlightColor", &[class(COLOUR_CLASS)], "void", |c| {
		set_colour(c, None, colour_of_object(c, 0)?)
	})
	.method("getHighlightColor", &[], COLOR_CLASS, |c| highlight_colour(c, FIRST_PLAYER))
	.method("getHighlightColor", &[INT], COLOR_CLASS, |c| highlight_colour(c, slot_of(c.int32(0))))
}

fn set_colour(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	rgba: [f32; 4],
) -> Result<Return, Exception> {
	let target = c.this()?;
	c.host.object_highlights().set_colour(target, Players::of(player), rgba);
	nothing()
}

fn highlight_colour(
	c: &Ctx<'_, '_>,
	player: usize,
) -> Result<Return, Exception> {
	let target = c.this()?;
	let rgba = c.host.object_highlights().colour(target, player);
	Ok(make_colour(c.host.client(), COLOR_CLASS, rgba))
}

fn outline_members(b: ClassBuilder) -> ClassBuilder {
	let b = b
		.method("setOutlineHighlight", &[BOOLEAN], "void", |c| set_outline(c, None, 0))
		.method("setOutlineHighlight", &[INT, BOOLEAN], "void", |c| {
			set_outline(c, Some(c.int32(0)), 1)
		})
		.method("isOutlineHighlight", &[], "boolean", |c| is_outlined(c, None))
		.method("isOutlineHighlight", &[INT], "boolean", |c| is_outlined(c, Some(c.int32(0))))
		.method("setOutlineHlAttached", &[BOOLEAN], "void", |c| set_attached(c, None, 0))
		.method("setOutlineHlAttached", &[INT, BOOLEAN], "void", |c| {
			set_attached(c, Some(c.int32(0)), 1)
		})
		.method("isOutlineHlAttached", &[], "boolean", |c| is_attached(c, None))
		.method("isOutlineHlAttached", &[INT], "boolean", |c| is_attached(c, Some(c.int32(0))));
	b.method("setOutlineHighlightCol", &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
		set_outline_colour(c, None, colour_of_floats(c, 0)?)
	})
	.method("setOutlineHighlightCol", &[INT, FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
		set_outline_colour(c, Some(c.int32(0)), colour_of_floats(c, 1)?)
	})
	.method("setOutlineHighlightCol", &[INT, class(COLOUR_CLASS)], "void", |c| {
		set_outline_colour(c, Some(c.int32(0)), colour_of_object(c, 1)?)
	})
	.method("setOutlineHighlightCol", &[class(COLOUR_CLASS)], "void", |c| {
		set_outline_colour(c, None, colour_of_object(c, 0)?)
	})
	.method("getOutlineHighlightCol", &[INT], "int", |c| {
		let target = c.this()?;
		let packed = c.host.object_highlights().outline_colour(target, slot_of(c.int32(0)));
		Ok(Return::Int(i64::from(packed)))
	})
}

fn set_outline(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	flag_at: usize,
) -> Result<Return, Exception> {
	let target = c.this()?;
	c.host.object_highlights().set_outline(target, Players::of(player), c.bool(flag_at));
	nothing()
}

fn is_outlined(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
) -> Result<Return, Exception> {
	let target = c.this()?;
	Ok(Return::Bool(c.host.object_highlights().is_outlined(target, player.map(slot_of))))
}

fn set_attached(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	flag_at: usize,
) -> Result<Return, Exception> {
	let target = c.this()?;
	c.host.object_highlights().set_outline_attached(target, Players::of(player), c.bool(flag_at));
	nothing()
}

fn is_attached(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
) -> Result<Return, Exception> {
	let target = c.this()?;
	Ok(Return::Bool(c.host.object_highlights().is_outline_attached(target, player.map(slot_of))))
}

fn set_outline_colour(
	c: &Ctx<'_, '_>,
	player: Option<i32>,
	rgba: [f32; 4],
) -> Result<Return, Exception> {
	let target = c.this()?;
	c.host.object_highlights().set_outline_colour(target, Players::of(player), rgba);
	nothing()
}

/// A player index as a slot; an index no player has names a slot past the last, which holds nothing.
fn slot_of(index: i32) -> usize {
	usize::try_from(index).unwrap_or(PLAYER_SLOTS)
}

/// The four numbers of the arguments from `first`.
fn colour_of_floats(
	c: &Ctx<'_, '_>,
	first: usize,
) -> Result<[f32; 4], Exception> {
	Ok([c.float32(first), c.float32(first + 1), c.float32(first + 2), c.float32(first + 3)])
}

/// The numbers of the colour object given as argument `index`.
fn colour_of_object(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<[f32; 4], Exception> {
	let raw = c.host_object_raw(index).ok_or_else(|| fail("the argument is not a colour"))?;
	let colour = c.host.client().colors.borrow().get(raw as usize).copied();
	colour.ok_or_else(|| fail("the colour is not of this client"))
}
