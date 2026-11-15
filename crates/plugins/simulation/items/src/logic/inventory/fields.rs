//! The plain fields of an item that scripts and the interface read and write and that follow no rule of their own: how many a stack
//! counts, the favourite mark, the job progress, the hotbar slot, a name set by hand (spec: sim/inventory-engine.md CR4).

use pz_data_items::items::ItemScript;

use crate::logic::script_values::{integer_or, number_or};

/// CR4: the count of a script without `Count`.
const DEFAULT_COUNT: i32 = 1;
/// CR4: no hotbar slot.
const NO_SLOT: i32 = -1;
/// The pages of a literature script without `NumberOfPages` (property map default).
const NO_PAGES: i32 = -1;
/// The use delta of a script without `UseDelta` (D1).
const DEFAULT_USE_DELTA: f32 = 0.03125;
/// The rounds an item that takes none holds, and the rounds of a script without `MaxAmmo`.
const NO_AMMO: i32 = 0;
/// The wetness of an item nothing has wetted.
const DRY: f32 = 0.0;
/// The key id of a key nobody made fit a lock.
pub const UNSET_KEY_ID: i32 = -1;

/// The values an item starts with and scripts change.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemFields {
	count: i32,
	favorite: bool,
	job_delta: f32,
	attached_slot: i32,
	attached_slot_type: Option<String>,
	attached_to_model: Option<String>,
	name: Option<String>,
	tooltip: Option<String>,
	initialised: bool,
	number_of_pages: i32,
	key_id: i32,
	use_delta: f32,
	requires_both_hands: bool,
	activated: bool,
	already_read_pages: i32,
	job_type: Option<String>,
	chef: Option<String>,
	world_z_rotation: Option<i32>,
	max_ammo: i32,
	current_ammo: i32,
	clip_inserted: bool,
	wetness: f32,
}

impl ItemFields {
	/// CR4: the fields of a new item: the script's count, nothing marked, no job, no slot, no name of its own.
	pub(super) fn from_script(script: &ItemScript) -> ItemFields {
		ItemFields {
			count: integer_or(script, "count", DEFAULT_COUNT),
			favorite: false,
			job_delta: 0.0,
			attached_slot: NO_SLOT,
			attached_slot_type: None,
			attached_to_model: None,
			name: None,
			tooltip: script.key_text("tooltip").map(str::to_owned),
			initialised: false,
			number_of_pages: integer_or(script, "numberofpages", NO_PAGES),
			key_id: UNSET_KEY_ID,
			use_delta: number_or(script, "usedelta", DEFAULT_USE_DELTA),
			requires_both_hands: script.key_is_true("requiresequippedbothhands"),
			activated: false,
			already_read_pages: 0,
			job_type: None,
			chef: None,
			world_z_rotation: None,
			max_ammo: integer_or(script, "maxammo", NO_AMMO),
			current_ammo: NO_AMMO,
			clip_inserted: false,
			wetness: DRY,
		}
	}

	/// `getWorldZRotation`: the turn of the item on the floor in degrees; none until set or until the item is put on a floor.
	pub fn world_z_rotation(&self) -> Option<i32> {
		self.world_z_rotation
	}

	/// `setWorldZRotation`.
	pub fn set_world_z_rotation(
		&mut self,
		degrees: i32,
	) {
		self.world_z_rotation = Some(degrees);
	}

	/// `getCount`.
	pub fn count(&self) -> i32 {
		self.count
	}

	/// `isFavorite`.
	pub fn is_favorite(&self) -> bool {
		self.favorite
	}

	/// `setFavorite`.
	pub fn set_favorite(
		&mut self,
		favorite: bool,
	) {
		self.favorite = favorite;
	}

	/// `getJobDelta`.
	pub fn job_delta(&self) -> f32 {
		self.job_delta
	}

	/// `setJobDelta`.
	pub fn set_job_delta(
		&mut self,
		delta: f32,
	) {
		self.job_delta = delta;
	}

	/// `getAttachedSlot`.
	pub fn attached_slot(&self) -> i32 {
		self.attached_slot
	}

	/// `isRequiresEquippedBothHands`: the script says the item needs both hands.
	pub fn requires_both_hands(&self) -> bool {
		self.requires_both_hands
	}

	/// Whether the item is in a hotbar slot (W6: the slot field is set); the weight counts it by the hotbar rule.
	pub fn is_in_hotbar_slot(&self) -> bool {
		self.attached_slot != NO_SLOT
	}

	/// `setAttachedSlot`: plain storage, it keeps its value after the item is detached.
	pub fn set_attached_slot(
		&mut self,
		slot: i32,
	) {
		self.attached_slot = slot;
	}

	/// `getAttachedSlotType`.
	pub fn attached_slot_type(&self) -> Option<&str> {
		self.attached_slot_type.as_deref()
	}

	/// `setAttachedSlotType`.
	pub fn set_attached_slot_type(
		&mut self,
		slot_type: Option<String>,
	) {
		self.attached_slot_type = slot_type;
	}

	/// `getAttachedToModel`.
	pub fn attached_to_model(&self) -> Option<&str> {
		self.attached_to_model.as_deref()
	}

	/// `setAttachedToModel`.
	pub fn set_attached_to_model(
		&mut self,
		model: Option<String>,
	) {
		self.attached_to_model = model;
	}

	/// The name a script or the creation hook gave the item (`setName`); none: the name follows the display name.
	pub fn name(&self) -> Option<&str> {
		self.name.as_deref()
	}

	/// `setName`.
	pub fn set_name(
		&mut self,
		name: String,
	) {
		self.name = Some(name);
	}

	/// `getTooltip`: the translation key of the script's `Tooltip`, or the one a creation hook set.
	pub fn tooltip(&self) -> Option<&str> {
		self.tooltip.as_deref()
	}

	/// `setTooltip`.
	pub fn set_tooltip(
		&mut self,
		tooltip: Option<String>,
	) {
		self.tooltip = tooltip;
	}

	/// `isInitialised`: true once the item has been made and its creation hook, if any, has run (CR6).
	pub fn is_initialised(&self) -> bool {
		self.initialised
	}

	/// Marks the item as made and configured.
	pub fn mark_initialised(&mut self) {
		self.initialised = true;
	}

	/// `getNumberOfPages` of a literature item.
	pub fn number_of_pages(&self) -> i32 {
		self.number_of_pages
	}

	/// `setNumberOfPages`.
	pub fn set_number_of_pages(
		&mut self,
		pages: i32,
	) {
		self.number_of_pages = pages;
	}

	/// `getUseDelta`: the share of the item one use takes (the script's `UseDelta`).
	pub fn use_delta(&self) -> f32 {
		self.use_delta
	}

	/// `getKeyId` of a key.
	pub fn key_id(&self) -> i32 {
		self.key_id
	}

	/// `setKeyId`.
	pub fn set_key_id(
		&mut self,
		key_id: i32,
	) {
		self.key_id = key_id;
	}

	/// `isActivated`: a light or a device that is switched on.
	pub fn is_activated(&self) -> bool {
		self.activated
	}

	/// `setActivated`.
	pub fn set_activated(
		&mut self,
		activated: bool,
	) {
		self.activated = activated;
	}

	/// `getAlreadyReadPages` of a literature item: how far the reader got (a character's own count is the character's).
	pub fn already_read_pages(&self) -> i32 {
		self.already_read_pages
	}

	/// `setAlreadyReadPages`.
	pub fn set_already_read_pages(
		&mut self,
		pages: i32,
	) {
		self.already_read_pages = pages;
	}

	/// `getJobType`: the text the progress bar shows for what an action does with the item.
	pub fn job_type(&self) -> Option<&str> {
		self.job_type.as_deref()
	}

	/// `setJobType`.
	pub fn set_job_type(
		&mut self,
		job_type: Option<String>,
	) {
		self.job_type = job_type;
	}

	/// `getChef` of a food: the name of the character who handled it last.
	pub fn chef(&self) -> Option<&str> {
		self.chef.as_deref()
	}

	/// `setChef`.
	pub fn set_chef(
		&mut self,
		chef: Option<String>,
	) {
		self.chef = chef;
	}

	/// `getMaxAmmo`: the rounds a full gun or magazine holds (the script's `MaxAmmo`).
	pub fn max_ammo(&self) -> i32 {
		self.max_ammo
	}

	/// `getCurrentAmmoCount`: the rounds a gun or magazine holds.
	pub fn current_ammo(&self) -> i32 {
		self.current_ammo
	}

	/// `setCurrentAmmoCount`.
	pub fn set_current_ammo(
		&mut self,
		rounds: i32,
	) {
		self.current_ammo = rounds;
	}

	/// `isContainsClip`: a magazine is in the gun.
	pub fn is_clip_inserted(&self) -> bool {
		self.clip_inserted
	}

	/// `setContainsClip`.
	pub fn set_clip_inserted(
		&mut self,
		inserted: bool,
	) {
		self.clip_inserted = inserted;
	}

	/// `getWetness` of a piece of clothing: 0 to 100.
	pub fn wetness(&self) -> f32 {
		self.wetness
	}

	/// `setWetness`.
	pub fn set_wetness(
		&mut self,
		wetness: f32,
	) {
		self.wetness = wetness;
	}
}
