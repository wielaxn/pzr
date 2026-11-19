//! The 3D pass with several meshes on one character: the garments, hair and beard drawn with the body (`spec/render/models-assembly.md` MA8,
//! `models-scene.md` MS6, MS9, `models-materials.md` MM12, MM14), on invented strips so the numbers are exact. Skipped, with a note, when the
//! machine has no Vulkan adapter.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

use common::body_world::*;
use pz_render_shared::character_model::compose::hue_shift::hue_shift;
use pz_render_shared::character_model::{BodyModel, PosedMesh, SkinPalette};
use pz_render_shared::world::DrawPass;

const BLUE: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
/// The rows above the feet where a pixel of the strip is looked at, and the column of the body's axis facing the viewer.
const ROW_ABOVE_FEET: u32 = 60;
const ROWS: [u32; 5] = [8, 30, 60, 90, 110];

fn rgb(colour: [u8; 4]) -> [u8; 3] {
	[colour[0], colour[1], colour[2]]
}

fn mesh(
	model: &Arc<BodyModel>,
	tint: [f32; 3],
	hue: f32,
) -> PosedMesh {
	PosedMesh {
		model: model.clone(),
		palette: Arc::new(SkinPalette::identity(2)),
		tint,
		hue,
	}
}

fn untinted(model: &Arc<BodyModel>) -> PosedMesh {
	mesh(model, [1.0; 3], 0.0)
}

/// The colour at the strip's middle when the meshes are drawn in the order given, facing the viewer.
fn middle(
	renderer: &pz_render_vanilla::TileRenderer,
	meshes: Vec<PosedMesh>,
) -> [u8; 3] {
	let picture = draw(renderer, &[background()], &[posed_meshes(meshes, placement(FRAC_PI_4))]);
	pixel(&picture, FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32 - ROW_ABOVE_FEET)
}

/// Two meshes of the same shape at the same place: the one drawn first stays on top where the depths are equal (`Less`), so the order of the list
/// is the order of the drawing; each shows its own texture.
#[test]
fn the_meshes_are_drawn_in_list_order_each_with_its_own_texture() {
	let Some(renderer) = renderer() else {
		return;
	};
	let (body, jacket) = (strip(BLUE), strip(GREEN));
	assert_eq!(middle(&renderer, vec![untinted(&body), untinted(&jacket)]), rgb(BLUE));
	assert_eq!(middle(&renderer, vec![untinted(&jacket), untinted(&body)]), rgb(GREEN));
}

/// A mesh drawn after another that lies behind it does not show where it is farther, and one in front of it does, in either order.
#[test]
fn a_nearer_mesh_covers_a_farther_one_in_either_order() {
	let Some(renderer) = renderer() else {
		return;
	};
	let (body, jacket) = (strip(BLUE), strip(GREEN));
	let mut forward = SkinPalette::identity(2);
	// the front of the character faces the viewer; a shift along the mesh's -z is toward the front (`FRONT_OF_MESH`)
	for matrix in &mut forward.matrices {
		matrix[14] = -0.1;
	}
	let in_front = |model: &Arc<BodyModel>| PosedMesh {
		palette: Arc::new(forward.clone()),
		..untinted(model)
	};
	assert_eq!(middle(&renderer, vec![untinted(&body), in_front(&jacket)]), rgb(GREEN));
	assert_eq!(middle(&renderer, vec![in_front(&jacket), untinted(&body)]), rgb(GREEN));
}

/// The texture is multiplied by the mesh's tint, mesh by mesh: the same texture in two tints gives two colours (models-materials MM14).
#[test]
fn each_mesh_is_multiplied_by_its_own_tint() {
	let Some(renderer) = renderer() else {
		return;
	};
	let white = strip([200, 100, 50, 255]);
	let tinted = |tint| middle(&renderer, vec![mesh(&white, tint, 0.0)]);
	assert_eq!(tinted([1.0; 3]), [200, 100, 50]);
	let half = tinted([0.5, 1.0, 0.0]);
	assert!((i32::from(half[0]) - 100).abs() <= 1 && half[1] == 100 && half[2] == 0, "{half:?}");
	// a tint also keeps a second mesh with another tint apart: the second is behind the first and does not show
	let other = strip([200, 100, 50, 255]);
	let two = middle(
		&renderer,
		vec![mesh(&white, [0.0, 1.0, 1.0], 0.0), mesh(&other, [1.0, 0.0, 0.0], 0.0)],
	);
	assert_eq!(two[0], 0);
}

/// The hue shift of the shader is the hue shift of the CPU composer (both are the install's `hueShift`), on colours that are not grey.
#[test]
fn the_shaders_hue_shift_is_the_composers() {
	let Some(renderer) = renderer() else {
		return;
	};
	for colour in [[200u8, 100, 50], [30, 160, 220], [250, 250, 20], [90, 60, 140]] {
		for amount in [0.125_f32, -0.3, 0.5, 0.9] {
			let texture = [colour[0], colour[1], colour[2], 255];
			let model = strip(texture);
			let drawn = middle(&renderer, vec![mesh(&model, [1.0; 3], amount)]);
			let want = hue_shift(
				[colour[0] as f32 / 255.0, colour[1] as f32 / 255.0, colour[2] as f32 / 255.0],
				amount,
			);
			for channel in 0..3 {
				let want = (want[channel].clamp(0.0, 1.0) * 255.0).round() as i32;
				assert!(
					(i32::from(drawn[channel]) - want).abs() <= 2,
					"colour {colour:?} hue {amount}: drawn {drawn:?}, want {want} in channel {channel}"
				);
			}
		}
	}
	// no hue shift leaves the texture alone
	assert_eq!(
		middle(&renderer, vec![mesh(&strip([10, 20, 30, 255]), [1.0; 3], 0.0)]),
		[10, 20, 30]
	);
}

/// The column of the strip's axis and whether a mesh's pixel shows over a wall piece whose key is `rel` from the feet's, row by row.
fn mesh_wins(
	renderer: &pz_render_vanilla::TileRenderer,
	meshes: Vec<PosedMesh>,
	rel: f64,
) -> Vec<bool> {
	let wall =
		piece(RED, rel, (90.0, f64::from(FEET_PIXEL.1) - 130.0, 60, 130), DrawPass::Ordinary);
	let picture = draw(renderer, &[background(), wall], &[posed_meshes(meshes, placement(0.0))]);
	ROWS.iter()
		.map(|&rows| pixel(&picture, FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32 - rows) != rgb(RED))
		.collect()
}

/// Hair, clothes and body share one depth rule: a garment of the shape of the body wins over a wall piece at exactly the rows the body does,
/// for walls behind, beside and in front of the feet (models-scene MS6, MS7).
#[test]
fn a_garment_meets_walls_as_the_body_does() {
	let Some(renderer) = renderer() else {
		return;
	};
	let (body, garment, hair) = (strip(BLUE), strip(GREEN), strip([90, 60, 20, 255]));
	for rel in [-2.8, -1.4, -0.5, 0.0, 0.3, 0.8, 1.4, 2.0] {
		let alone = mesh_wins(&renderer, vec![untinted(&body)], rel);
		assert_eq!(alone, mesh_wins(&renderer, vec![untinted(&garment)], rel), "rel {rel}");
		assert_eq!(alone, mesh_wins(&renderer, vec![untinted(&hair)], rel), "rel {rel}");
		let together =
			mesh_wins(&renderer, vec![untinted(&body), untinted(&garment), untinted(&hair)], rel);
		assert_eq!(alone, together, "rel {rel}");
	}
}

/// A mesh carried by a bone is one bone in the bone's own space: the palette that moves the bone moves the mesh (models-assembly MA9).
#[test]
fn a_mesh_carried_by_a_bone_follows_the_bones_matrix() {
	let Some(renderer) = renderer() else {
		return;
	};
	let carried = Arc::new(BodyModel {
		bone_names: vec!["Bip01_Head".to_owned()],
		bone_offsets: vec![SkinPalette::identity(1).matrices[0]],
		..(*strip(GREEN)).clone()
	});
	// every vertex of the strip is on bone 0 of the carried model
	let mut vertices = carried.vertices.clone();
	for vertex in &mut vertices {
		vertex.bones = [0; 4];
	}
	let carried = Arc::new(BodyModel {
		vertices,
		..(*carried).clone()
	});
	let drawn_box_of = |shift: f32| {
		let mut palette = SkinPalette::identity(1);
		palette.matrices[0][13] = shift;
		let carried_mesh = PosedMesh {
			model: carried.clone(),
			palette: Arc::new(palette),
			tint: [1.0; 3],
			hue: 0.0,
		};
		let picture = draw(
			&renderer,
			&[background()],
			&[posed_meshes(vec![carried_mesh], placement(FRAC_PI_4))],
		);
		drawn_box(&picture, None).expect("the mesh is drawn")
	};
	let (_, top, _, bottom) = drawn_box_of(0.0);
	let (_, lowered_top, _, lowered_bottom) = drawn_box_of(-0.25);
	let body_unit_pixels = 117.57_f32;
	assert!(((lowered_top as f32 - top as f32) - 0.25 * body_unit_pixels).abs() <= 2.0);
	assert!(((lowered_bottom as f32 - bottom as f32) - 0.25 * body_unit_pixels).abs() <= 2.0);
}
