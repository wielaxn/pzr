//! A forecast quantity over one day: its smallest, mean and largest value in the day's hours, in the night's hours and in all hours
//! (`ForecastValue`, spec weather WP14).

/// The smallest, mean and largest of some hourly values.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Spread {
	pub min: f32,
	pub mean: f32,
	pub max: f32,
}

impl Spread {
	fn of(values: &[f32]) -> Spread {
		if values.is_empty() {
			return Spread::default();
		}
		let sum: f32 = values.iter().sum();
		Spread {
			min: values.iter().copied().fold(f32::INFINITY, f32::min),
			mean: sum / values.len() as f32,
			max: values.iter().copied().fold(f32::NEG_INFINITY, f32::max),
		}
	}
}

/// One quantity of a day forecast.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ForecastValue {
	pub day: Spread,
	pub night: Spread,
	pub total: Spread,
}

impl ForecastValue {
	/// The spreads of the 24 hourly values; `is_day` says which hours are between dawn and dusk.
	pub fn of_hours(hourly: &[(f32, bool)]) -> ForecastValue {
		let pick = |wanted: Option<bool>| -> Vec<f32> {
			hourly
				.iter()
				.filter(|(_, is_day)| wanted.is_none_or(|wanted| wanted == *is_day))
				.map(|(value, _)| *value)
				.collect()
		};
		ForecastValue {
			day: Spread::of(&pick(Some(true))),
			night: Spread::of(&pick(Some(false))),
			total: Spread::of(&pick(None)),
		}
	}
}
