//! The building blocks of combat reports: who fought, what was aimed at, what was hit (spec packets-second-set C2).

use crate::error::{ProtocolError, Result};
use crate::fields::{Flag, ObjectRef, TileRef};
use crate::reader::Reader;
use crate::writer::Writer;

/// Window reference kind 1: a tile object found by index and tile.
const WINDOW_KIND_TILE_OBJECT: u8 = 1;

/// A character named by online id and kind (0 unknown, 1 player, 2 zombie, 3 animal), spec C2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterRef {
	/// Online id.
	pub id: i16,
	/// Kind of character.
	pub kind: u8,
}

impl CharacterRef {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			id: r.i16()?,
			kind: r.u8()?,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.i16(self.id);
		w.u8(self.kind);
	}
}

/// What every combatant starts with: who it is, its state flags and three animation reaction names.
#[derive(Debug, Clone, PartialEq)]
pub struct CombatantHead {
	/// Who this is.
	pub character: CharacterRef,
	/// State flags: 1 dead, 2 close kill, 4 hit from behind, 8 fall on front, 16 knocked down, 32 on floor.
	pub state_flags: i16,
	/// Reaction of the character.
	pub reaction: String,
	/// Reaction of a player.
	pub player_reaction: String,
	/// Reaction of a zombie.
	pub zombie_reaction: String,
}

impl CombatantHead {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			character: CharacterRef::read(r)?,
			state_flags: r.i16()?,
			reaction: r.string()?,
			player_reaction: r.string()?,
			zombie_reaction: r.string()?,
		})
	}

	fn write(&self, w: &mut Writer) {
		self.character.write(w);
		w.i16(self.state_flags);
		w.string(&self.reaction);
		w.string(&self.player_reaction);
		w.string(&self.zombie_reaction);
	}
}

/// A window or door a hit passed through. Kind 0 is none; kind 1 names a tile object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowRef {
	/// 0 none, 1 tile object.
	pub kind: u8,
	/// The object, present exactly for kind 1.
	pub object: Option<WindowObject>,
}

/// The tile object of a window reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowObject {
	/// Index in the tile's object list.
	pub index: i16,
	/// The tile.
	pub tile: TileRef,
}

impl WindowRef {
	fn read(r: &mut Reader) -> Result<Self> {
		let kind = r.u8()?;
		let object = if kind == WINDOW_KIND_TILE_OBJECT {
			Some(WindowObject {
				index: r.i16()?,
				tile: TileRef::read(r)?,
			})
		} else {
			None
		};
		Ok(Self { kind, object })
	}

	fn write(&self, w: &mut Writer) {
		w.u8(self.kind);
		let Some(object) = self.object else { return };
		w.i16(object.index);
		object.tile.write(w);
	}
}

/// One candidate target of an attack, with where it stands and how likely the hit is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitCandidate {
	/// The target.
	pub target: ObjectRef,
	/// A window in the way.
	pub window: WindowRef,
	/// Target position x.
	pub x: f32,
	/// Target position y.
	pub y: f32,
	/// Target position z.
	pub z: f32,
	/// Facing dot product.
	pub dot: f32,
	/// Squared distance to the target.
	pub distance_squared: f32,
	/// Hit chance.
	pub chance: i32,
}

impl HitCandidate {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			target: ObjectRef::read(r)?,
			window: WindowRef::read(r)?,
			x: r.f32()?,
			y: r.f32()?,
			z: r.f32()?,
			dot: r.f32()?,
			distance_squared: r.f32()?,
			chance: r.i32()?,
		})
	}

	fn write(&self, w: &mut Writer) {
		self.target.write(w);
		self.window.write(w);
		for value in [self.x, self.y, self.z, self.dot, self.distance_squared] {
			w.f32(value);
		}
		w.i32(self.chance);
	}
}

fn read_candidates(r: &mut Reader) -> Result<Vec<HitCandidate>> {
	let count = usize::from(r.u8()?);
	r.list(count, HitCandidate::read)
}

fn write_candidates(w: &mut Writer, candidates: &[HitCandidate]) {
	w.count_u8(candidates.len(), "hit candidates");
	for candidate in candidates {
		candidate.write(w);
	}
}

/// How an attack was carried out.
#[derive(Debug, Clone, PartialEq)]
pub struct AttackVariables {
	/// 1 bare hands, 2 aim at floor, 4 close kill, 8 shove, 16 grapple.
	pub flags: u8,
	/// The target lying on the ground, if any.
	pub target_on_ground: ObjectRef,
	/// Attack charge.
	pub charge: f32,
	/// Recoil delay.
	pub recoil_delay: i32,
	/// Candidates that stand.
	pub standing_targets: Vec<HitCandidate>,
	/// Candidates that lie on the ground.
	pub prone_targets: Vec<HitCandidate>,
}

impl AttackVariables {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			flags: r.u8()?,
			target_on_ground: ObjectRef::read(r)?,
			charge: r.f32()?,
			recoil_delay: r.i32()?,
			standing_targets: read_candidates(r)?,
			prone_targets: read_candidates(r)?,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.u8(self.flags);
		self.target_on_ground.write(w);
		w.f32(self.charge);
		w.i32(self.recoil_delay);
		write_candidates(w, &self.standing_targets);
		write_candidates(w, &self.prone_targets);
	}
}

/// A player as attacker or victim in a hit report.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerCombatant {
	/// Who and in what state.
	pub head: CombatantHead,
	/// 1 aim at floor, 2 shove, 4 attack from behind, 8 critical hit, 16 grapple, 32 death drag-down, 64 shove stomp.
	pub player_flags: i16,
	/// Attack charge.
	pub charge: f32,
	/// Aiming skill level.
	pub aiming_level: f32,
	/// Combat speed.
	pub combat_speed: f32,
	/// Attack type (0 bite ... 15 uppercut).
	pub attack_type: u8,
	/// How the attack was made.
	pub variables: AttackVariables,
	/// All candidate targets.
	pub hit_list: Vec<HitCandidate>,
}

impl PlayerCombatant {
	/// Reads a player combatant.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			head: CombatantHead::read(r)?,
			player_flags: r.i16()?,
			charge: r.f32()?,
			aiming_level: r.f32()?,
			combat_speed: r.f32()?,
			attack_type: r.u8()?,
			variables: AttackVariables::read(r)?,
			hit_list: read_candidates(r)?,
		})
	}

	/// Writes a player combatant.
	pub fn write(&self, w: &mut Writer) {
		self.head.write(w);
		w.i16(self.player_flags);
		w.f32(self.charge);
		w.f32(self.aiming_level);
		w.f32(self.combat_speed);
		w.u8(self.attack_type);
		self.variables.write(w);
		write_candidates(w, &self.hit_list);
	}
}

/// A zombie as the target of a report or the biter in a bite report.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieCombatant {
	/// Who and in what state.
	pub head: CombatantHead,
	/// 1 stagger back, 2 fake dead, 4 become crawler, 8 crawling, 16 knife death, 32 jaw stab, 64 attack did damage.
	pub zombie_flags: i16,
	/// Name of the attack outcome.
	pub attack_outcome: String,
	/// Name of the attack position.
	pub attack_position: String,
}

impl ZombieCombatant {
	/// Reads a zombie combatant.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			head: CombatantHead::read(r)?,
			zombie_flags: r.i16()?,
			attack_outcome: r.string()?,
			attack_position: r.string()?,
		})
	}

	/// Writes a zombie combatant.
	pub fn write(&self, w: &mut Writer) {
		self.head.write(w);
		w.i16(self.zombie_flags);
		w.string(&self.attack_outcome);
		w.string(&self.attack_position);
	}
}

/// One weapon hit: how hard, in which direction and what it did (20 bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponHit {
	/// Hit force.
	pub force: f32,
	/// Hit direction x.
	pub direction_x: f32,
	/// Hit direction y.
	pub direction_y: f32,
	/// Head hit marker.
	pub head_hit: u8,
	/// Whether the legs were hit.
	pub hit_legs: Flag,
	/// Whether the damage is ignored.
	pub ignore_damage: Flag,
	/// Whether the knife is removed.
	pub remove_knife: Flag,
	/// Damage claimed by the sender; the server replaces it for player targets.
	pub damage: f32,
}

impl WeaponHit {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			force: r.f32()?,
			direction_x: r.f32()?,
			direction_y: r.f32()?,
			head_hit: r.u8()?,
			hit_legs: r.flag()?,
			ignore_damage: r.flag()?,
			remove_knife: r.flag()?,
			damage: r.f32()?,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.f32(self.force);
		w.f32(self.direction_x);
		w.f32(self.direction_y);
		w.u8(self.head_hit);
		w.flag(self.hit_legs);
		w.flag(self.ignore_damage);
		w.flag(self.remove_knife);
		w.f32(self.damage);
	}
}

/// A bullet tracer: the range, an optional end point and an optional square it hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tracer {
	/// Whether an end point follows, as sent.
	pub has_end: Flag,
	/// Whether a square follows, as sent.
	pub has_square: Flag,
	/// Range.
	pub range: f32,
	/// End point (x, y, z), present exactly when `has_end` is set.
	pub end: Option<[f32; 3]>,
	/// The square hit, present exactly when `has_square` is set.
	pub square: Option<TileRef>,
}

impl Tracer {
	fn read(r: &mut Reader) -> Result<Self> {
		let has_end = r.flag()?;
		let has_square = r.flag()?;
		let range = r.f32()?;
		let end = if has_end.is_set() {
			Some([r.f32()?, r.f32()?, r.f32()?])
		} else {
			None
		};
		let square = if has_square.is_set() {
			Some(TileRef::read(r)?)
		} else {
			None
		};
		Ok(Self {
			has_end,
			has_square,
			range,
			end,
			square,
		})
	}

	fn write(&self, w: &mut Writer) {
		if self.has_end.is_set() != self.end.is_some()
			|| self.has_square.is_set() != self.square.is_some()
		{
			w.reject(ProtocolError::InvalidValue(
				"tracer flags must match the parts present",
			));
			return;
		}
		w.flag(self.has_end);
		w.flag(self.has_square);
		w.f32(self.range);
		for value in self.end.into_iter().flatten() {
			w.f32(value);
		}
		if let Some(square) = self.square {
			square.write(w);
		}
	}
}

/// Where a hit character ends up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
	/// Position x.
	pub x: f32,
	/// Position y.
	pub y: f32,
	/// Floor level.
	pub z: i8,
	/// Fall direction in radians.
	pub direction: f32,
}

impl Fall {
	/// Reads a fall.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			x: r.f32()?,
			y: r.f32()?,
			z: r.i8()?,
			direction: r.f32()?,
		})
	}

	/// Writes a fall.
	pub fn write(&self, w: &mut Writer) {
		w.f32(self.x);
		w.f32(self.y);
		w.i8(self.z);
		w.f32(self.direction);
	}
}

/// What every hit report carries before its target: the attacker, the weapon, the hits and the tracers.
#[derive(Debug, Clone, PartialEq)]
pub struct HitReportHead {
	/// The attacker.
	pub attacker: PlayerCombatant,
	/// Item id of the weapon.
	pub weapon: i32,
	/// The hits.
	pub hits: Vec<WeaponHit>,
	/// The bullet tracers.
	pub tracers: Vec<Tracer>,
}

impl HitReportHead {
	/// Reads the head.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let attacker = PlayerCombatant::read(r)?;
		let weapon = r.i32()?;
		let hit_count = usize::from(r.u8()?);
		let hits = r.list(hit_count, WeaponHit::read)?;
		let tracer_count = usize::from(r.u8()?);
		let tracers = r.list(tracer_count, Tracer::read)?;
		Ok(Self {
			attacker,
			weapon,
			hits,
			tracers,
		})
	}

	/// Writes the head.
	pub fn write(&self, w: &mut Writer) {
		self.attacker.write(w);
		w.i32(self.weapon);
		w.count_u8(self.hits.len(), "weapon hits");
		for hit in &self.hits {
			hit.write(w);
		}
		w.count_u8(self.tracers.len(), "tracers");
		for tracer in &self.tracers {
			tracer.write(w);
		}
	}
}
