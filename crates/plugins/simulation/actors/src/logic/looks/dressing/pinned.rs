//! Dressing from a tester's list of items instead of an outfit's draws.

use pz_core::rng::WorldRng;

use super::Dresser;
use super::colour::Tint;
use super::worn::WornItems;

/// The texture and base texture a pinned garment wears: the first of each, so a tester's list always draws the same.
const FIRST_TEXTURE: i32 = 0;

/// A garment a tester asks a placed zombie to wear instead of the outfit's draws: the item's full type and, when the tester gives one, its tint.
// pzr:ext D1560 a tester can dress a placed zombie from a list of items (`worn=` of the place command) instead of the outfit's draws, so a layer pair can be looked at; the original dresses a zombie only from its outfit
#[derive(Debug, Clone, PartialEq)]
pub struct PinnedGarment {
	/// The full item type (`Base.Jumper_VNeck`).
	pub item_type: String,
	/// The red, green and blue factors of the tint; `None` wears the garment untinted.
	pub tint: Option<[f32; 3]>,
}

impl Dresser<'_> {
	/// The garments worn after putting on the pinned ones in the order given, each at its own body location in place of what is worn there. An item the
	/// install has no clothing for is an error.
	pub fn dress_pinned(
		&self,
		garments: &[PinnedGarment],
		rng: &mut WorldRng,
	) -> Result<WornItems, String> {
		let mut worn = WornItems::default();
		for garment in garments {
			self.wear_item_type(&garment.item_type, rng, &mut worn)?;
			if let Some(item) =
				worn.items.iter_mut().find(|item| item.item_type == garment.item_type)
			{
				item.texture_choice = FIRST_TEXTURE;
				item.base_texture = FIRST_TEXTURE;
				item.tint = garment.tint.map_or(Tint::WHITE, |[red, green, blue]| Tint {
					red,
					green,
					blue,
				});
			}
		}
		Ok(worn)
	}
}
