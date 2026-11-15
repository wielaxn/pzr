//! `DoTooltip(tooltip)` of an item: the rows the item writes into an item tooltip helper (`ObjectTooltip`): its name and its weight. While the helper only
//! measures, the call works out the size the rows need and draws nothing; otherwise it draws the rows (spec/ui/windows-and-widgets.md W4).

use pz_lua::{Exception, Return};
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use pz_ui::{ElementId, ElementPlace, Tint};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::item_tooltip::{tooltip_font, tooltip_padding};
use crate::support::host::fail;
use crate::support::item_calls::this_item;
use crate::support::item_names::item_name;
use crate::support::params::{class, nothing};

/// The key of the label of the weight row.
const WEIGHT_KEY: &str = "Tooltip_item_Weight";
/// The widest letter, whose width sets the gap between a label and its value (W4: at least 8 pixels).
const GAP_LETTER: &str = "W";
const LEAST_GAP: i32 = 8;
const NAME_TINT: Tint = Tint::new(1.0, 1.0, 1.0, 1.0);
const ROW_TINT: Tint = Tint::new(0.8, 0.8, 0.8, 1.0);

// pzr:dev D550 an item's tooltip has two rows, its name and its weight, in the Small font: the rows each kind of item writes in the stock (condition, calories, uses and the rest) are not specified yet
/// Adds `DoTooltip` to `InventoryItem`.
pub fn item_tooltip_members(b: ClassBuilder) -> ClassBuilder {
	b.method("DoTooltip", &[class("ObjectTooltip")], "void", do_tooltip)
}

fn do_tooltip(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Some(raw) = c.host_object_raw(0) else {
		return nothing();
	};
	let tooltip = ElementId(raw as u32);
	let state = c.host.client();
	let (Some(font), Some((pad_x, pad_y))) = (tooltip_font(state), tooltip_padding(state)) else {
		return nothing();
	};
	let item = this_item(c)?;
	let (name, weight) = {
		let world = c.host.world()?;
		(item_name(c.host, &world, item), world.items().unequipped_weight(item))
	};
	let label = state.texts.borrow().get_text(WEIGHT_KEY, &[]).unwrap_or_default();
	let value = shown_weight(weight);
	let gap = measure_width(&font, GAP_LETTER).max(LEAST_GAP);
	let line = font.font.line_height();
	let name_width = measure_width(&font, &name);
	let row_width = measure_width(&font, &label) + gap + measure_width(&font, &value);
	let width = pad_x * 2 + name_width.max(row_width);
	let height = pad_y * 2 + line * 2;
	let measure_only = state.tooltips.borrow().get(&tooltip).is_some_and(|held| held.measure_only);
	let mut tree = state.tree.borrow_mut();
	let held =
		tree.get_mut(tooltip).ok_or_else(|| fail("the tooltip is not part of this client"))?;
	held.width = held.width.max(width as f32);
	held.height = height as f32;
	if measure_only {
		return nothing();
	}
	let place = ElementPlace {
		x: tree.absolute_x(tooltip),
		y: tree.absolute_y(tooltip),
		scroll_x: 0.0,
		scroll_y: 0.0,
		visible: true,
	};
	drop(tree);
	let mut frame = state.frame.borrow_mut();
	let rows = [
		(name, pad_x, pad_y, NAME_TINT),
		(label, pad_x, pad_y + line, ROW_TINT),
		(
			value,
			pad_x + row_width - measure_width(&font, &shown_weight(weight)),
			pad_y + line,
			ROW_TINT,
		),
	];
	for (text, x, y, tint) in rows {
		let call = TextCall {
			x: f64::from(x),
			y: f64::from(y),
			tint,
			anchor: TextAnchor::Left,
			skips_off_screen: false,
		};
		for quad in draw_text(&place, &font, &text, call) {
			frame.push_quad(quad);
		}
	}
	nothing()
}

/// The weight as the tooltip shows it: two decimals at most, no trailing zeros.
fn shown_weight(weight: f32) -> String {
	let text = format!("{weight:.2}");
	text.trim_end_matches('0').trim_end_matches('.').to_owned()
}
