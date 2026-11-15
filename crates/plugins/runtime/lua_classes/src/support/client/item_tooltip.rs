//! What the item rows of a tooltip are made from: the tooltip font and the paddings it gives (spec/ui/windows-and-widgets.md W4).

use std::sync::Arc;

use pz_assets::LoadedFont;
use pz_ui::logic::draw::text_measure::measure_width;

use super::ClientState;

/// The font the tooltip rows use: the option's `Small` default (the option is not read yet, see deviation D550).
const TOOLTIP_FONT: &str = "Small";
/// The digit whose width gives the side paddings.
const PADDING_DIGIT: &str = "0";

pub fn tooltip_font(state: &ClientState) -> Option<Arc<LoadedFont>> {
	state.fonts.borrow().font(TOOLTIP_FONT)
}

/// The padding left and right (the width of the digit `0`) and top and bottom (half of it, whole division), W4.
pub fn tooltip_padding(state: &ClientState) -> Option<(i32, i32)> {
	let font = tooltip_font(state)?;
	let side = measure_width(&font, PADDING_DIGIT);
	Some((side, side / 2))
}
