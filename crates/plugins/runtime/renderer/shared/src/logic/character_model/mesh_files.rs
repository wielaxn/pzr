//! Reading the meshes of a character's look from the install at run time: the model file and the texture a [`LookMesh`] names. The files are game
//! data and are never copied into the repository. spec: render.models.assembly.001 MA4, MA5, MA7.

use std::path::Path;

use pz_skeleton::Mat4;

use super::body_model::{BodyModel, BodySex, ModelVertex};
use super::compose::install_files::find_file;
use super::load::{read_fbx_mesh_at, read_model_at, read_texture_at, skinned_model, vertex_without_bones};
use super::look::{LookMesh, MeshCarrier};

const MODELS_FOLDER: &str = "media/models_X";
const TEXTURES_FOLDER: &str = "media/textures";
/// The folder prefix some items write in front of the model name, and the prefix of a model of the base game's own folder; both name the same
/// folder as the bare name does.
const MODELS_FOLDER_PREFIXES: [&str; 2] = ["media/models_x/", "x:"];
const MODEL_EXTENSION: &str = ".x";
const FBX_EXTENSION: &str = "fbx";

/// The path below the install of the model file a model name names: below `media/models_X`, with a leading folder or `x:` prefix and the
/// extension dropped from the name and the extension added to the path.
pub fn model_file_path(name: &str) -> String {
	let mut name = name.trim().replace('\\', "/").to_lowercase();
	for prefix in MODELS_FOLDER_PREFIXES {
		if let Some(rest) = name.strip_prefix(prefix) {
			name = rest.to_owned();
		}
	}
	let bare = name.strip_suffix(MODEL_EXTENSION).unwrap_or(&name);
	format!("{MODELS_FOLDER}/{bare}{MODEL_EXTENSION}")
}

/// The path below the install of a texture name.
pub fn texture_file_path(name: &str) -> String {
	format!("{TEXTURES_FOLDER}/{}.png", name.trim().replace('\\', "/"))
}

/// Reads the model and texture of a mesh. A mesh with no texture, a missing file or a file that is not the kind its carrier says is an error: the
/// character is then drawn without it (MA5).
pub fn load_look_mesh(
	install: &Path,
	mesh: &LookMesh,
	sex: BodySex,
) -> Result<BodyModel, String> {
	let path = model_file_path(&mesh.model);
	let texture_name = mesh.texture.as_deref().ok_or_else(|| format!("{path} has no texture"))?;
	let texture = read_texture_at(install, &texture_file_path(texture_name))?;
	match &mesh.carrier {
		MeshCarrier::Skinned => skinned_model(sex, read_model_at(install, &path)?, texture, &path),
		MeshCarrier::Bone(bone) => {
			let first = read_static_mesh(install, &path)?;
			Ok(carried_model(sex, &first, texture, bone))
		}
		MeshCarrier::PlacedOnBone {
			bone,
			placement,
		} => {
			let first = read_static_mesh(install, &path)?;
			let mut model = carried_model(sex, &first, texture, bone);
			place_vertices(&mut model, &Mat4::from_cols_array(placement));
			Ok(model)
		}
	}
}

/// The first mesh of a static model: the DirectX text file of the path, or else the FBX file of the same name (item models are either).
fn read_static_mesh(
	install: &Path,
	path: &str,
) -> Result<pz_data_models::types::Mesh, String> {
	if find_file(install, path).is_some() {
		let file = read_model_at(install, path)?;
		return file.meshes.into_iter().next().ok_or_else(|| format!("{path} has no mesh"));
	}
	let fbx_path = format!("{}.{FBX_EXTENSION}", path.strip_suffix(MODEL_EXTENSION).unwrap_or(path));
	read_fbx_mesh_at(install, &fbx_path)
}

/// A static mesh as a model of one bone: every vertex follows bone 0, which is the carrying bone, with no offset, so the mesh's points stay in
/// the bone's own space and the palette of that bone's pose carries them (models-assembly MA9).
pub fn carried_model(
	sex: BodySex,
	mesh: &pz_data_models::types::Mesh,
	texture: pz_assets::RgbaImage,
	bone: &str,
) -> BodyModel {
	let vertices: Vec<ModelVertex> =
		(0..mesh.positions.len()).map(|index| vertex_without_bones(mesh, index)).collect();
	BodyModel {
		sex,
		vertices,
		indices: mesh.indices.clone(),
		texture,
		bone_names: vec![bone.to_owned()],
		bone_offsets: vec![Mat4::IDENTITY.to_cols_array()],
	}
}

/// Moves every vertex of a carried model by `placement`: positions as points, normals by the matrix's rotation and scale (renormalised).
fn place_vertices(
	model: &mut BodyModel,
	placement: &Mat4,
) {
	let normal_matrix = placement.inverse().transpose();
	for vertex in &mut model.vertices {
		vertex.position = placement.transform_point3(vertex.position.into()).to_array();
		let normal = normal_matrix.transform_vector3(vertex.normal.into());
		vertex.normal = normal.normalize_or_zero().to_array();
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_model_name_in_any_of_the_forms_the_items_write_names_the_same_file() {
		let want = "media/models_X/skinned/clothes/bob_cap.x";
		assert_eq!(model_file_path("skinned/clothes/bob_cap"), want);
		assert_eq!(model_file_path("Skinned\\Clothes\\Bob_Cap"), want);
		assert_eq!(model_file_path("media/models_X/Skinned/Clothes/Bob_Cap.x"), want);
		assert_eq!(model_file_path("x:skinned/clothes/bob_cap"), want);
		assert_eq!(
			texture_file_path("Clothes\\Hat\\BaseballCapRed"),
			"media/textures/Clothes/Hat/BaseballCapRed.png"
		);
	}

	fn install() -> Option<std::path::PathBuf> {
		pz_core::local_config::oracle_install()
			.ok()
			.filter(|path| path.join("media/models_X/Skinned/MaleBody.x").is_file())
	}

	fn mesh(
		model: &str,
		texture: &str,
		carrier: MeshCarrier,
	) -> LookMesh {
		LookMesh {
			model: model.to_owned(),
			texture: Some(texture.to_owned()),
			tint: [1.0; 3],
			hue: 0.0,
			carrier,
			cut: None,
		}
	}

	#[test]
	fn a_skinned_garment_has_its_own_bones_and_a_static_one_is_one_bone_in_its_own_space() {
		let Some(install) = install() else {
			return;
		};
		let hair = mesh("skinned/hair/bob_hair_crewcut", "F_Hair_White", MeshCarrier::Skinned);
		let hair = load_look_mesh(&install, &hair, BodySex::Male).expect("the hair loads");
		assert!(!hair.bone_names.is_empty() && hair.vertices.len() > 10);
		let helmet = mesh(
			"static/clothes/m_baseballhelmet",
			"Clothes/Hat/BaseballCapRed",
			MeshCarrier::Bone("Bip01_Head".to_owned()),
		);
		let helmet = load_look_mesh(&install, &helmet, BodySex::Male).expect("the helmet loads");
		assert_eq!(helmet.bone_names, ["Bip01_Head"]);
		assert!(helmet.vertices.iter().all(|v| v.bones == [0; 4] && v.weights[0] == 1.0));
		// the mesh is authored near its bone, not up at the head of the body
		let (low, high) = helmet.bounds();
		assert!(low[1] > -0.3 && high[1] < 0.3, "{low:?} {high:?}");
	}

	#[test]
	fn a_placed_model_is_moved_by_its_matrix_and_an_fbx_model_is_carried_into_the_scene_by_its_node() {
		let Some(install) = install() else {
			return;
		};
		let placement = crate::character_model::held_matrix(2.0, None, None).to_cols_array();
		let placed = |model: &str, texture: &str| {
			let wanted = mesh(
				model,
				texture,
				MeshCarrier::PlacedOnBone {
					bone: "Bip01_Prop1".to_owned(),
					placement,
				},
			);
			load_look_mesh(&install, &wanted, BodySex::Male).expect("the model loads")
		};
		let bat = placed("weapons/2handed/baseballbat", "weapons/2handed/Baseballbat");
		assert_eq!(bat.bone_names, ["Bip01_Prop1"]);
		let (low, high) = bat.bounds();
		// the bat is 0.49 long as the file stores it; the placement doubles it
		assert!((high[1] - low[1] - 2.0 * 0.4931).abs() < 0.01, "{low:?} {high:?}");
		// the apple's FBX file is 6 units tall in its own axes (z up, in inches of a 91.44 cm unit); its node turns it upright and scales it to 0.167
		let apple = placed("worlditems/apple", "WorldItems/Apple");
		let (low, high) = apple.bounds();
		assert!((high[1] - low[1] - 2.0 * 0.167).abs() < 0.005, "{low:?} {high:?}");
		assert!(low[1] > -0.01, "the apple stands on its origin: {low:?}");
	}

	#[test]
	fn a_mesh_with_no_texture_or_a_missing_file_is_an_error() {
		let Some(install) = install() else {
			return;
		};
		let mut bare = mesh("skinned/hair/bob_hair_crewcut", "x", MeshCarrier::Skinned);
		bare.texture = None;
		assert!(load_look_mesh(&install, &bare, BodySex::Male).is_err());
		let missing = mesh("skinned/clothes/not_a_model", "F_Hair_White", MeshCarrier::Skinned);
		assert!(load_look_mesh(&install, &missing, BodySex::Male).is_err());
	}
}
