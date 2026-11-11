//! The mesh list of a dressed character over the install: the Lua-built hide and alternate matrix, the clothing files, the hair styles
//! (spec render.models.assembly.001 MA3 to MA8). The install is read at run time; without one the tests do nothing.

use pz_actors::looks::assembly::{
	AssemblyInputs, BodyPart, HairLook, LayerCoverage, MeshRole, assemble_character,
};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::{WornItem, WornItems};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_lua_api::LuaHost;

struct World {
	_lua: LuaHost,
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
		_lua: lua,
		locations,
		appearance,
	})
}

impl World {
	/// The garment of a clothing item file, worn by hand (first texture choice, no tint).
	fn garment(
		&self,
		clothing_item: &str,
	) -> WornItem {
		let script = self
			.appearance
			.scripts
			.get(clothing_item)
			.unwrap_or_else(|| panic!("no item for {clothing_item}"));
		WornItem {
			item_type: script.item_type.clone(),
			location: script.location.clone(),
			location_index: self.locations.index_of(&script.location).expect("a known location"),
			clothing_item_name: clothing_item.to_owned(),
			hue: 0.0,
			tint: Tint::WHITE,
			base_texture: 0,
			texture_choice: 0,
			decal: None,
		}
	}

	fn wear(
		&self,
		names: &[&str],
	) -> WornItems {
		let mut worn = WornItems::default();
		for name in names {
			worn.put_on(self.garment(name), &self.locations);
		}
		worn
	}

	fn assembled(
		&self,
		worn: &WornItems,
		female: bool,
		hair: &str,
		beard: Option<&str>,
	) -> pz_actors::looks::assembly::CharacterAssembly {
		self.assembled_with_visuals(worn, &[], female, hair, beard)
	}

	fn assembled_with_visuals(
		&self,
		worn: &WornItems,
		body_visuals: &[WornItem],
		female: bool,
		hair: &str,
		beard: Option<&str>,
	) -> pz_actors::looks::assembly::CharacterAssembly {
		assemble_character(&AssemblyInputs {
			data: &self.appearance.data,
			locations: &self.locations,
			female,
			skin_index: 0,
			has_body_hair: false,
			worn,
			body_visuals,
			head: HairLook {
				hair_style: hair,
				beard_style: beard,
				hair_colour: Tint::WHITE,
				beard_colour: Tint::WHITE,
			},
		})
	}
}

fn roles(assembly: &pz_actors::looks::assembly::CharacterAssembly) -> Vec<MeshRole> {
	assembly.meshes.iter().map(|mesh| mesh.role).collect()
}

fn clothing_names(assembly: &pz_actors::looks::assembly::CharacterAssembly) -> Vec<&str> {
	assembly
		.meshes
		.iter()
		.filter(|mesh| mesh.role == MeshRole::Clothing)
		.map(|mesh| mesh.item_name.as_str())
		.collect()
}

/// The garments of an everyday outfit: a texture-only T-shirt, shoes and socks, and trousers, a jacket and a cap that have meshes.
const EVERYDAY: [&str; 6] = [
	"Shoes_Black",
	"Socks_Ankle",
	"Trousers",
	"Shirt_Bandeau_Denim",
	"Jacket_AngusHide",
	"Hat_BaseballCap",
];

#[test]
fn the_mesh_list_reads_clothes_in_worn_order_then_beard_then_hair() {
	let Some(world) = world() else {
		return;
	};
	let worn = world.wear(&EVERYDAY);
	let assembly = world.assembled(&worn, false, "Messy", Some("Full"));
	let with_mesh: Vec<&str> = worn
		.items
		.iter()
		.map(|item| item.clothing_item_name.as_str())
		.filter(|name| {
			world
				.appearance
				.data
				.asset_of_clothing_item(name)
				.is_some_and(|asset| asset.has_model())
		})
		.collect();
	// the group's order: the cap before the trousers before the jacket
	assert_eq!(with_mesh, ["Hat_BaseballCap", "Trousers", "Jacket_AngusHide"]);
	assert_eq!(clothing_names(&assembly), with_mesh);
	let mut expected = vec![MeshRole::Clothing; with_mesh.len()];
	expected.extend([MeshRole::Beard, MeshRole::Hair]);
	assert_eq!(roles(&assembly), expected);
	assert_eq!(assembly.skin_texture, "MaleBody01");
	assert!(assembly.hidden_items.is_empty());
}

#[test]
fn the_garments_without_a_mesh_are_texture_layers_in_worn_order() {
	let Some(world) = world() else {
		return;
	};
	let worn = world.wear(&EVERYDAY);
	let assembly = world.assembled(&worn, false, "Messy", None);
	let layers: Vec<&str> = assembly.texture_layers.iter().map(|l| l.item_name.as_str()).collect();
	let in_worn_order = |names: &[&str]| {
		let positions: Vec<usize> = names
			.iter()
			.map(|n| worn.items.iter().position(|i| i.clothing_item_name == *n).unwrap())
			.collect();
		positions.windows(2).all(|pair| pair[0] < pair[1])
	};
	assert!(layers.contains(&"Shirt_Bandeau_Denim") && layers.contains(&"Shoes_Black"));
	assert!(in_worn_order(&layers));
}

#[test]
fn a_hat_gives_the_hair_its_alternate_and_a_full_head_cover_gives_none() {
	let Some(world) = world() else {
		return;
	};
	let hair = &world.appearance.data.hair;
	// a style that changes under the cap's category (the hat of the group 01)
	let (changing, alternate) = hair
		.male
		.iter()
		.find_map(|style| {
			let alternate = hair.alternate_for_hat(style, "Group01")?;
			(style.is_valid() && alternate.is_valid() && alternate.name != style.name)
				.then_some((style, alternate))
		})
		.expect("a stock style changes under a cap");
	let bare = world.assembled(&world.wear(&["Shoes_Black"]), false, &changing.name, None);
	let capped = world.assembled(&world.wear(&["Hat_BaseballCap"]), false, &changing.name, None);
	let hair_model = |a: &pz_actors::looks::assembly::CharacterAssembly| {
		a.meshes.iter().find(|m| m.role == MeshRole::Hair).map(|m| m.model.clone())
	};
	let file_name = |model: Option<&str>| model.map(|m| m.replace('\\', "/").to_lowercase());
	assert_eq!(hair_model(&bare), file_name(changing.model.as_deref()));
	assert_eq!(hair_model(&capped), file_name(alternate.model.as_deref()));
	let balaclava =
		world.assembled(&world.wear(&["Hat_BalaclavaFull"]), false, &changing.name, Some("Full"));
	assert!(
		!roles(&balaclava).contains(&MeshRole::Hair)
			&& !roles(&balaclava).contains(&MeshRole::Beard)
	);
}

#[test]
fn a_woman_has_the_female_body_skin_and_no_beard() {
	let Some(world) = world() else {
		return;
	};
	let female = world
		.appearance
		.data
		.hair
		.female
		.iter()
		.find(|style| style.is_valid())
		.expect("a female style")
		.name
		.clone();
	let assembly = world.assembled(&world.wear(&["Shoes_Black"]), true, &female, Some("Full"));
	assert_eq!(assembly.skin_texture, "FemaleBody01");
	assert!(
		roles(&assembly).contains(&MeshRole::Hair) && !roles(&assembly).contains(&MeshRole::Beard)
	);
}

#[test]
fn a_jacket_hides_the_bracelet_under_it_and_trousers_give_the_shin_guard_its_alternate() {
	let Some(world) = world() else {
		return;
	};
	let hidden = world.assembled(
		&world.wear(&["Bracelet_BangleLeftGold", "Jacket_AngusHide"]),
		false,
		"Bald",
		None,
	);
	assert_eq!(hidden.hidden_items, ["Bracelet_BangleLeftGold"]);
	assert_eq!(clothing_names(&hidden), ["Jacket_AngusHide"]);
	let guard = "GreaveBodyArmour_Left";
	let asset = world.appearance.data.asset_of_clothing_item(guard).expect("the guard file");
	let alternate = asset
		.alt_male_model
		.as_deref()
		.expect("the guard has an alternate model")
		.to_lowercase()
		.replace('\\', "/");
	let with_trousers = world.assembled(&world.wear(&[guard, "Trousers"]), false, "Bald", None);
	let guard_mesh =
		with_trousers.meshes.iter().find(|m| m.item_name == guard).expect("the guard shows");
	assert_eq!(guard_mesh.model, alternate);
	let alone = world.assembled(&world.wear(&[guard]), false, "Bald", None);
	let plain = alone.meshes.iter().find(|m| m.item_name == guard).unwrap();
	assert_ne!(plain.model, alternate);
}

#[test]
fn a_body_visual_is_added_after_the_clothes_for_the_meshes_and_before_them_for_the_texture() {
	let Some(world) = world() else {
		return;
	};
	let worn = world.wear(&["Trousers", "Shirt_Bandeau_Denim"]);
	let wound = world.garment("Wound_Abdomen_Bite_Male");
	let assembly =
		world.assembled_with_visuals(&worn, std::slice::from_ref(&wound), false, "Bald", None);
	assert_eq!(layer_names(&assembly)[0], "Wound_Abdomen_Bite_Male");
	assert_eq!(layer_names(&assembly), ["Wound_Abdomen_Bite_Male", "Shirt_Bandeau_Denim"]);
}

fn layer_names(assembly: &pz_actors::looks::assembly::CharacterAssembly) -> Vec<&str> {
	assembly.texture_layers.iter().map(|layer| layer.item_name.as_str()).collect()
}

#[test]
fn make_up_is_over_a_body_visual_and_under_a_worn_damage_item() {
	let Some(world) = world() else {
		return;
	};
	let lips = world.wear(&["MakeUp_LipsRed"]);
	let damage = world.garment("ZedDmg_Mouth01");
	let as_visual =
		world.assembled_with_visuals(&lips, std::slice::from_ref(&damage), true, "Bald", None);
	assert_eq!(layer_names(&as_visual), ["ZedDmg_Mouth01", "MakeUp_LipsRed"]);
	let worn_damage = world.wear(&["MakeUp_LipsRed", "ZedDmg_Mouth01"]);
	let as_worn = world.assembled(&worn_damage, true, "Bald", None);
	assert_eq!(layer_names(&as_worn), ["MakeUp_LipsRed", "ZedDmg_Mouth01"]);
}

#[test]
fn the_four_make_up_locations_are_worn_between_the_belly_button_and_the_mask_in_one_list() {
	let Some(world) = world() else {
		return;
	};
	let names = ["MakeUp_LipsRed", "MakeUp_ClownFace1", "MakeUp_EyesShadowBlue", "MakeUp_Crow"];
	let worn = world.wear(&names);
	let wearing: Vec<&str> =
		worn.items.iter().map(|item| item.clothing_item_name.as_str()).collect();
	assert_eq!(
		wearing,
		["MakeUp_ClownFace1", "MakeUp_Crow", "MakeUp_EyesShadowBlue", "MakeUp_LipsRed"]
	);
	let assembly = world.assembled(&worn, true, "Bald", None);
	assert_eq!(layer_names(&assembly), wearing);
	assert!(assembly.meshes.is_empty());
	// nothing hides or excludes a make-up location, and a make-up location hides nothing
	let matrix = &world.locations;
	let make_up: Vec<usize> = worn.items.iter().map(|item| item.location_index).collect();
	assert_eq!(make_up, [5, 6, 7, 8], "after the belly button and before the mask");
	for other in 0..114 {
		for at in &make_up {
			assert!(!matrix.hides_model(other, *at) && !matrix.hides_model(*at, other));
			assert!(!matrix.exclude_each_other(other, *at));
			assert!(!matrix.makes_alt_model(other, *at) && !matrix.makes_alt_model(*at, other));
		}
	}
}

#[test]
fn make_up_is_drawn_through_the_parts_that_nothing_worn_after_it_hides() {
	let Some(world) = world() else {
		return;
	};
	let coverage_with = |later: &str| {
		let worn = world.wear(&["MakeUp_LipsRed", later]);
		let assembly = world.assembled(&worn, true, "Bald", None);
		let layer = assembly.texture_layers.iter().find(|l| l.item_name == "MakeUp_LipsRed");
		match &layer.expect("the make-up layer").coverage {
			LayerCoverage::Through {
				visible,
				..
			} => *visible,
			LayerCoverage::Everywhere => panic!("through the parts"),
		}
	};
	let alone = world.assembled(&world.wear(&["MakeUp_LipsRed"]), true, "Bald", None);
	let [layer] = &alone.texture_layers[..] else {
		panic!("one layer");
	};
	assert!(matches!(
		&layer.coverage,
		LayerCoverage::Through { visible, .. } if visible.is_visible(BodyPart::Head)
	));
	// the hazmat suit lists the head part; trousers list legs and the belt and crotch only
	assert!(!coverage_with("HazmatSuit").is_visible(BodyPart::Head));
	let trousers = coverage_with("Trousers");
	assert!(trousers.is_visible(BodyPart::Head) && !trousers.is_visible(BodyPart::LeftLeg));
}

#[test]
fn the_default_clothing_lists_of_the_shipped_lua_are_read() {
	let Some(world) = world() else {
		return;
	};
	let defaults = world._lua.default_clothing();
	let named = |forms: &pz_actors::looks::dressing::defaults::GarmentForms| {
		forms.hue.len() + forms.texture.len() + forms.tint.len()
	};
	assert!(named(&defaults.pants) > 0 && named(&defaults.tshirt) > 0 && named(&defaults.vest) > 0);
	// every name a list holds is a clothing item file of the install
	for name in defaults.pants.texture.iter().chain(&defaults.tshirt.tint) {
		assert!(world.appearance.data.asset_of_clothing_item(name).is_some(), "{name}");
	}
}
