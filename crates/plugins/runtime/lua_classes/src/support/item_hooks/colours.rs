//! The colour creation functions (spec: sim/item-oncreate.md OC16): a colour drawn from a table, or taken from the item's fluid. A colour is
//! written to the item's three channels and the custom-colour flag is set, except for the hair dye.

use pz_data_items::creation_tables::{NamedColour, parse_channels, stock_tables};
use pz_items::inventory::ItemId;
use pz_lua::Exception;

use super::draw::{hook_item, pick, pick_weighted, quirks};
use crate::support::builder::Ctx;
use crate::support::host::fail;

const LIPSTICK_TABLE: &str = "color_lipstick_list";
const FABRIC_ROLL_TABLE: &str = "color_fabric_roll_list";
const SPRAY_PAINT_TABLE: &str = "color_spray_paint_list";
const TOY_PLANE_TABLE: &str = "color_toy_plane_list";

/// OC16: a pop bottle shows the fluid's own colour except for four fluids, whose colours are replaced.
const POP_BOTTLE_COLOURS: [(&str, [f32; 3]); 4] = [
	("Cola", [1.0, 0.0, 0.0]),
	("GingerAle", [0.0, 0.0, 1.0]),
	("SodaLime", [0.0, 1.0, 0.0]),
	("SodaPop", [1.0, 0.8, 0.0]),
];
/// The fluid that gives a pop bottle its second model.
const POP_FLUID: &str = "SodaPop";
const POP_MODEL_INDEX: i32 = 1;
const PLAIN_MODEL_INDEX: i32 = 0;

/// Writes the colour and, when `custom` is true, the custom-colour flag.
fn write_colour(
	c: &Ctx<'_, '_>,
	item: ItemId,
	colour: [f32; 3],
	custom: bool,
) -> Result<(), Exception> {
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let fields = items.item_mut(item).creation_mut();
	fields.set_colour(colour);
	fields.set_custom_colour(custom);
	Ok(())
}

/// A colour of a weighted list table.
fn write_listed_colour(
	c: &Ctx<'_, '_>,
	table: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick_weighted(c, stock_tables().rows(table));
	write_colour(c, item.id, parse_channels(&row.a), true)
}

pub fn on_create_lipstick(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_listed_colour(c, LIPSTICK_TABLE)
}

/// Fabric rolls and yarn take the lipstick colours (quirk Q335); the clean profile uses the fabric roll colours.
pub fn on_create_fabric_roll(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	// pzr:quirk Q335 faithful.items.fabric-lipstick-colours fabric rolls and yarn are coloured from the lipstick table; the clean profile uses the fabric roll table
	let table = if quirks(c)?.fabric_colour_uses_lipstick_table {
		LIPSTICK_TABLE
	} else {
		FABRIC_ROLL_TABLE
	};
	write_listed_colour(c, table)
}

pub fn on_create_spray_paint(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_listed_colour(c, SPRAY_PAINT_TABLE)
}

pub fn on_create_toy_plane(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_listed_colour(c, TOY_PLANE_TABLE)
}

/// A colour uniform over the named colours; the last of them is never drawn (quirk Q334).
pub fn on_create_random_colour(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let colours = stock_tables().colours();
	let drawable = drawable_colours(colours, quirks(c)?.random_colour_skips_last);
	write_colour(c, item.id, pick(c, drawable).rgb, true)
}

/// The colours the random pick can give: all but the last with quirk Q334, else all.
fn drawable_colours(
	colours: &[NamedColour],
	skips_last: bool,
) -> &[NamedColour] {
	// pzr:quirk Q334 faithful.items.random-colour-skips-last the random colour is drawn from all but the last named colour; the clean profile draws from all of them
	if skips_last {
		&colours[..colours.len().saturating_sub(1)]
	} else {
		colours
	}
}

/// The colour and name of the primary fluid of the item's container, when it holds one.
fn primary_fluid_of(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<Option<(String, [f32; 3])>, Exception> {
	let mut world = c.host.world_mut()?;
	let (primary, colour) = {
		let mut items = world.items_mut();
		let Some(container) = items.item_mut(item).fluid_container_mut() else {
			return Ok(None);
		};
		let Some(primary) = container.primary_fluid() else {
			return Ok(None);
		};
		(primary, container.colour())
	};
	let data = world.item_data().map_err(|e| fail(e.to_string()))?;
	Ok(Some((data.fluids.info(primary.fluid).name.clone(), colour)))
}

/// A soda can: the custom colour is the colour of its fluid.
pub fn on_create_soda_can(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	if let Some((_, colour)) = primary_fluid_of(c, item.id)? {
		write_colour(c, item.id, colour, true)?;
	}
	Ok(())
}

/// A hair dye bottle: the colour of its fluid, and the custom-colour flag stays off.
pub fn on_create_hair_dye_bottle(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	if let Some((_, colour)) = primary_fluid_of(c, item.id)? {
		write_colour(c, item.id, colour, false)?;
	}
	Ok(())
}

/// The colour a pop bottle shows for a fluid: the replaced colour of the four fluids, the fluid's own for any other.
fn pop_bottle_colour(
	fluid: &str,
	own: [f32; 3],
) -> [f32; 3] {
	POP_BOTTLE_COLOURS.iter().find(|(name, _)| *name == fluid).map_or(own, |(_, colour)| *colour)
}

/// A pop bottle: the colour by fluid, the second model for the pop fluid.
pub fn on_create_pop_bottle(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let Some((fluid, own)) = primary_fluid_of(c, item.id)? else {
		return Ok(());
	};
	write_colour(c, item.id, pop_bottle_colour(&fluid, own), true)?;
	let index = if fluid == POP_FLUID {
		POP_MODEL_INDEX
	} else {
		PLAIN_MODEL_INDEX
	};
	c.host.world_mut()?.items_mut().item_mut(item.id).creation_mut().set_model_index(index);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_four_replaced_fluids_get_their_own_colours() {
		let own = [0.5, 0.5, 0.5];
		assert_eq!(pop_bottle_colour("Cola", own), [1.0, 0.0, 0.0]);
		assert_eq!(pop_bottle_colour("GingerAle", own), [0.0, 0.0, 1.0]);
		assert_eq!(pop_bottle_colour("SodaLime", own), [0.0, 1.0, 0.0]);
		assert_eq!(pop_bottle_colour("SodaPop", own), [1.0, 0.8, 0.0]);
	}

	#[test]
	fn any_other_fluid_keeps_its_colour() {
		assert_eq!(pop_bottle_colour("ColaDiet", [0.2, 0.1, 0.1]), [0.2, 0.1, 0.1]);
	}

	#[test]
	fn the_faithful_pick_never_reaches_the_last_named_colour() {
		let colours = stock_tables().colours();
		let drawable = drawable_colours(colours, true);
		assert_eq!(drawable.len(), 141);
		assert!(drawable.iter().all(|colour| colour.name != "FruitPunch"));
	}

	#[test]
	fn the_clean_pick_reaches_every_named_colour() {
		let colours = stock_tables().colours();
		assert_eq!(drawable_colours(colours, false).len(), 142);
	}
}
