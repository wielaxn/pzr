//! The FBX and glb readers (through `ufbx` and `gltf`) against the stock install: every file reads and the totals are those of the
//! survey `tests/oracle/anim/check_formats.py` (spec models-formats MF1, MF5, MF6). Skipped when the install is not there.

mod common;

use std::collections::BTreeMap;

use common::{media_folder, threads};
use pz_data_models::fbx::{FbxFile, read_fbx};
use pz_data_models::glb::read_glb;
use pz_data_models::install::{decode_files, files_below};

fn read_all_fbx(media: &std::path::Path) -> Vec<FbxFile> {
	let paths = files_below(&media.join("models_X"), &["fbx"]).unwrap();
	assert_eq!(paths.len(), 2031, "MF1: 2,031 FBX files");
	decode_files(&paths, threads(), |path, bytes| {
		read_fbx(bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
	})
	.into_iter()
	.map(Result::unwrap)
	.collect()
}

fn count_by<K: Ord>(files: impl Iterator<Item = K>) -> BTreeMap<K, usize> {
	let mut counts = BTreeMap::new();
	for key in files {
		*counts.entry(key).or_default() += 1;
	}
	counts
}

#[test]
fn every_fbx_file_reads_and_matches_the_survey_totals() {
	let Some(media) = media_folder() else { return };
	let files = read_all_fbx(&media);
	let binary: Vec<_> = files.iter().filter(|f| !f.ascii).collect();
	let ascii: Vec<_> = files.iter().filter(|f| f.ascii).collect();
	assert_eq!(
		(binary.len(), ascii.len()),
		(1890, 141),
		"MF1: 1,890 binary and 141 ASCII files"
	);
	assert_eq!(
		count_by(binary.iter().map(|f| f.version)),
		BTreeMap::from([(7200, 2), (7300, 766), (7400, 1121), (7500, 1)])
	);
	assert_eq!(
		count_by(ascii.iter().map(|f| f.version)),
		BTreeMap::from([(7200, 17), (7300, 14), (7400, 110)])
	);
	let units = count_by(
		binary
			.iter()
			.map(|f| (f.unit_scale_factor * 100.0).round() as i64),
	);
	assert_eq!(
		units,
		BTreeMap::from([
			(100, 14),
			(254, 72),
			(3048, 875),
			(9144, 805),
			(10000, 122),
			(10_000_000, 2)
		]),
		"MF5: unit scale factors (hundredths)"
	);
	assert_eq!(
		count_by(binary.iter().map(|f| f.up_axis)),
		BTreeMap::from([(1, 1870), (2, 20)]),
		"MF5: up axis"
	);
	assert_eq!(
		count_by(binary.iter().map(|f| f.front_axis)),
		BTreeMap::from([(0, 9), (1, 20), (2, 1861)]),
		"MF5: front axis"
	);
	let mut nodes = [0usize; 5];
	for f in &binary {
		nodes[0] += f.nodes.meshes;
		nodes[1] += f.nodes.bones;
		nodes[2] += f.nodes.empties;
		nodes[3] += f.nodes.lights;
		nodes[4] += f.nodes.cameras;
	}
	assert_eq!(nodes, [1921, 20, 6, 3, 3], "MF1: model nodes by kind");
	assert_eq!(
		count_by(binary.iter().map(|f| f.meshes.len())),
		BTreeMap::from([(1, 1884), (2, 1), (4, 1), (7, 1), (8, 3)]),
		"MF1: geometries per file"
	);
	assert_eq!(
		count_by(binary.iter().map(|f| f.animation_stacks.len())),
		BTreeMap::from([(0, 34), (1, 1853), (3, 1), (8, 1), (14, 1)]),
		"MF1: animation takes per file"
	);
	let most_vertices = binary
		.iter()
		.flat_map(|f| &f.meshes)
		.map(|m| m.positions.len())
		.max();
	assert_eq!(
		most_vertices,
		Some(1183),
		"MF1: at most 1,183 vertices in a geometry"
	);
	// The survey counts, over a whole file, the clusters that list each vertex index (indices of different geometries share a count).
	let influences = count_by(binary.iter().map(|f| {
		let mut per_index: BTreeMap<u32, usize> = BTreeMap::new();
		for bone in f.meshes.iter().flat_map(|m| &m.skin_bones) {
			for &vertex in &bone.vertices {
				*per_index.entry(vertex).or_default() += 1;
			}
		}
		per_index.values().copied().max().unwrap_or(0)
	}));
	assert_eq!(
		influences,
		BTreeMap::from([(0, 1886), (1, 1), (3, 1), (7, 1), (8, 1)]),
		"MF1: influences per vertex"
	);
	for mesh in files.iter().flat_map(|f| &f.meshes) {
		assert_eq!(mesh.indices.len() % 3, 0);
		assert!(
			mesh.indices
				.iter()
				.all(|&i| (i as usize) < mesh.positions.len())
		);
	}
}

#[test]
fn an_fbx_file_gives_its_mesh_and_settings() {
	let Some(media) = media_folder() else { return };
	let path = files_below(&media.join("models_X"), &["fbx"])
		.unwrap()
		.into_iter()
		.find(|p| p.file_name().is_some_and(|n| n == "BookHand.fbx"));
	let Some(path) = path else { return };
	let file = read_fbx(&std::fs::read(path).unwrap()).unwrap();
	assert!(!file.meshes.is_empty());
	let mesh = &file.meshes[0];
	assert!(!mesh.positions.is_empty() && !mesh.indices.is_empty());
	assert_eq!(mesh.corner_normals.len(), mesh.indices.len());
	assert!(file.unit_scale_factor > 0.0);
}

#[test]
fn every_glb_file_reads_and_matches_the_survey_totals() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("models_X"), &["glb"]).unwrap();
	assert_eq!(paths.len(), 59, "MF1: 59 glb files");
	let files: Vec<_> = decode_files(&paths, threads(), |path, bytes| {
		read_glb(bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
	})
	.into_iter()
	.map(Result::unwrap)
	.collect();
	assert_eq!(
		files.iter().map(|f| f.meshes.len()).sum::<usize>(),
		117,
		"MF1: 117 meshes"
	);
	assert_eq!(
		files.iter().map(|f| f.skins.len()).sum::<usize>(),
		53,
		"MF1: 53 skins"
	);
	assert_eq!(
		files.iter().map(|f| f.clips.len()).sum::<usize>(),
		106,
		"MF1: 106 animations"
	);
	for file in &files {
		for mesh in &file.meshes {
			assert!(
				mesh.indices
					.iter()
					.all(|&i| (i as usize) < mesh.positions.len())
			);
		}
		for skin in &file.skins {
			assert!(
				skin.inverse_bind_matrices.is_empty()
					|| skin.inverse_bind_matrices.len() == skin.joints.len()
			);
		}
	}
}

#[test]
fn a_glb_file_gives_meshes_skins_and_clips() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("models_X"), &["glb"]).unwrap();
	let files: Vec<_> = paths
		.iter()
		.map(|p| read_glb(&std::fs::read(p).unwrap()).unwrap())
		.collect();
	let animated = files
		.iter()
		.find(|f| !f.clips.is_empty() && !f.skins.is_empty())
		.expect("a stock glb with a skin and an animation");
	let clip = &animated.clips[0];
	assert!(!clip.bones.is_empty());
	assert!(clip.last_tick > 0 && clip.duration_seconds() > 0.0);
	let track = &clip.bones[0];
	assert!(
		clip.rotations(track).len() + clip.positions(track).len() + clip.scales(track).len() > 0
	);
	assert!(!animated.meshes[0].positions.is_empty());
}
