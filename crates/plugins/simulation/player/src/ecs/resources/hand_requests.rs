//! What the player's movement asks the Lua host to do with the hands (spec weapon-equip WE12, WE16).

use pz_entities::hecs::Entity;

/// Why the items of both hands go to the floor (weapon-equip WE16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandDropCause {
	/// The character landed from a fall harder than a light one.
	HardLanding,
	/// The character landed from a sprint vault that ended in a fall.
	SprintVaultLanding,
	/// The character went down on its knees over a fence and the knee routine's draws dropped the hands.
	Stumble,
}

/// One thing the movement asks of the host, which owns the Lua and fires the hand events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandRequest {
	/// The items of both hands lie on the floor at the character's feet, the heavy ones first.
	DropHands {
		player: Entity,
		cause: HandDropCause,
	},
	/// The weapon in the primary hand is at condition 0: it leaves the hands (both when it fills both) and stays in the inventory.
	ReleaseBrokenWeapon {
		player: Entity,
	},
}

/// The requests of this update, in the order the movement made them. The host's step takes them out in the same update.
#[derive(Debug, Default)]
pub struct HandRequests(pub Vec<HandRequest>);
