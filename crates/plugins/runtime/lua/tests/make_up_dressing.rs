//! Who wears make-up in the install's outfits, through the ordinary dressing rules (spec render.models.materials.001 MM20, MM21). The install is
//! read at run time; without one the tests do nothing. The windows are five standard errors around the chance each row names.

use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::WornItems;
use pz_actors::looks::dressing::{DressSettings, Dresser};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;

const DRESSINGS: usize = 4000;
const FIRST_MAKE_UP_LOCATION: usize = 5;
const LAST_MAKE_UP_LOCATION: usize = 8;

struct World {
	lua: LuaHost,
	locations: BodyLocations,
	appearance: AppearanceWorld,
}

fn world() -> Option<World> {
	let install = pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())?;
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let locations = lua.body_locations().human().expect("the Human group").clone();
	let appearance = AppearanceWorld::load(&install).expect("the appearance files load");
	Some(World {
		lua,
		locations,
		appearance,
	})
}

impl World {
	fn dressings(
		&self,
		outfit: &str,
		female: bool,
		times: usize,
	) -> Vec<WornItems> {
		let defaults = self.lua.default_clothing();
		let dresser = Dresser {
			data: &self.appearance.data,
			scripts: &self.appearance.scripts,
			locations: &self.locations,
			defaults: &defaults,
			settings: DressSettings::default(),
		};
		let mut rng = WorldRng::from_seed(2026);
		(0..times).map(|_| dresser.dress(outfit, female, &mut rng)).collect()
	}

	fn count_with(
		&self,
		outfit: &str,
		female: bool,
		wears: impl Fn(&[&str]) -> bool,
	) -> usize {
		self.dressings(outfit, female, DRESSINGS)
			.iter()
			.filter(|worn| {
				let names: Vec<&str> =
					worn.items.iter().map(|item| item.clothing_item_name.as_str()).collect();
				wears(&names)
			})
			.count()
	}
}

fn any_make_up(names: &[&str]) -> bool {
	names.iter().any(|name| name.starts_with("MakeUp_"))
}

fn within(
	count: usize,
	window: std::ops::RangeInclusive<usize>,
	what: &str,
) {
	assert!(window.contains(&count), "{what}: {count} of {DRESSINGS}, window {window:?}");
}

#[test]
fn make_up_is_worn_after_the_belly_button_items_and_before_everything_else() {
	let Some(world) = world() else {
		return;
	};
	for worn in world.dressings("Joan", true, 200) {
		let lips: Vec<usize> = worn
			.items
			.iter()
			.filter(|item| item.clothing_item_name == "MakeUp_LipsRed")
			.map(|item| item.location_index)
			.collect();
		assert_eq!(lips.len(), 1, "Joan always wears the lipstick");
		assert!((FIRST_MAKE_UP_LOCATION..=LAST_MAKE_UP_LOCATION).contains(&lips[0]));
		let indexes: Vec<usize> = worn.items.iter().map(|item| item.location_index).collect();
		assert!(indexes.windows(2).all(|pair| pair[0] <= pair[1]), "worn in location order");
	}
}

#[test]
fn outfits_that_always_wear_make_up_do_so_in_every_dressing() {
	let Some(world) = world() else {
		return;
	};
	let both = |names: &[&str]| {
		names.contains(&"MakeUp_EyesShadowGreen") && names.contains(&"MakeUp_LipsRed")
	};
	assert_eq!(world.count_with("TutorialMom", true, both), DRESSINGS);
	assert_eq!(
		world.count_with("Football_Black", false, |names| names.contains(&"MakeUp_Football")),
		DRESSINGS
	);
	assert_eq!(
		world.count_with("Joan", true, |names| names.contains(&"MakeUp_LipsRed")),
		DRESSINGS
	);
}

#[test]
fn make_up_chances_of_the_outfits_match_the_measured_counts() {
	let Some(world) = world() else {
		return;
	};
	let lipstick = |names: &[&str]| names.iter().any(|name| name.starts_with("MakeUp_Lips"));
	within(
		world.count_with("Gaudy", true, |names| names.contains(&"MakeUp_LipsRed")),
		1842..=2158,
		"Gaudy lips",
	);
	within(
		world.count_with("Punk", false, |names| names.contains(&"MakeUp_Football")),
		305..=495,
		"Punk man",
	);
	within(
		world.count_with("Punk", true, |names| !any_make_up(names)),
		863..=1137,
		"Punk woman none",
	);
	within(world.count_with("Punk", true, lipstick), 1842..=2158, "Punk woman lipstick");
	within(
		world.count_with("Goth", false, |names| names.contains(&"MakeUp_LipsBlack")),
		1055..=1345,
		"Goth man lips",
	);
}

#[test]
fn an_outfit_with_no_make_up_reference_wears_none() {
	let Some(world) = world() else {
		return;
	};
	assert_eq!(world.count_with("Generic01", true, any_make_up), 0);
	assert_eq!(world.count_with("Generic01", false, any_make_up), 0);
}
