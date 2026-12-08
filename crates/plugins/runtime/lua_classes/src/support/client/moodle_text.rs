//! The translated texts of a moodle: its display name and its description at a level (spec/ui/body-and-moodles.md BM6).

use super::ClientState;
use super::moodle_kind::MoodleKind;

/// The highest level a moodle has, and the level the keys are clamped to (BM6).
pub const TOP_LEVEL: u8 = 4;
/// The text of a level below 1 (BM6, edge cases).
const INVALID_LEVEL_TEXT: &str = "Invalid Moodle Level";

/// The translation text for a key of the moodle: the key itself when the language has none.
fn text_of(
	state: &ClientState,
	key: &str,
) -> String {
	state.texts.borrow().get_text_or_null(key, &[]).unwrap_or_else(|| key.to_owned())
}

/// The display name of the moodle at the level: the text of `Moodles_<name>_lvl<level>`.
pub fn display_name(
	state: &ClientState,
	kind: MoodleKind,
	level: u8,
) -> String {
	if level < 1 {
		return INVALID_LEVEL_TEXT.to_owned();
	}
	text_of(state, &format!("Moodles_{}_lvl{}", kind.key_stem(), level.min(TOP_LEVEL)))
}

/// The description of the moodle at the level: the text of `Moodles_<name>_desc_lvl<level>`.
pub fn description(
	state: &ClientState,
	kind: MoodleKind,
	level: u8,
) -> String {
	if level < 1 {
		return INVALID_LEVEL_TEXT.to_owned();
	}
	text_of(state, &format!("Moodles_{}_desc_lvl{}", kind.key_stem(), level.min(TOP_LEVEL)))
}
