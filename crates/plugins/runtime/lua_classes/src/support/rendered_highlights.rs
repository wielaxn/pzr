//! The highlights the world's pictures draw this frame: the highlighted objects of the map by their place in their square's list, and the highlighted
//! floor items by item (spec: render/object-highlight.md OH7).

use std::collections::HashMap;

use pz_items::inventory::ItemId;
use pz_world::{HighlightLook, ObjectHighlight, SquarePos};

use crate::support::host::Host;
use crate::support::target::Target;

/// The player the pictures are drawn for.
const DRAWN_PLAYER: usize = 0;

/// What one frame draws highlighted.
#[derive(Debug, Default, PartialEq)]
pub struct RenderedHighlights {
	/// Objects of the map.
	pub objects: Vec<ObjectHighlight>,
	/// Items lying on a floor, with how each is drawn.
	pub floor_items: HashMap<ItemId, HighlightLook>,
}

impl Host {
	/// The highlights this frame draws, in a fixed order (objects by square and place). Taking the list counts one render of every
	/// highlight set for one render. An object a script made that stands on no square of the map has no picture to tint and is left out.
	pub fn highlights_for_render(&self) -> RenderedHighlights {
		let mut shown = RenderedHighlights::default();
		self.object_highlights().advance_blink_by_clock();
		for highlighted in self.object_highlights().take_for_render(DRAWN_PLAYER) {
			match highlighted.target {
				Target::Object(object) => {
					if let Some(place) = self.object_book().map_place_of(object) {
						shown.objects.push(ObjectHighlight {
							pos: SquarePos::new(place.square.x, place.square.y, place.square.z),
							index: place.index,
							look: highlighted.look,
						});
					}
				}
				Target::WorldItem(item) => {
					shown.floor_items.insert(item, highlighted.look);
				}
				_ => {}
			}
		}
		shown.objects.sort_by_key(|highlight| {
			(highlight.pos.x, highlight.pos.y, highlight.pos.z, highlight.index)
		});
		shown
	}
}
