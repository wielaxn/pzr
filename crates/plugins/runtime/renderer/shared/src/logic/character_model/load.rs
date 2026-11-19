//! Reading the stock body from the install at run time (the files are game data and are never copied into the repository).

use std::path::Path;

use pz_assets::{RgbaImage, decode_png};
use pz_data_models::types::{Mesh, XFile};
use pz_data_models::x_text::read_model_file;
use pz_skeleton::Skeleton;

use super::body_model::{BodyModel, BodySex, ModelVertex};
use super::compose::install_files::find_file;

/// The model file of each body, below `media/models_X` (`models-assembly.md` MA1).
const MALE_MESH: &str = "media/models_X/Skinned/MaleBody.x";
const FEMALE_MESH: &str = "media/models_X/Skinned/FemaleBody.x";
/// The first skin texture of each body, below `media/textures/Body` (`models-materials.md` MM1: the plain skin, no body-hair letter).
const MALE_SKIN: &str = "media/textures/Body/MaleBody01.png";
const FEMALE_SKIN: &str = "media/textures/Body/FemaleBody01.png";

/// Reads the body mesh and its skin texture of `sex` from the install's `media` folder.
pub fn load_body_model(
	install: &Path,
	sex: BodySex,
) -> Result<BodyModel, String> {
	let (mesh_path, skin_path) = match sex {
		BodySex::Male => (MALE_MESH, MALE_SKIN),
		BodySex::Female => (FEMALE_MESH, FEMALE_SKIN),
	};
	let file = read_model_at(install, mesh_path)?;
	let texture = read_texture_at(install, skin_path)?;
	skinned_model(sex, file, texture, mesh_path)
}

/// The skeleton of the body file of `sex` at rest: the pose the body is drawn in until an animation gives another.
pub fn load_body_skeleton(
	install: &Path,
	sex: BodySex,
) -> Result<Skeleton, String> {
	let mesh_path = match sex {
		BodySex::Male => MALE_MESH,
		BodySex::Female => FEMALE_MESH,
	};
	read_model_at(install, mesh_path)?.skeleton().map_err(|e| format!("{mesh_path}: {e}"))
}

/// A model file below `install`, read in any letter case of its path.
pub(super) fn read_model_at(
	install: &Path,
	relative: &str,
) -> Result<XFile, String> {
	let bytes = read_install_file(install, relative)?;
	read_model_file(&bytes).map_err(|e| format!("{relative}: {e}"))
}

/// The first mesh of an FBX file below `install`, read in any letter case of its path: a vertex for each triangle corner (the file's normals and texture
/// coordinates belong to corners), with no transform of the scene's nodes.
pub(super) fn read_fbx_mesh_at(
	install: &Path,
	relative: &str,
) -> Result<Mesh, String> {
	let bytes = read_install_file(install, relative)?;
	let file = pz_data_models::fbx::read_fbx(&bytes).map_err(|e| format!("{relative}: {e}"))?;
	let first = file.meshes.into_iter().next().ok_or_else(|| format!("{relative} has no mesh"))?;
	Ok(mesh_of_corners(&first))
}

/// A mesh with one vertex for each triangle corner of an FBX mesh, carried into the scene by the transform of its node (models-formats MF9: the product of the
/// scene nodes above a mesh goes into its draw transform; it holds the file's unit and its turn from the file's up axis).
fn mesh_of_corners(fbx: &pz_data_models::fbx::FbxMesh) -> Mesh {
	let corners = fbx.indices.len();
	let to_scene = pz_skeleton::Mat4::from_cols_array(&fbx.geometry_to_world);
	let normal_matrix = to_scene.inverse().transpose();
	let place = |point: [f32; 3]| to_scene.transform_point3(point.into()).to_array();
	let turn = |normal: [f32; 3]| normal_matrix.transform_vector3(normal.into()).normalize_or_zero().to_array();
	Mesh {
		positions: fbx.indices.iter().map(|&index| place(fbx.positions[index as usize])).collect(),
		normals: if fbx.corner_normals.len() == corners { fbx.corner_normals.iter().map(|&n| turn(n)).collect() } else { Vec::new() },
		texture_coords: if fbx.corner_texture_coords.len() == corners {
			fbx.corner_texture_coords.clone()
		} else {
			Vec::new()
		},
		indices: (0..corners as u32).collect(),
		..Mesh::default()
	}
}

/// A picture below `install`, read in any letter case of its path.
pub(super) fn read_texture_at(
	install: &Path,
	relative: &str,
) -> Result<RgbaImage, String> {
	let bytes = read_install_file(install, relative)?;
	decode_png(&bytes).map_err(|e| format!("{relative}: {e}"))
}

fn read_install_file(
	install: &Path,
	relative: &str,
) -> Result<Vec<u8>, String> {
	let path = find_file(install, relative).ok_or_else(|| format!("no file {relative}"))?;
	std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// The first mesh of a model file, as a skinned model with `texture`: the four strongest bone influences of each vertex.
pub(super) fn skinned_model(
	sex: BodySex,
	file: XFile,
	texture: RgbaImage,
	name: &str,
) -> Result<BodyModel, String> {
	let mesh = file.meshes.into_iter().next().ok_or_else(|| format!("{name} has no mesh"))?;
	let skin = mesh.skin.as_ref().ok_or_else(|| format!("{name} is not skinned"))?;
	let influences = skin.limit_influences(mesh.positions.len());
	let vertices = (0..mesh.positions.len())
		.map(|i| ModelVertex {
			bones: influences.bones[i].map(u32::from),
			weights: influences.weights[i],
			..vertex_without_bones(&mesh, i)
		})
		.collect();
	Ok(BodyModel {
		sex,
		vertices,
		indices: mesh.indices.clone(),
		texture,
		bone_names: skin.bones.iter().map(|b| b.bone.clone()).collect(),
		bone_offsets: skin.bones.iter().map(|b| b.offset).collect(),
	})
}

/// The position, normal and texture coordinate of a vertex; the bones are the caller's.
pub(super) fn vertex_without_bones(
	mesh: &Mesh,
	index: usize,
) -> ModelVertex {
	ModelVertex {
		position: mesh.positions[index],
		normal: mesh.normals.get(index).copied().unwrap_or([0.0, 1.0, 0.0]),
		uv: mesh.texture_coords.get(index).copied().unwrap_or([0.0, 0.0]),
		bones: [0; 4],
		weights: [1.0, 0.0, 0.0, 0.0],
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The install the tests read, or `None` (the test then does nothing) when none is configured.
	fn install() -> Option<std::path::PathBuf> {
		pz_core::local_config::oracle_install().ok().filter(|path| path.join(MALE_MESH).is_file())
	}

	#[test]
	fn the_stock_male_body_is_a_skinned_mesh_one_unit_tall_with_28_bones() {
		let Some(install) = install() else {
			return;
		};
		let model = load_body_model(&install, BodySex::Male).expect("the male body loads");
		let (low, high) = model.bounds();
		// models-scene.md MS4: the stock male body spans y from -0.0009 to 0.9799.
		assert!(
			(low[1] + 0.0009).abs() < 0.001 && (high[1] - 0.9799).abs() < 0.001,
			"{low:?} {high:?}"
		);
		assert_eq!(model.bone_names.len(), 28);
		assert_eq!(model.vertices.len(), 617);
		assert_eq!(model.triangle_count(), 916);
		assert!(model.vertices.iter().all(|v| (v.weights.iter().sum::<f32>() - 1.0).abs() < 1e-4));
	}

	/// The vertices that one bone moves most (more than half the weight), by the bone's name.
	fn vertices_of_bone<'a>(
		model: &'a BodyModel,
		bone: &str,
	) -> Vec<&'a ModelVertex> {
		let index = model.bone_names.iter().position(|b| b == bone).expect("the body has the bone");
		let moved_by =
			|v: &&ModelVertex| (0..4).any(|k| v.bones[k] as usize == index && v.weights[k] > 0.5);
		model.vertices.iter().filter(moved_by).collect()
	}

	#[test]
	fn the_right_hand_is_on_mesh_minus_x_and_the_toes_reach_along_mesh_minus_z() {
		use crate::character_model::{FRONT_OF_MESH, RIGHT_OF_MESH};
		let Some(install) = install() else {
			return;
		};
		let model = load_body_model(&install, BodySex::Male).unwrap();
		let mean = |bone: &str, axis: usize| {
			let vertices = vertices_of_bone(&model, bone);
			vertices.iter().map(|v| v.position[axis]).sum::<f32>() / vertices.len() as f32
		};
		let right_side = mean("Bip01_R_Hand", 0) - mean("Bip01_L_Hand", 0);
		assert!(
			right_side * RIGHT_OF_MESH > 0.5,
			"right hand minus left hand along x: {right_side}"
		);
		// the foot reaches from the heel, in line with the calf, forward to the toes: the front is the side the foot reaches farther to
		let calf = mean("Bip01_R_Calf", 2);
		let foot = vertices_of_bone(&model, "Bip01_R_Foot");
		let forward_reach =
			foot.iter().map(|v| (v.position[2] - calf) * FRONT_OF_MESH).fold(f32::MIN, f32::max);
		let backward_reach =
			foot.iter().map(|v| (calf - v.position[2]) * FRONT_OF_MESH).fold(f32::MIN, f32::max);
		assert!(
			forward_reach > backward_reach,
			"toes {forward_reach} against heel {backward_reach}"
		);
	}

	#[test]
	fn the_stock_female_body_spans_the_stated_height() {
		let Some(install) = install() else {
			return;
		};
		let model = load_body_model(&install, BodySex::Female).expect("the female body loads");
		let (low, high) = model.bounds();
		// models-scene.md MS4: the female body spans y from 0.0003 to 0.9682.
		assert!(
			(low[1] - 0.0003).abs() < 0.001 && (high[1] - 0.9682).abs() < 0.001,
			"{low:?} {high:?}"
		);
	}
}
