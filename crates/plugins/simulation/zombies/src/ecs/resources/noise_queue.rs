//! The sounds made in the world since the zombies last listened (spec `sim/noise-hearing.md`, "Behaviour").
//!
//! Anything that makes a noise posts one [`Sound`] here, from a phase, a hook or between ticks. The Zombies phase takes them all,
//! in the order posted, and the zombies that are free respond. A sound is heard by the first Zombies phase that runs after it is posted.
//! (The original keeps a sound for 16 updates; every zombie that could hear it is free to respond in the update it is posted,
//! and one that is busy does not respond later, so the queue is emptied each time. The 16 updates matter only to a zombie that
//! becomes free within them: not built, noise-hearing N9.)

use crate::logic::sound::Sound;

/// The sounds waiting for the zombies.
#[derive(Debug, Default)]
pub struct NoiseQueue {
	pending: Vec<Sound>,
}

impl NoiseQueue {
	/// An empty queue.
	pub fn new() -> NoiseQueue {
		NoiseQueue::default()
	}

	/// Posts a sound. A radius of 0 or a volume of 0 makes no sound at all (noise-hearing, "Ranges and edge cases").
	pub fn post(
		&mut self,
		sound: Sound,
	) {
		if sound.radius > 0 && sound.volume > 0 {
			self.pending.push(sound);
		}
	}

	/// Takes every waiting sound, in the order posted.
	pub fn take_all(&mut self) -> Vec<Sound> {
		std::mem::take(&mut self.pending)
	}

	/// How many sounds are waiting.
	pub fn len(&self) -> usize {
		self.pending.len()
	}

	/// Whether no sound is waiting.
	pub fn is_empty(&self) -> bool {
		self.pending.is_empty()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::sound::SoundSource;

	fn sound(
		radius: u32,
		volume: u32,
	) -> Sound {
		Sound {
			x: 1,
			y: 2,
			level: 0,
			radius,
			volume,
			source: SoundSource::World,
		}
	}

	#[test]
	fn sounds_come_out_in_the_order_posted_and_only_once() {
		let mut queue = NoiseQueue::new();
		queue.post(sound(5, 5));
		queue.post(sound(9, 9));
		let taken = queue.take_all();
		assert_eq!(taken.iter().map(|s| s.radius).collect::<Vec<_>>(), vec![5, 9]);
		assert!(queue.is_empty());
	}

	// spec: noise-hearing "Ranges and edge cases": a radius of 0 makes no sound.
	#[test]
	fn a_sound_with_no_radius_or_no_volume_is_not_posted() {
		let mut queue = NoiseQueue::new();
		queue.post(sound(0, 10));
		queue.post(sound(10, 0));
		assert!(queue.is_empty());
	}
}
