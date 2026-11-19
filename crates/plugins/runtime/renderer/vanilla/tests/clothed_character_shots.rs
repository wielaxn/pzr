//! A clothed character through the whole 3D path (the looks' files, the meshes, the pose, the pass), saved as pictures at four facings under
//! `.local/renders/clothed/`, and the list of meshes that were drawn written next to them. The looks are the ones the client dresses when the
//! folder named by `PZR_LOOK_DIR` holds them (`look_<outfit>.txt` and `look_<outfit>.rgba`, written by the client's `clothed_player` test with
//! `PZR_LOOK_DUMP`); otherwise one built here of stock files. Skipped, with a note, when the machine has no Vulkan adapter or the install is not there.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use common::body_world::*;
use common::look_files::{built_in_look, looks_of_folder};
use pz_render_shared::character_model::{BodySex, clip_start_pose};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::output::Picture;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::posed_body::PosedBody;

/// The four facings of the sheet, in eighths of a turn from east towards south: toward the viewer, south, east, and away from the viewer.
const FACINGS: [(&str, f32); 4] = [
	("toward_viewer", std::f32::consts::FRAC_PI_4),
	("south", std::f32::consts::FRAC_PI_2),
	("east", 0.0),
	("away", -3.0 * std::f32::consts::FRAC_PI_4),
];
/// The crop of each facing around the feet: pixels left and right of the feet column, above and below the feet row.
const CROP: (u32, u32, u32, u32) = (70, 70, 150, 24);
/// The clip whose first instant stands for the standing pose.
const STANDING_CLIP: &str = "Bob/Bob_Idle";

fn crop(
	picture: &Picture,
	into: &mut Picture,
	column: u32,
	row: u32,
) {
	let (left, right, above, below) = CROP;
	let (x0, y0) = (FEET_PIXEL.0 as u32 - left, FEET_PIXEL.1 as u32 - above);
	let (width, height) = (left + right, above + below);
	for y in 0..height {
		for x in 0..width {
			let from = (((y0 + y) * picture.width + x0 + x) * 4) as usize;
			let to = (((row * height + y) * into.width + column * width + x) * 4) as usize;
			into.rgba[to..to + 4].copy_from_slice(&picture.rgba[from..from + 4]);
		}
	}
}

#[test]
fn the_clothed_character_at_four_facings() {
	let Some(renderer) = renderer() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	if !install.join("media/models_X/Skinned/MaleBody.x").is_file() {
		return;
	}
	let mut looks = std::env::var("PZR_LOOK_DIR")
		.map(|folder| looks_of_folder(&PathBuf::from(folder)))
		.unwrap_or_default();
	if looks.is_empty() {
		looks.push(built_in_look(&install));
	}
	let pose = clip_start_pose(&install, STANDING_CLIP).expect("the standing clip reads");
	let out = pz_core::local_config::repo_root().join(".local/renders/clothed");
	std::fs::create_dir_all(&out).unwrap();
	let mut models = CharacterModels::at(install);
	let (left, right, above, below) = CROP;
	let (cell_width, cell_height) = (left + right, above + below);
	let mut sheet = Picture {
		width: cell_width * FACINGS.len() as u32,
		height: cell_height * looks.len() as u32,
		rgba: vec![
			255;
			(cell_width * FACINGS.len() as u32 * cell_height * looks.len() as u32 * 4)
				as usize
		],
	};
	let mut drawn_lines = Vec::new();
	for (row, (outfit, look)) in looks.iter().enumerate() {
		let look = Arc::new(look.clone());
		let loaded = models.dressed(BodySex::Male, &look).expect("the body loads");
		assert!(loaded.skipped.is_empty(), "{outfit}: left out {:?}", loaded.skipped);
		assert_eq!(
			loaded.meshes.len(),
			look.meshes.len() + 1,
			"{outfit}: every mesh of the look is drawn"
		);
		drawn_lines
			.push(format!("{outfit}: {} meshes drawn (the body first)", loaded.meshes.len()));
		for (mesh, wanted) in loaded.meshes.iter().skip(1).zip(&look.meshes) {
			drawn_lines.push(format!(
				"  {} | texture {}x{} | tint {:?} | {:?} | {} vertices",
				wanted.model,
				mesh.model.texture.width,
				mesh.model.texture.height,
				mesh.tint,
				wanted.carrier,
				mesh.model.vertices.len()
			));
		}
		for (column, (_, angle)) in FACINGS.iter().enumerate() {
			let to_draw = BodyToDraw {
				meshes: loaded.meshes.clone(),
				rest: loaded.rest.clone(),
				placement: placement(*angle),
				footprint: loaded.footprint.clone(),
				own_tile: (10, 20, 0),
				shadow: None,
			};
			let posed = PosedBody::of(&to_draw, Some(&pose));
			let picture = draw(&renderer, &[background()], &[posed]);
			let covered = drawn_box(&picture, None).expect("the character is drawn");
			assert!(covered.3 - covered.1 > 80, "{outfit}: the character is tall: {covered:?}");
			crop(&picture, &mut sheet, column as u32, row as u32);
		}
	}
	std::fs::write(out.join("clothed_sheet.png"), sheet.to_png().unwrap()).unwrap();
	std::fs::write(out.join("clothed_meshes.txt"), drawn_lines.join("\n")).unwrap();
	eprintln!("{}", drawn_lines.join("\n"));
}
