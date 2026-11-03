//! Runtime animation scripts (spec small-kinds.md B1). Source only: the effect of the commands is not specified.

use crate::items::read_integer;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

const COPY_FRAME: &str = "CopyFrame";
const COPY_FRAMES: &str = "CopyFrames";

/// One step of building an animation clip from frames of existing clips.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameCommand {
    CopyFrame {
        frame: i32,
        source: String,
        source_frame: i32,
    },
    CopyFrames {
        frame: i32,
        source: String,
        first_source_frame: i32,
        last_source_frame: i32,
    },
}

/// An animation clip built from frames of other clips.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeAnimation {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub commands: Vec<FrameCommand>,
}

impl ScriptObject for RuntimeAnimation {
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

impl SmallScript for RuntimeAnimation {
    const KIND: &'static str = "animation";

    fn new(module: &str, name: &str) -> RuntimeAnimation {
        RuntimeAnimation {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            commands: Vec::new(),
        }
    }

    /// B1: the commands in the order of their blocks; a repeated definition starts again.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.commands.clear();
        for (key, value) in nested_entries(block) {
            self.switches.apply(key, value);
        }
        for child in block.children() {
            match child.kind() {
                COPY_FRAME => self.commands.push(read_copy_frame(child)),
                COPY_FRAMES => self.commands.push(read_copy_frames(child)),
                _ => {}
            }
        }
        Ok(())
    }
}

fn whole_number(value: &str) -> i32 {
    read_integer(value).unwrap_or(0)
}

fn read_copy_frame(block: &Block<'_>) -> FrameCommand {
    let (mut frame, mut source, mut source_frame) = (0, String::new(), 0);
    for (key, value) in nested_entries(block) {
        match key.to_ascii_lowercase().as_str() {
            "frame" => frame = whole_number(value),
            "source" => source = value.to_owned(),
            "sourceframe" => source_frame = whole_number(value),
            _ => {}
        }
    }
    FrameCommand::CopyFrame {
        frame,
        source,
        source_frame,
    }
}

fn read_copy_frames(block: &Block<'_>) -> FrameCommand {
    let (mut frame, mut source, mut first, mut last) = (0, String::new(), 0, 0);
    for (key, value) in nested_entries(block) {
        match key.to_ascii_lowercase().as_str() {
            "frame" => frame = whole_number(value),
            "source" => source = value.to_owned(),
            "sourceframe1" => first = whole_number(value),
            "sourceframe2" => last = whole_number(value),
            _ => {}
        }
    }
    FrameCommand::CopyFrames {
        frame,
        source,
        first_source_frame: first,
        last_source_frame: last,
    }
}
