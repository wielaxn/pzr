//! Movement stage: a weapon at condition 0 in the primary hand leaves the hands when the player aims (spec weapon-equip WE12; ledger
//! `weapon.equip.leave.001`, measured on the stock: a bat in both hands, a hammer and a loaded pistol at condition 0 were all out of the hands
//! within 20 updates of the aim key being held, before any press; the item stays in the inventory).

use pz_actors::{Inventory, LocalPlayer};
use pz_entities::hecs::Entity;
use pz_entities::{In, Query, Res, ResMut};
use pz_items::inventory::{Hand, ItemStore};

use crate::ecs::handoffs::Aims;
use crate::ecs::resources::hand_requests::{HandRequest, HandRequests};

/// Asks the host to take the primary hand's weapon out of the hands for each aiming player whose weapon is broken.
pub fn release_broken_weapon(
	aims: In<Aims>,
	items: Option<Res<ItemStore>>,
	mut requests: ResMut<HandRequests>,
	mut players: Query<(Entity, &Inventory, &LocalPlayer)>,
) {
	let Some(items) = items else {
		return;
	};
	for (entity, inventory, _) in players.iter() {
		if aims.of(entity).is_some() && holds_broken_weapon(&items, inventory) {
			requests.0.push(HandRequest::ReleaseBrokenWeapon {
				player: entity,
			});
		}
	}
}

/// Whether the primary hand holds a weapon that is at condition 0.
fn holds_broken_weapon(
	items: &ItemStore,
	inventory: &Inventory,
) -> bool {
	let Some(held) = items.hand_item(inventory.container, Hand::Primary) else {
		return false;
	};
	let item = items.item(held);
	item.weapon().is_some() && item.condition().is_broken()
}
