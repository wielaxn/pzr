//! Skin scripts: the `xuiSkin` blocks, one definition after another accumulating into one script (spec
//! xui-skins.md K1 to K8).

use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries, trim_script};

use super::color::Color;
use super::entity_ui::EntityUiScript;

const IMPORTS_BLOCK: &str = "imports";
const ENTITY_BLOCK: &str = "entity";
const COLORS_BLOCK: &str = "colors";
const RESERVED_ALIAS: &str = "default";
const ALIAS_DOT: char = '.';
const QUOTE: char = '"';

/// K8: the variables one skin script gives a Lua widget class's style: the key (exact case) and its value, or
/// `None` for a pair whose value is empty, `nil` or `null`. Keys are unique, in the order first given.
pub type StylePairs = Vec<(String, Option<String>)>;

/// K8: the style blocks of one Lua widget class in a script.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleClassScript {
    pub class: String,
    /// A `<Class> { }` block was read (it may hold no pairs).
    pub has_default_block: bool,
    pub default: StylePairs,
    /// Named styles by alias (exact case), in the order first given.
    pub named: Vec<(String, StylePairs)>,
}

/// A skin as its definitions describe it, before imports are applied.
#[derive(Debug, Clone)]
pub struct SkinScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// K4: in order, duplicates kept.
    pub imports: Vec<String>,
    pub default_entity: EntityUiScript,
    /// K6: named entity styles in the order first given.
    pub entities: Vec<(String, EntityUiScript)>,
    pub styles: Vec<StyleClassScript>,
    /// K5: colours by name in the order first given.
    pub colors: Vec<(String, Color)>,
}

impl ScriptObject for SkinScript {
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

impl SkinScript {
    pub fn new(module: &str, name: &str) -> SkinScript {
        SkinScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            imports: Vec::new(),
            default_entity: EntityUiScript::default(),
            entities: Vec::new(),
            styles: Vec::new(),
            colors: Vec::new(),
        }
    }

    /// K2, K3: reads one definition onto the script. The skin block's own entries are ignored; the child blocks
    /// are read in order; any error removes the skin.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for child in block.children() {
            let kind = child.kind().to_ascii_lowercase();
            match kind.as_str() {
                IMPORTS_BLOCK => self.read_imports(child),
                ENTITY_BLOCK => self.read_entity(child)?,
                COLORS_BLOCK => self.read_colors(child)?,
                _ => self.read_style_block(child)?,
            }
        }
        Ok(())
    }

    /// K4: each non-blank entry, trimmed, is appended.
    fn read_imports(&mut self, block: &Block<'_>) {
        let names = block.entries().map(trim_script).filter(|n| !n.is_empty());
        self.imports.extend(names.map(str::to_owned));
    }

    /// K6: `entity { }` is the default entity style, `entity <Alias> { }` a named one.
    fn read_entity(&mut self, block: &Block<'_>) -> Result<(), String> {
        let alias = block.name();
        if alias.is_empty() {
            return self.default_entity.apply_block(block);
        }
        if alias.eq_ignore_ascii_case(RESERVED_ALIAS) {
            return Err("an entity style cannot be named default".to_owned());
        }
        let at = self.entities.iter().position(|(name, _)| name == alias);
        let at = at.unwrap_or_else(|| {
            self.entities
                .push((alias.to_owned(), EntityUiScript::default()));
            self.entities.len() - 1
        });
        self.entities[at].1.apply_block(block)
    }

    /// K5: a colour with a non-empty name and value adds or replaces the colour of that name.
    fn read_colors(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (name, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            let color = Color::parse(value)?;
            match self.colors.iter_mut().find(|(n, _)| n == name) {
                Some((_, own)) => *own = color,
                None => self.colors.push((name.to_owned(), color)),
            }
        }
        Ok(())
    }

    /// K8: `<Class> { }` is the class's default style, `<Class> <Alias> { }` a named one.
    fn read_style_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        let alias = block.name();
        if alias.eq_ignore_ascii_case(RESERVED_ALIAS) || alias.contains(ALIAS_DOT) {
            return Err(format!("{alias} is not a valid style name"));
        }
        let at = self.styles.iter().position(|c| c.class == block.kind());
        let at = at.unwrap_or_else(|| {
            self.styles.push(StyleClassScript {
                class: block.kind().to_owned(),
                ..Default::default()
            });
            self.styles.len() - 1
        });
        let class = &mut self.styles[at];
        let pairs = if alias.is_empty() {
            class.has_default_block = true;
            &mut class.default
        } else {
            let named = class.named.iter().position(|(name, _)| name == alias);
            let named = named.unwrap_or_else(|| {
                class.named.push((alias.to_owned(), Vec::new()));
                class.named.len() - 1
            });
            &mut class.named[named].1
        };
        for (key, value) in nested_entries(block) {
            set_pair(pairs, key, style_value(value));
        }
        Ok(())
    }

    /// The named style blocks of a class, if the script has the class.
    pub fn style_class(&self, class: &str) -> Option<&StyleClassScript> {
        self.styles.iter().find(|c| c.class == class)
    }
}

fn set_pair(pairs: &mut StylePairs, key: &str, value: Option<String>) {
    match pairs.iter_mut().find(|(k, _)| k == key) {
        Some((_, own)) => *own = value,
        None => pairs.push((key.to_owned(), value)),
    }
}

/// K8: a pair of double quotes around the value is removed; empty, `nil` and `null` (any case) are no value.
fn style_value(value: &str) -> Option<String> {
    let unquoted = value
        .strip_prefix(QUOTE)
        .and_then(|rest| rest.strip_suffix(QUOTE))
        .unwrap_or(value);
    let no_value = unquoted.is_empty()
        || unquoted.eq_ignore_ascii_case("nil")
        || unquoted.eq_ignore_ascii_case("null");
    (!no_value).then(|| unquoted.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_values_lose_one_pair_of_quotes_and_empty_words_mean_no_value() {
        assert_eq!(style_value("\"a b\""), Some("a b".to_owned()));
        assert_eq!(style_value("\"\""), None);
        assert_eq!(style_value("NIL"), None);
        assert_eq!(style_value("\"null\""), None);
        assert_eq!(style_value("\""), Some("\"".to_owned()));
        assert_eq!(style_value("x"), Some("x".to_owned()));
    }
}
