//! The gameplay numbers of the path finder, in one place (conventions: "Gameplay constants").
//!
//! Every field has its vanilla value in [`Tunables::default`], with the spec rule it comes from. A *cost* is the extra length
//! (in squares) a route pays for crossing a piece: the route crosses it exactly when the way round is longer by about that
//! much. The numbers are engine constants of the original (no Lua table is known to hold them), so they are candidates for the
//! engine's own tuning settings, not for mod-changeable values.

use crate::logic::view::{Actor, EdgePiece, Obstacle};

/// What a character pays to pass a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Passage {
	/// The route goes through at the shortest length, whatever the detour.
	Free,
	/// The route goes through only when the way round is longer by about this many squares.
	Cost(f64),
	/// The route never goes through.
	Blocked,
}

/// A piece's passage for each kind of character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorPassage {
	/// The zombie's passage.
	pub zombie: Passage,
	/// The player's passage.
	pub player: Passage,
}

impl ActorPassage {
	/// The passage of the given character.
	pub fn of(
		&self,
		actor: Actor,
	) -> Passage {
		match actor {
			Actor::Zombie => self.zombie,
			Actor::Player => self.player,
		}
	}

	const fn both(passage: Passage) -> ActorPassage {
		ActorPassage {
			zombie: passage,
			player: passage,
		}
	}
}

/// The extra length of a "last resort" crossing: larger than any detour measured (the player's closed window was still avoided at a
/// detour of 40), so the route crosses only when it has no other way. The real value is unmeasured (spec N12, open items:
/// costs above 40).
pub const LAST_RESORT_COST: f64 = 1000.0;

/// What a bush or hedge costs to push through, for the player (spec N12: avoided at a detour of 4.08, crossed at 5.88) and, on a grid route, for
/// the zombie (the real map's routes go round hedge squares at a detour of 1.4; the zombie's straight runs ignore them, N12 arena lines).
const VEGETATION_COST: f64 = 5.0;

/// The player's cost for walking through a farming plant: avoided at every detour measured, up to 9.48 (spec N12), which in
/// the grid route's own lengths is 10.49. The value above that is unmeasured; 20 is the cost of the other pieces that are
/// only crossed when it pays.
const PLANT_COST_FOR_PLAYER: f64 = 20.0;

/// Which edge pieces refuse a diagonal step that passes the corner they touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagonalEdgeRule {
	/// Any piece on one of the four edges at the corner refuses the step (the measured wall case, spec N9, extended to all pieces).
	AnyPiece,
	/// Only pieces nobody can walk through (walls, tall fences, a bare sash) refuse it.
	ImpassablePieces,
}

/// The path finder's numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Tunables {
	/// Half the width of the box a straight run sweeps (spec N8: the box fits at 0.3, blocked at 0.29).
	pub half_width: f64,
	/// A wall piece built by a player (thumpable): the zombie plans through it at cost 20, the player never (N12).
	pub thump_wall: ActorPassage,
	/// A full-square piece built by a player: the same costs as its walls (N12, N9).
	pub thump_block: ActorPassage,
	/// A door in any state, or a bare door frame (N12).
	pub door: ActorPassage,
	/// A window as the map builds it, closed, locked, smashed or barricaded: the zombie crosses it, the player only as a last resort (N12).
	pub window_shut: ActorPassage,
	/// The same window open: the player pays 20 (N12).
	pub window_open: ActorPassage,
	/// A window frame with no window on it: like a shut window (N12).
	pub window_hole: ActorPassage,
	/// Low fences, broken low fences, low office partitions (N12).
	pub low_fence: ActorPassage,
	/// A bush, a hedge or a small tree that is not solid: the player pays 5 (N12); the zombie pays the same on a grid route, although a
	/// straight run crosses it for nothing (see [`Tunables::stops_straight_run`]).
	pub vegetation: ActorPassage,
	/// A farming plant (N12).
	pub plant: ActorPassage,
	/// How many squares one stairs link adds to a route besides the flat step. Unmeasured (N13, open: sim.nav.levels.001).
	pub stairs_extra_cost: f64,
	/// Which pieces refuse a diagonal step past their corner (N9 measured walls only).
	pub diagonal_edge_rule: DiagonalEdgeRule,
	/// The lit campfire may still be a zombie's goal or start (N15), although it is blocked on the way.
	pub zombie_may_end_on_lit_fire: bool,
	/// A route may start or end on a square of furniture that is not solid. Measured for the start (a bench under a window, N12 map
	/// openings, both kinds of character); the goal is not measured, the same is assumed.
	pub may_end_on_furniture: bool,
}

impl Default for Tunables {
	fn default() -> Tunables {
		let free = ActorPassage::both(Passage::Free);
		let zombie_free_player_last_resort = ActorPassage {
			zombie: Passage::Free,
			player: Passage::Cost(LAST_RESORT_COST),
		};
		let zombie_thumps = ActorPassage {
			zombie: Passage::Cost(20.0),
			player: Passage::Blocked,
		};
		Tunables {
			half_width: 0.3,
			thump_wall: zombie_thumps,
			thump_block: zombie_thumps,
			door: free,
			window_shut: zombie_free_player_last_resort,
			window_open: ActorPassage {
				zombie: Passage::Free,
				player: Passage::Cost(20.0),
			},
			window_hole: zombie_free_player_last_resort,
			low_fence: free,
			vegetation: ActorPassage::both(Passage::Cost(VEGETATION_COST)),
			plant: ActorPassage {
				zombie: Passage::Free,
				player: Passage::Cost(PLANT_COST_FOR_PLAYER),
			},
			stairs_extra_cost: 0.0,
			diagonal_edge_rule: DiagonalEdgeRule::AnyPiece,
			zombie_may_end_on_lit_fire: true,
			may_end_on_furniture: true,
		}
	}
}

impl Tunables {
	/// What the character pays to cross an edge piece.
	pub fn edge_passage(
		&self,
		piece: EdgePiece,
		actor: Actor,
	) -> Passage {
		match piece {
			EdgePiece::None => Passage::Free,
			EdgePiece::Wall | EdgePiece::TallFence | EdgePiece::BareSash => Passage::Blocked,
			EdgePiece::ThumpWall => self.thump_wall.of(actor),
			EdgePiece::Door => self.door.of(actor),
			EdgePiece::Window {
				open: false,
			} => self.window_shut.of(actor),
			EdgePiece::Window {
				open: true,
			} => self.window_open.of(actor),
			EdgePiece::WindowHole => self.window_hole.of(actor),
			EdgePiece::LowFence => self.low_fence.of(actor),
		}
	}

	/// What the character pays to step onto a square holding the obstacle.
	pub fn square_passage(
		&self,
		obstacle: Obstacle,
		actor: Actor,
	) -> Passage {
		match obstacle {
			Obstacle::None => Passage::Free,
			Obstacle::Solid | Obstacle::Furniture | Obstacle::LitFire => Passage::Blocked,
			Obstacle::ThumpBlock => self.thump_block.of(actor),
			Obstacle::Vegetation => self.vegetation.of(actor),
			Obstacle::Plant => self.plant.of(actor),
		}
	}

	/// Whether the character may start or end a route on a square holding the obstacle.
	pub fn may_end_on(
		&self,
		obstacle: Obstacle,
		actor: Actor,
	) -> bool {
		if obstacle == Obstacle::LitFire && actor == Actor::Zombie {
			return self.zombie_may_end_on_lit_fire;
		}
		if obstacle == Obstacle::Furniture {
			return self.may_end_on_furniture;
		}
		self.square_passage(obstacle, actor) != Passage::Blocked
	}

	/// Whether a square holding the obstacle stops a straight run (spec N8): anything the character cannot enter at no cost does, except bushes
	/// for a zombie, which it crosses on a straight line whatever the way round (N12: the arena's lines of bushes, 6.000 at every detour).
	pub fn stops_straight_run(
		&self,
		obstacle: Obstacle,
		actor: Actor,
	) -> bool {
		if obstacle == Obstacle::Vegetation && actor == Actor::Zombie {
			return false;
		}
		self.square_passage(obstacle, actor) != Passage::Free
	}

	/// Whether the piece refuses a diagonal step past the corner it touches.
	pub fn refuses_diagonal(
		&self,
		piece: EdgePiece,
	) -> bool {
		match (self.diagonal_edge_rule, piece) {
			(_, EdgePiece::None) => false,
			(DiagonalEdgeRule::AnyPiece, _) => true,
			(DiagonalEdgeRule::ImpassablePieces, piece) => {
				self.edge_passage(piece, Actor::Zombie) == Passage::Blocked
					&& self.edge_passage(piece, Actor::Player) == Passage::Blocked
			}
		}
	}
}
