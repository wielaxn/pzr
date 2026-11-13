//! The named colours of the random colour pick (spec: sim/item-oncreate.md OC16).

use super::rows::TableRow;

/// One named colour: its name and its red, green and blue channels from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedColour {
	pub name: String,
	pub rgb: [f32; 3],
}

impl NamedColour {
	pub(super) fn from_row(row: &TableRow) -> NamedColour {
		NamedColour {
			name: row.id.clone(),
			rgb: parse_channels(&row.a),
		}
	}
}

/// The three channels of a cell `r,g,b`; a channel that is missing or not a number is 0.
pub fn parse_channels(cell: &str) -> [f32; 3] {
	let mut channels = [0.0; 3];
	for (slot, text) in channels.iter_mut().zip(cell.split(',')) {
		*slot = text.trim().parse().unwrap_or_default();
	}
	channels
}
