//! The body-location classes the shipped Lua fills: the matrices of the real install (spec render.models.assembly.001 MA3, ledger row
//! anim.assembly.hide.001) and the class calls on invented groups. The install is read at run time; without one the install tests do nothing.

use pz_actors::looks::dressing::location_groups::HUMAN_GROUP;
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::{HostApi, HostRole, LuaHost, SurfaceList, install_surface_with};

/// The oracle numbers of the pinned build (run `20261108T051828Z-0716f6`, spec MA3).
const LOCATIONS: usize = 114;
const HIDE_PAIRS: usize = 242;
const ALT_PAIRS: usize = 105;
const EXCLUSIVE_ORDERED_PAIRS: usize = 750;
const MULTI_ITEM_LOCATIONS: usize = 3;

fn install() -> Option<std::path::PathBuf> {
	pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())
}

#[test]
fn the_shipped_lua_builds_the_human_group_with_the_measured_matrices() {
	let Some(install) = install() else {
		return;
	};
	let host = LuaHost::boot(&install, None).expect("the install boots");
	let human =
		host.body_locations().group(HUMAN_GROUP).expect("the Lua defined the Human group").clone();
	assert_eq!(human.len(), LOCATIONS);
	assert_eq!(human.hide_pair_count(), HIDE_PAIRS);
	assert_eq!(human.alt_pair_count(), ALT_PAIRS);
	assert_eq!(human.exclusive_pair_count(), EXCLUSIVE_ORDERED_PAIRS);
	assert_eq!(human.multi_item_count(), MULTI_ITEM_LOCATIONS);
}

#[test]
fn the_examples_of_the_spec_hold() {
	let Some(install) = install() else {
		return;
	};
	let host = LuaHost::boot(&install, None).expect("the install boots");
	let human = host.body_locations().human().expect("the Human group").clone();
	let at = |id: &str| human.index_of(id).unwrap_or_else(|| panic!("no location {id}"));
	for hidden in ["base:leftwrist", "base:rightwrist", "base:necklace", "base:necklace_long"] {
		assert!(human.hides_model(at("base:jacket"), at(hidden)), "a jacket hides {hidden}");
	}
	for hat_jacket in ["base:jackethat", "base:jackethat_bulky", "base:sweaterhat"] {
		assert!(human.hides_model(at(hat_jacket), at("base:ears")), "{hat_jacket} hides the ears");
	}
	for changer in ["base:pants", "base:pantsextra", "base:boilersuit"] {
		assert!(
			human.makes_alt_model(at(changer), at("base:calf_left")),
			"{changer} changes the calf"
		);
	}
	for changer in ["base:jacket", "base:jacketsuit"] {
		assert!(
			human.makes_alt_model(at(changer), at("base:forearm_left")),
			"{changer} changes the forearm"
		);
	}
	assert!(!human.makes_alt_model(at("base:calf_left"), at("base:pants")));
	assert!(human.exclude_each_other(at("base:jacket"), at("base:jacketsuit")));
	assert!(!human.hides_model(at("base:leftwrist"), at("base:jacket")));
}

const INVENTED_LIST: &str = "pz-lua-api surface v1
class\tzombie.scripting.objects.ItemBodyLocation\ttable\t__index\tItemBodyLocation\tgetClass
class\tzombie.characters.WornItems.BodyLocations\ttable\t__index\tBodyLocations\tgetClass
table\tItemBodyLocation\tzombie.scripting.objects.ItemBodyLocation\tHAT:userdata,SHIRT:userdata,JACKET:userdata,class:userdata
constant\tItemBodyLocation\tHAT\tzombie.scripting.objects.ItemBodyLocation\tbase:hat
constant\tItemBodyLocation\tSHIRT\tzombie.scripting.objects.ItemBodyLocation\tbase:shirt
constant\tItemBodyLocation\tJACKET\tzombie.scripting.objects.ItemBodyLocation\tbase:jacket
";

fn invented_vm() -> (Lua, HostApi) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let surface = SurfaceList::parse(INVENTED_LIST).unwrap();
	let host = HostApi::new(HostRole::DedicatedServer);
	install_surface_with(&lua, &surface, &host.classes()).unwrap();
	host.install_globals(&lua).unwrap();
	(lua, host)
}

fn text(
	lua: &Lua,
	chunk: &str,
) -> String {
	let values = lua.eval(chunk, "=t").unwrap_or_else(|e| panic!("{chunk}: {e}"));
	match &values[0] {
		Value::Str(_) => values[0].as_text().unwrap(),
		other => format!("{other:?}"),
	}
}

#[test]
fn a_group_keeps_its_locations_in_creation_order_and_answers_the_relations_one_way_or_both() {
	let (lua, host) = invented_vm();
	let answer = text(
		&lua,
		"local g = BodyLocations.getGroup('Human') \
		 local hat = g:getOrCreateLocation(ItemBodyLocation.HAT) \
		 local shirt = g:getOrCreateLocation(ItemBodyLocation.SHIRT) \
		 local jacket = g:getOrCreateLocation(ItemBodyLocation.JACKET) \
		 jacket:setHideModel(ItemBodyLocation.SHIRT):setExclusive(ItemBodyLocation.HAT) \
		 g:setAltModel(ItemBodyLocation.HAT, ItemBodyLocation.SHIRT) \
		 return table.concat({g:size(), g:indexOf(ItemBodyLocation.JACKET), tostring(g:isHideModel(ItemBodyLocation.JACKET, ItemBodyLocation.SHIRT)), \
		 tostring(g:isHideModel(ItemBodyLocation.SHIRT, ItemBodyLocation.JACKET)), tostring(g:isExclusive(ItemBodyLocation.HAT, ItemBodyLocation.JACKET)), \
		 tostring(g:isAltModel(ItemBodyLocation.HAT, ItemBodyLocation.SHIRT)), tostring(jacket:isHideModel(ItemBodyLocation.SHIRT)), \
		 tostring(g:getLocationByIndex(0):getId()), tostring(g:getLocation(ItemBodyLocation.SHIRT) == shirt)}, ',')",
	);
	assert_eq!(answer, "3,2,true,false,true,true,true,base:hat,true");
	let human = host.body_locations().human().unwrap().clone();
	assert_eq!(
		(human.hide_pair_count(), human.alt_pair_count(), human.exclusive_pair_count()),
		(1, 1, 2)
	);
}

#[test]
fn another_group_name_is_another_group() {
	let (lua, host) = invented_vm();
	text(
		&lua,
		"BodyLocations.getGroup('Human'):getOrCreateLocation(ItemBodyLocation.HAT) return 1",
	);
	text(&lua, "BodyLocations.getGroup('Animal') return 1");
	let groups = host.body_locations();
	assert_eq!(groups.human().unwrap().len(), 1);
	assert_eq!(groups.group("Animal").unwrap().len(), 0);
}
