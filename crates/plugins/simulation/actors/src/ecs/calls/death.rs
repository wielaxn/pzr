//! The death call of a player: the body that takes the whole inventory (spec player-death PE5, PE6).

use pz_items::inventory::{BodyMake, DeadBody, FloorSquare, ItemStore};

use crate::ecs::components::character::Inventory;
use crate::logic::placement::Position;

/// PE6: a body is never placed lower than this; a character below it lies at level 0.
const LOWEST_LEVEL: i32 = -32;

/// PE5, PE6: makes the body of a dead player on the square it lies on, with its container explored, and puts every item of the character's
/// inventory (the bags and their contents with it) into the body; the character is left with an empty inventory and no worn items. A body is made
/// once per character: the caller checks the record.
// pzr:dev D1707 the body holds the items of the character's container and no list of what was worn: the worn and attached lists of the body (PE6) are not kept, so a body shows no clothes
pub fn make_player_body(
	items: &mut ItemStore,
	inventory: Inventory,
	at: Position,
	female: bool,
) -> DeadBody {
	let (x, y, level) = at.square();
	let level = if level < LOWEST_LEVEL {
		0
	} else {
		level
	};
	let body = items.add_dead_body(
		FloorSquare {
			x,
			y,
			z: level,
		},
		BodyMake {
			female,
			animal: false,
			explored: true,
		},
	);
	items.clear_worn(inventory.container);
	let carried: Vec<_> = items.container(inventory.container).items().to_vec();
	for item in carried {
		items.add_item(body.container, item);
	}
	body
}
