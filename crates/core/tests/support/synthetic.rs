//! Partial Rust port of the author's own engine (C++).
//!
//! Support shared by the integration tests and the benchmark (each includes this file with `#[path]`), not part
//! of the crate: synthetic schedules of many plugins and systems with
//! random declared access, ordering sets and handoffs (no cycles by construction), and bodies that are either
//! empty (to price the scheduler) or mix their reads into their writes (so a wrong order changes the state).
//! It uses the public API only.

// each includer uses a part of it
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use pz_entities::hecs::World;
use pz_entities::{
	Access, App, ClosureSystem, NodeDesc, Plugin, PluginCtx, PluginKey, Runner, StageId,
	SystemBuilder, SystemIo,
};

#[derive(Clone, Copy, Debug)]
pub struct SynthConfig {
	pub stages: usize,
	pub plugins: usize,
	pub systems: usize,
	pub seed: u64,
	/// Component ids in play.
	pub components: u32,
	pub shared_channels: u32,
	pub sets_per_stage: u32,
}

impl SynthConfig {
	/// pzr's schedule today: 13 stages, 25 plugins, about 500 systems.
	pub fn real(seed: u64) -> Self {
		Self {
			stages: 13,
			plugins: 25,
			systems: 500,
			seed,
			components: 40,
			shared_channels: 12,
			sets_per_stage: 6,
		}
	}

	/// The stress size: 50 stages, 100 plugins, 2,000 systems.
	pub fn stress(seed: u64) -> Self {
		Self {
			stages: 50,
			plugins: 100,
			systems: 2000,
			seed,
			components: 80,
			shared_channels: 24,
			sets_per_stage: 6,
		}
	}
}

struct Rng(u64);

impl Rng {
	fn next(&mut self) -> u64 {
		self.0 ^= self.0 >> 12;
		self.0 ^= self.0 << 25;
		self.0 ^= self.0 >> 27;
		self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
	}

	fn below(
		&mut self,
		n: u64,
	) -> u64 {
		self.next() % n.max(1)
	}

	fn chance(
		&mut self,
		percent: u64,
	) -> bool {
		self.below(100) < percent
	}
}

/// One generated system.
#[derive(Clone, Debug, Default)]
pub struct SynthSystem {
	pub id: u64,
	pub component_reads: Vec<u32>,
	pub component_writes: Vec<u32>,
	pub channel_reads: Vec<u32>,
	pub channel_writes: Vec<u32>,
	pub set: Option<u32>,
	pub before: Vec<u32>,
	pub after: Vec<u32>,
	pub consumes: Vec<u32>,
	pub produces: Vec<u32>,
}

/// The generated schedule: `[stage][plugin][system]`.
pub struct SynthSchedule {
	pub config: SynthConfig,
	pub systems: Vec<Vec<Vec<SynthSystem>>>,
	pub channels: u32,
}

/// `min` to `min + span - 1` draws below `upto`, deduplicated.
fn pick_distinct(
	rng: &mut Rng,
	min: u64,
	span: u64,
	upto: u64,
) -> Vec<u32> {
	let n = min + rng.below(span);
	let mut v: Vec<u32> = (0..n).map(|_| rng.below(upto) as u32).collect();
	v.sort_unstable();
	v.dedup();
	v
}

fn draw_component_access(
	rng: &mut Rng,
	cfg: &SynthConfig,
	s: &mut SynthSystem,
) {
	s.component_reads = pick_distinct(rng, 1, 3, u64::from(cfg.components));
	if rng.chance(40) {
		s.component_writes = pick_distinct(rng, 1, 2, u64::from(cfg.components));
		s.component_reads.retain(|c| !s.component_writes.contains(c));
	}
}

fn draw_channel_access(
	rng: &mut Rng,
	cfg: &SynthConfig,
	plugin: usize,
	s: &mut SynthSystem,
) {
	let own = cfg.shared_channels + plugin as u32;
	if rng.chance(50) {
		if rng.chance(40) {
			s.channel_writes.push(own);
		} else {
			s.channel_reads.push(own);
		}
	}
	for ch in pick_distinct(rng, 0, 3, u64::from(cfg.shared_channels)) {
		if rng.chance(30) {
			s.channel_writes.push(ch);
		} else {
			s.channel_reads.push(ch);
		}
	}
	s.channel_reads.retain(|c| !s.channel_writes.contains(c));
}

/// Ordering sets: members of set `rank`; before and after only point to other ranks in one direction.
fn draw_ordering(
	rng: &mut Rng,
	cfg: &SynthConfig,
	rank: u32,
	s: &mut SynthSystem,
) {
	if rng.chance(40) {
		s.set = Some(rank);
	}
	if rng.chance(12) && rank + 1 < cfg.sets_per_stage {
		s.before.push(rank + 1 + rng.below(u64::from(cfg.sets_per_stage - rank - 1)) as u32);
	}
	if rng.chance(12) && rank > 0 {
		s.after.push(rng.below(u64::from(rank)) as u32);
	}
	if (!s.before.is_empty() || !s.after.is_empty()) && s.set.is_none() {
		s.set = Some(rank);
	}
}

impl SynthSchedule {
	pub fn generate(cfg: SynthConfig) -> Self {
		let mut rng = Rng(cfg.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
		let mut systems: Vec<Vec<Vec<SynthSystem>>> =
			vec![vec![Vec::new(); cfg.plugins]; cfg.stages];
		let mut next_handoff = cfg.shared_channels + cfg.plugins as u32;
		// per stage: the last unclaimed handoff and the rank of its producer
		let mut last_producer: Vec<Option<(u32, u32)>> = vec![None; cfg.stages];
		for i in 0..cfg.systems {
			let stage = rng.below(cfg.stages as u64) as usize;
			let plugin = rng.below(cfg.plugins as u64) as usize;
			let rank = rng.below(u64::from(cfg.sets_per_stage)) as u32;
			let mut s = SynthSystem {
				id: i as u64 + 1,
				..Default::default()
			};
			draw_component_access(&mut rng, &cfg, &mut s);
			draw_channel_access(&mut rng, &cfg, plugin, &mut s);
			draw_ordering(&mut rng, &cfg, rank, &mut s);
			// A producer, and a later system of the same stage in a higher set takes it.
			if rng.chance(8) {
				let ch = next_handoff;
				next_handoff += 1;
				s.produces.push(ch);
				last_producer[stage] = Some((ch, s.set.unwrap_or(rank)));
			} else if let Some((ch, producer_rank)) = last_producer[stage]
				&& rng.chance(30)
				&& s.set.is_none_or(|r| r > producer_rank)
			{
				s.consumes.push(ch);
				last_producer[stage] = None;
			}
			systems[stage][plugin].push(s);
		}
		Self {
			config: cfg,
			systems,
			channels: next_handoff,
		}
	}

	/// Set ids are the ranks, offset per stage so stages do not share sets.
	fn set_id(
		&self,
		stage: usize,
		rank: u32,
	) -> u32 {
		stage as u32 * self.config.sets_per_stage + rank
	}

	fn access_of(
		&self,
		s: &SynthSystem,
	) -> Access {
		let mut a = Access::default();
		s.component_reads.iter().for_each(|&c| a.read_component(c));
		s.component_writes.iter().for_each(|&c| a.write_component(c));
		s.channel_reads.iter().chain(&s.consumes).for_each(|&c| a.read_channel(c));
		s.channel_writes.iter().chain(&s.produces).for_each(|&c| a.write_channel(c));
		a
	}

	fn desc_of(
		&self,
		stage: usize,
		s: &SynthSystem,
	) -> NodeDesc {
		NodeDesc {
			name: format!("sys{}", s.id),
			access: self.access_of(s),
			sets: s.set.map(|r| self.set_id(stage, r)).into_iter().collect(),
			before: s.before.iter().map(|&r| self.set_id(stage, r)).collect(),
			after: s.after.iter().map(|&r| self.set_id(stage, r)).collect(),
			consumes: s.consumes.clone(),
			produces: s.produces.clone(),
			is_mod: false,
			vanilla_slot: None,
		}
	}

	/// What the planners take: `[stage][plugin][system]`.
	pub fn specs(&self) -> Vec<Vec<Vec<NodeDesc>>> {
		let describe_plugin = |stage: usize, p: &Vec<SynthSystem>| {
			p.iter().map(|s| self.desc_of(stage, s)).collect::<Vec<_>>()
		};
		self.systems
			.iter()
			.enumerate()
			.map(|(stage, ps)| ps.iter().map(|p| describe_plugin(stage, p)).collect())
			.collect()
	}

	/// One cell per component and per channel, for the mixing bodies.
	pub fn cell_count(&self) -> usize {
		self.config.components as usize + self.channels as usize
	}
}

fn mix(
	h: u64,
	x: u64,
) -> u64 {
	(h ^ x).wrapping_mul(0x100_0000_01B3).rotate_left(23) ^ (h >> 7)
}

/// What a synthetic system does when it runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
	/// Nothing: prices the scheduler.
	Empty,
	/// Mixes the cells it reads into the cells it writes, so order matters.
	Mix,
	/// Busy work of this many dependent steps (see `spin`): prices the scheduler against systems that take time.
	Spin(u64),
}

/// Busy work of `iterations` dependent steps, about one nanosecond each.
pub fn spin(iterations: u64) {
	let mut x = 1u64;
	for _ in 0..iterations {
		x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
	}
	std::hint::black_box(x);
}

/// The cells the mixing bodies read and write.
pub type Cells = Arc<Vec<AtomicU64>>;

pub fn new_cells(n: usize) -> Cells {
	Arc::new((0..n).map(|i| AtomicU64::new(0x9E37_79B9_7F4A_7C15 ^ i as u64)).collect())
}

/// Order-sensitive mix of all cells.
pub fn cells_hash(cells: &Cells) -> u64 {
	cells.iter().fold(0xCBF2_9CE4_8422_2325u64, |h, c| {
		(h ^ c.load(Ordering::Relaxed)).wrapping_mul(0x100_0000_01B3)
	})
}

fn channel_cells(
	base: usize,
	ids: &[u32],
) -> impl Iterator<Item = usize> + '_ {
	ids.iter().map(move |&c| base + c as usize)
}

pub fn make_body(
	cfg: &SynthConfig,
	s: &SynthSystem,
	body: Body,
	cells: &Cells,
) -> Box<dyn FnMut(&World) + Send> {
	match body {
		Body::Empty => return Box::new(|_| {}),
		Body::Spin(iterations) => return Box::new(move |_| spin(iterations)),
		Body::Mix => {}
	}
	let channel_base = cfg.components as usize;
	let mut reads: Vec<usize> = s.component_reads.iter().map(|&c| c as usize).collect();
	reads.extend(channel_cells(channel_base, &s.channel_reads));
	reads.extend(channel_cells(channel_base, &s.consumes));
	let mut writes: Vec<usize> = s.component_writes.iter().map(|&c| c as usize).collect();
	writes.extend(channel_cells(channel_base, &s.channel_writes));
	writes.extend(channel_cells(channel_base, &s.produces));
	let (id, cells) = (s.id, cells.clone());
	let mut runs = 0u64;
	Box::new(move |_| {
		runs += 1;
		let mut h = mix(id, runs);
		for &r in &reads {
			h = mix(h, cells[r].load(Ordering::Relaxed));
		}
		for &w in &writes {
			let old = cells[w].load(Ordering::Relaxed);
			cells[w].store(mix(old, h), Ordering::Relaxed);
		}
	})
}

/// One synthetic plugin: its systems in every stage.
struct SynthPlugin {
	plugin: usize,
	schedule: Arc<SynthSchedule>,
	body: Body,
	cells: Cells,
}

impl Plugin for SynthPlugin {
	fn key(&self) -> PluginKey {
		PluginKey::numbered::<Self>(self.plugin as u32)
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for st in 0..self.schedule.config.stages {
			for s in &self.schedule.systems[st][self.plugin] {
				let d = self.schedule.desc_of(st, s);
				let system = ClosureSystem {
					name: d.name.clone(),
					access: d.access.clone(),
					io: SystemIo {
						consumes: d.consumes.clone(),
						produces: d.produces.clone(),
					},
					body: make_body(&self.schedule.config, s, self.body, &self.cells),
				};
				let mut builder = ctx.add_boxed(StageId(st), Box::new(system));
				if let Some(rank) = s.set {
					builder = order_by_rank(builder, Relation::In, rank);
				}
				for &rank in &s.before {
					builder = order_by_rank(builder, Relation::Before, rank);
				}
				for &rank in &s.after {
					builder = order_by_rank(builder, Relation::After, rank);
				}
			}
		}
	}
}

/// The ranks a generated schedule may use per stage: one marker type each.
pub const MAX_SETS_PER_STAGE: u32 = 8;

/// The set of the systems of one rank. A set only orders the systems of its own stage, so the stages share the
/// markers.
struct Rank<const N: u32>;

#[derive(Clone, Copy)]
enum Relation {
	In,
	Before,
	After,
}

macro_rules! rank_dispatch {
	($builder:expr, $method:ident, $rank:expr) => {
		match $rank {
			0 => $builder.$method::<Rank<0>>(),
			1 => $builder.$method::<Rank<1>>(),
			2 => $builder.$method::<Rank<2>>(),
			3 => $builder.$method::<Rank<3>>(),
			4 => $builder.$method::<Rank<4>>(),
			5 => $builder.$method::<Rank<5>>(),
			6 => $builder.$method::<Rank<6>>(),
			7 => $builder.$method::<Rank<7>>(),
			_ => panic!("a generated schedule has at most {MAX_SETS_PER_STAGE} sets per stage"),
		}
	};
}

fn order_by_rank(
	builder: SystemBuilder<'_>,
	relation: Relation,
	rank: u32,
) -> SystemBuilder<'_> {
	match relation {
		Relation::In => rank_dispatch!(builder, in_set, rank),
		Relation::Before => rank_dispatch!(builder, before_set, rank),
		Relation::After => rank_dispatch!(builder, after_set, rank),
	}
}

/// Builds an app from a synthetic schedule; the mixing bodies work on `cells`.
pub fn build_app(
	schedule: &Arc<SynthSchedule>,
	body: Body,
	cells: &Cells,
) -> App {
	let cfg = schedule.config;
	let stages: Vec<StageId> = (0..cfg.stages).map(StageId).collect();
	let mut app = App::new(&stages);
	for p in 0..cfg.plugins {
		app.add_plugin(SynthPlugin {
			plugin: p,
			schedule: schedule.clone(),
			body,
			cells: cells.clone(),
		});
	}
	app
}

/// Builds and finishes in one step.
pub fn build_runner(
	schedule: &Arc<SynthSchedule>,
	body: Body,
	cells: &Cells,
) -> Runner {
	build_app(schedule, body, cells).finish().expect("plan")
}
