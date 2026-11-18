//! The doors a key opens, highlighted for a player while the key's tooltip shows (spec `ui/object-highlight-callers.md` OC7, ledger `render.objects.highlight.key.001`).
//!
//! `Key.setHighlightDoors(player, key)`: the doors that open with the key, within 20 squares of the player on the player's floor and on a square the player has seen
//! (or whose other side the player has seen), are highlighted for that player, held; the colour of every door in the area is the object option colour. The next call
//! first clears the doors the last one highlighted; with no key or a padlock it clears and stops.

use std::cell::RefCell;
use std::rc::Rc;

use pz_items::inventory::{ItemClass, ItemId};
use pz_lua::{Exception, Return};
use pz_world::{ObjectKind, SquarePos, door_at};

use crate::support::builder::Ctx;
use crate::support::client::option_special_members::object_highlight_colour;
use crate::support::map_squares::{objects_of, position_of};
use crate::support::object_highlights::{PLAYER_SLOTS, Players};
use crate::support::params::nothing;
use crate::support::square_objects::map_object_target;
use crate::support::target::{Square, Target};

/// How far from the player, in squares each way, the doors are looked for.
const AREA_REACH: i32 = 20;
/// The script keys that make a key a padlock (a lock that is no key to a door).
const PADLOCK_KEYS: [&str; 2] = ["padlock", "digitalpadlock"];

/// Whether a player has seen a square.
pub type SeenTest = Rc<dyn Fn(SquarePos) -> bool>;

/// The doors each player has highlighted with a key, and how the host tells which squares a player has seen.
#[derive(Default)]
pub struct KeyDoors {
	highlighted: RefCell<[Vec<Target>; PLAYER_SLOTS]>,
	seen_test: RefCell<Option<SeenTest>>,
}

impl KeyDoors {
	/// Gives the host the test of the squares the player has seen. Without one every square counts as seen.
	pub fn set_seen_test(
		&self,
		test: SeenTest,
	) {
		self.seen_test.replace(Some(test));
	}

	fn is_seen(
		&self,
		square: SquarePos,
	) -> bool {
		// pzr:dev D1554 where the host was given no test of the squares a player has seen, every square counts as seen, so a door on a square never seen is highlighted too
		self.seen_test.borrow().as_ref().is_none_or(|test| test(square))
	}

	fn take(
		&self,
		slot: usize,
	) -> Vec<Target> {
		std::mem::take(&mut self.highlighted.borrow_mut()[slot])
	}

	fn remember(
		&self,
		slot: usize,
		door: Target,
	) {
		self.highlighted.borrow_mut()[slot].push(door);
	}
}

/// `Key.setHighlightDoors(player, key)`.
pub fn set_highlight_doors(
	c: &Ctx<'_, '_>,
	player: i32,
) -> Result<Return, Exception> {
	let Ok(slot) = usize::try_from(player) else {
		return nothing();
	};
	if slot >= PLAYER_SLOTS {
		return nothing();
	}
	let highlights = c.host.object_highlights();
	for door in c.host.key_doors().take(slot) {
		highlights.set_highlighted(door, Players::One(slot), false, false);
	}
	let key = match c.target_arg(1)? {
		Some(Target::Item(key)) => key,
		_ => return nothing(),
	};
	let Some(key_number) = door_key_number(c, key)? else {
		return nothing();
	};
	let Some(around) = player_square(c, slot) else {
		return nothing();
	};
	highlight_doors_around(c, slot, around, key_number)?;
	nothing()
}

/// The key number of an item that is a key to doors; `None` for anything else (no key, a padlock).
fn door_key_number(
	c: &Ctx<'_, '_>,
	key: ItemId,
) -> Result<Option<i32>, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	let item = items.item(key);
	if item.class() != ItemClass::Key {
		return Ok(None);
	}
	let script = world.item_data().ok().and_then(|data| data.catalog.get(item.full_type()).cloned());
	let is_padlock = script
		.is_some_and(|script| PADLOCK_KEYS.iter().any(|name| script.key_is_true(name)));
	Ok((!is_padlock).then(|| item.fields().key_id()))
}

/// The square of the local player, `None` for a player there is none of.
fn player_square(
	c: &Ctx<'_, '_>,
	slot: usize,
) -> Option<Square> {
	let entity = c.host.client().local_player.get().filter(|_| slot == 0)?;
	let at = c.host.position(Target::Player(entity));
	Some(Square {
		x: at[0].floor() as i32,
		y: at[1].floor() as i32,
		z: at[2].round() as i32,
	})
}

/// Colours every door of the area for the player and highlights those that open with the key.
fn highlight_doors_around(
	c: &Ctx<'_, '_>,
	slot: usize,
	around: Square,
	key_number: i32,
) -> Result<(), Exception> {
	let Some(terrain) = c.host.terrain() else {
		return Ok(());
	};
	let colour = object_highlight_colour(c.host.client());
	let highlights = c.host.object_highlights();
	for x in around.x - AREA_REACH..=around.x + AREA_REACH {
		for y in around.y - AREA_REACH..=around.y + AREA_REACH {
			let square = Square {
				x,
				y,
				z: around.z,
			};
			for facts in objects_of(&terrain, square).iter().filter(|facts| facts.kind == ObjectKind::Door) {
				let found = {
					let world = terrain.read();
					door_at(&*world, position_of(square), facts.index)
				};
				let Some(door) = found else {
					continue;
				};
				let target = map_object_target(c, square, facts)?;
				highlights.set_colour(target, Players::One(slot), colour);
				let sides = [
					position_of(square),
					if door.site.north {
						SquarePos::new(x, y - 1, around.z)
					} else {
						SquarePos::new(x - 1, y, around.z)
					},
				];
				let opens = door.state.key_number == key_number;
				if opens && sides.iter().any(|side| c.host.key_doors().is_seen(*side)) {
					highlights.set_highlighted(target, Players::One(slot), true, false);
					c.host.key_doors().remember(slot, target);
				}
			}
		}
	}
	Ok(())
}
