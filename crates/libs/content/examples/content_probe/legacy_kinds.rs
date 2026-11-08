//! Probe `legacy-kinds`: what the engine reads from the invented scripts of experiment E33 (string lists, item
//! filters, fluid filters, unique recipes, legacy recipes), as facts for harness `data_legacy_kinds`. Run it with the
//! E33 mod (`--mod T48=FOLDER`).

use pz_content::load_world;
use pz_data::script::script_sources;

use crate::dump::write_lines;
use pz_probe_kit::ordered::Json;

use crate::options;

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

fn texts(values: &[String]) -> Json {
	Json::texts(values)
}

fn fact(kind: &str, name: &str, fields: Vec<(&str, Json)>) -> String {
	let mut all = vec![("kind", Json::text(kind)), ("name", Json::text(name))];
	all.extend(fields);
	Json::object(all).line()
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
				("whitelist", Json::from(s.is_white_list)),
				("single", Json::from(s.is_single_fluid())),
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
					recipe.base_item.as_deref().map_or(Json::Null, Json::text),
				),
				("items", texts(&recipe.items)),
				("hunger", Json::from(recipe.hunger_bonus)),
				("happiness", Json::from(recipe.happiness_bonus)),
				("boredom", Json::from(recipe.boredom_bonus)),
			],
		));
	}
	for recipe in kinds
		.legacy_recipes
		.iter()
		.filter(|r| r.identity.name.starts_with(NAME_PREFIX))
	{
		let sources: Vec<Json> = recipe
			.sources
			.iter()
			.map(|s| {
				Json::array([
					texts(&s.items),
					Json::from(s.count),
					Json::from(s.use_amount),
					Json::from(s.keep),
					Json::from(s.destroy),
				])
			})
			.collect();
		lines.push(fact(
			"legacy_recipe",
			&recipe.identity.name,
			vec![("sources", Json::array(sources))],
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
					.into(),
			),
			(
				"unique",
				kinds
					.unique_recipes
					.iter()
					.filter(|r| !r.identity.name.starts_with(NAME_PREFIX))
					.count()
					.into(),
			),
			(
				"filters",
				kinds
					.item_filters
					.iter()
					.filter(|r| !r.identity.name.starts_with(NAME_PREFIX))
					.count()
					.into(),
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
