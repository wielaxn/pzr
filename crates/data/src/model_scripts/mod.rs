//! Model scripts (spec `spec/data/models.md`): `model` blocks merged into meshes with textures, shaders and
//! attachment points, listed in hash order.
//!
//! [`ModelReader::read_module`] takes the module blocks of every script file in load order;
//! [`ModelReader::finish`] gives the [`ModelCatalog`] (M9).

mod attachment;
mod model;

pub use attachment::Attachment;
pub use model::ModelScript;

use crate::script::{
    Block, DefinitionOrigin, LoadProblem, ScriptRegistry, name_without_kind_word,
    read_generic_block,
};

const MODEL_KIND: &str = "model";

/// The loaded models in list order (M9).
#[derive(Debug, Clone, Default)]
pub struct ModelCatalog {
    pub models: Vec<ModelScript>,
    pub problems: Vec<LoadProblem>,
}

/// Collects model definitions in load order.
pub struct ModelReader {
    registry: ScriptRegistry<ModelScript>,
}

impl Default for ModelReader {
    fn default() -> Self {
        ModelReader {
            registry: ScriptRegistry::new(MODEL_KIND),
        }
    }
}

impl ModelReader {
    /// Reads the `model` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module.children().filter(|b| b.kind() == MODEL_KIND) {
            let name = name_without_kind_word(block.header, MODEL_KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || ModelScript::new(module_name, &name),
                // script-kinds S10: the block is read again with the generic block rules, which skip the
                // character after an attachment's closing brace.
                |model| match read_generic_block(block.text) {
                    Some(reread) => model.apply_block(&reread),
                    None => Err("the definition holds no block".to_owned()),
                },
            );
        }
    }

    /// The models that loaded, in list order.
    pub fn finish(self) -> ModelCatalog {
        let (models, problems) = self.registry.finish();
        ModelCatalog { models, problems }
    }
}

#[cfg(test)]
mod tests;
