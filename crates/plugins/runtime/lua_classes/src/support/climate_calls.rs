//! The calls the Lua climate classes make on the world: the climate manager the world's scheduler holds, read and changed between ticks,
//! and the first update the game makes when its screen is entered (spec/sim/live-start.md LS18).

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

use pz_actors::headless::CharacterHost;
use pz_climate::types::climate_settings::ClimateSettings;
use pz_climate::{ClimateManager, WorldClock};
use pz_lua::Exception;

use super::host::Host;

/// What the Lua climate classes ask of a world.
pub trait ClimateCalls {
	fn climate(&self) -> RwLockReadGuard<'_, ClimateManager>;
	fn climate_mut(&mut self) -> RwLockWriteGuard<'_, ClimateManager>;
}

impl ClimateCalls for CharacterHost {
	fn climate(&self) -> RwLockReadGuard<'_, ClimateManager> {
		self.runner.resources.read::<ClimateManager>().expect("the climate manager")
	}

	fn climate_mut(&mut self) -> RwLockWriteGuard<'_, ClimateManager> {
		self.runner.resources.write::<ClimateManager>().expect("the climate manager")
	}
}

/// Updates the manager from the world's clock now (`ClimateManager.update`): it works when the game minute has changed. Answers whether it did.
pub fn update_from_clock(host: &Host) -> Result<bool, Exception> {
	let mut world = host.world_mut()?;
	let reading = {
		let clock: &WorldClock = &world.clock();
		clock.reading()
	};
	Ok(world.climate_mut().update(&reading))
}

/// The first update of the game's climate, when the game screen is entered: the sandbox's `Rain` and `Temperature` settings are read, then the
/// manager works for the first time (before this every channel reads 0).
pub fn first_update(host: &Host) -> Result<bool, Exception> {
	// The game screen is the client's: it has the weather shader, which changes the fog's desaturation, fog colour and light intensity (spec weather WP15, WP18).
	let settings = ClimateSettings {
		client_weather_shader: true,
		..ClimateSettings::from_options(&*host.options())
	};
	host.world_mut()?.climate_mut().set_settings(settings);
	update_from_clock(host)
}
