//! Sound ids: the number Lua gets back from `playSound` and uses to stop, move or ask about one sound.

/// One playing sound. Ids are handed out by [`SoundIds`] and never reused during a run, so an id that has ended can
/// never name a later sound: a stale id is harmless, calls on it do nothing and `is_playing` says no.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SoundId(u64);

impl SoundId {
	/// The id that names no sound (what a failed play returns).
	pub const NONE: SoundId = SoundId(0);

	/// The id as the `long` the Lua calls pass around.
	pub const fn raw(self) -> u64 {
		self.0
	}

	/// The id behind a `long` that Lua passed in; any number is accepted, an unknown one names no sound.
	pub const fn from_raw(raw: u64) -> SoundId {
		SoundId(raw)
	}

	/// True for [`SoundId::NONE`].
	pub const fn is_none(self) -> bool {
		self.0 == 0
	}
}

/// Hands out sound ids, counting up from 1.
#[derive(Debug, Default)]
pub struct SoundIds {
	last: u64,
}

impl SoundIds {
	/// The next id, never one handed out before.
	pub fn next_id(&mut self) -> SoundId {
		self.last += 1;
		SoundId(self.last)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ids_count_up_from_one_and_zero_names_no_sound() {
		let mut ids = SoundIds::default();
		let first = ids.next_id();
		let second = ids.next_id();
		assert_eq!(first.raw(), 1);
		assert_eq!(second.raw(), 2);
		assert!(SoundId::NONE.is_none());
		assert!(!first.is_none());
		assert_eq!(SoundId::from_raw(2), second);
	}
}
