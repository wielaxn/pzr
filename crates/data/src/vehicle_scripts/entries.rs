//! The top level entries of a vehicle script (spec vehicles.md G3, G5, G7 and the key table V8).

use crate::items::read_boolean;
use crate::script::{Block, Part, split_list, trim_script};

use super::script::VehicleScript;
use super::templates::TemplateLibrary;
use super::values::{integer, number, vector};

/// V8: the two keys that compare ignoring case; every other key is exact.
const CASE_FREE_KEYS: [&str; 2] = ["animalTrailerSize", "offroadEfficiency"];
/// V8: keys whose number is read (an unreadable one removes the vehicle) but has no Lua view and no use yet.
const READ_ONLY_NUMBER_KEYS: [&str; 11] = [
    "stoppingMovementForce",
    "maxSpeedReverse",
    "gearRatioR",
    "gearRatio1",
    "gearRatio2",
    "gearRatio3",
    "gearRatio4",
    "gearRatio5",
    "gearRatio6",
    "gearRatio7",
    "gearRatio8",
];
const TEMPLATE_COPY_KEY: &str = "template";
const TEMPLATE_REPLAY_KEY: &str = "template!";
const EQUALS: char = '=';
const SEPARATOR: char = ';';

/// G3: the key and value of a top level entry, or `None` for an entry whose key is empty. The entry is cut at
/// every `=`; empty pieces at the end are dropped. An entry with no value, or with `==` right after the key, is
/// an error that removes the vehicle.
pub fn split_top_level_entry(entry: &str) -> Result<Option<(&str, &str)>, String> {
    let mut pieces: Vec<&str> = entry.split(EQUALS).collect();
    while pieces.last().is_some_and(|piece| piece.is_empty()) {
        pieces.pop();
    }
    let [key, value, ..] = pieces[..] else {
        return Err(format!("entry `{}` has no value", trim_script(entry)));
    };
    if value.is_empty() {
        return Err(format!("entry `{}` has an empty value", trim_script(entry)));
    }
    let key = trim_script(key);
    Ok((!key.is_empty()).then_some((key, trim_script(value))))
}

fn canonical_key(key: &str) -> &str {
    CASE_FREE_KEYS
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(key))
        .unwrap_or(key)
}

impl VehicleScript {
    /// Applies the entries and blocks of a vehicle or template block in the order they are written, so that a
    /// later key overrides an earlier one and a template pasted with `template!` lands where it is written.
    pub(super) fn apply_parts(
        &mut self,
        block: &Block<'_>,
        library: &mut TemplateLibrary,
    ) -> Result<(), String> {
        for part in &block.parts {
            match part {
                Part::Entry(entry) => self.apply_entry(entry, library)?,
                Part::Block(child) => self.apply_block(child)?,
            }
        }
        Ok(())
    }

    fn apply_entry(&mut self, entry: &str, library: &mut TemplateLibrary) -> Result<(), String> {
        let Some((key, value)) = split_top_level_entry(entry)? else {
            return Ok(());
        };
        match key {
            TEMPLATE_COPY_KEY => {
                self.copy_from_template(value, library);
                Ok(())
            }
            TEMPLATE_REPLAY_KEY => self.replay_template(value, library),
            _ => self.apply_key(canonical_key(key), value),
        }
    }

    fn apply_key(&mut self, key: &str, value: &str) -> Result<(), String> {
        if self.switches.apply(key, value) {
            return Ok(());
        }
        if let Some(slot) = self.number_slot(key) {
            *slot = number(key, value)?;
        } else if let Some(slot) = self.integer_slot(key) {
            *slot = integer(key, value)?;
        } else if let Some(slot) = self.flag_slot(key) {
            *slot = read_boolean(value);
        } else if READ_ONLY_NUMBER_KEYS.contains(&key) {
            number(key, value)?;
        } else {
            self.apply_text_or_vector_key(key, value)?;
        }
        Ok(())
    }

    fn number_slot(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "mass" => &mut self.mass,
            "engineForce" => &mut self.engine_force,
            "engineIdleSpeed" => &mut self.engine_idle_speed,
            "rollInfluence" => &mut self.roll_influence,
            "steeringIncrement" => &mut self.steering_increment,
            "steeringClamp" => &mut self.steering_clamp,
            "suspensionStiffness" => &mut self.suspension_stiffness,
            "suspensionDamping" => &mut self.suspension_damping,
            "suspensionCompression" => &mut self.suspension_compression,
            "suspensionRestLength" => &mut self.suspension_rest_length,
            "maxSuspensionTravelCm" => &mut self.max_suspension_travel_cm,
            "wheelFriction" => &mut self.wheel_friction,
            "animalTrailerSize" => &mut self.animal_trailer_size,
            "offroadEfficiency" => &mut self.offroad_efficiency,
            "maxSpeed" => &mut self.max_speed,
            "playerDamageProtection" => &mut self.player_damage_protection,
            _ => return None,
        })
    }

    fn integer_slot(&mut self, key: &str) -> Option<&mut i32> {
        Some(match key {
            "gearRatioCount" => &mut self.gear_ratio_count,
            "frontEndDurability" => &mut self.front_end_health,
            "rearEndDurability" => &mut self.rear_end_health,
            "storageCapacity" => &mut self.storage_capacity,
            "engineLoudness" => &mut self.engine_loudness,
            "engineQuality" => &mut self.engine_quality,
            "seats" => &mut self.seats,
            "mechanicType" => &mut self.mechanic_type,
            "engineRepairLevel" => &mut self.engine_repair_level,
            "specialLootChance" => &mut self.special_loot_chance,
            "specialKeyRingChance" => &mut self.special_key_ring_chance,
            _ => return None,
        })
    }

    fn flag_slot(&mut self, key: &str) -> Option<&mut bool> {
        Some(match key {
            "hasSiren" => &mut self.has_siren,
            "notKillCrops" => &mut self.not_kill_crops,
            "neverSpawnKey" => &mut self.never_spawn_key,
            "hasLighter" => &mut self.has_lighter,
            "useChassisPhysicsCollision" => &mut self.use_chassis_physics_collision,
            _ => return None,
        })
    }

    fn apply_text_or_vector_key(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "engineRPMType" => self.engine_rpm_type = value.to_owned(),
            "carMechanicsOverlay" => self.car_mechanics_overlay = Some(value.to_owned()),
            "carModelName" => self.car_model_name = Some(value.to_owned()),
            "extents" => self.extents = vector(key, value)?,
            "centerOfMassOffset" => self.center_of_mass_offset = vector(key, value)?,
            "physicsChassisShape" => self.physics_chassis_shape = vector(key, value)?,
            "shadowExtents" => self.shadow_extents = Some(vector(key, value)?),
            "shadowOffset" => self.shadow_offset = Some(vector(key, value)?),
            "extentsOffset" => self.extents_offset = vector(key, value)?,
            "forcedColor" => self.forced_color = vector(key, value)?,
            "zombieType" => {
                self.zombie_types = Some(
                    split_list(value)
                        .into_iter()
                        .map(|name| trim_script(name).to_owned())
                        .collect(),
                );
            }
            "specialKeyRing" => self.special_key_ring = Some(key_ring_items(value)),
            _ => {}
        }
        Ok(())
    }
}

/// V8: the key ring items cut at `;`, each trimmed, empty ones dropped.
fn key_ring_items(value: &str) -> Vec<String> {
    value
        .split(SEPARATOR)
        .map(trim_script)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_cut_at_every_equals_and_empty_pieces_at_the_end_are_dropped() {
        assert_eq!(
            split_top_level_entry(" mass = 5 = 6 "),
            Ok(Some(("mass", "5")))
        );
        assert_eq!(
            split_top_level_entry(" engineForce = 7="),
            Ok(Some(("engineForce", "7")))
        );
        assert_eq!(
            split_top_level_entry(" zombieType = "),
            Ok(Some(("zombieType", "")))
        );
        assert_eq!(split_top_level_entry(" = 5"), Ok(None));
    }

    #[test]
    fn an_entry_with_no_value_is_an_error() {
        for bad in ["mass 5", "zombieType =", "mass==5", "", "   ", "="] {
            assert!(split_top_level_entry(bad).is_err(), "{bad:?}");
        }
    }
}
