//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Synthetic schedules for the planner tests and benchmarks: many plugins and systems with random
//! declared access, ordering sets and handoffs (no cycles by construction), and bodies that are either
//! empty (to price the scheduler) or mix their reads into their writes (so a wrong order changes the state).

use std::sync::atomic::Ordering;

use super::access::{Access, QueryAcc};
use super::app::{App, PlanMode, Plugin, PluginCtx, Runner};
use super::bitset::BitSet;
use super::exec::Executor;
use super::graph::NodeDesc;
use super::param::SystemIo;
use super::system::ClosureSystem;
use super::world::World;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct SynthConfig {
	pub stages: usize,
	pub plugins: usize,
	pub systems: usize,
	pub seed: u64,
	/// Component ids in play (the first `KINDS` are exclusive kind components).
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

pub const KINDS: u32 = 5;

struct Rng(u64);
impl Rng {
	fn next(&mut self) -> u64 {
		self.0 ^= self.0 >> 12;
		self.0 ^= self.0 << 25;
		self.0 ^= self.0 >> 27;
		self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
	}
	fn below(&mut self, n: u64) -> u64 {
		self.next() % n.max(1)
	}
	fn chance(&mut self, percent: u64) -> bool {
		self.below(100) < percent
	}
}

/// One generated system.
#[derive(Clone, Debug, Default)]
pub struct SynthSystem {
	pub id: u64,
	pub comp_reads: Vec<u32>,
	pub comp_writes: Vec<u32>,
	pub channel_reads: Vec<u32>,
	pub channel_writes: Vec<u32>,
	pub kind: Option<u32>,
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
fn pick_distinct(rng: &mut Rng, min: u64, span: u64, upto: u64) -> Vec<u32> {
	let n = min + rng.below(span);
	let mut v: Vec<u32> = (0..n).map(|_| rng.below(upto) as u32).collect();
	v.sort_unstable();
	v.dedup();
	v
}

impl SynthSchedule {
	pub fn generate(cfg: SynthConfig) -> Self {
		let mut rng = Rng(cfg.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
		let mut systems: Vec<Vec<Vec<SynthSystem>>> =
			vec![vec![Vec::new(); cfg.plugins]; cfg.stages];
		let plugin_channel_base = cfg.shared_channels;
		let mut next_handoff = plugin_channel_base + cfg.plugins as u32;
		let mut last_producer: Vec<Option<(u32, u32)>> = vec![None; cfg.stages]; // (channel, set rank)
		for i in 0..cfg.systems {
			let stage = rng.below(cfg.stages as u64) as usize;
			let plugin = rng.below(cfg.plugins as u64) as usize;
			let rank = rng.below(u64::from(cfg.sets_per_stage)) as u32;
			let mut s = SynthSystem {
				id: i as u64 + 1,
				..Default::default()
			};
			s.comp_reads = pick_distinct(&mut rng, 1, 3, u64::from(cfg.components));
			if rng.chance(40) {
				s.comp_writes = pick_distinct(&mut rng, 1, 2, u64::from(cfg.components));
				s.comp_reads.retain(|c| !s.comp_writes.contains(c));
			}
			if rng.chance(50) {
				s.kind = Some(rng.below(u64::from(KINDS)) as u32);
			}
			// Own plugin channel, shared channels.
			let own = plugin_channel_base + plugin as u32;
			if rng.chance(50) {
				if rng.chance(40) {
					s.channel_writes.push(own);
				} else {
					s.channel_reads.push(own);
				}
			}
			for ch in pick_distinct(&mut rng, 0, 3, u64::from(cfg.shared_channels)) {
				if rng.chance(30) {
					s.channel_writes.push(ch);
				} else {
					s.channel_reads.push(ch);
				}
			}
			s.channel_reads.retain(|c| !s.channel_writes.contains(c));
			// Ordering sets: members of set `rank`; before/after only point to other ranks in one direction.
			if rng.chance(40) {
				s.set = Some(rank);
			}
			if rng.chance(12) && rank + 1 < cfg.sets_per_stage {
				s.before
					.push(rank + 1 + rng.below(u64::from(cfg.sets_per_stage - rank - 1)) as u32);
			}
			if rng.chance(12) && rank > 0 {
				s.after.push(rng.below(u64::from(rank)) as u32);
			}
			// Sets of a system without a set rank: it must still respect the rank direction, so give it the set.
			if (!s.before.is_empty() || !s.after.is_empty()) && s.set.is_none() {
				s.set = Some(rank);
			}
			// Handoffs: a producer, and a later system of the same stage with a higher rank takes it.
			if rng.chance(8) {
				let ch = next_handoff;
				next_handoff += 1;
				s.produces.push(ch);
				last_producer[stage] = Some((ch, s.set.unwrap_or(rank)));
			} else if let Some((ch, prank)) = last_producer[stage] {
				// A consumer in a higher set (or in none) can never close a cycle with the set edges.
				if rng.chance(30) && s.set.is_none_or(|r| r > prank) {
					s.consumes.push(ch);
					last_producer[stage] = None;
				}
			}
			systems[stage][plugin].push(s);
		}
		Self {
			config: cfg,
			systems,
			channels: next_handoff,
		}
	}

	/// Interned set ids are the ranks themselves, offset per stage so stages do not share sets.
	pub fn set_id(&self, stage: usize, rank: u32) -> u32 {
		stage as u32 * self.config.sets_per_stage + rank
	}

	fn access_of(&self, s: &SynthSystem) -> Access {
		let mut a = Access::default();
		let mut q = QueryAcc::default();
		for &c in &s.comp_reads {
			q.reads.insert(c);
		}
		for &c in &s.comp_writes {
			q.writes.insert(c);
		}
		if let Some(k) = s.kind {
			q.with.insert(k);
		}
		a.add_query(q);
		for &c in &s.channel_reads {
			a.read_channel(c);
		}
		for &c in &s.channel_writes {
			a.write_channel(c);
		}
		for &c in &s.consumes {
			a.read_channel(c);
		}
		for &c in &s.produces {
			a.write_channel(c);
		}
		a
	}

	fn desc_of(&self, stage: usize, s: &SynthSystem) -> NodeDesc {
		NodeDesc {
			name: format!("sys{}", s.id),
			access: self.access_of(s),
			sets: s.set.map(|r| self.set_id(stage, r)).into_iter().collect(),
			before: s.before.iter().map(|&r| self.set_id(stage, r)).collect(),
			after: s.after.iter().map(|&r| self.set_id(stage, r)).collect(),
			consumes: s.consumes.clone(),
			produces: s.produces.clone(),
		}
	}

	/// What the planners take: `[stage][plugin][system]`.
	pub fn specs(&self) -> Vec<Vec<Vec<NodeDesc>>> {
		self.systems
			.iter()
			.enumerate()
			.map(|(st, ps)| {
				ps.iter()
					.map(|p| p.iter().map(|s| self.desc_of(st, s)).collect())
					.collect()
			})
			.collect()
	}

	/// The exclusive kind components.
	pub fn kinds(&self) -> BitSet {
		(0..KINDS).collect()
	}

	pub fn cell_count(&self) -> usize {
		self.config.components as usize * KIND_SLOTS + self.channels as usize
	}
}

fn mix(h: u64, x: u64) -> u64 {
	(h ^ x).wrapping_mul(0x100_0000_01B3).rotate_left(23) ^ (h >> 7)
}

/// What a synthetic system does when it runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
	/// Nothing: prices the scheduler.
	Empty,
	/// Mixes the cells it reads into the cells it writes, so order matters.
	Mix,
}

/// Cells of one component: one per kind, plus the cell of entities of no kind in play.
const KIND_SLOTS: usize = KINDS as usize + 1;

fn component_cells(c: u32, kind: Option<u32>) -> Vec<usize> {
	match kind {
		Some(k) => vec![c as usize * KIND_SLOTS + k as usize],
		None => (0..KIND_SLOTS)
			.map(|k| c as usize * KIND_SLOTS + k)
			.collect(),
	}
}

fn make_body(
	sched_cfg: &SynthConfig,
	s: &SynthSystem,
	body: Body,
) -> Box<dyn FnMut(&World) + Send> {
	if body == Body::Empty {
		return Box::new(|_| {});
	}
	let base = sched_cfg.components as usize * KIND_SLOTS;
	let channel_cells =
		|v: &[&u32]| -> Vec<usize> { v.iter().map(|&&c| base + c as usize).collect() };
	let comp_cells =
		|v: &[u32]| -> Vec<usize> { v.iter().flat_map(|&c| component_cells(c, s.kind)).collect() };
	let mut reads = comp_cells(&s.comp_reads);
	reads.extend(channel_cells(
		&s.channel_reads
			.iter()
			.chain(&s.consumes)
			.collect::<Vec<_>>(),
	));
	let mut writes = comp_cells(&s.comp_writes);
	writes.extend(channel_cells(
		&s.channel_writes
			.iter()
			.chain(&s.produces)
			.collect::<Vec<_>>(),
	));
	let id = s.id;
	Box::new(move |w: &World| {
		let mut h = mix(id, w.tick);
		for &r in &reads {
			h = mix(h, w.cells[r].load(Ordering::Relaxed));
		}
		for &x in &writes {
			let old = w.cells[x].load(Ordering::Relaxed);
			w.cells[x].store(mix(old, h), Ordering::Relaxed);
		}
	})
}

/// One synthetic plugin: its systems in every stage.
pub struct SynthPlugin {
	pub name: &'static str,
	pub plugin: usize,
	pub stage_names: Vec<&'static str>,
	pub schedule: Arc<SynthSchedule>,
	pub body: Body,
	/// Plugins whose stage conditions are false.
	pub inactive: bool,
}

impl Plugin for SynthPlugin {
	fn name(&self) -> &'static str {
		self.name
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		for (st, stage) in self.stage_names.iter().enumerate() {
			for s in &self.schedule.systems[st][self.plugin] {
				let d = self.schedule.desc_of(st, s);
				let sys = ClosureSystem {
					name: d.name.clone(),
					access: d.access.clone(),
					io: SystemIo {
						consumes: d.consumes.clone(),
						produces: d.produces.clone(),
					},
					body: make_body(&self.schedule.config, s, self.body),
				};
				let mut b = ctx.add_boxed(stage, Box::new(sys));
				for &x in &d.sets {
					b = b.in_set(set_name(x));
				}
				for &x in &d.before {
					b = b.before_set(set_name(x));
				}
				for &x in &d.after {
					b = b.after_set(set_name(x));
				}
				let _ = b;
			}
			if self.inactive {
				ctx.run_stage_if(stage, |_| false);
			}
		}
	}
}

fn set_name(id: u32) -> &'static str {
	use std::sync::Mutex;
	static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
	let mut names = NAMES.lock().expect("names");
	while names.len() <= id as usize {
		let n = names.len();
		names.push(Box::leak(format!("set{n}").into_boxed_str()));
	}
	names[id as usize]
}

/// Builds an app from a synthetic schedule. `inactive` plugins have their stage conditions false.
pub fn build_app(schedule: &Arc<SynthSchedule>, body: Body, inactive: &[usize]) -> App {
	let cfg = schedule.config;
	let stage_names: Vec<&'static str> = (0..cfg.stages)
		.map(|i| &*Box::leak(format!("S{i}").into_boxed_str()))
		.collect();
	let mut app = App::new(&stage_names);
	app.world.init_cells(schedule.cell_count());
	app.world.reserve_channels(schedule.channels);
	for p in 0..cfg.plugins {
		let name: &'static str = Box::leak(format!("plugin{p}").into_boxed_str());
		let plugin = SynthPlugin {
			name,
			plugin: p,
			stage_names: stage_names.clone(),
			schedule: schedule.clone(),
			body,
			inactive: inactive.contains(&p),
		};
		app.add_plugin(&plugin).expect("plugin");
	}
	app.world.kinds = schedule.kinds();
	app
}

/// Builds and finishes in one step.
pub fn build_runner(
	schedule: &Arc<SynthSchedule>,
	body: Body,
	mode: PlanMode,
	exec: Arc<dyn Executor>,
	inactive: &[usize],
) -> Runner {
	build_app(schedule, body, inactive)
		.finish(mode, exec)
		.expect("plan")
}
