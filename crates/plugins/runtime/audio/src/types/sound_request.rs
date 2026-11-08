//! What the simulation asks of single sounds. A request is data: the Audio stage turns it into calls on the backend.

use std::borrow::Cow;

use crate::logic::ids::SoundId;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{Placement, StopMode};

/// One thing asked of the sound side about one sound. Names are `Cow`s: a fixed event or parameter name is borrowed and costs no
/// allocation, a name built at run time is owned.
#[derive(Debug, Clone, PartialEq)]
pub enum SoundRequest {
	/// Start an event. The sound's id is not handed back: a caller that must stop or move the sound later calls the backend itself.
	Play {
		/// The event path, such as `event:/UI/Click`.
		event: Cow<'static, str>,
		/// On the screen or at a place in the world.
		placement: Placement,
		/// The parameter values the event starts with.
		parameters: Vec<(Cow<'static, str>, f32)>,
	},
	/// Stop a sound.
	Stop {
		/// The sound.
		id: SoundId,
		/// Fade out or cut off.
		mode: StopMode,
	},
	/// Move a playing sound.
	Move {
		/// The sound.
		id: SoundId,
		/// Where it is now.
		pose: Pose,
	},
	/// Set one parameter of a playing sound.
	SetParameter {
		/// The sound.
		id: SoundId,
		/// The parameter's name.
		name: Cow<'static, str>,
		/// Its value.
		value: f32,
	},
}
