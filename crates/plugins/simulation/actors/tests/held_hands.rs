//! The weapon type, the two hand masks and the punch flags of what the hands hold, for the 21 states of the stock run (spec held-items HI1,
//! HI5, HI6, table HI-M; ledger `sim.held.weapontype.001`, `sim.held.masks.001`). The items are the install's own scripts; the test is skipped
//! when no install is configured.

use pz_actors::CharacterVariables;
use pz_actors::logic::held_hands::HandsHeld;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};

/// One state of table HI-M: what the hands hold and the variables the stock read.
struct State {
	name: &'static str,
	primary: Option<&'static str>,
	secondary: Option<&'static str>,
	/// The `Weapon` text, empty when none.
	weapon: &'static str,
	ranged: bool,
	right_mask: &'static str,
	left_mask: &'static str,
}

const SAME: Option<&str> = Some("same");

const fn state(
	name: &'static str,
	primary: Option<&'static str>,
	secondary: Option<&'static str>,
	weapon: &'static str,
	right_mask: &'static str,
	left_mask: &'static str,
) -> State {
	State {
		name,
		primary,
		secondary,
		weapon,
		ranged: false,
		right_mask,
		left_mask,
	}
}

const fn ranged(state: State) -> State {
	State {
		ranged: true,
		..state
	}
}

fn table() -> Vec<State> {
	vec![
		state("bare", None, None, "", "", ""),
		state("knife", Some("Base.KitchenKnife"), None, "knife", "", ""),
		state("one hand", Some("Base.Hammer"), None, "1handed", "", ""),
		state("bat, both hands", Some("Base.BaseballBat"), SAME, "2handed", "", ""),
		state("bat, one hand", Some("Base.BaseballBat"), None, "1handed", "", ""),
		state("sledgehammer", Some("Base.Sledgehammer"), SAME, "heavy", "", ""),
		state("spear", Some("Base.SpearCrafted"), SAME, "spear", "", ""),
		ranged(state("pistol", Some("Base.Pistol"), None, "handgun", "", "")),
		ranged(state("rifle", Some("Base.HuntingRifle"), SAME, "firearm", "", "")),
		ranged(state("molotov", Some("Base.Molotov"), None, "throwing", "", "")),
		state("duffel bag", Some("Base.Bag_DuffelBag"), None, "", "holdingbagright", ""),
		state(
			"duffel bag, both hands",
			Some("Base.Bag_DuffelBag"),
			SAME,
			"",
			"holdingbagright",
			"HoldingTorchLeft",
		),
		state("school bag", Some("Base.Bag_Schoolbag"), None, "", "holdingbagright", ""),
		state("apple", Some("Base.Apple"), None, "", "", ""),
		state("saw", Some("Base.Saw"), None, "", "", ""),
		state("screwdriver", Some("Base.Screwdriver"), None, "knife", "", ""),
		state("torch", Some("Base.Torch"), None, "", "HoldingTorchRight", ""),
		state(
			"petrol can, both hands",
			Some("Base.PetrolCan"),
			SAME,
			"",
			"holdingbagright",
			"HoldingTorchLeft",
		),
		state("hammer + knife", Some("Base.Hammer"), Some("Base.KitchenKnife"), "1handed", "", ""),
		ranged(state(
			"pistol + torch",
			Some("Base.Pistol"),
			Some("Base.Torch"),
			"handgun",
			"",
			"HoldingHeavyTorchLeft",
		)),
		state("hammer, secondary only", None, Some("Base.Hammer"), "", "", ""),
	]
}

/// The hands of a new character holding what the state names (`same` is the primary item again).
fn hands_of(
	scripts: &ItemEnvironment,
	items: &mut ItemStore,
	state: &State,
) -> HandsHeld {
	let inventory = items.add_character_inventory();
	let primary = state.primary.map(|name| scripts.make_item(items, name).expect("a script"));
	let secondary = match state.secondary {
		Some("same") => primary,
		Some(name) => Some(scripts.make_item(items, name).expect("a script")),
		None => None,
	};
	items.set_hand(inventory, Hand::Primary, primary);
	items.set_hand(inventory, Hand::Secondary, secondary);
	HandsHeld::of_inventory(items, inventory)
}

// ledger: sim.held.weapontype.001, sim.held.masks.001, sim.held.shove.001
#[test]
fn the_weapon_type_the_masks_and_the_punch_flags_equal_the_stock_in_21_of_21_states() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	let table = table();
	assert_eq!(table.len(), 21);
	let none_set = CharacterVariables::default();
	for state in &table {
		let mut items = ItemStore::default();
		let hands = hands_of(&scripts, &mut items, state);
		let weapon = hands.weapon_type(&items);
		assert_eq!(
			weapon.map_or("", |kind| kind.as_text()),
			state.weapon,
			"{}: Weapon",
			state.name
		);
		assert_eq!(
			weapon.is_some_and(|kind| kind.is_ranged()),
			state.ranged,
			"{}: rangedWeapon",
			state.name
		);
		assert_eq!(
			hands.mask_variable(&items, Hand::Primary, &none_set),
			state.right_mask,
			"{}: RightHandMask",
			state.name
		);
		assert_eq!(
			hands.mask_variable(&items, Hand::Secondary, &none_set),
			state.left_mask,
			"{}: LeftHandMask",
			state.name
		);
		for hand in Hand::BOTH {
			let blocked = !state_can_punch(state, hand);
			assert_eq!(
				hands.can_punch(&items, hand),
				!blocked,
				"{}: canShove {hand:?}",
				state.name
			);
		}
	}
}

/// The bucket and paint states of the stock run `equip_held-20261117T223212Z-1a951b` (held_items.lua states `paint_*`, `concrete_*`,
/// `bucket_empty_*`; ledger `sim.held.masks.002`, `sim.held.shove.001`): what the hands hold, both masks and both punch flags as the stock read them.
/// A paint can and a concrete bucket carry the bucket mask tag and read the bag text on whichever side they are held; an empty bucket has the plain
/// bucket tag only and reads the torch text.
struct BucketState {
	name: &'static str,
	primary: Option<&'static str>,
	secondary: Option<&'static str>,
	right_mask: &'static str,
	left_mask: &'static str,
	shove_primary: bool,
	shove_secondary: bool,
}

const BUCKET_STATES: [BucketState; 8] = [
	BucketState {
		name: "paint_primary",
		primary: Some("Base.PaintBlack"),
		secondary: None,
		right_mask: "holdingbagright",
		left_mask: "",
		shove_primary: false,
		shove_secondary: true,
	},
	BucketState {
		name: "paint_both",
		primary: Some("Base.PaintBlack"),
		secondary: SAME,
		right_mask: "holdingbagright",
		left_mask: "holdingbagleft",
		shove_primary: false,
		shove_secondary: false,
	},
	BucketState {
		name: "paint_secondary",
		primary: None,
		secondary: Some("Base.PaintBlack"),
		right_mask: "",
		left_mask: "holdingbagleft",
		shove_primary: true,
		shove_secondary: false,
	},
	BucketState {
		name: "concrete_primary",
		primary: Some("Base.BucketConcreteFull"),
		secondary: None,
		right_mask: "holdingbagright",
		left_mask: "",
		shove_primary: false,
		shove_secondary: true,
	},
	BucketState {
		name: "concrete_both",
		primary: Some("Base.BucketConcreteFull"),
		secondary: SAME,
		right_mask: "holdingbagright",
		left_mask: "holdingbagleft",
		shove_primary: false,
		shove_secondary: false,
	},
	BucketState {
		name: "bucket_empty_primary",
		primary: Some("Base.BucketEmpty"),
		secondary: None,
		right_mask: "HoldingTorchRight",
		left_mask: "",
		shove_primary: false,
		shove_secondary: true,
	},
	BucketState {
		name: "bucket_empty_both",
		primary: Some("Base.BucketEmpty"),
		secondary: SAME,
		right_mask: "HoldingTorchRight",
		left_mask: "HoldingTorchLeft",
		shove_primary: false,
		shove_secondary: false,
	},
	BucketState {
		name: "paint_and_hammer",
		primary: Some("Base.PaintBlack"),
		secondary: Some("Base.Hammer"),
		right_mask: "holdingbagright",
		left_mask: "",
		shove_primary: false,
		shove_secondary: true,
	},
];

// ledger: sim.held.masks.002
#[test]
fn a_paint_can_and_a_bucket_read_the_masks_and_punch_flags_of_the_stock_in_8_of_8_states() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	let none_set = CharacterVariables::default();
	for state in &BUCKET_STATES {
		let mut items = ItemStore::default();
		let table_state = State {
			name: state.name,
			primary: state.primary,
			secondary: state.secondary,
			weapon: "",
			ranged: false,
			right_mask: state.right_mask,
			left_mask: state.left_mask,
		};
		let hands = hands_of(&scripts, &mut items, &table_state);
		assert_eq!(
			hands.mask_variable(&items, Hand::Primary, &none_set),
			state.right_mask,
			"{}: RightHandMask",
			state.name
		);
		assert_eq!(
			hands.mask_variable(&items, Hand::Secondary, &none_set),
			state.left_mask,
			"{}: LeftHandMask",
			state.name
		);
		assert_eq!(
			hands.can_punch(&items, Hand::Primary),
			state.shove_primary,
			"{}: canShoveWPrimary",
			state.name
		);
		assert_eq!(
			hands.can_punch(&items, Hand::Secondary),
			state.shove_secondary,
			"{}: canShoveWSecondary",
			state.name
		);
	}
}

/// The punch flag the table implies (HI6): a hand can punch exactly when its mask reads empty, as no state of the table has a mask on a hand
/// that can punch; the stock run read the masks, not the flags.
fn state_can_punch(
	state: &State,
	hand: Hand,
) -> bool {
	match hand {
		Hand::Primary => state.right_mask.is_empty(),
		Hand::Secondary => state.left_mask.is_empty(),
	}
}

#[test]
fn a_mask_a_script_set_wins_over_the_hands() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	let mut items = ItemStore::default();
	let hands = hands_of(&scripts, &mut items, &table()[10]);
	let mut set = CharacterVariables::default();
	set.set_text("righthandmask", "RaiseHand");
	assert_eq!(hands.mask_variable(&items, Hand::Primary, &set), "RaiseHand");
	assert_eq!(hands.mask_variable(&items, Hand::Secondary, &set), "");
}

/// HI1: the count of the install's weapon items by the type they give when held as designed (a two-handed weapon in both hands). The spec's
/// counts equal ours except `1handed` (spec 146, ours 135) and the total (spec 341 in its text, 420 by its own list, 409 weapon items in
/// weapon-equip WE1): QUESTIONS "WPN-2".
#[test]
fn the_install_weapons_give_the_counts_of_the_spec_by_weapon_type() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	let mut counts = std::collections::BTreeMap::<&str, usize>::new();
	for script in scripts.catalog.all() {
		let mut items = ItemStore::default();
		let inventory = items.add_character_inventory();
		let Ok(item) = scripts.make_item(&mut items, &script.full_type()) else {
			continue;
		};
		let Some(weapon) = pz_actors::logic::held_hands::HeldWeapon::of_item(items.item(item))
		else {
			continue;
		};
		let both = weapon.two_handed;
		items.set_hand(inventory, Hand::Primary, Some(item));
		items.set_hand(inventory, Hand::Secondary, both.then_some(item));
		let kind = HandsHeld::of_inventory(&items, inventory)
			.weapon_type(&items)
			.expect("a weapon has a type");
		*counts.entry(kind.as_text()).or_default() += 1;
	}
	let wanted = [
		("1handed", 135),
		("2handed", 82),
		("knife", 69),
		("heavy", 39),
		("throwing", 33),
		("spear", 29),
		("firearm", 15),
		("handgun", 7),
	];
	for (kind, count) in wanted {
		assert_eq!(counts.get(kind).copied().unwrap_or(0), count, "{kind}: {counts:?}");
	}
	assert_eq!(counts.values().sum::<usize>(), 409, "{counts:?}");
}
