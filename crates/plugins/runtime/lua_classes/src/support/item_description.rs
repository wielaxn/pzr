//! How an item and a world item object print (`tostring` in Lua): the item prints as its full type, a colon, the class and a number; the world item
//! object as the item's name, two fixed words, the class and a number (spec: sim/inventory-engine.md TR6, measured by the S1 transfer probe, row
//! `pickup.world`).

use crate::support::host::Host;
use crate::support::item_names::item_name;
use crate::support::target::Target;

/// The two words the stock prints between a world item object's name and its class.
const WORLD_ITEM_NULLS: &str = "null:null";

/// `fullType:class@number` of an item.
pub fn item_text(
	host: &Host,
	target: Target,
	long_name: &str,
) -> String {
	let number = host.bits_of(target).raw;
	let full_type = match (target, host.world()) {
		(Target::Item(item), Ok(world)) => world.items().item(item).full_type().to_owned(),
		_ => String::new(),
	};
	format!("{full_type}:{long_name}@{number:x}")
}

/// `name:null:null:class@number` of a world item object.
pub fn world_item_text(
	host: &Host,
	target: Target,
	long_name: &str,
) -> String {
	let number = host.bits_of(target).raw;
	let name = match (target, host.world()) {
		(Target::WorldItem(item), Ok(world)) => item_name(host, &world, item),
		_ => String::new(),
	};
	format!("{name}:{WORLD_ITEM_NULLS}:{long_name}@{number:x}")
}
