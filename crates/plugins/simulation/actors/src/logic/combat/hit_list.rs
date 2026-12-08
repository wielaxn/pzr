//! Who a melee swing can hit: the candidates in reach and in the cone, standing before lying, nearest first, cut to the number the weapon may hit,
//! and the two decisions the list makes for the press, a shove when the nearest target is too close and a swing at the floor when only lying
//! targets are in reach (spec `sim/player-combat.md` PA3 to PA13; `sim/weapon-melee.md` "Reach, and which clicks become shoves").
//!
//! Plain functions over numbers: the simulation reads where the characters stand and passes them in.

use std::cmp::Ordering;

use pz_items::weapon::{SwingKind, WeaponScript};

use super::swing_roll::range_modifier;

/// PA5: only characters within this many tiles of the swinger are candidates.
const CANDIDATE_RADIUS_TILES: f64 = 3.0;
/// PA7: a lying target is tested against the weapon's `MinAngle` divided by this.
const LYING_ANGLE_DIVISOR: f32 = 1.5;
/// How much nearer to the swinger than a zombie's own square position its nearest body point lies, in tiles. The rules test the nearest of three
/// points of the body (PA6); a zombie here has one place, so the test takes this much off the distance.
// pzr:dev D1572 one place for a zombie and one fitted allowance instead of the three body points of the reach and cone tests
// fitted: 0.24 from the reach table of golden `wpn2_melee-20261118T072027Z-6dfbca` (knife, hammer, axe, machete, sledgehammer and spear at 0.5 to 2.2 tiles: every row's
// edge lies in 0.22 to 0.25) narrowed by the shove key's reach of golden `wpn4_geom-20261122T100923Z-3347a4` (192 reach cells: hit to 1.338 straight ahead and to 1.323 at
// 30 degrees, miss from 1.344: the allowance lies in 0.238 to 0.244 with the bare hands' 1.1); all the rows were used for the fit, none was held out.
pub const BODY_POINT_ALLOWANCE_TILES: f64 = 0.24;
/// How far to the side of its place, in tiles, the zombie's second body point lies (see `Candidate::side_point`). The cone tests the better of the two
/// points, which is why the shove key's cone ends at 60 degrees on one side of the aim and 63 to 65 on the other.
// pzr:dev D1572 two body points for a zombie, the place and one point beside it, in place of the three points of the cone test (the third was not found by the stock's cells)
// fitted: 0.09 from the 512 edge and reach cells of golden wpn4_geom-20261122T100923Z-3347a4 (4 differ); the 162 grid cells of the same run were held out (0 differ)
pub const BODY_SIDE_POINT_TILES: f64 = 0.09;

/// How a character stands, as far as a swing tells them apart (PA8, PA9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetPosture {
	Standing,
	/// Rising from the floor: listed with the lying ones, before them (PA9, PA10).
	GettingUp,
	/// Moving along the floor: listed with the lying ones, before the others (PA9).
	Crawling,
	Lying,
	/// Dead or feigning death: never a candidate (PA5).
	Gone,
}

impl TargetPosture {
	/// The character is down: rising from the floor, crawling or lying.
	pub fn is_on_the_floor(self) -> bool {
		matches!(
			self,
			TargetPosture::GettingUp | TargetPosture::Crawling | TargetPosture::Lying
		)
	}
}

/// What the reach and cone tests read of the weapon (item script data).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingShape {
	/// `MaxRange` times the range modifier of the swinger.
	pub reach: f32,
	pub min_range: f32,
	pub min_angle: f32,
	pub max_angle: f32,
	/// How many targets the swing may hit (PA13).
	pub most_hits: usize,
	/// A target closer than `min_range` turns the click into a shove. A knife swings there instead: a close kill when at most one zombie chases the
	/// swinger, a shove when more do (PA3 3; the press decides).
	pub shoves_inside_min_range: bool,
}

/// Where the swinger stands and which way it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swinger {
	pub x: f64,
	pub y: f64,
	pub level: i32,
	/// The unit vector of the look.
	pub forward: (f64, f64),
}

/// A character a swing could hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
	pub x: f64,
	pub y: f64,
	pub level: i32,
	pub posture: TargetPosture,
	/// The way the character faces, in radians (east 0, south a quarter turn).
	pub facing: f64,
}

impl Candidate {
	/// The second body point of the character: [`BODY_SIDE_POINT_TILES`] from its place, a quarter turn from the way it faces (towards smaller `y` for a
	/// character that looks east).
	fn side_point(&self) -> (f64, f64) {
		(
			self.x + BODY_SIDE_POINT_TILES * self.facing.sin(),
			self.y - BODY_SIDE_POINT_TILES * self.facing.cos(),
		)
	}
}

/// A candidate the swing reaches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reached {
	/// The place of the candidate in the list the caller gave.
	pub candidate: usize,
	/// The distance between the two places, in tiles (the distance factor of the damage reads it).
	pub distance: f64,
}

/// What the list decides for the swing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HitList {
	/// The targets, in the order they are hit.
	pub targets: Vec<Reached>,
	/// The only targets in reach lie on the floor: the swing is aimed at the floor and hits the first one.
	pub on_the_floor: bool,
	/// The nearest standing target is closer than the weapon's minimum range: the click is a shove.
	pub shoves: bool,
	/// The nearest standing target is closer than the minimum range of a weapon that does not shove there (a knife): the swing is a close kill when
	/// at most one zombie chases the swinger (PA3 3).
	pub close_range: bool,
}

/// PA13: a melee weapon hits one target unless the sandbox lets it hit as many as its `MaxHitcount`.
pub fn swing_shape(script: &WeaponScript, perk_level: u8, multi_hit_zombies: bool) -> SwingShape {
	SwingShape {
		reach: script.max_range * range_modifier(perk_level),
		min_range: script.min_range,
		min_angle: script.min_angle,
		max_angle: script.max_angle,
		most_hits: if multi_hit_zombies {
			script.max_hit_count.max(1) as usize
		} else {
			1
		},
		shoves_inside_min_range: script.swing != SwingKind::Stab,
	}
}

/// PA15: the attack is from behind when the direction from the attacker to the target and the target's forward direction (an angle in radians) point
/// the same way: their cosine is above this.
const FROM_BEHIND_COSINE_ABOVE: f64 = 0.5;

/// PA15: whether an attacker at `attacker` strikes a target at `target` that looks along `target_facing` from behind.
pub fn is_from_behind(attacker: (f64, f64), target: (f64, f64), target_facing: f64) -> bool {
	let (dx, dy) = (target.0 - attacker.0, target.1 - attacker.1);
	let distance = dx.hypot(dy);
	if distance < f64::EPSILON {
		return false;
	}
	(dx * target_facing.cos() + dy * target_facing.sin()) / distance > FROM_BEHIND_COSINE_ABOVE
}

/// PA2: another zombie standing within this many tiles of the nearest target keeps a spear's plain thrust.
pub const CROWDED_WITHIN_TILES: f64 = 1.7;

/// PA2: whether a candidate other than `nearest` stands within [`CROWDED_WITHIN_TILES`] of it.
pub fn is_crowded(candidates: &[Candidate], nearest: usize) -> bool {
	let center = candidates[nearest];
	candidates.iter().enumerate().any(|(index, other)| {
		index != nearest
			&& other.posture != TargetPosture::Gone
			&& other.level == center.level
			&& (other.x - center.x).hypot(other.y - center.y) < CROWDED_WITHIN_TILES
	})
}

/// PA4 to PA13: the targets of a swing from `swinger` with a weapon of `shape`, among `candidates`.
pub fn list_targets(swinger: &Swinger, shape: &SwingShape, candidates: &[Candidate]) -> HitList {
	let mut standing = reached_in_posture(swinger, shape, candidates, false);
	let mut lying = reached_in_posture(swinger, shape, candidates, true);
	standing.sort_by(by_distance);
	lying.sort_by(|a, b| lying_order(candidates, a, b));
	if let Some(nearest) = standing.first() {
		let too_close = nearest.distance - BODY_POINT_ALLOWANCE_TILES < f64::from(shape.min_range);
		if too_close && shape.shoves_inside_min_range {
			return HitList {
				targets: Vec::new(),
				on_the_floor: false,
				shoves: true,
				close_range: false,
			};
		}
		standing.truncate(shape.most_hits);
		return HitList {
			targets: standing,
			on_the_floor: false,
			shoves: false,
			close_range: too_close,
		};
	}
	lying.truncate(1);
	HitList {
		on_the_floor: !lying.is_empty(),
		targets: lying,
		shoves: false,
		close_range: false,
	}
}

/// The candidates of one list (standing, or lying) that pass the filters of PA5 and the reach and cone tests of PA7, in the order of PA9 for the lying list
/// and nearest first for the standing one.
pub(super) fn reached_in_order(
	swinger: &Swinger,
	shape: &SwingShape,
	candidates: &[Candidate],
	lying: bool,
) -> Vec<Reached> {
	let mut list = reached_in_posture(swinger, shape, candidates, lying);
	if lying {
		list.sort_by(|a, b| lying_order(candidates, a, b));
	} else {
		list.sort_by(by_distance);
	}
	list
}

/// The candidates of one list (standing, or lying) that pass the filters of PA5 and the reach and cone tests of PA7.
fn reached_in_posture(
	swinger: &Swinger,
	shape: &SwingShape,
	candidates: &[Candidate],
	lying: bool,
) -> Vec<Reached> {
	candidates
		.iter()
		.enumerate()
		.filter(|(_, candidate)| candidate.posture.is_on_the_floor() == lying)
		.filter_map(|(index, candidate)| reached(swinger, shape, candidate, index))
		.collect()
}

fn reached(
	swinger: &Swinger,
	shape: &SwingShape,
	candidate: &Candidate,
	index: usize,
) -> Option<Reached> {
	if candidate.posture == TargetPosture::Gone || candidate.level != swinger.level {
		return None;
	}
	let (dx, dy) = (candidate.x - swinger.x, candidate.y - swinger.y);
	let distance = dx.hypot(dy);
	if distance > CANDIDATE_RADIUS_TILES {
		return None;
	}
	let dot = best_look_dot(swinger, candidate, (dx, dy), distance);
	if dot < 0.0 || !in_the_cone(dot, shape, candidate.posture.is_on_the_floor()) {
		return None;
	}
	let nearest_point = (distance - BODY_POINT_ALLOWANCE_TILES).max(0.0);
	(nearest_point < f64::from(shape.reach)).then_some(Reached {
		candidate: index,
		distance,
	})
}

/// The better of the cosines of the look with the directions to the target's two body points.
fn best_look_dot(swinger: &Swinger, candidate: &Candidate, (dx, dy): (f64, f64), distance: f64) -> f64 {
	let centre = look_dot(swinger.forward, (dx, dy), distance);
	let (side_x, side_y) = candidate.side_point();
	let (sx, sy) = (side_x - swinger.x, side_y - swinger.y);
	centre.max(look_dot(swinger.forward, (sx, sy), sx.hypot(sy)))
}

/// The cosine between the look and the direction to the target; a target on the swinger's own place is straight ahead.
fn look_dot(forward: (f64, f64), (dx, dy): (f64, f64), distance: f64) -> f64 {
	if distance < f64::EPSILON {
		return 1.0;
	}
	((forward.0 * dx + forward.1 * dy) / distance).clamp(-1.0, 1.0)
}

/// PA7: a target stays when `MinAngle <= dot <= MaxAngle` (both ends count); lying targets use `MinAngle` over 1.5.
fn in_the_cone(dot: f64, shape: &SwingShape, lying: bool) -> bool {
	let min_angle = if lying {
		shape.min_angle / LYING_ANGLE_DIVISOR
	} else {
		shape.min_angle
	};
	dot >= f64::from(min_angle) && dot <= f64::from(shape.max_angle)
}

fn by_distance(a: &Reached, b: &Reached) -> Ordering {
	a.distance
		.partial_cmp(&b.distance)
		.unwrap_or(Ordering::Equal)
}

/// PA9: a zombie that is getting up comes first, then a crawler, then the nearest.
fn lying_order(candidates: &[Candidate], a: &Reached, b: &Reached) -> Ordering {
	let rank = |reached: &Reached| match candidates[reached.candidate].posture {
		TargetPosture::GettingUp => 0,
		TargetPosture::Crawling => 1,
		_ => 2,
	};
	rank(a).cmp(&rank(b)).then_with(|| by_distance(a, b))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The shape of a baseball bat: `MaxRange` 1.25, `MinRange` 0.61, `MinAngle` 0.75, `MaxAngle` 1, one target.
	fn bat() -> SwingShape {
		SwingShape {
			reach: 1.25,
			min_range: 0.61,
			min_angle: 0.75,
			max_angle: 1.0,
			most_hits: 1,
			shoves_inside_min_range: true,
		}
	}

	fn east() -> Swinger {
		Swinger {
			x: 0.0,
			y: 0.0,
			level: 0,
			forward: (1.0, 0.0),
		}
	}

	fn at(x: f64, y: f64) -> Candidate {
		Candidate {
			x,
			y,
			level: 0,
			posture: TargetPosture::Standing,
			facing: std::f64::consts::PI,
		}
	}

	fn indices(list: &HitList) -> Vec<usize> {
		list.targets
			.iter()
			.map(|reached| reached.candidate)
			.collect()
	}

	// spec weapon-melee, reach table: a bat swing hits up to 1.4 tiles and nothing at 1.6 (the knife's edge is 1.1 against 1.2).
	#[test]
	fn a_swing_reaches_a_standing_target_up_to_the_edge_of_the_weapon() {
		assert_eq!(
			indices(&list_targets(&east(), &bat(), &[at(1.4, 0.0)])),
			vec![0]
		);
		assert!(
			list_targets(&east(), &bat(), &[at(1.6, 0.0)])
				.targets
				.is_empty()
		);
		let knife = SwingShape {
			reach: 0.9,
			shoves_inside_min_range: false,
			..bat()
		};
		assert_eq!(
			indices(&list_targets(&east(), &knife, &[at(1.1, 0.0)])),
			vec![0]
		);
		assert!(
			list_targets(&east(), &knife, &[at(1.2, 0.0)])
				.targets
				.is_empty()
		);
	}

	// spec weapon-melee: the hammer shoves at 0.8 tiles and swings at 0.9; the knife never shoves.
	#[test]
	fn a_click_closer_than_the_minimum_range_is_a_shove_unless_the_weapon_is_a_knife() {
		let hammer = SwingShape {
			reach: 1.1,
			min_angle: 0.67,
			..bat()
		};
		assert!(list_targets(&east(), &hammer, &[at(0.8, 0.0)]).shoves);
		let swing = list_targets(&east(), &hammer, &[at(0.9, 0.0)]);
		assert!(!swing.shoves && indices(&swing) == vec![0]);
		let knife = SwingShape {
			shoves_inside_min_range: false,
			..hammer
		};
		let close = list_targets(&east(), &knife, &[at(0.5, 0.0)]);
		assert!(!close.shoves && indices(&close) == vec![0]);
	}

	// spec weapon-melee, the bat's cone: hit at 0, 20 and 40 degrees, none at 60.
	#[test]
	fn the_cone_holds_the_bat_to_forty_degrees_each_side() {
		let on_ring = |degrees: f64| {
			let angle = degrees.to_radians();
			list_targets(&east(), &bat(), &[at(1.0 * angle.cos(), 1.0 * angle.sin())])
		};
		assert_eq!(indices(&on_ring(40.0)), vec![0]);
		assert_eq!(indices(&on_ring(-40.0)), vec![0]);
		assert!(on_ring(60.0).targets.is_empty());
		assert!(on_ring(180.0).targets.is_empty());
	}

	// PA15: a target looking away from the attacker is struck from behind; one looking at the attacker or across is not.
	#[test]
	fn a_target_that_looks_away_is_struck_from_behind() {
		assert!(is_from_behind((0.0, 0.0), (1.0, 0.0), 0.0));
		assert!(!is_from_behind(
			(0.0, 0.0),
			(1.0, 0.0),
			std::f64::consts::PI
		));
		assert!(!is_from_behind(
			(0.0, 0.0),
			(1.0, 0.0),
			std::f64::consts::FRAC_PI_2
		));
	}

	// PA2: a second zombie within 1.7 tiles of the nearest one crowds it.
	#[test]
	fn a_neighbour_within_one_and_seven_tenths_crowds_the_nearest() {
		assert!(is_crowded(&[at(1.0, 0.0), at(2.5, 0.0)], 0));
		assert!(!is_crowded(&[at(1.0, 0.0), at(2.8, 0.0)], 0));
	}

	// PA7: both ends of the cone count; the cosine of 0.75 is a half-cone of 41.4 degrees.
	#[test]
	fn a_dot_exactly_at_the_minimum_angle_is_inside() {
		assert!(in_the_cone(0.75, &bat(), false));
		assert!(!in_the_cone(0.7499, &bat(), false));
		assert!(in_the_cone(1.0, &bat(), false));
	}

	// PA13: one target unless the weapon may hit more; the nearest goes first.
	#[test]
	fn the_list_is_cut_to_the_number_the_weapon_may_hit_nearest_first() {
		let candidates = [at(1.3, 0.0), at(0.9, 0.1), at(1.1, -0.1)];
		assert_eq!(
			indices(&list_targets(&east(), &bat(), &candidates)),
			vec![1]
		);
		let multi = SwingShape {
			most_hits: 2,
			..bat()
		};
		assert_eq!(
			indices(&list_targets(&east(), &multi, &candidates)),
			vec![1, 2]
		);
	}

	// PA5: the dead, those on another level and those behind the swinger are not candidates.
	#[test]
	fn the_dead_the_other_levels_and_those_behind_are_never_listed() {
		let dead = Candidate {
			posture: TargetPosture::Gone,
			..at(1.0, 0.0)
		};
		let upstairs = Candidate {
			level: 1,
			..at(1.0, 0.0)
		};
		assert!(
			list_targets(&east(), &bat(), &[dead, upstairs, at(-1.0, 0.0)])
				.targets
				.is_empty()
		);
	}

	// PA8, PA10: a standing target wins over a lying one; with none standing the swing goes to the floor, at the crawler before the others.
	#[test]
	fn lying_targets_are_struck_only_when_no_standing_one_is_in_reach() {
		let lying = Candidate {
			posture: TargetPosture::Lying,
			..at(0.9, 0.0)
		};
		let crawler = Candidate {
			posture: TargetPosture::Crawling,
			..at(1.2, 0.0)
		};
		let with_standing = list_targets(&east(), &bat(), &[lying, crawler, at(1.0, 0.1)]);
		assert!(!with_standing.on_the_floor);
		assert_eq!(indices(&with_standing), vec![2]);
		let floor = list_targets(&east(), &bat(), &[lying, crawler]);
		assert!(floor.on_the_floor);
		assert_eq!(indices(&floor), vec![1]);
	}

	// PA7: a lying target uses the cone of MinAngle over 1.5 (cosine 0.5: 60 degrees).
	#[test]
	fn a_lying_target_has_the_wider_cone() {
		let angle = 55.0_f64.to_radians();
		let lying = Candidate {
			posture: TargetPosture::Crawling,
			..at(angle.cos(), angle.sin())
		};
		assert!(list_targets(&east(), &bat(), &[lying]).on_the_floor);
		let standing = at(angle.cos(), angle.sin());
		assert!(
			list_targets(&east(), &bat(), &[standing])
				.targets
				.is_empty()
		);
	}
}
