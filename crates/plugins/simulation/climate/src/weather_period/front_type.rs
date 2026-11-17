//! The kind of front: which way the air mass turned (spec weather WP1).

/// The front a period belongs to. The number is the sign of the air mass the front followed (`getFrontType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontType {
	/// A new world before its first hour tick: no front yet, strength 0.
	#[default]
	None,
	/// The air mass turned negative: the harsher weather (storms, blizzards) can come (type +1).
	WarmToCold,
	/// The air mass turned positive: only mild stages (type -1).
	ColdToWarm,
}

impl FrontType {
	/// The type's number: 0, +1 or -1.
	pub fn sign(self) -> i32 {
		match self {
			FrontType::None => 0,
			FrontType::WarmToCold => 1,
			FrontType::ColdToWarm => -1,
		}
	}

	pub fn from_sign(sign: i32) -> FrontType {
		match sign {
			1 => FrontType::WarmToCold,
			-1 => FrontType::ColdToWarm,
			_ => FrontType::None,
		}
	}

	/// The type the air mass has now: negative is -1, otherwise +1.
	pub fn of_air_mass(air_mass: f32) -> FrontType {
		if air_mass < 0.0 {
			FrontType::ColdToWarm
		} else {
			FrontType::WarmToCold
		}
	}
}
