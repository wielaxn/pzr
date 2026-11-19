//! What an item's script says about the models and the literature lists a creation function reads: the static and world models, the lists
//! of models by index, the weapon sprites, and the subjects of books and magazines (spec: sim/item-oncreate.md OC7, OC8, OC19).

use pz_data_items::items::ItemScript;

/// The module prefix of a subject id in a script (`base:history`).
const MODULE_SEPARATOR: char = ':';
/// The separator of the subjects in the `magazine_subject` text.
const SUBJECT_SEPARATOR: char = ';';

/// The models a script names and the subjects it lists.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScriptModels {
	static_model: Option<String>,
	static_model_on: Option<String>,
	world_static_model: Option<String>,
	static_models_by_index: Vec<String>,
	world_static_models_by_index: Vec<String>,
	weapon_sprite: Option<String>,
	weapon_sprites_by_index: Vec<String>,
	book_subjects: Vec<String>,
	magazine_subjects: Vec<String>,
}

impl ScriptModels {
	pub(super) fn from_script(script: &ItemScript) -> ScriptModels {
		let list = |key: &str| script.list_key(key).map(<[String]>::to_vec).unwrap_or_default();
		ScriptModels {
			static_model: script.static_model().map(str::to_owned),
			static_model_on: script.key_text("staticmodelon").map(str::to_owned),
			world_static_model: script.world_static_model().map(str::to_owned),
			static_models_by_index: list("staticmodelsbyindex"),
			world_static_models_by_index: list("worldstaticmodelsbyindex"),
			weapon_sprite: script.key_text("weaponsprite").map(str::to_owned),
			weapon_sprites_by_index: list("weaponspritesbyindex"),
			book_subjects: subject_ids(&list("book_subject")),
			magazine_subjects: subject_ids(&magazine_subject_list(script)),
		}
	}

	/// The model the item is held as at `model_index`: the entry of the by-index list, else the script's `StaticModel`, else a weapon's sprite.
	pub fn static_model(
		&self,
		model_index: i32,
	) -> Option<&str> {
		entry_at(&self.static_models_by_index, model_index)
			.or(entry_at(&self.weapon_sprites_by_index, model_index))
			.or(self.static_model.as_deref())
			.or(self.weapon_sprite.as_deref())
	}

	/// The model the item is held as while it is switched on (`StaticModelOn`: a torch with its lit picture); none when the script names none.
	pub fn static_model_on(&self) -> Option<&str> {
		self.static_model_on.as_deref()
	}

	/// The model the item has on the ground at `model_index`: the entry of the by-index list, else the script's `WorldStaticModel`.
	pub fn world_static_model(
		&self,
		model_index: i32,
	) -> Option<&str> {
		entry_at(&self.world_static_models_by_index, model_index)
			.or(self.world_static_model.as_deref())
	}

	/// OC19: how many models the item can be drawn as: the longer of its two by-index lists, or the list of its weapon sprites; 0 for none.
	pub fn model_count(&self) -> usize {
		let by_index =
			self.static_models_by_index.len().max(self.world_static_models_by_index.len());
		by_index.max(self.weapon_sprites_by_index.len())
	}

	/// The subjects of a book, lower case, without a module.
	pub fn book_subjects(&self) -> &[String] {
		&self.book_subjects
	}

	/// The subjects of a magazine, lower case, without a module.
	pub fn magazine_subjects(&self) -> &[String] {
		&self.magazine_subjects
	}
}

fn entry_at(
	list: &[String],
	index: i32,
) -> Option<&str> {
	usize::try_from(index).ok().and_then(|at| list.get(at)).map(String::as_str)
}

/// `magazine_subject` is a text of `;` separated ids.
fn magazine_subject_list(script: &ItemScript) -> Vec<String> {
	script
		.key_text("magazine_subject")
		.map(|text| text.split(SUBJECT_SEPARATOR).map(str::to_owned).collect())
		.unwrap_or_default()
}

/// Subject ids as the tables write them: lower case, without the module prefix. An empty id is dropped.
fn subject_ids(written: &[String]) -> Vec<String> {
	written
		.iter()
		.map(|id| {
			id.rsplit(MODULE_SEPARATOR).next().unwrap_or_default().trim().to_ascii_lowercase()
		})
		.filter(|id| !id.is_empty())
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn models(
		by_index: &[&str],
		plain: Option<&str>,
	) -> ScriptModels {
		ScriptModels {
			static_model: plain.map(str::to_owned),
			static_models_by_index: by_index.iter().map(|m| (*m).to_owned()).collect(),
			..ScriptModels::default()
		}
	}

	#[test]
	fn the_by_index_entry_wins_over_the_plain_model() {
		let models = models(&["Photo_People1", "Photo_People2"], Some("Base.Photo"));
		assert_eq!(models.static_model(1), Some("Photo_People2"));
	}

	#[test]
	fn an_index_outside_the_list_falls_back_to_the_plain_model() {
		let models = models(&["A"], Some("Base.Photo"));
		assert_eq!(models.static_model(-1), Some("Base.Photo"));
		assert_eq!(models.static_model(3), Some("Base.Photo"));
	}

	#[test]
	fn a_weapon_without_a_static_model_is_held_as_its_sprite() {
		let models = ScriptModels {
			weapon_sprite: Some("BrassNameplate".to_owned()),
			..ScriptModels::default()
		};
		assert_eq!(models.static_model(-1), Some("BrassNameplate"));
		assert_eq!(models.world_static_model(-1), None);
	}

	#[test]
	fn the_model_count_is_the_longer_by_index_list() {
		let models = ScriptModels {
			static_models_by_index: vec!["A".to_owned()],
			world_static_models_by_index: vec!["A".to_owned(), "B".to_owned()],
			..ScriptModels::default()
		};
		assert_eq!(models.model_count(), 2);
	}

	#[test]
	fn subjects_lose_their_module_and_their_case() {
		let written = ["base:History".to_owned(), "Fashion".to_owned(), String::new()];
		assert_eq!(subject_ids(&written), ["history", "fashion"]);
	}
}
