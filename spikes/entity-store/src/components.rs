//! Plain-data components and typed spawn bundles for the synthetic workload.

use hecs::Entity;

use crate::facade::{Bundle, EntityId};

/// World position in tiles.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Movement per second in tiles.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

/// Hit points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Health(pub f32);

/// Coarse behaviour state of a zombie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ZombieState {
    Idle,
    Wander,
    Chase,
    Attack,
    Stagger,
}

/// The entity a creature is currently after. Stores a raw hecs id on purpose: it is the worst case for
/// the facade, which hides the id type from callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(pub Option<Entity>);

macro_rules! tags {
    ($($(#[$m:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $name;
    )+};
}

tags! {
    /// Kind marker: this entity is a zombie.
    Zombie,
    /// Kind marker: this entity is a player.
    Player,
    /// Kind marker: this entity is an animal.
    Animal,
    /// Kind marker: this entity is a vehicle.
    Vehicle,
    /// Kind marker: this entity is an item lying on the ground.
    GroundItem,
    /// Toggled tag: moves on the ground.
    Crawling,
    /// Toggled tag: briefly unable to act.
    Stunned,
    /// Toggled tag: burning.
    OnFire,
    /// Toggled tag: in the middle of an attack.
    Attacking,
    /// Marker: replicated state changed this tick.
    Dirty,
}

/// Tags as bits in one component, the alternative to marker components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagBits(pub u32);

/// Four seats and their occupants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seats(pub [Option<Entity>; 4]);

/// Components of a freshly spawned zombie.
pub struct ZombieBundle {
    pub position: Position,
    pub velocity: Velocity,
    pub health: Health,
    pub state: ZombieState,
    pub target: Target,
}

impl Bundle for ZombieBundle {
    type Parts = (Zombie, Position, Velocity, Health, ZombieState, Target);

    fn into_parts(self) -> Self::Parts {
        (
            Zombie,
            self.position,
            self.velocity,
            self.health,
            self.state,
            self.target,
        )
    }
}

/// Components of a freshly spawned player.
pub struct PlayerBundle {
    pub position: Position,
    pub velocity: Velocity,
    pub health: Health,
}

impl Bundle for PlayerBundle {
    type Parts = (Player, Position, Velocity, Health);

    fn into_parts(self) -> Self::Parts {
        (Player, self.position, self.velocity, self.health)
    }
}

/// Components of a freshly spawned animal.
pub struct AnimalBundle {
    pub position: Position,
    pub velocity: Velocity,
    pub health: Health,
}

impl Bundle for AnimalBundle {
    type Parts = (Animal, Position, Velocity, Health);

    fn into_parts(self) -> Self::Parts {
        (Animal, self.position, self.velocity, self.health)
    }
}

/// Components of a freshly spawned vehicle; seats hold entity ids (a relationship component).
pub struct VehicleBundle {
    pub position: Position,
    pub velocity: Velocity,
    pub seats: [Option<EntityId>; 4],
}

impl Bundle for VehicleBundle {
    type Parts = (Vehicle, Position, Velocity, Seats);

    fn into_parts(self) -> Self::Parts {
        let seats = self.seats.map(|s| s.map(EntityId::to_backend));
        (Vehicle, self.position, self.velocity, Seats(seats))
    }
}

/// Components of an item lying on the ground.
pub struct GroundItemBundle {
    pub position: Position,
}

impl Bundle for GroundItemBundle {
    type Parts = (GroundItem, Position);

    fn into_parts(self) -> Self::Parts {
        (GroundItem, self.position)
    }
}
