//! The stock bodies and the meshes of a look, read from the install the first time a picture draws them.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::character_model::{
	BindPose, BodyFootprint, BodyModel, BodySex, CharacterLook, DressedMesh, LookMesh,
	bind_pose_of, body_footprint, load_body_model, load_body_skeleton, load_look_mesh,
};
use crate::character_model::compose::{PartMasks, cut_texture};
use crate::types::body_to_draw::BodyToDraw;

/// The shadow picture under a character, in the install's `media` folder.
const SHADOW_PICTURE: &str = "media/textures/NewShadow.png";

/// A character ready to be placed: its meshes in drawing order, its skeleton at rest, and the footprint that stands for it in the picture's map.
#[derive(Clone)]
pub struct LoadedBody {
	/// The body mesh first, then the garments, beard and hair that could be read, in the order the look lists them.
	pub meshes: Arc<[DressedMesh]>,
	pub rest: Arc<BindPose>,
	pub footprint: BodyFootprint,
	/// Why each mesh of the look that could not be read was left out (the character shows what it has, `models-assembly.md` MA5).
	pub skipped: Vec<String>,
}

/// The plain body of a sex: model, skeleton and footprint.
#[derive(Clone)]
struct PlainBody {
	model: Arc<BodyModel>,
	rest: Arc<BindPose>,
	footprint: BodyFootprint,
}

/// The bodies of the install, by sex, and the meshes of the look the host last handed over. A body that cannot be read is remembered as failed, so
/// the files are not tried again every picture.
pub struct CharacterModels {
	install: PathBuf,
	bodies: HashMap<BodySex, Result<PlainBody, String>>,
	/// The ground shadow's picture, read the first time a body is drawn; `Some(None)` when the install has none (no shadow is drawn).
	shadow_picture: Option<Option<Arc<pz_assets::RgbaImage>>>,
	/// The meshes read so far, by what the file read depends on (model, texture, carrier): a look made again for an item taken in the hand or a coat put on shares
	/// the garments, hair and items it had, so their files are read and their models uploaded to the card once.
	read_meshes: HashMap<String, Arc<BodyModel>>,
	/// The mask pictures that cut the textures of meshes, read when first needed.
	part_masks: PartMasks,
	/// The look last dressed, kept while the host hands the same one, so its models are read and uploaded once.
	dressed: Option<(Arc<CharacterLook>, LoadedBody)>,
	/// The host draws the body itself when it shows a picture (moving, so the body keeps pace with the camera of the pass): the pictures leave
	/// it out, and the body of the last picture is kept in [`CharacterModels::template`] for the host to draw.
	pub left_to_the_host: bool,
	/// The body the last picture built, standing where that picture put it: its meshes, skeleton and footprint are what the host needs.
	pub template: Option<BodyToDraw>,
}

impl CharacterModels {
	/// Reads from the `media` folder of `install` when a body is first asked for.
	pub fn at(install: PathBuf) -> CharacterModels {
		CharacterModels {
			part_masks: PartMasks::at(&install),
			install,
			bodies: HashMap::new(),
			shadow_picture: None,
			read_meshes: HashMap::new(),
			dressed: None,
			left_to_the_host: false,
			template: None,
		}
	}

	/// The character of a sex in a look: the body with the look's texture and the look's meshes that can be read. `None` when the plain body cannot be
	/// read. A mesh that cannot be read is left out and named in [`LoadedBody::skipped`].
	pub fn dressed(
		&mut self,
		sex: BodySex,
		look: &Arc<CharacterLook>,
	) -> Option<LoadedBody> {
		if let Some((have, body)) = &self.dressed
			&& Arc::ptr_eq(have, look)
			&& body.meshes[0].model.sex == sex
		{
			return Some(body.clone());
		}
		let plain = self.plain(sex)?;
		let mut body_model = (*plain.model).clone();
		body_model.texture = (*look.body_texture).clone();
		let mut meshes = vec![DressedMesh::plain(Arc::new(body_model))];
		let mut skipped = Vec::new();
		for wanted in &look.meshes {
			// pzr:dev D125 a mesh whose model or texture cannot be read is left out with a warning and the others are still drawn
			match self.read_mesh(wanted, sex) {
				Ok(mesh) => meshes.push(mesh),
				Err(why) => {
					eprintln!("WARNING: a mesh of the character is left out: {why}");
					skipped.push(why);
				}
			}
		}
		let body = LoadedBody {
			meshes: meshes.into(),
			rest: plain.rest,
			footprint: plain.footprint,
			skipped,
		};
		self.dressed = Some((look.clone(), body.clone()));
		Some(body)
	}

	fn read_mesh(
		&mut self,
		wanted: &LookMesh,
		sex: BodySex,
	) -> Result<DressedMesh, String> {
		// the tint and hue are factors of the draw, not of the file
		let key = format!(
			"{sex:?}|{}|{:?}|{:?}|{:?}",
			wanted.model, wanted.texture, wanted.carrier, wanted.cut
		);
		let model = match self.read_meshes.get(&key) {
			Some(read) => read.clone(),
			None => {
				let mut loaded = load_look_mesh(&self.install, wanted, sex)?;
				if let Some(cut) = &wanted.cut {
					loaded.texture = cut_texture(&loaded.texture, cut, &mut self.part_masks);
				}
				let read = Arc::new(loaded);
				self.read_meshes.insert(key, read.clone());
				read
			}
		};
		Ok(DressedMesh {
			model,
			tint: wanted.tint,
			hue: wanted.hue,
		})
	}

	/// The plain body of a sex with its own skin texture and no other mesh, `None` when the install has no readable model (the picture then keeps
	/// the capsule).
	pub fn body(
		&mut self,
		sex: BodySex,
	) -> Option<LoadedBody> {
		let plain = self.plain(sex)?;
		Some(LoadedBody {
			meshes: Arc::from(vec![DressedMesh::plain(plain.model)]),
			rest: plain.rest,
			footprint: plain.footprint,
			skipped: Vec::new(),
		})
	}

	fn plain(
		&mut self,
		sex: BodySex,
	) -> Option<PlainBody> {
		let install = &self.install;
		self.bodies
			.entry(sex)
			.or_insert_with(|| {
				let model = load_body_model(install, sex)?;
				Ok(PlainBody {
					footprint: body_footprint(&model),
					rest: Arc::new(bind_pose_of(&model, load_body_skeleton(install, sex)?)),
					model: Arc::new(model),
				})
			})
			.as_ref()
			.ok()
			.cloned()
	}

	/// The picture of the ground shadow, read on first use; nothing when the install lacks it (told once on standard error).
	pub fn shadow_picture(&mut self) -> Option<Arc<pz_assets::RgbaImage>> {
		let install = &self.install;
		self.shadow_picture
			.get_or_insert_with(|| {
				let path = install.join(SHADOW_PICTURE);
				let decoded = std::fs::read(&path)
					.map_err(|why| why.to_string())
					.and_then(|bytes| pz_assets::decode_png(&bytes).map_err(|why| why.to_string()));
				match decoded {
					Ok(image) => Some(Arc::new(image)),
					Err(why) => {
						eprintln!("WARNING: no shadow picture {}: {why}", path.display());
						None
					}
				}
			})
			.clone()
	}

	/// Why a body could not be read, when it could not.
	pub fn failure(
		&self,
		sex: BodySex,
	) -> Option<&str> {
		self.bodies.get(&sex)?.as_ref().err().map(String::as_str)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::MeshCarrier;

	fn install() -> Option<PathBuf> {
		pz_core::local_config::oracle_install()
			.ok()
			.filter(|path| path.join("media/models_X/Skinned/MaleBody.x").is_file())
	}

	fn wanted(
		model: &str,
		texture: &str,
		tint: [f32; 3],
		carrier: MeshCarrier,
	) -> LookMesh {
		LookMesh {
			model: model.to_owned(),
			texture: Some(texture.to_owned()),
			tint,
			hue: 0.0,
			carrier,
			cut: None,
		}
	}

	fn look(meshes: Vec<LookMesh>) -> Arc<CharacterLook> {
		Arc::new(CharacterLook {
			body_texture: Arc::new(pz_assets::RgbaImage {
				width: 1,
				height: 1,
				pixels: vec![10, 20, 30, 255],
			}),
			meshes,
		})
	}

	/// The meshes drawn are the body and then the look's meshes, in the look's order, each with its own tint; a mesh whose file is missing is left
	/// out and named, and the others are still drawn (models-assembly MA5, MA8).
	#[test]
	fn the_meshes_drawn_are_the_looks_in_its_order_and_a_missing_one_is_left_out() {
		let Some(install) = install() else {
			return;
		};
		let mut models = CharacterModels::at(install);
		let hair_tint = [0.25, 0.17, 0.1];
		let look = look(vec![
			wanted(
				"skinned/clothes/bob_jacket",
				"clothes/jacket/jacket_white",
				[0.2; 3],
				MeshCarrier::Skinned,
			),
			wanted(
				"skinned/clothes/not_a_model",
				"clothes/jacket/jacket_white",
				[1.0; 3],
				MeshCarrier::Skinned,
			),
			wanted(
				"static/clothes/m_glasses_sun",
				"aviatorglasses",
				[1.0; 3],
				MeshCarrier::Bone("Bip01_Head".to_owned()),
			),
			wanted("skinned/hair/m_hair_short", "F_Hair_White", hair_tint, MeshCarrier::Skinned),
		]);
		let body = models.dressed(BodySex::Male, &look).expect("the body loads");
		assert_eq!(body.skipped.len(), 1, "{:?}", body.skipped);
		assert!(body.skipped[0].contains("not_a_model"));
		assert_eq!(body.meshes.len(), 4);
		assert_eq!(body.meshes[0].model.texture.pixels, vec![10, 20, 30, 255]);
		assert_eq!(body.meshes[0].tint, crate::character_model::NO_TINT);
		assert_eq!(body.meshes[1].tint, [0.2; 3]);
		assert_eq!(body.meshes[2].model.bone_names, ["Bip01_Head"]);
		assert_eq!(body.meshes[3].tint, hair_tint);
		// the same look is not read again
		let again = models.dressed(BodySex::Male, &look).expect("the same look");
		assert!(Arc::ptr_eq(&again.meshes, &body.meshes));
	}
}
