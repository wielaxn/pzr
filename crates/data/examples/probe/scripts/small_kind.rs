//! Lines of the small script kinds (spec small-kinds.md M3, N3, K2, K4; README `mannequin`, `sound_timeline`,
//! `animation_mesh`, `physics_shape`, `clock`, `engine_rpm`, `runtime_animation`).

use pz_data::LoadedScripts;
use pz_data::script::Identity;

use crate::dump::{flag, text};

use super::vehicle_text::string_array;
use super::{Props, identity_props, line, optional_text, prop};

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    let kinds = &loaded.small_kinds;
    let mut lines = Vec::new();
    for (order, m) in kinds.mannequins.iter().enumerate() {
        let mut props = identity_props(&m.identity, "Mannequin");
        props.push(prop("getName", text(&m.identity.name)));
        props.push(prop("isFemale", flag(m.female)));
        props.extend(optional_text("getModelScriptName", m.model.as_deref()));
        props.extend(optional_text("getTexture", m.texture.as_deref()));
        props.extend(optional_text("getAnimSet", m.anim_set.as_deref()));
        props.extend(optional_text("getAnimState", m.anim_state.as_deref()));
        props.extend(optional_text("getPose", m.pose.as_deref()));
        props.extend(optional_text("getOutfit", m.outfit.as_deref()));
        lines.push(line(
            "mannequin",
            &m.identity.name,
            order,
            props,
            Props::new(),
        ));
    }
    for (order, t) in kinds.sound_timelines.iter().enumerate() {
        let mut props = identity_props(&t.identity, "SoundTimeline");
        props.push(prop("getEventName", text(&t.identity.name)));
        let mut positions: Vec<String> = t
            .positions
            .iter()
            .map(|(k, p)| format!("{k}={p}"))
            .collect();
        positions.sort();
        let extra = vec![prop("positions", string_array(positions))];
        lines.push(line(
            "sound_timeline",
            &t.identity.name,
            order,
            props,
            extra,
        ));
    }
    lines.extend(base_lines(
        "clock",
        "Clock",
        kinds.clocks.iter().map(|s| &s.identity),
    ));
    lines.extend(base_lines(
        "physics_shape",
        "PhysicsShape",
        kinds.physics_shapes.iter().map(|s| &s.identity),
    ));
    lines.extend(base_lines(
        "animation_mesh",
        "AnimationMesh",
        kinds.animation_meshes.iter().map(|s| &s.identity),
    ));
    lines.extend(base_lines(
        "runtime_animation",
        "RuntimeAnimation",
        kinds.runtime_animations.iter().map(|s| &s.identity),
    ));
    for (order, table) in kinds.engine_rpm_tables.iter().enumerate() {
        let mut props = identity_props(&table.identity, "VehicleEngineRPM");
        props.push(prop("getName", text(&table.identity.name)));
        lines.push(line(
            "engine_rpm",
            &table.identity.name,
            order,
            props,
            Props::new(),
        ));
    }
    lines
}

/// K2: kinds whose Lua view shows only the base getters of a script.
fn base_lines<'a>(
    kind: &str,
    object_type: &str,
    identities: impl Iterator<Item = &'a Identity>,
) -> Vec<String> {
    identities
        .enumerate()
        .map(|(order, identity)| {
            line(
                kind,
                &identity.name,
                order,
                identity_props(identity, object_type),
                Props::new(),
            )
        })
        .collect()
}
