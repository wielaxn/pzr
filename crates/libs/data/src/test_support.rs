//! Helpers for tests that read invented scripts. Each script kind's tests build their own loader over
//! [`read_modules`]; the tests that need several kinds together use the loader in `loaded`.

use pz_core::WorldRng;

use crate::script::{Block, DefinitionOrigin, LoadProblem, ScriptFile, read_script_texts};

/// A script file of a source, for tests.
pub fn file(source: &str, path: &str) -> ScriptFile {
	ScriptFile {
		source_id: source.to_owned(),
		relative_path: path.to_owned(),
		path: path.into(),
	}
}

/// Invented base-game files, in the given order, with their texts.
pub fn texts(files: &[(&str, &str)]) -> Vec<(ScriptFile, String)> {
	files
		.iter()
		.map(|(path, text)| (file("pz-vanilla", path), (*text).to_owned()))
		.collect()
}

/// Gives every module block of invented base-game files, in the given order, to `visit`.
pub fn read_modules(
	files: &[(&str, &str)],
	visit: impl FnMut(&Block<'_>, DefinitionOrigin<'_>),
) -> Vec<LoadProblem> {
	read_script_texts(&texts(files), visit)
}

/// Characters that matter to the grammar, drawn more often than other bytes.
const SYNTAX_ALPHABET: &[u8] = b"{}{},,,===;;:/**/ \t\n\r\"'.-+0123456789eEpxXfFabcmodulitemcomponentWeightTagsIcon\xef\xbb\xbf";

pub fn random_script(rng: &mut WorldRng, length: usize) -> String {
	let bytes: Vec<u8> = (0..length)
		.map(|_| {
			if rng.chance(0.9) {
				SYNTAX_ALPHABET[rng.below(SYNTAX_ALPHABET.len() as u64) as usize]
			} else {
				rng.next_u32() as u8
			}
		})
		.collect();
	String::from_utf8_lossy(&bytes).into_owned()
}
