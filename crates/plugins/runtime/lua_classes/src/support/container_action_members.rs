//! What a timed action asks of the containers it moves items between: whether they still exist, whether they let an item go, where they sit, what
//! they sound like, and the rounding the room test uses (spec timed-actions TA32, TA33, TA37; items-containers R0).

use pz_items::inventory::{CHAIN_LEVELS, ContainerId, ItemStore, SpriteContainerFacts};
use pz_items::room::round_to_hundredths;
use pz_lua::Return;

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_args::this_container;
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};
use crate::support::target::Target;

// pzr:dev D354 every container still exists and allows the removal of its items: no world object that can vanish or forbid a removal exists yet
/// Adds the members to `ItemContainer`.
pub fn action_members(b: ClassBuilder) -> ClassBuilder {
	let b = b.method("isExistYet", &[], "boolean", |_| Ok(Return::Bool(true))).method(
		"isRemoveItemAllowed",
		&[class("InventoryItem")],
		"boolean",
		|_| Ok(Return::Bool(true)),
	);
	let b = placement_members(b);
	sound_members(b)
}

/// Where the container sits in the room, whether it is a seat and the mark that it was looted.
fn placement_members(b: ClassBuilder) -> ClassBuilder {
	// pzr:dev D407 no container is a vehicle seat: no vehicle exists yet
	b.method("getContainerPosition", &[], "String", |c| {
		sprite_fact(c, |facts| facts.position.as_deref())
	})
	.method("getFreezerPosition", &[], "String", |c| {
		sprite_fact(c, |facts| facts.freezer_position.as_deref())
	})
	.method("isVehicleSeat", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("isHasBeenLooted", &[], "boolean", |c| {
		let container = this_container(c)?;
		Ok(Return::Bool(c.host.world()?.items().container(container).is_looted()))
	})
	.method("setHasBeenLooted", &[BOOLEAN], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().set_container_looted(container, c.bool(0));
		nothing()
	})
	.static_fn("chainContainsContainingItem", &[class("ItemContainer"), INT], "boolean", |c| {
		let Some(Target::Container(container)) = c.target_arg(0)? else {
			return Err(fail("argument 1 is not an item container"));
		};
		let world = c.host.world()?;
		Ok(Return::Bool(chain_holds_item(&world.items(), container, c.int32(1))))
	})
	.static_fn("floatingPointCorrection", &[FLOAT], "float", |c| {
		Ok(Return::Float(round_to_hundredths(c.float32(0))))
	})
}

/// The sounds the container's sprite names, as data: nothing plays here (the audio pass), and a container no sprite made names none. The stove and
/// microwave tests are by type.
fn sound_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getTakeSound", &[], "String", |c| sprite_fact(c, |facts| facts.take_sound.as_deref()))
		.method("getPutSound", &[], "String", |c| {
			sprite_fact(c, |facts| facts.put_sound.as_deref())
		})
		.method("getOpenSound", &[], "String", |c| {
			sprite_fact(c, |facts| facts.open_sound.as_deref())
		})
		.method("getCloseSound", &[], "String", |c| {
			sprite_fact(c, |facts| facts.close_sound.as_deref())
		})
		.method("isStove", &[], "boolean", |c| container_is_of_type(c, STOVE_TYPE))
		.method("isMicrowave", &[], "boolean", |c| container_is_of_type(c, MICROWAVE_TYPE))
}

/// C1: the container types that are a stove and a microwave.
const STOVE_TYPE: &str = "stove";
const MICROWAVE_TYPE: &str = "microwave";

fn container_is_of_type(
	c: &Ctx<'_, '_>,
	kind: &str,
) -> Result<Return, pz_lua::Exception> {
	let container = this_container(c)?;
	Ok(Return::Bool(c.host.world()?.items().container(container).container_type() == kind))
}

/// One fact the container's sprite gave it, as text; none for a container no sprite made or a sprite that names none.
fn sprite_fact(
	c: &Ctx<'_, '_>,
	pick: impl Fn(&SpriteContainerFacts) -> Option<&str>,
) -> Result<Return, pz_lua::Exception> {
	let container = this_container(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let fact = items.container(container).sprite_facts().and_then(pick);
	Ok(fact.map_or(Return::Null, |text| Return::Text(text.to_owned())))
}

/// Whether the item with this id is the bag the container is the contents of, or a bag further out in the chain of bags (a bag cannot be put into
/// its own contents).
fn chain_holds_item(
	items: &ItemStore,
	container: ContainerId,
	id: i32,
) -> bool {
	let mut here = container;
	for _ in 0..=CHAIN_LEVELS {
		let Some(bag) = items.containing_item(here) else {
			return false;
		};
		if items.item(bag).game_id() == id {
			return true;
		}
		let Some(outer) = items.item(bag).container() else {
			return false;
		};
		here = outer;
	}
	false
}
