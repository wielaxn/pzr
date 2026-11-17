//! The kinds of stage a weather period is made of (spec weather, Part 2).

/// One kind of stage; the number is the stage's id in the scripts (`STAGE_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageKind {
	/// The start-up: the sky closes in.
	Start,
	Showers,
	HeavyPrecip,
	Storm,
	Clearing,
	Moderate,
	Drizzle,
	Blizzard,
	TropicalStorm,
	/// A pause between two stages.
	Intermezzo,
	/// The storm of the introduction challenge.
	IntroStorm,
}

impl StageKind {
	pub fn id(self) -> i32 {
		match self {
			StageKind::Start => 0,
			StageKind::Showers => 1,
			StageKind::HeavyPrecip => 2,
			StageKind::Storm => 3,
			StageKind::Clearing => 4,
			StageKind::Moderate => 5,
			StageKind::Drizzle => 6,
			StageKind::Blizzard => 7,
			StageKind::TropicalStorm => 8,
			StageKind::Intermezzo => 9,
			StageKind::IntroStorm => 11,
		}
	}

	pub fn from_id(id: i32) -> Option<StageKind> {
		Some(match id {
			0 => StageKind::Start,
			1 => StageKind::Showers,
			2 => StageKind::HeavyPrecip,
			3 => StageKind::Storm,
			4 => StageKind::Clearing,
			5 => StageKind::Moderate,
			6 => StageKind::Drizzle,
			7 => StageKind::Blizzard,
			8 => StageKind::TropicalStorm,
			9 => StageKind::Intermezzo,
			11 => StageKind::IntroStorm,
			_ => return None,
		})
	}

	/// Storm and its introduction variant: the stages that start thunder clouds.
	pub fn is_storm(self) -> bool {
		matches!(self, StageKind::Storm | StageKind::IntroStorm)
	}

	/// The stages whose weather noise is pushed up (WP9).
	pub fn pushes_weather_noise(self) -> bool {
		matches!(
			self,
			StageKind::HeavyPrecip
				| StageKind::Storm
				| StageKind::Blizzard
				| StageKind::TropicalStorm
		)
	}
}
