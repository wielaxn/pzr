//! The clothes of the new character: the worn items of the description are made anew, put into the player's inventory and worn, and the description's own
//! worn list is emptied (spec/sim/player-creation.md PS8, live-start LS17).

use std::cell::Cell;

use pz_entities::hecs::Entity;
use pz_items::inventory::{ItemId, ItemVisual};
use pz_lua_classes::support::host::Host;
use pz_lua_classes::support::human_wear_rules::HumanWearRules;

/// One garment of the description: where it is worn, what it is and how it looks.
struct Garment {
	location: String,
	full_type: String,
	visual: Option<ItemVisual>,
}

// pzr:dev D310 the description's holder character is removed after the player is dressed: the game's world holds one character
/// Dresses the player in the clothes of the description (the wardrobe) and sends the wardrobe away: the game's world holds the player alone, and a Lua
/// that asks for the description's worn list later gets a new, empty wardrobe. A description with no clothes leaves the player undressed.
pub fn dress_from_description(
	host: &Host,
	wardrobe: &Cell<Option<Entity>>,
	player: Entity,
) {
	let Some(held) = wardrobe.take() else {
		return;
	};
	for garment in garments_of(host, held) {
		wear_new_copy(host, player, &garment);
	}
	if let Ok(mut world) = host.world_mut() {
		let _ = world.runner.world.despawn(held);
	}
}

/// The garments the wardrobe wears, in the order of its worn list.
fn garments_of(
	host: &Host,
	wardrobe: Entity,
) -> Vec<Garment> {
	let Ok(world) = host.world() else {
		return Vec::new();
	};
	let Ok(inventory) = world.inventory_of(wardrobe) else {
		return Vec::new();
	};
	let items = world.items();
	items
		.worn_entries(inventory)
		.iter()
		.map(|worn| Garment {
			location: worn.location.clone(),
			full_type: items.item(worn.item).full_type().to_owned(),
			visual: items.item(worn.item).visual().copied(),
		})
		.collect()
}

/// Makes a new item like the garment, puts it into the player's inventory and wears it.
fn wear_new_copy(
	host: &Host,
	player: Entity,
	garment: &Garment,
) {
	let book = host.location_book().borrow();
	let rules = HumanWearRules::new(&book);
	let Ok(mut world) = host.world_mut() else {
		return;
	};
	let Ok(item) = world.instance_item(&garment.full_type) else {
		return;
	};
	let Ok(inventory) = world.inventory_of(player) else {
		return;
	};
	let mut items = world.items_mut();
	copy_visual(&mut items, item, garment.visual);
	items.add_item(inventory, item);
	items.wear_item(inventory, &garment.location, item, &rules);
}

fn copy_visual(
	items: &mut pz_items::inventory::ItemStore,
	item: ItemId,
	visual: Option<ItemVisual>,
) {
	if let (Some(copy), Some(target)) = (visual, items.item_mut(item).visual_mut()) {
		*target = copy;
	}
}
