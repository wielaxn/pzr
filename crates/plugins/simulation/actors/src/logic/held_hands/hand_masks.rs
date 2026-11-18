//! The hand masks and the punch rule (spec held-items HI5, HI6): what each arm does while a hand holds a bag, a torch or a heavy item.

use pz_items::inventory::{Hand, ItemId, ItemStore};

use super::hands_held::HandsHeld;

/// The text of a hand's mask when the hand can punch: empty.
const NO_MASK: &str = "";

const BAG_TEXT_RIGHT: &str = "holdingbagright";
const BAG_TEXT_LEFT: &str = "holdingbagleft";
const TORCH_TEXT_RIGHT: &str = "HoldingTorchRight";
const TORCH_TEXT_LEFT: &str = "HoldingTorchLeft";

/// The mask tags that make an item in a hand carried like a bag (spec HI5): a paint can and a concrete bucket have the bucket mask tag; an empty bucket has
/// only the plain bucket tag and is carried like a torch (measured, `sim.held.masks.002`).
const BAG_TAGS: [&str; 2] = ["base:helditemmaskbag", "base:helditemmaskbucket"];
/// The tag of items that stop the hand from punching (spec HI6).
const BLOCKS_SHOVE_TAG: &str = "base:helditemblocksshove";

/// HI6: a hand can punch when it holds nothing or a weapon. Any other item stops it when it is heavy (a bag, a container, an item with the heavy
/// tag), carries the tag that blocks the shove, or has a replacement or an animation mask for this hand.
pub fn can_punch(
	items: &ItemStore,
	held: Option<ItemId>,
	hand: Hand,
) -> bool {
	let Some(id) = held else {
		return true;
	};
	let item = items.item(id);
	if item.weapon().is_some() {
		return true;
	}
	let blocked = items.is_heavy_item(id)
		|| item.facts().has_tag(BLOCKS_SHOVE_TAG)
		|| item.facts().hand_mask(hand).is_some();
	!blocked
}

/// HI5: the mask of a hand: the one the item's script gives for the hand (an item that fills both hands gives it for the primary hand only, as
/// it is drawn once), else empty when the hand can punch, else by what the item is.
pub fn hand_mask(
	items: &ItemStore,
	held: HandsHeld,
	hand: Hand,
) -> String {
	let Some(id) = held.item_in(hand) else {
		return NO_MASK.to_owned();
	};
	let drawn_in_this_hand = hand == Hand::Primary || !held.in_both_hands();
	if drawn_in_this_hand && let Some(text) = items.item(id).facts().hand_mask(hand) {
		return text.to_owned();
	}
	if can_punch(items, Some(id), hand) {
		return NO_MASK.to_owned();
	}
	carried_mask(items, id, hand).to_owned()
}

/// HI5 (c): an item that stops the hand from punching and sets no text of its own: a bag or bucket tag gives the bag text, anything else the torch
/// text (measured: a bag or a petrol can in both hands gives the torch text on the left).
fn carried_mask(
	items: &ItemStore,
	id: ItemId,
	hand: Hand,
) -> &'static str {
	let facts = items.item(id).facts();
	let bag = BAG_TAGS.iter().any(|tag| facts.has_tag(tag));
	match (bag, hand) {
		(true, Hand::Primary) => BAG_TEXT_RIGHT,
		(true, Hand::Secondary) => BAG_TEXT_LEFT,
		(false, Hand::Primary) => TORCH_TEXT_RIGHT,
		(false, Hand::Secondary) => TORCH_TEXT_LEFT,
	}
}
