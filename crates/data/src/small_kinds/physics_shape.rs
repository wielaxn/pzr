//! Physics shape scripts (spec small-kinds.md H1). Source only: no Lua view of the values.

use crate::items::{read_boolean, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

/// H1: `translate` and `rotate` are cut at single spaces and need this many pieces.
const VECTOR_PIECES: usize = 3;
/// H1: the scale of a shape that gives none.
const DEFAULT_SCALE: f32 = 1.0;
/// H1: the factor `undoCoreScale` multiplies the final scale by.
const UNDO_CORE_SCALE_FACTOR: f32 = 0.666_666_7;

/// A collision mesh of a map object (the vehicles name these in their `physics mesh` blocks).
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsShapeScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// File and mesh name: `physics/ramp10|Segment1`.
    pub mesh: Option<String>,
    pub translate: [f32; 3],
    pub rotate: [f32; 3],
    /// The scale as written, before `undoCoreScale`.
    pub scale: f32,
    pub all_meshes: bool,
    pub post_process: Option<String>,
    pub undo_core_scale: bool,
}

impl ScriptObject for PhysicsShapeScript {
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

impl SmallScript for PhysicsShapeScript {
    const KIND: &'static str = "physicsShape";

    fn new(module: &str, name: &str) -> PhysicsShapeScript {
        PhysicsShapeScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            mesh: None,
            translate: [0.0; 3],
            rotate: [0.0; 3],
            scale: DEFAULT_SCALE,
            all_meshes: false,
            post_process: None,
            undo_core_scale: false,
        }
    }

    /// H1: nothing is reset between definitions. A vector with a missing piece, or a scale that is not a number,
    /// drops the script.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            match key.to_ascii_lowercase().as_str() {
                "mesh" => self.mesh = Some(value.to_owned()),
                "translate" => self.translate = three_pieces(key, value)?,
                "rotate" => self.rotate = three_pieces(key, value)?,
                "scale" => {
                    self.scale = read_number(value)
                        .ok_or_else(|| format!("scale = {value} is not a number"))?;
                }
                "allmeshes" => self.all_meshes = read_boolean(value),
                "postprocess" => self.post_process = Some(value.to_owned()),
                "undocorescale" => self.undo_core_scale = read_boolean(value),
                _ => {}
            }
        }
        Ok(())
    }
}

impl PhysicsShapeScript {
    /// H1: the scale the shape is used with: `undoCoreScale` multiplies it by 0.6666667.
    pub fn final_scale(&self) -> f32 {
        if self.undo_core_scale {
            self.scale * UNDO_CORE_SCALE_FACTOR
        } else {
            self.scale
        }
    }
}

/// H1: three pieces cut at single spaces; a piece that is not a number reads as 0, a missing piece is an error.
fn three_pieces(key: &str, value: &str) -> Result<[f32; 3], String> {
    let pieces: Vec<&str> = value.split(' ').collect();
    if pieces.len() < VECTOR_PIECES {
        return Err(format!("{key} = {value} has fewer than three pieces"));
    }
    let mut numbers = [0.0; VECTOR_PIECES];
    for (slot, piece) in numbers.iter_mut().zip(pieces) {
        *slot = read_number(piece).unwrap_or(0.0);
    }
    Ok(numbers)
}
