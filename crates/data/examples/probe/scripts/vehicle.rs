//! Vehicle and vehicle template lines (spec vehicles.md V8 to V12, V22, V30 to V33; README `vehicle`,
//! `vehicle_template`).

use pz_data::LoadedScripts;
use pz_data::vehicle_scripts::{VehicleScript, VehicleTemplate};

use crate::dump::{flag, number, object_text, text};
use crate::json;

use super::vehicle_text::{
    area_text, attachment_text, model_text, part_object, passenger_text, physics_text,
    script_part_text, string_array, vector2, vector3, wheel_text,
};
use super::{Props, identity_props, line, optional_text, prop, seven_decimals};

const VEHICLE_KIND: &str = "vehicle";
const TEMPLATE_KIND: &str = "vehicle_template";
const VEHICLE_TYPE: &str = "Vehicle";
const TEMPLATE_TYPE: &str = "VehicleTemplate";
/// V30: the headlight level Lua reads is always 2.
const HEADLIGHT_CONFIG_LEVEL: f64 = 2.0;
/// R7: a template has no bodies and its version reads -1.
const TEMPLATE_VERSION: f64 = -1.0;
/// V33: the speeds the steering clamp is asked for.
const STEERING_SPEEDS: [f32; 6] = [0.0, 10.0, 20.0, 45.0, 90.0, 200.0];
const NIL: &str = "nil";
const SCRIPT_DIRECTORY: &str = "media/scripts/";

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    let catalog = &loaded.vehicles;
    let vehicles = catalog.vehicles.iter().enumerate().map(|(order, vehicle)| {
        let mut props = identity_props(&vehicle.identity, VEHICLE_TYPE);
        props.extend(script_props(vehicle));
        props.extend(named_props(vehicle));
        let mut extra = script_extra(vehicle);
        extra.extend(vehicle_extra(vehicle));
        line(VEHICLE_KIND, &vehicle.identity.name, order, props, extra)
    });
    let templates = catalog
        .templates
        .iter()
        .enumerate()
        .map(|(order, template)| template_line(template, order));
    vehicles.chain(templates).collect()
}

/// V22: the template's base getters, its extra texts and the getters of its own script.
fn template_line(template: &VehicleTemplate, order: usize) -> String {
    let mut props = identity_props(&template.identity, TEMPLATE_TYPE);
    props.retain(|(name, _)| name != "getScriptVersion");
    props.push(prop("getScriptVersion", number(TEMPLATE_VERSION)));
    props.retain(|(name, _)| name != "getLoadedScriptBodyCount");
    props.push(prop("getLoadedScriptBodyCount", number(0.0)));
    let mut extra = script_extra(&template.script);
    extra.push(prop("script", template_script_object(&template.script)));
    line(TEMPLATE_KIND, &template.identity.name, order, props, extra)
}

/// The getters of a template's own script: the shared ones, no name, the full name `Base.null` and no version.
fn template_script_object(script: &VehicleScript) -> String {
    let mut props = script_props(script);
    props.extend([
        prop("getFullName", text(&script.identity.full_name())),
        prop("getFullType", text(&script.identity.full_name())),
        prop("getLoadedScriptBodyCount", number(0.0)),
        prop("getObsolete", flag(false)),
        prop("getScriptObjectType", object_text(VEHICLE_TYPE)),
        prop("getScriptVersion", number(TEMPLATE_VERSION)),
        prop("isDebugOnly", flag(false)),
        prop("isEnabled", flag(true)),
    ]);
    props.sort();
    json::object(&props)
}

/// The getters of a vehicle that carry its name and file.
fn named_props(vehicle: &VehicleScript) -> Props {
    vec![
        prop("getFileName", text(&file_name(vehicle))),
        prop("getFullName", text(&vehicle.identity.full_name())),
        prop("getFullType", text(&vehicle.identity.full_name())),
        prop("getName", text(&vehicle.identity.name)),
    ]
}

/// V30: `media/scripts/` and the last definition's path below it, in lowercase (as models.md M8).
fn file_name(vehicle: &VehicleScript) -> String {
    let path = &vehicle.identity.file_name;
    let below = path.strip_prefix(SCRIPT_DIRECTORY).unwrap_or(path);
    format!("{SCRIPT_DIRECTORY}{}", below.to_lowercase())
}

fn count(value: usize) -> String {
    number(value as f64)
}

fn float(value: f32) -> String {
    number(f64::from(value))
}

fn int(value: i32) -> String {
    number(f64::from(value))
}

/// V30: the getters of a script that a vehicle and a template script share.
fn script_props(script: &VehicleScript) -> Props {
    let mut props = counts_and_flags(script);
    props.extend(numbers(script));
    props.extend(optional_text(
        "getCarMechanicsOverlay",
        script.car_mechanics_overlay.as_deref(),
    ));
    props.extend(optional_text(
        "getCarModelName",
        script.car_model_name.as_deref(),
    ));
    props.extend(list_props(script));
    props
}

fn counts_and_flags(script: &VehicleScript) -> Props {
    vec![
        prop("getAreaCount", count(script.areas.len())),
        prop("getAttachmentCount", count(script.attachments.len())),
        prop(
            "getCrawlThroughWheel",
            count(script.crawl_through_wheels.len()),
        ),
        prop("getModelCount", count(script.models.len())),
        prop("getPartCount", count(script.parts.len())),
        prop("getPassengerCount", count(script.passengers.len())),
        prop("getPhysicsShapeCount", count(script.physics_shapes.len())),
        prop("getSkinCount", count(script.skins.len())),
        prop("getWheelCount", count(script.wheels.len())),
        prop("getHasSiren", flag(script.has_siren)),
        prop("hasLighter", flag(script.has_lighter)),
        prop(
            "hasPhysicsChassisShape",
            flag(script.has_physics_chassis_shape()),
        ),
        prop("hasSpecialKeyRing", flag(script.has_special_key_ring())),
        prop("getHeadlightConfigLevel", number(HEADLIGHT_CONFIG_LEVEL)),
    ]
}

fn numbers(script: &VehicleScript) -> Props {
    vec![
        prop("getAnimalTrailerSize", float(script.animal_trailer_size)),
        prop("getEngineForce", float(script.engine_force)),
        prop("getEngineIdleSpeed", float(script.engine_idle_speed)),
        prop("getEngineLoudness", int(script.engine_loudness)),
        prop("getEngineQuality", int(script.engine_quality)),
        prop("getEngineRPMType", text(&script.engine_rpm_type)),
        prop("getEngineRepairLevel", int(script.engine_repair_level)),
        prop("getForcedHue", float(script.forced_color[0])),
        prop("getForcedSat", float(script.forced_color[1])),
        prop("getForcedVal", float(script.forced_color[2])),
        prop("getFrontEndHealth", int(script.front_end_health)),
        prop("getRearEndHealth", int(script.rear_end_health)),
        prop("getGearRatioCount", int(script.gear_ratio_count)),
        prop("getMass", float(script.mass)),
        prop("getMechanicType", int(script.mechanic_type)),
        prop("getModelScale", float(script.model_scale())),
        prop("getOffroadEfficiency", float(script.offroad_efficiency)),
        prop(
            "getPlayerDamageProtection",
            float(script.player_damage_protection),
        ),
        prop("getRollInfluence", float(script.roll_influence)),
        prop("getSeats", int(script.seats)),
        prop(
            "getSpecialKeyRingChance",
            int(script.visible_special_key_ring_chance()),
        ),
        prop("getSpecialLootChance", int(script.special_loot_chance)),
        prop("getSteeringIncrement", float(script.steering_increment)),
        prop("getStorageCapacity", int(script.storage_capacity)),
        prop(
            "getSuspensionCompression",
            float(script.suspension_compression),
        ),
        prop("getSuspensionDamping", float(script.suspension_damping)),
        prop(
            "getSuspensionRestLength",
            float(script.suspension_rest_length),
        ),
        prop("getSuspensionStiffness", float(script.suspension_stiffness)),
        prop(
            "getSuspensionTravel",
            float(script.max_suspension_travel_cm),
        ),
        prop("getWheelFriction", float(script.wheel_friction)),
    ]
}

/// The zombie type and key ring lists, present only when the script gave them.
fn list_props(script: &VehicleScript) -> Props {
    let encode = |items: &[String]| {
        let texts: Vec<String> = items.iter().map(|item| text(item)).collect();
        json::array(&texts)
    };
    let mut props = Props::new();
    if let Some(types) = &script.zombie_types {
        props.push(prop("getZombieType", encode(types)));
        if let Some(first) = types.first() {
            props.push(prop("getFirstZombieType", text(first)));
        }
    }
    if let Some(items) = &script.special_key_ring {
        props.push(prop("getSpecialKeyRing", encode(items)));
    }
    props
}

/// The extra texts of a vehicle and of a template (README table).
fn script_extra(script: &VehicleScript) -> Props {
    let shadow_extents = script.shadow_extents.unwrap_or([0.0; 2]);
    let shadow_offset = script.shadow_offset.unwrap_or([0.0; 2]);
    let model_offset = script
        .models
        .first()
        .map_or_else(|| NIL.to_owned(), |model| vector3(model.offset));
    let mut extra = vec![
        prop("extents", json::string(&vector3(script.extents))),
        prop(
            "centerOfMassOffset",
            json::string(&vector3(script.center_of_mass_offset)),
        ),
        prop(
            "physicsChassisShape",
            json::string(&vector3(script.physics_chassis_shape)),
        ),
        prop("shadowExtents", json::string(&vector2(shadow_extents))),
        prop("shadowOffset", json::string(&vector2(shadow_offset))),
        prop(
            "extentsOffset",
            json::string(&vector2(script.extents_offset)),
        ),
        prop("modelOffset", json::string(&model_offset)),
    ];
    extra.extend(placed_piece_lists(script));
    extra.extend(summary_lists(script));
    extra
}

fn placed_piece_lists(script: &VehicleScript) -> Props {
    vec![
        prop("models", string_array(script.models.iter().map(model_text))),
        prop(
            "attachments",
            string_array(script.attachments.iter().map(attachment_text)),
        ),
        prop("areas", string_array(script.areas.iter().map(area_text))),
        prop("wheels", string_array(script.wheels.iter().map(wheel_text))),
        prop(
            "passengers",
            string_array(script.passengers.iter().map(passenger_text)),
        ),
        prop(
            "physics",
            string_array(script.physics_shapes.iter().map(physics_text)),
        ),
        prop(
            "partsScript",
            string_array(script.parts.iter().map(script_part_text)),
        ),
    ]
}

/// The crawl offsets, steering clamps, flags and lists of names.
fn summary_lists(script: &VehicleScript) -> Props {
    let clamps = STEERING_SPEEDS.map(|speed| seven_decimals(script.steering_clamp_at(speed)));
    let flags = [
        format!("notKillCrops={}", script.not_kill_crops),
        format!("neverSpawnKey={}", script.never_spawn_key),
        format!(
            "useChassisPhysicsCollision={}",
            script.use_chassis_physics_collision
        ),
    ];
    let names = |list: &Option<Vec<String>>| match list {
        Some(items) => items.clone(),
        None => vec![NIL.to_owned()],
    };
    vec![
        prop(
            "crawlOffsets",
            string_array(script.crawl_offsets.iter().map(|v| v.to_string())),
        ),
        prop("steeringClamp", string_array(clamps)),
        prop("flags", string_array(flags)),
        prop("zombieType", string_array(names(&script.zombie_types))),
        prop(
            "specialKeyRing",
            string_array(names(&script.special_key_ring)),
        ),
    ]
}

/// The parts of a vehicle made from the script, its skins and its runtime name (T4, V32).
fn vehicle_extra(vehicle: &VehicleScript) -> Props {
    let parts: Vec<String> = vehicle
        .parts
        .iter()
        .map(|p| part_object(vehicle, p))
        .collect();
    vec![
        prop("parts", json::array(&parts)),
        prop("skins", string_array(vehicle.skins.clone())),
        prop("runtimeScript", json::string(&vehicle.identity.full_name())),
    ]
}
