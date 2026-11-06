//! Design A: one `Entities` store for the whole world; every phase fans out over query batches of that one store.
//!
//! Tick: (1) gather every entity's position into per-batch, per-band lists (parallel over batches), (2) build each
//! band of the grid from those lists (parallel over bands), (3) update every entity against the grid and record
//! messages (parallel over batches), (4) apply the messages one by one on the calling thread.

use std::time::Instant;

use pz_entities::{Entities, Entity, EntityId};
use rayon::prelude::*;

use crate::model::*;

pub struct SingleWorld {
	geometry: Geometry,
	seed: u64,
	tick: u64,
	entities: Entities,
	/// The entity of each number; entities never move in this design.
	entity_of: Vec<EntityId>,
	grid: BandedGrid,
	/// Per batch, per band: the records gathered in phase 1.
	gathered: Vec<Vec<Vec<Rec>>>,
	/// Per batch: the messages that batch's entities sent in phase 3.
	outboxes: Vec<Vec<Message>>,
	batch_size: u32,
	pub messages_last_tick: usize,
}

impl SingleWorld {
	/// With `spatial_order` the entities are spawned in grid-cell order, so that storage order follows where they
	/// stand and the update pass reads the grid in a cache-friendly pattern; without it they are in number order,
	/// which is random in space.
	pub fn new(
		geometry: Geometry,
		seed: u64,
		entity_count: usize,
		batch_size: u32,
		spatial_order: bool,
	) -> Self {
		let mut entities = Entities::new();
		let mut order: Vec<u32> = (0..entity_count as u32).collect();
		if spatial_order {
			order.sort_by_key(|&uid| {
				let body = starting_body(&geometry, seed, uid);
				let (cx, cy) = geometry.cell_of(body.pos.x, body.pos.y);
				cy * geometry.cells + cx
			});
		}
		let mut entity_of = vec![EntityId::DANGLING; entity_count];
		for uid in order {
			entity_of[uid as usize] =
				spawn_body(&mut entities, starting_body(&geometry, seed, uid));
		}
		let band_count = geometry.cells / BAND_ROWS;
		SingleWorld {
			geometry,
			seed,
			tick: 0,
			entities,
			entity_of,
			grid: BandedGrid {
				bands: (0..band_count).map(|_| CellGrid::default()).collect(),
			},
			gathered: Vec::new(),
			outboxes: Vec::new(),
			batch_size,
			messages_last_tick: 0,
		}
	}

	pub fn tick(&mut self, phases: &mut PhaseTimes) {
		let start = Instant::now();
		self.gather_positions();
		phases.add(0, start);
		let start = Instant::now();
		self.build_grid();
		phases.add(1, start);
		let start = Instant::now();
		self.update_entities();
		phases.add(2, start);
		let start = Instant::now();
		self.apply_messages();
		phases.add(3, start);
		self.tick += 1;
	}

	fn gather_positions(&mut self) {
		let band_count = self.grid.bands.len();
		let geometry = self.geometry;
		let mut query = self.entities.query::<(&Uid, &Pos)>();
		let batches: Vec<_> = query.iter_batched(self.batch_size).collect();
		self.gathered
			.resize_with(batches.len(), || vec![Vec::new(); band_count]);
		batches
			.into_par_iter()
			.zip(self.gathered.par_iter_mut())
			.for_each(|(batch, bands)| {
				bands.iter_mut().for_each(Vec::clear);
				for (uid, pos) in batch {
					let (_, cy) = geometry.cell_of(pos.x, pos.y);
					bands[cy / BAND_ROWS].push(Rec {
						uid: uid.0,
						x: pos.x,
						y: pos.y,
					});
				}
			});
	}

	fn build_grid(&mut self) {
		let geometry = self.geometry;
		let gathered = &self.gathered;
		self.grid
			.bands
			.par_iter_mut()
			.enumerate()
			.for_each(|(band, grid)| {
				let rect = CellRect {
					x0: 0,
					y0: band * BAND_ROWS,
					w: geometry.cells,
					h: BAND_ROWS,
				};
				let parts: Vec<&[Rec]> = gathered.iter().map(|bands| &bands[band][..]).collect();
				grid.rebuild(&geometry, rect, &parts);
			});
	}

	fn update_entities(&mut self) {
		let rule = TickRule {
			geometry: &self.geometry,
			seed: self.seed,
			tick: self.tick,
		};
		let grid = &self.grid;
		let mut query = self
			.entities
			.query::<(&Uid, &mut Pos, &mut Vel, &mut Brain)>();
		let batches: Vec<_> = query.iter_batched(self.batch_size).collect();
		self.outboxes.resize_with(batches.len(), Vec::new);
		batches
			.into_par_iter()
			.zip(self.outboxes.par_iter_mut())
			.for_each(|(batch, outbox)| {
				outbox.clear();
				for (uid, pos, vel, brain) in batch {
					let seen = perceive(grid, rule.geometry, uid.0, *pos);
					let mut body = Body {
						uid: *uid,
						pos: *pos,
						vel: *vel,
						brain: *brain,
					};
					outbox.extend(rule.update(&mut body, seen));
					(*pos, *vel, *brain) = (body.pos, body.vel, body.brain);
				}
			});
	}

	fn apply_messages(&mut self) {
		self.messages_last_tick = 0;
		for message in self.outboxes.iter().flatten() {
			let target = self.entity_of[message.target as usize];
			if let Ok(brain) = self.entities.get_mut::<Brain>(target) {
				brain.alarm = brain.alarm.max(ALARM_TICKS);
			}
			self.messages_last_tick += 1;
		}
	}

	/// An order-independent hash of every entity.
	pub fn hash(&self) -> u64 {
		self.entities
			.query::<(&Uid, &Pos, &Vel, &Brain)>()
			.iter()
			.fold(0u64, |total, (uid, pos, vel, brain)| {
				let body = Body {
					uid: *uid,
					pos: *pos,
					vel: *vel,
					brain: *brain,
				};
				total.wrapping_add(body_hash(&body))
			})
	}

	pub fn entity_count(&self) -> u32 {
		self.entities.len()
	}

	/// All bodies, for tests that compare worlds.
	pub fn bodies(&self) -> Vec<Body> {
		self.entities
			.query::<(Entity, &Uid, &Pos, &Vel, &Brain)>()
			.iter()
			.map(|(_, uid, pos, vel, brain)| Body {
				uid: *uid,
				pos: *pos,
				vel: *vel,
				brain: *brain,
			})
			.collect()
	}
}

/// Wall-clock time spent in each phase of a tick, in seconds, summed over ticks.
#[derive(Clone, Default)]
pub struct PhaseTimes {
	pub seconds: [f64; 6],
}

impl PhaseTimes {
	pub fn add(&mut self, phase: usize, start: Instant) {
		self.seconds[phase] += start.elapsed().as_secs_f64();
	}
}
