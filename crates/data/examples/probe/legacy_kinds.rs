//! Probe `legacy-kinds`: what the engine reads from the invented scripts of experiment E33 (string lists, item
//! filters, fluid filters, unique recipes, legacy recipes), as facts for harness `data_legacy_kinds`. Run it with the
//! E33 mod (`--mod T48=FOLDER`).

use pz_data::load_world;
use pz_data::script::script_sources;

use crate::dump::write_lines;
use crate::{json, options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_legacy_kinds.jsonl";
/// The invented names of the experiment all start with this.
const NAME_PREFIX: &str = "Zz";
/// The items the experiment asked each item filter about.
const PROBE_ITEMS: [&str; 9] = [
	"Base.Axe",
	"Base.Hammer",
	"Base.Nails",
	"Base.Log",
	"Base.Apple",
	"Base.Pistol",
	"Base.Bandage",
	"Base.WaterBottle",
	"Base.Plank",
];

fn texts(values: &[String]) -> String {
	json::array(&values.iter().map(|v| json::string(v)).collect::<Vec<_>>())
}

fn fact(kind: &str, name: &str, fields: Vec<(&str, String)>) -> String {
	let mut all = vec![
		("kind".to_owned(), json::string(kind)),
		("name".to_owned(), json::string(name)),
	];
	all.extend(fields.into_iter().map(|(k, v)| (k.to_owned(), v)));
	json::object(&all)
}

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
	let loaded =
		load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
	let kinds = &loaded.unused_kinds;
	let mut lines = Vec::new();
	for list in kinds
		.string_lists
		.iter()
		.filter(|l| l.identity.name.starts_with(NAME_PREFIX))
	{
		lines.push(fact(
			"string_list",
			&list.identity.name,
			vec![("values", texts(&list.values))],
		));
	}
	for filter in kinds
		.item_filters
		.iter()
		.filter(|f| f.identity.name.starts_with(NAME_PREFIX))
	{
		let allowed: Vec<String> = PROBE_ITEMS
			.iter()
			.filter(|full| {
				loaded
					.items
					.catalog
					.get(full)
					.is_some_and(|item| filter.allows_item(item))
			})
			.map(|full| (*full).to_owned())
			.collect();
		lines.push(fact(
			"item_filter",
			&filter.identity.name,
			vec![("allowed", texts(&allowed))],
		));
	}
	for filter in kinds
		.fluid_filters
		.iter()
		.filter(|f| f.identity.name.starts_with(NAME_PREFIX))
	{
		let s = &filter.settings;
		lines.push(fact(
			"fluid_filter",
			&filter.identity.name,
			vec![
				("whitelist", s.is_white_list.to_string()),
				("single", s.is_single_fluid().to_string()),
				("fluids", texts(&s.fluids)),
				("categories", texts(&s.categories)),
			],
		));
	}
	for recipe in kinds
		.unique_recipes
		.iter()
		.filter(|r| r.identity.name.starts_with(NAME_PREFIX))
	{
		lines.push(fact(
			"unique_recipe",
			&recipe.identity.name,
			vec![
				(
					"base",
					recipe
						.base_item
						.as_deref()
						.map_or("null".to_owned(), json::string),
				),
				("items", texts(&recipe.items)),
				("hunger", recipe.hunger_bonus.to_string()),
				("happiness", recipe.happiness_bonus.to_string()),
				("boredom", recipe.boredom_bonus.to_string()),
			],
		));
	}
	for recipe in kinds
		.legacy_recipes
		.iter()
		.filter(|r| r.identity.name.starts_with(NAME_PREFIX))
	{
		let sources: Vec<String> = recipe
			.sources
			.iter()
			.map(|s| {
				json::array(&[
					texts(&s.items),
					format!("{}", s.count),
					format!("{}", s.use_amount),
					s.keep.to_string(),
					s.destroy.to_string(),
				])
			})
			.collect();
		lines.push(fact(
			"legacy_recipe",
			&recipe.identity.name,
			vec![("sources", json::array(&sources))],
		));
	}
	lines.push(fact(
		"stock_counts",
		"stock",
		vec![
			(
				"recipes",
				kinds
					.legacy_recipes
					.iter()
					.filter(|r| !r.identity.name.starts_with(NAME_PREFIX))
					.count()
					.to_string(),
			),
			(
				"unique",
				kinds
					.unique_recipes
					.iter()
					.filter(|r| !r.identity.name.starts_with(NAME_PREFIX))
					.count()
					.to_string(),
			),
			(
				"filters",
				kinds
					.item_filters
					.iter()
					.filter(|r| !r.identity.name.starts_with(NAME_PREFIX))
					.count()
					.to_string(),
			),
		],
	));
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe legacy-kinds: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}
