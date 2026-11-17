//! How much one update counts for: the frame-time multiplier (spec `time/frame-time-multiplier.md`, ledger
//! time.rates.001).
//!
//! The original scales each update by a number that says how long the update lasted against a 30 per second
//! update. The server smooths it, the client does not. Our tick is fixed, so in a normal run the interval of every
//! update is the nominal one and the multiplier is constant (3 on the server, 0.5 at 60 per second); a caller can
//! feed a longer interval to reproduce a stalled update. Wall-clock time is never read here: the interval is an
//! input.

use std::time::Duration;

use pz_core::TickRate;

use crate::logic::mode::SimMode;

/// The number of updates per second that a multiplier of 1 stands for (spec: "compared with a 30 per second update").
const REFERENCE_UPDATES_PER_SECOND: f64 = 30.0;
/// The raw multiplier is this much larger than the thirty-per-second form (spec, behaviour paragraph).
const RAW_PER_THIRTY_FPS: f64 = 1.6;
/// M1: the share of the gap between the true rate and the running rate that the server's running rate closes per update.
const SERVER_SMOOTHING_WEIGHT: f64 = 0.05;
/// M1: the running rate rises by at most this many updates per second per update (falls are not capped).
const SERVER_MAX_RISE_PER_UPDATE: f64 = 1.0;
/// M1: update intervals are measured in whole milliseconds; a measured zero counts as one.
const SHORTEST_MEASURED_INTERVAL_MS: u128 = 1;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;
/// The speed control's factor at normal speed.
const NORMAL_SPEED_FACTOR: f64 = 1.0;

/// The multiplier of one update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTimeMultiplier {
	thirty_fps: f64,
}

impl FrameTimeMultiplier {
	/// A multiplier given in the thirty-per-second form (`getThirtyFPSMultiplier`).
	pub fn from_thirty_fps(multiplier: f64) -> FrameTimeMultiplier {
		FrameTimeMultiplier {
			thirty_fps: multiplier,
		}
	}

	/// The multiplier of an update that took `seconds`, with no smoothing (M3, the client).
	pub fn of_update_lasting(seconds: f64) -> FrameTimeMultiplier {
		FrameTimeMultiplier::from_thirty_fps(REFERENCE_UPDATES_PER_SECOND * seconds)
	}

	/// The thirty-per-second form (`getThirtyFPSMultiplier`).
	pub fn thirty_fps(self) -> f64 {
		self.thirty_fps
	}

	/// The raw form (`getMultiplier`) that the body rates and the game clock use (M5, body-skills B0).
	pub fn raw(self) -> f64 {
		self.thirty_fps * RAW_PER_THIRTY_FPS
	}
}

/// M1: the server's running update rate, which follows the true rate slowly and rises by at most one per update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmoothedUpdateRate {
	updates_per_second: f64,
}

impl SmoothedUpdateRate {
	/// A running rate that starts at `updates_per_second` (M2: the first updates are not specified, so a run may
	/// begin at the steady value).
	pub fn starting_at(updates_per_second: f64) -> SmoothedUpdateRate {
		SmoothedUpdateRate {
			updates_per_second,
		}
	}

	/// M1: takes in an update that came `interval` after the end of the previous one and returns the multiplier.
	pub fn after_update(
		&mut self,
		interval: Duration,
	) -> FrameTimeMultiplier {
		let measured_ms = interval.as_millis().max(SHORTEST_MEASURED_INTERVAL_MS);
		let true_rate = MILLISECONDS_PER_SECOND / measured_ms as f64;
		let step = ((true_rate - self.updates_per_second) * SERVER_SMOOTHING_WEIGHT)
			.min(SERVER_MAX_RISE_PER_UPDATE);
		self.updates_per_second += step;
		FrameTimeMultiplier::from_thirty_fps(REFERENCE_UPDATES_PER_SECOND / self.updates_per_second)
	}
}

/// Which way a world works out the multiplier of each update.
#[derive(Debug, Clone, Copy)]
enum Pacing {
	/// A dedicated server: smoothed (M1).
	Smoothed(SmoothedUpdateRate),
	/// A client or a solo game: the time the update took (M3).
	AsMeasured,
}

/// The multiplier of the update that is about to run, and how the next one is worked out.
#[derive(Debug, Clone, Copy)]
pub struct UpdatePacing {
	pacing: Pacing,
	nominal_interval: Duration,
	current: FrameTimeMultiplier,
	fixed_raw: Option<f64>,
	/// What the speed control scales every update by: 1 at normal speed, 5, 20 or 40 at the faster ones (LS24).
	speed_factor: f64,
}

impl UpdatePacing {
	/// The pacing of a world in `mode` stepping at `rate`, starting at the steady multiplier.
	pub fn new(
		mode: SimMode,
		rate: TickRate,
	) -> UpdatePacing {
		let nominal_interval = Duration::from_secs_f64(rate.seconds_per_tick());
		let (pacing, current) = match mode {
			SimMode::Server => {
				let steady = SmoothedUpdateRate::starting_at(f64::from(rate.per_second()));
				let multiplier = FrameTimeMultiplier::from_thirty_fps(
					REFERENCE_UPDATES_PER_SECOND / f64::from(rate.per_second()),
				);
				(Pacing::Smoothed(steady), multiplier)
			}
			SimMode::Client | SimMode::Solo => (
				Pacing::AsMeasured,
				FrameTimeMultiplier::of_update_lasting(rate.seconds_per_tick()),
			),
		};
		UpdatePacing {
			pacing,
			nominal_interval,
			current,
			fixed_raw: None,
			speed_factor: NORMAL_SPEED_FACTOR,
		}
	}

	/// How long a tick takes at the world's rate.
	pub fn nominal_interval(&self) -> Duration {
		self.nominal_interval
	}

	/// The raw multiplier of the update about to run: the fixed value if one was set, else the worked-out one, times the speed control's factor.
	pub fn raw(&self) -> f64 {
		self.fixed_raw.unwrap_or_else(|| self.current.raw()) * self.speed_factor
	}

	/// The thirty-per-second form of the multiplier about to run (`getThirtyFPSMultiplier`), times the speed control's factor.
	pub fn thirty_fps(&self) -> f64 {
		self.fixed_raw.map_or_else(|| self.current.thirty_fps(), |raw| raw / RAW_PER_THIRTY_FPS)
			* self.speed_factor
	}

	/// Sets the factor the speed control scales every update by (1, 5, 20 or 40; spec live-start LS24). The clock and every rate rule that reads
	/// [`UpdatePacing::raw`] follow it.
	pub fn set_speed_factor(
		&mut self,
		factor: f64,
	) {
		self.speed_factor = factor;
	}

	/// The factor the speed control scales every update by now.
	pub fn speed_factor(&self) -> f64 {
		self.speed_factor
	}

	/// Makes every update use this raw multiplier (what a scenario's `setup.multiplier` does), or goes back to
	/// the worked-out one with `None`.
	pub fn fix_raw(
		&mut self,
		raw: Option<f64>,
	) {
		self.fixed_raw = raw;
	}

	/// Takes in the interval since the end of the previous update and works out this update's multiplier.
	pub fn observe_interval(
		&mut self,
		interval: Duration,
	) {
		self.current = match &mut self.pacing {
			Pacing::Smoothed(rate) => rate.after_update(interval),
			Pacing::AsMeasured => FrameTimeMultiplier::of_update_lasting(interval.as_secs_f64()),
		};
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::{CLIENT_TICK_RATE, SERVER_TICK_RATE};

	const STALL: Duration = Duration::from_millis(1001);
	const SERVER_INTERVAL: Duration = Duration::from_millis(100);

	#[test]
	fn a_steady_server_has_the_multiplier_3_and_a_steady_client_0_5() {
		let mut server = UpdatePacing::new(SimMode::Server, SERVER_TICK_RATE);
		let mut client = UpdatePacing::new(SimMode::Client, CLIENT_TICK_RATE);
		for _ in 0..50 {
			server.observe_interval(server.nominal_interval());
			client.observe_interval(client.nominal_interval());
		}
		assert!((server.current.thirty_fps() - 3.0).abs() < 1e-9);
		assert!((client.current.thirty_fps() - 0.5).abs() < 1e-3);
	}

	#[test]
	fn the_raw_multiplier_is_1_6_times_the_thirty_per_second_one() {
		let steady = UpdatePacing::new(SimMode::Server, SERVER_TICK_RATE);
		assert!((steady.raw() - 4.8).abs() < 1e-9);
	}

	#[test]
	fn a_lasting_slowdown_gives_30_times_the_update_time() {
		// spec M1: 4.500 at 150 ms per update, 9.000 at 300 ms
		for (interval_ms, expected) in [(150, 4.5), (300, 9.0)] {
			let mut pacing = UpdatePacing::new(SimMode::Server, SERVER_TICK_RATE);
			for _ in 0..600 {
				pacing.observe_interval(Duration::from_millis(interval_ms));
			}
			assert!((pacing.current.thirty_fps() - expected).abs() < 0.01);
		}
	}

	#[test]
	fn one_long_stall_moves_the_server_multiplier_only_a_little_and_then_it_recovers() {
		// spec M1: after a single 1,001 ms update the readings were 3.1437, then 2.8455 (the next cycle is short, so
		// the running rate rises by exactly 1), then 2.8555, 2.8637, 2.873 (the 5 percent decay back toward 10)
		const SHORT_CYCLE: Duration = Duration::from_millis(5);
		let mut rate = SmoothedUpdateRate::starting_at(10.0);
		let intervals = [STALL, SHORT_CYCLE, SERVER_INTERVAL, SERVER_INTERVAL, SERVER_INTERVAL];
		let readings: Vec<f64> = intervals
			.into_iter()
			.map(|interval| rate.after_update(interval).thirty_fps())
			.collect();
		assert!((readings[0] - 3.1437).abs() < 0.01, "{readings:?}");
		assert!((readings[1] - 2.8455).abs() < 0.01, "{readings:?}");
		assert!(
			readings[1] < readings[2] && readings[2] < readings[3] && readings[3] < readings[4]
		);
	}

	#[test]
	fn the_client_multiplier_follows_the_frame_time_without_smoothing() {
		// spec M3: 0.5 at 60 frames per second, 1.25 at 24, 0.208 at 144
		for (frames_per_second, expected) in [(60.0, 0.5), (24.0, 1.25), (144.0, 0.2083)] {
			let multiplier = FrameTimeMultiplier::of_update_lasting(1.0 / frames_per_second);
			assert!((multiplier.thirty_fps() - expected).abs() < 1e-3);
		}
	}

	#[test]
	fn the_speed_factor_scales_the_raw_multiplier_of_every_update() {
		let mut pacing = UpdatePacing::new(SimMode::Solo, CLIENT_TICK_RATE);
		let normal = pacing.raw();
		pacing.set_speed_factor(20.0);
		assert!((pacing.raw() - 20.0 * normal).abs() < 1e-9);
		pacing.fix_raw(Some(0.8));
		assert!((pacing.raw() - 16.0).abs() < 1e-9);
	}

	#[test]
	fn a_fixed_raw_multiplier_wins_until_it_is_cleared() {
		let mut pacing = UpdatePacing::new(SimMode::Server, SERVER_TICK_RATE);
		pacing.fix_raw(Some(4.5));
		pacing.observe_interval(STALL);
		assert_eq!(pacing.raw(), 4.5);
		pacing.fix_raw(None);
		assert_ne!(pacing.raw(), 4.5);
	}
}
