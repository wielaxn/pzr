//! Encoding of an item's components and vehicle part models as nested dump objects
//! (spec item-derived-properties.md C1 to C7, D20).

use pz_data_items::items::{Component, ComponentKind, ItemScript};

use crate::Json;
use crate::dump::{flag, nested, number, tagged};

/// Text forms Lua shows for these objects (`tostring` of the object or its class name). They are part of what
/// Lua can see, and spec C3, C5, C7 and D20 say to take them from the golden `items_dump`.
const ATTRIBUTES_CLASS: &str = "zombie.scripting.entity.components.attributes.AttributesScript";
const FLUID_CONTAINER_CLASS: &str =
	"zombie.scripting.entity.components.fluids.FluidContainerScript";
const DURABILITY_CLASS: &str = "zombie.entity.components.combat.DurabilityScript";
const CONTEXT_MENU_CLASS: &str =
	"zombie.scripting.entity.components.contextmenuconfig.ContextMenuConfigScript";
const VEHICLE_PART_MODEL_CLASS: &str = "zombie.scripting.objects.VehiclePartModel";
const INITIAL_FLUID_TEXT: &str =
	"zombie.scripting.entity.components.fluids.FluidContainerScript$FluidScript@ADDR";
const MENU_ENTRY_TEXT: &str =
	"zombie.scripting.entity.components.contextmenuconfig.ContextMenuConfigScript$EntryScript@ADDR";
/// C4: the attribute container's text around the listed names.
const ATTRIBUTE_CONTAINER_PREFIX: &str =
	"AttributeContainer [owner = null, iso = false, attributes = ";
const ATTRIBUTE_CONTAINER_SUFFIX: &str = "]";

/// C3: values every component shows.
const COMPONENT_BODY_COUNT: &str = "n:0";
const COMPONENT_SCRIPT_VERSION: &str = "n:-1";
const COMPONENT_OBJECT_TYPE: &str = "o:EntityComponent";

type Props = Vec<(String, Json)>;

/// C1: the ordered component list, present on every item.
pub fn component_list(item: &ItemScript) -> Json {
	Json::array(item.components().iter().map(|c| component(item, c)))
}

fn component(item: &ItemScript, component: &Component) -> Json {
	let mut props = common_props(item);
	let class = match component.kind {
		ComponentKind::Attributes => {
			props.push((
				"getTemplateContainer".to_owned(),
				tagged("o:", &attribute_container(component)),
			));
			ATTRIBUTES_CLASS
		}
		ComponentKind::FluidContainer => {
			props.extend(fluid_container_props(component));
			FLUID_CONTAINER_CLASS
		}
		ComponentKind::Durability => DURABILITY_CLASS,
		ComponentKind::ContextMenuConfig => {
			props.push((
				"getEntries".to_owned(),
				repeated(MENU_ENTRY_TEXT, component.menu_entries),
			));
			CONTEXT_MENU_CLASS
		}
	};
	nested(class, props)
}

/// C3.
fn common_props(item: &ItemScript) -> Props {
	let full_type = item.full_type();
	vec![
		(
			"getLoadedScriptBodyCount".to_owned(),
			Json::text(COMPONENT_BODY_COUNT),
		),
		("getName".to_owned(), tagged("s:", item.name())),
		("getScriptObjectName".to_owned(), tagged("s:", item.name())),
		(
			"getScriptObjectFullType".to_owned(),
			tagged("s:", &full_type),
		),
		(
			"getScriptObjectType".to_owned(),
			Json::text(COMPONENT_OBJECT_TYPE),
		),
		(
			"getScriptVersion".to_owned(),
			Json::text(COMPONENT_SCRIPT_VERSION),
		),
		("getObsolete".to_owned(), flag(false)),
		("isDebugOnly".to_owned(), flag(false)),
		("isEnabled".to_owned(), flag(true)),
		("isoMasterOnly".to_owned(), flag(true)),
	]
}

/// C4.
fn attribute_container(component: &Component) -> String {
	let names: String = component
		.attribute_names_in_listed_order()
		.iter()
		.map(|name| format!("{name};"))
		.collect();
	format!("{ATTRIBUTE_CONTAINER_PREFIX}{names}{ATTRIBUTE_CONTAINER_SUFFIX}")
}

/// C5.
fn fluid_container_props(component: &Component) -> Props {
	let settings = component.fluid_container_settings();
	let mut props = vec![
		(
			"getCapacity".to_owned(),
			number(f64::from(settings.capacity)),
		),
		(
			"getContainerName".to_owned(),
			tagged("s:", &settings.container_name),
		),
		("getCanEmpty".to_owned(), flag(settings.can_empty)),
		("getInputLocked".to_owned(), flag(settings.input_locked)),
		("isHiddenAmount".to_owned(), flag(settings.hidden_amount)),
		(
			"isFilledWithCleanWater".to_owned(),
			flag(settings.fills_with_clean_water),
		),
		(
			"isInitialFluidsIsRandom".to_owned(),
			flag(settings.initial_fluids_are_random),
		),
		(
			"getRainCatcher".to_owned(),
			number(f64::from(settings.rain_factor)),
		),
		(
			"getTransferRate".to_owned(),
			number(f64::from(settings.transfer_rate)),
		),
		(
			"getCustomDrinkSound".to_owned(),
			tagged("s:", &settings.custom_drink_sound),
		),
	];
	if let Some(filter) = &component.whitelist {
		props.push((
			"getWhitelistCopy".to_owned(),
			tagged("o:", &filter.display_text()),
		));
	}
	if let Some(filter) = &component.blacklist {
		props.push((
			"getBlacklistCopy".to_owned(),
			tagged("o:", &filter.display_text()),
		));
	}
	if settings.initial_fluid_count > 0 {
		props.push((
			"getInitialFluids".to_owned(),
			repeated(INITIAL_FLUID_TEXT, settings.initial_fluid_count),
		));
	}
	props
}

fn repeated(text: &str, count: u32) -> Json {
	Json::array((0..count).map(|_| tagged("o:", text)))
}

/// D20: present once the key appears; one object with no values per model.
pub fn vehicle_part_models(item: &ItemScript) -> Option<Json> {
	let count = item.vehicle_part_model_count()?;
	Some(Json::array(
		(0..count).map(|_| nested(VEHICLE_PART_MODEL_CLASS, Vec::new())),
	))
}
