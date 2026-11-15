//! Gives a spawned item the state the rules draw for it.

use pz_data_items::items::ItemScript;

use super::profiles::{clothing_of, drainable_of, food_of, gun_of, tool_of};
use super::{
	ClothingState, FoodState, GunState, Wear, clothing_at_spawn, condition_at_spawn, food_at_spawn,
	gun_at_spawn, uses_at_spawn,
};
use crate::logic::inventory::{Item, ItemId, ItemStore};
use crate::logic::loot_fill::tables::ListFlags;

/// What the fill knows about the item it has just made.
#[derive(Debug, Clone, Copy)]
pub struct SpawnedItem<'a> {
	pub item: ItemId,
	pub script: &'a ItemScript,
	/// The switches of the list that spawned it.
	pub flags: ListFlags,
	/// The age of the world in days (LT10).
	pub world_age_days: f32,
}

/// What the rules drew for one item; a part that is `None` stays as the item was made.
#[derive(Debug, Default)]
struct Drawn {
	condition: Option<i32>,
	uses: Option<i32>,
	food: Option<FoodState>,
	clothing: Option<ClothingState>,
	gun: Option<GunState>,
}

/// LT10 to LT19: draws the state of the item from the world's loot stream and applies it.
pub fn give_state_at_spawn(
	store: &mut ItemStore,
	spawned: SpawnedItem<'_>,
) {
	let drawn = draw_state(store, spawned);
	apply_drawn(store.item_mut(spawned.item), drawn);
}

fn draw_state(
	store: &mut ItemStore,
	spawned: SpawnedItem<'_>,
) -> Drawn {
	let SpawnedItem {
		item,
		script,
		flags,
		world_age_days,
	} = spawned;
	let wear = Wear::of(flags);
	let made = store.item(item);
	let tool = tool_of(script, made);
	let drainable = drainable_of(script, made);
	let clothing = clothing_of(script, made);
	let gun = gun_of(script, made);
	let food = made.food().map(|food| food_of(food, script));
	let rng = &mut store.loot_book_mut().rng;
	Drawn {
		condition: condition_at_spawn(tool, wear, rng),
		uses: drainable.and_then(|drainable| uses_at_spawn(drainable, wear, rng)),
		food: food.map(|food| food_at_spawn(food, wear, flags, world_age_days, rng)),
		clothing: clothing.map(|clothing| clothing_at_spawn(clothing, wear, rng)),
		gun: gun.map(|gun| gun_at_spawn(gun, wear, flags, rng)),
	}
}

fn apply_drawn(
	item: &mut Item,
	drawn: Drawn,
) {
	if let Some(condition) = drawn.condition {
		item.condition_mut().set_current(condition);
	}
	if let (Some(uses), Some(drainable)) = (drawn.uses, item.drainable_mut()) {
		drainable.set_current_uses(uses);
	}
	if let Some(state) = drawn.food {
		apply_food(item, state);
	}
	if let Some(state) = drawn.clothing {
		apply_clothing(item, state);
	}
	if let Some(state) = drawn.gun {
		apply_gun(item, state);
	}
}

/// LT18: a spare magazine is made with the rounds the rules gave it.
pub fn load_magazine(
	store: &mut ItemStore,
	item: ItemId,
	rounds: i32,
) {
	store.item_mut(item).fields_mut().set_current_ammo(rounds);
}

fn apply_food(
	item: &mut Item,
	state: FoodState,
) {
	let Some(food) = item.food_mut() else {
		return;
	};
	if let Some(age) = state.age_days {
		food.set_age(age);
	}
	if let Some(cooked) = state.cooked {
		food.set_cooked(cooked);
	}
	if let Some(burnt) = state.burnt {
		food.set_burnt(burnt);
	}
	if let Some(share) = state.hunger_share {
		let whole = food.stored_hunger();
		food.set_stored_hunger(whole * share);
	}
}

fn apply_clothing(
	item: &mut Item,
	state: ClothingState,
) {
	if let Some(condition) = state.condition {
		item.condition_mut().set_current(condition);
	}
	if let Some(wetness) = state.wetness {
		item.fields_mut().set_wetness(wetness);
	}
}

fn apply_gun(
	item: &mut Item,
	state: GunState,
) {
	let fields = item.fields_mut();
	fields.set_current_ammo(state.rounds);
	fields.set_clip_inserted(state.magazine_inserted);
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::clothing_looks::ClothingLooks;
	use crate::logic::environment::{EmptySuffix, ItemEnvironment};
	use crate::logic::fluids::FluidBook;
	use crate::logic::test_support::one;
	use pz_data::tables::ItemNameTable;
	use pz_data_tiles::SpriteTable;

	const SCRIPTS: &str = "module Base {
		item Hammer { ItemType = base:weapon, ConditionMax = 10, Tags = base:hammer, component Attributes { HeadCondition = 10, } }
		item Pistol { ItemType = base:weapon, ConditionMax = 10, AmmoType = base:bullets_9mm, MagazineType = Base.9mmClip, AmmoBox = Base.Bullets9mmBox, MaxAmmo = 15, }
		item Candle { ItemType = base:drainable, UseDelta = 0.01, }
		item Steak { ItemType = base:food, HungerChange = -40, IsCookable = true, DaysFresh = 2, DaysTotallyRotten = 4, }
		item Jacket { ItemType = base:clothing, ConditionMax = 10, BloodLocation = Jacket, }
	}";

	fn environment() -> ItemEnvironment {
		ItemEnvironment {
			catalog: one(SCRIPTS).catalog,
			fluids: FluidBook::from_infos(Vec::new()),
			clothing: ClothingLooks::default(),
			sprites: SpriteTable::default(),
			item_names: ItemNameTable::default(),
		}
	}

	fn spawned(
		env: &ItemEnvironment,
		store: &mut ItemStore,
		name: &str,
		flags: ListFlags,
	) -> ItemId {
		let item = env.make_item_from_text(store, name, EmptySuffix::Allowed).expect("made");
		let script = env.catalog.get(name).expect("a script");
		give_state_at_spawn(
			store,
			SpawnedItem {
				item,
				script,
				flags,
				world_age_days: 0.125,
			},
		);
		item
	}

	fn trash() -> ListFlags {
		ListFlags {
			trash: true,
			..ListFlags::default()
		}
	}

	#[test]
	fn a_trash_list_leaves_a_tool_at_condition_one_and_a_candle_nearly_used_up() {
		let env = environment();
		let mut store = ItemStore::default();
		let hammer = spawned(&env, &mut store, "Base.Hammer", trash());
		assert_eq!(store.item(hammer).condition().current(), 1);
		let ones = (0..200)
			.filter(|_| {
				let candle = spawned(&env, &mut store, "Base.Candle", trash());
				store.item(candle).drainable().is_some_and(|d| d.current_uses() == 1)
			})
			.count();
		assert!(ones > 150, "{ones}");
	}

	#[test]
	fn a_shop_list_leaves_everything_whole_and_a_food_has_the_age_of_the_world() {
		let env = environment();
		let mut store = ItemStore::default();
		let shop = ListFlags {
			shop: true,
			..ListFlags::default()
		};
		let hammer = spawned(&env, &mut store, "Base.Hammer", shop);
		assert_eq!(store.item(hammer).condition().current(), 10);
		let steak = spawned(&env, &mut store, "Base.Steak", shop);
		assert_eq!(store.item(steak).food().map(|food| food.age()), Some(0.125));
	}

	#[test]
	fn a_trash_list_rots_a_steak_to_its_rotten_age_and_may_cook_it() {
		let env = environment();
		let mut store = ItemStore::default();
		let steaks: Vec<_> =
			(0..300).map(|_| spawned(&env, &mut store, "Base.Steak", trash())).collect();
		let rotten = steaks
			.iter()
			.filter(|id| store.item(**id).food().is_some_and(|f| f.is_rotten()))
			.count();
		let cooked = steaks
			.iter()
			.filter(|id| store.item(**id).food().is_some_and(|f| f.is_cooked()))
			.count();
		assert!(rotten > 270, "{rotten}");
		assert!((60..140).contains(&cooked), "{cooked}");
	}

	#[test]
	fn a_gun_is_loaded_by_the_rules_and_a_magazine_takes_the_rounds_it_is_given() {
		let env = environment();
		let mut store = ItemStore::default();
		let gun = ListFlags {
			gun_storage: true,
			..ListFlags::default()
		};
		let pistol = spawned(&env, &mut store, "Base.Pistol", gun);
		assert_eq!(store.item(pistol).fields().current_ammo(), 15);
		assert!(store.item(pistol).fields().is_clip_inserted());
		load_magazine(&mut store, pistol, 7);
		assert_eq!(store.item(pistol).fields().current_ammo(), 7);
	}

	#[test]
	fn a_worn_list_tears_a_jacket_to_a_condition_below_the_maximum_one_time_in_five() {
		let env = environment();
		let mut store = ItemStore::default();
		let worn = ListFlags {
			worn: true,
			..ListFlags::default()
		};
		let torn = (0..400)
			.filter(|_| {
				let jacket = spawned(&env, &mut store, "Base.Jacket", worn);
				store.item(jacket).condition().current() < 10
			})
			.count();
		assert!((50..110).contains(&torn), "{torn}");
	}
}
