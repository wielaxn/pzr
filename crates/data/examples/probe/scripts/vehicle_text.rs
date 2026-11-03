//! The texts of vehicle and template lines: lists of placed pieces and parts (spec vehicles.md V9 to V12, A1, A2,
//! P2, T3, T4, Y1; README `vehicle`, `vehicle_template`).

use pz_data::vehicle_scripts::{
    Area, Attachment, CLOSE_SOUND, OPEN_SOUND, PUT_SOUND, PartAnim, PhysicsShape, Position,
    TAKE_SOUND, VehicleModel, VehiclePart, VehicleScript, Wheel,
};

use crate::json;

use super::seven_decimals;

/// How the dump writes a value that is none.
const NIL: &str = "nil";
/// A2: Lua always shows an attachment's scale as 1.
const SCALE_OF_ATTACHMENT: f32 = 1.0;

pub fn vector3(values: [f32; 3]) -> String {
    values.map(seven_decimals).join(" ")
}

pub fn vector2(values: [f32; 2]) -> String {
    values.map(seven_decimals).join(" ")
}

fn or_nil(value: Option<&str>) -> &str {
    value.unwrap_or(NIL)
}

/// `<id>|<file>|<scale>|<offset>|<rotate>|<parent>|<self>`.
pub fn model_text(model: &VehicleModel) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        or_nil(model.id.as_deref()),
        or_nil(model.file.as_deref()),
        seven_decimals(model.scale),
        vector3(model.offset),
        vector3(model.rotate),
        or_nil(model.attachment_parent.as_deref()),
        or_nil(model.attachment_self.as_deref())
    )
}

/// `<id>|<bone>|<offset>|<rotate>|<scale>|<canAttach joined by ;>|<zoffset>|<updateConstraint>`.
pub fn attachment_text(attachment: &Attachment) -> String {
    let can_attach = attachment
        .can_attach
        .as_ref()
        .map_or_else(|| NIL.to_owned(), |list| list.join(";"));
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        or_nil(attachment.id.as_deref()),
        or_nil(attachment.bone.as_deref()),
        vector3(attachment.offset),
        vector3(attachment.rotate),
        seven_decimals(SCALE_OF_ATTACHMENT),
        can_attach,
        seven_decimals(attachment.z_offset),
        attachment.update_constraint
    )
}

/// `<id>|x|y|w|h`.
pub fn area_text(area: &Area) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        or_nil(area.id.as_deref()),
        seven_decimals(area.x),
        seven_decimals(area.y),
        seven_decimals(area.w),
        seven_decimals(area.h)
    )
}

/// `<id>|<offset>`.
pub fn wheel_text(wheel: &Wheel) -> String {
    format!("{}|{}", or_nil(wheel.id.as_deref()), vector3(wheel.offset))
}

fn position_text(position: &Position) -> String {
    format!(
        "{},{},{},{}",
        or_nil(position.id.as_deref()),
        vector3(position.offset),
        vector3(position.rotate),
        or_nil(position.area.as_deref())
    )
}

/// `<id>|<positions joined by ;>`.
pub fn passenger_text(passenger: &pz_data::vehicle_scripts::Passenger) -> String {
    let positions: Vec<String> = passenger.positions.iter().map(position_text).collect();
    format!(
        "{}|{}",
        or_nil(passenger.id.as_deref()),
        positions.join(";")
    )
}

/// `<box|sphere|mesh>|<offset>|<extents>|<rotate>|<radius>|<script>`.
pub fn physics_text(shape: &PhysicsShape) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        shape.kind.text(),
        vector3(shape.offset),
        vector3(shape.extents),
        vector3(shape.rotate),
        seven_decimals(shape.radius),
        or_nil(shape.shape_script.as_deref())
    )
}

/// `<id>|<mechanicArea>|<durability>|<mechanicRequireKey>|<repairMechanic>|<model count>`.
pub fn script_part_text(part: &VehiclePart) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        or_nil(part.id.as_deref()),
        or_nil(part.mechanic_area.as_deref()),
        seven_decimals(part.durability),
        part.mechanic_require_key,
        part.repair_mechanic,
        part.models.len()
    )
}

/// The part of a vehicle made from the script (T4) as the dump's object of texts.
pub fn part_object(script: &VehicleScript, part: &VehiclePart) -> String {
    let text = |value: &str| json::string(value);
    let flag = |value: bool| json::string(&value.to_string());
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut put = |name: &str, value: String| fields.push((name.to_owned(), value));
    if let Some(id) = part.id.as_deref() {
        put("id", text(id));
    }
    put("area", text(or_nil(part.area.as_deref())));
    put("category", text(or_nil(part.category.as_deref())));
    put("mechanicArea", text(or_nil(part.mechanic_area.as_deref())));
    let item_types = part
        .item_types_for(script.mechanic_type)
        .map_or_else(|| NIL.to_owned(), |items| items.join(";"));
    put("itemType", text(&item_types));
    put("specificItem", flag(part.specific_item));
    let parent = script.parent_of(part).and_then(|p| p.id.as_deref());
    put("parent", text(or_nil(parent)));
    put("childCount", text(&script.child_count(part).to_string()));
    put("setAllModelsVisible", flag(part.set_all_models_visible));
    let wheel_index = part
        .wheel
        .as_deref()
        .map_or(-1, |id| script.wheel_index(id));
    put("wheelIndex", text(&wheel_index.to_string()));
    put("durability", text(&seven_decimals(part.durability)));
    put("mechanicRequireKey", flag(part.mechanic_require_key));
    put("repairMechanic", flag(part.repair_mechanic));
    put("trunk", flag(part.is_trunk()));
    put("seat", flag(script.is_seat(part)));
    put("door", flag(part.is_door));
    let window = part
        .window
        .map_or_else(|| NIL.to_owned(), |openable| openable.to_string());
    put("window", text(&window));
    if let Some(container) = &part.container {
        put("container", text(&container_text(container)));
    }
    put("models", string_array(part.models.iter().map(model_text)));
    put("tables", string_array(table_texts(part)));
    put("functions", string_array(function_texts(part)));
    put("anims", string_array(anim_ids(&part.anims)));
    json::object(&fields)
}

/// `<capacity>|<content type>|<seat number>|<open>|<close>|<put>|<take>`.
fn container_text(container: &pz_data::vehicle_scripts::Container) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        container.capacity,
        or_nil(container.content_type.as_deref()),
        container.seat_index,
        or_nil(container.sound(OPEN_SOUND)),
        or_nil(container.sound(CLOSE_SOUND)),
        or_nil(container.sound(PUT_SOUND)),
        or_nil(container.sound(TAKE_SOUND))
    )
}

fn table_texts(part: &VehiclePart) -> Vec<String> {
    part.tables
        .iter()
        .map(|(name, table)| format!("{name}={{{}}}", table.dump_text()))
        .collect()
}

fn function_texts(part: &VehiclePart) -> Vec<String> {
    part.lua_functions
        .iter()
        .map(|(name, function)| format!("{name}={function}"))
        .collect()
}

fn anim_ids(anims: &[PartAnim]) -> Vec<String> {
    let mut ids: Vec<String> = anims.iter().filter_map(|a| a.id.clone()).collect();
    ids.sort();
    ids
}

/// A JSON array of strings.
pub fn string_array(texts: impl IntoIterator<Item = String>) -> String {
    let encoded: Vec<String> = texts.into_iter().map(|t| json::string(&t)).collect();
    json::array(&encoded)
}
