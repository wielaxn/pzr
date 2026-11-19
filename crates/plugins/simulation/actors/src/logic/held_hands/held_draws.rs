//! Which models the hands draw (spec held-items HI8 to HI12): for each hand, nothing, the item's own model at the hand's bone, or a stand-in clothing
//! item dressed on the body.

use pz_items::inventory::{ContainerId, Hand, Item, ItemStore};

use super::hands_held::HandsHeld;
use crate::logic::timed_action::{HandModel, HandOverride};

/// What is drawn for one hand.
#[derive(Debug, Clone, PartialEq)]
pub enum HeldShape {
	/// A model script's static model, at the hand's prop bone (HI8 steps 3 and 4, HI12).
	StaticModel {
		/// The model script name as the item (or the action) writes it.
		model: String,
		/// The module of the item that names it; empty for a model an action names itself.
		module: String,
	},
	/// A clothing item that stands in for the item while it is in the hand (HI9): a bag mesh posed on the hand, dressed like a worn garment.
	StandIn {
		clothing_item: String,
	},
}

/// One model drawn for a hand, with the colour choices of the item it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldDraw {
	pub hand: Hand,
	pub shape: HeldShape,
	pub tint: [f32; 3],
	/// The item's texture choice (`-1` for none), which picks the stand-in's picture.
	pub texture_choice: i32,
}

/// What switches the drawing of the hands off or replaces it (HI8 steps 1 and 2).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HandDrawState<'a> {
	/// The hide flag of the character: both hands draw nothing.
	pub hide_weapon_model: bool,
	/// The hands whose animation holds the hide flag of that hand (`hideEquippedHandR`, `hideEquippedHandL`).
	pub hidden_by_animation: [bool; 2],
	/// The hand models a running timed action shows instead of the hands.
	pub action_override: Option<&'a HandOverride>,
}

/// HI8, HI12: the models of the hands, primary first. The same item in both hands is drawn once, at the primary hand.
pub fn held_draws(
	items: &ItemStore,
	held: HandsHeld,
	state: &HandDrawState<'_>,
) -> Vec<HeldDraw> {
	if state.hide_weapon_model {
		return Vec::new();
	}
	Hand::BOTH
		.into_iter()
		.filter(|hand| !state.hidden_by_animation[hand_index(*hand)])
		.filter_map(|hand| draw_of_hand(items, held, state, hand))
		.collect()
}

fn hand_index(hand: Hand) -> usize {
	match hand {
		Hand::Primary => 0,
		Hand::Secondary => 1,
	}
}

fn draw_of_hand(
	items: &ItemStore,
	held: HandsHeld,
	state: &HandDrawState<'_>,
	hand: Hand,
) -> Option<HeldDraw> {
	if let Some(action) = state.action_override {
		let model = match hand {
			Hand::Primary => &action.primary,
			Hand::Secondary => &action.secondary,
		};
		return draw_of_override(items, hand, model);
	}
	let id = held.item_in(hand)?;
	if hand == Hand::Secondary && held.in_both_hands() {
		return None;
	}
	draw_of_item(items.item(id), hand, false)
}

/// HI12: what an action names for a hand: an item (drawn with the override flag, so a non-weapon with a static model shows too), a model by name, or
/// nothing.
fn draw_of_override(
	items: &ItemStore,
	hand: Hand,
	model: &HandModel,
) -> Option<HeldDraw> {
	match model {
		HandModel::Empty => None,
		HandModel::Item(id) => draw_of_item(items.item(*id), hand, true),
		HandModel::Named(name) => Some(HeldDraw {
			hand,
			shape: HeldShape::StaticModel {
				model: name.clone(),
				module: String::new(),
			},
			tint: [1.0; 3],
			texture_choice: -1,
		}),
	}
}

/// HI8 steps 3 to 5: a hand weapon draws its static model; an item with a replacement for the hand draws that clothing item; an item with an animation
/// mask for the hand draws its static model; any other item draws nothing, unless an action's override names it and it has a static model.
fn draw_of_item(
	item: &Item,
	hand: Hand,
	overridden: bool,
) -> Option<HeldDraw> {
	let facts = item.facts();
	let static_model = lit_or_plain_model(item);
	let shape = if item.weapon().is_some() {
		static_shape(item, static_model?)
	} else if let Some(clothing_item) = facts.hand_replacement(hand) {
		HeldShape::StandIn {
			clothing_item: clothing_item.to_owned(),
		}
	} else if facts.hand_mask(hand).is_some() || overridden {
		static_shape(item, static_model?)
	} else {
		return None;
	};
	let visual = item.visual();
	Some(HeldDraw {
		hand,
		shape,
		tint: visual.map_or([1.0; 3], |look| look.tint()),
		texture_choice: visual.map_or(-1, |look| look.texture_choice()),
	})
}

/// The model the item is held as: its lit model while it is switched on and its script has one, else the plain static model of its model index.
fn lit_or_plain_model(item: &Item) -> Option<&str> {
	let models = item.facts().models();
	if item.fields().is_activated() && let Some(lit) = models.static_model_on() {
		return Some(lit);
	}
	models.static_model(item.creation().model_index())
}

fn static_shape(
	item: &Item,
	model: &str,
) -> HeldShape {
	// a model name an item script writes may carry its module (`Base.FlashLight`)
	let (module, name) = match model.split_once('.') {
		Some((module, name)) => (module, name),
		None => (item.module(), model),
	};
	HeldShape::StaticModel {
		model: name.to_owned(),
		module: module.to_owned(),
	}
}

/// One item hung on the body (spec HI13): its static model at the body's attachment of the slot's name.
#[derive(Debug, Clone, PartialEq)]
pub struct AttachedDraw {
	/// The attachment name of the slot the item hangs on (`holster_right`), as the Lua gave it to the location.
	pub attachment_name: String,
	/// The model script name and the module of the item that names it.
	pub model: String,
	pub module: String,
	pub tint: [f32; 3],
}

/// HI13: the attached items of a character that have a static model, in the order they were attached. `attachment_name_of` answers the attachment name of a
/// location of the character's group (`Holster Right` gives `holster_right`); a slot with no name, and an item with no model, draw nothing.
pub fn attached_draws(
	items: &ItemStore,
	inventory: ContainerId,
	attachment_name_of: &dyn Fn(&str, &str) -> Option<String>,
) -> Vec<AttachedDraw> {
	let Some(group) = items.attached_group(inventory) else {
		return Vec::new();
	};
	items
		.attached_entries(inventory)
		.iter()
		.filter_map(|entry| {
			let item = items.item(entry.item);
			let model = item.facts().models().static_model(item.creation().model_index())?;
			let HeldShape::StaticModel {
				model,
				module,
			} = static_shape(item, model)
			else {
				return None;
			};
			Some(AttachedDraw {
				attachment_name: attachment_name_of(group, &entry.location)?,
				model,
				module,
				tint: item.visual().map_or([1.0; 3], |look| look.tint()),
			})
		})
		.collect()
}
