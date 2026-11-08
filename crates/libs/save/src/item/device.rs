//! Records shared by items and objects: the radio device and the light fitting
//! (spec save.items.record.001, I5 and I11).

use crate::error::SaveResult;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32};

/// A saved radio preset station.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioPreset {
	/// The station name.
	pub name: SaveString,
	/// The tuned frequency.
	pub frequency: i32,
}

/// The preset list of a radio.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioPresets {
	/// How many presets the device can hold.
	pub maximum: i32,
	/// The saved presets.
	pub presets: Vec<RadioPreset>,
}

/// The state of a radio, television or radio item.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceRecord {
	/// Device name.
	pub name: SaveString,
	/// Can transmit as well as receive.
	pub two_way: bool,
	/// Transmit range.
	pub transmit_range: i32,
	/// Microphone range.
	pub mic_range: i32,
	/// Microphone muted.
	pub mic_muted: bool,
	/// Base volume range.
	pub base_volume_range: f32,
	/// Current volume.
	pub volume: f32,
	/// Carried, not placed.
	pub portable: bool,
	/// Is a television.
	pub television: bool,
	/// Is a high-tier device.
	pub high_tier: bool,
	/// Switched on.
	pub turned_on: bool,
	/// Tuned channel.
	pub channel: i32,
	/// Lowest channel.
	pub minimum_channel: i32,
	/// Highest channel.
	pub maximum_channel: i32,
	/// Runs on a battery.
	pub battery_powered: bool,
	/// A battery is inserted.
	pub has_battery: bool,
	/// Remaining battery power.
	pub power: f32,
	/// Power used per update.
	pub use_delta: f32,
	/// Headphone type.
	pub headphone_type: i32,
	/// Preset stations, if the device has presets.
	pub presets: Option<RadioPresets>,
	/// Index of the inserted media.
	pub media_index: i16,
	/// Type of the inserted media.
	pub media_type: i8,
	/// Full type of the media item, if one is inserted.
	pub media_item: Option<SaveString>,
	/// Transmission disabled.
	pub no_transmit: bool,
}

impl DeviceRecord {
	/// Reads a device record.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			name: reader.text()?,
			two_way: reader.flag()?,
			transmit_range: reader.i32()?,
			mic_range: reader.i32()?,
			mic_muted: reader.flag()?,
			base_volume_range: reader.f32()?,
			volume: reader.f32()?,
			portable: reader.flag()?,
			television: reader.flag()?,
			high_tier: reader.flag()?,
			turned_on: reader.flag()?,
			channel: reader.i32()?,
			minimum_channel: reader.i32()?,
			maximum_channel: reader.i32()?,
			battery_powered: reader.flag()?,
			has_battery: reader.flag()?,
			power: reader.f32()?,
			use_delta: reader.f32()?,
			headphone_type: reader.i32()?,
			presets: read_presets(reader)?,
			media_index: reader.i16()?,
			media_type: reader.i8()?,
			media_item: {
				let has_media = reader.flag()?;
				read_when(has_media, || reader.text())?
			},
			no_transmit: reader.flag()?,
		})
	}

	/// Writes the device record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.name)?;
		writer.flag(self.two_way);
		writer.i32(self.transmit_range);
		writer.i32(self.mic_range);
		writer.flag(self.mic_muted);
		writer.f32(self.base_volume_range);
		writer.f32(self.volume);
		writer.flag(self.portable);
		writer.flag(self.television);
		writer.flag(self.high_tier);
		writer.flag(self.turned_on);
		writer.i32(self.channel);
		writer.i32(self.minimum_channel);
		writer.i32(self.maximum_channel);
		writer.flag(self.battery_powered);
		writer.flag(self.has_battery);
		writer.f32(self.power);
		writer.f32(self.use_delta);
		writer.i32(self.headphone_type);
		write_presets(writer, &self.presets)?;
		writer.i16(self.media_index);
		writer.i8(self.media_type);
		writer.flag(self.media_item.is_some());
		if let Some(media) = &self.media_item {
			writer.text(media)?;
		}
		writer.flag(self.no_transmit);
		Ok(())
	}
}

fn read_presets(reader: &mut Reader) -> SaveResult<Option<RadioPresets>> {
	if !reader.flag()? {
		return Ok(None);
	}
	let maximum = reader.i32()?;
	let count = reader.length_i32("radio preset count")?;
	let presets = reader.list(count, |r| {
		Ok(RadioPreset {
			name: r.text()?,
			frequency: r.i32()?,
		})
	})?;
	Ok(Some(RadioPresets { maximum, presets }))
}

fn write_presets(writer: &mut Writer, presets: &Option<RadioPresets>) -> SaveResult<()> {
	writer.flag(presets.is_some());
	let Some(presets) = presets else {
		return Ok(());
	};
	writer.i32(presets.maximum);
	writer.i32(count_i32(presets.presets.len(), "radio presets")?);
	for preset in &presets.presets {
		writer.text(&preset.name)?;
		writer.i32(preset.frequency);
	}
	Ok(())
}

/// An optional device: a presence byte, then the record.
pub fn read_optional_device(reader: &mut Reader) -> SaveResult<Option<DeviceRecord>> {
	let present = reader.flag()?;
	read_when(present, || DeviceRecord::read(reader))
}

/// Writes an optional device: a presence byte, then the record.
pub fn write_optional_device(writer: &mut Writer, device: &Option<DeviceRecord>) -> SaveResult<()> {
	writer.flag(device.is_some());
	match device {
		Some(device) => device.write(writer),
		None => Ok(()),
	}
}

/// The electrical state of a light fitting: a battery lamp or a switchable light.
#[derive(Debug, Clone, PartialEq)]
pub struct LightFixture {
	/// Runs on a battery.
	pub uses_battery: bool,
	/// A battery is inserted.
	pub has_battery: bool,
	/// Full type of the inserted bulb, if any.
	pub bulb_item: Option<SaveString>,
	/// Remaining battery power.
	pub power: f32,
	/// Power used per update.
	pub delta: f32,
	/// Light colour, red part.
	pub red: f32,
	/// Light colour, green part.
	pub green: f32,
	/// Light colour, blue part.
	pub blue: f32,
}

impl LightFixture {
	/// Reads the fixture fields (without any presence byte).
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let uses_battery = reader.flag()?;
		let has_battery = reader.flag()?;
		let has_bulb = reader.flag()?;
		let bulb_item = read_when(has_bulb, || reader.text())?;
		Ok(Self {
			uses_battery,
			has_battery,
			bulb_item,
			power: reader.f32()?,
			delta: reader.f32()?,
			red: reader.f32()?,
			green: reader.f32()?,
			blue: reader.f32()?,
		})
	}

	/// Writes the fixture fields.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.flag(self.uses_battery);
		writer.flag(self.has_battery);
		writer.flag(self.bulb_item.is_some());
		if let Some(bulb) = &self.bulb_item {
			writer.text(bulb)?;
		}
		for value in [self.power, self.delta, self.red, self.green, self.blue] {
			writer.f32(value);
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn light_fixture_without_bulb_round_trips() {
		let mut bytes = vec![1, 0, 0];
		for value in [1.0f32, 2.0, 0.5, 0.25, 0.125] {
			bytes.extend_from_slice(&value.to_be_bytes());
		}
		let mut reader = Reader::new(&bytes);
		let fixture = LightFixture::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert!(fixture.uses_battery && fixture.bulb_item.is_none());
		let mut writer = Writer::new();
		fixture.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn absent_device_is_one_zero_byte() {
		let mut writer = Writer::new();
		write_optional_device(&mut writer, &None).unwrap();
		assert_eq!(writer.as_bytes(), &[0]);
		assert_eq!(read_optional_device(&mut Reader::new(&[0])).unwrap(), None);
	}

	#[test]
	fn device_with_presets_and_media_round_trips() {
		let device = DeviceRecord {
			name: "Radio".into(),
			two_way: true,
			transmit_range: 5000,
			mic_range: 1,
			mic_muted: false,
			base_volume_range: 20.0,
			volume: 0.5,
			portable: true,
			television: false,
			high_tier: false,
			turned_on: true,
			channel: 91_500,
			minimum_channel: 88_000,
			maximum_channel: 108_000,
			battery_powered: true,
			has_battery: true,
			power: 0.75,
			use_delta: 0.001,
			headphone_type: 0,
			presets: Some(RadioPresets {
				maximum: 6,
				presets: vec![RadioPreset {
					name: "Home".into(),
					frequency: 91_500,
				}],
			}),
			media_index: -1,
			media_type: -1,
			media_item: Some("Base.Tape".into()),
			no_transmit: false,
		};
		let mut writer = Writer::new();
		device.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(DeviceRecord::read(&mut reader).unwrap(), device);
		reader.expect_end().unwrap();
	}
}
