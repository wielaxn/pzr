//! The oddities of the speed variables that the original has and content can see (spec movement-combat V2, V6).
//!
//! Each is kept by default, because a mod or script can read the variables and the compatibility rule
//! (docs/design/parity-policy.md) forbids making content depend on a fix. A `false` switch turns on the plain rule named
//! beside it; the parity harnesses run the defaults.

/// One switch per kept oddity. `true` keeps the original's behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementQuirks {
	/// V2: with a leg wound that slows by more than 0.1, the walk variable drops the shoe factor, so a barefoot
	/// character with a wounded leg walks faster than an unwounded one. `false`: the walk variable always has the
	/// shoe factor.
	pub barefoot_wounded_walks_faster: bool,
	/// V6: the walk injury variable is negative when the odd-numbered parts of the loop (the first total) outweigh
	/// the even ones, so a wound on the right foot reads negative and one on the left foot positive. `false`: the
	/// variable is the plain sum of the slowing values.
	pub injury_sign_follows_side_totals: bool,
	/// V2: the walk and run variables have no lower limit and can be negative (a fractured foot gives a negative run
	/// variable). `false`: they are held at 0 or above.
	pub speed_variables_can_be_negative: bool,
}

impl Default for MovementQuirks {
	fn default() -> Self {
		MovementQuirks {
			barefoot_wounded_walks_faster: true,
			injury_sign_follows_side_totals: true,
			speed_variables_can_be_negative: true,
		}
	}
}
