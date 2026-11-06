//! Design B: one `Entities` store per region. A region is only ever touched by one worker at a time. Regions talk
//! through per-source, per-destination lists that are read after a barrier, always in source-region order.
//!
//! Tick, with a barrier between every numbered step:
//! 1. each region gathers its entities' positions and publishes those near its border (the halo, last tick's state);
//! 2. each region builds a grid from its own positions plus its neighbours' halos, updates its entities, and records
//!    messages for other regions and the entities that left its area;
//! 3. each region applies its incoming messages (sources in region order);
//! 4. each region copies out its leavers and despawns them;
//! 5. each region spawns its arrivals (sources in region order) and notes their new places;
//! 6. one thread writes the new places into the directory.
//!
//! The directory maps an entity's stable number to (region, id inside that region); it is the indirection that a
//! handle that survives migration goes through.

use std::time::Instant;

use pz_entities::{Entities, Entity, EntityId};
use rayon::prelude::*;

use crate::model::*;
use crate::single_world::PhaseTimes;

/// Where an entity lives now.
#[derive(Clone, Copy)]
pub struct Location {
	pub region: u32,
	pub local: EntityId,
}

struct Region {
	index: usize,
	rect_with_ring: CellRect,
	neighbours: Vec<usize>,
	entities: Entities,
	grid: CellGrid,
	own_records: Vec<Rec>,
	/// Entities that ended the tick outside this region: (local id, destination region).
	leavers: Vec<(EntityId, usize)>,
	/// Entities spawned here this tick: (stable number, local id).
	arrivals: Vec<(u32, EntityId)>,
	messages_sent: usize,
}

pub struct ShardedWorld {
	geometry: Geometry,
	seed: u64,
	tick: u64,
	regions: Vec<Region>,
	/// Per region: the records near its border at the start of the tick.
	halos: Vec<Vec<Rec>>,
	/// `mail[source][destination]`: messages sent this tick.
	mail: Vec<Vec<Vec<Message>>>,
	/// `movers[source][destination]`: entities changing region this tick.
	movers: Vec<Vec<Vec<Body>>>,
	directory: Vec<Location>,
	pub messages_last_tick: usize,
	pub migrations_last_tick: usize,
}

impl ShardedWorld {
	pub fn new(geometry: Geometry, seed: u64, entity_count: usize) -> Self {
		let region_count = geometry.region_count();
		let mut regions: Vec<Region> = (0..region_count)
			.map(|index| Region {
				index,
				rect_with_ring: geometry.region_rect_with_ring(index),
				neighbours: geometry.neighbour_regions(index),
				entities: Entities::new(),
				grid: CellGrid::default(),
				own_records: Vec::new(),
				leavers: Vec::new(),
				arrivals: Vec::new(),
				messages_sent: 0,
			})
			.collect();
		let mut directory = Vec::with_capacity(entity_count);
		for uid in 0..entity_count as u32 {
			let body = starting_body(&geometry, seed, uid);
			let region = geometry.region_of(body.pos.x, body.pos.y);
			let local = spawn_body(&mut regions[region].entities, body);
			directory.push(Location {
				region: region as u32,
				local,
			});
		}
		ShardedWorld {
			geometry,
			seed,
			tick: 0,
			regions,
			halos: vec![Vec::new(); region_count],
			mail: vec![vec![Vec::new(); region_count]; region_count],
			movers: vec![vec![Vec::new(); region_count]; region_count],
			directory,
			messages_last_tick: 0,
			migrations_last_tick: 0,
		}
	}

	pub fn tick(&mut self, phases: &mut PhaseTimes) {
		let start = Instant::now();
		self.publish_halos();
		phases.add(0, start);
		let start = Instant::now();
		self.update_regions();
		phases.add(1, start);
		let start = Instant::now();
		self.deliver_messages();
		phases.add(2, start);
		let start = Instant::now();
		self.send_leavers();
		phases.add(3, start);
		let start = Instant::now();
		self.accept_arrivals();
		phases.add(4, start);
		let start = Instant::now();
		self.update_directory();
		phases.add(5, start);
		self.tick += 1;
	}

	fn publish_halos(&mut self) {
		let geometry = self.geometry;
		self.regions
			.par_iter_mut()
			.zip(self.halos.par_iter_mut())
			.for_each(|(region, halo)| region.gather(&geometry, halo));
	}

	fn update_regions(&mut self) {
		let rule = TickRule {
			geometry: &self.geometry,
			seed: self.seed,
			tick: self.tick,
		};
		let halos = &self.halos;
		self.regions
			.par_iter_mut()
			.zip(self.mail.par_iter_mut())
			.for_each(|(region, mail)| region.update(&rule, halos, mail));
	}

	fn deliver_messages(&mut self) {
		let mail = &self.mail;
		let directory = &self.directory;
		self.regions
			.par_iter_mut()
			.for_each(|region| region.apply_messages(mail, directory));
		self.messages_last_tick = self.regions.iter().map(|region| region.messages_sent).sum();
	}

	fn send_leavers(&mut self) {
		self.regions
			.par_iter_mut()
			.zip(self.movers.par_iter_mut())
			.for_each(|(region, movers)| region.send_leavers(movers));
		self.migrations_last_tick = self.movers.iter().flatten().map(Vec::len).sum();
	}

	fn accept_arrivals(&mut self) {
		let movers = &self.movers;
		self.regions
			.par_iter_mut()
			.for_each(|region| region.accept_arrivals(movers));
	}

	fn update_directory(&mut self) {
		for region in &mut self.regions {
			for (uid, local) in region.arrivals.drain(..) {
				self.directory[uid as usize] = Location {
					region: region.index as u32,
					local,
				};
			}
		}
	}

	/// An order-independent hash of every entity.
	pub fn hash(&self) -> u64 {
		self.regions.iter().fold(0u64, |total, region| {
			region
				.entities
				.query::<(&Uid, &Pos, &Vel, &Brain)>()
				.iter()
				.fold(total, |total, (uid, pos, vel, brain)| {
					let body = Body {
						uid: *uid,
						pos: *pos,
						vel: *vel,
						brain: *brain,
					};
					total.wrapping_add(body_hash(&body))
				})
		})
	}

	pub fn entity_count(&self) -> u32 {
		self.regions
			.iter()
			.map(|region| region.entities.len())
			.sum()
	}

	/// True when every directory entry names the entity with that number, in the region the entity is in.
	pub fn directory_is_consistent(&self) -> bool {
		self.directory.iter().enumerate().all(|(uid, location)| {
			let region = &self.regions[location.region as usize];
			let found = region
				.entities
				.get::<Uid>(location.local)
				.map(|found| found.0 as usize == uid)
				.unwrap_or(false);
			let position_inside = region
				.entities
				.get::<Pos>(location.local)
				.map(|pos| self.geometry.region_of(pos.x, pos.y) == region.index)
				.unwrap_or(false);
			found && position_inside
		})
	}

	pub fn bodies(&self) -> Vec<Body> {
		let mut bodies = Vec::new();
		for region in &self.regions {
			for (_, uid, pos, vel, brain) in region
				.entities
				.query::<(Entity, &Uid, &Pos, &Vel, &Brain)>()
				.iter()
			{
				bodies.push(Body {
					uid: *uid,
					pos: *pos,
					vel: *vel,
					brain: *brain,
				});
			}
		}
		bodies
	}
}

impl Region {
	fn gather(&mut self, geometry: &Geometry, halo: &mut Vec<Rec>) {
		let rect = geometry.region_rect(self.index);
		self.own_records.clear();
		halo.clear();
		for (uid, pos) in self.entities.query::<(&Uid, &Pos)>().iter() {
			let rec = Rec {
				uid: uid.0,
				x: pos.x,
				y: pos.y,
			};
			self.own_records.push(rec);
			let (cx, cy) = geometry.cell_of(pos.x, pos.y);
			if rect.is_on_border(cx, cy) {
				halo.push(rec);
			}
		}
	}

	fn update(&mut self, rule: &TickRule<'_>, halos: &[Vec<Rec>], mail: &mut [Vec<Message>]) {
		let mut parts: Vec<&[Rec]> = vec![&self.own_records];
		parts.extend(self.neighbours.iter().map(|&n| &halos[n][..]));
		self.grid
			.rebuild(rule.geometry, self.rect_with_ring, &parts);
		mail.iter_mut().for_each(Vec::clear);
		self.leavers.clear();
		let own_index = self.index;
		let grid = &self.grid;
		let leavers = &mut self.leavers;
		for (id, uid, pos, vel, brain) in
			self.entities
				.query_mut::<(Entity, &Uid, &mut Pos, &mut Vel, &mut Brain)>()
		{
			let seen = perceive(grid, rule.geometry, uid.0, *pos);
			let mut body = Body {
				uid: *uid,
				pos: *pos,
				vel: *vel,
				brain: *brain,
			};
			if let Some(message) = rule.update(&mut body, seen) {
				mail[message.region as usize].push(message);
			}
			(*pos, *vel, *brain) = (body.pos, body.vel, body.brain);
			let region_now = rule.geometry.region_of(pos.x, pos.y);
			if region_now != own_index {
				leavers.push((id, region_now));
			}
		}
		self.messages_sent = mail.iter().map(Vec::len).sum();
	}

	fn apply_messages(&mut self, mail: &[Vec<Vec<Message>>], directory: &[Location]) {
		for source in mail {
			for message in &source[self.index] {
				let location = directory[message.target as usize];
				if let Ok(brain) = self.entities.get_mut::<Brain>(location.local) {
					brain.alarm = brain.alarm.max(ALARM_TICKS);
				}
			}
		}
	}

	fn send_leavers(&mut self, movers: &mut [Vec<Body>]) {
		movers.iter_mut().for_each(Vec::clear);
		for &(id, destination) in &self.leavers {
			let body = self.copy_out(id);
			movers[destination].push(body);
			let _ = self.entities.despawn(id);
		}
	}

	fn copy_out(&self, id: EntityId) -> Body {
		Body {
			uid: *self.entities.get::<Uid>(id).expect("leaver is alive"),
			pos: *self.entities.get::<Pos>(id).expect("leaver is alive"),
			vel: *self.entities.get::<Vel>(id).expect("leaver is alive"),
			brain: *self.entities.get::<Brain>(id).expect("leaver is alive"),
		}
	}

	fn accept_arrivals(&mut self, movers: &[Vec<Vec<Body>>]) {
		self.arrivals.clear();
		for source in movers {
			for body in &source[self.index] {
				let local = spawn_body(&mut self.entities, *body);
				self.arrivals.push((body.uid.0, local));
			}
		}
	}
}
