//! How worn the list an item comes from makes it (spec: sim/loot-spawning.md LT11 to LT15, LT19): the list's switches ranked by how much they damage.

use crate::logic::loot_fill::tables::ListFlags;

/// How much the list damages what it spawns, the first switch that applies by this order: shop, trash, worn, rotten, none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wear {
	/// LT19: every item comes pristine.
	Pristine,
	/// LT13: tools are left at condition 1, almost every drainable at one use, clothing wet and torn, foods rotten.
	Trash,
	/// LT14: tools are damaged, drainables used, foods rotten more often than not.
	Worn,
	/// LT15: foods are rotten, clothing is torn as often as in a worn list; the rest is as in a plain list.
	Rotten,
	/// LT11, LT12: the chances of a list with no switch.
	Plain,
}

impl Wear {
	/// The wear of the list with these switches.
	pub fn of(flags: ListFlags) -> Wear {
		if flags.shop {
			Wear::Pristine
		} else if flags.trash {
			Wear::Trash
		} else if flags.worn {
			Wear::Worn
		} else if flags.rotten {
			Wear::Rotten
		} else {
			Wear::Plain
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_shop_list_overrides_every_other_switch_and_trash_outranks_worn() {
		let flags = ListFlags {
			shop: true,
			trash: true,
			worn: true,
			rotten: true,
			..ListFlags::default()
		};
		assert_eq!(Wear::of(flags), Wear::Pristine);
		assert_eq!(
			Wear::of(ListFlags {
				trash: true,
				worn: true,
				..ListFlags::default()
			}),
			Wear::Trash
		);
		assert_eq!(
			Wear::of(ListFlags {
				worn: true,
				rotten: true,
				..ListFlags::default()
			}),
			Wear::Worn
		);
		assert_eq!(
			Wear::of(ListFlags {
				rotten: true,
				..ListFlags::default()
			}),
			Wear::Rotten
		);
		assert_eq!(Wear::of(ListFlags::default()), Wear::Plain);
	}
}
