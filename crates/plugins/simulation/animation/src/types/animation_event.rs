//! An event an animation node fired (animation-state AS19 to AS21).

use pz_entities::hecs::Entity;

/// Something that happened at a moment of a clip: a footstep, the frame a swing hits, a sound to play. Other plugins read these
/// (audio, combat); `SetVariable` and `FlagWhileAlive` events are applied by the animation plugin itself and are not announced.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationEvent {
	pub actor: Entity,
	/// The event's name as the node writes it (`Footstep`, `AttackCollisionCheck`, `PlaySound`...).
	pub name: String,
	/// The text parameter (`walk`, `run`, `sprint` for a footstep).
	pub parameter: String,
	/// The node that fired it.
	pub node: String,
}
