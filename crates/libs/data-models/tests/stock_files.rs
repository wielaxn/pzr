//! The model, clip and text model readers against the stock install: every file reads, and the totals are those the survey of
//! `tests/oracle/anim/check_formats.py` found (spec models-formats MF1, MF4; animation-clips AC1 to AC5). Skipped when the install is
//! not there.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{media_folder, stock_clip_file, stock_model_file, threads};
use pz_data_models::install::{decode_files, files_below};
use pz_data_models::pz_text::read_text_model;
use pz_data_models::x_text::{read_clip_file, read_model_file};

#[test]
fn every_clip_file_reads_and_matches_the_survey_totals() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("anims_X"), &["x"]).unwrap();
	assert_eq!(paths.len(), 2232, "AC1: 2,232 clip files");
	let files: Vec<_> = decode_files(&paths, threads(), |_, bytes| {
		read_clip_file(bytes).expect("a clip file reads")
	})
	.into_iter()
	.map(Result::unwrap)
	.collect();

	let (mut bones, mut name_differs) = (0, 0);
	let (mut shortest, mut longest, mut total_seconds) = (f32::MAX, 0.0f32, 0.0f64);
	for (path, file) in paths.iter().zip(&files) {
		assert_eq!(file.clips.len(), 1, "AC2: one animation set per file");
		let clip = &file.clips[0];
		assert_eq!(clip.ticks_per_second, 4800, "AC2: 4,800 ticks per second");
		let stem = path.file_stem().unwrap().to_str().unwrap();
		name_differs += usize::from(!clip.name.eq_ignore_ascii_case(stem));
		for track in &clip.bones {
			bones += 1;
			assert!(
				!clip.rotations(track).is_empty()
					&& !clip.scales(track).is_empty()
					&& !clip.positions(track).is_empty(),
				"AC3"
			);
		}
		shortest = shortest.min(clip.duration_seconds());
		longest = longest.max(clip.duration_seconds());
		total_seconds += f64::from(clip.duration_seconds());
	}
	assert_eq!(bones, 88_731, "AC3: 88,731 animated bones");
	assert_eq!(
		name_differs, 5,
		"AC4: five files define a clip of another name"
	);
	assert!(
		(shortest - 1.0 / 6.0).abs() < 1e-4 && longest == 14.0,
		"AC2: 0.1667 s to 14 s"
	);
	assert!(
		(total_seconds / files.len() as f64 - 1.851).abs() < 5e-4,
		"AC2: mean 1.851 s"
	);
}

#[test]
fn clip_names_are_the_animation_set_names_and_five_names_clash() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("anims_X"), &["x"]).unwrap();
	let mut library = pz_data_models::ClipLibrary::new();
	for result in decode_files(&paths, threads(), |_, bytes| read_clip_file(bytes).unwrap()) {
		for clip in result.unwrap().clips {
			library.add(clip);
		}
	}
	assert!(library.get("Bob_Walk").is_some());
	assert!(
		library.get("CowCalf_Walk").is_some(),
		"Cow/CowCalf_Body.x defines CowCalf_Walk"
	);
	assert!(library.get("SheepRam_Walk").is_some());
	assert!(
		library.duplicate_names() >= 1,
		"SheepRam_Walk is defined by two files"
	);
}

#[test]
fn clip_durations_equal_the_golden_survey_when_it_is_there() {
	let Some(media) = media_folder() else { return };
	let golden = pz_core::local_config::repo_root().join(".local/golden/anim/formats.json");
	let Ok(text) = std::fs::read_to_string(&golden) else {
		eprintln!("skipped: {} is missing", golden.display());
		return;
	};
	let golden: serde_json::Value = serde_json::from_str(&text).unwrap();
	let expected = golden["clip_durations"].as_object().unwrap();
	let paths = files_below(&media.join("anims_X"), &["x"]).unwrap();
	let results = decode_files(&paths, threads(), |_, bytes| read_clip_file(bytes).unwrap());
	let mut skeletons: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();
	for (path, file) in paths.iter().zip(results) {
		let folder = path
			.parent()
			.unwrap()
			.file_name()
			.unwrap()
			.to_str()
			.unwrap();
		let key = format!("{folder}/{}", path.file_stem().unwrap().to_str().unwrap());
		let file = file.unwrap();
		let want = expected[&key].as_f64().unwrap();
		let got = f64::from(file.clips[0].duration_seconds());
		assert!((got - want).abs() < 6e-5, "{key}: {got} against {want}");
		let names = file.frames.iter().map(|f| f.name.clone()).collect();
		skeletons
			.entry(folder.to_owned())
			.or_default()
			.insert(names);
	}
	let folders = golden["report"]["anims_X"]["folders"].as_object().unwrap();
	for (folder, facts) in folders {
		let variants = facts["skeleton_variants"].as_u64().unwrap() as usize;
		assert_eq!(
			skeletons[folder].len(),
			variants,
			"AC5: skeleton variants of {folder}"
		);
	}
}

#[test]
fn every_model_file_reads_and_matches_the_survey_totals() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("models_X"), &["x"]).unwrap();
	assert_eq!(paths.len(), 1781, "MF1: 1,781 .x models");
	let files: Vec<_> = decode_files(&paths, threads(), |_, bytes| {
		read_model_file(bytes).expect("a model file reads")
	})
	.into_iter()
	.map(Result::unwrap)
	.collect();

	let mut meshes = 0;
	let (mut skinned_meshes, mut skinned_files, mut static_files, mut most_vertices) = (0, 0, 0, 0);
	let mut texture_sets: BTreeMap<u32, u32> = BTreeMap::new();
	let mut influences: BTreeMap<u32, u32> = BTreeMap::new();
	for file in &files {
		let mut has_skin = false;
		for mesh in &file.meshes {
			meshes += 1;
			most_vertices = most_vertices.max(mesh.positions.len());
			*texture_sets.entry(mesh.texture_coord_sets).or_default() += 1;
			assert_eq!(
				mesh.indices.len(),
				3 * mesh.face_count as usize,
				"MF3: only triangles"
			);
			if let Some(skin) = mesh.skin.as_ref().filter(|s| !s.bones.is_empty()) {
				skinned_meshes += 1;
				has_skin = true;
				*influences
					.entry(skin.max_influences(mesh.positions.len()))
					.or_default() += 1;
				assert!((1..=31).contains(&skin.bones.len()), "MF4: 1 to 31 bones");
			}
		}
		if has_skin {
			skinned_files += 1
		} else {
			static_files += 1
		}
	}
	assert_eq!(meshes, 1790);
	assert_eq!(
		(skinned_meshes, skinned_files, static_files),
		(744, 742, 1039)
	);
	assert_eq!(most_vertices, 3311, "MF1: at most 3,311 vertices");
	assert_eq!(texture_sets, BTreeMap::from([(0, 13), (1, 1777)]));
	assert_eq!(
		influences,
		BTreeMap::from([
			(1, 216),
			(2, 167),
			(3, 129),
			(4, 119),
			(5, 59),
			(6, 37),
			(7, 12),
			(8, 3),
			(9, 2)
		]),
		"MF4"
	);
}

#[test]
fn every_text_model_reads() {
	let Some(media) = media_folder() else { return };
	let paths = files_below(&media.join("models"), &["txt"]).unwrap();
	assert_eq!(paths.len(), 46, "MF7: 46 text models");
	let models: Vec<_> = decode_files(&paths, threads(), |_, bytes| {
		read_text_model(bytes).expect("a text model reads")
	})
	.into_iter()
	.map(Result::unwrap)
	.collect();
	assert_eq!(
		models.iter().filter(|m| m.skinned).count(),
		1,
		"MF7: one skinned file"
	);
	assert_eq!(
		models.iter().filter(|m| !m.skinned).count(),
		45,
		"MF7: 45 static files"
	);
}

#[test]
fn a_clip_file_gives_the_skeleton_and_the_keys() {
	let Some(media) = media_folder() else { return };
	let file = stock_clip_file(&media, "Bob/Bob_Walk");
	let clip = &file.clips[0];
	assert_eq!(clip.name, "Bob_Walk");
	assert_eq!(clip.last_tick, 3200, "AC2: the walk cycle is 3,200 ticks");
	assert!((clip.duration_seconds() - 0.6667).abs() < 1e-3);
	assert_eq!(file.frames[0].name, "Dummy01", "AC5: the root frame");
	assert_eq!(file.frames[1].name, "Bip01");
	assert_eq!(file.frames[1].parent, Some(0));
	let skeleton = file.skeleton().unwrap();
	assert!(
		skeleton.index_of("translation_data").is_some(),
		"AC5: the root-motion bone, any case"
	);
	let pelvis = clip.track("Bip01_Pelvis").unwrap();
	assert_eq!(
		clip.rotations(pelvis).len(),
		21,
		"AC3: 21 pelvis rotation keys"
	);
	assert_eq!(clip.scales(pelvis).len(), 2, "AC3: 2 pelvis scale keys");
	let root = clip.track("Translation_Data").unwrap();
	assert_eq!(
		clip.positions(root).last().unwrap().value[2],
		-0.944_882,
		"AC17: the walk's root travel"
	);
}

#[test]
fn a_skinned_model_file_gives_meshes_weights_and_materials() {
	let Some(media) = media_folder() else { return };
	let file = stock_model_file(&media, "Skinned/MaleBody");
	assert_eq!(file.meshes.len(), 1);
	let body = &file.meshes[0];
	assert_eq!(body.positions.len(), 617);
	assert_eq!(body.normals.len(), 617);
	assert_eq!(body.texture_coords.len(), 617);
	let skin = body.skin.as_ref().unwrap();
	assert_eq!(skin.bones.len(), 28);
	assert_eq!(skin.max_influences(617), 3);
	let limited = skin.limit_influences(617);
	for weights in &limited.weights {
		assert!(
			(weights.iter().sum::<f32>() - 1.0).abs() < 1e-4,
			"MF4: renormalised to 1"
		);
	}
	assert!(!body.material_names.is_empty());
}

#[test]
fn a_static_model_file_has_no_skin() {
	let Some(media) = media_folder() else { return };
	let file = stock_model_file(&media, "Bowl");
	assert!(!file.meshes.is_empty());
	assert!(
		file.meshes
			.iter()
			.all(|m| m.skin.is_none() && !m.indices.is_empty())
	);
}

#[test]
fn the_text_models_read_in_the_layout_of_mf7() {
	let Some(media) = media_folder() else { return };
	let wheel =
		read_text_model(&std::fs::read(media.join("models/Vehicles_Wheel.txt")).unwrap()).unwrap();
	assert!(!wheel.skinned);
	assert_eq!(wheel.vertex_count(), 52);
	assert_eq!(
		wheel.declared_stride_bytes, 76,
		"MF7: 76 as written even for a static file"
	);
	assert_eq!(wheel.normals.len(), 52);
	assert_eq!(wheel.texture_coords.len(), 52);
	assert!(wheel.triangle_count() > 0);

	let kate = read_text_model(&std::fs::read(media.join("models/kate.txt")).unwrap()).unwrap();
	assert!(kate.skinned);
	assert_eq!(
		(kate.vertex_count(), kate.triangle_count(), kate.bones.len()),
		(536, 860, 38)
	);
	assert_eq!(kate.bones[0].parent, None);
	assert_eq!(kate.bones[1].name, "Bip01");
	assert_eq!(kate.blend_weights.len(), 536);
	assert_eq!(kate.inverse_bind_poses.len(), 38);
	assert_eq!(kate.blend_indices[0], [9, 0, 0, 0]);
}
