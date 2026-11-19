//! The stock male body through the 3D pass: pictures at the eight facings saved under `.local/renders/body3d/`, and the numbers they give.
//! Skipped, with a note, when the machine has no Vulkan adapter or the install is not there.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use common::body_world::*;
use pz_render_shared::character_model::{
	BodySex, bind_pose_palette, clip_start_palette, load_body_model,
};
use std::sync::Arc;

#[test]
fn the_stock_body_in_its_bind_pose_at_the_eight_facings() {
	let Some(renderer) = renderer() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	let Ok(model) = load_body_model(&install, BodySex::Male) else {
		return;
	};
	let model = Arc::new(model);
	let out = pz_core::local_config::repo_root().join(".local/renders/body3d");
	std::fs::create_dir_all(&out).unwrap();
	for (index, name) in
		["east", "south_east", "south", "south_west", "west", "north_west", "north", "north_east"]
			.iter()
			.enumerate()
	{
		let angle = index as f32 * std::f32::consts::FRAC_PI_4;
		let body = posed(&model, bind_pose_palette(&model), placement(angle));
		let picture = draw(&renderer, &[background()], &[body]);
		std::fs::write(out.join(format!("bind_{name}.png")), picture.to_png().unwrap()).unwrap();
		eprintln!("{name}: box {:?}", drawn_box(&picture, None));
	}
}

/// A character facing the viewer (south-east on the screen) has its right hand on the left of the picture, and its toes nearer the viewer than its heels.
#[test]
fn facing_the_viewer_the_right_hand_is_on_the_left_of_the_picture_and_the_toes_are_in_front() {
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	let Ok(model) = load_body_model(&install, BodySex::Male) else {
		return;
	};
	let facing_the_viewer = placement(std::f32::consts::FRAC_PI_4);
	let mean_of = |bone: &str| {
		let index = model.bone_names.iter().position(|b| b == bone).unwrap();
		let points: Vec<_> = model
			.vertices
			.iter()
			.filter(|v| (0..4).any(|k| v.bones[k] as usize == index && v.weights[k] > 0.5))
			.map(|v| facing_the_viewer.project(v.position, 0))
			.collect();
		let n = points.len() as f32;
		(points.iter().map(|p| p.x).sum::<f32>() / n, points.iter().map(|p| p.key).sum::<f32>() / n)
	};
	assert!(mean_of("Bip01_R_Hand").0 < mean_of("Bip01_L_Hand").0 - 20.0);
	let foot = model.bone_names.iter().position(|b| b == "Bip01_R_Foot").unwrap();
	let keys: Vec<f32> = model
		.vertices
		.iter()
		.filter(|v| (0..4).any(|k| v.bones[k] as usize == foot && v.weights[k] > 0.5))
		.map(|v| facing_the_viewer.project(v.position, 0).key)
		.collect();
	let toe_key = keys.iter().cloned().fold(f32::MIN, f32::max);
	let heel_key = keys.iter().cloned().fold(f32::MAX, f32::min);
	assert!(toe_key - heel_key > 0.1, "the foot reaches toward the viewer: {heel_key}..{toe_key}");
}

/// The standing body (the first instant of the stock idle clip) at the eight facings against `check_charfaces.py` on run `char-g1` (the stock's
/// idle pose: the body's box is 42 pixels wide and 102 to 114 rows tall, rows -114 to -5 above the feet row): the same pose through the same
/// pass, so the box compares the size and the feet row, not the pose of the arms.
#[test]
fn the_standing_body_has_the_stock_size_and_stands_on_the_feet_row() {
	let Some(renderer) = renderer() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	let Ok(model) = load_body_model(&install, BodySex::Male) else {
		return;
	};
	let Ok(standing) = clip_start_palette(&install, &model, "Bob/Bob_Idle") else {
		return;
	};
	let model = Arc::new(model);
	let out = pz_core::local_config::repo_root().join(".local/renders/body3d");
	std::fs::create_dir_all(&out).unwrap();
	let mut tallest = 0;
	for (index, name) in
		["east", "south_east", "south", "south_west", "west", "north_west", "north", "north_east"]
			.iter()
			.enumerate()
	{
		let angle = index as f32 * std::f32::consts::FRAC_PI_4;
		let body = posed(&model, standing.clone(), placement(angle));
		let picture = draw(&renderer, &[background()], &[body]);
		std::fs::write(out.join(format!("idle_{name}.png")), picture.to_png().unwrap()).unwrap();
		let (left, top, right, bottom) = drawn_box(&picture, None).expect("the body is drawn");
		let (x0, x1) = (left as i32 - FEET_PIXEL.0 as i32, right as i32 - FEET_PIXEL.0 as i32);
		let (y0, y1) = (top as i32 - FEET_PIXEL.1 as i32, bottom as i32 - FEET_PIXEL.1 as i32);
		eprintln!("{name}: x {x0}..{x1}  rows {y0}..{y1}");
		tallest = tallest.max(-y0);
		assert!(
			(-118..=-95).contains(&y0),
			"{name}: the top is {y0} rows from the feet row (stock -102 to -114)"
		);
		assert!(y1 <= 12, "{name}: the bottom is {y1} rows from the feet row");
	}
	assert!(tallest >= 108, "the tallest facing reaches {tallest} rows (stock 113 to 114)");
}
