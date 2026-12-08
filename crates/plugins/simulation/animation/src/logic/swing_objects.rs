//! The objects a swing reaches at its collision moment and what its blow does to each (spec `sim/weapon-melee.md` WM12 to WM14; `sim/doors-windows.md` D7).
//!
//! Reads the world through [`WorldView`] and the built objects as a list of facts; changes nothing. The decisions are the swing's; the world applies the damage.

use pz_actors::StruckObject;
use pz_actors::combat::object_blows::{barricade_health_fall, door_health_fall};
use pz_actors::combat::object_tries::object_tries;
use pz_entities::hecs::Entity;
use pz_nav::collision::edge_contents;
use pz_world::ecs::resources::object_health::{
	DamageTarget, ObjectDamage, TENTHS_PER_POINT, WINDOW_HEALTH,
};
use pz_world::{ObjectKind, SquarePos, WorldView, door_on_edge, window_on_edge};

/// An object the swing reached.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReachedObject {
	/// A shut door of the map with no barricade on it.
	Door {
		square: SquarePos,
		index: usize,
	},
	/// A window of the map with its glass whole and no barricade on it.
	Window {
		square: SquarePos,
		index: usize,
	},
	/// The barricade on a door or a window: it takes the blow in place of what it is on.
	Barricade {
		square: SquarePos,
		index: usize,
	},
	/// A tree of the map.
	Tree {
		square: SquarePos,
		index: usize,
	},
	/// A built object or a compost bin, an entity of its own, and the square it stands on.
	Built {
		entity: Entity,
		square: SquarePos,
	},
}

/// A built object and the square it stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuiltAt {
	pub entity: Entity,
	pub square: SquarePos,
}

// pzr:dev D1592 only the map's doors, windows, barricades and trees and the built-object entities are tried; a diagonal way is never blocked; a shove or a stomp tries nothing
/// WM12: the objects the swing of a player standing on `standing` and facing `angle` reaches, in the order they are hit: a built object of the square ahead, the last tree
/// there, then the edges the facing points at, each with at most one door or window. A built object or a tree behind a wall, a window or a shut door is out of reach.
pub fn objects_reached(
	world: &dyn WorldView,
	standing: SquarePos,
	angle: f64,
	built: &[BuiltAt],
) -> Vec<ReachedObject> {
	let tries = object_tries(angle);
	let at = |dx: i32, dy: i32| SquarePos::new(standing.x + dx, standing.y + dy, standing.z);
	let ahead = at(tries.ahead.0, tries.ahead.1);
	let mut reached = Vec::new();
	if way_is_clear(world, standing, ahead) {
		reached.extend(built.iter().rev().find(|object| object.square == ahead).map(|object| {
			ReachedObject::Built {
				entity: object.entity,
				square: object.square,
			}
		}));
		reached.extend(last_tree_on(world, ahead));
	}
	for edge in &tries.edges {
		reached.extend(door_or_window_on(world, at(edge.dx, edge.dy), edge.north));
	}
	reached
}

/// WM12: the way to the square ahead is clear unless a wall, a window or a shut door lies on the edge between (a low fence does not stop it).
fn way_is_clear(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	let contents = edge_contents(world, from, to);
	!contents.blocks_walking() || contents.is_vaultable()
}

/// WM13: only the last tree found on a square takes the hit.
fn last_tree_on(
	world: &dyn WorldView,
	square: SquarePos,
) -> Option<ReachedObject> {
	let found = world.square(square)?;
	found.objects().enumerate().filter(|(_, object)| object.kind() == ObjectKind::Tree).last().map(
		|(index, _)| ReachedObject::Tree {
			square,
			index,
		},
	)
}

/// WM12: what the edge holds that a blow reaches: a barricade first (on the door or the window), else a door that is shut, else a window whose glass is whole. A door that is
/// open and a window that is smashed are not hit.
// pzr:dev D1587 a window that is already smashed is not hit: the spec says nothing of a second blow on one
fn door_or_window_on(
	world: &dyn WorldView,
	holder: SquarePos,
	north: bool,
) -> Option<ReachedObject> {
	if let Some(door) = door_on_edge(world, holder, north) {
		let (square, index) = (door.site.square, door.site.index);
		if door.state.barricade.is_some() {
			return Some(ReachedObject::Barricade {
				square,
				index,
			});
		}
		if !door.state.open {
			return Some(ReachedObject::Door {
				square,
				index,
			});
		}
	}
	let window = window_on_edge(world, holder, north)?;
	let (square, index) = (window.site.square, window.site.index);
	if window.state.barricade.is_some() {
		return Some(ReachedObject::Barricade {
			square,
			index,
		});
	}
	(!window.state.smashed && !window.state.glass_removed).then_some(ReachedObject::Window {
		square,
		index,
	})
}

/// What the weapon does to objects: the door damage after sharpness and the tree fall (WM12a, WM13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponBlow {
	/// The script's door damage after sharpness (`dd`).
	pub door_damage: i32,
	/// The health a blow takes from a tree.
	pub tree_fall: f32,
}

/// The wielder's side of a blow on a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wielder {
	pub strength_level: u8,
}

/// What a blow does to one object: the damage the world is asked for, or the damage a built object takes itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlowEffect {
	/// Damage for the world to apply in its stage.
	World(ObjectDamage),
	/// The blow on a built object: the health it loses.
	Built {
		entity: Entity,
		damage: i32,
	},
}

/// WM12 to WM13: the effect of one blow on a reached object. `extra` says the door's rare second damage is taken (one blow in `DOOR_EXTRA_ONE_IN`).
/// A weapon with no door damage (the bare hands) does nothing to a window or a barricade; a weapon with no tree damage does nothing to a tree.
pub fn blow_on(
	object: ReachedObject,
	weapon: WeaponBlow,
	wielder: Wielder,
	extra: bool,
) -> Option<BlowEffect> {
	match object {
		ReachedObject::Door {
			square,
			index,
		} => Some(world_damage(
			square,
			index,
			door_health_fall(weapon.door_damage, wielder.strength_level, extra),
			DamageTarget::Object,
		)),
		ReachedObject::Window {
			square,
			index,
		} => (weapon.door_damage > 0)
			.then(|| world_damage(square, index, WINDOW_HEALTH, DamageTarget::Object)),
		ReachedObject::Barricade {
			square,
			index,
		} => (weapon.door_damage > 0).then(|| {
			world_damage(
				square,
				index,
				barricade_health_fall(weapon.door_damage),
				DamageTarget::Barricade,
			)
		}),
		ReachedObject::Tree {
			square,
			index,
		} => {
			let tenths = (weapon.tree_fall * TENTHS_PER_POINT as f32).round() as i32;
			(tenths > 0).then(|| world_damage(square, index, tenths, DamageTarget::Tree))
		}
		ReachedObject::Built {
			entity,
			..
		} => Some(BlowEffect::Built {
			entity,
			damage: weapon.door_damage,
		}),
	}
}

fn world_damage(
	square: SquarePos,
	index: usize,
	amount: i32,
	target: DamageTarget,
) -> BlowEffect {
	BlowEffect::World(ObjectDamage {
		pos: square,
		index,
		amount,
		target,
	})
}

/// Everything one swing did to the objects it reached.
#[derive(Debug, Default, PartialEq)]
pub struct ObjectOutcome {
	/// The damage the world is asked to apply, in the order the objects were hit.
	pub damage: Vec<ObjectDamage>,
	/// The health each built object loses.
	pub built: Vec<(Entity, i32)>,
	/// The squares that hear the swing's noise of 20 (WM12): one for each object that took a blow.
	pub noisy_squares: Vec<SquarePos>,
	/// The objects `OnWeaponHitThumpable` names, in the order found (the trees are not among them).
	pub struck: Vec<StruckObject>,
	/// Every object the swing reached was a tree: `OnWeaponHitTree` fires (WM13).
	pub only_trees: bool,
	/// How many doors took a blow: each costs the wielder the door exertion (WM12a).
	pub doors_hit: usize,
}

/// WM12 to WM14: the effect of the swing's blows on the objects it reached. `extra_draws` gives one draw of the door's rare damage for each reached object, in order.
pub fn strike_objects(
	reached: &[ReachedObject],
	weapon: WeaponBlow,
	wielder: Wielder,
	extra_draws: &[bool],
) -> ObjectOutcome {
	let mut outcome = ObjectOutcome {
		only_trees: !reached.is_empty()
			&& reached.iter().all(|object| matches!(object, ReachedObject::Tree { .. })),
		..ObjectOutcome::default()
	};
	for (object, &extra) in reached.iter().zip(extra_draws) {
		if let Some(struck) = struck_object_of(*object) {
			outcome.struck.push(struck);
		}
		let Some(effect) = blow_on(*object, weapon, wielder, extra) else {
			continue;
		};
		outcome.noisy_squares.push(square_of(*object));
		outcome.doors_hit += usize::from(matches!(object, ReachedObject::Door { .. }));
		match effect {
			BlowEffect::World(damage) => outcome.damage.push(damage),
			BlowEffect::Built {
				entity,
				damage,
			} => outcome.built.push((entity, damage)),
		}
	}
	outcome
}

/// The object as the Lua event names it; a tree has no `OnWeaponHitThumpable`.
fn struck_object_of(object: ReachedObject) -> Option<StruckObject> {
	match object {
		ReachedObject::Door {
			square,
			index,
		}
		| ReachedObject::Window {
			square,
			index,
		}
		| ReachedObject::Barricade {
			square,
			index,
		} => Some(StruckObject::Map {
			x: square.x,
			y: square.y,
			level: square.z,
			index,
		}),
		ReachedObject::Built {
			entity,
			..
		} => Some(StruckObject::Built(entity)),
		ReachedObject::Tree {
			..
		} => None,
	}
}

fn square_of(object: ReachedObject) -> SquarePos {
	match object {
		ReachedObject::Door {
			square,
			..
		}
		| ReachedObject::Window {
			square,
			..
		}
		| ReachedObject::Barricade {
			square,
			..
		}
		| ReachedObject::Tree {
			square,
			..
		}
		| ReachedObject::Built {
			square,
			..
		} => square,
	}
}
