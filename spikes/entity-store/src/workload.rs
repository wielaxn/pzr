//! Synthetic world builder, a tiny RNG, and the per-entity kernels the benchmarks run.

use crate::components::*;
use crate::facade::{Entities, EntityId};

/// Small deterministic generator (xorshift64*); the spike needs no randomness quality.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    /// Seeded generator.
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `0..n`.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// What the generated world contains.
pub struct Spec {
    pub zombies: u32,
    pub players: u32,
    pub animals: u32,
    pub vehicles: u32,
    pub items: u32,
    /// Give zombies random combinations of the four toggled tags, as a long-running world would.
    pub fragmented: bool,
}

impl Spec {
    /// About 5,000 zombies and a few hundred of the other kinds.
    pub fn standard(fragmented: bool) -> Self {
        Self {
            zombies: 5_000,
            players: 20,
            animals: 100,
            vehicles: 100,
            items: 80,
            fragmented,
        }
    }

    /// Ten times the zombies, to see where parallel iteration starts to pay.
    pub fn large() -> Self {
        Self {
            zombies: 50_000,
            ..Self::standard(false)
        }
    }
}

/// The generated world and the ids a benchmark needs.
pub struct Built {
    pub entities: Entities,
    pub zombies: Vec<EntityId>,
    pub all: Vec<EntityId>,
}

fn zombie_bundle(rng: &mut Rng, target: Option<EntityId>) -> ZombieBundle {
    ZombieBundle {
        position: Position {
            x: rng.unit() * 600.0,
            y: rng.unit() * 600.0,
            z: 0.0,
        },
        velocity: Velocity {
            x: rng.unit() - 0.5,
            y: rng.unit() - 0.5,
        },
        health: Health(1.0 + rng.unit()),
        state: [
            ZombieState::Idle,
            ZombieState::Wander,
            ZombieState::Chase,
            ZombieState::Attack,
            ZombieState::Stagger,
        ][rng.below(5) as usize],
        target: Target(target.map(EntityId::to_backend)),
    }
}

/// A spawnable zombie at a random place (used by the churn benchmark).
pub fn random_zombie(rng: &mut Rng) -> ZombieBundle {
    zombie_bundle(rng, None)
}

/// Builds the world for `spec`.
pub fn build(spec: &Spec, seed: u64) -> Built {
    let mut rng = Rng::new(seed);
    let mut entities = Entities::new();
    let mut all = Vec::new();

    let mut players = Vec::new();
    for _ in 0..spec.players {
        let id = entities.spawn(PlayerBundle {
            position: pos(&mut rng),
            velocity: Velocity::default(),
            health: Health(100.0),
        });
        players.push(id);
        all.push(id);
    }
    for _ in 0..spec.animals {
        all.push(entities.spawn(AnimalBundle {
            position: pos(&mut rng),
            velocity: Velocity { x: 0.1, y: 0.0 },
            health: Health(20.0),
        }));
    }
    for _ in 0..spec.vehicles {
        let driver = players[rng.below(players.len() as u64) as usize];
        all.push(entities.spawn(VehicleBundle {
            position: pos(&mut rng),
            velocity: Velocity::default(),
            seats: [Some(driver), None, None, None],
        }));
    }
    for _ in 0..spec.items {
        all.push(entities.spawn(GroundItemBundle {
            position: pos(&mut rng),
        }));
    }
    let mut zombies = Vec::new();
    for _ in 0..spec.zombies {
        let target = (rng.below(4) == 0).then(|| players[rng.below(players.len() as u64) as usize]);
        let id = entities.spawn(zombie_bundle(&mut rng, target));
        if spec.fragmented {
            if rng.below(100) < 15 {
                let _ = entities.add_tag::<Crawling>(id);
            }
            if rng.below(100) < 10 {
                let _ = entities.add_tag::<Stunned>(id);
            }
            if rng.below(100) < 5 {
                let _ = entities.add_tag::<OnFire>(id);
            }
            if rng.below(100) < 10 {
                let _ = entities.add_tag::<Attacking>(id);
            }
        }
        zombies.push(id);
        all.push(id);
    }
    Built {
        entities,
        zombies,
        all,
    }
}

fn pos(rng: &mut Rng) -> Position {
    Position {
        x: rng.unit() * 600.0,
        y: rng.unit() * 600.0,
        z: 0.0,
    }
}

/// The light kernel: integrate position.
#[inline]
pub fn integrate(p: &mut Position, v: &Velocity, dt: f32) {
    p.x += v.x * dt;
    p.y += v.y * dt;
}

/// A heavier stand-in for a zombie update: steering towards a point, a state switch and some arithmetic.
/// Its cost per entity is measured, not assumed (see the benchmark output).
#[inline]
pub fn think(p: &mut Position, v: &mut Velocity, h: &mut Health, s: &mut ZombieState, dt: f32) {
    let (dx, dy) = (300.0 - p.x, 300.0 - p.y);
    let mut d2 = dx * dx + dy * dy + 1.0;
    let mut acc = 0.0f32;
    for i in 0..24 {
        d2 = d2.sqrt() + (i as f32) * 0.01 + 1.0;
        acc += d2.recip();
    }
    let speed = match *s {
        ZombieState::Idle | ZombieState::Stagger => 0.0,
        ZombieState::Wander => 0.4,
        ZombieState::Chase => 1.4,
        ZombieState::Attack => 0.2,
    };
    v.x = dx * acc * speed * 0.01;
    v.y = dy * acc * speed * 0.01;
    h.0 = (h.0 + 0.001 * dt).min(2.0);
    if acc < 0.001 {
        *s = ZombieState::Wander;
    }
    integrate(p, v, dt);
}
