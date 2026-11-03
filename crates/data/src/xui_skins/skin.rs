//! Building a skin from its script and the scripts it imports (spec xui-skins.md K9 to K12), and the lookups Lua
//! makes on a built skin (K16 to K18).

use crate::hashing::in_hash_order;

use super::color::{Color, system_color};
use super::entity_ui::EntityStyle;
use super::script::{SkinScript, StylePairs};
use super::variables::{ColorScope, StyleVariable, VariableRegistry};

/// K18: the order number every variable reports.
pub const VARIABLE_UI_ORDER: i32 = 1000;

/// The variables of one style of a Lua widget class, in the style's own order (K12).
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub class: String,
    /// None for the class's default style.
    pub alias: Option<String>,
    pub variables: Vec<StyleVariable>,
}

impl Style {
    /// `getVar(name)`.
    pub fn variable(&self, name: &str) -> Option<&StyleVariable> {
        self.variables.iter().find(|v| v.name == name)
    }

    /// K12: for each pair, in the hash order of the keys, the variable is created on first use and gets the
    /// pair's text; a pair with no value clears it. An unregistered name fails the build (K13).
    fn apply_pairs(
        &mut self,
        pairs: &StylePairs,
        registry: &VariableRegistry,
    ) -> Result<(), String> {
        let keys: Vec<&str> = pairs.iter().map(|(key, _)| key.as_str()).collect();
        for at in in_hash_order(&keys) {
            let (key, value) = &pairs[at];
            let own = match self.variables.iter().position(|v| &v.name == key) {
                Some(found) => found,
                None => {
                    let var_type = registry
                        .type_of(key)
                        .ok_or_else(|| format!("Variable '{key}' is not registered or key typo"))?;
                    self.variables.push(StyleVariable {
                        name: key.clone(),
                        var_type,
                        text: None,
                    });
                    self.variables.len() - 1
                }
            };
            self.variables[own].text.clone_from(value);
        }
        Ok(())
    }
}

/// The styles of one Lua widget class in a built skin: always a default style (possibly empty) and the named ones.
#[derive(Debug, Clone, PartialEq)]
pub struct StyleClass {
    pub class: String,
    pub default: Style,
    pub named: Vec<(String, Style)>,
}

/// A built skin.
#[derive(Debug, Clone)]
pub struct Skin {
    pub name: String,
    pub colors: Vec<(String, Color)>,
    pub default_entity: EntityStyle,
    pub entities: Vec<(String, EntityStyle)>,
    pub styles: Vec<StyleClass>,
}

/// K9: builds the skin of `script`, importing the scripts it names (not transitively).
pub fn build_skin(
    script: &SkinScript,
    all_scripts: &[&SkinScript],
    registry: &VariableRegistry,
) -> Result<Skin, String> {
    let sources = sources_of(script, all_scripts)?;
    let mut skin = Skin {
        name: script.identity.name.clone(),
        colors: Vec::new(),
        default_entity: EntityStyle::default(),
        entities: Vec::new(),
        styles: Vec::new(),
    };
    skin.merge_colors(&sources);
    for source in &sources {
        skin.default_entity.apply(&source.default_entity);
        skin.apply_default_styles(source, registry)?;
    }
    for source in &sources {
        skin.apply_entity_styles(source);
        skin.apply_named_styles(source, registry)?;
    }
    Ok(skin)
}

/// K9: the import scripts in import order, then the skin's own script.
fn sources_of<'s>(
    script: &'s SkinScript,
    all_scripts: &[&'s SkinScript],
) -> Result<Vec<&'s SkinScript>, String> {
    let mut sources = Vec::new();
    for import in &script.imports {
        let found = all_scripts.iter().find(|s| &s.identity.name == import);
        let found = found.ok_or_else(|| {
            format!(
                "Import skin '{import}' not found for skin: {}",
                script.identity.name
            )
        })?;
        sources.push(*found);
    }
    sources.push(script);
    Ok(sources)
}

impl Skin {
    /// K9 step 1: all colours of each import script, then the skin's own, replace by name.
    fn merge_colors(&mut self, sources: &[&SkinScript]) {
        for (name, color) in sources.iter().flat_map(|s| s.colors.iter()) {
            match self.colors.iter_mut().find(|(n, _)| n == name) {
                Some((_, own)) => *own = *color,
                None => self.colors.push((name.clone(), *color)),
            }
        }
    }

    fn class_index(&mut self, class: &str) -> usize {
        match self.styles.iter().position(|c| c.class == class) {
            Some(at) => at,
            None => {
                let empty = Style {
                    class: class.to_owned(),
                    alias: None,
                    variables: Vec::new(),
                };
                self.styles.push(StyleClass {
                    class: class.to_owned(),
                    default: empty,
                    named: Vec::new(),
                });
                self.styles.len() - 1
            }
        }
    }

    /// K9 step 3: the default style block of each class of the script is applied to the class's default style.
    fn apply_default_styles(
        &mut self,
        source: &SkinScript,
        registry: &VariableRegistry,
    ) -> Result<(), String> {
        for class_script in &source.styles {
            let at = self.class_index(&class_script.class);
            self.styles[at]
                .default
                .apply_pairs(&class_script.default, registry)?;
        }
        Ok(())
    }

    /// K9 step 4: the named entity styles of the script, in the hash order of the aliases. A new one starts as a
    /// copy of the default entity style as it is now.
    fn apply_entity_styles(&mut self, source: &SkinScript) {
        let aliases: Vec<&str> = source
            .entities
            .iter()
            .map(|(alias, _)| alias.as_str())
            .collect();
        for at in in_hash_order(&aliases) {
            let (alias, script) = &source.entities[at];
            self.named_entity_style(alias).apply(script);
        }
    }

    fn named_entity_style(&mut self, alias: &str) -> &mut EntityStyle {
        let at = match self.entities.iter().position(|(name, _)| name == alias) {
            Some(at) => at,
            None => {
                self.entities
                    .push((alias.to_owned(), self.default_entity.clone()));
                self.entities.len() - 1
            }
        };
        &mut self.entities[at].1
    }

    /// K9 step 5: for each class and alias of the script, the named style (created as a copy of the class's
    /// default style as it is now) takes the variables of the block.
    fn apply_named_styles(
        &mut self,
        source: &SkinScript,
        registry: &VariableRegistry,
    ) -> Result<(), String> {
        for class_script in &source.styles {
            let at = self.class_index(&class_script.class);
            let aliases: Vec<&str> = class_script
                .named
                .iter()
                .map(|(alias, _)| alias.as_str())
                .collect();
            for named_at in in_hash_order(&aliases) {
                let (alias, pairs) = &class_script.named[named_at];
                self.named_style(at, alias).apply_pairs(pairs, registry)?;
            }
        }
        Ok(())
    }

    fn named_style(&mut self, class_at: usize, alias: &str) -> &mut Style {
        let class = &mut self.styles[class_at];
        let at = match class.named.iter().position(|(name, _)| name == alias) {
            Some(at) => at,
            None => {
                let mut copy = class.default.clone();
                copy.alias = Some(alias.to_owned());
                class.named.push((alias.to_owned(), copy));
                class.named.len() - 1
            }
        };
        &mut class.named[at].1
    }

    /// K17: no alias, or an alias with no named style, gives the default entity style.
    pub fn entity_style(&self, alias: Option<&str>) -> &EntityStyle {
        alias
            .and_then(|alias| self.entities.iter().find(|(name, _)| name == alias))
            .map_or(&self.default_entity, |(_, style)| style)
    }

    /// K17: whether the alias has a style of its own.
    pub fn has_entity_style(&self, alias: &str) -> bool {
        self.entities.iter().any(|(name, _)| name == alias)
    }

    /// K18: the skin's own colour of that name.
    pub fn own_color(&self, name: &str) -> Option<Color> {
        self.colors.iter().find(|(n, _)| n == name).map(|(_, c)| *c)
    }

    /// K18 `skin:color(name)`: the skin's colour, else the system colour of that name.
    pub fn color(&self, name: &str) -> Option<Color> {
        self.own_color(name).or_else(|| system_color(name))
    }

    /// K18 `skin:getDefault(class)`: none when the class has no style table.
    pub fn default_style(&self, class: &str) -> Option<&Style> {
        self.styles
            .iter()
            .find(|c| c.class == class)
            .map(|c| &c.default)
    }

    /// K18 `skin:get(class, alias)`.
    pub fn named_style_of(&self, class: &str, alias: &str) -> Option<&Style> {
        let class = self.styles.iter().find(|c| c.class == class)?;
        class
            .named
            .iter()
            .find(|(name, _)| name == alias)
            .map(|(_, s)| s)
    }

    /// K14: the text `getValueString` gives for a variable of this skin.
    pub fn value_string(&self, variable: &StyleVariable) -> String {
        let lookup = |name: &str| self.own_color(name);
        variable.value_string(&ColorScope {
            skin_colors: &lookup,
        })
    }
}
