//! The invented zombie-like workload both designs run: components, geometry, the neighbour grid and the per-entity
//! rule. Both designs call the same functions, so their arithmetic is identical and their worlds can be compared
//! bit for bit.
//!
//! Each tick an entity looks at the others within one cell's distance (read from a snapshot of the previous tick's
//! positions), chases the nearest one or wanders, and moves. Now and then a chaser whose target stands in another
//! region sends it an alarm message. Randomness is a hash of (seed, tick, entity number), never of the thread or
//! the region, so the outcome does not depend on how the work is split.

use pz_entities::{Entities, EntityId, ZombieKind};

/// Side of one grid cell, and the distance within which an entity notices another.
pub const CELL: f32 = 10.0;
const NOTICE_DISTANCE_SQUARED: f32 = CELL * CELL;
const WANDER_SPEED: f32 = 0.3;
const CHASE_SPEED: f32 = 0.6;
/// Ticks an alarmed entity moves at double speed.
pub const ALARM_TICKS: u8 = 3;
const ALARM_SPEED_FACTOR: f32 = 2.0;
/// A wander heading lasts up to this many ticks.
const WANDER_TICKS: u64 = 24;
/// One chaser in this many, whose target is in another region, sends an alarm in a tick.
const MESSAGE_ONE_IN: u64 = 16;
/// Rows of cells in one band of the single-world grid (design A builds the grid band by band in parallel).
pub const BAND_ROWS: usize = 4;

pub const STATE_WANDER: u8 = 0;
pub const STATE_CHASE: u8 = 1;

/// The entity's number in the benchmark's own bookkeeping; never changes, wherever the entity lives.
#[derive(Clone, Copy)]
pub struct Uid(pub u32);

#[derive(Clone, Copy)]
pub struct Pos {
	pub x: f32,
	pub y: f32,
}

#[derive(Clone, Copy)]
pub struct Vel {
	pub dx: f32,
	pub dy: f32,
}

#[derive(Clone, Copy)]
pub struct Brain {
	pub state: u8,
	pub timer: u8,
	pub alarm: u8,
	pub near: u8,
}

/// Everything an entity carries, copied out when it changes region.
#[derive(Clone, Copy)]
pub struct Body {
	pub uid: Uid,
	pub pos: Pos,
	pub vel: Vel,
	pub brain: Brain,
}

pub fn spawn_body(entities: &mut Entities, body: Body) -> EntityId {
	let handle = entities.spawn::<ZombieKind, _>((body.uid, body.pos, body.vel, body.brain));
	entities.resolve(handle).expect("just spawned")
}

/// What the neighbour grid remembers of an entity: where it was at the start of the tick.
#[derive(Clone, Copy, Default)]
pub struct Rec {
	pub uid: u32,
	pub x: f32,
	pub y: f32,
}

/// An alarm for the entity numbered `target`, which stands in region `region`.
#[derive(Clone, Copy)]
pub struct Message {
	pub target: u32,
	pub region: u32,
}

/// The rectangle of cells a grid covers.
#[derive(Clone, Copy, Default)]
pub struct CellRect {
	pub x0: usize,
	pub y0: usize,
	pub w: usize,
	pub h: usize,
}

impl CellRect {
	fn local_index(&self, cx: usize, cy: usize) -> Option<usize> {
		let inside =
			cx >= self.x0 && cy >= self.y0 && cx < self.x0 + self.w && cy < self.y0 + self.h;
		inside.then(|| (cy - self.y0) * self.w + (cx - self.x0))
	}

	pub fn is_on_border(&self, cx: usize, cy: usize) -> bool {
		cx == self.x0 || cy == self.y0 || cx + 1 == self.x0 + self.w || cy + 1 == self.y0 + self.h
	}
}

/// The shape of the world: a square of cells cut into a grid of regions.
#[derive(Clone, Copy)]
pub struct Geometry {
	pub cells: usize,
	pub regions_x: usize,
	pub regions_y: usize,
}

impl Geometry {
	pub fn new(cells: usize, regions: usize) -> Geometry {
		let (regions_x, regions_y) = match regions {
			8 => (4, 2),
			16 => (4, 4),
			32 => (8, 4),
			64 => (8, 8),
			other => panic!("unsupported region count {other}"),
		};
		assert!(cells.is_multiple_of(regions_x) && cells.is_multiple_of(regions_y));
		assert!(cells.is_multiple_of(BAND_ROWS));
		Geometry {
			cells,
			regions_x,
			regions_y,
		}
	}

	pub fn region_count(&self) -> usize {
		self.regions_x * self.regions_y
	}

	pub fn world_size(&self) -> f32 {
		self.cells as f32 * CELL
	}

	pub fn cell_of(&self, x: f32, y: f32) -> (usize, usize) {
		let last = self.cells - 1;
		(
			((x / CELL) as usize).min(last),
			((y / CELL) as usize).min(last),
		)
	}

	pub fn region_of(&self, x: f32, y: f32) -> usize {
		let (cx, cy) = self.cell_of(x, y);
		let region_w = self.cells / self.regions_x;
		let region_h = self.cells / self.regions_y;
		(cy / region_h) * self.regions_x + cx / region_w
	}

	pub fn region_rect(&self, region: usize) -> CellRect {
		let region_w = self.cells / self.regions_x;
		let region_h = self.cells / self.regions_y;
		CellRect {
			x0: (region % self.regions_x) * region_w,
			y0: (region / self.regions_x) * region_h,
			w: region_w,
			h: region_h,
		}
	}

	/// The region's cells plus a one-cell ring around them (cut at the world's edge).
	pub fn region_rect_with_ring(&self, region: usize) -> CellRect {
		let rect = self.region_rect(region);
		let x0 = rect.x0.saturating_sub(1);
		let y0 = rect.y0.saturating_sub(1);
		let x1 = (rect.x0 + rect.w + 1).min(self.cells);
		let y1 = (rect.y0 + rect.h + 1).min(self.cells);
		CellRect {
			x0,
			y0,
			w: x1 - x0,
			h: y1 - y0,
		}
	}

	/// The regions that touch this one, edges and corners.
	pub fn neighbour_regions(&self, region: usize) -> Vec<usize> {
		let (rx, ry) = (
			(region % self.regions_x) as i64,
			(region / self.regions_x) as i64,
		);
		let mut neighbours = Vec::new();
		for dy in -1..=1i64 {
			for dx in -1..=1i64 {
				let (nx, ny) = (rx + dx, ry + dy);
				let inside =
					nx >= 0 && ny >= 0 && nx < self.regions_x as i64 && ny < self.regions_y as i64;
				if inside && (dx != 0 || dy != 0) {
					neighbours.push(ny as usize * self.regions_x + nx as usize);
				}
			}
		}
		neighbours
	}
}

// ---------------------------------------------------------------------------------------------------------------
// The neighbour grid

/// Anything that can list the records in one cell.
pub trait CellSource {
	fn cell(&self, cx: usize, cy: usize) -> &[Rec];
}

/// A counting-sorted list of records for a rectangle of cells.
#[derive(Default)]
pub struct CellGrid {
	rect: CellRect,
	starts: Vec<u32>,
	cursors: Vec<u32>,
	recs: Vec<Rec>,
}

impl CellGrid {
	/// Rebuilds the grid from several lists of records; records outside `rect` are skipped.
	pub fn rebuild(&mut self, geometry: &Geometry, rect: CellRect, parts: &[&[Rec]]) {
		self.rect = rect;
		self.starts.clear();
		self.starts.resize(rect.w * rect.h + 1, 0);
		for part in parts {
			for rec in *part {
				if let Some(index) = self.index_of(geometry, rec) {
					self.starts[index + 1] += 1;
				}
			}
		}
		for index in 0..rect.w * rect.h {
			self.starts[index + 1] += self.starts[index];
		}
		self.cursors.clear();
		self.cursors
			.extend_from_slice(&self.starts[..rect.w * rect.h]);
		self.recs.clear();
		self.recs
			.resize(self.starts[rect.w * rect.h] as usize, Rec::default());
		for part in parts {
			for rec in *part {
				if let Some(index) = self.index_of(geometry, rec) {
					self.recs[self.cursors[index] as usize] = *rec;
					self.cursors[index] += 1;
				}
			}
		}
	}

	fn index_of(&self, geometry: &Geometry, rec: &Rec) -> Option<usize> {
		let (cx, cy) = geometry.cell_of(rec.x, rec.y);
		self.rect.local_index(cx, cy)
	}
}

impl CellSource for CellGrid {
	fn cell(&self, cx: usize, cy: usize) -> &[Rec] {
		match self.rect.local_index(cx, cy) {
			Some(index) => &self.recs[self.starts[index] as usize..self.starts[index + 1] as usize],
			None => &[],
		}
	}
}

/// The whole world's grid, in horizontal bands that are built in parallel.
pub struct BandedGrid {
	pub bands: Vec<CellGrid>,
}

impl CellSource for BandedGrid {
	fn cell(&self, cx: usize, cy: usize) -> &[Rec] {
		self.bands[cy / BAND_ROWS].cell(cx, cy)
	}
}

// ---------------------------------------------------------------------------------------------------------------
// The rule

/// What an entity noticed: how many others are within reach, and the nearest of them.
pub struct Perception {
	pub near: u8,
	pub nearest: Option<Rec>,
}

pub fn perceive<G: CellSource>(grid: &G, geometry: &Geometry, uid: u32, pos: Pos) -> Perception {
	let (cx, cy) = geometry.cell_of(pos.x, pos.y);
	let mut near = 0u8;
	let mut nearest: Option<(f32, Rec)> = None;
	for ny in cy.saturating_sub(1)..=(cy + 1).min(geometry.cells - 1) {
		for nx in cx.saturating_sub(1)..=(cx + 1).min(geometry.cells - 1) {
			for rec in grid.cell(nx, ny) {
				let (dx, dy) = (rec.x - pos.x, rec.y - pos.y);
				let distance_squared = dx * dx + dy * dy;
				if rec.uid == uid || distance_squared > NOTICE_DISTANCE_SQUARED {
					continue;
				}
				near = near.saturating_add(1);
				let closer = match nearest {
					None => true,
					Some((best, other)) => (distance_squared, rec.uid) < (best, other.uid),
				};
				if closer {
					nearest = Some((distance_squared, *rec));
				}
			}
		}
	}
	Perception {
		near,
		nearest: nearest.map(|(_, rec)| rec),
	}
}

/// What one tick does to one entity: changes its velocity, state and position, and may produce a message.
pub struct TickRule<'a> {
	pub geometry: &'a Geometry,
	pub seed: u64,
	pub tick: u64,
}

impl TickRule<'_> {
	pub fn update(&self, body: &mut Body, seen: Perception) -> Option<Message> {
		let roll = mix(self.seed, self.tick, u64::from(body.uid.0));
		body.brain.near = seen.near;
		let message = match seen.nearest {
			Some(target) => self.chase(body, target, roll),
			None => {
				self.wander(body, roll);
				None
			}
		};
		self.advance(body);
		message
	}

	fn chase(&self, body: &mut Body, target: Rec, roll: u64) -> Option<Message> {
		body.brain.state = STATE_CHASE;
		body.brain.timer = 0;
		let (dx, dy) = (target.x - body.pos.x, target.y - body.pos.y);
		let length = (dx * dx + dy * dy).sqrt().max(1e-3);
		body.vel = Vel {
			dx: dx / length * CHASE_SPEED,
			dy: dy / length * CHASE_SPEED,
		};
		let own_region = self.geometry.region_of(body.pos.x, body.pos.y);
		let target_region = self.geometry.region_of(target.x, target.y);
		let crosses_border = own_region != target_region;
		(crosses_border && roll.is_multiple_of(MESSAGE_ONE_IN)).then_some(Message {
			target: target.uid,
			region: target_region as u32,
		})
	}

	fn wander(&self, body: &mut Body, roll: u64) {
		body.brain.state = STATE_WANDER;
		if body.brain.timer > 0 {
			body.brain.timer -= 1;
			return;
		}
		let turns = (roll >> 20) as u32 as f32 / u32::MAX as f32;
		let heading = turns * std::f32::consts::TAU;
		body.vel = Vel {
			dx: heading.cos() * WANDER_SPEED,
			dy: heading.sin() * WANDER_SPEED,
		};
		body.brain.timer = (roll % WANDER_TICKS) as u8;
	}

	fn advance(&self, body: &mut Body) {
		let boost = if body.brain.alarm > 0 {
			body.brain.alarm -= 1;
			ALARM_SPEED_FACTOR
		} else {
			1.0
		};
		let size = self.geometry.world_size();
		bounce(&mut body.pos.x, &mut body.vel.dx, boost, size);
		bounce(&mut body.pos.y, &mut body.vel.dy, boost, size);
	}
}

/// Moves one coordinate and turns it back at the world's edge, keeping it inside `[0, size)`.
fn bounce(coordinate: &mut f32, velocity: &mut f32, boost: f32, size: f32) {
	let largest_inside = size.next_down();
	let moved = *coordinate + *velocity * boost;
	if moved < 0.0 {
		*coordinate = (-moved).min(largest_inside);
		*velocity = -*velocity;
	} else if moved >= size {
		*coordinate = (2.0 * size - moved).clamp(0.0, largest_inside);
		*velocity = -*velocity;
	} else {
		*coordinate = moved;
	}
}

// ---------------------------------------------------------------------------------------------------------------
// Hashing and the starting population

pub fn mix(a: u64, b: u64, c: u64) -> u64 {
	let mut z = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ c.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
	z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
	z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
	z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
	z ^ (z >> 31)
}

/// A number in `[0, 1)` from a hash.
fn unit(hash: u64) -> f32 {
	(hash >> 40) as f32 / (1u64 << 24) as f32
}

const START_TAG: u64 = 0x5EED;

/// Entity number `uid` as it stands at tick 0.
pub fn starting_body(geometry: &Geometry, seed: u64, uid: u32) -> Body {
	let size = geometry.world_size();
	let roll = mix(seed, START_TAG, u64::from(uid));
	let other = mix(roll, START_TAG, 1);
	Body {
		uid: Uid(uid),
		pos: Pos {
			x: unit(roll) * size,
			y: unit(other) * size,
		},
		vel: Vel { dx: 0.0, dy: 0.0 },
		brain: Brain {
			state: STATE_WANDER,
			timer: (roll % WANDER_TICKS) as u8,
			alarm: 0,
			near: 0,
		},
	}
}

/// A hash of one entity that does not depend on where it is stored.
pub fn body_hash(body: &Body) -> u64 {
	let mut hash = mix(u64::from(body.uid.0), 1, 2);
	for bits in [
		body.pos.x.to_bits(),
		body.pos.y.to_bits(),
		body.vel.dx.to_bits(),
		body.vel.dy.to_bits(),
		u32::from_le_bytes([
			body.brain.state,
			body.brain.timer,
			body.brain.alarm,
			body.brain.near,
		]),
	] {
		hash = mix(hash, u64::from(bits), 3);
	}
	hash
}

/// How many cells a side needs for the given population, at about four entities per cell.
pub fn cells_for(entities: usize) -> usize {
	if entities >= 1_000_000 { 504 } else { 160 }
}
