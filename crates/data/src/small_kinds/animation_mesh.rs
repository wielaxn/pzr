//! Animation mesh scripts (spec small-kinds.md A1). Source only: no Lua view of the values.

use crate::items::read_boolean;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

/// A skinned mesh and the folders its animations are loaded from.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationMesh {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub mesh_file: Option<String>,
    pub animation_directories: Vec<String>,
    pub animation_prefixes: Vec<String>,
    pub keep_mesh_animations: bool,
    pub post_process: Option<String>,
}

impl ScriptObject for AnimationMesh {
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

impl SmallScript for AnimationMesh {
    const KIND: &'static str = "animationsMesh";

    fn new(module: &str, name: &str) -> AnimationMesh {
        AnimationMesh {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            mesh_file: None,
            animation_directories: Vec::new(),
            animation_prefixes: Vec::new(),
            keep_mesh_animations: false,
            post_process: None,
        }
    }

    /// A1: a repeated definition clears the mesh file and both lists, not the two other settings.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        if self.identity.bodies.len() > 1 {
            self.mesh_file = None;
            self.animation_directories.clear();
            self.animation_prefixes.clear();
        }
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            match key.to_ascii_lowercase().as_str() {
                "meshfile" => self.mesh_file = Some(value.to_owned()),
                "animationdirectory" => self.animation_directories.push(value.to_owned()),
                "animationprefix" => self.animation_prefixes.push(value.to_owned()),
                "keepmeshanimations" => self.keep_mesh_animations = read_boolean(value),
                "postprocess" => self.post_process = Some(value.to_owned()),
                _ => {}
            }
        }
        Ok(())
    }
}
