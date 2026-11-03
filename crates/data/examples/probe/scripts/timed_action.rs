//! Timed action lines (spec timed-actions.md V1; README `timed_action`).

use pz_data::LoadedScripts;
use pz_data::timed_actions::TimedAction;

use crate::dump::{flag, number, object_text, text};

use super::{Props, identity_props, line, optional_text, prop};

const KIND: &str = "timed_action";
const OBJECT_TYPE: &str = "TimedAction";

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    loaded
        .timed_actions
        .actions
        .iter()
        .enumerate()
        .map(|(order, action)| {
            line(
                KIND,
                &action.identity.name,
                order,
                props(action),
                Vec::new(),
            )
        })
        .collect()
}

fn props(action: &TimedAction) -> Props {
    let mut props = identity_props(&action.identity, OBJECT_TYPE);
    props.extend([
        prop("getFullType", text(&action.full_type())),
        prop("getName", text(&action.identity.name)),
        prop("getMetabolics", object_text(&action.metabolics)),
        prop("getTime", number(f64::from(action.time))),
        prop("getSoundTime", object_text(action.sound_time.text())),
        prop("hasMuscleStrain", flag(action.has_muscle_strain())),
        prop("isCantSit", flag(action.cant_sit)),
        prop("isFaceObject", flag(action.face_object)),
    ]);
    let texts = [
        ("getProp1", &action.prop1),
        ("getProp2", &action.prop2),
        ("getActionAnim", &action.action_anim),
        ("getAnimVarKey", &action.anim_var_key),
        ("getAnimVarVal", &action.anim_var_val),
        ("getSound", &action.sound),
        ("getCompletionSound", &action.completion_sound),
    ];
    for (getter, value) in texts {
        props.extend(optional_text(getter, value.as_deref()));
    }
    props
}
