//! Which outputs want a call: one bit each.

/// The outputs a call site is on for; empty means the call is off and nothing is formatted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SetMask(u8);

impl SetMask {
	/// Nothing wants the call.
	pub const NONE: SetMask = SetMask(0);
	/// The compat set (the stock's files).
	pub const COMPAT: SetMask = SetMask(1);
	/// The native set (our own files).
	pub const NATIVE: SetMask = SetMask(2);
	/// The in-memory ring of the last lines.
	pub const RING: SetMask = SetMask(4);

	/// The mask with the bits of `self` and `other`.
	pub const fn with(self, other: SetMask) -> SetMask {
		SetMask(self.0 | other.0)
	}

	/// True when every bit of `other` is set.
	pub const fn has(self, other: SetMask) -> bool {
		self.0 & other.0 == other.0
	}

	/// True when no output wants the call.
	pub const fn is_empty(self) -> bool {
		self.0 == 0
	}

	pub(crate) const fn bits(self) -> u8 {
		self.0
	}

	pub(crate) const fn from_bits(bits: u8) -> SetMask {
		SetMask(bits & 7)
	}
}
