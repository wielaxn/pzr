//! One `model` block applied onto a model (spec models.md M1 to M8).

use crate::items::{read_boolean, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, split_at_first_equals};

use super::attachment::Attachment;

/// M3: the shader of a model that names none.
const DEFAULT_SHADER: &str = "basicEffect";
/// M3: the scale of a model that gives none.
const DEFAULT_SCALE: f32 = 1.0;
/// M7: what `getFullType` shows for a model whose name was lost, after the module.
const LOST_NAME: &str = "null";
const ATTACHMENT_KIND: &str = "attachment";
/// The directory every script file name is reported under; M8 shows the rest in lowercase.
const SCRIPT_DIRECTORY: &str = "media/scripts/";

/// A mesh with a texture, a shader and attachment points, merged from its definitions (M7).
///
/// Settings with no Lua view (`undoCoreScale`, `invertX`, `postProcess`, `animationsMesh`, `cullFace`,
/// `boneWeight`) cannot change what the scripts show and are not stored.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub mesh: Option<String>,
    pub texture: Option<String>,
    pub shader: Option<String>,
    pub is_static: bool,
    pub scale: f32,
    /// M4: in the order their ids first appeared.
    pub attachments: Vec<Attachment>,
}

impl ScriptObject for ModelScript {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        self.switches
    }
}

impl ModelScript {
    /// A model no definition was applied to yet.
    pub fn new(module: &str, name: &str) -> ModelScript {
        ModelScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            mesh: None,
            texture: None,
            shader: None,
            is_static: true,
            scale: DEFAULT_SCALE,
            attachments: Vec::new(),
        }
    }

    /// M7: a definition after the first resets the plain settings (the attachments stay) before it applies.
    fn reset_plain_settings(&mut self) {
        self.mesh = None;
        self.texture = None;
        self.shader = None;
        self.is_static = true;
        self.scale = DEFAULT_SCALE;
    }

    /// M2 to M7: applies one block. The attachments are read before the model's own keys; a bad scale,
    /// attachment id or attachment number removes the model (M6).
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        if self.identity.bodies.len() > 1 {
            self.reset_plain_settings();
        }
        for child in block.children().filter(|c| c.kind() == ATTACHMENT_KIND) {
            self.apply_attachment(child)?;
        }
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            if self.switches.apply(key, value) {
                continue;
            }
            self.apply_entry(&key.to_ascii_lowercase(), value)?;
        }
        Ok(())
    }

    /// M4: the attachment block's id is its header's second word; an id met again changes that attachment.
    fn apply_attachment(&mut self, block: &Block<'_>) -> Result<(), String> {
        let Some(id) = block
            .name()
            .split([' ', '\t'])
            .next()
            .filter(|id| !id.is_empty())
        else {
            return Err("an attachment has no id".to_owned());
        };
        let slot = match self.attachments.iter().position(|a| a.id == id) {
            Some(slot) => slot,
            None => {
                self.attachments.push(Attachment::new(id));
                self.attachments.len() - 1
            }
        };
        self.attachments[slot].apply_block(block)
    }

    /// M3: `key` is lowercase; unknown keys are ignored.
    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "mesh" => self.mesh = Some(value.to_owned()),
            "texture" => self.texture = Some(value.to_owned()),
            "shader" => self.shader = Some(value.to_owned()),
            "static" => self.is_static = read_boolean(value),
            "scale" => {
                self.scale =
                    read_number(value).ok_or_else(|| format!("scale = {value} is not a number"))?;
            }
            _ => {}
        }
        Ok(())
    }

    /// M3: `getTextureName`: the texture, else the mesh name.
    pub fn texture_name(&self) -> Option<&str> {
        self.texture.as_deref().or(self.mesh.as_deref())
    }

    /// M3: `getShaderName`.
    pub fn shader_name(&self) -> &str {
        self.shader.as_deref().unwrap_or(DEFAULT_SHADER)
    }

    /// M7: a name defined more than once loses its `getName`.
    pub fn has_lost_name(&self) -> bool {
        self.identity.bodies.len() > 1
    }

    /// M7, M10: `getFullType`: `<module>.<name>`, or `<module>.null` after M7.
    pub fn full_type(&self) -> String {
        if self.has_lost_name() {
            format!("{}.{LOST_NAME}", self.identity.module)
        } else {
            self.identity.full_name()
        }
    }

    /// M8: `getFileName`: `media/scripts/` and the last definition's path below it, in lowercase.
    pub fn file_name(&self) -> String {
        let path = self
            .identity
            .file_name
            .strip_prefix(SCRIPT_DIRECTORY)
            .unwrap_or(&self.identity.file_name);
        format!("{SCRIPT_DIRECTORY}{}", path.to_lowercase())
    }
}
