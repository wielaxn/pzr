//! The sky light a game's climate manager and clock give the pictures, hour by hour (spec lighting-sky LS11): the manager's ambient, night strength and
//! daylight strength of the start date at the hours the light probe held, made into the colour of an open square the way a played game's pictures are, are
//! the probe's sky light (the manager's values are the natural clear day; the probe's day had its own clouds, so the dawn and dusk rows have a tolerance).

use std::sync::{Arc, RwLock};

use pz_climate::ClimateManager;
use pz_climate::types::clock_reading::ClockReading;
use pz_core::CalendarDate;
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::areas_to_load;
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::lighting::sky::{climate_of, sky_light_of};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::{SceneFile, Shot};
use pz_render_shared::view::FrameMaker;
use pz_render_shared::weather::WeatherOptions;
use pz_render_shared::world::{
	ErosionSetup, ModelledSight, OpenDoors, WorldLoad, WorldSeed, open_world,
};

/// The start date of a new game (9 July 1993; the month and day count from 0).
const START_DATE: CalendarDate = CalendarDate {
	year: 1993,
	month: 6,
	day: 8,
};
/// The hour of the day the world's age counts from (age 0 is 07:00 of the first night).
const AGE_ZERO_HOUR: f64 = 7.0;
/// How far a dawn or dusk channel may lie from the probe's, in bytes: the probe's day had clouds the clear day does not (measured worst: 6 at 23:02, 2 at dawn).
const TWILIGHT_TOLERANCE: u8 = 8;

/// LS11's rows: the client hour and the sky light as the probe printed it (`0xRRGGBB`, red high).
const ROWS: [(f64, u32); 11] = [
	(0.0, 0x2f2f2f),
	(2.0, 0x2f2f2f),
	(4.0, 0x2f2f2f),
	(5.02, 0x545658),
	(5.52, 0x97a0a6),
	(6.02, 0xd8eaf6),
	(6.52, 0xffffff),
	(12.0, 0xffffff),
	(21.02, 0xffffff),
	(22.02, 0xffffff),
	(23.02, 0xabb0b4),
];

/// What a played game tells the picture of its sky at `hour`: the manager's light channels, with the colour, the desaturation and the moon of the
/// measured clear day (a bare manager has no season colours: the game's Lua sets them, and the live game's own colour is checked in `weather_live`).
fn live_climate_of(
	manager: &ClimateManager,
	hour: f64,
) -> LiveClimate {
	let rules = RenderRules {
		fixed_hour_hundredths: Some((hour * 100.0).round() as u16),
		..RenderRules::FAITHFUL
	};
	let day = climate_of(&shot(), &rules);
	LiveClimate {
		light_channels: manager.light_inputs(),
		desaturation: day.desaturation,
		global_light: [day.exterior.red, day.exterior.green, day.exterior.blue, day.exterior.alpha],
		moon: manager.moon_float(START_DATE),
		snow_target: None,
		weather_options: WeatherOptions::DEFAULT,
	}
}

fn shot() -> Shot {
	SceneFile::parse(r#"{"x": 1}"#, "t").unwrap().shots().remove(0)
}

/// The channels of the squares' sky light in the probe's integer order: blue, green, red (the sky light's red reaches the squares as blue, LS6).
fn sky_at(hour: f64) -> [u8; 3] {
	let mut manager = ClimateManager::from_seed(1);
	manager.update(&ClockReading {
		date: START_DATE,
		hour_of_day: hour,
		age_hours: hour - AGE_ZERO_HOUR,
	});
	assert!(manager.is_updated());
	let mut shot = shot();
	live_climate_of(&manager, hour).apply_to(&mut shot);
	let light = sky_light_of(&shot, &RenderRules::FAITHFUL);
	[light.blue, light.green, light.red]
}

fn bytes_of(packed: u32) -> [u8; 3] {
	[(packed >> 16) as u8, (packed >> 8) as u8, packed as u8]
}

#[test]
fn the_sky_of_each_probe_hour_is_the_probes() {
	let mut misses = Vec::new();
	for (hour, packed) in ROWS {
		let ours = sky_at(hour);
		let stock = bytes_of(packed);
		let is_twilight = (5.0..6.5).contains(&hour) || (22.5..24.0).contains(&hour);
		let tolerance = if is_twilight {
			TWILIGHT_TOLERANCE
		} else {
			0
		};
		let worst = ours.iter().zip(stock).map(|(got, want)| got.abs_diff(want)).max().unwrap();
		eprintln!("{hour:5.2}: ours {ours:02x?} stock {stock:02x?} (worst {worst})");
		if worst > tolerance {
			misses.push(format!("hour {hour}: ours {ours:02x?} against {stock:02x?}"));
		}
	}
	assert!(misses.is_empty(), "{misses:?}");
}

#[test]
fn the_start_square_gets_darker_from_dusk_to_midnight_and_lighter_from_dawn_to_noon() {
	let red = |hour: f64| sky_at(hour)[2];
	let dawn: Vec<u8> = [4.0, 5.0, 5.5, 6.0, 6.5].map(red).to_vec();
	assert!(dawn.windows(2).all(|pair| pair[0] <= pair[1]), "dawn gets lighter: {dawn:?}");
	let dusk: Vec<u8> = [21.0, 22.5, 23.0, 23.5, 24.0 - 0.01].map(red).to_vec();
	assert!(dusk.windows(2).all(|pair| pair[0] >= pair[1]), "dusk gets darker: {dusk:?}");
}

/// The hours of the picture test, and the ground grey the measured table gives each (LS11: 47 in the dark, full by day; the light of dawn and dusk lies
/// between and is checked only to be between).
const PICTURE_HOURS: [f64; 7] = [3.0, 6.0, 7.0, 9.0, 12.0, 18.0, 22.0];

/// The mean red of the lights of the sprites that are neither black (unseen) nor a lamp's glow, in a picture of the scene made with the climate of `hour`.
fn mean_light_at(
	maker: &mut FrameMaker,
	hour: f64,
) -> Option<f64> {
	let mut manager = ClimateManager::from_seed(1);
	manager.update(&ClockReading {
		date: START_DATE,
		hour_of_day: hour,
		age_hours: hour - AGE_ZERO_HOUR,
	});
	maker.set_live_climate(Some(live_climate_of(&manager, hour)));
	let install = oracle_install().ok()?;
	let path = repo_root().join("tools/oracle/screen_scenes/r_light_dark.json");
	let shot = SceneFile::from_path(&path).ok()?.shots().into_iter().next()?;
	let (x, y) = shot.settings.player_position();
	let camera = Camera::following(
		FollowedPosition {
			x,
			y,
			level: f64::from(shot.settings.z),
		},
		shot.settings.zoom,
		1280,
		720,
	);
	let map =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default()).ok()?;
	let map = Arc::new(RwLock::new(map));
	for area in areas_to_load(&shot, &camera) {
		map.write().expect("nothing else holds the world").ensure_area(area);
	}
	let world: SharedWorld = map;
	let (frame, _) = maker
		.make_for_shot(&shot, &camera, &world, &OpenDoors::new(), Arc::new(ModelledSight))
		.ok()?;
	let reds: Vec<f64> = frame
		.draws
		.iter()
		.filter(|draw| !draw.lamp_glow && !draw.quad.light.is_black())
		.map(|draw| f64::from(draw.quad.light.corners[0].red))
		.collect();
	Some(reds.iter().sum::<f64>() / reds.len() as f64)
}

#[test]
fn the_picture_of_the_start_square_changes_with_the_hour() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let mut maker = FrameMaker::open(&install);
	let means: Vec<(f64, f64)> = PICTURE_HOURS
		.iter()
		.map_while(|&hour| mean_light_at(&mut maker, hour).map(|mean| (hour, mean)))
		.collect();
	if means.len() < PICTURE_HOURS.len() {
		eprintln!("skipped: the scene or the world is not on this machine");
		return;
	}
	for (hour, mean) in &means {
		eprintln!("{hour:5.2}: mean light {mean:.1}");
	}
	let at = |hour: f64| means.iter().find(|(h, _)| *h == hour).expect("an hour of the test").1;
	assert!(at(3.0) < at(6.0) && at(6.0) < at(7.0), "dawn gets lighter");
	assert!(
		at(22.0) < at(18.0) || (at(22.0) - at(18.0)).abs() < 1.0,
		"dusk is not lighter than the evening"
	);
	assert!(at(3.0) < 0.5 * at(12.0), "the night is far darker than noon");
	assert!((at(9.0) - at(12.0)).abs() < 1.0, "the day is one light from 07:00 to 21:00");
}

