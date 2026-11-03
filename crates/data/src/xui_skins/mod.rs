//! UI skins: `xuiSkin` scripts merged by name, built with their imports into skins of entity styles, style tables
//! and colours, and the `xuiConfig` registry of style variables (spec `spec/data/xui-skins.md`).
//!
//! [`SkinReader`] is fed module by module like every script reader; [`SkinReader::finish`] reads the registry,
//! builds every skin in module `Base` and gives the [`SkinCatalog`]. A failure while building (an unknown import, an
//! unregistered variable) is kept in [`SkinCatalog::build_error`]: the world cannot start (K11).
//! The names an entity recipe shows come from the skin ([`SkinTexts`], K19).

mod color;
mod entity_ui;
mod java_text;
mod script;
mod skin;
#[cfg(test)]
mod tests;
mod texts;
mod variables;

pub use color::{Color, system_color, system_colors};
pub use entity_ui::{ComponentScript, ComponentStyle, EntityStyle, EntityUiScript};
pub use java_text::{double_text, float_text};
pub use script::{SkinScript, StyleClassScript, StylePairs};
pub use skin::{Skin, Style, StyleClass, VARIABLE_UI_ORDER, build_skin};
pub use texts::{DEFAULT_ENTITY_NAME_KEY, SkinTexts};
pub use variables::{
    ColorScope, StyleVariable, UI_FONTS, VariableRegistry, VariableType, is_font, read_double,
};

use crate::script::{
    Block, DefinitionOrigin, Identity, LoadProblem, ScriptObject, ScriptRegistry, ScriptSwitches,
    name_without_kind_word, read_generic_block,
};

const SKIN_KIND: &str = "xuiSkin";
const CONFIG_KIND: &str = "xuiConfig";
/// K1: only skins in this module are built.
const SKIN_MODULE: &str = "Base";
/// K16: the skin an unknown name gives.
pub const DEFAULT_SKIN_NAME: &str = "default";

/// A `xuiConfig` script: the variable registry (K13).
struct ConfigScript {
    identity: Identity,
    registry: VariableRegistry,
}

impl ScriptObject for ConfigScript {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        ScriptSwitches::default()
    }
}

/// The skin scripts, the built skins and the variable registry.
#[derive(Debug, Clone, Default)]
pub struct SkinCatalog {
    /// Every skin script (any module), in list order.
    pub scripts: Vec<SkinScript>,
    /// K9: the skins built from the scripts in module `Base`.
    pub skins: Vec<Skin>,
    pub registry: VariableRegistry,
    /// K11: why the skins could not be built; the world does not load.
    pub build_error: Option<String>,
    pub problems: Vec<LoadProblem>,
}

impl SkinCatalog {
    /// The skin script of a name.
    pub fn script(&self, name: &str) -> Option<&SkinScript> {
        self.scripts.iter().find(|s| s.identity.name == name)
    }

    /// The built skin of exactly this name.
    pub fn skin(&self, name: &str) -> Option<&Skin> {
        self.skins.iter().find(|s| s.name == name)
    }

    /// K16: `XuiManager.GetSkin(name)`: the skin of that name, or the default skin for an unknown or missing name.
    pub fn skin_or_default(&self, name: Option<&str>) -> Option<&Skin> {
        name.and_then(|n| self.skin(n))
            .or_else(|| self.skin(DEFAULT_SKIN_NAME))
    }
}

/// Reads `xuiSkin` and `xuiConfig` blocks.
pub struct SkinReader {
    skins: ScriptRegistry<SkinScript>,
    configs: ScriptRegistry<ConfigScript>,
}

impl Default for SkinReader {
    fn default() -> Self {
        SkinReader {
            skins: ScriptRegistry::new(SKIN_KIND),
            configs: ScriptRegistry::new(CONFIG_KIND),
        }
    }
}

impl SkinReader {
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.skins.note_module(module_name);
        self.configs.note_module(module_name);
        for block in module.children() {
            match block.kind() {
                SKIN_KIND => self.read_skin(module_name, block, origin),
                CONFIG_KIND => self.read_config(module_name, block, origin),
                _ => {}
            }
        }
    }

    fn read_skin(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let name = name_without_kind_word(block.header, SKIN_KIND);
        self.skins.define(
            (module, &name),
            block.text,
            origin,
            || SkinScript::new(module, &name),
            |script| match read_generic_block(block.text) {
                Some(reread) => script.apply_block(&reread),
                None => Err("the definition holds no block".to_owned()),
            },
        );
    }

    fn read_config(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let name = name_without_kind_word(block.header, CONFIG_KIND);
        self.configs.define(
            (module, &name),
            block.text,
            origin,
            || ConfigScript {
                identity: Identity::new(module, &name),
                registry: VariableRegistry::default(),
            },
            |config| match read_generic_block(block.text) {
                Some(reread) => config.registry.apply_block(&reread),
                None => Err("the definition holds no block".to_owned()),
            },
        );
    }

    /// K9, K11: reads the registry, then builds each skin in module `Base` from the scripts.
    pub fn finish(self) -> SkinCatalog {
        let (scripts, mut problems) = self.skins.finish();
        let (configs, config_problems) = self.configs.finish();
        problems.extend(config_problems);
        let mut registry = VariableRegistry::default();
        for config in &configs {
            registry.merge(&config.registry);
        }
        let mut catalog = SkinCatalog {
            scripts,
            registry,
            problems,
            ..SkinCatalog::default()
        };
        match build_all(&catalog.scripts, &catalog.registry) {
            Ok(skins) => catalog.skins = skins,
            Err(reason) => catalog.build_error = Some(reason),
        }
        catalog
    }
}

fn build_all(scripts: &[SkinScript], registry: &VariableRegistry) -> Result<Vec<Skin>, String> {
    let base: Vec<&SkinScript> = scripts
        .iter()
        .filter(|s| s.identity.module == SKIN_MODULE)
        .collect();
    base.iter()
        .map(|script| build_skin(script, &base, registry))
        .collect()
}
