//! Tests that read several script kinds together: recipes against items, fluids and timed actions, evolved
//! recipes joined to items, entities against skins and recipes, and the errors that refuse the world. A test
//! that needs one kind only is in that kind's own tests and loads it alone.

use crate::LoadedScripts;
use crate::load_script_texts;
use pz_data::test_support::texts;

mod entity_links;
mod evolved_join;
mod recipe_values;
mod script_errors;
mod world_start;

/// Reads the invented base-game files with every kind's reader.
fn load(files: &[(&str, &str)]) -> LoadedScripts {
	load_script_texts(&texts(files))
}
