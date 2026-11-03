//! A part of a vehicle a mechanic can install and remove (spec vehicles.md T1 to T4).

use std::collections::BTreeMap;

use crate::items::read_boolean;
use crate::script::{Block, split_list};

use super::geometry::{VehicleModel, merge_model};
use super::lua_table::LuaTable;
use super::part_blocks::{Container, PartAnim};
use super::values::{block_id, nested_entries, number, text_or_none};

/// T4: a part whose id contains this text (any case) is the vehicle's trunk.
const TRUNK_ID_TEXT: &str = "truckbed";

/// One part of a vehicle script (T1).
#[derive(Debug, Clone, PartialEq)]
pub struct VehiclePart {
    pub id: Option<String>,
    pub area: Option<String>,
    pub mechanic_area: Option<String>,
    /// The items that install here, as written; V9c adds the vehicle's mechanic type to each.
    pub item_types: Option<Vec<String>>,
    pub parent: Option<String>,
    pub mechanic_require_key: bool,
    pub repair_mechanic: bool,
    pub set_all_models_visible: bool,
    pub wheel: Option<String>,
    pub category: Option<String>,
    pub durability: f32,
    pub specific_item: bool,
    pub has_lights_rear: bool,
    pub anims: Vec<PartAnim>,
    pub container: Option<Container>,
    pub is_door: bool,
    /// `Some(openable)` for a part that is a window.
    pub window: Option<bool>,
    /// T3: Lua function name to function text.
    pub lua_functions: BTreeMap<String, String>,
    pub models: Vec<VehicleModel>,
    pub tables: BTreeMap<String, LuaTable>,
}

impl VehiclePart {
    /// T1: a part with the defaults of a part that sets nothing.
    pub fn new(id: Option<&str>) -> VehiclePart {
        VehiclePart {
            id: id.map(str::to_owned),
            area: None,
            mechanic_area: None,
            item_types: None,
            parent: None,
            mechanic_require_key: false,
            repair_mechanic: false,
            set_all_models_visible: true,
            wheel: None,
            category: None,
            durability: 0.0,
            specific_item: true,
            has_lights_rear: false,
            anims: Vec::new(),
            container: None,
            is_door: false,
            window: None,
            lua_functions: BTreeMap::new(),
            models: Vec::new(),
            tables: BTreeMap::new(),
        }
    }

    /// T1, T3: applies the keys and blocks of one `part` block; only what the block names changes.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            self.apply_entry(key, value)?;
        }
        for child in block.children() {
            self.apply_child(child)?;
        }
        Ok(())
    }

    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "area" => self.area = text_or_none(value),
            "mechanicArea" => self.mechanic_area = Some(value.to_owned()),
            "itemType" => {
                self.item_types = Some(split_list(value).into_iter().map(str::to_owned).collect());
            }
            "parent" => self.parent = text_or_none(value),
            "mechanicRequireKey" => self.mechanic_require_key = read_boolean(value),
            "repairMechanic" => self.repair_mechanic = read_boolean(value),
            "setAllModelsVisible" => self.set_all_models_visible = read_boolean(value),
            "wheel" => self.wheel = Some(value.to_owned()),
            "category" => self.category = Some(value.to_owned()),
            "durability" => self.durability = number(key, value)?,
            "specificItem" => self.specific_item = read_boolean(value),
            "hasLightsRear" => self.has_lights_rear = read_boolean(value),
            _ => {}
        }
        Ok(())
    }

    fn apply_child(&mut self, child: &Block<'_>) -> Result<(), String> {
        match child.kind() {
            "anim" => PartAnim::merge(&mut self.anims, child),
            "container" => self
                .container
                .get_or_insert_with(Container::new)
                .apply_block(child),
            "door" => {
                self.is_door = true;
                Ok(())
            }
            "window" => {
                self.window = Some(window_is_openable(child));
                Ok(())
            }
            "lua" => self.replace_lua_functions(child),
            "model" => merge_model(&mut self.models, child),
            "table" => {
                self.merge_table(child);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// T3: a second `lua` block replaces the whole map; an entry without `=` is an error.
    fn replace_lua_functions(&mut self, block: &Block<'_>) -> Result<(), String> {
        let mut functions = BTreeMap::new();
        for entry in block.entries() {
            let Some((name, function)) = entry.split_once('=') else {
                return Err(format!("lua entry `{}` has no `=`", entry.trim()));
            };
            functions.insert(
                crate::script::trim_script(name).to_owned(),
                crate::script::trim_script(function).to_owned(),
            );
        }
        self.lua_functions = functions;
        Ok(())
    }

    /// T3: a `table` block merges into the table with its id.
    fn merge_table(&mut self, block: &Block<'_>) {
        let id = block_id(block).unwrap_or_default().to_owned();
        self.tables.entry(id).or_default().merge_block(block);
    }

    /// T4: `isVehicleTrunk`.
    pub fn is_trunk(&self) -> bool {
        self.id
            .as_deref()
            .is_some_and(|id| id.to_ascii_lowercase().contains(TRUNK_ID_TEXT))
    }

    /// V9c: the item types with the vehicle's mechanic type added as digits to each, when the part uses a
    /// specific item per mechanic type.
    pub fn item_types_for(&self, mechanic_type: i32) -> Option<Vec<String>> {
        let items = self.item_types.as_ref()?;
        if !self.specific_item {
            return Some(items.clone());
        }
        Some(
            items
                .iter()
                .map(|item| format!("{item}{mechanic_type}"))
                .collect(),
        )
    }
}

/// T3: `window { openable }`, default false.
fn window_is_openable(block: &Block<'_>) -> bool {
    nested_entries(block)
        .filter(|(key, _)| *key == "openable")
        .last()
        .is_some_and(|(_, value)| read_boolean(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn part(text: &str) -> VehiclePart {
        let block = read_generic_block(text).unwrap();
        let mut part = VehiclePart::new(block_id(&block));
        part.apply_block(&block).unwrap();
        part
    }

    #[test]
    fn a_later_block_changes_only_what_it_names() {
        let mut p = part(
            "part P { area = A, category = body, durability = 5, container { capacity = 30, } }",
        );
        let second =
            read_generic_block("part P { category = glass, container { capacity = 50, } }")
                .unwrap();
        p.apply_block(&second).unwrap();
        assert_eq!(p.area.as_deref(), Some("A"));
        assert_eq!(p.category.as_deref(), Some("glass"));
        assert_eq!(p.durability, 5.0);
        assert_eq!(p.container.map(|c| c.capacity), Some(50));
    }

    #[test]
    fn a_lua_entry_without_equals_is_an_error_and_a_second_lua_block_replaces_the_map() {
        let mut p = part("part P { lua { create = A, update = B, } }");
        let replace = read_generic_block("part P { lua { init = C, } }").unwrap();
        p.apply_block(&replace).unwrap();
        assert_eq!(p.lua_functions.len(), 1);
        assert_eq!(p.lua_functions.get("init").map(String::as_str), Some("C"));
        let bad = read_generic_block("part P { lua { create, } }").unwrap();
        assert!(p.apply_block(&bad).is_err());
    }

    #[test]
    fn item_types_get_the_mechanic_type_unless_the_part_is_not_specific() {
        let p = part("part P { itemType = Base.A;Base.B, }");
        assert_eq!(
            p.item_types_for(3),
            Some(vec!["Base.A3".to_owned(), "Base.B3".to_owned()])
        );
        let p = part("part P { itemType = Base.A, specificItem = false, }");
        assert_eq!(p.item_types_for(3), Some(vec!["Base.A".to_owned()]));
        assert_eq!(part("part P { }").item_types_for(3), None);
    }

    #[test]
    fn door_window_and_trunk_are_recognised() {
        let p = part("part TruckBed { door { } window { openable = TRUE, } }");
        assert!(p.is_door && p.is_trunk());
        assert_eq!(p.window, Some(true));
        assert_eq!(part("part W { window { } }").window, Some(false));
        assert!(!part("part Seat { }").is_trunk());
    }
}
