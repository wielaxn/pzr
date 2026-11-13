//! The coldest and hottest temperature of the year by the sandbox `Temperature` setting (spec erosion R40).

/// R40: (coldest, hottest) for the settings 1 to 5.
const RANGES: [(f64, f64); 5] =
	[(-10.0, 15.0), (-5.0, 20.0), (0.0, 25.0), (7.0, 29.0), (15.0, 33.0)];
/// The setting the world has when nothing sets it.
pub const DEFAULT_TEMPERATURE_SETTING: u8 = 3;

/// The two temperatures the season's mean moves between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemperatureRange {
	pub coldest: f64,
	pub hottest: f64,
}

impl TemperatureRange {
	/// The range of a setting 1 to 5; another number counts as the default.
	pub fn for_setting(setting: u8) -> TemperatureRange {
		let setting = if (1..=5).contains(&setting) {
			setting
		} else {
			DEFAULT_TEMPERATURE_SETTING
		};
		let (coldest, hottest) = RANGES[usize::from(setting - 1)];
		TemperatureRange {
			coldest,
			hottest,
		}
	}

	pub fn middle(self) -> f64 {
		(self.coldest + self.hottest) / 2.0
	}

	pub fn half_span(self) -> f64 {
		(self.hottest - self.coldest) / 2.0
	}
}
