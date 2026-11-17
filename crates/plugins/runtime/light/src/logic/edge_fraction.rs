//! The edge of what the player has seen: an unseen square that touches seen ones reads a fraction of its light (`spec/render/
//! vision-darkening.md` VD2, VD4; `lighting.md` Li2, Li9).

use super::flow::SIDE_STEPS;
use super::light::Light;
use super::surroundings::{EdgeLight, LightSurroundings};

/// How many of its four side neighbours a square has that are seen, present and joined to it by an edge that lets light through (a shut curtain does
/// not join: the squares behind one read black at the edge of what was seen, measured at the garage's curtained window).
// pzr:dev D721 a shut curtain does not join a square to a seen neighbour (the stock reads black behind it), where the daylight flow passes a third
pub fn seen_neighbours(
	surroundings: &dyn LightSurroundings,
	x: i32,
	y: i32,
) -> u32 {
	SIDE_STEPS
		.iter()
		.filter(|(dx, dy)| {
			let (nx, ny) = (x + dx, y + dy);
			surroundings.has_square(nx, ny)
				&& surroundings.is_seen(nx, ny)
				&& surroundings.edge_between((x, y), (nx, ny)) == EdgeLight::Passes
		})
		.count() as u32
}

/// VD4: the light of a square, given its ground light (the flow already applied). A seen square reads all of it; an unseen one reads
/// `k / (k + 1)` of it, `k` the seen neighbours it touches (one half, two thirds, three quarters, four fifths), and black when it touches none.
/// Measured: all 21 unseen squares with seen neighbours of the open field of `lg-probe1` read exactly `k / (k + 1)` of the ground, with `k` the
/// number of seen side neighbours.
// pzr:dev D154 the light of the squares at the edge of what was seen and the vertex colours beside walls follow models of the engine's rules, fitted to the oracle's squares and not derived
pub fn apply_seen_fraction(
	ground: Light,
	is_seen: bool,
	seen_neighbours: u32,
) -> Light {
	if is_seen {
		ground
	} else {
		ground.scaled(seen_neighbours, seen_neighbours + 1)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Two side by side squares, the left one seen, with a given edge between them.
	struct Pair(EdgeLight);

	impl LightSurroundings for Pair {
		fn has_square(&self, x: i32, y: i32) -> bool {
			(0..2).contains(&x) && y == 0
		}
		fn is_open_to_sky(&self, _: i32, _: i32) -> bool {
			true
		}
		fn is_seen(&self, x: i32, _: i32) -> bool {
			x == 0
		}
		fn edge_between(&self, _: (i32, i32), _: (i32, i32)) -> EdgeLight {
			self.0
		}
	}

	#[test]
	fn a_shut_curtain_does_not_join_a_square_to_its_seen_neighbour() {
		assert_eq!(seen_neighbours(&Pair(EdgeLight::Passes), 1, 0), 1);
		assert_eq!(seen_neighbours(&Pair(EdgeLight::ThroughShutCurtain), 1, 0), 0);
		assert_eq!(seen_neighbours(&Pair(EdgeLight::Stopped), 1, 0), 0);
	}

	#[test]
	fn a_seen_square_keeps_its_ground() {
		assert_eq!(apply_seen_fraction(Light::grey(184), true, 0), Light::grey(184));
	}

	#[test]
	fn an_unseen_square_reads_k_over_k_plus_one() {
		let ground = Light::grey(255);
		let read: Vec<u8> = (0..=4).map(|k| apply_seen_fraction(ground, false, k).red).collect();
		assert_eq!(read, [0, 127, 170, 191, 204]);
	}
}
