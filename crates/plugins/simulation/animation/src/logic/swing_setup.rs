//! What a swing reads of the world at the press and at its collision moment: the characters it could hit, the weapon's shape, and the list the two make (spec
//! `sim/player-combat.md` PA2, PA3, PA12; `sim/weapon-melee.md` WM12).

use pz_actors::MeleeTarget;
use pz_actors::combat::attack_kind::PressTargets;
use pz_actors::combat::hit_list::{
	Candidate, HitList, SwingShape, Swinger, is_crowded, is_from_behind, list_targets, swing_shape,
};
use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_items::weapon::WeaponScript;

/// A character a swing could hit, as the world holds it.
#[derive(Debug, Clone, Copy)]
pub struct WorldTarget {
	pub entity: Entity,
	pub place: Position,
	pub facing: Facing,
	pub info: MeleeTarget,
}

/// The weapon's shape, the characters in reach and the list they make for one swing.
#[derive(Debug, Clone)]
pub struct SwingSetup {
	pub shape: SwingShape,
	pub candidates: Vec<Candidate>,
	pub list: HitList,
}

impl SwingSetup {
	/// The list of a swing from `place` looking along `facing` with `script` in the hands, among `targets`. `perk_level` is the level of WI7 and `multi_hit` the
	/// sandbox option.
	pub fn make(
		place: &Position,
		facing: &Facing,
		script: &WeaponScript,
		perk_level: u8,
		multi_hit: bool,
		targets: &[WorldTarget],
	) -> SwingSetup {
		let shape = swing_shape(script, perk_level, multi_hit);
		let candidates = candidates_of(targets);
		let list = list_targets(&swinger_at(place, facing), &shape, &candidates);
		SwingSetup {
			shape,
			candidates,
			list,
		}
	}

	/// The characters around and the shape of a shove or stomp: no swing's list is made (the shove asks the rules of `pz_actors::combat::shove`).
	pub fn with_shape(
		shape: SwingShape,
		targets: &[WorldTarget],
	) -> SwingSetup {
		SwingSetup {
			shape,
			candidates: candidates_of(targets),
			list: HitList::default(),
		}
	}

	/// The list of a swing with nothing in the hands: no target, no shove, no floor.
	pub fn empty() -> SwingSetup {
		SwingSetup {
			shape: SwingShape {
				reach: 0.0,
				min_range: 0.0,
				min_angle: 0.0,
				max_angle: 1.0,
				most_hits: 1,
				shoves_inside_min_range: false,
			},
			candidates: Vec::new(),
			list: HitList::default(),
		}
	}

	/// What the press knows of the targets (PA2).
	pub fn press_targets(&self) -> PressTargets {
		let nearest = self.list.targets.first();
		PressTargets {
			any_hit: !self.list.targets.is_empty(),
			on_floor: self.list.on_the_floor,
			nearest_distance: nearest.map(|reached| reached.distance as f32),
			crowded: nearest.is_some_and(|reached| is_crowded(&self.candidates, reached.candidate)),
			behind_glass: false,
		}
	}

	/// The first target of the list, as the world holds it.
	pub fn first_target<'a>(&self, targets: &'a [WorldTarget]) -> Option<&'a WorldTarget> {
		self.list
			.targets
			.first()
			.map(|reached| &targets[reached.candidate])
	}
}

fn candidates_of(targets: &[WorldTarget]) -> Vec<Candidate> {
	targets
		.iter()
		.map(|target| Candidate {
			x: target.place.x,
			y: target.place.y,
			level: target.place.level,
			posture: target.info.posture,
			facing: target.facing.0,
		})
		.collect()
}

/// Where the swinger at `place` stands and looks along `facing`.
pub fn swinger_at(
	place: &Position,
	facing: &Facing,
) -> Swinger {
	Swinger {
		x: place.x,
		y: place.y,
		level: place.level,
		forward: (facing.0.cos(), facing.0.sin()),
	}
}

/// PA15: whether the swinger at `place` strikes `target` from behind.
pub fn strikes_from_behind(place: &Position, target: &WorldTarget) -> bool {
	is_from_behind(
		(place.x, place.y),
		(target.place.x, target.place.y),
		target.facing.0,
	)
}
