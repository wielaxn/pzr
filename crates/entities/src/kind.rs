//! Entity kinds: the coarse tag every entity carries from the moment it is spawned.
//!
//! A kind says what sort of thing an entity is (a zombie, a vehicle, a stored object on a square). It is stored
//! twice on purpose: as a small [`EntityKind`] value that handles and per-kind tables use at run time, and as a
//! zero-size marker type (such as [`ZombieKind`]) that queries use to filter by kind at no cost. Finer
//! distinctions, such as a door versus a window, are components, not kinds.
//!
//! The list is hand-written and grows with the domain crates. A new kind is one variant, one marker type and one
//! line in [`EntityKind::ALL`].

use std::ops::{Index, IndexMut};

use crate::store::Component;

/// What sort of thing an entity is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum EntityKind {
	/// A human player character.
	Player,
	/// A zombie.
	Zombie,
	/// A wild or farm animal.
	Animal,
	/// A vehicle.
	Vehicle,
	/// An item lying on the ground.
	GroundItem,
	/// A built or map object on a square: door, window, wall, furniture, container, tree, light, plant.
	WorldObject,
}

/// How many kinds exist.
pub const KIND_COUNT: usize = 6;

impl EntityKind {
	/// Every kind, in code order.
	pub const ALL: [EntityKind; KIND_COUNT] = [
		EntityKind::Player,
		EntityKind::Zombie,
		EntityKind::Animal,
		EntityKind::Vehicle,
		EntityKind::GroundItem,
		EntityKind::WorldObject,
	];

	/// The small number that stands for this kind in handles passed to Lua and in logs.
	pub const fn code(self) -> u8 {
		self as u8
	}

	/// The kind with the given code, or `None` for a number no kind uses.
	pub fn from_code(code: u8) -> Option<EntityKind> {
		EntityKind::ALL.get(usize::from(code)).copied()
	}

	/// Position of this kind in tables that hold one entry per kind.
	pub const fn index(self) -> usize {
		self as usize
	}
}

/// A zero-size marker component for one kind. Spawning with `K` adds both the marker and the run-time tag.
pub trait Kind: Component + Default {
	/// The run-time kind this marker stands for.
	const KIND: EntityKind;
}

macro_rules! kind_marker {
    ($(#[$doc:meta] $marker:ident => $kind:ident),* $(,)?) => {
        $(
            #[$doc]
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
            pub struct $marker;

            impl Kind for $marker {
                const KIND: EntityKind = EntityKind::$kind;
            }
        )*
    };
}

kind_marker! {
	/// Marker for [`EntityKind::Player`].
	PlayerKind => Player,
	/// Marker for [`EntityKind::Zombie`].
	ZombieKind => Zombie,
	/// Marker for [`EntityKind::Animal`].
	AnimalKind => Animal,
	/// Marker for [`EntityKind::Vehicle`].
	VehicleKind => Vehicle,
	/// Marker for [`EntityKind::GroundItem`].
	GroundItemKind => GroundItem,
	/// Marker for [`EntityKind::WorldObject`].
	WorldObjectKind => WorldObject,
}

/// The run-time kind of an entity, stored on every entity by `spawn`. Not nameable outside this crate, so no
/// caller can change or remove it.
#[derive(Clone, Copy, Debug)]
pub struct KindTag(pub(crate) EntityKind);

/// One value of `T` for each kind, indexed by [`EntityKind`].
#[derive(Debug)]
pub struct PerKind<T> {
	entries: [T; KIND_COUNT],
}

impl<T> PerKind<T> {
	/// A table whose entry for each kind is built by `make`.
	pub fn from_fn(mut make: impl FnMut(EntityKind) -> T) -> Self {
		PerKind {
			entries: std::array::from_fn(|i| make(EntityKind::ALL[i])),
		}
	}

	/// All entries with their kinds, in code order.
	pub fn iter(&self) -> impl Iterator<Item = (EntityKind, &T)> {
		EntityKind::ALL.into_iter().zip(self.entries.iter())
	}

	/// All entries mutably with their kinds, in code order.
	pub fn iter_mut(&mut self) -> impl Iterator<Item = (EntityKind, &mut T)> {
		EntityKind::ALL.into_iter().zip(self.entries.iter_mut())
	}
}

impl<T: Default> Default for PerKind<T> {
	fn default() -> Self {
		PerKind::from_fn(|_| T::default())
	}
}

impl<T> Index<EntityKind> for PerKind<T> {
	type Output = T;

	fn index(&self, kind: EntityKind) -> &T {
		&self.entries[kind.index()]
	}
}

impl<T> IndexMut<EntityKind> for PerKind<T> {
	fn index_mut(&mut self, kind: EntityKind) -> &mut T {
		&mut self.entries[kind.index()]
	}
}
