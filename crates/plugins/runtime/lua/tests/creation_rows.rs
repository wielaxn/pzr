//! The creation rules against the stock's rows (spec/sim/player-creation.md PS3 to PS6; the golden run of `tests/oracle/player/creation_probe.lua`, checked
//! by `tests/oracle/player/check_creation.py`): every profession, every trait alone and the combinations make a character with the stock's skill levels,
//! experience, traits, boost map, weight and known recipes. The characters are made by the build's character step over the shipped Lua, so the level
//! handler that rewrites the Fitness and Strength traits and the recipes a level unlocks run as in the game.
//! Needs the install named in `.local/config.toml`, the API list and the golden run; without them the test says so and passes.

use std::collections::BTreeMap;

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};
use serde_json::Value;

const GOLDEN_FOLDER: &str = ".local/golden/sim/player_creation";
const GOLDEN_FILE: &str = "out.jsonl";
const UNEMPLOYED: &str = "base:unemployed";

/// One row of the golden run: what the stock's character held after the apply steps.
struct Row {
	kind: String,
	name: String,
	levels: BTreeMap<String, (u32, f64)>,
	boost: BTreeMap<String, i64>,
	traits: Vec<String>,
	weight: f64,
	recipes: Vec<String>,
}

fn newest_golden_file() -> Option<std::path::PathBuf> {
	let runs = std::fs::read_dir(repo_root().join(GOLDEN_FOLDER)).ok()?;
	let mut dirs: Vec<_> = runs
		.filter_map(|entry| Some(entry.ok()?.path()))
		.filter(|dir| dir.join(GOLDEN_FILE).is_file())
		.collect();
	dirs.sort();
	dirs.pop().map(|dir| dir.join(GOLDEN_FILE))
}

fn parse_row(line: &str) -> Option<Row> {
	let json: Value = serde_json::from_str(line).ok()?;
	let kind = json["kind"].as_str()?;
	if !["prof", "trait", "combo"].contains(&kind) {
		return None;
	}
	let words = |key: &str, separator: char| -> Vec<String> {
		let text = json[key].as_str().unwrap_or_default();
		let mut found: Vec<String> =
			text.split(separator).filter(|part| !part.is_empty()).map(str::to_owned).collect();
		found.sort();
		found
	};
	let levels = json["perks"]
		.as_str()?
		.split_whitespace()
		.filter_map(|token| {
			let (name, rest) = token.split_once('=')?;
			let (level, points) = rest.split_once('/')?;
			Some((name.to_owned(), (level.parse().ok()?, points.parse().ok()?)))
		})
		.collect();
	let boost = json["boost"]
		.as_str()?
		.split_whitespace()
		.filter_map(|token| {
			let (name, level) = token.split_once('=')?;
			Some((name.to_owned(), level.parse().ok()?))
		})
		.collect();
	Some(Row {
		kind: kind.to_owned(),
		name: json["name"].as_str()?.to_owned(),
		levels,
		boost,
		traits: words("traits", ','),
		weight: json["weight"].as_f64()?,
		recipes: words("recipes", ';'),
	})
}

/// The profession and the chosen traits of a row: a profession row has none, a trait row is chosen by the unemployed, a combination names both.
fn choice_of(row: &Row) -> (String, Vec<String>) {
	match row.kind.as_str() {
		"prof" => (row.name.clone(), Vec::new()),
		"trait" => (UNEMPLOYED.to_owned(), vec![row.name.clone()]),
		_ => {
			let mut parts = row.name.split('+').map(str::to_owned);
			let profession = parts.next().unwrap_or_default();
			(profession, parts.collect())
		}
	}
}

/// The Lua that makes the screens' choice: the description with the profession's boosts, and the list of traits the occupation screen sends (the traits
/// the profession grants, the chosen ones and the traits those grant).
fn choose_chunk(
	profession: &str,
	traits: &[String],
) -> String {
	let chosen: Vec<String> = traits.iter().map(|id| format!("'{id}'")).collect();
	format!(
		r#"
local PROFESSION, CHOSEN = '{profession}', {{ {chosen} }}
local function registered(text)
	if text:find(':') then return text end
	return 'base:' .. text:gsub('_', ''):lower()
end
local function closure(list, definition, seen)
	local granted = definition:getGrantedTraits()
	for i = 0, granted:size() - 1 do
		local trait = granted:get(i)
		if not seen[tostring(trait)] then
			seen[tostring(trait)] = true
			list:add(trait)
			closure(list, CharacterTraitDefinition.getCharacterTraitDefinition(trait), seen)
		end
	end
end
local desc = SurvivorFactory.CreateSurvivor()
local professions = CharacterProfessionDefinition.getProfessions()
local definition
for i = 0, professions:size() - 1 do
	if tostring(professions:get(i):getType()) == PROFESSION then definition = professions:get(i) end
end
desc:setProfessionSkills(definition)
desc:setCharacterProfession(definition:getType())
local list = ArrayList.new()
closure(list, definition, {{}})
local traitDefinitions = CharacterTraitDefinition.getTraits()
for _, id in ipairs(CHOSEN) do
	for i = 0, traitDefinitions:size() - 1 do
		local trait = traitDefinitions:get(i):getType()
		if trait and registered(tostring(trait)) == id then
			list:add(trait)
			closure(list, traitDefinitions:get(i), {{ [tostring(trait)] = true }})
		end
	end
end
getWorld():setLuaPlayerDesc(desc)
for i = 0, list:size() - 1 do getWorld():addLuaTrait(list:get(i)) end
"#,
		chosen = chosen.join(", ")
	)
}

const READ_CHUNK: &str = r#"
local p = getSpecificPlayer(0)
local perks = {}
for name, perk in pairs(Perks) do
	local ok, level = pcall(function() return p:getPerkLevel(perk) end)
	if ok and type(level) == "number" then
		local xp = p:getXp():getXP(perk)
		if level ~= 0 or xp ~= 0 then perks[#perks + 1] = name .. "=" .. level .. "/" .. xp end
	end
end
local traits, known = {}, p:getCharacterTraits():getKnownTraits()
for i = 0, known:size() - 1 do traits[#traits + 1] = tostring(known:get(i)) end
local recipes, list = {}, p:getKnownRecipes()
for i = 0, list:size() - 1 do recipes[#recipes + 1] = list:get(i) end
return table.concat(perks, " "), table.concat(traits, ","), p:getNutrition():getWeight(), table.concat(recipes, ";")
"#;

fn booted(cache: &std::path::Path) -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST}");
		return None;
	}
	let start = ClientStart {
		cache_dir: Some(cache.to_path_buf()),
		..ClientStart::default()
	};
	Some(LuaHost::boot_client(&install, None, &start).expect("the client boots"))
}

/// A trait as the Lua prints it, in the form the scripts register it: `base:` and the name; a constant of the simulation's own prints as its member name.
fn registered(text: &str) -> String {
	if text.contains(':') {
		return text.to_owned();
	}
	let spelled: String = text.chars().filter(|c| *c != '_').collect::<String>().to_lowercase();
	format!("base:{spelled}")
}

/// What the character made for a row holds, in the same form as the row.
struct Made {
	levels: BTreeMap<String, (u32, f64)>,
	traits: Vec<String>,
	weight: f64,
	recipes: Vec<String>,
}

fn make_character(
	host: &LuaHost,
	profession: &str,
	traits: &[String],
) -> Made {
	let client = host.client();
	client.setup.borrow_mut().traits.clear();
	client.survivor.replace(Default::default());
	host.lua().exec(&choose_chunk(profession, traits), "=choose").expect("the choice is made");
	let errors = host.make_new_character().expect("the character step runs");
	let report = host.lua().eval(READ_CHUNK, "=read").expect("the character reads");
	let text = |at: usize| report[at].as_text().unwrap_or_default();
	let levels = text(0)
		.split_whitespace()
		.filter_map(|token| {
			let (name, rest) = token.split_once('=')?;
			let (level, points) = rest.split_once('/')?;
			Some((name.to_owned(), (level.parse().ok()?, points.parse().ok()?)))
		})
		.collect();
	let mut known: Vec<String> =
		text(1).split(',').filter(|part| !part.is_empty()).map(registered).collect();
	known.sort();
	let mut recipes: Vec<String> =
		text(3).split(';').filter(|part| !part.is_empty()).map(str::to_owned).collect();
	recipes.sort();
	assert!(
		errors.iter().all(|error| !error.event.starts_with("LevelPerk")),
		"the level handler failed for {profession} {traits:?}: {errors:?}"
	);
	Made {
		levels,
		traits: known,
		weight: report[2].as_number().expect("a weight"),
		recipes,
	}
}

fn differences(
	row: &Row,
	made: &Made,
	boost: &BTreeMap<String, i64>,
) -> Vec<String> {
	let mut found = Vec::new();
	if row.levels != made.levels {
		found.push(format!("levels {:?} want {:?}", made.levels, row.levels));
	}
	if &row.boost != boost {
		found.push(format!("boost {boost:?} want {:?}", row.boost));
	}
	if row.traits != made.traits {
		found.push(format!("traits {:?} want {:?}", made.traits, row.traits));
	}
	if (row.weight - made.weight).abs() > 1e-6 {
		found.push(format!("weight {} want {}", made.weight, row.weight));
	}
	if row.recipes != made.recipes {
		found.push(format!("recipes {:?} want {:?}", made.recipes, row.recipes));
	}
	found
}

#[test]
fn every_profession_trait_and_combination_gives_the_stocks_character() {
	let Some(file) = newest_golden_file() else {
		eprintln!("skipped: no golden run in {GOLDEN_FOLDER}");
		return;
	};
	let cache = std::env::temp_dir().join(format!("pz-creation-rows-{}", std::process::id()));
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let Some(host) = booted(&cache) else {
		return;
	};
	host.run_server_folder().expect("the server Lua runs");
	let rows: Vec<Row> = std::fs::read_to_string(file)
		.expect("the golden file")
		.lines()
		.filter_map(parse_row)
		.collect();
	assert_eq!(rows.len(), 131, "the golden run has 25 professions, 97 traits and 9 combinations");
	let mut failures = Vec::new();
	for row in &rows {
		let (profession, traits) = choice_of(row);
		let made = make_character(&host, &profession, &traits);
		let boost: BTreeMap<String, i64> = kept_boost_map(&host);
		let found = differences(row, &made, &boost);
		if !found.is_empty() {
			failures.push(format!("{} {}: {}", row.kind, row.name, found.join("; ")));
		}
	}
	let _ = std::fs::remove_dir_all(&cache);
	assert!(
		failures.is_empty(),
		"{} of {} rows differ:\n{}",
		failures.len(),
		rows.len(),
		failures.join("\n")
	);
}

/// The boost map the description holds after the character step: at most level 3 of each skill (PS3).
fn kept_boost_map(host: &LuaHost) -> BTreeMap<String, i64> {
	host.client()
		.survivor
		.borrow()
		.boosts
		.iter()
		.map(|(perk, level)| (perk.id().to_owned(), i64::from(level)))
		.collect()
}
