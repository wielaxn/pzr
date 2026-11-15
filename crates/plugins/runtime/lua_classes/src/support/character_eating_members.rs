//! What a character eats, drinks and reads: `Eat`, `DrinkFluid`, `ReadLiterature` (spec: sim/eating.md, sim/fluids-water.md, sim/timed-actions.md TA53).

use pz_items::reading::ReadingEffects;

use crate::support::builder::ClassBuilder;
use crate::support::character_calls::player;
use crate::support::character_events::fire_hand_changes;
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, FLOAT, class, nothing};

/// Adds `Eat` to `IsoGameCharacter`: the character eats a share of the food. The third argument (a utensil was used) changes nothing about
/// the bite (E11).
pub fn eating_members(b: ClassBuilder) -> ClassBuilder {
	b.method("Eat", &[class("InventoryItem"), FLOAT, BOOLEAN], "void", |c| {
		let (character, food) = (player(c)?, c.item_arg(0)?);
		let fraction = c.float32(1);
		let changes = c.host.world_mut()?.eat(character, food, fraction).map_err(fail)?;
		fire_hand_changes(c, character, &changes)?;
		nothing()
	})
	.method("DrinkFluid", &[class("InventoryItem"), FLOAT], "void", |c| {
		let (character, item) = (player(c)?, c.item_arg(0)?);
		let share = c.float32(1);
		c.host.world_mut()?.drink_fluid(character, item, share).map_err(fail)?;
		nothing()
	})
	// pzr:dev D417 reading stress is taken in hundredths of the bar, as a food's is: no measurement of what a reading does to stress exists
	.method("ReadLiterature", &[class("InventoryItem")], "void", |c| {
		let (character, item) = (player(c)?, c.item_arg(0)?);
		let effects = {
			let world = c.host.world()?;
			let full_type = world.items().item(item).full_type().to_owned();
			let data = world.item_data().map_err(fail)?;
			let script =
				data.catalog.get(&full_type).ok_or_else(|| fail("the item has no script"))?;
			ReadingEffects::from_script(script)
		};
		c.host.world_mut()?.read_literature(character, &effects).map_err(fail)?;
		nothing()
	})
}
