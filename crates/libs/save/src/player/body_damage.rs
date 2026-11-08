//! The wounds, illness and body heat of a player (spec save.player.tail.001, D9).

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// How many body parts are saved.
pub const BODY_PART_COUNT: usize = 17;

/// The body parts in file order.
pub const BODY_PART_NAMES: [&str; BODY_PART_COUNT] = [
	"hand left",
	"hand right",
	"forearm left",
	"forearm right",
	"upper arm left",
	"upper arm right",
	"torso upper",
	"torso lower",
	"head",
	"neck",
	"groin",
	"upper leg left",
	"upper leg right",
	"lower leg left",
	"lower leg right",
	"foot left",
	"foot right",
];

/// The wound flags of one body part.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WoundFlags {
	/// Cut.
	pub cut: bool,
	/// Bitten.
	pub bitten: bool,
	/// Scratched.
	pub scratched: bool,
	/// Bandaged.
	pub bandaged: bool,
	/// Bleeding.
	pub bleeding: bool,
	/// Deeply wounded.
	pub deep_wounded: bool,
	/// Looks infected but is not.
	pub fake_infected: bool,
	/// Infected.
	pub infected: bool,
}

/// The healing timers of one body part, all in the file's order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WoundTimers {
	/// Time left on a cut.
	pub cut: f32,
	/// Time left on a bite.
	pub bite: f32,
	/// Time left on a scratch.
	pub scratch: f32,
	/// Time left bleeding.
	pub bleeding: f32,
	/// Alcohol on the wound.
	pub alcohol_level: f32,
	/// Pain added by the wound.
	pub additional_pain: f32,
	/// Time left on a deep wound.
	pub deep_wound: f32,
}

/// One body part: wounds, dressings and the state of healing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BodyPart {
	/// Which wounds it has.
	pub wounds: WoundFlags,
	/// Health, 100 when unhurt.
	pub health: f32,
	/// How long the bandage lasts, when bandaged.
	pub bandage_life: Option<f32>,
	/// An infected wound.
	pub infected_wound: bool,
	/// How infected the wound is, for an infected wound.
	pub wound_infection_level: Option<f32>,
	/// Healing timers.
	pub timers: WoundTimers,
	/// Glass in the wound.
	pub glass: bool,
	/// The bandage experience is still to be given.
	pub bandage_xp_pending: bool,
	/// Stitched.
	pub stitched: bool,
	/// Time since stitching.
	pub stitch_time: f32,
	/// The stitch experience is still to be given.
	pub stitch_xp_pending: bool,
	/// The splint experience is still to be given.
	pub splint_xp_pending: bool,
	/// Time of the fracture.
	pub fracture_time: f32,
	/// Splinted.
	pub splint: bool,
	/// How good the splint is, when splinted.
	pub splint_factor: Option<f32>,
	/// A bullet wound.
	pub bullet: bool,
	/// Time of the burn.
	pub burn_time: f32,
	/// The burn needs washing.
	pub needs_burn_wash: bool,
	/// Time of the last burn wash.
	pub last_burn_wash_time: f32,
	/// The splint item type (`Base.Splint`), empty for none.
	pub splint_item: SaveString,
	/// The bandage item type, empty for none.
	pub bandage_type: SaveString,
	/// The cut time again (the file stores it twice).
	pub cut_time_again: f32,
	/// Wetness.
	pub wetness: f32,
	/// Stiffness.
	pub stiffness: f32,
	/// Comfrey poultice factor.
	pub comfrey_factor: f32,
	/// Garlic factor.
	pub garlic_factor: f32,
	/// Plantain factor.
	pub plantain_factor: f32,
}

impl BodyPart {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		let wounds = WoundFlags {
			cut: reader.flag()?,
			bitten: reader.flag()?,
			scratched: reader.flag()?,
			bandaged: reader.flag()?,
			bleeding: reader.flag()?,
			deep_wounded: reader.flag()?,
			fake_infected: reader.flag()?,
			infected: reader.flag()?,
		};
		let health = reader.f32()?;
		let bandage_life = read_when(wounds.bandaged, || reader.f32())?;
		let infected_wound = reader.flag()?;
		let wound_infection_level = read_when(infected_wound, || reader.f32())?;
		let timers = WoundTimers {
			cut: reader.f32()?,
			bite: reader.f32()?,
			scratch: reader.f32()?,
			bleeding: reader.f32()?,
			alcohol_level: reader.f32()?,
			additional_pain: reader.f32()?,
			deep_wound: reader.f32()?,
		};
		let glass = reader.flag()?;
		let bandage_xp_pending = reader.flag()?;
		let stitched = reader.flag()?;
		let stitch_time = reader.f32()?;
		let stitch_xp_pending = reader.flag()?;
		let splint_xp_pending = reader.flag()?;
		let fracture_time = reader.f32()?;
		let splint = reader.flag()?;
		let splint_factor = read_when(splint, || reader.f32())?;
		let bullet = reader.flag()?;
		let burn_time = reader.f32()?;
		let needs_burn_wash = reader.flag()?;
		let last_burn_wash_time = reader.f32()?;
		let splint_item = reader.text()?;
		let bandage_type = reader.text()?;
		let [
			cut_time_again,
			wetness,
			stiffness,
			comfrey_factor,
			garlic_factor,
			plantain_factor,
		] = reader.f32_array()?;
		Ok(Self {
			wounds,
			health,
			bandage_life,
			infected_wound,
			wound_infection_level,
			timers,
			glass,
			bandage_xp_pending,
			stitched,
			stitch_time,
			stitch_xp_pending,
			splint_xp_pending,
			fracture_time,
			splint,
			splint_factor,
			bullet,
			burn_time,
			needs_burn_wash,
			last_burn_wash_time,
			splint_item,
			bandage_type,
			cut_time_again,
			wetness,
			stiffness,
			comfrey_factor,
			garlic_factor,
			plantain_factor,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		let wounds = &self.wounds;
		for flag in [
			wounds.cut,
			wounds.bitten,
			wounds.scratched,
			wounds.bandaged,
			wounds.bleeding,
			wounds.deep_wounded,
			wounds.fake_infected,
			wounds.infected,
		] {
			writer.flag(flag);
		}
		writer.f32(self.health);
		if let Some(life) = self.bandage_life {
			writer.f32(life);
		}
		writer.flag(self.infected_wound);
		if let Some(level) = self.wound_infection_level {
			writer.f32(level);
		}
		let timers = &self.timers;
		writer.f32_array(&[
			timers.cut,
			timers.bite,
			timers.scratch,
			timers.bleeding,
			timers.alcohol_level,
			timers.additional_pain,
			timers.deep_wound,
		]);
		writer.flag(self.glass);
		writer.flag(self.bandage_xp_pending);
		writer.flag(self.stitched);
		writer.f32(self.stitch_time);
		writer.flag(self.stitch_xp_pending);
		writer.flag(self.splint_xp_pending);
		writer.f32(self.fracture_time);
		writer.flag(self.splint);
		if let Some(factor) = self.splint_factor {
			writer.f32(factor);
		}
		writer.flag(self.bullet);
		writer.f32(self.burn_time);
		writer.flag(self.needs_burn_wash);
		writer.f32(self.last_burn_wash_time);
		writer.text(&self.splint_item)?;
		writer.text(&self.bandage_type)?;
		writer.f32_array(&[
			self.cut_time_again,
			self.wetness,
			self.stiffness,
			self.comfrey_factor,
			self.garlic_factor,
			self.plantain_factor,
		]);
		Ok(())
	}
}

/// How one body part trades heat with the core and the air.
#[derive(Debug, Clone, PartialEq)]
pub struct ThermalNode {
	/// The body part's index, 0 to 16 in file order.
	pub body_part: i32,
	/// Core temperature, skin temperature, heat delta, primary delta, secondary delta,
	/// insulation, wind resistance, body wetness and clothing wetness, in file order.
	pub values: [f32; 9],
}

/// The body-heat model: its nine totals and one node per body part.
#[derive(Debug, Clone, PartialEq)]
pub struct Thermoregulator {
	/// Set point, metabolic rate, real metabolic rate, metabolic target, body heat delta, core
	/// heat delta, thermal damage, damage counter and thermal duration, in file order.
	pub values: [f32; 9],
	/// The body part nodes.
	pub nodes: Vec<ThermalNode>,
}

impl Thermoregulator {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			values: reader.f32_array()?,
			nodes: reader.list_i32("thermoregulator node count", |r| {
				Ok(ThermalNode {
					body_part: r.i32()?,
					values: r.f32_array()?,
				})
			})?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.f32_array(&self.values);
		writer.list_i32(&self.nodes, "thermoregulator nodes", |w, node| {
			w.i32(node.body_part);
			w.f32_array(&node.values);
			Ok(())
		})
	}
}

/// The cold-and-flu state that follows the body parts.
#[derive(Debug, Clone, PartialEq)]
pub struct ColdState {
	/// Chance of catching a cold.
	pub catch_a_cold: f32,
	/// Has a cold.
	pub has_a_cold: bool,
	/// Strength of the cold.
	pub cold_strength: f32,
	/// Time to the next sneeze or cough, -1 for none.
	pub time_to_sneeze: i32,
	/// Reduces a fake infection.
	pub reduce_fake_infection: bool,
}

/// The six timers after the cold state.
#[derive(Debug, Clone, PartialEq)]
pub struct HealingTimers {
	/// Health from food timer.
	pub health_from_food: f32,
	/// Pain reduction.
	pub pain_reduction: f32,
	/// Cold reduction.
	pub cold_reduction: f32,
	/// Infection time.
	pub infection_time: f32,
	/// Infection mortality duration.
	pub infection_mortality_duration: f32,
	/// Cold damage stage.
	pub cold_damage_stage: f32,
}

/// All of a player's body damage (spec D9).
#[derive(Debug, Clone, PartialEq)]
pub struct BodyDamage {
	/// The 17 body parts in file order.
	pub parts: Vec<BodyPart>,
	/// Cold state.
	pub cold: ColdState,
	/// Healing timers.
	pub timers: HealingTimers,
	/// The body-heat model, if the player has one.
	pub thermoregulator: Option<Thermoregulator>,
}

impl BodyDamage {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let parts = reader.list(BODY_PART_COUNT, BodyPart::read)?;
		let cold = ColdState {
			catch_a_cold: reader.f32()?,
			has_a_cold: reader.flag()?,
			cold_strength: reader.f32()?,
			time_to_sneeze: reader.i32()?,
			reduce_fake_infection: reader.flag()?,
		};
		let [
			health_from_food,
			pain_reduction,
			cold_reduction,
			infection_time,
			infection_mortality_duration,
			cold_damage_stage,
		] = reader.f32_array()?;
		let timers = HealingTimers {
			health_from_food,
			pain_reduction,
			cold_reduction,
			infection_time,
			infection_mortality_duration,
			cold_damage_stage,
		};
		let thermoregulator = read_when(reader.flag()?, || Thermoregulator::read(reader))?;
		Ok(Self {
			parts,
			cold,
			timers,
			thermoregulator,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		if self.parts.len() != BODY_PART_COUNT {
			return Err(SaveError::while_writing(SaveErrorKind::Invalid(
				"a player has exactly 17 body parts",
			)));
		}
		for part in &self.parts {
			part.write(writer)?;
		}
		writer.f32(self.cold.catch_a_cold);
		writer.flag(self.cold.has_a_cold);
		writer.f32(self.cold.cold_strength);
		writer.i32(self.cold.time_to_sneeze);
		writer.flag(self.cold.reduce_fake_infection);
		let timers = &self.timers;
		writer.f32_array(&[
			timers.health_from_food,
			timers.pain_reduction,
			timers.cold_reduction,
			timers.infection_time,
			timers.infection_mortality_duration,
			timers.cold_damage_stage,
		]);
		writer.flag(self.thermoregulator.is_some());
		if let Some(thermoregulator) = &self.thermoregulator {
			thermoregulator.write(writer)?;
		}
		Ok(())
	}
}
