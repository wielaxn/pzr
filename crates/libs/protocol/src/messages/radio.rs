//! Radio packets: the server's radio data (id 294), device state changes (id 295) and the routing data (id 297)
//! (spec sync-world, radio).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Radio numbers per radio in a routing packet: frequency, distance, x, y.
const NUMBERS_PER_RADIO: usize = 4;

/// A radio channel: frequency and name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioChannel {
	/// Frequency.
	pub frequency: i32,
	/// Name.
	pub name: String,
}

/// A category of radio channels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioCategory {
	/// Category name.
	pub name: String,
	/// Its channels.
	pub channels: Vec<RadioChannel>,
}

/// The radio data the server sends (id 294, server to client): categories, then the post-radio-silence flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioServerData {
	/// The categories.
	pub categories: Vec<RadioCategory>,
	/// Post radio silence.
	pub silence: Flag,
}

impl RadioServerData {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let count = r.count_i32()?;
		let categories = r.list(count, |r| {
			let name = r.string()?;
			let count = r.count_i32()?;
			let channels = r.list(count, |r| {
				Ok(RadioChannel {
					frequency: r.i32()?,
					name: r.string()?,
				})
			})?;
			Ok(RadioCategory { name, channels })
		})?;
		Ok(Self {
			categories,
			silence: r.flag()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.count_i32(self.categories.len(), "radio categories");
		for category in &self.categories {
			w.string(&category.name);
			w.count_i32(category.channels.len(), "radio channels");
			for channel in &category.channels {
				w.i32(channel.frequency);
				w.string(&channel.name);
			}
		}
		w.flag(self.silence);
	}
}

/// Where a radio device is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadioDeviceAddress {
	/// A radio in a character's hands or inventory.
	Inventory {
		/// The player: a slot from a client, an online id from the server.
		player: i16,
		/// Hand: 1 primary, 2 secondary, 0 other.
		hand: u8,
		/// Item id, when the hand is 0.
		item: Option<i32>,
	},
	/// A radio standing in the world.
	World {
		/// Tile x.
		x: i32,
		/// Tile y.
		y: i32,
		/// Level.
		z: i32,
		/// Object index.
		index: i32,
	},
	/// A radio in a vehicle part.
	Vehicle {
		/// Vehicle id.
		vehicle: i16,
		/// Part index.
		part: i16,
	},
}

/// What changed on a radio device.
#[derive(Debug, Clone, PartialEq)]
pub enum RadioDeviceState {
	/// State 0: on or off.
	Power(Flag),
	/// State 1: the channel.
	Channel(i32),
	/// State 2: battery.
	Battery {
		/// Has a battery.
		has_battery: Flag,
		/// Power left.
		power: f32,
	},
	/// State 3 or 4: a number (volume, microphone); the state id says which.
	Number {
		/// The state id, 3 or 4.
		state: i16,
		/// The value.
		value: f32,
	},
	/// State 5: channel presets.
	Presets(Vec<(String, i32)>),
	/// State 6: headphones.
	Headphones(i32),
	/// State 7 or 8: media inserted or removed; the state id says which.
	Media {
		/// The state id, 7 or 8.
		state: i16,
		/// Media index.
		index: i16,
		/// Whether an item follows.
		has_item: Flag,
		/// The media item.
		item: Option<String>,
	},
	/// State 9: nothing follows.
	Nothing,
	/// State 10: a media line.
	MediaLine {
		/// Media index.
		index: i16,
		/// Line.
		line: i32,
	},
}

/// A radio device state change (id 295, both ways; the inventory address differs by direction).
#[derive(Debug, Clone, PartialEq)]
pub struct RadioDeviceChange {
	/// The device.
	pub address: RadioDeviceAddress,
	/// The change.
	pub state: RadioDeviceState,
}

impl RadioDeviceChange {
	/// Reads the packet; `to_client` says whether the server sent it (an inventory player is an i16 there, a u8 slot from a client).
	pub fn read(r: &mut Reader, to_client: bool) -> Result<Self> {
		let address = match r.u8()? {
			0 => {
				let player = if to_client { r.i16()? } else { i16::from(r.u8()?) };
				let hand = r.u8()?;
				let item = if hand == 0 { Some(r.i32()?) } else { None };
				RadioDeviceAddress::Inventory { player, hand, item }
			}
			1 => RadioDeviceAddress::World {
				x: r.i32()?,
				y: r.i32()?,
				z: r.i32()?,
				index: r.i32()?,
			},
			2 => RadioDeviceAddress::Vehicle {
				vehicle: r.i16()?,
				part: r.i16()?,
			},
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "radio device kind",
					value: u32::from(other),
				});
			}
		};
		Ok(Self {
			address,
			state: RadioDeviceState::read(r)?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer, to_client: bool) {
		match &self.address {
			RadioDeviceAddress::Inventory { player, hand, item } => {
				w.u8(0);
				if to_client {
					w.i16(*player);
				} else {
					w.u8(*player as u8);
				}
				w.u8(*hand);
				if let Some(item) = item {
					w.i32(*item);
				}
			}
			RadioDeviceAddress::World { x, y, z, index } => {
				w.u8(1);
				for value in [*x, *y, *z, *index] {
					w.i32(value);
				}
			}
			RadioDeviceAddress::Vehicle { vehicle, part } => {
				w.u8(2);
				w.i16(*vehicle);
				w.i16(*part);
			}
		}
		self.state.write(w);
	}
}

impl RadioDeviceState {
	fn read(r: &mut Reader) -> Result<Self> {
		let state = r.i16()?;
		Ok(match state {
			0 => Self::Power(r.flag()?),
			1 => Self::Channel(r.i32()?),
			2 => Self::Battery {
				has_battery: r.flag()?,
				power: r.f32()?,
			},
			3 | 4 => Self::Number {
				state,
				value: r.f32()?,
			},
			5 => {
				let count = r.count_i32()?;
				Self::Presets(r.list(count, |r| Ok((r.string()?, r.i32()?)))?)
			}
			6 => Self::Headphones(r.i32()?),
			7 | 8 => {
				let index = r.i16()?;
				let has_item = r.flag()?;
				let item = if has_item.is_set() { Some(r.string()?) } else { None };
				Self::Media {
					state,
					index,
					has_item,
					item,
				}
			}
			9 => Self::Nothing,
			10 => Self::MediaLine {
				index: r.i16()?,
				line: r.i32()?,
			},
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "radio device state",
					value: other as u32,
				});
			}
		})
	}

	fn write(&self, w: &mut Writer) {
		match self {
			Self::Power(on) => {
				w.i16(0);
				w.flag(*on);
			}
			Self::Channel(channel) => {
				w.i16(1);
				w.i32(*channel);
			}
			Self::Battery { has_battery, power } => {
				w.i16(2);
				w.flag(*has_battery);
				w.f32(*power);
			}
			Self::Number { state, value } => {
				w.i16(*state);
				w.f32(*value);
			}
			Self::Presets(presets) => {
				w.i16(5);
				w.count_i32(presets.len(), "radio presets");
				for (name, frequency) in presets {
					w.string(name);
					w.i32(*frequency);
				}
			}
			Self::Headphones(headphones) => {
				w.i16(6);
				w.i32(*headphones);
			}
			Self::Media {
				state,
				index,
				has_item,
				item,
			} => {
				w.i16(*state);
				w.i16(*index);
				w.flag(*has_item);
				if let Some(item) = item {
					w.string(item);
				}
			}
			Self::Nothing => w.i16(9),
			Self::MediaLine { index, line } => {
				w.i16(10);
				w.i16(*index);
				w.i32(*line);
			}
		}
	}
}

/// One radio in a routing packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutedRadio {
	/// Frequency.
	pub frequency: i32,
	/// Distance.
	pub distance: i32,
	/// Tile x.
	pub x: i32,
	/// Tile y.
	pub y: i32,
}

/// The radios a player can hear or speak through (id 297; the server's relay names the player first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioRouting {
	/// The player the radios belong to; only in the server's relay.
	pub player: Option<i16>,
	/// The player hears every channel.
	pub hear_all: Flag,
	/// The radios.
	pub radios: Vec<RoutedRadio>,
}

impl RadioRouting {
	/// Reads the packet; `relay` is true for the server's relay, which starts with the player.
	pub fn read(r: &mut Reader, relay: bool) -> Result<Self> {
		let player = if relay { Some(r.i16()?) } else { None };
		let hear_all = r.flag()?;
		let numbers = r.count_i32()?;
		if numbers % NUMBERS_PER_RADIO != 0 {
			return Err(ProtocolError::InvalidValue("radio number count"));
		}
		let radios = r.list(numbers / NUMBERS_PER_RADIO, |r| {
			Ok(RoutedRadio {
				frequency: r.i32()?,
				distance: r.i32()?,
				x: r.i32()?,
				y: r.i32()?,
			})
		})?;
		Ok(Self {
			player,
			hear_all,
			radios,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		if let Some(player) = self.player {
			w.i16(player);
		}
		w.flag(self.hear_all);
		w.count_i32(self.radios.len() * NUMBERS_PER_RADIO, "radio numbers");
		for radio in &self.radios {
			for value in [radio.frequency, radio.distance, radio.x, radio.y] {
				w.i32(value);
			}
		}
	}
}
