//! Every number the zombie rules use, in one place, with its unit and where it comes from.
//!
//! The vanilla values are `Default`. None of these is known to come from a Lua table; they are engine constants measured by
//! the client oracle, so they are candidates for the engine's own tuning settings (`docs/design/engine-settings.md`). The
//! parity harnesses always run the defaults.

/// Walking speeds in squares per second, by kind and walk type (spec `sim/client-rates.md` Z1, ledger `sim.zombies.speed.002`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedTunables {
	/// Sprinters, whatever their walk type (3.627 to 3.631 measured).
	pub sprinter: f64,
	/// Fast shamblers by walk type 1, 3, 4 and 5. Walk type 2 did not occur in the oracle, so it has no speed and is never drawn.
	pub fast_by_walk_type: [(u8, f64); 4],
	/// Shamblers by walk type `slow1`, `slow2` and `slow3` (the middle of 0.634 to 0.644 for `slow2`).
	pub shambler_by_walk_type: [f64; 3],
	/// Crawlers, whatever their walk type (0.670 to 0.677).
	pub crawler: f64,
}

impl Default for SpeedTunables {
	fn default() -> Self {
		SpeedTunables {
			sprinter: 3.63,
			fast_by_walk_type: [(1, 1.217), (3, 1.269), (4, 1.428), (5, 1.459)],
			shambler_by_walk_type: [0.469, 0.639, 0.425],
			crawler: 0.675,
		}
	}
}

/// How a sound is worth something to a zombie (spec `sim/noise-hearing.md` N3, N4, N8).
#[derive(Debug, Clone, PartialEq)]
pub struct HearingTunables {
	/// The factor on a sound's radius for the zombie's hearing statistic 1, 2 and 3 (N3, oracle, exact).
	pub radius_multiplier_by_stat: [f64; 3],
	/// The factor on the squared distance when the sound and the zombie are in different rooms (N4, 1.2).
	pub other_room_factor: f64,
	/// A further factor when exactly one of them is in a room (N4, 1.4; together 1.68 with the other-room factor).
	pub room_to_outdoors_factor: f64,
	/// Squares of distance that one level of difference counts for (N4, 3.000 in 366 values).
	pub tiles_per_level: f64,
	/// How far from the sound the zombie aims, per square of its own Manhattan distance, with a clear line (N8, source only: 1 / 2.5).
	pub aim_spread_per_square: f64,
	/// The spot's spread when the line to the sound is blocked, for the hearing statistic 1, 2 and 3 (N8/B7: 2 less, 2, 2 more).
	pub blocked_spread_by_stat: [i32; 3],
	/// The smallest and largest spread when the line is blocked (B7 source only: 2 to 10).
	pub blocked_spread_range: (i32, i32),
}

impl Default for HearingTunables {
	fn default() -> Self {
		HearingTunables {
			radius_multiplier_by_stat: [3.0, 1.0, 0.45],
			other_room_factor: 1.2,
			room_to_outdoors_factor: 1.4,
			tiles_per_level: 3.0,
			aim_spread_per_square: 1.0 / 2.5,
			blocked_spread_by_stat: [0, 2, 4],
			blocked_spread_range: (2, 10),
		}
	}
}

/// The timing of a zombie's reaction to a sound, as the deciles of 181 reactions in the oracle (N6). A draw picks a point
/// between two neighbouring deciles.
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionTunables {
	/// Seconds from the sound until the zombie leaves the idle state and begins the alerted turn (0 to 0.8, median 0.5).
	pub leave_idle_deciles_s: [f64; 11],
	/// Seconds the alerted turn lasts before the zombie walks (2.1 to 3.75, median 2.65).
	pub turn_duration_deciles_s: [f64; 11],
}

impl Default for ReactionTunables {
	fn default() -> Self {
		ReactionTunables {
			leave_idle_deciles_s: [0.0, 0.35, 0.35, 0.45, 0.5, 0.55, 0.55, 0.65, 0.7, 0.75, 0.8],
			turn_duration_deciles_s: [2.1, 2.15, 2.15, 2.4, 2.4, 2.65, 2.9, 2.95, 3.2, 3.5, 3.75],
		}
	}
}

/// What a zombie sees (spec `sim/client-rates.md` Z7, S1 to S8; ledger `sim.zombies.senses.002`).
#[derive(Debug, Clone, PartialEq)]
pub struct SightTunables {
	/// The half angle of the cone in front of the zombie, in degrees. Measured: every zombie at 110 degrees off notices, almost none at
	/// 120 (S6); 115 is the middle of the interval.
	pub cone_half_angle_degrees: f64,
	/// For the sight statistic 1 (eagle), 2 (normal) and 3 (poor): the share of zombies in the cone that notice a standing player,
	/// at distances in squares, as points of a line (S2, S8). Nearer than the first point the share is the first value; beyond the last,
	/// the last value. A zombie keeps its own roll, so it notices when the roll is under the share at its distance.
	pub notice_share_by_stat: [Vec<(f64, f64)>; 3],
	/// For the sight statistic 1, 2 and 3: the farthest distance in squares at which a zombie in the cone notices a standing player in noon light, or
	/// `None` where no cut-off was measured. ZC-RUN-3b (option 1 noticed at 12 and 16, never at 20 to 32; option 3 at 3 to 8, never at 10 and 12, 4 of 4 batches
	/// each, the same in rain and fog): the source's 20 and 10 were too far, and rain and fog change nothing. The true cut-off lies in the gap, so the last
	/// distance that noticed is used.
	// pzr:dev D1533 a zombie in the cone never notices a player beyond 16 squares at sight statistic 1 and 8 at statistic 3, the last distances the stock noticed at; the true cut-offs lie between 16 and 20 and between 8 and 10, and statistic 2 has none measured
	pub notice_cutoff_by_stat: [Option<f64>; 3],
	/// The share of zombies that notice a player outside the cone, whatever the distance up to `outside_cone_range` (S1: about 11 percent
	/// of 80 zombies facing 120 or 180 degrees away, with no distance law; the spec does not say what it is). Each zombie has its own roll.
	pub outside_cone_share: f64,
	/// The farthest distance at which a zombie notices a player outside the cone (S1: some at 22 squares, none of 20 at 30).
	pub outside_cone_range: f64,
}

impl Default for SightTunables {
	fn default() -> Self {
		SightTunables {
			cone_half_angle_degrees: 115.0,
			notice_share_by_stat: [
				// eagle: 18 of 20 at 10, 13 of 20 at 15, 3 of 20 at 22 and at 30; nothing beyond about 35 (B7, unconfirmed)
				vec![
					(6.0, 1.0),
					(10.0, 0.9),
					(15.0, 0.65),
					(22.0, 0.15),
					(30.0, 0.15),
					(35.0, 0.0),
				],
				// normal: 20 of 20 up to 10, 5 of 20 at 15, 1 of 20 at 22, 0 of 20 at 30
				// (174 of 180 in the cone within 10 squares for the cells of S1 and S6: not every zombie, 0.967)
				vec![(10.0, 0.967), (15.0, 0.25), (22.0, 0.05), (30.0, 0.0)],
				// poor: 20 of 20 up to 6, 1 of 20 at 10, 0 of 20 at 15
				vec![(6.0, 1.0), (10.0, 0.05), (15.0, 0.0)],
			],
			notice_cutoff_by_stat: [Some(16.0), None, Some(8.0)],
			outside_cone_share: 0.11,
			outside_cone_range: 22.0,
		}
	}
}

/// How a zombie follows a route and what it does at the things on it (spec `sim/navigation.md` N16 to N22).
#[derive(Debug, Clone, PartialEq)]
pub struct FollowTunables {
	/// A target farther than this many squares is dropped (N21: kept to 16.9, gone at 17.8; the middle).
	pub lose_target_distance: f64,
	/// Seconds between two requests when there is no route (N20: about 1.45).
	pub no_route_retry_s: f64,
	/// Seconds of that period spent in the path-find state (N20: 0.52, then idle for 0.4 to 1.07).
	pub no_route_pathfind_s: f64,
	/// Seconds between two looks at a closed door that blocks the way (N17: it stands idle at the door; no period was measured, the
	/// no-route period is reused).
	pub door_recheck_s: f64,
	/// Seconds a zombie climbs through an open, broken or smashed window (N18: 3.9 to 4.0, open 4.0).
	pub window_climb_s: f64,
	/// Seconds a zombie hops a low fence (N19: 4.33 and 4.37).
	pub fence_hop_s: f64,
	/// Seconds between two hits on a closed window (N18: 17 hits in 40.1 to 42.0 s).
	pub window_hit_period_s: f64,
	/// The health of a window's glass (zombie-behaviour B5: 50).
	pub window_glass_health: i32,
	/// The noise one hit on a window makes: radius and volume (noise-hearing N10, source only for windows: 20 and 20).
	pub window_hit_noise: (u32, u32),
}

impl Default for FollowTunables {
	fn default() -> Self {
		FollowTunables {
			lose_target_distance: 17.35,
			no_route_retry_s: 1.45,
			no_route_pathfind_s: 0.52,
			door_recheck_s: 1.45,
			window_climb_s: 4.0,
			fence_hop_s: 4.33,
			window_hit_period_s: 2.4,
			window_glass_health: 50,
			window_hit_noise: (20, 20),
		}
	}
}

/// How an idle zombie wanders (spec `sim/zombie-catalogue.md` ZC21; ledger `zombie.state.wander.001`). Every number here is source only: the
/// run that would confirm them (ZC-RUN-3) has not been made.
#[derive(Debug, Clone, PartialEq)]
pub struct WanderTunables {
	/// The shortest and longest wait between two wanders, in units (ZC21: 400 to 1,000).
	pub interval_units: (u32, u32),
	/// How much longer the wait is when it is not raining (ZC21: 1.5 times).
	pub dry_weather_factor: f64,
	/// Seconds in one unit of the timers (the catalogue: the update at 30 per second).
	pub unit_seconds: f64,
	/// How many squares west and north of its own the zombie may pick (ZC21: 4).
	pub reach_west_north: i32,
	/// How many squares east and south of its own the zombie may pick (ZC21: 3).
	pub reach_east_south: i32,
}

impl Default for WanderTunables {
	fn default() -> Self {
		WanderTunables {
			interval_units: (400, 1000),
			dry_weather_factor: 1.5,
			unit_seconds: 1.0 / 30.0,
			reach_west_north: 4,
			reach_east_south: 3,
		}
	}
}

/// All the zombie numbers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ZombieTunables {
	/// Walking speeds.
	pub speeds: SpeedTunables,
	/// The worth of a sound.
	pub hearing: HearingTunables,
	/// The timing of a reaction to a sound.
	pub reaction: ReactionTunables,
	/// Sight.
	pub sight: SightTunables,
	/// Following a route.
	pub follow: FollowTunables,
	/// Wandering.
	pub wander: WanderTunables,
}
