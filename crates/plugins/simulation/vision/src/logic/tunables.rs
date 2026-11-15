//! The numbers of the vision rules, in one place (conventions, "Gameplay constants").
//!
//! None of them is read from a Lua table by the original, so they are engine constants (spec `spec/render/vision.md`); the
//! engine's own tuning settings may override a field later ([engine settings](../../../docs/design/engine-settings.md)), and
//! the parity harnesses always run [`VisionTunables::default`]. Each field names its spec rule and its evidence: `measured`
//! values were reproduced by oracle scenes, `unconfirmed` ones come from the spec's source reading only.

/// Every tunable of the vision rules. `Default` holds the vanilla values.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VisionTunables {
	pub cone: ConeTunables,
	pub circle: CircleTunables,
	pub look: LookTunables,
	pub server: ServerTunables,
}

/// How the flags are renewed and how old the view is that a renewal works from (`spec/render/vision-smooth.md` VS1, deviation D600).
#[derive(Debug, Clone, PartialEq)]
pub struct LookTunables {
	/// Seconds old the place, look vector and cone value are that a renewal of the flags is worked out from. Fitted: VS1 g (the measured age of the
	/// flags, 100 to 120 ms, minus half the period of the renewal; held out: the 30 updates a second run predicted 117 ms and measured 103 to 120).
	pub sight_age_seconds: f64,
	/// Renewals of the flags a second: the client option `lightFPS`. Measured at its default only (VS1 a).
	pub light_fps: f64,
}

impl Default for LookTunables {
	fn default() -> LookTunables {
		LookTunables {
			sight_age_seconds: 0.090,
			light_fps: 15.0,
		}
	}
}

impl LookTunables {
	/// Seconds between two renewals of the flags.
	pub fn refresh_period_seconds(&self) -> f64 {
		1.0 / self.light_fps
	}

	/// How many whole updates of `update_seconds` the view of a renewal is old (5 at 60 updates a second, 3 at 30).
	pub fn age_updates(
		&self,
		update_seconds: f64,
	) -> usize {
		(self.sight_age_seconds / update_seconds).round() as usize
	}
}

/// The view cone value (the "angle" the field of view is derived from) and how it moves (vision.md V16, V17, V26, V27).
#[derive(Debug, Clone, PartialEq)]
pub struct ConeTunables {
	/// Degrees on foot with nothing wrong. Measured: V15 (default scenes), V26.
	pub on_foot_degrees: f64,
	/// Degrees lost per unit of tiredness (the stat runs 0 to 1). Measured: V26 (0.25 to 0.75 give 126, 108, 90).
	pub tiredness_loss_per_unit: f64,
	/// Tiredness at which the extra loss below applies. Measured: V26 (1.0 gives 36).
	pub exhausted_at: f64,
	/// Degrees lost on top at that tiredness. Measured: V26.
	pub exhausted_extra_loss: f64,
	/// Degrees lost per unit of intoxication (0 to 100), when the drunk level is high enough. Measured: V26.
	pub intoxication_loss_per_unit: f64,
	/// Lowest drunk moodle level at which intoxication narrows the cone. Unconfirmed (V16).
	pub drunk_level_that_narrows: u8,
	/// The highest panic moodle level; only it narrows the cone. Measured: V26 (panic 100 gives 108, panic 50 leaves 144).
	pub panic_top_level: u8,
	/// Degrees lost at that panic level. Measured: V26.
	pub panic_loss: f64,
	/// Degrees lost at darkness term 1. Unconfirmed (V16, V28: the oracle's night never darkens the squares).
	pub darkness_loss: f64,
	/// Bounds of the value on foot before traits and worn gear. Unconfirmed (V16).
	pub on_foot_range: (f64, f64),
	/// Degrees gained per unit of daylight share with Eagle Eyed, and of night share with Night Vision. Measured: V26.
	pub trait_bonus: f64,
	/// Bounds of the final value. Unconfirmed (V16).
	pub final_range: (f64, f64),
	/// The value in a vehicle before the night share and the other terms. Unconfirmed (V16).
	pub vehicle_degrees: f64,
	/// Degrees a vehicle's view loses at night share 1. Unconfirmed (V16).
	pub vehicle_night_loss: f64,
	/// With the headlights on, the value in a vehicle is at least this. Unconfirmed (V16).
	pub vehicle_headlight_floor: f64,
	/// Share of the distance to its target that the cone value moves each update. Measured through the final cones: V17.
	pub value_smoothing: f64,
	/// The cone value stops moving once it is this close to its target, in degrees. V17.
	pub value_dead_band: f64,
	/// Share of the distance that the darkness term moves each update. V17.
	pub darkness_smoothing: f64,
	/// The darkness term stops moving once it is this close to its target. V17.
	pub darkness_dead_band: f64,
	/// A square is inside the cone when cos(angle) >= `cosine_offset` - value / `cosine_degrees_per_unit`. Measured: V27
	/// (fits all 18 brackets from 36 to 180 degrees; offset 1.0683 to 1.0693, slope 1/180).
	pub cosine_offset: f64,
	pub cosine_degrees_per_unit: f64,
}

impl Default for ConeTunables {
	fn default() -> ConeTunables {
		ConeTunables {
			on_foot_degrees: 144.0,
			tiredness_loss_per_unit: 72.0,
			exhausted_at: 1.0,
			exhausted_extra_loss: 36.0,
			intoxication_loss_per_unit: 0.36,
			drunk_level_that_narrows: 2,
			panic_top_level: 4,
			panic_loss: 36.0,
			darkness_loss: 126.0,
			on_foot_range: (18.0, 180.0),
			trait_bonus: 36.0,
			final_range: (18.0, 360.0),
			vehicle_degrees: 324.0,
			vehicle_night_loss: 540.0,
			vehicle_headlight_floor: 36.0,
			value_smoothing: 0.033,
			value_dead_band: 0.033,
			darkness_smoothing: 0.10,
			darkness_dead_band: 0.1,
			cosine_offset: 1.0688,
			cosine_degrees_per_unit: 180.0,
		}
	}
}

/// The near circle: squares this close are seen whatever the cone says (vision.md V18).
#[derive(Debug, Clone, PartialEq)]
pub struct CircleTunables {
	/// Squares, centre distance, for the default player. Measured: V15 (every square within 3.45 seen, none beyond 3.54).
	pub radius: f64,
	/// Squares lost per unit of tiredness. Unconfirmed (V18).
	pub tiredness_loss_per_unit: f64,
	/// Squares lost per unit of intoxication. Unconfirmed (V18).
	pub intoxication_loss_per_unit: f64,
	/// Squares gained with Keen Hearing. Unconfirmed (V18).
	pub keen_hearing_bonus: f64,
	/// Squares lost with Hard of Hearing. Unconfirmed (V18).
	pub hard_of_hearing_loss: f64,
	/// The radius of a Deaf player before the other terms. Unconfirmed (V18).
	pub deaf_radius: f64,
	/// The effective fatigue is this times the tiredness above `effective_fatigue_from`, and the radius is multiplied by one minus it.
	/// Measured: V18 (the 16 brackets from 0 to 1).
	pub effective_fatigue_slope: f64,
	/// The tiredness above which the effective fatigue grows. Measured: V18.
	pub effective_fatigue_from: f64,
	/// The worn hearing factor only shortens the part of the radius above this, and the radius never goes below it
	/// before tiredness. Unconfirmed (V18).
	pub floor: f64,
}

impl Default for CircleTunables {
	fn default() -> CircleTunables {
		CircleTunables {
			radius: 3.5,
			tiredness_loss_per_unit: 1.0,
			intoxication_loss_per_unit: 0.01,
			keen_hearing_bonus: 3.0,
			hard_of_hearing_loss: 1.0,
			deaf_radius: 2.0,
			effective_fatigue_slope: 2.5,
			effective_fatigue_from: 0.6,
			floor: 2.0,
		}
	}
}

/// What the dedicated server keeps per player (spec `spec/sim/vision.md` S2).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerTunables {
	/// Side of the block of squares round the player that the server keeps flags for. Source only (S2: the box that the
	/// oracle scene could ask for is 29, the 96 is not measured).
	pub block_side: i32,
}

impl Default for ServerTunables {
	fn default() -> ServerTunables {
		ServerTunables {
			block_side: 96,
		}
	}
}
