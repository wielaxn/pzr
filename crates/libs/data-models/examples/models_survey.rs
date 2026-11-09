//! Loads every model and clip file of the install and prints what was read and how long it took.
//!
//!     cargo run --release -p pz-data-models --example models_survey [-- THREADS]
//!
//! Reads `media/anims_X`, `media/models_X` (`.x`, `.fbx` and `.glb` files) and `media/models` (text models) of the install in `.local/config.toml`.

use std::time::Instant;

use pz_data_models::fbx::read_fbx;
use pz_data_models::glb::read_glb;
use pz_data_models::install::{decode_files, files_below};
use pz_data_models::pz_text::read_text_model;
use pz_data_models::x_text::{read_clip_file, read_model_file};

fn main() {
	let threads: usize = std::env::args()
		.nth(1)
		.and_then(|a| a.parse().ok())
		.unwrap_or(1);
	let media = pz_core::local_config::oracle_install()
		.expect("the install")
		.join("media");
	let clips = files_below(&media.join("anims_X"), &["x"]).expect("anims_X");
	let models = files_below(&media.join("models_X"), &["x"]).expect("models_X");
	let fbxs = files_below(&media.join("models_X"), &["fbx"]).expect("fbx");
	let glbs = files_below(&media.join("models_X"), &["glb"]).expect("glb");
	let texts = files_below(&media.join("models"), &["txt"]).expect("models");

	let started = Instant::now();
	let clip_results = decode_files(&clips, threads, |_, bytes| {
		read_clip_file(bytes).map(|f| f.clips.len())
	});
	let clip_time = started.elapsed();
	let started = Instant::now();
	let model_results = decode_files(&models, threads, |_, bytes| {
		read_model_file(bytes).map(|f| f.meshes.len())
	});
	let model_time = started.elapsed();
	let started = Instant::now();
	let text_results = decode_files(&texts, threads, |_, bytes| {
		read_text_model(bytes).map(|m| m.vertex_count())
	});
	let text_time = started.elapsed();

	let started = Instant::now();
	let fbx_results = decode_files(&fbxs, threads, |_, bytes| {
		read_fbx(bytes).map(|f| f.meshes.len())
	});
	let fbx_time = started.elapsed();
	let started = Instant::now();
	let glb_results = decode_files(&glbs, threads, |_, bytes| {
		read_glb(bytes).map(|f| f.meshes.len())
	});
	let glb_time = started.elapsed();

	report("clip files", &clip_results, clip_time);
	report("model files", &model_results, model_time);
	report("text models", &text_results, text_time);
	report("fbx files", &fbx_results, fbx_time);
	report("glb files", &glb_results, glb_time);
	println!(
		"clips + models together: {:?} on {threads} thread(s)",
		clip_time + model_time
	);
}

fn report<T>(
	what: &str,
	results: &[std::io::Result<Result<T, pz_data_models::ModelError>>],
	time: std::time::Duration,
) {
	let failed = results.iter().filter(|r| !matches!(r, Ok(Ok(_)))).count();
	println!("{what}: {} read, {failed} failed, {time:?}", results.len());
}
