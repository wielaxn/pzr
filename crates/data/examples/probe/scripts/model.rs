//! Model lines (spec models.md M10; README `model`).

use pz_data::LoadedScripts;
use pz_data::model_scripts::{Attachment, ModelScript};

use crate::dump::{flag, number, text};
use crate::json;

use super::{Props, identity_props, line, optional_text, prop, seven_decimals};

const KIND: &str = "model";
const OBJECT_TYPE: &str = "Model";
/// How the dump writes an attachment without a bone.
const NO_BONE: &str = "nil";

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    loaded
        .models
        .models
        .iter()
        .enumerate()
        .map(|(order, model)| {
            let attachments: Vec<String> = model
                .attachments
                .iter()
                .map(|a| json::string(&attachment_text(a)))
                .collect();
            let extra = vec![prop("attachments", json::array(&attachments))];
            line(KIND, &model.identity.name, order, props(model), extra)
        })
        .collect()
}

fn props(model: &ModelScript) -> Props {
    let mut props = identity_props(&model.identity, OBJECT_TYPE);
    props.extend([
        prop("getAttachmentCount", number(model.attachments.len() as f64)),
        prop("getFileName", text(&model.file_name())),
        prop("getFullType", text(&model.full_type())),
        prop("getShaderName", text(model.shader_name())),
        prop("isStatic", flag(model.is_static)),
    ]);
    if !model.has_lost_name() {
        props.push(prop("getName", text(&model.identity.name)));
    }
    props.extend(optional_text("getMeshName", model.mesh.as_deref()));
    props.extend(optional_text("getTextureName", model.texture_name()));
    props
}

/// `<id>|<bone or nil>|<offset x y z>|<rotate x y z>|<scale>`.
fn attachment_text(attachment: &Attachment) -> String {
    let triple = |v: [f32; 3]| v.map(seven_decimals).join(" ");
    format!(
        "{}|{}|{}|{}|{}",
        attachment.id,
        attachment.bone.as_deref().unwrap_or(NO_BONE),
        triple(attachment.offset),
        triple(attachment.rotate),
        seven_decimals(attachment.scale)
    )
}
