//! The meshes and textures of the models floor items show, read from the install on first use and kept.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_assets::{RgbaImage, decode_png};
use pz_data_models::fbx::read_fbx;
use pz_data_models::x_text::read_model_file;

use super::ItemLook;
use crate::models::Mesh;

const MEDIA_FOLDER: &str = "media";
const MESH_FOLDER: &str = "models_X";
const TEXTURE_FOLDER: &str = "textures";
const TEXTURE_EXTENSION: &str = "png";
/// The extensions a mesh file of the install has (the folder mixes cases).
const FBX_EXTENSIONS: [&str; 2] = ["fbx", "FBX"];
const X_EXTENSIONS: [&str; 2] = ["x", "X"];

// derived: a unit of a DirectX model (the format of the weapons and many tools) is a character's body height, which is 1.5 tiles
// (models-scene.md MS3, MS4).
const TILES_PER_X_MODEL_UNIT: f64 = 1.5;
// pzr:dev D571 the size, the way a model lies and the light on it are fitted to the stock pictures of `items-g2`, where the stock's own rules (FBX units, attachments, model light) are not specified
// fitted: how the DirectX meshes lie, from `items-g2` (IoU of the silhouettes over every signed axis choice and turns in steps of 30 degrees, then of
// 6): a pill bottle stands on its y axis (0.76); the axes and hammers, after the `world` attachment of their model, lie on the flat side of their x axis with
// the mesh's z axis east and its y axis south at a turn of -89 degrees (0.61 and 0.67; the right-handed choices reach 0.55; the fits ran on top of a turn
// of -83, and the heads of the axes and hammers on the pictures settle the half turn). The mirrored handedness is the DirectX one, which the loader of the
// stock converts.
const X_STANDING: Orientation = Orientation {
	axes: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
	turn_offset_degrees: -53.0,
};
const X_LYING: Orientation = Orientation {
	axes: [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
	turn_offset_degrees: -89.0,
};
// derived (checked on the axes of `items-g2`: the silhouettes of 1.2, 1.5 and 1.8 give 0.25, 0.31 and 0.27): the FBX meshes of the world items lie with z up
// and face as they are.
const FBX_ORIENTATION: Orientation = Orientation {
	axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
	turn_offset_degrees: 0.0,
};
// fitted: the shares of the light of the FBX models, from the flat tops and the rounded sides of the newspaper, calculator, pillow, bottle, book and apple of
// `items-g2` (mean luma error of a type within 10 of 255 at 0.5 and 0.18); the surface directions of the DirectX models do not predict their light (0.8 and 0.0
// leave the axes and hammers within 3), so they keep one share.
const FBX_LIGHT: ModelLight = ModelLight {
	own_share: 0.5,
	from_above_share: 0.18,
};
const X_LIGHT: ModelLight = ModelLight {
	own_share: 0.75,
	from_above_share: 0.0,
};
// fitted: a unit of an FBX mesh is this over the file's unit (centimetres per unit) tiles, from the paper, newspaper and marker pictures of `int-g3`
// (items-on-surfaces.md I2; the turn of each item fitted with it); the stock's conversion is not specified (R-fbxunits).
const FBX_TILES_TIMES_UNIT: f64 = 4.0;

/// The share of a texture colour a model keeps in the light of the day: its own share everywhere, and a share that grows with how much the surface
/// faces up (the light comes from above).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelLight {
	pub own_share: f32,
	pub from_above_share: f32,
}

/// How a mesh lies in the world: which of its axes is east, south and up (each row gives one world axis as a mix of the mesh's x, y and z), and the
/// degrees added to an item's turn, the heading of the mesh's own front when the item's turn is 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orientation {
	pub axes: [[f32; 3]; 3],
	pub turn_offset_degrees: f64,
}

/// A model ready to draw: its triangles with their texture coordinates, in the model's own axes, and its texture.
#[derive(Debug, Clone)]
pub struct ItemModel {
	pub mesh: Mesh,
	pub texture: RgbaImage,
	/// How many tiles a unit of the mesh is, before the model script's scale.
	pub tiles_per_unit: f64,
	/// How the mesh lies in the world when its item stands on the floor as its model stands, and when it lies flat (a weapon).
	pub standing: Orientation,
	pub lying: Orientation,
	/// The surface direction at each mesh vertex (parallel to the mesh's positions), in the mesh's own axes; empty when the file gives none.
	pub normals: Vec<[f32; 3]>,
	/// How the day's light shades the model's colours.
	pub light: ModelLight,
}

/// The models read so far, by mesh and texture path; a model that could not be read is remembered as missing.
#[derive(Debug, Default)]
pub struct ItemModels {
	read: HashMap<(String, Option<String>), Option<Arc<ItemModel>>>,
}

impl ItemModels {
	/// The model of a look, read from the install on first use.
	pub fn model_of(
		&mut self,
		install: &Path,
		look: &ItemLook,
	) -> Option<Arc<ItemModel>> {
		let key = (look.mesh.clone(), look.texture.clone());
		self.read.entry(key).or_insert_with(|| read_model(install, look).map(Arc::new)).clone()
	}
}

fn read_model(
	install: &Path,
	look: &ItemLook,
) -> Option<ItemModel> {
	let (mesh, normals, tiles_per_unit, (standing, lying), light) = read_mesh(install, &look.mesh)?;
	let texture_path = texture_path(install, look.texture.as_deref()?);
	let texture = decode_png(&std::fs::read(texture_path).ok()?).ok()?;
	Some(ItemModel {
		mesh,
		texture,
		normals,
		tiles_per_unit,
		standing,
		lying,
		light,
	})
}

fn texture_path(
	install: &Path,
	texture: &str,
) -> PathBuf {
	install.join(MEDIA_FOLDER).join(TEXTURE_FOLDER).join(format!("{texture}.{TEXTURE_EXTENSION}"))
}

/// A mesh read from a model file with the surface directions, the size of its unit in tiles, its axes and the heading of its front.
type ReadMesh = (Mesh, Vec<[f32; 3]>, f64, (Orientation, Orientation), ModelLight);

/// The first mesh of a model file in the install, its size in tiles per unit and its axes.
fn read_mesh(
	install: &Path,
	mesh_path: &str,
) -> Option<ReadMesh> {
	let folder = install.join(MEDIA_FOLDER).join(MESH_FOLDER);
	let read = |extensions: &[&str]| {
		extensions.iter().find_map(|extension| {
			std::fs::read(folder.join(format!("{mesh_path}.{extension}"))).ok()
		})
	};
	if let Some(bytes) = read(&FBX_EXTENSIONS) {
		return read_fbx_mesh(&bytes);
	}
	read_x_mesh(&read(&X_EXTENSIONS)?)
}

/// The mesh of an FBX file: every triangle corner its own vertex (the file gives a texture coordinate per corner).
fn read_fbx_mesh(bytes: &[u8]) -> Option<ReadMesh> {
	let file = read_fbx(bytes).ok()?;
	let source = file.meshes.first()?;
	if source.corner_texture_coords.len() != source.indices.len() {
		return None;
	}
	let positions = source.indices.iter().map(|&i| source.positions[i as usize]).collect();
	// the file's texture coordinates start at the bottom of the picture, the drawing's at the top
	let uvs = source.corner_texture_coords.iter().map(|&[u, v]| [u, 1.0 - v]).collect();
	Some((
		corner_mesh(positions, uvs),
		source.corner_normals.clone(),
		FBX_TILES_TIMES_UNIT / file.unit_scale_factor,
		(FBX_ORIENTATION, FBX_ORIENTATION),
		FBX_LIGHT,
	))
}

/// The mesh of a DirectX text file, in its frame's place.
fn read_x_mesh(bytes: &[u8]) -> Option<ReadMesh> {
	let file = read_model_file(bytes).ok()?;
	let source = file.meshes.first()?;
	if source.texture_coords.len() != source.positions.len() {
		return None;
	}
	let rest = file.frames.get(source.frame?).map(|frame| frame.rest)?;
	let positions =
		source.indices.iter().map(|&i| in_frame(source.positions[i as usize], &rest)).collect();
	let uvs = source.indices.iter().map(|&i| source.texture_coords[i as usize]).collect();
	let normals = match source.normals.len() == source.positions.len() {
		true => source.indices.iter().map(|&i| source.normals[i as usize]).collect(),
		false => Vec::new(),
	};
	Some((
		corner_mesh(positions, uvs),
		normals,
		TILES_PER_X_MODEL_UNIT,
		(X_STANDING, X_LYING),
		X_LIGHT,
	))
}

/// A point of a mesh in its frame's place: the files write the matrices row by row for row vectors, the shift in the last row.
fn in_frame(
	point: [f32; 3],
	m: &[f32; 16],
) -> [f32; 3] {
	[0, 1, 2].map(|c| point[0] * m[c] + point[1] * m[4 + c] + point[2] * m[8 + c] + m[12 + c])
}

/// A mesh of separate triangle corners, one vertex each.
fn corner_mesh(
	positions: Vec<[f32; 3]>,
	uvs: Vec<[f32; 2]>,
) -> Mesh {
	let corners = positions.len();
	Mesh {
		positions,
		uvs,
		joints: vec![[0; 4]; corners],
		weights: vec![[1.0, 0.0, 0.0, 0.0]; corners],
		indices: (0..corners as u32).collect(),
		nodes: Vec::new(),
		skin: None,
		clips: Vec::new(),
		texture_png: Vec::new(),
	}
}
