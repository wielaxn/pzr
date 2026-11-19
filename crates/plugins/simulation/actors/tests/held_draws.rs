//! Which models the hands draw in the states of table HI-M (spec held-items HI8, HI9, HI12; ledger `render.held.models.001`): a hand weapon its static
//! model, a bag its stand-in clothing item, a torch its own model, food and tools nothing, an action's override the item it names. The items are the
//! install's own scripts; the test is skipped when no install is configured.

use pz_actors::logic::held_hands::{HandDrawState, HandsHeld, HeldDraw, HeldShape, held_draws};
use pz_actors::logic::timed_action::{HandModel, HandOverride};
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};

fn install_scripts() -> Option<ItemEnvironment> {
	let install = pz_probe_kit::config::oracle_install().ok()?;
	Some(ItemEnvironment::load_install(&install).expect("the install's item scripts"))
}

/// The hands of a new character: the primary item, and the secondary item (`None`, or the primary one again for `same`).
fn hands(
	scripts: &ItemEnvironment,
	items: &mut ItemStore,
	primary: Option<&str>,
	secondary: Option<&str>,
) -> HandsHeld {
	let inventory = items.add_character_inventory();
	let primary = primary.map(|name| scripts.make_item(items, name).expect("a script"));
	let secondary = match secondary {
		Some("same") => primary,
		Some(name) => Some(scripts.make_item(items, name).expect("a script")),
		None => None,
	};
	items.set_hand(inventory, Hand::Primary, primary);
	items.set_hand(inventory, Hand::Secondary, secondary);
	HandsHeld::of_inventory(items, inventory)
}

fn draws(
	primary: Option<&str>,
	secondary: Option<&str>,
	state: &HandDrawState<'_>,
) -> Option<Vec<HeldDraw>> {
	let scripts = install_scripts()?;
	let mut items = ItemStore::default();
	let held = hands(&scripts, &mut items, primary, secondary);
	Some(held_draws(&items, held, state))
}

fn static_model(draw: &HeldDraw) -> &str {
	match &draw.shape {
		HeldShape::StaticModel {
			model,
			..
		} => model,
		other => panic!("a static model, not {other:?}"),
	}
}

fn stand_in(draw: &HeldDraw) -> &str {
	match &draw.shape {
		HeldShape::StandIn {
			clothing_item,
		} => clothing_item,
		other => panic!("a stand-in, not {other:?}"),
	}
}

// ledger: render.held.models.001
#[test]
fn a_hand_weapon_draws_its_static_model_at_its_hand() {
	let Some(list) = draws(Some("Base.BaseballBat"), None, &HandDrawState::default()) else {
		return;
	};
	assert_eq!(list.len(), 1);
	assert_eq!(list[0].hand, Hand::Primary);
	assert_eq!(static_model(&list[0]), "BaseballBat");
	let secondary = draws(None, Some("Base.Hammer"), &HandDrawState::default()).unwrap();
	assert_eq!(secondary.len(), 1);
	assert_eq!(secondary[0].hand, Hand::Secondary);
}

#[test]
fn the_same_item_in_both_hands_is_drawn_once_at_the_primary_hand() {
	for item in ["Base.BaseballBat", "Base.Sledgehammer", "Base.HuntingRifle", "Base.Bag_DuffelBag"] {
		let Some(list) = draws(Some(item), Some("same"), &HandDrawState::default()) else {
			return;
		};
		assert_eq!(list.len(), 1, "{item}");
		assert_eq!(list[0].hand, Hand::Primary, "{item}");
	}
}

#[test]
fn a_bag_and_a_can_draw_their_stand_in_clothing_item_for_the_hand() {
	let Some(list) = draws(Some("Base.Bag_DuffelBag"), None, &HandDrawState::default()) else {
		return;
	};
	assert_eq!(stand_in(&list[0]), "Bag_DuffelBag_RHand");
	let secondary = draws(None, Some("Base.Bag_Schoolbag"), &HandDrawState::default()).unwrap();
	assert_eq!(stand_in(&secondary[0]), "Bag_SchoolBag_LHand");
	let can = draws(Some("Base.PetrolCan"), None, &HandDrawState::default()).unwrap();
	assert_eq!(stand_in(&can[0]), "Bag_GasCan_RHand");
}

#[test]
fn a_torch_draws_its_own_model_and_food_and_tools_draw_nothing() {
	let Some(torch) = draws(Some("Base.Torch"), None, &HandDrawState::default()) else {
		return;
	};
	assert_eq!(static_model(&torch[0]), "FlashLight");
	for item in ["Base.Apple", "Base.Saw"] {
		assert!(draws(Some(item), None, &HandDrawState::default()).unwrap().is_empty(), "{item}");
	}
	assert!(draws(None, None, &HandDrawState::default()).unwrap().is_empty());
}

#[test]
fn a_pistol_with_a_torch_draws_both_and_the_hide_flags_draw_neither() {
	let Some(both) = draws(Some("Base.Pistol"), Some("Base.Torch"), &HandDrawState::default()) else {
		return;
	};
	assert_eq!(both.len(), 2);
	assert_eq!(both[1].hand, Hand::Secondary);
	let hidden = HandDrawState {
		hide_weapon_model: true,
		..HandDrawState::default()
	};
	assert!(draws(Some("Base.Pistol"), Some("Base.Torch"), &hidden).unwrap().is_empty());
	let right_hidden = HandDrawState {
		hidden_by_animation: [true, false],
		..HandDrawState::default()
	};
	let left_only = draws(Some("Base.Pistol"), Some("Base.Torch"), &right_hidden).unwrap();
	assert_eq!(left_only.len(), 1);
	assert_eq!(left_only[0].hand, Hand::Secondary);
}

// ledger: render.held.override.001
#[test]
fn an_action_override_shows_the_items_it_names_and_not_the_hands() {
	let Some(scripts) = install_scripts() else {
		return;
	};
	let mut items = ItemStore::default();
	let held = hands(&scripts, &mut items, Some("Base.BaseballBat"), None);
	let inventory = items.add_character_inventory();
	let apple = scripts.make_item(&mut items, "Base.Apple").unwrap();
	let _ = inventory;
	let eating = HandOverride {
		primary: HandModel::Empty,
		secondary: HandModel::Item(apple),
	};
	let state = HandDrawState {
		action_override: Some(&eating),
		..HandDrawState::default()
	};
	let list = held_draws(&items, held, &state);
	assert_eq!(list.len(), 1, "the bat is not drawn while the action overrides the hands");
	assert_eq!(list[0].hand, Hand::Secondary);
	assert_eq!(static_model(&list[0]), "Apple_Ground");
	let by_name = HandOverride {
		primary: HandModel::Named("Spoon".to_owned()),
		secondary: HandModel::Empty,
	};
	let named = held_draws(
		&items,
		held,
		&HandDrawState {
			action_override: Some(&by_name),
			..HandDrawState::default()
		},
	);
	assert_eq!(static_model(&named[0]), "Spoon");
}

#[test]
fn a_torch_that_is_switched_on_draws_its_lit_model() {
	let Some(scripts) = install_scripts() else {
		return;
	};
	let mut items = ItemStore::default();
	let held = hands(&scripts, &mut items, Some("Base.Torch"), None);
	let torch = held.primary.expect("a torch in the hand");
	let plain = held_draws(&items, held, &HandDrawState::default());
	assert_eq!(static_model(&plain[0]), "FlashLight");
	items.item_mut(torch).fields_mut().set_activated(true);
	let lit = held_draws(&items, held, &HandDrawState::default());
	assert_eq!(static_model(&lit[0]), "FlashLightOn");
}
