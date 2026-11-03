//! The small script kinds (spec `spec/data/small-kinds.md`): mannequins and sound timelines, which Lua can see,
//! and clocks, physics shapes, animation meshes, engine RPM tables and runtime animations, which only rendering,
//! physics and sound will use.
//!
//! All seven are read the same way: [`KindReader`] holds the scripts of one kind, [`SmallKindReaders`] feeds every
//! module block to the seven of them and [`SmallKindCatalog`] has the lists (K4).

mod animation_mesh;
mod clock;
mod engine_rpm;
mod mannequin;
mod physics_shape;
mod runtime_animation;
mod sound_timeline;

pub use animation_mesh::AnimationMesh;
pub use clock::{Clock, ClockHand};
pub use engine_rpm::{EngineRpmStage, EngineRpmTable};
pub use mannequin::Mannequin;
pub use physics_shape::PhysicsShapeScript;
pub use runtime_animation::{FrameCommand, RuntimeAnimation};
pub use sound_timeline::SoundTimeline;

use crate::script::{
    Block, DefinitionOrigin, LoadProblem, ScriptObject, ScriptRegistry, name_without_kind_word,
    read_generic_block,
};

/// A script kind read by [`KindReader`].
pub trait SmallScript: ScriptObject {
    /// The block kind word (`mannequin`, `soundTimeline`, ...).
    const KIND: &'static str;

    /// A script no definition was applied to yet.
    fn new(module: &str, name: &str) -> Self;

    /// K1, K3: applies one definition (the identity already lists it); an error removes the script.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String>;
}

/// Collects the scripts of one small kind in load order.
pub struct KindReader<T: SmallScript> {
    registry: ScriptRegistry<T>,
}

impl<T: SmallScript> Default for KindReader<T> {
    fn default() -> Self {
        KindReader {
            registry: ScriptRegistry::new(T::KIND),
        }
    }
}

impl<T: SmallScript> KindReader<T> {
    /// Reads the blocks of this kind in one module block. K1: the name is the header after the exact kind word,
    /// which is removed everywhere in it; the block is read again with the generic block rules.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module.children().filter(|b| b.kind() == T::KIND) {
            let name = name_without_kind_word(block.header, T::KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || T::new(module_name, &name),
                |script| match read_generic_block(block.text) {
                    Some(reread) => script.apply_block(&reread),
                    None => Err("the definition holds no block".to_owned()),
                },
            );
        }
    }

    /// The scripts that loaded, in list order (hash order of the names).
    pub fn finish(self) -> (Vec<T>, Vec<LoadProblem>) {
        self.registry.finish()
    }
}

/// The lists of the seven kinds (K4).
#[derive(Debug, Clone, Default)]
pub struct SmallKindCatalog {
    /// M3: sorted by name ignoring case.
    pub mannequins: Vec<Mannequin>,
    pub sound_timelines: Vec<SoundTimeline>,
    pub clocks: Vec<Clock>,
    pub physics_shapes: Vec<PhysicsShapeScript>,
    pub animation_meshes: Vec<AnimationMesh>,
    pub engine_rpm_tables: Vec<EngineRpmTable>,
    pub runtime_animations: Vec<RuntimeAnimation>,
    pub problems: Vec<LoadProblem>,
}

impl SmallKindCatalog {
    /// `getMannequinScript(name)`.
    pub fn mannequin(&self, name: &str) -> Option<&Mannequin> {
        self.mannequins.iter().find(|m| m.identity.name == name)
    }

    /// `getSoundTimeline(name)`.
    pub fn sound_timeline(&self, name: &str) -> Option<&SoundTimeline> {
        self.sound_timelines
            .iter()
            .find(|t| t.identity.name == name)
    }
}

/// The scripts of one reader; its problems are added to `problems`.
fn take<T: SmallScript>(reader: KindReader<T>, problems: &mut Vec<LoadProblem>) -> Vec<T> {
    let (scripts, found) = reader.finish();
    problems.extend(found);
    scripts
}

/// The readers of the seven kinds, fed module by module.
#[derive(Default)]
pub struct SmallKindReaders {
    mannequins: KindReader<Mannequin>,
    sound_timelines: KindReader<SoundTimeline>,
    clocks: KindReader<Clock>,
    physics_shapes: KindReader<PhysicsShapeScript>,
    animation_meshes: KindReader<AnimationMesh>,
    engine_rpm_tables: KindReader<EngineRpmTable>,
    runtime_animations: KindReader<RuntimeAnimation>,
}

impl SmallKindReaders {
    /// Gives one module block to every reader.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        self.mannequins.read_module(module, origin);
        self.sound_timelines.read_module(module, origin);
        self.clocks.read_module(module, origin);
        self.physics_shapes.read_module(module, origin);
        self.animation_meshes.read_module(module, origin);
        self.engine_rpm_tables.read_module(module, origin);
        self.runtime_animations.read_module(module, origin);
    }

    /// The lists; the mannequins are sorted by name ignoring case (M3).
    pub fn finish(self) -> SmallKindCatalog {
        let mut problems = Vec::new();
        let mut mannequins = take(self.mannequins, &mut problems);
        mannequins.sort_by_cached_key(|m| m.identity.name.to_lowercase());
        let sound_timelines = take(self.sound_timelines, &mut problems);
        let clocks = take(self.clocks, &mut problems);
        let physics_shapes = take(self.physics_shapes, &mut problems);
        let animation_meshes = take(self.animation_meshes, &mut problems);
        let engine_rpm_tables = take(self.engine_rpm_tables, &mut problems);
        let runtime_animations = take(self.runtime_animations, &mut problems);
        SmallKindCatalog {
            mannequins,
            sound_timelines,
            clocks,
            physics_shapes,
            animation_meshes,
            engine_rpm_tables,
            runtime_animations,
            problems,
        }
    }
}

#[cfg(test)]
mod tests;
