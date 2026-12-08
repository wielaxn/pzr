//! What a request to place a zombie says.

use pz_actors::looks::dressing::pinned::PinnedGarment;
use pz_actors::placement::{Facing, Position};
use pz_zombies::SpeedOption;

/// One zombie to place: where it stands, which way it faces, what it wears and what it is made of. A field left `None` is drawn from the
/// zombie's own stream, or from the options where the fight plugin draws it (the health).
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementRequest {
	pub position: Position,
	pub facing: Facing,
	/// The outfit it is dressed in (`Generic01`, `Police`).
	pub outfit: String,
	/// The garments it wears instead of the outfit's draws, in the order they are put on; `None`: the outfit's draws.
	pub worn: Option<Vec<PinnedGarment>>,
	pub female: bool,
	/// Its health; `None`: the Toughness option's draw (combat-hit and zombie-behaviour B3).
	pub health: Option<f32>,
	/// The skin of the body, 0 to 3 (render/models-materials MM1); `None`: one at random.
	pub skin_index: Option<u8>,
	/// The rot stage, 1 to 3 (MM2); `None`: from the world's age.
	pub rot_stage: Option<u8>,
	/// The speed kind it is made as; `None`: the Speed option's draw (zombie-behaviour B1).
	pub speed: Option<SpeedOption>,
	// pzr:ext D1511 a placed zombie is inert unless the tester asks for an active one (the command word `active`); the original's zombies are never inert
	/// Whether it lives: it wanders, notices the player by sight and hearing, chases and attacks (see `attacks`). Off (the default), it is inert: it
	/// stands where it is put and notices nothing (D1500).
	pub active: bool,
	// pzr:ext D1522 an active zombie attacks unless the tester asks for none (the command word `noattack`); a zombie that does not attack closes in and stays in contact; the original has no such switch
	/// Whether an active zombie attacks. Off, it closes in on the player and stays in contact with no attack, bite or eating.
	pub attacks: bool,
	// pzr:ext D1570 the place command can make a zombie a crawler (the word `crawler`), so the weapon work can swing at one on the floor; the original makes a crawler by its crawler option or a flag at the spawn
	/// Whether the zombie is made a crawler: it moves along the floor (the speed kind of a crawler, whatever the Speed option says).
	pub crawler: bool,
}

impl PlacementRequest {
	/// A male zombie of `outfit` standing at `position`, facing `facing`, with everything else drawn.
	pub fn new(
		position: Position,
		facing: Facing,
		outfit: &str,
	) -> PlacementRequest {
		PlacementRequest {
			position,
			facing,
			outfit: outfit.to_owned(),
			worn: None,
			female: false,
			health: None,
			skin_index: None,
			rot_stage: None,
			speed: None,
			active: false,
			attacks: true,
			crawler: false,
		}
	}
}
