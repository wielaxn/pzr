//! What a food item adds to the common item record (spec save.items.record.001, I6).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i8, flag_word};

const HAS_NUTRITION: u64 = 1;
const HAS_HUNGER_CHANGE: u64 = 1 << 1;
const HAS_BASE_HUNGER: u64 = 1 << 2;
const HAS_UNHAPPY_CHANGE: u64 = 1 << 3;
const HAS_BOREDOM_CHANGE: u64 = 1 << 4;
const HAS_THIRST_CHANGE: u64 = 1 << 5;
const HAS_SECOND_WORD: u64 = 1 << 6;
const HEADER_BITS: u64 = 0x7F;

const HEAT: u64 = 1;
const LAST_COOK_MINUTE: u64 = 1 << 1;
const COOKING_TIME: u64 = 1 << 2;
const COOKED: u64 = 1 << 3;
const BURNT: u64 = 1 << 4;
const COOKABLE: u64 = 1 << 5;
const DANGEROUS_WHEN_UNCOOKED: u64 = 1 << 6;
const POISON_DETECTION_LEVEL: u64 = 1 << 7;
const SPICES: u64 = 1 << 8;
const POISON_POWER: u64 = 1 << 9;
const CHEF: u64 = 1 << 10;
const OFF_AGE: u64 = 1 << 11;
const OFF_AGE_MAXIMUM: u64 = 1 << 12;
const PAIN_REDUCTION: u64 = 1 << 13;
const FLU_REDUCTION: u64 = 1 << 14;
const FOOD_SICKNESS_CHANGE: u64 = 1 << 15;
const POISONED: u64 = 1 << 16;
const USE_FOR_POISON: u64 = 1 << 17;
const FREEZING_TIME: u64 = 1 << 18;
const FROZEN: u64 = 1 << 19;
const LAST_FROZEN_UPDATE: u64 = 1 << 20;
const ROTTEN_TIME: u64 = 1 << 21;
const COMPOST_TIME: u64 = 1 << 22;
const COOKED_IN_MICROWAVE: u64 = 1 << 23;
const FATIGUE_CHANGE: u64 = 1 << 24;
const ENDURANCE_CHANGE: u64 = 1 << 25;
const MILK: u64 = 1 << 26;
const FERTILISED_EGG: u64 = 1 << 27;
const STRESS_CHANGE: u64 = 1 << 28;
const SECOND_WORD_BITS: u64 = (1 << 29) - 1;

/// The four nutrition values of a food.
#[derive(Debug, Clone, PartialEq)]
pub struct Nutrition {
	/// Calories.
	pub calories: f32,
	/// Proteins.
	pub proteins: f32,
	/// Lipids.
	pub lipids: f32,
	/// Carbohydrates.
	pub carbohydrates: f32,
}

/// Milk inside a food.
#[derive(Debug, Clone, PartialEq)]
pub struct Milk {
	/// The quantity.
	pub quantity: i32,
	/// The milk type.
	pub milk_type: SaveString,
}

/// A food item's own state. Absent options mean the item script's value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Food {
	/// Age in hours.
	pub age: f32,
	/// The age at the last aging update.
	pub last_aged: f32,
	/// Nutrition values.
	pub nutrition: Option<Nutrition>,
	/// Hunger change.
	pub hunger_change: Option<f32>,
	/// Base hunger.
	pub base_hunger: Option<f32>,
	/// Unhappiness change.
	pub unhappy_change: Option<f32>,
	/// Boredom change.
	pub boredom_change: Option<f32>,
	/// Thirst change.
	pub thirst_change: Option<f32>,
	/// Current heat.
	pub heat: Option<f32>,
	/// The minute the food was last cooked.
	pub last_cook_minute: Option<i32>,
	/// Cooking time.
	pub cooking_time: Option<f32>,
	/// The food is cooked.
	pub cooked: bool,
	/// The food is burnt.
	pub burnt: bool,
	/// The food can be cooked.
	pub cookable: bool,
	/// The food is dangerous when uncooked.
	pub dangerous_when_uncooked: bool,
	/// Poison detection level.
	pub poison_detection_level: Option<i8>,
	/// Spices added.
	pub spices: Option<Vec<SaveString>>,
	/// Poison power.
	pub poison_power: Option<i8>,
	/// Name of the cook.
	pub chef: Option<SaveString>,
	/// Hours until the food goes off.
	pub off_age: Option<i32>,
	/// Hours until the food is rotten.
	pub off_age_maximum: Option<i32>,
	/// Pain reduction.
	pub pain_reduction: Option<f32>,
	/// Flu reduction.
	pub flu_reduction: Option<i32>,
	/// Food sickness change.
	pub food_sickness_change: Option<i32>,
	/// The food is poisoned.
	pub poisoned: bool,
	/// Use for poison.
	pub use_for_poison: Option<i16>,
	/// Freezing time.
	pub freezing_time: Option<f32>,
	/// The food is frozen.
	pub frozen: bool,
	/// The last frozen update.
	pub last_frozen_update: Option<f32>,
	/// Rotten time.
	pub rotten_time: Option<f32>,
	/// Compost time.
	pub compost_time: Option<f32>,
	/// Cooked in a microwave.
	pub cooked_in_microwave: bool,
	/// Fatigue change.
	pub fatigue_change: Option<f32>,
	/// Endurance change.
	pub endurance_change: Option<f32>,
	/// Milk inside.
	pub milk: Option<Milk>,
	/// Stress change.
	pub stress_change: Option<f32>,
}

impl Food {
	/// Reads the food extras.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let age = reader.f32()?;
		let last_aged = reader.f32()?;
		let header = reader.u8()? as u64;
		reader.check_flags("food header", header, HEADER_BITS)?;
		let has = |bit: u64| header & bit != 0;
		let mut food = Self {
			age,
			last_aged,
			nutrition: read_when(has(HAS_NUTRITION), || {
				Ok(Nutrition {
					calories: reader.f32()?,
					proteins: reader.f32()?,
					lipids: reader.f32()?,
					carbohydrates: reader.f32()?,
				})
			})?,
			hunger_change: read_when(has(HAS_HUNGER_CHANGE), || reader.f32())?,
			base_hunger: read_when(has(HAS_BASE_HUNGER), || reader.f32())?,
			unhappy_change: read_when(has(HAS_UNHAPPY_CHANGE), || reader.f32())?,
			boredom_change: read_when(has(HAS_BOREDOM_CHANGE), || reader.f32())?,
			thirst_change: read_when(has(HAS_THIRST_CHANGE), || reader.f32())?,
			..Self::default()
		};
		if has(HAS_SECOND_WORD) {
			let word = reader.u32()? as u64;
			food.read_second_word(reader, word)?;
		}
		Ok(food)
	}

	fn read_second_word(&mut self, reader: &mut Reader, word: u64) -> SaveResult<()> {
		reader.check_flags("food second-level word", word, SECOND_WORD_BITS)?;
		if word & FERTILISED_EGG != 0 {
			return Err(reader.error(SaveErrorKind::Unsupported("fertilised egg record")));
		}
		let has = |bit: u64| word & bit != 0;
		self.heat = read_when(has(HEAT), || reader.f32())?;
		self.last_cook_minute = read_when(has(LAST_COOK_MINUTE), || reader.i32())?;
		self.cooking_time = read_when(has(COOKING_TIME), || reader.f32())?;
		self.cooked = has(COOKED);
		self.burnt = has(BURNT);
		self.cookable = has(COOKABLE);
		self.dangerous_when_uncooked = has(DANGEROUS_WHEN_UNCOOKED);
		self.poison_detection_level = read_when(has(POISON_DETECTION_LEVEL), || reader.i8())?;
		self.spices = read_when(has(SPICES), || {
			let count = reader.i8()?.max(0) as usize;
			reader.list(count, |r| r.text())
		})?;
		self.poison_power = read_when(has(POISON_POWER), || reader.i8())?;
		self.chef = read_when(has(CHEF), || reader.text())?;
		self.off_age = read_when(has(OFF_AGE), || reader.i32())?;
		self.off_age_maximum = read_when(has(OFF_AGE_MAXIMUM), || reader.i32())?;
		self.pain_reduction = read_when(has(PAIN_REDUCTION), || reader.f32())?;
		self.flu_reduction = read_when(has(FLU_REDUCTION), || reader.i32())?;
		self.food_sickness_change = read_when(has(FOOD_SICKNESS_CHANGE), || reader.i32())?;
		self.poisoned = has(POISONED);
		self.use_for_poison = read_when(has(USE_FOR_POISON), || reader.i16())?;
		self.freezing_time = read_when(has(FREEZING_TIME), || reader.f32())?;
		self.frozen = has(FROZEN);
		self.last_frozen_update = read_when(has(LAST_FROZEN_UPDATE), || reader.f32())?;
		self.rotten_time = read_when(has(ROTTEN_TIME), || reader.f32())?;
		self.compost_time = read_when(has(COMPOST_TIME), || reader.f32())?;
		self.cooked_in_microwave = has(COOKED_IN_MICROWAVE);
		self.fatigue_change = read_when(has(FATIGUE_CHANGE), || reader.f32())?;
		self.endurance_change = read_when(has(ENDURANCE_CHANGE), || reader.f32())?;
		self.milk = read_when(has(MILK), || {
			Ok(Milk {
				quantity: reader.i32()?,
				milk_type: reader.text()?,
			})
		})?;
		self.stress_change = read_when(has(STRESS_CHANGE), || reader.f32())?;
		Ok(())
	}

	fn second_word(&self) -> u64 {
		flag_word(&[
			(HEAT, self.heat.is_some()),
			(LAST_COOK_MINUTE, self.last_cook_minute.is_some()),
			(COOKING_TIME, self.cooking_time.is_some()),
			(COOKED, self.cooked),
			(BURNT, self.burnt),
			(COOKABLE, self.cookable),
			(DANGEROUS_WHEN_UNCOOKED, self.dangerous_when_uncooked),
			(
				POISON_DETECTION_LEVEL,
				self.poison_detection_level.is_some(),
			),
			(SPICES, self.spices.is_some()),
			(POISON_POWER, self.poison_power.is_some()),
			(CHEF, self.chef.is_some()),
			(OFF_AGE, self.off_age.is_some()),
			(OFF_AGE_MAXIMUM, self.off_age_maximum.is_some()),
			(PAIN_REDUCTION, self.pain_reduction.is_some()),
			(FLU_REDUCTION, self.flu_reduction.is_some()),
			(FOOD_SICKNESS_CHANGE, self.food_sickness_change.is_some()),
			(POISONED, self.poisoned),
			(USE_FOR_POISON, self.use_for_poison.is_some()),
			(FREEZING_TIME, self.freezing_time.is_some()),
			(FROZEN, self.frozen),
			(LAST_FROZEN_UPDATE, self.last_frozen_update.is_some()),
			(ROTTEN_TIME, self.rotten_time.is_some()),
			(COMPOST_TIME, self.compost_time.is_some()),
			(COOKED_IN_MICROWAVE, self.cooked_in_microwave),
			(FATIGUE_CHANGE, self.fatigue_change.is_some()),
			(ENDURANCE_CHANGE, self.endurance_change.is_some()),
			(MILK, self.milk.is_some()),
			(STRESS_CHANGE, self.stress_change.is_some()),
		])
	}

	/// Writes the food extras.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.f32(self.age);
		writer.f32(self.last_aged);
		let second_word = self.second_word();
		writer.u8(flag_word(&[
			(HAS_NUTRITION, self.nutrition.is_some()),
			(HAS_HUNGER_CHANGE, self.hunger_change.is_some()),
			(HAS_BASE_HUNGER, self.base_hunger.is_some()),
			(HAS_UNHAPPY_CHANGE, self.unhappy_change.is_some()),
			(HAS_BOREDOM_CHANGE, self.boredom_change.is_some()),
			(HAS_THIRST_CHANGE, self.thirst_change.is_some()),
			(HAS_SECOND_WORD, second_word != 0),
		]) as u8);
		if let Some(n) = &self.nutrition {
			[n.calories, n.proteins, n.lipids, n.carbohydrates]
				.iter()
				.for_each(|&v| writer.f32(v));
		}
		for value in [
			self.hunger_change,
			self.base_hunger,
			self.unhappy_change,
			self.boredom_change,
			self.thirst_change,
		]
		.into_iter()
		.flatten()
		{
			writer.f32(value);
		}
		if second_word != 0 {
			writer.u32(second_word as u32);
			self.write_second_word_fields(writer)?;
		}
		Ok(())
	}

	fn write_second_word_fields(&self, writer: &mut Writer) -> SaveResult<()> {
		write_f32(writer, self.heat);
		write_i32(writer, self.last_cook_minute);
		write_f32(writer, self.cooking_time);
		if let Some(level) = self.poison_detection_level {
			writer.i8(level);
		}
		if let Some(spices) = &self.spices {
			writer.i8(count_i8(spices.len(), "food spices")?);
			for spice in spices {
				writer.text(spice)?;
			}
		}
		if let Some(power) = self.poison_power {
			writer.i8(power);
		}
		if let Some(chef) = &self.chef {
			writer.text(chef)?;
		}
		write_i32(writer, self.off_age);
		write_i32(writer, self.off_age_maximum);
		write_f32(writer, self.pain_reduction);
		write_i32(writer, self.flu_reduction);
		write_i32(writer, self.food_sickness_change);
		if let Some(use_for_poison) = self.use_for_poison {
			writer.i16(use_for_poison);
		}
		write_f32(writer, self.freezing_time);
		write_f32(writer, self.last_frozen_update);
		write_f32(writer, self.rotten_time);
		write_f32(writer, self.compost_time);
		write_f32(writer, self.fatigue_change);
		write_f32(writer, self.endurance_change);
		if let Some(milk) = &self.milk {
			writer.i32(milk.quantity);
			writer.text(&milk.milk_type)?;
		}
		write_f32(writer, self.stress_change);
		Ok(())
	}
}

fn write_f32(writer: &mut Writer, value: Option<f32>) {
	if let Some(value) = value {
		writer.f32(value);
	}
}

fn write_i32(writer: &mut Writer, value: Option<i32>) {
	if let Some(value) = value {
		writer.i32(value);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn plain_food_is_two_floats_and_an_empty_header() {
		let mut bytes = Vec::new();
		bytes.extend_from_slice(&1.5f32.to_be_bytes());
		bytes.extend_from_slice(&0.5f32.to_be_bytes());
		bytes.push(0);
		let mut reader = Reader::new(&bytes);
		let food = Food::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert_eq!((food.age, food.last_aged), (1.5, 0.5));
		let mut writer = Writer::new();
		food.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn cooked_frozen_food_with_fields_round_trips_in_bit_order() {
		let food = Food {
			age: 3.0,
			nutrition: Some(Nutrition {
				calories: 1.0,
				proteins: 2.0,
				lipids: 3.0,
				carbohydrates: 4.0,
			}),
			hunger_change: Some(-0.1),
			heat: Some(1.0),
			cooked: true,
			frozen: true,
			spices: Some(vec!["Salt".into()]),
			freezing_time: Some(0.25),
			milk: Some(Milk {
				quantity: 2,
				milk_type: "cow".into(),
			}),
			..Default::default()
		};
		let mut writer = Writer::new();
		food.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(Food::read(&mut reader).unwrap(), food);
		reader.expect_end().unwrap();
	}

	#[test]
	fn an_empty_spice_list_is_kept_apart_from_no_list() {
		// spec save.empty.blocks.001, Z2
		let with_empty_list = Food {
			spices: Some(vec![]),
			..Default::default()
		};
		let mut writer = Writer::new();
		with_empty_list.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut writer = Writer::new();
		Food::default().write(&mut writer).unwrap();
		assert_ne!(bytes, writer.into_bytes());
		let mut reader = Reader::new(&bytes);
		assert_eq!(Food::read(&mut reader).unwrap(), with_empty_list);
		reader.expect_end().unwrap();
	}

	#[test]
	fn fertilised_egg_is_unsupported() {
		let mut bytes = vec![0, 0, 0, 0, 0, 0, 0, 0, 1 << 6];
		bytes.extend_from_slice(&(FERTILISED_EGG as u32).to_be_bytes());
		let error = Food::read(&mut Reader::new(&bytes)).unwrap_err();
		assert!(matches!(error.kind, SaveErrorKind::Unsupported(_)));
	}
}
