//! The pick of a blend field outside every triangle: the outline of the field, its order and the projection of the picked point on it
//! (animation-state AS39 a, which refines AS16).

use pz_core::WorldRng;
use pz_data_characters::animsets::AnimNode;

use crate::types::TieRule;

/// The outline's mean and the points are compared in thousandths of a unit, cut to whole numbers (AS39 a).
const THOUSANDTHS: f32 = 1000.0;

/// One corner point of the outline: the blend entry it belongs to and where the entry sits in the field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutlinePoint {
	pub entry: usize,
	pub at: [f32; 2],
}

/// The entries a point outside the triangles is shared between, with their shares: one entry with 1, or two that add up to 1.
pub type OutlineShares = Vec<(usize, f32)>;

/// The shares of `point` (already scaled outward, AS16) on the outline of the node's field, with the tied points put in order by `rule`.
/// `None` when the field has no triangle and so no outline.
pub fn outline_shares(
	node: &AnimNode,
	point: [f32; 2],
	rule: TieRule,
) -> Option<OutlineShares> {
	let mut points = outline_points(node);
	if points.is_empty() {
		return None;
	}
	put_ties_in_order(&mut points, rule);
	let sorted = sort_around_mean(points);
	Some(project_on_outline(&sorted, point))
}

/// The corner points of the edges that belong to one triangle only, each once, in the order they are first met.
pub fn outline_points(node: &AnimNode) -> Vec<OutlinePoint> {
	let mut points: Vec<OutlinePoint> = Vec::new();
	for (first, second) in outline_edges(node) {
		for entry in [first, second] {
			if points.iter().all(|point| point.entry != entry) {
				points.push(OutlinePoint {
					entry,
					at: [node.blend_entries[entry].x, node.blend_entries[entry].y],
				});
			}
		}
	}
	points
}

/// The outline is every edge of the triangles that belongs to one triangle only.
fn outline_edges(node: &AnimNode) -> Vec<(usize, usize)> {
	let mut edges: Vec<(usize, usize)> = Vec::new();
	for [a, b, c] in &node.blend_triangles {
		edges.extend([(*a, *b), (*b, *c), (*c, *a)]);
	}
	let count = |edge: &(usize, usize)| edges.iter().filter(|other| same_edge(edge, other)).count();
	edges.iter().filter(|edge| count(edge) == 1).copied().collect()
}

fn same_edge(
	first: &(usize, usize),
	second: &(usize, usize),
) -> bool {
	(first.0 == second.0 && first.1 == second.1) || (first.0 == second.1 && first.1 == second.0)
}

/// Orders the list the way the original's unordered set did, which is the order the comparison keeps for points it cannot tell apart.
pub fn put_ties_in_order(
	points: &mut [OutlinePoint],
	rule: TieRule,
) {
	match rule {
		TieRule::Drawn(seed) => shuffle(points, seed),
		TieRule::FarthestFirst => points.sort_by(|a, b| position_order(b, a)),
		TieRule::NearestFirst => points.sort_by(position_order),
	}
}

fn position_order(
	first: &OutlinePoint,
	second: &OutlinePoint,
) -> std::cmp::Ordering {
	first.at[1].total_cmp(&second.at[1]).then(first.at[0].total_cmp(&second.at[0]))
}

fn shuffle(
	points: &mut [OutlinePoint],
	seed: u64,
) {
	let mut rng = WorldRng::from_seed(seed);
	for last in (1..points.len()).rev() {
		let other = rng.below(last as u64 + 1) as usize;
		points.swap(last, other);
	}
}

/// A point in thousandths of a unit, cut to whole numbers.
fn in_thousandths(at: [f32; 2]) -> [i64; 2] {
	at.map(|coordinate| (coordinate * THOUSANDTHS) as i64)
}

/// The order around the outline's mean that the original's comparison gives (AS39 a).
#[derive(Debug, Clone, Copy)]
struct AroundMean {
	mean: [i64; 2],
}

impl AroundMean {
	fn of(points: &[OutlinePoint]) -> AroundMean {
		let count = points.len() as f32;
		let sum = points
			.iter()
			.fold([0.0_f32; 2], |sum, point| [sum[0] + point.at[0], sum[1] + point.at[1]]);
		AroundMean {
			mean: in_thousandths([sum[0] / count, sum[1] / count]),
		}
	}

	fn relative(
		&self,
		at: [f32; 2],
	) -> [i64; 2] {
		let thousandths = in_thousandths(at);
		[thousandths[0] - self.mean[0], thousandths[1] - self.mean[1]]
	}

	/// Whether `first` comes before `second`: a point on the positive x axis through the mean first, then the points above the mean's
	/// horizontal line before those below it, and points on one side by the sign of their cross product.
	fn comes_before(
		&self,
		first: [f32; 2],
		second: [f32; 2],
	) -> bool {
		let (a, b) = (self.relative(first), self.relative(second));
		if a[1] == 0 && a[0] > 0 {
			return true;
		}
		if b[1] == 0 && b[0] > 0 {
			return false;
		}
		if a[1] > 0 && b[1] < 0 {
			return true;
		}
		if a[1] < 0 && b[1] > 0 {
			return false;
		}
		a[0] * b[1] - a[1] * b[0] > 0
	}
}

/// The points in the order of the comparison; two it cannot tell apart keep the order they had (a stable insertion sort: the lists have a
/// handful of points).
pub fn sort_around_mean(points: Vec<OutlinePoint>) -> Vec<OutlinePoint> {
	let around = AroundMean::of(&points);
	let mut sorted: Vec<OutlinePoint> = Vec::with_capacity(points.len());
	for point in points {
		let place = sorted
			.iter()
			.rposition(|placed| !around.comes_before(point.at, placed.at))
			.map_or(0, |last_not_after| last_not_after + 1);
		sorted.insert(place, point);
	}
	sorted
}

/// The shares of `point` between the outline point it comes before and the point before that one in the list (the last point when it is
/// the first), by its projection on the segment between them (AS39 a).
pub fn project_on_outline(
	sorted: &[OutlinePoint],
	point: [f32; 2],
) -> OutlineShares {
	let around = AroundMean::of(sorted);
	let next = first_point_it_comes_before(&around, sorted, point);
	let previous = if next == 0 {
		sorted.len() - 1
	} else {
		next - 1
	};
	let (first, second) = (sorted[next], sorted[previous]);
	let along = projection_along(first.at, second.at, point);
	if along < 0.0 || first.entry == second.entry {
		vec![(first.entry, 1.0)]
	} else if along > 1.0 {
		vec![(second.entry, 1.0)]
	} else {
		vec![(first.entry, 1.0 - along), (second.entry, along)]
	}
}

/// The place in the list of the first point the picked point comes before; the first place when there is none.
fn first_point_it_comes_before(
	around: &AroundMean,
	sorted: &[OutlinePoint],
	point: [f32; 2],
) -> usize {
	let (mut low, mut high) = (0, sorted.len());
	while low != high {
		let middle = (low + high) / 2;
		if around.comes_before(point, sorted[middle].at) {
			high = middle;
		} else {
			low = middle + 1;
		}
	}
	if low == sorted.len() {
		0
	} else {
		low
	}
}

/// How far along the segment from `start` to `end` the projection of `point` falls (0 at `start`, 1 at `end`).
fn projection_along(
	start: [f32; 2],
	end: [f32; 2],
	point: [f32; 2],
) -> f32 {
	let to_end = [end[0] - start[0], end[1] - start[1]];
	let to_point = [point[0] - start[0], point[1] - start[1]];
	let length_squared = to_end[0] * to_end[0] + to_end[1] * to_end[1];
	if length_squared == 0.0 {
		return 0.0;
	}
	(to_end[0] * to_point[0] + to_end[1] * to_point[1]) / length_squared
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The idle blend's three points: `Bob_Idle` at (0, 0), `Bob_Idle_HeavyBreathing` at (0, 1) and the second `Bob_Idle` at (0, 0.04).
	const IDLE: [OutlinePoint; 3] = [
		OutlinePoint {
			entry: 0,
			at: [0.0, 0.0],
		},
		OutlinePoint {
			entry: 1,
			at: [0.0, 1.0],
		},
		OutlinePoint {
			entry: 2,
			at: [0.0, 0.04],
		},
	];

	fn idle_shares(
		order: &[usize; 3],
		speed: f32,
	) -> [f32; 3] {
		let points = order.map(|entry| IDLE[entry]).to_vec();
		let scaled = speed * 1.1;
		let mut shares = [0.0; 3];
		for (entry, share) in project_on_outline(&sort_around_mean(points), [scaled, scaled]) {
			shares[entry] = share;
		}
		shares
	}

	fn assert_close(
		got: [f32; 3],
		want: [f32; 3],
	) {
		assert!(
			got.iter().zip(want).all(|(g, w)| (g - w).abs() < 5e-4),
			"{got:?} against {want:?}"
		);
	}

	const VARIANT_X_ORDER: [usize; 3] = [1, 2, 0];
	const VARIANT_Y_ORDER: [usize; 3] = [1, 0, 2];

	#[test]
	fn the_six_orders_of_the_idle_points_give_exactly_two_outcomes() {
		let orders = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
		let mut outcomes: Vec<[f32; 3]> = Vec::new();
		for order in &orders {
			let shares = idle_shares(order, 0.01);
			if !outcomes
				.iter()
				.any(|seen| seen.iter().zip(shares).all(|(a, b)| (a - b).abs() < 5e-4))
			{
				outcomes.push(shares);
			}
		}
		assert_eq!(outcomes.len(), 2, "{outcomes:?}");
	}

	#[test]
	fn variant_x_gives_the_breathing_its_share_and_variant_y_none() {
		assert_close(idle_shares(&VARIANT_X_ORDER, 0.01), [0.989, 0.011, 0.0]);
		assert_close(idle_shares(&VARIANT_Y_ORDER, 0.01), [0.0, 0.0, 1.0]);
	}

	#[test]
	fn at_no_endurance_loss_the_shares_are_one_idle_track() {
		assert_close(idle_shares(&VARIANT_X_ORDER, 0.0), [1.0, 0.0, 0.0]);
		assert_close(idle_shares(&VARIANT_Y_ORDER, 0.0), [0.0, 0.0, 1.0]);
	}

	#[test]
	fn at_the_speed_of_one_endurance_level_the_shares_are_projected_on_the_segment() {
		assert_close(idle_shares(&VARIANT_X_ORDER, 0.26), [0.714, 0.286, 0.0]);
		assert_close(idle_shares(&VARIANT_Y_ORDER, 0.26), [0.0, 0.2563, 0.7437]);
	}

	#[test]
	fn the_pinned_rules_give_the_two_variants() {
		let order_of = |rule| {
			let mut points = IDLE.to_vec();
			put_ties_in_order(&mut points, rule);
			let entries: Vec<usize> =
				sort_around_mean(points).iter().map(|point| point.entry).collect();
			entries
		};
		assert_eq!(order_of(TieRule::FarthestFirst), VARIANT_X_ORDER);
		assert_eq!(order_of(TieRule::NearestFirst), VARIANT_Y_ORDER);
	}

	#[test]
	fn a_drawn_order_gives_either_variant_with_equal_chances() {
		let last_of_outline = |seed| {
			let mut points = IDLE.to_vec();
			put_ties_in_order(&mut points, TieRule::Drawn(seed));
			sort_around_mean(points).last().map(|point| point.entry)
		};
		let draws = 1_000;
		let variant_x = (0..draws).filter(|seed| last_of_outline(*seed) == Some(0)).count();
		let share = variant_x as f64 / draws as f64;
		assert!((share - 0.5).abs() < 0.05, "{share}");
		assert!((0..draws).all(|seed| matches!(last_of_outline(seed), Some(0 | 2))));
	}
}
