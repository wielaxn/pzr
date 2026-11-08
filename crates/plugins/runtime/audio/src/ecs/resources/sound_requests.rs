//! The mailboxes the simulation posts sounds and mix changes to, and the Audio stage empties every tick.

use crate::types::mix_change::MixChange;
use crate::types::sound_request::SoundRequest;

/// Requests about single sounds, in the order they were posted. Anything that runs before the Audio stage may post.
#[derive(Debug, Default)]
pub struct SoundRequests {
	posted: Vec<SoundRequest>,
}

impl SoundRequests {
	/// Posts a request; it is played in the Audio stage of this tick.
	pub fn post(
		&mut self,
		request: SoundRequest,
	) {
		self.posted.push(request);
	}

	/// Hands over every request posted so far, oldest first, and starts an empty mailbox.
	pub fn take(&mut self) -> Vec<SoundRequest> {
		std::mem::take(&mut self.posted)
	}

	/// How many requests wait.
	pub fn len(&self) -> usize {
		self.posted.len()
	}

	/// Whether none wait.
	pub fn is_empty(&self) -> bool {
		self.posted.is_empty()
	}
}

/// Changes to the mix as a whole, in the order they were posted.
#[derive(Debug, Default)]
pub struct MixChanges {
	posted: Vec<MixChange>,
}

impl MixChanges {
	/// Posts a change; it is applied in the Audio stage of this tick.
	pub fn post(
		&mut self,
		change: MixChange,
	) {
		self.posted.push(change);
	}

	/// Hands over every change posted so far, oldest first, and starts an empty mailbox.
	pub fn take(&mut self) -> Vec<MixChange> {
		std::mem::take(&mut self.posted)
	}

	/// How many changes wait.
	pub fn len(&self) -> usize {
		self.posted.len()
	}

	/// Whether none wait.
	pub fn is_empty(&self) -> bool {
		self.posted.is_empty()
	}
}
