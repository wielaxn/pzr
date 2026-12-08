//! The members of the Lua class `IsoTree`: the tree's health and size, and the blow of a weapon the shipped chop action makes (spec `sim/weapon-melee.md` WM13).
//!
//! The blow is the one a swing makes: the weapon's tree damage after its sharpness, half as strong again for an Axeman with an axe, taken from the tree's health with
//! the floor of each blow; a tree whose health is 0 or less is removed from its square at once. The health is the game's own table, shared with the World stage.

use pz_actors::combat::object_blows::tree_health_fall;
use pz_actors::combat::swing_roll::sharpness_share;
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_lua::{Exception, Return};
use pz_world::ecs::resources::object_health::{ObjectHealth, TENTHS_PER_POINT};
use pz_world::edit::WorldEdit;
use pz_world::objects::{log_yield, tree_health, tree_size};
use pz_world::{ObjectKind, SquarePos};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::door_calls::{apply, with_view};
use crate::support::host::fail;
use crate::support::map_squares::position_of;
use crate::support::params::{class, nothing};
use crate::support::target::Target;

/// The trait that makes an axe's blow on a tree half as strong again.
const AXEMAN_TRAIT: &str = "base:axeman";

/// Where a tree is: its square and its place in the square's list.
#[derive(Clone, Copy)]
struct TreePlace {
	square: SquarePos,
	index: usize,
}

impl TreePlace {
	fn key(self) -> (SquarePos, usize) {
		(self.square, self.index)
	}
}

fn this_place(c: &Ctx<'_, '_>) -> Result<TreePlace, Exception> {
	let Target::Object(object) = c.this()? else {
		return Err(fail("not a tree"));
	};
	let place = c
		.host
		.object_book()
		.map_place_of(object)
		.ok_or_else(|| fail("the object is not part of the map"))?;
	Ok(TreePlace {
		square: position_of(place.square),
		index: place.index,
	})
}

/// The size of the tree at the place, none when no tree stands there any more.
fn size_of(
	c: &Ctx<'_, '_>,
	place: TreePlace,
) -> Result<Option<u8>, Exception> {
	with_view(c.host, |world| {
		let object = world.square(place.square)?.object(place.index)?;
		(object.kind() == ObjectKind::Tree).then(|| tree_size(world, object.sprite()))
	})
}

fn health_table(c: &Ctx<'_, '_>) -> Result<ObjectHealth, Exception> {
	c.host.object_health().ok_or_else(|| fail("the game has no object health"))
}

/// Adds the tree members to the class builder.
pub fn tree_members(b: ClassBuilder) -> ClassBuilder {
	let blow_arguments = [class("IsoGameCharacter"), class("HandWeapon")];
	b.method("getSize", &[], "int", |c| {
		Ok(Return::Int(size_of(c, this_place(c)?)?.map_or(0, i64::from)))
	})
	.method("getLogYield", &[], "int", |c| {
		Ok(Return::Int(size_of(c, this_place(c)?)?.map_or(0, |size| i64::from(log_yield(size)))))
	})
	.method("getMaxHealth", &[], "int", |c| {
		Ok(Return::Int(size_of(c, this_place(c)?)?.map_or(0, |size| i64::from(tree_health(size)))))
	})
	.method("getHealth", &[], "int", |c| {
		let place = this_place(c)?;
		let Some(size) = size_of(c, place)? else {
			return Ok(Return::Int(0));
		};
		let left = health_table(c)?.left(place.key());
		Ok(Return::Int(i64::from(left.unwrap_or_else(|| tree_health(size)))))
	})
	.method("WeaponHit", &blow_arguments, "void", weapon_hit)
	// pzr:dev D1590 the tree shows no shudder when a weapon hits it: the effect is a drawing detail
	.method("WeaponHitEffects", &blow_arguments, "void", |_| nothing())
}

/// `WeaponHit(character, weapon)`: one blow of the weapon on the tree (WM13).
fn weapon_hit(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let place = this_place(c)?;
	let Some(size) = size_of(c, place)? else {
		return nothing();
	};
	let Target::Player(wielder) = c.character_arg(0)? else {
		return nothing();
	};
	let fall = blow_of(c, wielder, c.item_arg(1)?)?;
	let tenths = (fall * TENTHS_PER_POINT as f32).round() as i32;
	if tenths <= 0 {
		return nothing();
	}
	let mut health = health_table(c)?;
	if health.take_tree_blow(place.key(), tenths, tree_health(size)) <= 0 {
		health.forget(place.key());
		apply(
			c.host,
			vec![WorldEdit::RemoveObject {
				pos: place.square,
				index: place.index,
			}],
		)?;
	}
	nothing()
}

/// What the weapon in the wielder's hands takes from a tree: the weapon's tree damage after its sharpness, an Axeman's axe half as strong again.
fn blow_of(
	c: &Ctx<'_, '_>,
	wielder: pz_entities::hecs::Entity,
	weapon: pz_items::inventory::ItemId,
) -> Result<f32, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	let held = items.item(weapon).weapon().ok_or_else(|| fail("the argument is not a weapon"))?;
	let share = sharpness_share(held.wear().sharpness());
	let axeman = world.part::<KnownTraits>(wielder).is_ok_and(|traits| traits.has(AXEMAN_TRAIT));
	Ok(tree_health_fall(held.script.tree_damage, share, axeman && held.script.lists_axe))
}
