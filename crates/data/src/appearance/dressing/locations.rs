//! Body locations: the slots clothing is worn in, in the order they are worn, and which slots exclude each other.
//! The table is filled by the game's Lua at start-up (`BodyLocations`); this is the structure it fills.
//! spec: data.clothing.outfits.001 O6.

use std::collections::HashSet;

/// The slots of one group (`Human`): their order, which hold several items, and the exclusions.
#[derive(Debug, Clone, Default)]
pub struct BodyLocations {
    ids: Vec<String>,
    multi_item: Vec<bool>,
    exclusive: HashSet<(usize, usize)>,
}

impl BodyLocations {
    /// Adds a slot after the existing ones (the order slots are created in is the order items are worn in).
    pub fn add_location(&mut self, id: &str, holds_several_items: bool) {
        if self.index_of(id).is_some() {
            return;
        }
        self.ids.push(id.to_owned());
        self.multi_item.push(holds_several_items);
    }

    /// Makes two slots exclude each other. Unknown slots are ignored.
    pub fn set_exclusive(&mut self, first: &str, second: &str) {
        if let (Some(a), Some(b)) = (self.index_of(first), self.index_of(second)) {
            self.exclusive.insert((a, b));
        }
    }

    /// The position of a slot in the group's order.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.ids.iter().position(|existing| existing == id)
    }

    /// O6 step 1: the slot holds several items at once.
    pub fn holds_several_items(&self, index: usize) -> bool {
        self.multi_item.get(index).copied().unwrap_or(false)
    }

    /// O6 step 2: wearing something in one slot removes what is worn in the other (in both directions).
    pub fn exclude_each_other(&self, first: usize, second: usize) -> bool {
        self.exclusive.contains(&(first, second)) || self.exclusive.contains(&(second, first))
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}
