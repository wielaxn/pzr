//! Entity styles of a skin: what a skin script says about one entity's window (spec xui-skins.md K6, K7, K10).

use crate::entities::is_component_type;
use crate::items::read_integer;
use crate::script::{Block, nested_entries};

const COMPONENTS_BLOCK: &str = "components";
const PANEL_STYLE_SEPARATOR: char = ':';

/// K10: what a component style starts with when the first block names it.
const NEW_COMPONENT_ORDER: i32 = 0;

/// K6: the values one skin script gives a component of an entity style; unset values are `None`, never defaults
/// (K7).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComponentScript {
    pub panel: Option<String>,
    pub style: Option<String>,
    pub display_name: Option<String>,
    pub icon: Option<String>,
    pub order: Option<i32>,
    pub enabled: Option<bool>,
}

/// K6: the values one skin script gives an entity style (or the default entity style).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntityUiScript {
    pub window_class: Option<String>,
    pub xui_style: Option<String>,
    pub can_open: Option<String>,
    pub open: Option<String>,
    /// As written; the recipe-name translation of K6 is applied when the name is asked for.
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub build_description: Option<String>,
    pub icon: Option<String>,
    pub clear_components: bool,
    /// In the order first given.
    pub components: Vec<(String, ComponentScript)>,
}

impl EntityUiScript {
    /// K6: reads one `entity` block into this script (later values replace earlier ones). An error removes the skin.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            self.apply_entry(&key.to_ascii_lowercase(), value);
        }
        for child in block
            .children()
            .filter(|c| c.kind().eq_ignore_ascii_case(COMPONENTS_BLOCK))
        {
            self.apply_components(child)?;
        }
        Ok(())
    }

    fn apply_entry(&mut self, key: &str, value: &str) {
        let text = Some(value.to_owned());
        match key {
            "luawindowclass" => self.window_class = text,
            "xuistyle" => self.xui_style = text,
            "luacanopenwindow" => self.can_open = text,
            "luaopenwindow" => self.open = text,
            "displayname" => self.display_name = text,
            "description" => self.description = text,
            "builddescription" => self.build_description = text,
            "icon" => self.icon = text,
            "clearcomponents" => self.clear_components = value.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    fn component(&mut self, type_name: &str) -> &mut ComponentScript {
        let at = self
            .components
            .iter()
            .position(|(name, _)| name == type_name);
        let at = at.unwrap_or_else(|| {
            self.components
                .push((type_name.to_owned(), ComponentScript::default()));
            self.components.len() - 1
        });
        &mut self.components[at].1
    }

    /// K6: `<Type> = <Panel>[:<Style>]` entries and `<Type> { ... }` blocks. An unknown type name, or a
    /// `ListOrderZ` that is not an integer, is an error.
    fn apply_components(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            require_component_type(key)?;
            let mut pieces = value.split(PANEL_STYLE_SEPARATOR);
            let component = self.component(key);
            component.panel = pieces.next().map(str::to_owned);
            if let Some(style) = pieces.next() {
                component.style = Some(style.to_owned());
            }
        }
        for child in block.children() {
            require_component_type(child.kind())?;
            let component = self.component(child.kind());
            component.apply_block(child)?;
        }
        Ok(())
    }
}

fn require_component_type(name: &str) -> Result<(), String> {
    if is_component_type(name) {
        Ok(())
    } else {
        Err(format!("{name} is not a component type"))
    }
}

impl ComponentScript {
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            let text = Some(value.to_owned());
            match key.to_ascii_lowercase().as_str() {
                "luapanelclass" => self.panel = text,
                "xuistyle" => self.style = text,
                "displayname" => self.display_name = text,
                "icon" => self.icon = text,
                "listorderz" => {
                    let order = read_integer(value)
                        .ok_or_else(|| format!("ListOrderZ = {value} is not an integer"))?;
                    self.order = Some(order);
                }
                "enabled" => self.enabled = Some(value.eq_ignore_ascii_case("true")),
                _ => {}
            }
        }
        Ok(())
    }
}

/// A component of a built entity style (K10).
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentStyle {
    pub panel: Option<String>,
    pub style: Option<String>,
    pub display_name: Option<String>,
    pub icon: Option<String>,
    pub order: i32,
    pub enabled: bool,
}

impl Default for ComponentStyle {
    fn default() -> Self {
        ComponentStyle {
            panel: None,
            style: None,
            display_name: None,
            icon: None,
            order: NEW_COMPONENT_ORDER,
            enabled: true,
        }
    }
}

/// An entity style of a built skin: the values of the default entity style, the imports and the skin, merged.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntityStyle {
    pub window_class: Option<String>,
    pub xui_style: Option<String>,
    pub can_open: Option<String>,
    pub open: Option<String>,
    /// As written (see [`EntityUiScript::display_name`]).
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub build_description: Option<String>,
    pub icon: Option<String>,
    pub components: Vec<(String, ComponentStyle)>,
}

impl EntityStyle {
    /// K10: each value that is set replaces the style's value; `clearComponents` first empties the component
    /// table; each component of the script is created if missing and its set fields replace.
    pub fn apply(&mut self, script: &EntityUiScript) {
        replace_if_set(&mut self.window_class, &script.window_class);
        replace_if_set(&mut self.xui_style, &script.xui_style);
        replace_if_set(&mut self.can_open, &script.can_open);
        replace_if_set(&mut self.open, &script.open);
        replace_if_set(&mut self.display_name, &script.display_name);
        replace_if_set(&mut self.description, &script.description);
        replace_if_set(&mut self.build_description, &script.build_description);
        replace_if_set(&mut self.icon, &script.icon);
        if script.clear_components {
            self.components.clear();
        }
        for (type_name, given) in &script.components {
            let at = self
                .components
                .iter()
                .position(|(name, _)| name == type_name);
            let at = at.unwrap_or_else(|| {
                self.components
                    .push((type_name.clone(), ComponentStyle::default()));
                self.components.len() - 1
            });
            let own = &mut self.components[at].1;
            replace_if_set(&mut own.panel, &given.panel);
            replace_if_set(&mut own.style, &given.style);
            replace_if_set(&mut own.display_name, &given.display_name);
            replace_if_set(&mut own.icon, &given.icon);
            own.order = given.order.unwrap_or(own.order);
            own.enabled = given.enabled.unwrap_or(own.enabled);
        }
    }

    /// `getComponentUiStyle(ComponentType.X)`: none when the style has no such component.
    pub fn component(&self, type_name: &str) -> Option<&ComponentStyle> {
        self.components
            .iter()
            .find(|(name, _)| name == type_name)
            .map(|(_, c)| c)
    }
}

fn replace_if_set(own: &mut Option<String>, given: &Option<String>) {
    if given.is_some() {
        own.clone_from(given);
    }
}
