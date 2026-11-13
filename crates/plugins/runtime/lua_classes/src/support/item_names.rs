//! The names an item shows: its display name (the translated name of its script) and its name, which adds what the item is at the moment: a
//! food's freshness, the fluid a bottle holds (spec: item-derived-properties.md N1 to N4 for the display name; the rest is measured on the
//! 5,092 items of the build, see the open question `sim.inventory.names.001`).

use pz_actors::headless::CharacterHost;
use pz_data_text::translations::TextArg;
use pz_items::fluids::FluidBook;
use pz_items::food::Food;
use pz_items::inventory::{Item, ItemId};

use crate::support::client::ClientState;
use crate::support::host::Host;

/// The tags of a food that keep the word `Uncooked` out of its name.
const NO_UNCOOKED_WORD_TAGS: [&str; 3] =
	["base:alreadycooked", "base:hidecooked", "base:hideuncooked"];
const FRESH_TEXT: &str = "Tooltip_food_Fresh";
const STALE_TEXT: &str = "Tooltip_food_Stale";
const ROTTEN_TEXT: &str = "Tooltip_food_Rotten";
const UNCOOKED_TEXT: &str = "Tooltip_food_Uncooked";
const FLUID_NAME_TEXT_PREFIX: &str = "Fluid_Name_";
const FLUID_CONTAINER_TEXT_PREFIX: &str = "Fluid_Container_";
const EMPTY_FLUID_TEXT: &str = "Fluid_HoldingNone";
const SEALED_TEXT: &str = "Fluid_Sealed";
const TAINTED_TEXT: &str = "Fluid_Tainted";
/// The fluid that makes a container's name say it holds tainted water.
const TAINTED_FLUID: &str = "TaintedWater";
const VEHICLE_PART_NAME_TEXT: &str = "IGUI_ItemNameMechanicalType";
const VEHICLE_TYPE_TEXT_PREFIX: &str = "IGUI_VehicleType_";

/// `getDisplayName`: the translated name of the item's script (the full type when the language has none).
pub fn display_name(
	host: &Host,
	item: &Item,
) -> String {
	let client = host.client();
	let full_type = item.full_type().to_owned();
	let key = display_name_key(client, &full_type);
	let name = client
		.texts
		.borrow()
		.translator()
		.item_name_from_full_type(&full_type, &|_: &str| key.clone());
	name.filter(|text| !text.is_empty()).unwrap_or(full_type)
}

fn display_name_key(
	client: &ClientState,
	full_type: &str,
) -> Option<String> {
	let items = client.items.borrow();
	let position = items.position_of(full_type)?;
	items.script(position)?.display_name_key().map(str::to_owned)
}

/// `getName`: the name set by hand or by a creation hook, else the display name with what the item is now.
pub fn item_name(
	host: &Host,
	world: &CharacterHost,
	id: ItemId,
) -> String {
	let items = world.items();
	let item = items.item(id);
	if let Some(name) = item.fields().name() {
		return named_by_hand(host, item, name);
	}
	let display = display_name(host, item);
	if let Some(vehicle_type) = item.facts().vehicle_type() {
		return vehicle_part_name(host, &display, vehicle_type);
	}
	if let Some(food) = item.food() {
		return with_words(&display, &food_words(host, item, food));
	}
	match (world.item_data(), item.fluid_container()) {
		(Ok(data), Some(fluids)) => fluid_name(host, item, fluids, &data.fluids, &display),
		_ => display,
	}
}

/// The name a hand or a creation function gave: a food still shows how fresh it is and whether it is uncooked after the name.
fn named_by_hand(
	host: &Host,
	item: &Item,
	name: &str,
) -> String {
	match item.food() {
		Some(food) => with_words(name, &food_words(host, item, food)),
		None => name.to_owned(),
	}
}

/// The name of a vehicle part: `Gas Tank - Big (Sports Vehicle)`.
fn vehicle_part_name(
	host: &Host,
	display: &str,
	vehicle_type: i32,
) -> String {
	let class_of_vehicle = text_of(host, &format!("{VEHICLE_TYPE_TEXT_PREFIX}{vehicle_type}"));
	let args = [TextArg::Text(display.to_owned()), TextArg::Text(class_of_vehicle)];
	host.client()
		.texts
		.borrow()
		.get_text_or_null(VEHICLE_PART_NAME_TEXT, &args)
		.unwrap_or_else(|| display.to_owned())
}

/// `Name (word, word)`, or the name alone without words.
fn with_words(
	name: &str,
	words: &[String],
) -> String {
	if words.is_empty() {
		name.to_owned()
	} else {
		format!("{name} ({})", words.join(", "))
	}
}

/// The words of a food's name: how fresh it is when it can spoil, and `Uncooked` for a cookable food that does not hide the word.
fn food_words(
	host: &Host,
	item: &Item,
	food: &Food,
) -> Vec<String> {
	let mut words = Vec::new();
	if food.can_spoil() {
		words.push(text_of(host, freshness_key(food)));
	}
	if shows_uncooked(item, food) {
		words.push(text_of(host, UNCOOKED_TEXT));
	}
	words
}

fn freshness_key(food: &Food) -> &'static str {
	if food.is_rotten() {
		ROTTEN_TEXT
	} else if food.is_stale() {
		STALE_TEXT
	} else {
		FRESH_TEXT
	}
}

fn shows_uncooked(
	item: &Item,
	food: &Food,
) -> bool {
	item.facts().is_cookable()
		&& !food.is_cooked()
		&& !food.is_burnt()
		&& !NO_UNCOOKED_WORD_TAGS.iter().any(|tag| item.facts().has_tag(tag))
}

/// The name of an item with a fluid container: `Water (Plastic Bottle)`, `Wine (Glass Bottle) (Sealed)`, or `Empty Plastic Bottle` for an empty one.
/// A container whose kind has no text of its own keeps the display name.
fn fluid_name(
	host: &Host,
	item: &Item,
	fluids: &pz_items::fluids::FluidContainer,
	book: &FluidBook,
	display: &str,
) -> String {
	let Some(facts) = item.facts().fluid_container() else {
		return display.to_owned();
	};
	let Some(container) =
		text_or_none(host, &format!("{FLUID_CONTAINER_TEXT_PREFIX}{}", facts.container_name))
	else {
		return display.to_owned();
	};
	let Some(fluid) = largest_fluid(fluids, book) else {
		return empty_name(host, &container);
	};
	let fluid = text_of(host, &format!("{FLUID_NAME_TEXT_PREFIX}{fluid}"));
	let tainted = holds_tainted_water(fluids, book).then(|| text_of(host, TAINTED_TEXT));
	let sealed = (!facts.opened).then(|| text_of(host, SEALED_TEXT));
	let marks: String =
		[tainted, sealed].into_iter().flatten().map(|word| format!(" {word}")).collect();
	format!("{fluid} ({container}){marks}")
}

/// Whether any of the container's fluid is tainted water.
fn holds_tainted_water(
	fluids: &pz_items::fluids::FluidContainer,
	book: &FluidBook,
) -> bool {
	fluids.entries().iter().any(|entry| book.info(entry.fluid).name == TAINTED_FLUID)
}

/// The name of the fluid with the largest amount in the container.
fn largest_fluid(
	fluids: &pz_items::fluids::FluidContainer,
	book: &FluidBook,
) -> Option<String> {
	let largest = fluids.entries().iter().max_by(|a, b| a.amount.total_cmp(&b.amount))?;
	Some(book.info(largest.fluid).name.clone())
}

fn empty_name(
	host: &Host,
	container: &str,
) -> String {
	let args = [TextArg::Text(container.to_owned())];
	host.client()
		.texts
		.borrow()
		.get_text_or_null(EMPTY_FLUID_TEXT, &args)
		.unwrap_or_else(|| container.to_owned())
}

/// The text of a key in the language in force, or nothing when the language has none.
fn text_or_none(
	host: &Host,
	key: &str,
) -> Option<String> {
	host.client().texts.borrow().get_text_or_null(key, &[])
}

/// The text of a key in the language in force (the key itself when there is none).
fn text_of(
	host: &Host,
	key: &str,
) -> String {
	host.client().texts.borrow().get_text_or_null(key, &[]).unwrap_or_else(|| key.to_owned())
}
