//! The looks the 3D pass tests draw: the ones the client dresses (written by its `clothed_player` test with `PZR_LOOK_DUMP` as
//! `look_<outfit>.txt`, one mesh a line, and `look_<outfit>.rgba`, the 256 by 256 body texture) and one made of stock files alone.
#![allow(dead_code)] // each test file uses some of the helpers

use std::path::Path;
use std::sync::Arc;

use pz_assets::RgbaImage;
use pz_render_shared::character_model::{CharacterLook, LookMesh, MeshCarrier};

fn parse_carrier(text: &str) -> MeshCarrier {
	match text.strip_prefix("Bone(\"").and_then(|rest| rest.strip_suffix("\")")) {
		Some(bone) => MeshCarrier::Bone(bone.to_owned()),
		None => MeshCarrier::Skinned,
	}
}

fn parse_mesh_line(line: &str) -> LookMesh {
	let fields: Vec<&str> = line.split('|').collect();
	let tint: Vec<f32> = fields[2].split(' ').map(|v| v.parse().unwrap()).collect();
	LookMesh {
		model: fields[0].to_owned(),
		texture: Some(fields[1].to_owned()).filter(|name| !name.is_empty()),
		tint: [tint[0], tint[1], tint[2]],
		hue: fields[3].parse().unwrap(),
		carrier: parse_carrier(fields[4]),
		cut: None,
	}
}

/// The looks of the folder: each `look_<outfit>.txt` with its `.rgba` body texture (256 by 256).
pub fn looks_of_folder(folder: &Path) -> Vec<(String, CharacterLook)> {
	let mut looks = Vec::new();
	let Ok(entries) = std::fs::read_dir(folder) else {
		return looks;
	};
	for entry in entries.flatten() {
		let path = entry.path();
		let name = path.file_stem().unwrap().to_string_lossy().into_owned();
		let Some(outfit) = name.strip_prefix("look_") else {
			continue;
		};
		if path.extension().is_none_or(|e| e != "txt") {
			continue;
		}
		let Ok(pixels) = std::fs::read(path.with_extension("rgba")) else {
			continue;
		};
		let meshes = std::fs::read_to_string(&path)
			.unwrap()
			.lines()
			.filter(|line| !line.trim().is_empty())
			.map(parse_mesh_line)
			.collect();
		let texture = RgbaImage {
			width: 256,
			height: 256,
			pixels,
		};
		looks.push((
			outfit.to_owned(),
			CharacterLook {
				body_texture: Arc::new(texture),
				meshes,
			},
		));
	}
	looks.sort_by(|a, b| a.0.cmp(&b.0));
	looks
}

/// The colour of the hair and the beard of the look made here.
const RED_HAIR: [f32; 3] = [0.6, 0.2, 0.12];

/// A look made of stock files alone: a jacket, a cap, glasses, a beard and hair, on the plain skin.
pub fn built_in_look(install: &Path) -> (String, CharacterLook) {
	let skin = std::fs::read(install.join("media/textures/Body/MaleBody01.png")).unwrap();
	let mesh = |model: &str, texture: &str, tint: [f32; 3], carrier| LookMesh {
		model: model.to_owned(),
		texture: Some(texture.to_owned()),
		tint,
		hue: 0.0,
		carrier,
		cut: None,
	};
	(
		"built_in".to_owned(),
		CharacterLook {
			body_texture: Arc::new(pz_assets::decode_png(&skin).unwrap()),
			meshes: vec![
				mesh(
					"skinned/clothes/bob_jacket",
					"clothes/jacket/jacket_white",
					[0.18, 0.25, 0.43],
					MeshCarrier::Skinned,
				),
				mesh(
					"static/clothes/m_baseballcap",
					"clothes/hat/baseballcap_fire",
					[1.0; 3],
					MeshCarrier::Bone("Bip01_Head".to_owned()),
				),
				mesh(
					"static/clothes/m_glasses_sun",
					"aviatorglasses",
					[1.0; 3],
					MeshCarrier::Bone("Bip01_Head".to_owned()),
				),
				mesh(
					"skinned/beards/bob_beard_chops",
					"F_Hair_White",
					RED_HAIR,
					MeshCarrier::Skinned,
				),
				mesh(
					"skinned/hair/m_hair_shorthat",
					"F_Hair_White",
					RED_HAIR,
					MeshCarrier::Skinned,
				),
			],
		},
	)
}
