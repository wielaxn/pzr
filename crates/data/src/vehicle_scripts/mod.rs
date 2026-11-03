//! Vehicle scripts and vehicle templates (spec `spec/data/vehicles.md`): `vehicle` blocks merged into vehicles
//! with their parts, areas, wheels, seats and physics shapes, built from `template vehicle` blocks, listed in hash
//! order.
//!
//! [`VehicleReader::read_module`] takes the module blocks of every script file in load order and remembers the
//! text of each definition: templates are registered first and a vehicle may use one defined in a later file
//! (R4), so the vehicles are only read in [`VehicleReader::finish`] (R2, R3).

mod blocks;
mod crawl;
mod entries;
mod finish;
mod geometry;
mod glob;
mod lua_table;
mod part;
mod part_blocks;
mod passenger;
mod script;
mod templates;
mod values;

pub use geometry::{Area, Attachment, PhysicsShape, ShapeKind, VehicleModel, Wheel};
pub use lua_table::{LuaTable, TableKey, TableValue};
pub use part::VehiclePart;
pub use part_blocks::{
    CLOSE_SOUND, Container, NO_SEAT, OPEN_SOUND, PUT_SOUND, PartAnim, TAKE_SOUND,
};
pub use passenger::{Passenger, Position, SwitchSeat};
pub use script::VehicleScript;

use crate::items::ItemCatalog;
use crate::script::{
    Block, DefinitionOrigin, Identity, LoadProblem, ScriptObject, ScriptRegistry, ScriptSwitches,
    name_without_kind_word, read_generic_block,
};

use templates::TemplateLibrary;

const VEHICLE_KIND: &str = "vehicle";
const TEMPLATE_KIND: &str = "template";
/// R4: the only kind of template that is a vehicle template.
const TEMPLATE_OF_VEHICLES: &str = "vehicle";
/// V12: the module a plain item name is looked up in first.
const DEFAULT_ITEM_MODULE: &str = "Base";

/// The loaded vehicles and templates in list order (R6).
#[derive(Debug, Clone, Default)]
pub struct VehicleCatalog {
    pub vehicles: Vec<VehicleScript>,
    pub templates: Vec<VehicleTemplate>,
    pub problems: Vec<LoadProblem>,
}

impl VehicleCatalog {
    /// `getVehicle(name)`: the vehicle with this full name (`Base.CarNormal`).
    pub fn vehicle(&self, full_name: &str) -> Option<&VehicleScript> {
        self.vehicles
            .iter()
            .find(|v| v.identity.full_name() == full_name)
    }
}

/// A registered vehicle template and the script read from it (V21, V22).
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleTemplate {
    /// Module and name; no definition bodies, so no version (R7).
    pub identity: Identity,
    pub script: VehicleScript,
}

/// What a vehicle definition needs to be read later.
struct Definition {
    module: String,
    name: String,
    source_id: String,
    file_name: String,
    text: String,
}

/// A template as registered: its module, name and block text (R5: a later definition replaces it).
struct RegisteredTemplate {
    identity: Identity,
    text: String,
}

impl ScriptObject for RegisteredTemplate {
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

/// Collects vehicle and template definitions in load order.
#[derive(Default)]
pub struct VehicleReader {
    modules: Vec<String>,
    definitions: Vec<Definition>,
    templates: Vec<(String, String, String)>,
}

impl VehicleReader {
    /// Remembers the `vehicle` and `template vehicle` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        if !self.modules.iter().any(|m| m == module_name) {
            self.modules.push(module_name.to_owned());
        }
        for block in module.children() {
            match block.kind() {
                VEHICLE_KIND => self.definitions.push(Definition {
                    module: module_name.to_owned(),
                    name: name_without_kind_word(block.header, VEHICLE_KIND),
                    source_id: origin.source_id.to_owned(),
                    file_name: origin.file_name.to_owned(),
                    text: block.text.to_owned(),
                }),
                TEMPLATE_KIND => {
                    if let Some(name) = vehicle_template_name(block.header) {
                        self.templates
                            .push((module_name.to_owned(), name, block.text.to_owned()));
                    }
                }
                _ => {}
            }
        }
    }

    /// R2 to R6: registers the templates, reads every vehicle definition in order, finishes the vehicles and
    /// lists both. `items` gives the key ring items their full names (V12).
    pub fn finish(self, items: &ItemCatalog) -> VehicleCatalog {
        let mut library = TemplateLibrary::default();
        let template_registry = self.register_templates(&mut library);
        let mut registry = ScriptRegistry::new(VEHICLE_KIND);
        self.modules.iter().for_each(|m| registry.note_module(m));
        for definition in &self.definitions {
            read_definition(&mut registry, definition, &mut library);
        }
        let item_names = ItemNames::new(items);
        registry.settle(|vehicle| {
            let module = vehicle.identity.module.clone();
            vehicle.finish(|name| item_names.full_name(&module, name))
        });
        let (vehicles, mut problems) = registry.finish();
        let (registered, template_problems) = template_registry.finish();
        problems.extend(template_problems);
        let templates = registered
            .into_iter()
            .map(|template| read_template(template, &mut library))
            .collect();
        VehicleCatalog {
            vehicles,
            templates,
            problems,
        }
    }

    /// R4, R5: every template is registered before any vehicle is read; the last definition of a name counts.
    fn register_templates(
        &self,
        library: &mut TemplateLibrary,
    ) -> ScriptRegistry<RegisteredTemplate> {
        let mut registry = ScriptRegistry::new(TEMPLATE_KIND);
        self.modules.iter().for_each(|m| registry.note_module(m));
        for (module, name, text) in &self.templates {
            library.register(name, text);
            let origin = DefinitionOrigin {
                source_id: "",
                file_name: "",
            };
            registry.define(
                (module, name),
                text,
                origin,
                || RegisteredTemplate {
                    identity: Identity::new(module, name),
                    text: String::new(),
                },
                |template| {
                    template.text.clone_from(text);
                    Ok(())
                },
            );
        }
        registry
    }
}

/// R4: the name of a vehicle template header: with every `template` removed, exactly two words, the first
/// `vehicle`.
fn vehicle_template_name(header: &str) -> Option<String> {
    let reduced = name_without_kind_word(header, TEMPLATE_KIND);
    let mut words = reduced.split_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some(TEMPLATE_OF_VEHICLES), Some(name), None) => Some(name.to_owned()),
        _ => None,
    }
}

/// R2: applies one vehicle definition onto the vehicle of its name.
fn read_definition(
    registry: &mut ScriptRegistry<VehicleScript>,
    definition: &Definition,
    library: &mut TemplateLibrary,
) {
    let origin = DefinitionOrigin {
        source_id: &definition.source_id,
        file_name: &definition.file_name,
    };
    registry.define(
        (&definition.module, &definition.name),
        &definition.text,
        origin,
        || VehicleScript::new(&definition.module, &definition.name),
        |vehicle| {
            let block = read_generic_block(&definition.text)
                .ok_or_else(|| "the definition holds no block".to_owned())?;
            vehicle.apply_parts(&block, library)
        },
    );
}

/// V21, V22: a registered template with the script read from its text.
fn read_template(template: RegisteredTemplate, library: &mut TemplateLibrary) -> VehicleTemplate {
    let script = library
        .script(&template.identity.name)
        .map_or_else(VehicleScript::unnamed, |script| (*script).clone());
    VehicleTemplate {
        identity: Identity::new(&template.identity.module, &template.identity.name),
        script,
    }
}

/// V12: item names by module, the vehicle's module first and the others in the order they were first met.
struct ItemNames<'i> {
    items: &'i ItemCatalog,
    modules: Vec<&'i str>,
}

impl<'i> ItemNames<'i> {
    fn new(items: &'i ItemCatalog) -> Self {
        let mut modules: Vec<&str> = Vec::new();
        for item in items.all() {
            if !modules.contains(&item.module()) {
                modules.push(item.module());
            }
        }
        ItemNames { items, modules }
    }

    fn full_name(&self, vehicle_module: &str, name: &str) -> Option<String> {
        let first = [vehicle_module, DEFAULT_ITEM_MODULE].into_iter();
        first
            .chain(self.modules.iter().copied())
            .map(|module| format!("{module}.{name}"))
            .find(|full| self.items.get(full).is_some())
    }
}

#[cfg(test)]
mod tests;
