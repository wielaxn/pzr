//! Rolling one list (spec: sim/loot-decay.md L4, L5, L16; loot-spawning LT17): a number of rolls, each going through the entries in order, each entry
//! spawning at most once per roll, the call ending at the first item that does not fit the container.

use pz_core::WorldRng;

use super::chance::{ChanceTerms, spawn_draws, spawns};
use super::items::{GunLoot, LootItems};
use super::options::LootOptions;
use super::state::{Wear, spares_at_spawn};
use super::tables::{ListFlags, PlainList};
use crate::logic::room;

/// An item the fill decided to make.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedItem {
	/// The text the item is made from.
	pub create_text: String,
	/// The switches of the list it came from, which set its state (loot-spawning LT10 to LT19).
	pub flags: ListFlags,
	/// Whether it came from a junk list.
	pub junk: bool,
	/// Whether the item is a companion another spawn brought (L16).
	pub companion: bool,
	/// LT18: the rounds a spare magazine holds.
	pub loaded_rounds: Option<i32>,
}

/// What the rolls of one container share: the container's room for items, the options, the draws and the terms of the chance.
pub struct Rolling<'a> {
	pub items: &'a dyn LootItems,
	pub options: &'a LootOptions,
	pub rng: &'a mut WorldRng,
	pub capacity: i32,
	pub density: f32,
	pub age_factor: f32,
	/// The weight the container holds so far, the items of the plan so far included.
	pub held_weight: f32,
	pub planned: Vec<PlannedItem>,
}

/// L4: the number of rolls of a list under the rolls multiplier, at least 1.
fn roll_count(
	rolls: i32,
	options: &LootOptions,
) -> i32 {
	((rolls as f32 * options.rolls_multiplier) as i32).max(1)
}

impl Rolling<'_> {
	/// One call: the rolls of one list (a junk list is a call of its own, made before the list's).
	pub fn roll_call(
		&mut self,
		list: &PlainList,
		junk: bool,
		flags: ListFlags,
	) {
		for _ in 0..roll_count(list.rolls, self.options) {
			if !self.roll_once(list, junk, flags) {
				return;
			}
		}
	}

	/// One roll through the entries: `false` when the call is over (an item did not fit, or the list ends at its first item).
	fn roll_once(
		&mut self,
		list: &PlainList,
		junk: bool,
		flags: ListFlags,
	) -> bool {
		for entry in &list.items {
			let Some(item) = self.items.resolve(&entry.name, self.options) else {
				continue;
			};
			let terms = ChanceTerms {
				junk,
				density: self.density,
				age_factor: self.age_factor,
			};
			let draws = spawn_draws(
				entry.chance,
				&item,
				list.flags.ignore_zombie_density,
				self.options,
				terms,
			);
			if !spawns(draws, self.rng) {
				continue;
			}
			if !room::fits(self.held_weight, item.weight, self.capacity) {
				return false;
			}
			self.held_weight += item.weight;
			self.planned.push(PlannedItem {
				create_text: item.create_text.clone(),
				flags,
				junk,
				companion: false,
				loaded_rounds: None,
			});
			self.bring_companion(&item.companion, flags);
			self.bring_spare_ammunition(&item.gun, flags);
			if list.flags.only_one {
				return false;
			}
		}
		true
	}

	/// L16: the item a script says comes with a spawn, as many times as its parent.
	fn bring_companion(
		&mut self,
		companion: &Option<String>,
		flags: ListFlags,
	) {
		let Some(text) = companion else {
			return;
		};
		self.planned.push(PlannedItem {
			create_text: text.clone(),
			flags,
			junk: false,
			companion: true,
			loaded_rounds: None,
		});
	}

	/// LT18: the spare magazines, loose rounds and boxes a firearm brings, made with no room test as a companion is.
	fn bring_spare_ammunition(
		&mut self,
		gun: &Option<GunLoot>,
		flags: ListFlags,
	) {
		let Some(gun) = gun else {
			return;
		};
		let magazine_max = gun.magazine.as_ref().map_or(0, |(_, max)| *max);
		let spares = spares_at_spawn(gun.profile, magazine_max, Wear::of(flags), flags, self.rng);
		if let Some((magazine, _)) = &gun.magazine {
			for rounds in spares.magazines {
				self.push_spare(magazine, flags, Some(rounds));
			}
		}
		if let Some(loose) = &gun.loose_rounds {
			for _ in 0..spares.loose_items {
				self.push_spare(loose, flags, None);
			}
		}
		if let Some(ammo_box) = &gun.ammo_box {
			for _ in 0..spares.boxes {
				self.push_spare(ammo_box, flags, None);
			}
		}
	}

	fn push_spare(
		&mut self,
		create_text: &str,
		flags: ListFlags,
		loaded_rounds: Option<i32>,
	) {
		self.planned.push(PlannedItem {
			create_text: create_text.to_owned(),
			flags,
			junk: false,
			companion: true,
			loaded_rounds,
		});
	}
}
