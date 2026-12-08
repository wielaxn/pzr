//! Items in the hands through the whole 3D path (the model files, the placement on the prop bones, the pose, the pass), saved as pictures under
//! `.local/renders/held/` (spec held-items HI8, HI10; ledger `render.held.placement.001`). The body is bare, in the first instant of the idle clip of the item's stance;
//! each case is the item's model script (mesh, scale, attachment of its bone's name) and the body's attachment of that bone. Skipped, with a note, when the machine has
//! no Vulkan adapter or the install is not there.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;

use common::body_world::*;
use pz_render_shared::character_model::{
	AttachmentPoint, BodySex, CharacterLook, LookMesh, MeshCarrier, clip_start_pose, held_matrix,
};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::output::Picture;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::posed_body::PosedBody;

const FACING_TOWARD_VIEWER: f32 = std::f32::consts::FRAC_PI_4;
const CROP: (u32, u32, u32, u32) = (80, 80, 150, 30);
const PRIMARY: &str = "Bip01_Prop1";
const SECONDARY: &str = "Bip01_Prop2";
const NONE: Option<AttachmentPoint> = None;

fn point(
	offset: [f32; 3],
	rotate: [f32; 3],
) -> Option<AttachmentPoint> {
	Some(AttachmentPoint {
		offset,
		rotate,
		scale: 1.0,
	})
}

struct Case {
	name: &'static str,
	clip: &'static str,
	model: &'static str,
	texture: &'static str,
	bone: &'static str,
	scale: f32,
	item_attachment: Option<AttachmentPoint>,
}

fn cases() -> Vec<Case> {
	let bat = "weapons/2handed/baseballbat";
	let pistol_att = point([-0.0338, 0.0424, 0.0], [90.0008, 1.1964, -90.0396]);
	vec![
		Case { name: "bare", clip: "Bob/Bob_Idle", model: "", texture: "", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "bat_prop1_plain", clip: "Bob/Bob_IdleBat", model: bat, texture: "weapons/2handed/Baseballbat", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "bat_prop1_withprop2att", clip: "Bob/Bob_IdleBat", model: bat, texture: "weapons/2handed/Baseballbat", bone: PRIMARY, scale: 1.0, item_attachment: point([-0.0067, -0.0091, -0.0022], [0.0; 3]) },
		Case { name: "pistol_prop1_plain", clip: "Bob/Bob_IdleHandgun", model: "weapons/firearm/m9_pistol", texture: "weapons/firearm/M9_Pistol", bone: PRIMARY, scale: 0.85, item_attachment: NONE },
		Case { name: "pistol_prop1_withprop2att", clip: "Bob/Bob_IdleHandgun", model: "weapons/firearm/m9_pistol", texture: "weapons/firearm/M9_Pistol", bone: PRIMARY, scale: 0.85, item_attachment: pistol_att },
		Case { name: "rifle_prop1", clip: "Bob/Bob_IdleRifle", model: "weapons/firearm/msr788_rifle", texture: "weapons/firearm/MSR788_Rifle", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "torch_prop1", clip: "Bob/Bob_Idle", model: "flashlight", texture: "FlashLight", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "sledge_prop1", clip: "Bob/Bob_Idle2H_Heavy", model: "weapons/2handed/sledgehammer", texture: "weapons/2handed/SledgeHammer", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "hammer_prop1", clip: "Bob/Bob_Idle", model: "weapons/1handed/hammer", texture: "weapons/1handed/Hammer", bone: PRIMARY, scale: 1.0, item_attachment: NONE },
		Case { name: "apple_prop2_fbx", clip: "Bob/Bob_Idle", model: "worlditems/apple", texture: "WorldItems/Apple", bone: SECONDARY, scale: 0.4, item_attachment: point([0.0, 0.0379, -0.0303], [55.3538, -9.1287, 29.5304]) },
		Case { name: "apple_raw", clip: "Bob/Bob_Idle", model: "worlditems/apple", texture: "WorldItems/Apple", bone: SECONDARY, scale: 1.0, item_attachment: NONE },
		Case { name: "bat_raw", clip: "Bob/Bob_Idle", model: bat, texture: "weapons/2handed/Baseballbat", bone: SECONDARY, scale: 1.0, item_attachment: NONE },
		Case { name: "apple_prop2_noatt", clip: "Bob/Bob_Idle", model: "worlditems/apple", texture: "WorldItems/Apple", bone: SECONDARY, scale: 0.4, item_attachment: NONE },
		Case { name: "hammer_prop2_left", clip: "Bob/Bob_Idle", model: "weapons/1handed/hammer", texture: "weapons/1handed/Hammer", bone: SECONDARY, scale: 1.0, item_attachment: point([-0.0131, -0.0221, 0.0007], [0.0, -86.9102, 0.0]) },
	]
}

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
fn items_in_the_hands_at_the_viewer() {
	let Some(renderer) = renderer() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	if !install.join("media/models_X/Skinned/MaleBody.x").is_file() {
		return;
	}
	let skin = std::fs::read(install.join("media/textures/Body/MaleBody01.png")).unwrap();
	let skin = Arc::new(pz_assets::decode_png(&skin).unwrap());
	let out = pz_core::local_config::repo_root().join(".local/renders/held");
	std::fs::create_dir_all(&out).unwrap();
	let mut models = CharacterModels::at(install.clone());
	let cases = cases();
	let columns = 6u32;
	let rows = cases.len().div_ceil(columns as usize) as u32;
	let (cell_width, cell_height) = (CROP.0 + CROP.1, CROP.2 + CROP.3);
	let mut sheet = Picture {
		width: cell_width * columns,
		height: cell_height * rows,
		rgba: vec![255; (cell_width * columns * cell_height * rows * 4) as usize],
	};
	let body_attachment = |bone: &str| if bone == SECONDARY { point([-0.0032, 0.0, 0.0], [0.0; 3]) } else { point([0.0; 3], [0.0; 3]) };
	for (index, case) in cases.iter().enumerate() {
		let meshes = if case.model.is_empty() {
			Vec::new()
		} else {
			vec![LookMesh {
				model: case.model.to_owned(),
				texture: Some(case.texture.to_owned()),
				tint: [1.0; 3],
				hue: 0.0,
				carrier: MeshCarrier::PlacedOnBone {
					bone: case.bone.to_owned(),
					placement: held_matrix(case.scale, case.item_attachment, body_attachment(case.bone)).to_cols_array(),
				},
				cut: None,
			}]
		};
		let look = Arc::new(CharacterLook { body_texture: skin.clone(), meshes });
		let loaded = models.dressed(BodySex::Male, &look).expect("the body loads");
		for skipped in &loaded.skipped {
			eprintln!("{}: left out: {skipped}", case.name);
		}
		let pose = clip_start_pose(&install, case.clip).expect("the clip reads");
		let to_draw = BodyToDraw {
			meshes: loaded.meshes.clone(),
			rest: loaded.rest.clone(),
			placement: placement(FACING_TOWARD_VIEWER),
			footprint: loaded.footprint.clone(),
			own_tile: (10, 20, 0),
			shadow: None,
		};
		let posed = PosedBody::of(&to_draw, Some(&pose));
		let picture = draw(&renderer, &[background()], &[posed]);
		crop(&picture, &mut sheet, index as u32 % columns, index as u32 / columns);
		if let Some(held) = loaded.meshes.get(1) {
			eprintln!("{}: {} meshes drawn, held mesh bounds {:?}", case.name, loaded.meshes.len(), held.model.bounds());
		}
	}
	std::fs::write(out.join("held_sheet.png"), sheet.to_png().unwrap()).unwrap();
}


/// How the angles of an attachment are put together (the candidates of the experiment that fixes the rule of MF12 by picture).
#[derive(Clone, Copy, Debug)]
enum Turn {
	ZyxApplied,
	XyzApplied,
	ZyxInverse,
	XyzInverse,
}

fn turn_matrix(
	turn: Turn,
	rotate: [f32; 3],
) -> pz_render_shared::character_model::Mat4 {
	use pz_render_shared::character_model::Mat4;
	let [x, y, z] = rotate.map(f32::to_radians);
	let zyx = Mat4::from_rotation_z(z) * Mat4::from_rotation_y(y) * Mat4::from_rotation_x(x);
	let xyz = Mat4::from_rotation_x(x) * Mat4::from_rotation_y(y) * Mat4::from_rotation_z(z);
	match turn {
		Turn::ZyxApplied => zyx,
		Turn::XyzApplied => xyz,
		Turn::ZyxInverse => zyx.inverse(),
		Turn::XyzInverse => xyz.inverse(),
	}
}

struct Slot {
	name: &'static str,
	model: &'static str,
	texture: &'static str,
	bone: &'static str,
	offset: [f32; 3],
	rotate: [f32; 3],
}

#[test]
fn attached_items_with_the_candidate_rules_for_the_angles() {
	let Some(renderer) = renderer() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	if !install.join("media/models_X/Skinned/MaleBody.x").is_file() {
		return;
	}
	let skin = std::fs::read(install.join("media/textures/Body/MaleBody01.png")).unwrap();
	let skin = Arc::new(pz_assets::decode_png(&skin).unwrap());
	let out = pz_core::local_config::repo_root().join(".local/renders/held");
	std::fs::create_dir_all(&out).unwrap();
	let mut models = CharacterModels::at(install.clone());
	let slots = [
		Slot { name: "axe_back", model: "weapons/2handed/fireaxe", texture: "weapons/2handed/FireAxe", bone: "Bip01_Spine1", offset: [-0.13, -0.082, -0.236], rotate: [-175.0, 34.0, -100.0] },
		Slot { name: "belt_hammer", model: "weapons/1handed/hammer_forged_hand", texture: "weapons/1handed/Hammer_New", bone: "Bip01_Pelvis", offset: [-0.166, -0.111, -0.026], rotate: [156.0, 19.0, -87.0] },
		Slot { name: "rifle_back", model: "weapons/firearm/msr788_rifle", texture: "weapons/firearm/MSR788_Rifle", bone: "Bip01_BackPack", offset: [0.008, -0.102, 0.061], rotate: [-49.0, 11.0, 0.0] },
		Slot { name: "holster_right", model: "weapons/firearm/m9_pistol", texture: "weapons/firearm/M9_Pistol", bone: "Bip01_Pelvis", offset: [0.0975, -0.0935, -0.0065], rotate: [179.0, -2.0, 86.0] },
	];
	let turns = [Turn::ZyxApplied, Turn::XyzApplied, Turn::ZyxInverse, Turn::XyzInverse];
	let facings = [("toward", std::f32::consts::FRAC_PI_4), ("away", -3.0 * std::f32::consts::FRAC_PI_4)];
	let pose = clip_start_pose(&install, "Bob/Bob_Idle").expect("the clip reads");
	let (cell_width, cell_height) = (CROP.0 + CROP.1, CROP.2 + CROP.3);
	let columns = (turns.len() * facings.len()) as u32;
	let mut sheet = Picture {
		width: cell_width * columns,
		height: cell_height * slots.len() as u32,
		rgba: vec![255; (cell_width * columns * cell_height * slots.len() as u32 * 4) as usize],
	};
	for (row, slot) in slots.iter().enumerate() {
		for (turn_index, turn) in turns.iter().enumerate() {
			let placement = pz_render_shared::character_model::Mat4::from_translation(slot.offset.into()) * turn_matrix(*turn, slot.rotate);
			let meshes = vec![LookMesh {
				model: slot.model.to_owned(),
				texture: Some(slot.texture.to_owned()),
				tint: [1.0; 3],
				hue: 0.0,
				carrier: MeshCarrier::PlacedOnBone { bone: slot.bone.to_owned(), placement: placement.to_cols_array() },
				cut: None,
			}];
			let look = Arc::new(CharacterLook { body_texture: skin.clone(), meshes });
			let loaded = models.dressed(BodySex::Male, &look).expect("the body loads");
			for (facing_index, (_, angle)) in facings.iter().enumerate() {
				let to_draw = BodyToDraw {
					meshes: loaded.meshes.clone(),
					rest: loaded.rest.clone(),
					placement: common::body_world::placement(*angle),
					footprint: loaded.footprint.clone(),
					own_tile: (10, 20, 0),
					shadow: None,
				};
				let picture = draw(&renderer, &[background()], &[PosedBody::of(&to_draw, Some(&pose))]);
				crop(&picture, &mut sheet, (turn_index * facings.len() + facing_index) as u32, row as u32);
			}
		}
		eprintln!("row {row}: {} with the turns {turns:?}, each toward the viewer then away", slot.name);
	}
	std::fs::write(out.join("attached_turns.png"), sheet.to_png().unwrap()).unwrap();
}
