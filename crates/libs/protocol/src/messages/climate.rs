//! The climate manager packet (id 191): the full climate state, the weather period, thunder, and the admin variable
//! exchange (spec sync-world W3.3, W3.5; packets-first-set P2.13).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Climate float values in the full state (desaturation to humidity).
pub const CLIMATE_FLOATS: usize = 13;
/// Climate colour values in the full state (global light, new fog colour).
pub const CLIMATE_COLORS: usize = 2;
/// Climate boolean values in the full state (is snow).
pub const CLIMATE_BOOLS: usize = 1;
/// Numbers in one colour: interior r g b a, exterior r g b a.
pub const COLOR_NUMBERS: usize = 8;

const KIND_FULL_STATE: u8 = 0;
const KIND_WEATHER_PERIOD: u8 = 1;
const KIND_THUNDER: u8 = 2;
const KIND_NOTHING: u8 = 3;
const KIND_ADMIN_VARIABLES: u8 = 4;
const KIND_ADMIN_REQUEST: u8 = 5;
const KIND_ADMIN_SET: u8 = 6;
const KIND_WEATHER_COMMAND: u8 = 7;

/// A colour value: two sets of red, green, blue, alpha.
pub type ClimateColor = [f32; COLOR_NUMBERS];

fn read_color(r: &mut Reader) -> Result<ClimateColor> {
	let mut color = [0.0; COLOR_NUMBERS];
	for number in &mut color {
		*number = r.f32()?;
	}
	Ok(color)
}

fn write_color(w: &mut Writer, color: &ClimateColor) {
	for &number in color {
		w.f32(number);
	}
}

/// The weather period block: whether a period runs, and its numbers when it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherPeriod {
	/// Whether a period runs.
	pub running: Flag,
	/// The period, present when `running` is set.
	pub period: Option<PeriodNumbers>,
}

/// The numbers of a running weather period.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeriodNumbers {
	/// Thunder in the period.
	pub thunder: Flag,
	/// Tropical storm.
	pub tropical: Flag,
	/// Blizzard.
	pub blizzard: Flag,
	/// Strength.
	pub strength: f32,
	/// Duration.
	pub duration: f64,
	/// Total.
	pub total: f32,
	/// Stage.
	pub stage: f32,
}

impl WeatherPeriod {
	fn read(r: &mut Reader) -> Result<Self> {
		let running = r.flag()?;
		let period = if running.is_set() {
			Some(PeriodNumbers {
				thunder: r.flag()?,
				tropical: r.flag()?,
				blizzard: r.flag()?,
				strength: r.f32()?,
				duration: r.f64()?,
				total: r.f32()?,
				stage: r.f32()?,
			})
		} else {
			None
		};
		Ok(Self { running, period })
	}

	fn write(&self, w: &mut Writer) {
		w.flag(self.running);
		let Some(period) = &self.period else { return };
		w.flag(period.thunder);
		w.flag(period.tropical);
		w.flag(period.blizzard);
		w.f32(period.strength);
		w.f64(period.duration);
		w.f32(period.total);
		w.f32(period.stage);
	}
}

/// The full climate state (kind 0, server to client).
#[derive(Debug, Clone, PartialEq)]
pub struct ClimateState {
	/// The climate floats, in the order of the spec.
	pub floats: [f32; CLIMATE_FLOATS],
	/// The climate colours.
	pub colors: [ClimateColor; CLIMATE_COLORS],
	/// The climate booleans.
	pub bools: [Flag; CLIMATE_BOOLS],
	/// Air mass.
	pub air_mass: f32,
	/// Daily air mass.
	pub air_mass_daily: f32,
	/// Air-mass temperature.
	pub air_mass_temperature: f32,
	/// Snow fraction now.
	pub snow_fraction: f32,
	/// Snow strength.
	pub snow_strength: f32,
	/// Wind power.
	pub wind_power: f32,
	/// Whether the day does fog.
	pub day_does_fog: Flag,
	/// Day fog strength.
	pub day_fog_strength: f32,
	/// Whether winter sprites can be used.
	pub can_do_winter_sprites: Flag,
	/// The weather period.
	pub period: WeatherPeriod,
}

impl ClimateState {
	fn read(r: &mut Reader) -> Result<Self> {
		let mut floats = [0.0; CLIMATE_FLOATS];
		for value in &mut floats {
			*value = r.f32()?;
		}
		let mut colors = [[0.0; COLOR_NUMBERS]; CLIMATE_COLORS];
		for color in &mut colors {
			*color = read_color(r)?;
		}
		let mut bools = [Flag::default(); CLIMATE_BOOLS];
		for value in &mut bools {
			*value = r.flag()?;
		}
		Ok(Self {
			floats,
			colors,
			bools,
			air_mass: r.f32()?,
			air_mass_daily: r.f32()?,
			air_mass_temperature: r.f32()?,
			snow_fraction: r.f32()?,
			snow_strength: r.f32()?,
			wind_power: r.f32()?,
			day_does_fog: r.flag()?,
			day_fog_strength: r.f32()?,
			can_do_winter_sprites: r.flag()?,
			period: WeatherPeriod::read(r)?,
		})
	}

	fn write(&self, w: &mut Writer) {
		for &value in &self.floats {
			w.f32(value);
		}
		for color in &self.colors {
			write_color(w, color);
		}
		for &value in &self.bools {
			w.flag(value);
		}
		for value in [
			self.air_mass,
			self.air_mass_daily,
			self.air_mass_temperature,
			self.snow_fraction,
			self.snow_strength,
			self.wind_power,
		] {
			w.f32(value);
		}
		w.flag(self.day_does_fog);
		w.f32(self.day_fog_strength);
		w.flag(self.can_do_winter_sprites);
		self.period.write(w);
	}
}

/// A thunder event (kind 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThunderEvent {
	/// Tile x.
	pub x: i32,
	/// Tile y.
	pub y: i32,
	/// A strike.
	pub strike: Flag,
	/// Lightning.
	pub lightning: Flag,
	/// Rumble.
	pub rumble: Flag,
}

/// The admin variables (kinds 4 and 6): each value with its override flag.
#[derive(Debug, Clone, PartialEq)]
pub struct AdminVariables {
	/// Override flag and value of each climate float.
	pub floats: [(Flag, f32); CLIMATE_FLOATS],
	/// Override flag and value of each climate colour.
	pub colors: [(Flag, ClimateColor); CLIMATE_COLORS],
	/// Override flag and value of each climate boolean.
	pub bools: [(Flag, Flag); CLIMATE_BOOLS],
}

impl AdminVariables {
	fn read(r: &mut Reader) -> Result<Self> {
		let mut floats = [(Flag::default(), 0.0); CLIMATE_FLOATS];
		for entry in &mut floats {
			*entry = (r.flag()?, r.f32()?);
		}
		let mut colors = [(Flag::default(), [0.0; COLOR_NUMBERS]); CLIMATE_COLORS];
		for entry in &mut colors {
			*entry = (r.flag()?, read_color(r)?);
		}
		let mut bools = [(Flag::default(), Flag::default()); CLIMATE_BOOLS];
		for entry in &mut bools {
			*entry = (r.flag()?, r.flag()?);
		}
		Ok(Self {
			floats,
			colors,
			bools,
		})
	}

	fn write(&self, w: &mut Writer) {
		for &(overridden, value) in &self.floats {
			w.flag(overridden);
			w.f32(value);
		}
		for (overridden, color) in &self.colors {
			w.flag(*overridden);
			write_color(w, color);
		}
		for &(overridden, value) in &self.bools {
			w.flag(overridden);
			w.flag(value);
		}
	}
}

/// A weather command from an administrator (kind 7, client to server).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherCommand {
	/// Stop the weather.
	pub stop: Flag,
	/// Trigger a period.
	pub trigger: Flag,
	/// Generate a period.
	pub generate: Flag,
	/// Duration.
	pub duration: f32,
	/// Storm.
	pub storm: Flag,
	/// Tropical storm.
	pub tropical: Flag,
	/// Blizzard.
	pub blizzard: Flag,
	/// Strength.
	pub strength: f32,
	/// Front.
	pub front: i32,
}

/// The climate manager packet, by its kind byte.
#[derive(Debug, Clone, PartialEq)]
pub enum ClimateManager {
	/// Kind 0, server to client.
	FullState(Box<ClimateState>),
	/// Kind 1: the weather period block alone.
	WeatherPeriod(WeatherPeriod),
	/// Kind 2.
	Thunder(ThunderEvent),
	/// Kind 3: nothing follows.
	Nothing,
	/// Kind 4, server to client.
	AdminVariables(Box<AdminVariables>),
	/// Kind 5, client to server: the value of the request byte.
	AdminRequest(u8),
	/// Kind 6, client to server.
	AdminSet(Box<AdminVariables>),
	/// Kind 7, client to server.
	WeatherCommand(WeatherCommand),
}

impl ClimateManager {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let kind = r.u8()?;
		Ok(match kind {
			KIND_FULL_STATE => Self::FullState(Box::new(ClimateState::read(r)?)),
			KIND_WEATHER_PERIOD => Self::WeatherPeriod(WeatherPeriod::read(r)?),
			KIND_THUNDER => Self::Thunder(ThunderEvent {
				x: r.i32()?,
				y: r.i32()?,
				strike: r.flag()?,
				lightning: r.flag()?,
				rumble: r.flag()?,
			}),
			KIND_NOTHING => Self::Nothing,
			KIND_ADMIN_VARIABLES => Self::AdminVariables(Box::new(AdminVariables::read(r)?)),
			KIND_ADMIN_REQUEST => Self::AdminRequest(r.u8()?),
			KIND_ADMIN_SET => Self::AdminSet(Box::new(AdminVariables::read(r)?)),
			KIND_WEATHER_COMMAND => Self::WeatherCommand(WeatherCommand {
				stop: r.flag()?,
				trigger: r.flag()?,
				generate: r.flag()?,
				duration: r.f32()?,
				storm: r.flag()?,
				tropical: r.flag()?,
				blizzard: r.flag()?,
				strength: r.f32()?,
				front: r.i32()?,
			}),
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "climate kind",
					value: u32::from(other),
				});
			}
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		match self {
			Self::FullState(state) => {
				w.u8(KIND_FULL_STATE);
				state.write(w);
			}
			Self::WeatherPeriod(period) => {
				w.u8(KIND_WEATHER_PERIOD);
				period.write(w);
			}
			Self::Thunder(event) => {
				w.u8(KIND_THUNDER);
				w.i32(event.x);
				w.i32(event.y);
				w.flag(event.strike);
				w.flag(event.lightning);
				w.flag(event.rumble);
			}
			Self::Nothing => w.u8(KIND_NOTHING),
			Self::AdminVariables(variables) => {
				w.u8(KIND_ADMIN_VARIABLES);
				variables.write(w);
			}
			Self::AdminRequest(value) => {
				w.u8(KIND_ADMIN_REQUEST);
				w.u8(*value);
			}
			Self::AdminSet(variables) => {
				w.u8(KIND_ADMIN_SET);
				variables.write(w);
			}
			Self::WeatherCommand(command) => {
				w.u8(KIND_WEATHER_COMMAND);
				for flag in [command.stop, command.trigger, command.generate] {
					w.flag(flag);
				}
				w.f32(command.duration);
				for flag in [command.storm, command.tropical, command.blizzard] {
					w.flag(flag);
				}
				w.f32(command.strength);
				w.i32(command.front);
			}
		}
	}
}
