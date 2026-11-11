//! The ground light of every square of an area: the sky light on the open squares, flowing into the squares of buildings (`spec/render/
//! lighting-grid.md` LG2, LG7; `lighting.md` Li19).
//!
//! The value of a square that is not open to the sky is the largest value over its four side neighbours less 16 bytes, where the edge
//! between them lets light through; a shut curtain gives a third of the neighbour's value and costs no step. Each channel is worked out on
//! its own, because a curtain and a long way round can each give a different channel the larger value.

use std::collections::BinaryHeap;

use super::grid::LightArea;
use super::light::Light;
use super::surroundings::{EdgeLight, LightSurroundings};

/// Li19: what each step into a building costs, in bytes of a channel (0.0627 of full light).
pub const BYTES_LOST_PER_STEP: u8 = 16;
/// LG7: a shut curtain lets 0.33 of the light through. The measured readings (82 of 249, 25 of 76, 34 of 105, 54 of 163) lie between 0.3333 and
/// 0.33333, the floor of a float third reading one byte low at 249 and 105; the share is kept as the fraction 3,333 of 10,000.
const CURTAIN_SHARE_NUMERATOR: u32 = 3_333;
const CURTAIN_SHARE_DENOMINATOR: u32 = 10_000;

/// The side neighbours of a square, as offsets.
pub const SIDE_STEPS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The ground light of every present square of `area` (black for an absent one), row by row: `sky` on a square open to the sky and what flows
/// from there elsewhere. Whether a square was seen does not enter here: the seen fraction is applied after (`edge_fraction`, VD2, VD3).
pub fn ground_light(
	area: LightArea,
	surroundings: &dyn LightSurroundings,
	sky: Light,
) -> Vec<Light> {
	let layout = Flow::of(area, surroundings);
	let red = layout.channel(sky.red);
	let green = layout.channel(sky.green);
	let blue = layout.channel(sky.blue);
	red.iter()
		.zip(&green)
		.zip(&blue)
		.map(|((&red, &green), &blue)| Light::new(red, green, blue))
		.collect()
}

/// What one channel's flow needs to know of each square of the area, read once.
struct Flow {
	area: LightArea,
	present: Vec<bool>,
	open: Vec<bool>,
	/// For each square the edge to its neighbours in the order of [`SIDE_STEPS`].
	edges: Vec<[EdgeLight; 4]>,
}

impl Flow {
	fn of(
		area: LightArea,
		surroundings: &dyn LightSurroundings,
	) -> Flow {
		let mut present = Vec::with_capacity(area.square_count());
		let mut open = Vec::with_capacity(area.square_count());
		let mut edges = Vec::with_capacity(area.square_count());
		for (x, y) in area.squares() {
			let here = surroundings.has_square(x, y);
			present.push(here);
			open.push(here && surroundings.is_open_to_sky(x, y));
			edges.push(SIDE_STEPS.map(|(dx, dy)| {
				if here && area.contains(x + dx, y + dy) {
					surroundings.edge_between((x, y), (x + dx, y + dy))
				} else {
					EdgeLight::Stopped
				}
			}));
		}
		Flow {
			area,
			present,
			open,
			edges,
		}
	}

	/// One channel: the sky level on the open squares, spread by the largest value first so that each square is settled once.
	fn channel(
		&self,
		sky_level: u8,
	) -> Vec<u8> {
		let mut level = vec![0u8; self.area.square_count()];
		let mut waiting = BinaryHeap::new();
		for (slot, is_open) in self.open.iter().enumerate() {
			if *is_open && sky_level > 0 {
				level[slot] = sky_level;
				if self.touches_a_room(slot) {
					waiting.push((sky_level, slot));
				}
			}
		}
		while let Some((value, slot)) = waiting.pop() {
			if value < level[slot] {
				continue;
			}
			for (side, edge) in self.edges[slot].iter().enumerate() {
				self.spread_across(slot, side, *edge, value, &mut level, &mut waiting);
			}
		}
		level
	}

	/// Whether an open square has a room beside it that light can enter: only such squares start a flow, an open square among open ones has
	/// nothing to give.
	fn touches_a_room(
		&self,
		slot: usize,
	) -> bool {
		let (x, y) = self.area.square_at(slot);
		SIDE_STEPS.iter().zip(&self.edges[slot]).any(|((dx, dy), edge)| {
			*edge != EdgeLight::Stopped
				&& self
					.area
					.slot(x + dx, y + dy)
					.is_some_and(|next| self.present[next] && !self.open[next])
		})
	}

	/// Gives the neighbour on `side` what `value` is worth after crossing `edge`, when that beats what it has and the neighbour is a room.
	fn spread_across(
		&self,
		slot: usize,
		side: usize,
		edge: EdgeLight,
		value: u8,
		level: &mut [u8],
		waiting: &mut BinaryHeap<(u8, usize)>,
	) {
		let carried = match edge {
			EdgeLight::Stopped => return,
			EdgeLight::Passes => value.saturating_sub(BYTES_LOST_PER_STEP),
			EdgeLight::ThroughShutCurtain => {
				(u32::from(value) * CURTAIN_SHARE_NUMERATOR / CURTAIN_SHARE_DENOMINATOR) as u8
			}
		};
		let (x, y) = self.area.square_at(slot);
		let (dx, dy) = SIDE_STEPS[side];
		let Some(next) = self.area.slot(x + dx, y + dy) else {
			return;
		};
		if !self.present[next] || self.open[next] || carried <= level[next] {
			return;
		}
		level[next] = carried;
		waiting.push((carried, next));
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::light::Light;

	/// A strip of squares along x: `.` open ground, `#` a room, `|` a wall between two squares is written as the edge after it.
	struct Strip {
		squares: &'static str,
		stopped_after: Vec<i32>,
		curtain_after: Vec<i32>,
	}

	impl LightSurroundings for Strip {
		fn has_square(
			&self,
			x: i32,
			y: i32,
		) -> bool {
			y == 0 && (0..self.squares.len() as i32).contains(&x)
		}
		fn is_open_to_sky(
			&self,
			x: i32,
			_y: i32,
		) -> bool {
			self.squares.as_bytes()[x as usize] == b'.'
		}
		fn is_seen(
			&self,
			_x: i32,
			_y: i32,
		) -> bool {
			true
		}
		fn edge_between(
			&self,
			from: (i32, i32),
			to: (i32, i32),
		) -> EdgeLight {
			let low = from.0.min(to.0);
			if self.stopped_after.contains(&low) {
				EdgeLight::Stopped
			} else if self.curtain_after.contains(&low) {
				EdgeLight::ThroughShutCurtain
			} else {
				EdgeLight::Passes
			}
		}
	}

	fn flowed(
		strip: &Strip,
		sky: Light,
	) -> Vec<u8> {
		let area = LightArea::new((0, 0), (strip.squares.len() as i32, 1));
		ground_light(area, strip, sky).iter().map(|light| light.red).collect()
	}

	fn strip(squares: &'static str) -> Strip {
		Strip {
			squares,
			stopped_after: Vec::new(),
			curtain_after: Vec::new(),
		}
	}

	#[test]
	fn li19_a_room_loses_16_for_every_step_from_the_open() {
		assert_eq!(flowed(&strip(".####"), Light::grey(255)), vec![255, 239, 223, 207, 191]);
	}

	#[test]
	fn li19_a_wall_stops_the_flow_and_the_room_behind_stays_dark() {
		let walled = Strip {
			stopped_after: vec![1],
			..strip(".###")
		};
		assert_eq!(flowed(&walled, Light::grey(255)), vec![255, 239, 0, 0]);
	}

	#[test]
	fn li19_a_shut_curtain_gives_a_third_and_costs_no_step() {
		// 82 at the ground 249, 25 at 76, 34 at 105, 54 at 163 (lighting.md Li19), the squares behind it lose 16 a step.
		for (ground, behind_curtain) in [(249u8, 82u8), (76, 25), (105, 34), (163, 54)] {
			let curtain = Strip {
				curtain_after: vec![0],
				..strip(".##")
			};
			let levels = flowed(&curtain, Light::grey(ground));
			assert_eq!(levels[1], behind_curtain, "ground {ground}");
			assert_eq!(
				levels[2],
				behind_curtain.saturating_sub(16),
				"one step further, ground {ground}"
			);
		}
	}

	#[test]
	fn li19_the_larger_of_a_curtain_and_a_long_way_round_wins() {
		// Squares 0 and 4 are open, 1 to 3 rooms, a curtain between 0 and 1: from the right the way is 16, 32, 48 less.
		let both = Strip {
			curtain_after: vec![0],
			..strip(".###.")
		};
		let levels = flowed(&both, Light::grey(249));
		assert_eq!(levels[1], 249 - 3 * 16, "the way round gives 201, more than a third (82)");
		assert_eq!(levels[3], 249 - 16);
	}

	#[test]
	fn the_flow_is_worked_out_per_channel() {
		let curtain = Strip {
			curtain_after: vec![0],
			..strip(".#")
		};
		let area = LightArea::new((0, 0), (2, 1));
		let lights = ground_light(area, &curtain, Light::new(249, 76, 0));
		assert_eq!(lights[1], Light::new(82, 25, 0));
	}

	#[test]
	fn nothing_flows_in_the_dark() {
		assert_eq!(flowed(&strip(".##"), Light::BLACK), vec![0, 0, 0]);
	}
}
