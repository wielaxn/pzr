//! The look of the single-player character: the default outfit dressed from the install's files with the Lua-built body locations, the meshes
//! and texture layers it makes, the body texture composed from them and the meshes the renderer is told to draw (registry D114). The install is
//! read at run time; without one the tests do nothing.

use pz_actors::looks::assembly::MeshRole;
use pz_client::play::look_choice::LookChoice;
use pz_client::play::player_look::{DEFAULT_OUTFIT, build_player_look, look_mesh_of};
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::compose::load_composer_pictures;

fn install() -> Option<std::path::PathBuf> {
	pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())
}

#[test]
fn the_default_outfit_dresses_the_player_with_garments_hair_and_a_composed_texture() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let look = build_player_look(&lua, &install, &LookChoice::in_outfit(DEFAULT_OUTFIT))
		.expect("the look builds");
	let assembly = &look.assembly;
	assert_eq!(assembly.skin_texture, "MaleBody01");
	// the outfit puts something on the body, as a mesh or as a picture on the skin
	assert!(!assembly.meshes.is_empty() || !assembly.texture_layers.is_empty());
	// the hair is the last mesh of the list (spec MA8) when the head is visible and the style has a model
	assert_eq!(assembly.meshes.last().map(|mesh| mesh.role), Some(MeshRole::Hair));
	// the texture is the size of the skin file, and the garments changed it from the plain skin
	let texture = &look.look.body_texture;
	assert_eq!((texture.width, texture.height), (256, 256));
	let plain = load_composer_pictures(&install)
		.and_then(|pictures| pictures.read_texture("media/textures/Body/MaleBody01.png"))
		.expect("the skin file")
		.to_rgba8();
	assert_ne!(texture.pixels, plain.pixels);
	if let Ok(folder) = std::env::var("PZR_LOOK_DUMP") {
		// raw 256 by 256 RGBA bytes, for a picture viewer to convert
		let path = std::path::Path::new(&folder).join("clothed_player_texture.rgba");
		std::fs::write(path, &texture.pixels).expect("the picture is written");
		dump_mesh_list(&folder, DEFAULT_OUTFIT, &look.look);
		for outfit in std::env::var("PZR_LOOK_OUTFITS").unwrap_or_default().split(',') {
			if let Ok(other) = build_player_look(&lua, &install, &LookChoice::in_outfit(outfit)) {
				dump_mesh_list(&folder, outfit, &other.look);
			}
		}
	}
}

/// The meshes the renderer is told to draw, one line each (model, texture, tint, hue, carrier), and the body texture as raw 256 by 256 RGBA bytes,
/// for the 3D pass's `clothed_character_shots` test to draw.
fn dump_mesh_list(
	folder: &str,
	outfit: &str,
	look: &pz_render_shared::character_model::CharacterLook,
) {
	let lines: Vec<String> = look.meshes.iter().map(mesh_line).collect();
	let file =
		|extension: &str| std::path::Path::new(folder).join(format!("look_{outfit}.{extension}"));
	std::fs::write(file("txt"), lines.join("\n")).expect("the mesh list is written");
	std::fs::write(file("rgba"), &look.body_texture.pixels).expect("the texture is written");
}

fn mesh_line(mesh: &pz_render_shared::character_model::LookMesh) -> String {
	format!(
		"{}|{}|{} {} {}|{}|{:?}",
		mesh.model,
		mesh.texture.as_deref().unwrap_or(""),
		mesh.tint[0],
		mesh.tint[1],
		mesh.tint[2],
		mesh.hue,
		mesh.carrier
	)
}

/// The renderer is told the assembly's meshes, all of them and in the assembly's order, each with its own texture, tint, hue and carrier, and the
/// body texture is cut to the parts the worn clothes leave visible: a garment with a mesh of its own is not also painted on the skin.
#[test]
fn the_renderer_is_told_the_meshes_of_the_assembly_in_its_order() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let look = build_player_look(&lua, &install, &LookChoice::in_outfit(DEFAULT_OUTFIT))
		.expect("the look builds");
	let told = &look.look.meshes;
	assert_eq!(told.len(), look.assembly.meshes.len());
	for (told, spec) in told.iter().zip(&look.assembly.meshes) {
		assert_eq!(told, &look_mesh_of(spec));
		assert_eq!(told.model, spec.model);
		assert_eq!(told.texture, spec.texture);
	}
	// the hair is told last and in the hair colour: not white, not the garments' tint
	let hair = told.last().expect("a mesh");
	assert_eq!(hair.tint, [0.25, 0.17, 0.1]);
	// the skin is cut where a garment with a mesh covers it: fewer opaque texels than the skin file has
	let opaque = look.look.body_texture.pixels.chunks(4).filter(|texel| texel[3] > 0).count();
	let skin_opaque = load_composer_pictures(&install)
		.and_then(|pictures| pictures.read_texture("media/textures/Body/MaleBody01.png"))
		.expect("the skin file")
		.to_rgba8()
		.pixels
		.chunks(4)
		.filter(|texel| texel[3] > 0)
		.count();
	assert!(opaque < skin_opaque, "{opaque} of {skin_opaque} texels left");
}

#[test]
fn an_outfit_that_does_not_exist_leaves_the_body_as_the_skin_with_no_garments() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let look = build_player_look(&lua, &install, &LookChoice::in_outfit("NoSuchOutfitAnywhere"))
		.expect("the look builds");
	assert!(
		look.assembly.texture_layers.is_empty()
			&& look.assembly.meshes.iter().all(|m| m.role == MeshRole::Hair)
	);
}
