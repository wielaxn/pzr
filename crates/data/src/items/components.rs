//! Item components: the attributes, fluid container, durability and context menu settings of an item
//! (spec: item-derived-properties.md C1 to C7).

use crate::script::{Block, Entry, Part, split_entry};

use super::values::read_number;
use crate::fluids::{BlendFilter, add_block_to_filter};
use crate::hashing::hash_table_order;

/// Header word of a component block (C2: its second word names the kind).
pub const COMPONENT_BLOCK_KIND: &str = "component";
/// Nested block of a fluid container listing its initial fluids, and its entry key (C5).
const FLUIDS_BLOCK_KIND: &str = "Fluids";
const FLUID_ENTRY_KEY: &str = "fluid";
/// Nested block of a context menu adding one entry (C7).
const CONTEXT_ENTRY_BLOCK_KIND: &str = "contextEntry";
/// Nested blocks of a fluid container that make its fluid filters (C5a).
const WHITELIST_BLOCK_KIND: &str = "whitelist";
const BLACKLIST_BLOCK_KIND: &str = "blacklist";
/// The durability key whose value must be a known material (C6).
const MATERIAL_KEY: &str = "Material";
/// C6: the material names a durability component accepts, compared exactly.
const DURABILITY_MATERIALS: [&str; 27] = [
    "Default",
    "Flesh",
    "Flesh_Hollow",
    "Concrete",
    "Plaster",
    "Stone",
    "Wood",
    "Wood_Solid",
    "Brick",
    "Metal",
    "Metal_Large",
    "Metal_Light",
    "Metal_Solid",
    "Glass",
    "Glass_Light",
    "Glass_Solid",
    "Cinderblock",
    "Plastic",
    "Ceramic",
    "Rubber",
    "Fabric",
    "Carpet",
    "Dirt",
    "Grass",
    "Gravel",
    "Sand",
    "Snow",
];
/// Fluid container keys read as numbers; a bad number removes the item (C5).
const FLUID_NUMBER_KEYS: [&str; 3] = ["capacity", "rainfactor", "transferrate"];

/// Attribute names, canonical spelling (C4).
pub const ATTRIBUTE_NAMES: [&str; 8] = [
    "Sharpness",
    "HeadCondition",
    "HeadConditionMax",
    "TimesHeadRepaired",
    "Quality",
    "OriginX",
    "OriginY",
    "OriginZ",
];
/// `HeadCondition` also sets this attribute (C4).
const ATTRIBUTE_ADDED_WITH_HEAD_CONDITION: &str = "TimesHeadRepaired";

/// The component kinds stock items use (C2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    Attributes,
    FluidContainer,
    Durability,
    ContextMenuConfig,
}

impl ComponentKind {
    /// The kind a component block names, compared case-sensitively; `None` for an unknown kind (ignored).
    fn from_block_name(name: &str) -> Option<ComponentKind> {
        match name {
            "FluidContainer" => Some(ComponentKind::FluidContainer),
            "Durability" => Some(ComponentKind::Durability),
            "ContextMenuConfig" => Some(ComponentKind::ContextMenuConfig),
            _ => None,
        }
    }
}

/// One component of an item, merged across blocks and definitions.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub kind: ComponentKind,
    /// Settings as `(key as first written, trimmed value)`, merged key by key ignoring case (M10).
    pub settings: Vec<(String, String)>,
    /// Attributes: `(key text as written, canonical name)` in the order they were added.
    pub attributes: Vec<(String, &'static str)>,
    /// Fluid container: how many initial fluids the `Fluids` blocks list.
    pub initial_fluids: u32,
    /// Context menu: how many `contextEntry` blocks were read.
    pub menu_entries: u32,
    /// Fluid container: the `whitelist` and `blacklist` filters (C5a); later blocks add to them.
    pub whitelist: Option<BlendFilter>,
    pub blacklist: Option<BlendFilter>,
}

impl Component {
    fn new(kind: ComponentKind) -> Component {
        Component {
            kind,
            settings: Vec::new(),
            attributes: Vec::new(),
            initial_fluids: 0,
            menu_entries: 0,
            whitelist: None,
            blacklist: None,
        }
    }

    /// The value of a setting, keys compared ignoring case.
    pub fn setting(&self, key: &str) -> Option<&str> {
        self.settings
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// Attribute names in the order Lua lists them (C4: hash-table order of the written key text).
    pub fn attribute_names_in_listed_order(&self) -> Vec<&'static str> {
        let written: Vec<&str> = self
            .attributes
            .iter()
            .map(|(text, _)| text.as_str())
            .collect();
        hash_table_order(&written)
            .into_iter()
            .map(|index| self.attributes[index].1)
            .collect()
    }
}

/// A component setting with a value of the wrong shape: the item is removed (C5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadComponentValue {
    pub key: String,
    pub value: String,
}

/// The component of `kind`, created at the end of the list the first time it is met (C1).
fn component_of(components: &mut Vec<Component>, kind: ComponentKind) -> &mut Component {
    let index = match components.iter().position(|c| c.kind == kind) {
        Some(index) => index,
        None => {
            components.push(Component::new(kind));
            components.len() - 1
        }
    };
    &mut components[index]
}

/// C4: an attribute key creates the attributes component and adds its attribute (with `TimesHeadRepaired`
/// after `HeadCondition`). Unknown spellings are not attributes.
pub fn add_attribute(components: &mut Vec<Component>, written_key: &str) {
    let Some(name) = canonical_attribute(written_key) else {
        return;
    };
    let attributes = &mut component_of(components, ComponentKind::Attributes).attributes;
    add_attribute_once(attributes, written_key, name);
    if name == "HeadCondition" {
        add_attribute_once(
            attributes,
            ATTRIBUTE_ADDED_WITH_HEAD_CONDITION,
            ATTRIBUTE_ADDED_WITH_HEAD_CONDITION,
        );
    }
}

fn canonical_attribute(written_key: &str) -> Option<&'static str> {
    ATTRIBUTE_NAMES
        .iter()
        .copied()
        .find(|name| name.eq_ignore_ascii_case(written_key))
}

fn add_attribute_once(
    attributes: &mut Vec<(String, &'static str)>,
    written: &str,
    name: &'static str,
) {
    if !attributes.iter().any(|(_, n)| *n == name) {
        attributes.push((written.to_owned(), name));
    }
}

/// C1, C2, M10: a `component <Kind> { ... }` block merges into the item's component of that kind.
pub fn merge_component_block(
    components: &mut Vec<Component>,
    block: &Block<'_>,
) -> Result<(), BadComponentValue> {
    let Some(kind) = ComponentKind::from_block_name(block.name()) else {
        return Ok(());
    };
    let component = component_of(components, kind);
    for part in &block.parts {
        match part {
            Part::Entry(piece) => merge_setting(component, piece)?,
            Part::Block(nested) => count_nested_block(component, nested),
        }
    }
    Ok(())
}

/// C5: an entry without a value is ignored inside a component; fluid container numbers must parse.
fn merge_setting(component: &mut Component, piece: &str) -> Result<(), BadComponentValue> {
    let Entry::KeyValue { key, value } = split_entry(piece) else {
        return Ok(());
    };
    let is_number_key = FLUID_NUMBER_KEYS
        .iter()
        .any(|k| k.eq_ignore_ascii_case(key));
    let bad_number = component.kind == ComponentKind::FluidContainer
        && is_number_key
        && read_number(value).is_none();
    let bad_material = component.kind == ComponentKind::Durability
        && key.eq_ignore_ascii_case(MATERIAL_KEY)
        && !DURABILITY_MATERIALS.contains(&value);
    if bad_number || bad_material {
        return Err(BadComponentValue {
            key: key.to_owned(),
            value: value.to_owned(),
        });
    }
    match component
        .settings
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
    {
        Some(setting) => setting.1 = value.to_owned(),
        None => component.settings.push((key.to_owned(), value.to_owned())),
    }
    Ok(())
}

/// C5 and C7: `Fluids` blocks add their `fluid` entries; `contextEntry` blocks add one menu entry each.
fn count_nested_block(component: &mut Component, nested: &Block<'_>) {
    match (component.kind, nested.kind()) {
        (ComponentKind::FluidContainer, FLUIDS_BLOCK_KIND) => {
            let fluids = nested
                .entries()
                .filter(|piece| is_fluid_entry(piece))
                .count();
            component.initial_fluids += u32::try_from(fluids).unwrap_or(u32::MAX);
        }
        (ComponentKind::ContextMenuConfig, CONTEXT_ENTRY_BLOCK_KIND) => component.menu_entries += 1,
        (ComponentKind::FluidContainer, kind)
            if kind.eq_ignore_ascii_case(WHITELIST_BLOCK_KIND) =>
        {
            add_block_to_filter(
                component.whitelist.get_or_insert_with(BlendFilter::default),
                nested,
            );
        }
        (ComponentKind::FluidContainer, kind)
            if kind.eq_ignore_ascii_case(BLACKLIST_BLOCK_KIND) =>
        {
            add_block_to_filter(
                component.blacklist.get_or_insert_with(BlendFilter::default),
                nested,
            );
        }
        _ => {}
    }
}

fn is_fluid_entry(piece: &str) -> bool {
    matches!(split_entry(piece), Entry::KeyValue { key, .. } if key.eq_ignore_ascii_case(FLUID_ENTRY_KEY))
}
