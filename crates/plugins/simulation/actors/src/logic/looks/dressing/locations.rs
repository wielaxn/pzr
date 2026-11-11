//! Body locations: the slots clothing is worn in, in the order they are worn, and which slots exclude each other.
//! The table is filled by the game's Lua at start-up (`BodyLocations`); this is the structure it fills: the slots in order, which
//! hold several items, which exclude each other (symmetric), which hide the model of another and which make another use its
//! alternate model (both from the first to the second). spec: data.clothing.outfits.001 O6, render.models.assembly.001 MA3.

use std::collections::HashSet;

/// The slots of one group (`Human`): their order, which hold several items, and the exclusions.
#[derive(Debug, Clone, Default)]
pub struct BodyLocations {
	ids: Vec<String>,
	multi_item: Vec<bool>,
	exclusive: HashSet<(usize, usize)>,
	hide_model: HashSet<(usize, usize)>,
	alt_model: HashSet<(usize, usize)>,
}

impl BodyLocations {
	/// Adds a slot after the existing ones (the order slots are created in is the order items are worn in).
	pub fn add_location(
		&mut self,
		id: &str,
		holds_several_items: bool,
	) {
		if self.index_of(id).is_some() {
			return;
		}
		self.ids.push(id.to_owned());
		self.multi_item.push(holds_several_items);
	}

	/// Makes two slots exclude each other, both ways. Unknown slots are ignored.
	pub fn set_exclusive(
		&mut self,
		first: &str,
		second: &str,
	) {
		if let (Some(a), Some(b)) = (self.index_of(first), self.index_of(second)) {
			self.exclusive.insert((a, b));
			self.exclusive.insert((b, a));
		}
	}

	/// MA3: an item in the first slot hides the model of an item in the second. Unknown slots are ignored.
	pub fn set_hide_model(
		&mut self,
		hider: &str,
		hidden: &str,
	) {
		if let (Some(a), Some(b)) = (self.index_of(hider), self.index_of(hidden)) {
			self.hide_model.insert((a, b));
		}
	}

	/// MA3: an item in the first slot makes an item in the second use its alternate model. Unknown slots are ignored.
	pub fn set_alt_model(
		&mut self,
		changer: &str,
		changed: &str,
	) {
		if let (Some(a), Some(b)) = (self.index_of(changer), self.index_of(changed)) {
			self.alt_model.insert((a, b));
		}
	}

	/// Sets whether the slot holds several items at once. An unknown slot is ignored.
	pub fn set_multi_item(
		&mut self,
		id: &str,
		holds_several_items: bool,
	) {
		if let Some(at) = self.index_of(id) {
			self.multi_item[at] = holds_several_items;
		}
	}

	/// Moves a slot to a position of the order (the other slots keep their order and close the gap). Unknown slots stay as they are.
	pub fn move_to_index(
		&mut self,
		id: &str,
		new_index: usize,
	) {
		let Some(old) = self.index_of(id) else {
			return;
		};
		let new_index = new_index.min(self.ids.len() - 1);
		let id = self.ids.remove(old);
		let multi = self.multi_item.remove(old);
		self.ids.insert(new_index, id);
		self.multi_item.insert(new_index, multi);
		let moved = |at: usize| match at {
			at if at == old => new_index,
			at if old < new_index && at > old && at <= new_index => at - 1,
			at if new_index < old && at >= new_index && at < old => at + 1,
			at => at,
		};
		let renumber = |pairs: &HashSet<(usize, usize)>| -> HashSet<(usize, usize)> {
			pairs.iter().map(|&(a, b)| (moved(a), moved(b))).collect()
		};
		self.exclusive = renumber(&self.exclusive);
		self.hide_model = renumber(&self.hide_model);
		self.alt_model = renumber(&self.alt_model);
	}

	/// The position of a slot in the group's order.
	pub fn index_of(
		&self,
		id: &str,
	) -> Option<usize> {
		self.ids.iter().position(|existing| existing == id)
	}

	/// O6 step 1: the slot holds several items at once.
	pub fn holds_several_items(
		&self,
		index: usize,
	) -> bool {
		self.multi_item.get(index).copied().unwrap_or(false)
	}

	/// O6 step 2: wearing something in one slot removes what is worn in the other (in both directions).
	pub fn exclude_each_other(
		&self,
		first: usize,
		second: usize,
	) -> bool {
		self.exclusive.contains(&(first, second))
	}

	/// MA3: an item in the first slot hides the model of an item in the second.
	pub fn hides_model(
		&self,
		hider: usize,
		hidden: usize,
	) -> bool {
		self.hide_model.contains(&(hider, hidden))
	}

	/// MA3: an item in the first slot makes an item in the second use its alternate model.
	pub fn makes_alt_model(
		&self,
		changer: usize,
		changed: usize,
	) -> bool {
		self.alt_model.contains(&(changer, changed))
	}

	/// The name of the slot at a position of the order.
	pub fn id_at(
		&self,
		index: usize,
	) -> Option<&str> {
		self.ids.get(index).map(String::as_str)
	}

	/// How many ordered pairs of slots the first set (`hide`) holds.
	pub fn hide_pair_count(&self) -> usize {
		self.hide_model.len()
	}

	/// How many ordered pairs of slots make an alternate model.
	pub fn alt_pair_count(&self) -> usize {
		self.alt_model.len()
	}

	/// How many ordered pairs of slots exclude each other (each exclusion counts both ways).
	pub fn exclusive_pair_count(&self) -> usize {
		self.exclusive.len()
	}

	/// How many slots hold several items.
	pub fn multi_item_count(&self) -> usize {
		self.multi_item.iter().filter(|&&multi| multi).count()
	}

	pub fn len(&self) -> usize {
		self.ids.len()
	}

	pub fn is_empty(&self) -> bool {
		self.ids.is_empty()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn three_slots() -> BodyLocations {
		let mut locations = BodyLocations::default();
		for id in ["base:shirt", "base:hat", "base:jacket"] {
			locations.add_location(id, false);
		}
		locations
	}

	#[test]
	fn exclusion_is_both_ways_and_hide_and_alt_go_from_the_first_to_the_second() {
		let mut locations = three_slots();
		locations.set_exclusive("base:hat", "base:jacket");
		locations.set_hide_model("base:jacket", "base:shirt");
		locations.set_alt_model("base:hat", "base:shirt");
		assert!(locations.exclude_each_other(1, 2) && locations.exclude_each_other(2, 1));
		assert_eq!(locations.exclusive_pair_count(), 2);
		assert!(locations.hides_model(2, 0) && !locations.hides_model(0, 2));
		assert!(locations.makes_alt_model(1, 0) && !locations.makes_alt_model(0, 1));
	}

	#[test]
	fn a_pair_with_an_unknown_slot_is_ignored() {
		let mut locations = three_slots();
		locations.set_hide_model("base:jacket", "base:nothing");
		locations.set_alt_model("base:nothing", "base:shirt");
		assert_eq!((locations.hide_pair_count(), locations.alt_pair_count()), (0, 0));
	}

	#[test]
	fn moving_a_slot_renumbers_the_pairs() {
		let mut locations = three_slots();
		locations.set_hide_model("base:jacket", "base:shirt");
		locations.move_to_index("base:jacket", 0);
		assert_eq!(locations.id_at(0), Some("base:jacket"));
		assert_eq!(locations.index_of("base:shirt"), Some(1));
		assert!(locations.hides_model(0, 1));
	}
}
