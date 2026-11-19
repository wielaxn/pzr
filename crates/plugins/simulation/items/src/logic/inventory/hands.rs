//! A character's two hands (CE1, PN1, PN2): they take what they are given, and each change of a hand is reported so the caller can fire the
//! hand's event. Spec: sim/inventory-engine.md CE1, sim/player-inventory.md PN1, PN2.

use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::store::ItemStore;

/// One of the two hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
	Primary,
	Secondary,
}

impl Hand {
	pub const BOTH: [Hand; 2] = [Hand::Primary, Hand::Secondary];
}

/// A hand that now holds something else (or nothing): the event of that hand fires with `now`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandChange {
	pub hand: Hand,
	pub now: Option<ItemId>,
}

impl ItemStore {
	/// The item in the hand of the character whose inventory this is.
	pub fn hand_item(
		&self,
		inventory: ContainerId,
		hand: Hand,
	) -> Option<ItemId> {
		match self.container(inventory).holder() {
			Holder::Character(carrying) => match hand {
				Hand::Primary => carrying.primary_hand,
				Hand::Secondary => carrying.secondary_hand,
			},
			_ => None,
		}
	}

	/// The item in the character's primary hand.
	pub fn primary_hand(
		&self,
		inventory: ContainerId,
	) -> Option<ItemId> {
		self.hand_item(inventory, Hand::Primary)
	}

	/// The item in the character's secondary hand.
	pub fn secondary_hand(
		&self,
		inventory: ContainerId,
	) -> Option<ItemId> {
		self.hand_item(inventory, Hand::Secondary)
	}

	/// `setPrimaryHandItem`: the hand takes any item, in the inventory or not (PN1). `None` when the hand already held it (nothing happens).
	pub fn set_primary_hand(
		&mut self,
		inventory: ContainerId,
		item: Option<ItemId>,
	) -> Option<HandChange> {
		self.set_hand(inventory, Hand::Primary, item)
	}

	/// `setSecondaryHandItem`.
	pub fn set_secondary_hand(
		&mut self,
		inventory: ContainerId,
		item: Option<ItemId>,
	) -> Option<HandChange> {
		self.set_hand(inventory, Hand::Secondary, item)
	}

	/// Puts the item (or nothing) in a hand and says what changed. Setting a hand to what it holds changes nothing (PN2).
	pub fn set_hand(
		&mut self,
		inventory: ContainerId,
		hand: Hand,
		item: Option<ItemId>,
	) -> Option<HandChange> {
		let carrying = self.carrying_mut(inventory)?;
		let slot = match hand {
			Hand::Primary => &mut carrying.primary_hand,
			Hand::Secondary => &mut carrying.secondary_hand,
		};
		if *slot == item {
			return None;
		}
		*slot = item;
		Some(HandChange {
			hand,
			now: item,
		})
	}

	/// `removeFromHands`: clears every hand that holds the item, in the order primary then secondary, and says which were cleared (CE1).
	pub fn remove_from_hands(
		&mut self,
		inventory: ContainerId,
		item: ItemId,
	) -> Vec<HandChange> {
		let mut changes = Vec::new();
		for hand in Hand::BOTH {
			if self.hand_item(inventory, hand) == Some(item) {
				changes.extend(self.set_hand(inventory, hand, None));
			}
		}
		changes
	}

	/// Whether the character whose inventory this is holds the item in a hand (`isHandItem`).
	pub fn is_held_by(
		&self,
		inventory: ContainerId,
		item: ItemId,
	) -> bool {
		Hand::BOTH.iter().any(|&hand| self.hand_item(inventory, hand) == Some(item))
	}

	/// The hand a character holds the item in, the primary hand first; none when no hand holds it.
	pub fn hand_holding(
		&self,
		item: ItemId,
	) -> Option<Hand> {
		let inventory = self.equip_holder(item)?;
		Hand::BOTH.into_iter().find(|&hand| self.hand_item(inventory, hand) == Some(item))
	}

	/// `getEquipParent`: the inventory of the character that holds the item in a hand.
	pub fn equip_holder(
		&self,
		item: ItemId,
	) -> Option<ContainerId> {
		self.character_inventories()
			.iter()
			.copied()
			.find(|&inventory| self.is_held_by(inventory, item))
	}
}
