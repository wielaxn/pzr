//! The fields the item creation functions write and the interface reads: the colour and whether it was set by hand, whether the name was
//! set by hand, the model index, the world scale, the used delta of a worn filter, the recipes a piece of literature teaches and the
//! text it is locked by (spec: sim/item-oncreate.md Outputs, OC15 to OC17, OC19).

/// The colour of an item no script or function has tinted.
pub const UNTINTED: [f32; 3] = [1.0, 1.0, 1.0];
/// The model index of an item no creation draw gave one.
pub const NO_MODEL_INDEX: i32 = -1;
/// The world scale of an item no function scaled.
const NORMAL_WORLD_SCALE: f32 = 1.0;

/// What a new item starts with in these fields (the script's list of learned recipes is the only part that varies).
#[derive(Debug, Clone, PartialEq)]
pub struct CreationFields {
	colour: [f32; 3],
	custom_colour: bool,
	display_colour: Option<[f32; 4]>,
	custom_name: bool,
	model_index: i32,
	world_scale: f32,
	used_delta: f32,
	learned_recipes: Option<Vec<String>>,
	locked_by: Option<String>,
	mannequin_script: Option<String>,
}

impl CreationFields {
	/// The fields of a new item whose script teaches `learned_recipes` (none when the script has no such list).
	pub(super) fn new(learned_recipes: Option<Vec<String>>) -> CreationFields {
		CreationFields {
			colour: UNTINTED,
			custom_colour: false,
			display_colour: None,
			custom_name: false,
			model_index: NO_MODEL_INDEX,
			world_scale: NORMAL_WORLD_SCALE,
			used_delta: 0.0,
			learned_recipes,
			locked_by: None,
			mannequin_script: None,
		}
	}

	/// `getColorRed`, `getColorGreen`, `getColorBlue`.
	pub fn colour(&self) -> [f32; 3] {
		self.colour
	}

	/// `setColorRed`, `setColorGreen`, `setColorBlue`: the three channels at once.
	pub fn set_colour(
		&mut self,
		colour: [f32; 3],
	) {
		self.colour = colour;
	}

	/// The colour `setColor` gave the item, with its alpha; none until a function sets one (`getColorInfo` and `getColor` then answer the clothing's
	/// tint or white).
	pub fn display_colour(&self) -> Option<[f32; 4]> {
		self.display_colour
	}

	/// `setColor`: the item's colour and alpha; the three channel fields (`getColorRed` and the others) stay as they are.
	pub fn set_display_colour(
		&mut self,
		colour: [f32; 4],
	) {
		self.display_colour = Some(colour);
	}

	/// `isCustomColor`.
	pub fn is_custom_colour(&self) -> bool {
		self.custom_colour
	}

	/// `setCustomColor`.
	pub fn set_custom_colour(
		&mut self,
		custom: bool,
	) {
		self.custom_colour = custom;
	}

	/// `isCustomName`.
	pub fn is_custom_name(&self) -> bool {
		self.custom_name
	}

	/// `setCustomName`.
	pub fn set_custom_name(
		&mut self,
		custom: bool,
	) {
		self.custom_name = custom;
	}

	/// `getModelIndex`: -1 until a creation draw or a function gives one.
	pub fn model_index(&self) -> i32 {
		self.model_index
	}

	/// `setModelIndex`.
	pub fn set_model_index(
		&mut self,
		index: i32,
	) {
		self.model_index = index;
	}

	/// The scale the item is drawn at on the ground (`setWorldScale`).
	pub fn world_scale(&self) -> f32 {
		self.world_scale
	}

	/// `setWorldScale`.
	pub fn set_world_scale(
		&mut self,
		scale: f32,
	) {
		self.world_scale = scale;
	}

	/// `getUsedDelta` of a piece of clothing: how much of its filter is used up.
	pub fn used_delta(&self) -> f32 {
		self.used_delta
	}

	/// `setUsedDelta` of a piece of clothing.
	pub fn set_used_delta(
		&mut self,
		delta: f32,
	) {
		self.used_delta = delta;
	}

	/// `getLearnedRecipes` of a piece of literature: none when neither its script nor a function gave it a list.
	pub fn learned_recipes(&self) -> Option<&[String]> {
		self.learned_recipes.as_deref()
	}

	/// Replaces the list of recipes the item teaches.
	pub fn set_learned_recipes(
		&mut self,
		recipes: Vec<String>,
	) {
		self.learned_recipes = Some(recipes);
	}

	/// `getLockedBy` of a piece of literature.
	pub fn locked_by(&self) -> Option<&str> {
		self.locked_by.as_deref()
	}

	/// `setLockedBy`.
	pub fn set_locked_by(
		&mut self,
		text: String,
	) {
		self.locked_by = Some(text);
	}

	/// The script of the mannequin a mannequin item stands for; the placing code makes the mannequin from it (OC18).
	pub fn mannequin_script(&self) -> Option<&str> {
		self.mannequin_script.as_deref()
	}

	/// Remembers the script of the mannequin the item stands for.
	pub fn set_mannequin_script(
		&mut self,
		script: &str,
	) {
		self.mannequin_script = Some(script.to_owned());
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_new_item_is_white_untinted_unnamed_and_has_no_model_index() {
		let fields = CreationFields::new(None);
		assert_eq!(fields.colour(), UNTINTED);
		assert!(!fields.is_custom_colour());
		assert!(!fields.is_custom_name());
		assert_eq!(fields.model_index(), NO_MODEL_INDEX);
		assert_eq!(fields.learned_recipes(), None);
		assert_eq!(fields.locked_by(), None);
	}

	#[test]
	fn a_script_list_of_recipes_is_what_the_item_teaches() {
		let fields = CreationFields::new(Some(vec!["MakeBiscuits".to_owned()]));
		assert_eq!(fields.learned_recipes(), Some(&["MakeBiscuits".to_owned()][..]));
	}
}
