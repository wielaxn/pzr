//! Reading the meshes of a character's look from the install at run time: the model file and the texture a [`LookMesh`] names. The files are game
//! data and are never copied into the repository. spec: render.models.assembly.001 MA4, MA5, MA7.

use std::path::Path;

use pz_skeleton::Mat4;

use super::body_model::{BodyModel, BodySex, ModelVertex};
use super::load::{read_model_at, read_texture_at, skinned_model, vertex_without_bones};
use super::look::{LookMesh, MeshCarrier};

const MODELS_FOLDER: &str = "media/models_X";
const TEXTURES_FOLDER: &str = "media/textures";
/// The folder prefix some items write in front of the model name, and the prefix of a model of the base game's own folder; both name the same
/// folder as the bare name does.
const MODELS_FOLDER_PREFIXES: [&str; 2] = ["media/models_x/", "x:"];
const MODEL_EXTENSION: &str = ".x";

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
	let file = read_model_at(install, &path)?;
	match &mesh.carrier {
		MeshCarrier::Skinned => skinned_model(sex, file, texture, &path),
		MeshCarrier::Bone(bone) => {
			let first =
				file.meshes.into_iter().next().ok_or_else(|| format!("{path} has no mesh"))?;
			Ok(carried_model(sex, &first, texture, bone))
		}
	}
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
