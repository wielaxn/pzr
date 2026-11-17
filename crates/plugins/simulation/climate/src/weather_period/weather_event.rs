//! The events a weather period raises, queued for the loop to fire as Lua events (spec weather WP13).

/// Which period an event is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeriodRef {
	/// The world's own period (`getWeatherPeriod()`).
	Real,
	/// The dummy period of the forecast day this many days from today.
	Forecast(i32),
}

/// The kind of event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherEventKind {
	PeriodStart,
	PeriodStage,
	PeriodStop,
	PeriodComplete,
}

/// One queued event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherEvent {
	pub kind: WeatherEventKind,
	pub period: PeriodRef,
}
