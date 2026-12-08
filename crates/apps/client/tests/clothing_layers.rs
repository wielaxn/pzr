//! What the stock draws where one garment covers another: the covered garment's picture is cut to the parts that no outer garment covers, for a mesh's
//! texture as for a texture-only layer (spec/render/clothing-layers.md CL1 to CL4, CL6, CL8, CL10, CL12). The install is read at run time; without one
//! the tests do nothing.

use pz_actors::looks::assembly::{
	AssemblyInputs, BodyPart, CharacterAssembly, HairLook, LayerCoverage, MeshRole, MeshSpec,
	assemble_character,
};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::WornItems;
use pz_actors::looks::dressing::{DressSettings, Dresser};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::compose::cut_texture;
use pz_render_shared::character_model::compose::mask_pictures::{PartMasks, load_composer_pictures};
use pz_render_shared::character_model::{RgbaImage, TextureCut};

mod common;

use common::install;

/// The picture texels whose alpha is above one half, the count the data check makes (`tests/oracle/anim/check_layers.py`).
fn opaque_texels(picture: &RgbaImage) -> usize {
	picture.pixels.chunks(4).filter(|texel| texel[3] > 127).count()
}

struct Wardrobe {
	lua: LuaHost,
	install: std::path::PathBuf,
	locations: BodyLocations,
	world: AppearanceWorld,
}

fn wardrobe() -> Option<Wardrobe> {
	let install = install()?;
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let locations = lua.body_locations().human().expect("Human").clone();
	let world = AppearanceWorld::load(&install).expect("the appearance files load");
	Some(Wardrobe {
		lua,
		install,
		locations,
		world,
	})
}

impl Wardrobe {
	/// A man wearing the item types in the order of the worn list, each with its first texture, no tint.
	fn dressed(
		&self,
		item_types: &[&str],
		hair: &str,
		beard: Option<&str>,
	) -> CharacterAssembly {
		let mut worn = WornItems {
			items: common::items_of_types(&self.lua, &self.install, item_types),
		};
		for item in &mut worn.items {
			item.texture_choice = 0;
			item.base_texture = 0;
		}
		self.assemble(&worn, hair, beard)
	}

	fn assemble(
		&self,
		worn: &WornItems,
		hair: &str,
		beard: Option<&str>,
	) -> CharacterAssembly {
		assemble_character(&AssemblyInputs {
			data: &self.world.data,
			locations: &self.locations,
			female: false,
			skin_index: 0,
			has_body_hair: false,
			worn,
			body_visuals: &[],
			head: HairLook {
				hair_style: hair,
				beard_style: beard,
				hair_colour: Tint::WHITE,
				beard_colour: Tint::WHITE,
			},
		})
	}

	/// The opaque texels of a mesh's texture before the cut and after it, and the folder that cut it.
	fn texels_kept(
		&self,
		assembly: &CharacterAssembly,
		item: &str,
	) -> (usize, usize, String) {
		let mesh = mesh_of(assembly, item);
		let name = mesh.texture.as_deref().expect("the mesh has a texture");
		let pictures = load_composer_pictures(&self.install).unwrap();
		let texture = pictures
			.read_texture(&format!("media/textures/{name}.png"))
			.expect("the texture")
			.to_rgba8();
		let before = opaque_texels(&texture);
		let LayerCoverage::Through {
			folder,
			visible,
		} = &mesh.coverage
		else {
			return (before, before, String::new());
		};
		let cut = TextureCut {
			folder: folder.clone(),
			parts: visible.visible_pictures().into_iter().map(str::to_owned).collect(),
		};
		let mut masks = PartMasks::at(&self.install);
		(before, opaque_texels(&cut_texture(&texture, &cut, &mut masks)), folder.clone())
	}
}

fn mesh_of<'a>(
	assembly: &'a CharacterAssembly,
	item: &str,
) -> &'a MeshSpec {
	assembly
		.meshes
		.iter()
		.find(|mesh| mesh.item_name == item)
		.unwrap_or_else(|| panic!("{item} is drawn as a mesh"))
}

// ledger: anim.assembly.layers.001
#[test]
fn a_jumper_under_a_jacket_keeps_only_its_neckline_and_trousers_lose_only_the_belt_part() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let jumper = wardrobe.dressed(&["Base.Jumper_VNeck", "Base.Jacket_WhiteTINT"], "Short", None);
	let (before, kept, _) = wardrobe.texels_kept(&jumper, "Jumper_VNeck");
	assert_eq!((before, kept), (23_943, 1_289));
	let trousers =
		wardrobe.dressed(&["Base.Trousers_Denim", "Base.Jacket_WhiteTINT"], "Short", None);
	let (before, kept, _) = wardrobe.texels_kept(&trousers, "Trousers_Denim");
	assert_eq!((before, kept), (19_252, 16_402));
	let (jacket, jacket_kept, _) = wardrobe.texels_kept(&jumper, "Jacket_WhiteTINT");
	assert_eq!(jacket_kept, jacket, "the outermost garment is whole");
}

// ledger: anim.assembly.layers.001
#[test]
fn with_every_part_visible_the_texture_is_as_it_is_and_with_none_nothing_is_left() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let alone = wardrobe.dressed(&["Base.Jumper_VNeck"], "Short", None);
	assert_eq!(mesh_of(&alone, "Jumper_VNeck").coverage, LayerCoverage::Everywhere);
	let name = mesh_of(&alone, "Jumper_VNeck").texture.clone().unwrap();
	let pictures = load_composer_pictures(&wardrobe.install).unwrap();
	let texture = pictures.read_texture(&format!("media/textures/{name}.png")).unwrap().to_rgba8();
	let nothing = TextureCut {
		folder: "media/textures/Body/Masks".to_owned(),
		parts: Vec::new(),
	};
	let mut masks = PartMasks::at(&wardrobe.install);
	assert_eq!(opaque_texels(&cut_texture(&texture, &nothing, &mut masks)), 0);
}

// ledger: anim.assembly.layers.002
#[test]
fn an_item_with_the_default_folder_takes_the_underlay_folder_of_the_jacket_over_it_and_one_with_a_folder_of_its_own_keeps_it() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let leather = wardrobe.dressed(&["Base.Jumper_VNeck", "Base.Jacket_Black"], "Short", None);
	let LayerCoverage::Through {
		folder,
		..
	} = &mesh_of(&leather, "Jumper_VNeck").coverage
	else {
		panic!("the jumper is cut");
	};
	assert_eq!(folder, "media/textures/Clothes/Jacket/Masks", "the jacket's underlay, not Masks_Leather");
	let round = wardrobe.dressed(&["Base.Jumper_RoundNeck", "Base.Jacket_Black"], "Short", None);
	let own = &wardrobe
		.world
		.data
		.asset_of_clothing_item("Jumper_RoundNeck")
		.and_then(|asset| asset.masks_folder.clone())
		.expect("a folder");
	let LayerCoverage::Through {
		folder,
		..
	} = &mesh_of(&round, "Jumper_RoundNeck").coverage
	else {
		panic!("the round-neck jumper is cut");
	};
	assert_eq!(&folder.to_lowercase(), &own.to_lowercase());
}

// ledger: anim.assembly.layers.002
#[test]
fn a_cap_is_not_cut_and_glasses_worn_after_a_shirt_do_not_make_the_shirt_draw_everywhere() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let capped = wardrobe.dressed(&["Base.Hat_BaseballCap", "Base.Jacket_Black"], "Short", None);
	assert_eq!(mesh_of(&capped, "Hat_BaseballCap").coverage, LayerCoverage::Everywhere);
	let plain = wardrobe.dressed(&["Base.Shirt_Denim", "Base.Jacket_Black"], "Short", None);
	let with_glasses =
		wardrobe.dressed(&["Base.Shirt_Denim", "Base.Glasses_Normal", "Base.Jacket_Black"], "Short", None);
	let shirt = |assembly: &CharacterAssembly| {
		assembly.texture_layers.iter().find(|layer| layer.item_name == "Shirt_Denim").unwrap().coverage.clone()
	};
	assert!(matches!(shirt(&plain), LayerCoverage::Through { .. }));
	assert_eq!(shirt(&plain), shirt(&with_glasses));
	assert_eq!(mesh_of(&with_glasses, "Glasses_Normal").coverage, LayerCoverage::Everywhere);
}

// ledger: anim.assembly.layers.003
#[test]
fn the_four_hockey_glove_items_cover_the_hands_though_their_folder_is_none() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	for gloves in [
		"Gloves_IceHockeyGloves",
		"Gloves_IceHockeyGloves_Black",
		"Gloves_IceHockeyGloves_Blue",
		"Gloves_IceHockeyGloves_White",
	] {
		let assembly = wardrobe.dressed(&["Base.Shirt_Denim", &format!("Base.{gloves}")], "Short", None);
		assert!(
			!assembly.visible_parts.is_visible(BodyPart::LeftHand)
				&& !assembly.visible_parts.is_visible(BodyPart::RightHand),
			"{gloves}"
		);
	}
}

// ledger: anim.assembly.layers.003
#[test]
fn an_item_hidden_by_another_location_is_not_drawn_and_covers_nothing() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let both = wardrobe.dressed(&["Base.Football_Jersey_White", "Base.Jumper_VNeck"], "Short", None);
	assert_eq!(both.hidden_items, ["Shirt_Football_White"], "a sweater hides a jersey");
	let jumper_only = wardrobe.dressed(&["Base.Jumper_VNeck"], "Short", None);
	assert_eq!(both.visible_parts, jumper_only.visible_parts);
	assert_eq!(both.meshes.len(), jumper_only.meshes.len());
}

// ledger: anim.assembly.layers.004
#[test]
fn the_skin_is_cut_with_the_underlay_folder_of_the_innermost_item_that_names_one() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let bare = wardrobe.dressed(&["Base.Shirt_Denim"], "Short", None);
	assert_eq!(bare.skin_masks_folder, "media/textures/Body/Masks");
	let jacket = wardrobe.dressed(&["Base.Shirt_Denim", "Base.Jacket_Black"], "Short", None);
	assert_eq!(jacket.skin_masks_folder, "media/textures/Clothes/Jacket/Masks");
	let jumper = wardrobe.dressed(&["Base.Jumper_VNeck", "Base.Jacket_Black"], "Short", None);
	assert_eq!(jumper.skin_masks_folder, "media/textures/Clothes/Jacket/Masks");
}

// ledger: anim.assembly.layers.006
#[test]
fn the_first_hat_changes_the_hair_and_the_first_mask_decides_the_beard() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let beard = Some("Full");
	let cap_and_mask = wardrobe.dressed(&["Base.Hat_BaseballCap", "Base.Hat_BandanaMask"], "Short", beard);
	assert!(!cap_and_mask.meshes.iter().any(|mesh| mesh.role == MeshRole::Beard), "the mask hides the beard");
	let cap = wardrobe.dressed(&["Base.Hat_BaseballCap"], "Short", beard);
	assert!(cap.meshes.iter().any(|mesh| mesh.role == MeshRole::Beard), "a cap leaves the beard");
	let mask = wardrobe.dressed(&["Base.Hat_BandanaMask"], "Short", beard);
	assert!(mask.meshes.iter().any(|mesh| mesh.role == MeshRole::Hair), "a bandana mask leaves the hair");
	assert!(!mask.meshes.iter().any(|mesh| mesh.role == MeshRole::Beard));
}

// ledger: anim.assembly.layers.011
#[test]
fn about_thirty_percent_of_the_everyday_outfit_dressings_have_a_sweater_mesh_under_a_jacket_and_every_one_is_cut() {
	let Some(wardrobe) = wardrobe() else {
		return;
	};
	let defaults = wardrobe.lua.default_clothing();
	let dresser = Dresser {
		data: &wardrobe.world.data,
		scripts: &wardrobe.world.scripts,
		locations: &wardrobe.locations,
		defaults: &defaults,
		settings: DressSettings::default(),
	};
	let (mut layered, dressings) = (0, 4_000);
	for seed in 0..dressings {
		let worn = dresser.dress("Generic01", false, &mut WorldRng::from_seed(seed));
		let at = |location: &str| worn.items.iter().position(|item| item.location == location);
		let assembly = wardrobe.assemble(&worn, "Short", None);
		let sweater = worn.items.iter().find(|item| item.location == "base:sweater");
		let Some(sweater) = sweater.filter(|_| at("base:jacket").is_some()) else {
			continue;
		};
		layered += 1;
		let mesh = mesh_of(&assembly, &sweater.clothing_item_name);
		assert!(matches!(mesh.coverage, LayerCoverage::Through { .. }), "seed {seed}");
	}
	let share = f64::from(layered) / f64::from(dressings as u32);
	assert!((0.28..=0.32).contains(&share), "{share}");
}
