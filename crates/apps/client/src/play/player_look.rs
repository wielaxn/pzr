//! How the single-player character looks: a man dressed in an outfit of the install's clothing files, with the body texture the composer makes
//! of his skin and the garments that have no mesh, and the meshes of the other garments, his hair and his beard. Until character creation exists
//! the look is fixed (registry D114).
//!
//! The pieces are the pure ones of the other crates: the Lua-built body locations (`pz-lua-api`), the dressing and the mesh list
//! (`pz-actors`) and the texture composer and the mesh description the renderer draws (`pz-render-shared`).

use std::path::Path;
use std::sync::Arc;

use pz_actors::looks::assembly::{
	AssemblyInputs, Attachment, BodyPartMask, CharacterAssembly, HairLook, LayerCoverage, MeshSpec,
	TextureLayer, assemble_character,
};
use pz_actors::looks::dressing::colour::Tint;
use pz_actors::looks::dressing::defaults::DefaultClothing;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::make_up::{MakeUpDefinition, find_make_up, names_text};
use pz_actors::looks::dressing::worn::WornItems;
use pz_actors::looks::dressing::{DressSettings, Dresser};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::compose::body_texture::union_of_part_masks;
use pz_render_shared::character_model::compose::picture_ops::{FloatPicture, MaskAlpha};
use pz_render_shared::character_model::compose::{
	BodyTextureInputs, ComposerPictures, GarmentLayer, compose_body_texture, load_composer_pictures,
};
use pz_render_shared::character_model::{CharacterLook, LookMesh, MeshCarrier, RgbaImage, TextureCut};

use crate::play::look_choice::LookChoice;

// pzr:dev D114 the single-player character has a fixed look: a man in the outfit `Generic01` dressed with a fixed seed, in short dark brown hair
/// The outfit the single-player character wears: the everyday outfit the game's zombies of ordinary people wear (registry D114).
pub const DEFAULT_OUTFIT: &str = "Generic01";
/// The hair style of the single-player character: a short cut that has its own alternate under every hat category (registry D114).
pub const DEFAULT_HAIR_STYLE: &str = "Short";
/// The hair colour of the single-player character, a dark brown (registry D114).
const DEFAULT_HAIR_COLOUR: Tint = Tint {
	red: 0.25,
	green: 0.17,
	blue: 0.1,
};
/// The seed of the draws that dress the character, so a run always wears the same clothes.
const DRESS_SEED: u64 = 1;
const TEXTURE_FOLDER: &str = "media/textures";
const BODY_TEXTURE_FOLDER: &str = "Body";

/// What the renderer needs of the character's look.
pub struct PlayerLook {
	/// The body texture and the meshes the renderer draws, in the assembly's order.
	pub look: Arc<CharacterLook>,
	/// The meshes and texture layers the look is made of.
	pub assembly: CharacterAssembly,
}

/// Dresses the character as the choice says and composes its body texture. `lua` is the booted shipped Lua: it built the body locations and the
/// default clothing, and holds the make-up table. A make-up name the table does not have is an error that lists the names.
pub fn build_player_look(
	lua: &LuaHost,
	install: &Path,
	choice: &LookChoice,
) -> Result<PlayerLook, String> {
	look_of_assembly(assemble_for_choice(lua, install, choice)?, install)
}

/// What dressing a person needs of the booted shipped Lua: the body locations of the Human group and the default clothing lists. Taken once, so a
/// character can be dressed later without the Lua at hand.
#[derive(Debug, Clone)]
pub struct DressingData {
	locations: BodyLocations,
	defaults: DefaultClothing,
}

impl DressingData {
	/// The tables the booted Lua `lua` built.
	pub fn of(lua: &LuaHost) -> Result<DressingData, String> {
		let locations = lua
			.body_locations()
			.human()
			.ok_or("the shipped Lua defined no Human body location group")?
			.clone();
		Ok(DressingData {
			locations,
			defaults: lua.default_clothing(),
		})
	}
}

impl DressingData {
	/// The dresser over these tables and the install's appearance files.
	pub fn dresser<'a>(
		&'a self,
		world: &'a AppearanceWorld,
	) -> Dresser<'a> {
		Dresser {
			data: &world.data,
			scripts: &world.scripts,
			locations: &self.locations,
			defaults: &self.defaults,
			settings: DressSettings::default(),
		}
	}
}

/// The meshes and texture layers the choice makes: the outfit's garments dressed with the fixed seed, the make-up, the hair, on the skin of the sex.
pub fn assemble_for_choice(
	lua: &LuaHost,
	install: &Path,
	choice: &LookChoice,
) -> Result<CharacterAssembly, String> {
	let dressing = DressingData::of(lua)?;
	let world = AppearanceWorld::load(install)?;
	assemble_with(&dressing, &world, &lua.make_up_definitions(), choice)
}

/// [`assemble_for_choice`] over the tables already taken: the dressing data, the install's appearance files and the make-up table.
pub fn assemble_with(
	dressing: &DressingData,
	world: &AppearanceWorld,
	make_ups: &[MakeUpDefinition],
	choice: &LookChoice,
) -> Result<CharacterAssembly, String> {
	let dresser = dressing.dresser(world);
	let mut rng = WorldRng::from_seed(DRESS_SEED);
	let mut worn = match &choice.outfit {
		Some(outfit) => dresser.dress(outfit, choice.female, &mut rng),
		None => WornItems::default(),
	};
	wear_make_up(&dresser, make_ups, &choice.make_up, &mut rng, &mut worn)?;
	assemble_worn(&dressing.locations, world, &worn, choice)
}

/// The meshes and texture layers of a character wearing `worn`, with the hair and sex the choice says.
pub fn assemble_worn(
	locations: &BodyLocations,
	world: &AppearanceWorld,
	worn: &WornItems,
	choice: &LookChoice,
) -> Result<CharacterAssembly, String> {
	let hair_style = hair_style_of(world, choice)?;
	Ok(assemble_character(&AssemblyInputs {
		data: &world.data,
		locations,
		female: choice.female,
		skin_index: 0,
		has_body_hair: false,
		worn,
		body_visuals: &[],
		head: HairLook {
			hair_style,
			beard_style: None,
			hair_colour: DEFAULT_HAIR_COLOUR,
			beard_colour: DEFAULT_HAIR_COLOUR,
		},
	}))
}

/// The body texture the assembly's layers make and the meshes the renderer is told.
pub fn look_of_assembly(
	assembly: CharacterAssembly,
	install: &Path,
) -> Result<PlayerLook, String> {
	let mut pictures = load_composer_pictures(install)?;
	look_from_assembly(assembly, &mut pictures)
}

/// The same with the pictures of the composer already open, for a character that is dressed again and again.
pub fn look_from_assembly(
	assembly: CharacterAssembly,
	pictures: &mut ComposerPictures,
) -> Result<PlayerLook, String> {
	let texture = body_texture_of(&assembly, pictures)?;
	Ok(PlayerLook {
		look: Arc::new(CharacterLook {
			body_texture: Arc::new(texture),
			meshes: assembly.meshes.iter().map(look_mesh_of).collect(),
		}),
		assembly,
	})
}

/// MM20, MM27: each named make-up goes on after the outfit at its item's body location, in place of what is worn there.
fn wear_make_up(
	dresser: &Dresser<'_>,
	definitions: &[MakeUpDefinition],
	names: &[String],
	rng: &mut WorldRng,
	worn: &mut WornItems,
) -> Result<(), String> {
	for name in names {
		let definition = find_make_up(definitions, name).ok_or_else(|| {
			format!("no make-up {name}; the shipped table has: {}", names_text(definitions))
		})?;
		dresser.wear_item_type(&definition.item, rng, worn)?;
	}
	Ok(())
}

/// The hair style the choice names, which the install's list for the sex must have; else the fixed one.
fn hair_style_of<'a>(
	world: &AppearanceWorld,
	choice: &'a LookChoice,
) -> Result<&'a str, String> {
	let Some(name) = choice.hair_style.as_deref() else {
		return Ok(DEFAULT_HAIR_STYLE);
	};
	let names = world.hair_style_names(choice.female);
	if names.contains(&name) {
		return Ok(name);
	}
	Err(format!("no hair style {name}; the install has: {}", names.join(", ")))
}

/// One mesh of the assembly as the renderer is told it (the same list in the same order; the renderer leaves out the ones it cannot read).
pub fn look_mesh_of(spec: &MeshSpec) -> LookMesh {
	LookMesh {
		model: spec.model.clone(),
		texture: spec.texture.clone(),
		tint: [spec.tint.red, spec.tint.green, spec.tint.blue],
		hue: spec.hue,
		carrier: match &spec.attachment {
			Attachment::Skinned => MeshCarrier::Skinned,
			Attachment::Bone(bone) => MeshCarrier::Bone(bone.clone()),
		},
		cut: texture_cut_of(&spec.coverage),
	}
}

/// CL3: how the renderer cuts a mesh's texture: through the pictures of the parts the garments outside it leave visible; none for a mesh used as it is.
fn texture_cut_of(coverage: &LayerCoverage) -> Option<TextureCut> {
	match coverage {
		LayerCoverage::Everywhere => None,
		LayerCoverage::Through {
			folder,
			visible,
		} => Some(TextureCut {
			folder: folder.clone(),
			parts: visible.visible_pictures().into_iter().map(str::to_owned).collect(),
		}),
	}
}

/// The composed body texture: the skin cut to the parts that the worn clothes leave visible, with the garments that have no mesh over it.
fn body_texture_of(
	assembly: &CharacterAssembly,
	pictures: &mut ComposerPictures,
) -> Result<RgbaImage, String> {
	let skin = pictures.read_texture(&format!(
		"{TEXTURE_FOLDER}/{BODY_TEXTURE_FOLDER}/{}.png",
		assembly.skin_texture
	))?;
	let size = (skin.width, skin.height);
	let visible = skin_cut(assembly, pictures, size);
	let garments: Vec<GarmentLayer> = assembly
		.texture_layers
		.iter()
		.filter_map(|layer| garment_layer(layer, pictures, size))
		.collect();
	let composed = compose_body_texture(
		pictures,
		&BodyTextureInputs {
			skin: &skin,
			amounts: &[],
			visible: &visible,
			garments: &garments,
		},
	);
	Ok(composed.to_rgba8())
}

/// CL6: where the skin is kept: through the pictures of the visible parts in the skin's folder; everywhere when no worn garment covers a part.
fn skin_cut(
	assembly: &CharacterAssembly,
	pictures: &mut ComposerPictures,
	size: (u32, u32),
) -> MaskAlpha {
	if assembly.visible_parts == BodyPartMask::default() {
		return MaskAlpha::full(size.0, size.1);
	}
	union_of_part_masks(
		&mut pictures.parts,
		&assembly.skin_masks_folder,
		&assembly.visible_parts.visible_pictures(),
		size,
	)
}

/// The picture of a garment without a mesh, through the parts its coverage names (MM24); nothing for a garment with no texture or whose picture
/// is missing.
fn garment_layer(
	layer: &TextureLayer,
	pictures: &mut ComposerPictures,
	size: (u32, u32),
) -> Option<GarmentLayer> {
	let name = layer.texture.as_deref()?;
	let picture: FloatPicture =
		pictures.read_texture(&format!("{TEXTURE_FOLDER}/{name}.png")).ok()?;
	let covers = match &layer.coverage {
		LayerCoverage::Everywhere => None,
		LayerCoverage::Through {
			folder,
			visible,
		} => Some(union_of_part_masks(
			&mut pictures.parts,
			folder,
			&visible.visible_pictures(),
			size,
		)),
	};
	Some(GarmentLayer {
		picture,
		tint: [layer.tint.red, layer.tint.green, layer.tint.blue],
		hue: layer.hue,
		covers,
	})
}
