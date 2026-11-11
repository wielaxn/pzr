//! The Lua class `zombie.core.Colors`: the named colours of the game and the colour-blind palette, looked up by name or by position in the list.
//! The data is `spec/data/system-colors.tsv` (measured on the stock). Each lookup of a colour gives a new colour object.

use std::rc::Rc;

use pz_data_entity_scripts::xui_skins::{
	Color as TableColor, REPORTED_SYSTEM_COLOR_COUNT, colour_blind_palette, system_colors,
};
use pz_lua::{ClassDef, Return, Value};

use crate::support::client::colour_objects::{COLOR_CLASS, make_colour};
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.core.Colors";
pub const CLASS_NAME: &str = "Colors";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

type Palette = &'static [(String, TableColor)];

fn game_colours() -> Palette {
	system_colors()
}

fn colour_blind_colours() -> Palette {
	colour_blind_palette()
}

fn rgba(colour: TableColor) -> [f32; 4] {
	[colour.r, colour.g, colour.b, colour.a]
}

/// The colour of a name as a new colour object, nil for a name the palette does not hold.
fn by_name(
	c: &Cx<'_, '_, ClientState>,
	palette: Palette,
) -> Return {
	let name = c.text(0).unwrap_or_default();
	palette
		.iter()
		.find(|(known, _)| known == name)
		.map_or(Return::Null, |(_, colour)| make_colour(c.state, COLOR_CLASS, rgba(*colour)))
}

/// The colour at a position of the list, nil outside it.
fn by_index(
	c: &Cx<'_, '_, ClientState>,
	palette: Palette,
) -> Return {
	usize::try_from(c.int(0))
		.ok()
		.and_then(|at| palette.get(at))
		.map_or(Return::Null, |(_, colour)| make_colour(c.state, COLOR_CLASS, rgba(*colour)))
}

fn name_at(
	c: &Cx<'_, '_, ClientState>,
	palette: Palette,
) -> Return {
	usize::try_from(c.int(0))
		.ok()
		.and_then(|at| palette.get(at))
		.map_or(Return::Null, |(name, _)| Return::Text(name.clone()))
}

fn exists(
	c: &Cx<'_, '_, ClientState>,
	palette: Palette,
) -> Return {
	let name = c.text(0).unwrap_or_default();
	Return::Bool(palette.iter().any(|(known, _)| known == name))
}

fn names(
	c: &Cx<'_, '_, ClientState>,
	palette: Palette,
) -> Return {
	let values = palette.iter().map(|(name, _)| Value::text(name)).collect();
	c.state.lists.make("ArrayList", values)
}

/// The members of one palette, under the names the game's list (`""`) or the colour-blind palette (`"CB_"`) gives them.
fn palette_members(
	class: StateClass<ClientState>,
	prefix: &str,
	palette: fn() -> Palette,
	count: fn() -> i64,
) -> StateClass<ClientState> {
	let member = |name: &str| format!("{prefix}{name}");
	class
		.static_fn(&member("GetColorByName"), &[TEXT], COLOR_CLASS, move |c| {
			Ok(by_name(c, palette()))
		})
		.static_fn(&member("GetColorFromIndex"), &[INT], COLOR_CLASS, move |c| {
			Ok(by_index(c, palette()))
		})
		.static_fn(&member("GetColorNameFromIndex"), &[INT], "String", move |c| {
			Ok(name_at(c, palette()))
		})
		.static_fn(&member("ColorExists"), &[TEXT], "boolean", move |c| Ok(exists(c, palette())))
		.static_fn(&member("GetColorNames"), &[], "ArrayList", move |c| Ok(names(c, palette())))
		.static_fn(&member("GetColorsCount"), &[], "int", move |_| Ok(Return::Int(count())))
}

/// What the game's count function reports (it answers 142 for the 144 names of its list).
fn game_count() -> i64 {
	REPORTED_SYSTEM_COLOR_COUNT as i64
}

fn colour_blind_count() -> i64 {
	colour_blind_colours().len() as i64
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME);
	let class = palette_members(class, "", game_colours, game_count);
	palette_members(class, "CB_", colour_blind_colours, colour_blind_count).build()
}
