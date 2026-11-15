//! The tile sprites' properties for the cases that make an object from a sprite name: the survey of the stock's tile dump that the container checker
//! reads (`.local/scratch/dc/sprites_slim.jsonl`, one line per sprite with its properties and flags).

use std::collections::{BTreeMap, HashMap};
use std::fs;

use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_probe_kit::config::repo_root;
use serde_json::Value as Json;

const SURVEY_FILE: &str = ".local/scratch/dc/sprites_slim.jsonl";

/// The properties of every sprite the survey lists, flags included as properties with an empty text.
#[derive(Debug)]
pub struct SurveyedSprites {
	by_name: HashMap<String, BTreeMap<String, String>>,
}

impl SurveyedSprites {
	/// Reads the survey; the error says which file is missing and how to make it.
	pub fn read() -> Result<SurveyedSprites, String> {
		let path = repo_root().join(SURVEY_FILE);
		let text = fs::read_to_string(&path).map_err(|e| {
			format!(
				"{} is not readable ({e}); `python3 tests/oracle/doors_containers/make_lists.py` writes it",
				path.display()
			)
		})?;
		let by_name = text
			.lines()
			.filter_map(|line| serde_json::from_str::<Json>(line).ok())
			.filter_map(|sprite| {
				Some((sprite["name"].as_str()?.to_owned(), properties_of(&sprite)))
			})
			.collect();
		Ok(SurveyedSprites {
			by_name,
		})
	}
}

fn properties_of(sprite: &Json) -> BTreeMap<String, String> {
	let mut properties: BTreeMap<String, String> = sprite["props"]
		.as_object()
		.into_iter()
		.flatten()
		.filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
		.collect();
	for flag in sprite["flags"].as_array().into_iter().flatten().filter_map(Json::as_str) {
		properties.entry(flag.to_owned()).or_default();
	}
	properties
}

impl SpriteDefinitions for SurveyedSprites {
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>> {
		self.by_name.get(name).cloned()
	}
}
