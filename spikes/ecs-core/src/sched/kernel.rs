//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! The zombie-like scenario for the handoff prototype (ecs.md 17.4, 17.8): one rule written as four
//! single-purpose steps, run three ways that must give the same state: merged into one loop, as four
//! whole-set systems passing records through handoff slots (and fused into one task by the planner), and
//! as a batched pipeline (the same four steps run per batch of rows over a small scratch).

use super::app::{App, Plugin, PluginCtx};
use super::param::{In, InTake, Local, Query};
use super::world::{Handoff, World};
use crate::store::{Chunk, Entity, With};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Position {
	pub x: f32,
	pub y: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Velocity {
	pub x: f32,
	pub y: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Health(pub f32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
	Idle,
	Wander,
	Chase,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Zombie;

const HEAVY_STEPS: usize = 6;
pub const BATCH_ROWS: usize = 256;
const DT: f32 = 0.1;

#[inline]
fn grind(mut d2: f32) -> f32 {
	let mut acc = 0.0f32;
	for i in 0..HEAVY_STEPS {
		d2 = d2.sqrt() + (i as f32) * 0.01 + 1.0;
		acc += d2.recip();
	}
	acc
}

/// Step 1: how well the zombie sees (reads the position).
#[inline]
pub fn sight(p: &Position) -> f32 {
	grind((300.0 - p.x).powi(2) + (300.0 - p.y).powi(2) + 1.0)
}

/// Step 2: how well it hears (reads the position and mode).
#[inline]
pub fn hearing(p: &Position, m: Mode) -> f32 {
	let base = grind(p.x * p.x + p.y * p.y + 1.0);
	if m == Mode::Idle { base * 0.5 } else { base }
}

/// What the decision step hands to the movement step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goal {
	pub speed: f32,
	pub wander: bool,
}

/// Step 3: decide the goal from what was seen and heard.
#[inline]
pub fn decide(seen: f32, heard: f32, m: Mode) -> Goal {
	let mix = grind(seen + heard + 1.0);
	let speed = match m {
		Mode::Idle => 0.0,
		Mode::Wander => 0.4,
		Mode::Chase => 1.4,
	};
	Goal {
		speed: speed * mix,
		wander: mix < 0.001,
	}
}

/// Step 4: move.
#[inline]
pub fn apply(p: &mut Position, v: &mut Velocity, h: &mut Health, m: &mut Mode, g: Goal) {
	let (dx, dy) = (300.0 - p.x, 300.0 - p.y);
	v.x = dx * g.speed * 0.01;
	v.y = dy * g.speed * 0.01;
	h.0 = (h.0 + 0.001 * DT).min(2.0);
	if g.wander {
		*m = Mode::Wander;
	}
	p.x += v.x * DT;
	p.y += v.y * DT;
}

/// The merged form: all four steps in one loop body.
#[inline]
pub fn merged_step(p: &mut Position, v: &mut Velocity, h: &mut Health, m: &mut Mode) {
	let seen = sight(p);
	let heard = hearing(p, *m);
	let goal = decide(seen, heard, *m);
	apply(p, v, h, m, goal);
}

/// Spawns `n` zombies on a deterministic spread.
pub fn spawn_zombies(world: &mut World, n: usize) -> Vec<Entity> {
	(0..n)
		.map(|i| {
			let f = i as f32;
			world.store.spawn((
				Zombie,
				Position {
					x: (f * 7.31) % 600.0,
					y: (f * 3.17) % 600.0,
				},
				Velocity::default(),
				Health(1.0 + (i % 7) as f32 * 0.1),
				[Mode::Idle, Mode::Wander, Mode::Chase][i % 3],
			))
		})
		.collect()
}

/// Order-sensitive hash of every zombie, by entity, so equal worlds hash equal.
pub fn zombie_hash(world: &World) -> u64 {
	let mut rows: Vec<(u64, [u32; 6])> = world
		.store
		.query::<(Entity, &Position, &Velocity, &Health, &Mode)>()
		.iter()
		.map(|(e, p, v, h, m)| {
			(
				e.to_bits(),
				[
					p.x.to_bits(),
					p.y.to_bits(),
					v.x.to_bits(),
					v.y.to_bits(),
					h.0.to_bits(),
					*m as u32,
				],
			)
		})
		.collect();
	rows.sort_unstable();
	let mut h = 0xCBF2_9CE4_8422_2325u64;
	for (e, vals) in rows {
		h = (h ^ e).wrapping_mul(0x100_0000_01B3);
		for v in vals {
			h = (h ^ u64::from(v)).wrapping_mul(0x100_0000_01B3);
		}
	}
	h
}

type ZQuery<'a> = Query<
	'a,
	(
		&'static mut Position,
		&'static mut Velocity,
		&'static mut Health,
		&'static mut Mode,
	),
	With<Zombie>,
>;

/// Records of one pass, aligned to the iteration order of the zombie query.
#[derive(Default)]
pub struct Sights(pub Vec<f32>);
#[derive(Default)]
pub struct Hears(pub Vec<f32>);
#[derive(Default)]
pub struct Goals(pub Vec<Goal>);

macro_rules! handoff_vec {
	($t:ty) => {
		impl Handoff for $t {
			fn clear(&mut self) {
				self.0.clear();
			}
			fn is_empty(&self) -> bool {
				self.0.is_empty()
			}
		}
	};
}
handoff_vec!(Sights);
handoff_vec!(Hears);
handoff_vec!(Goals);

/// The merged system: one loop.
pub fn zombies_merged(mut q: ZQuery) {
	for (p, v, h, m) in q.iter() {
		merged_step(p, v, h, m);
	}
}

pub fn pass_sight(mut q: Query<&Position, With<Zombie>>) -> Sights {
	Sights(q.iter().map(sight).collect())
}

pub fn pass_hearing(mut q: Query<(&Position, &Mode), With<Zombie>>) -> Hears {
	Hears(q.iter().map(|(p, m)| hearing(p, *m)).collect())
}

pub fn pass_decide(seen: In<Sights>, heard: In<Hears>, mut q: Query<&Mode, With<Zombie>>) -> Goals {
	Goals(
		q.iter()
			.zip(seen.0.iter().zip(&heard.0))
			.map(|(m, (s, h))| decide(*s, *h, *m))
			.collect(),
	)
}

pub fn pass_apply(mut goals: InTake<Goals>, mut q: ZQuery) {
	let goals = goals.take();
	for ((p, v, h, m), g) in q.iter().zip(goals.0) {
		apply(p, v, h, m, g);
	}
}

/// Scratch of the batched pipeline: records of the four steps for one batch of rows, in the L1 cache.
pub struct BatchScratch {
	seen: [f32; BATCH_ROWS],
	heard: [f32; BATCH_ROWS],
	goals: [Goal; BATCH_ROWS],
}

impl Default for BatchScratch {
	fn default() -> Self {
		Self {
			seen: [0.0; BATCH_ROWS],
			heard: [0.0; BATCH_ROWS],
			goals: [Goal::default(); BATCH_ROWS],
		}
	}
}

type Row<'a> = (
	&'a mut Position,
	&'a mut Velocity,
	&'a mut Health,
	&'a mut Mode,
);

fn k_sight(rows: &mut [Row<'_>], s: &mut BatchScratch) {
	for (i, r) in rows.iter().enumerate() {
		s.seen[i] = sight(r.0);
	}
}
fn k_hearing(rows: &mut [Row<'_>], s: &mut BatchScratch) {
	for (i, r) in rows.iter().enumerate() {
		s.heard[i] = hearing(r.0, *r.3);
	}
}
fn k_decide(rows: &mut [Row<'_>], s: &mut BatchScratch) {
	for (i, r) in rows.iter().enumerate() {
		s.goals[i] = decide(s.seen[i], s.heard[i], *r.3);
	}
}
fn k_apply(rows: &mut [Row<'_>], s: &mut BatchScratch) {
	for (i, r) in rows.iter_mut().enumerate() {
		apply(r.0, r.1, r.2, r.3, s.goals[i]);
	}
}

/// The four steps as kernels over a batch of rows; the planner-level fusion is emulated by running them
/// one after another per batch (the same step functions, no record leaves the scratch).
pub fn zombies_pipeline(mut q: ZQuery) {
	q.par_chunks(BATCH_ROWS, |chunk: Chunk<'_, _>| {
		let mut scratch = BatchScratch::default();
		let mut rows: Vec<Row<'_>> = Vec::with_capacity(BATCH_ROWS);
		chunk.for_each(|r| rows.push(r));
		k_sight(&mut rows, &mut scratch);
		k_hearing(&mut rows, &mut scratch);
		k_decide(&mut rows, &mut scratch);
		k_apply(&mut rows, &mut scratch);
	});
}

/// The same four systems, but each pass splits its work over the pool (parallel whole-set passes).
pub fn pass_apply_parallel(mut goals: InTake<Goals>, mut q: ZQuery, _l: Local<u32>) {
	let goals = goals.take();
	let mut idx = 0usize;
	// Records are aligned to iteration order, so a parallel apply walks chunks with their start offsets.
	for chunk in q.batches(BATCH_ROWS) {
		let start = idx;
		idx += chunk.len();
		let mut k = start;
		chunk.for_each(|(p, v, h, m)| {
			apply(p, v, h, m, goals.0[k]);
			k += 1;
		});
	}
}

/// Which form of the zombie rule a plugin installs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
	Merged,
	Chain,
	Pipeline,
}

pub struct ZombiePlugin {
	pub form: Form,
}

impl Plugin for ZombiePlugin {
	fn name(&self) -> &'static str {
		"zombies"
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.world.declare_kind::<Zombie>();
		match self.form {
			Form::Merged => {
				ctx.add_system("Zombies", "zombies.merged", zombies_merged);
			}
			Form::Chain => {
				ctx.add_system("Zombies", "zombies.sight", pass_sight);
				ctx.add_system("Zombies", "zombies.hearing", pass_hearing);
				ctx.add_system("Zombies", "zombies.decide", pass_decide);
				ctx.add_system("Zombies", "zombies.apply", pass_apply);
			}
			Form::Pipeline => {
				ctx.add_system("Zombies", "zombies.pipeline", zombies_pipeline);
			}
		}
	}
}

/// An app with only the zombie rule in a stage named `Zombies`.
pub fn zombie_app(form: Form, zombies: usize) -> App {
	let mut app = App::new(&["Zombies"]);
	app.add_plugin(&ZombiePlugin { form }).expect("plugin");
	spawn_zombies(&mut app.world, zombies);
	app
}
