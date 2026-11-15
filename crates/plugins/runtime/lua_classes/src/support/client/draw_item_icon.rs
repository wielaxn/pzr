//! `DrawItemIcon` of an element (spec/ui/drawing.md D18): the icon of an inventory item fitted in a box and tinted with the item's colour.

use std::rc::Rc;

use pz_lua::{Exception, Return, Value};
use pz_ui::Tint;
use pz_ui::logic::draw::texture_fitted::{AspectFit, BoxCall, draw_texture_aspect};
use pz_ui::logic::draw::texture_partial::draw_texture_icon_mask;

use super::ClientState;
use super::draw_arguments::{number, place_of, push_quad};
use super::item_book::ICON_TEXTURE_PREFIX;
use super::item_textures::item_icon_object;
use super::state_class::{Cx, StateClass, nothing};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, class};
use crate::support::target::Target;

/// The script key that names the colour mask picture of an icon.
const COLOUR_MASK_KEY: &str = "iconcolormask";

/// Adds `DrawItemIcon(item, x, y, alpha, width, height)` to an element class: the icon fitted in the box and tinted by the item's colour, or drawn
/// white with the colour mask over it in the item's colour when the script names a mask.
// pzr:dev D541 the fluid mask of an item that holds a fluid is not drawn over its icon: the fill level of a bottle's icon is not shown
pub fn with_item_icon(
	class_def: StateClass<ClientState>,
	host: &Rc<Host>,
) -> StateClass<ClientState> {
	let host = host.clone();
	let params = [class("InventoryItem"), DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE];
	class_def.method("DrawItemIcon", &params, "void", move |c| draw_item_icon(c, &host))
}

fn draw_item_icon(
	c: &Cx<'_, '_, ClientState>,
	host: &Host,
) -> Result<Return, Exception> {
	let Some(Value::Object(handle)) = c.value(0) else {
		return nothing();
	};
	let Some(Target::Item(item)) = host.target_of(handle.bits) else {
		return nothing();
	};
	let (full_type, colour) = {
		let world = host.world()?;
		let items = world.items();
		let held = items.item(item);
		(held.full_type().to_owned(), held.creation().colour())
	};
	let Some(object) = item_icon_object(c.state, &full_type) else {
		return nothing();
	};
	let Some(texture) = c.state.textures.borrow().texture(object) else {
		return nothing();
	};
	let place = place_of(c)?;
	let mask = colour_mask_object(c.state, host, item);
	let tint = match mask {
		Some(_) => Tint::new(1.0, 1.0, 1.0, number(c, 3)),
		None => Tint::new(
			f64::from(colour[0]),
			f64::from(colour[1]),
			f64::from(colour[2]),
			number(c, 3),
		),
	};
	let call = BoxCall {
		x: number(c, 1),
		y: number(c, 2),
		width: number(c, 4),
		height: number(c, 5),
		tint,
	};
	push_quad(c, draw_texture_aspect(&place, &texture, AspectFit::Inside, call));
	if let Some(mask) = mask.and_then(|object| c.state.textures.borrow().texture(object)) {
		let tint = Tint::new(
			f64::from(colour[0]),
			f64::from(colour[1]),
			f64::from(colour[2]),
			number(c, 3),
		);
		let call = BoxCall {
			tint,
			..call
		};
		push_quad(c, draw_texture_icon_mask(&place, &mask, 1.0, call));
	}
	nothing()
}

/// The texture object of the item's colour mask picture (`Item_<name of the script's IconColorMask>`), when its script names one the install has.
fn colour_mask_object(
	state: &ClientState,
	host: &Host,
	item: pz_items::inventory::ItemId,
) -> Option<usize> {
	let world = host.world().ok()?;
	let full_type = world.items().item(item).full_type().to_owned();
	let data = world.item_data().ok()?;
	let name = data.catalog.get(&full_type)?.key_text(COLOUR_MASK_KEY).map(str::to_owned)?;
	state.textures.borrow_mut().object_for(&format!("{ICON_TEXTURE_PREFIX}{name}"))
}
