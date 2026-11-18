//! The look of a zombie: the outfit dressed on a zombie skin, with the body texture composed from them (spec `render/models-materials.md` MM1,
//! `render/models-assembly.md` MA17). The install is read at run time; without one the test does nothing. With `PZR_LOOK_DUMP` set it also writes
//! the look the way the `clothed_player` test does (`look_zombie_<outfit>.txt` and `.rgba`), for the 3D pass's tests and the offscreen tool to draw.

use pz_client::play::look_choice::LookChoice;
use pz_client::play::player_look::build_player_look;
use pz_client::play::zombie_look::build_zombie_look;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::compose::load_composer_pictures;
use pz_zombie_testbed::ZombieSkin;

const OUTFIT: &str = "Generic01";

fn install() -> Option<std::path::PathBuf> {
	pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())
		.filter(|path| path.join("media/textures/Body/M_ZedBody01_level1.png").is_file())
}

#[test]
fn a_zombie_is_the_outfit_on_a_zombie_skin() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let skin = ZombieSkin {
		index: 0,
		rot_stage: 1,
	};
	let zombie = build_zombie_look(&lua, &install, OUTFIT, false, &skin.texture_name(false))
		.expect("the zombie look builds");
	assert_eq!(zombie.assembly.skin_texture, "M_ZedBody01_level1");
	let person = build_player_look(&lua, &install, &LookChoice::in_outfit(OUTFIT))
		.expect("the person look builds");
	// the same clothes on another skin: the same meshes, a different body texture
	assert_eq!(zombie.assembly.meshes.len(), person.assembly.meshes.len());
	assert_ne!(zombie.look.body_texture.pixels, person.look.body_texture.pixels);
	let texture = &zombie.look.body_texture;
	assert_eq!((texture.width, texture.height), (256, 256));
	// the zombie skin shows where the clothes leave it bare: the texture is not the plain skin file either
	let plain = load_composer_pictures(&install)
		.and_then(|pictures| pictures.read_texture("media/textures/Body/M_ZedBody01_level1.png"))
		.expect("the skin file")
		.to_rgba8();
	assert_ne!(texture.pixels, plain.pixels);
	if let Ok(folder) = std::env::var("PZR_LOOK_DUMP") {
		dump(&folder, OUTFIT, &zombie.look);
	}
}

#[test]
fn a_female_zombie_wears_a_female_zombie_skin() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let skin = ZombieSkin {
		index: 3,
		rot_stage: 3,
	};
	let look = build_zombie_look(&lua, &install, OUTFIT, true, &skin.texture_name(true))
		.expect("the zombie look builds");
	assert_eq!(look.assembly.skin_texture, "F_ZedBody04_level3");
}

/// The meshes the renderer is told to draw, one line each, and the body texture as raw 256 by 256 RGBA bytes.
fn dump(
	folder: &str,
	outfit: &str,
	look: &pz_render_shared::character_model::CharacterLook,
) {
	let lines: Vec<String> = look
		.meshes
		.iter()
		.map(|mesh| {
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
		})
		.collect();
	let folder = std::path::Path::new(folder);
	std::fs::create_dir_all(folder).expect("the folder");
	std::fs::write(folder.join(format!("look_zombie_{outfit}.txt")), lines.join("\n"))
		.expect("meshes");
	std::fs::write(folder.join(format!("look_zombie_{outfit}.rgba")), &look.body_texture.pixels)
		.expect("texture");
}
