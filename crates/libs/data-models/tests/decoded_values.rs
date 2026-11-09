//! A fingerprint of every value the DirectX text readers decode from a fixed sample of the stock files, so that a faster reader can be
//! shown to decode exactly the same values (every float bit, every name, every count). Skipped when the install is missing.
//!
//! `cargo test -p pz-data-models --test decoded_values -- --ignored --nocapture` prints the fingerprint of all the files.

mod common;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use common::{media_folder, threads};
use pz_data_models::ModelError;
use pz_data_models::install::{decode_files, files_below};
use pz_data_models::pz_text::read_text_model;
use pz_data_models::x_text::{read_clip_file, read_model_file};

/// Every this-many-th file of a folder is in the sample.
const SAMPLE_STRIDE: usize = 16;
/// The fingerprint of the sample of clip files of the pinned build.
const SAMPLE_CLIPS_FINGERPRINT: u64 = 0x7624_35b9_627a_8535;
/// The fingerprint of the sample of model files of the pinned build.
const SAMPLE_MODELS_FINGERPRINT: u64 = 0xe951_0fcd_ff2e_c731;
/// The fingerprint of all the text models of the pinned build.
const TEXT_MODELS_FINGERPRINT: u64 = 0x0640_b7c0_6e2f_23c5;

/// A reader of one file kind.
type Reader<T> = fn(&[u8]) -> Result<T, ModelError>;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A 64-bit FNV-1a hash that text is written into.
struct Fingerprint(u64);

impl Fingerprint {
	fn new() -> Self {
		Self(FNV_OFFSET)
	}

	fn add(&mut self, bytes: &[u8]) {
		for &byte in bytes {
			self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
		}
	}
}

impl std::fmt::Write for Fingerprint {
	fn write_str(&mut self, text: &str) -> std::fmt::Result {
		self.add(text.as_bytes());
		Ok(())
	}
}

/// The fingerprint of everything the reader decodes from the file, from the `Debug` text of the result (floats print their shortest
/// exact form, so equal text means equal bits, and `-0.0` differs from `0.0`).
fn fingerprint_of<T: std::fmt::Debug>(path: &Path, bytes: &[u8], read: Reader<T>) -> u64 {
	let mut hash = Fingerprint::new();
	hash.add(path.file_name().unwrap().as_encoded_bytes());
	write!(hash, "{:?}", read(bytes).expect("a stock file reads")).unwrap();
	hash.0
}

/// One number for a list of files: the per-file fingerprints folded in the order of the paths.
fn fingerprint_of_files<T: std::fmt::Debug>(paths: &[PathBuf], read: Reader<T>) -> u64 {
	let per_file = decode_files(paths, threads(), |path, bytes| {
		fingerprint_of(path, bytes, read)
	});
	let mut hash = Fingerprint::new();
	for one in per_file {
		hash.add(&one.unwrap().to_le_bytes());
	}
	hash.0
}

fn sample(paths: Vec<PathBuf>) -> Vec<PathBuf> {
	paths.into_iter().step_by(SAMPLE_STRIDE).collect()
}

#[test]
fn a_sample_of_clip_files_decodes_to_the_same_values() {
	let Some(media) = media_folder() else {
		return;
	};
	let paths = sample(files_below(&media.join("anims_X"), &["x"]).unwrap());
	let found = fingerprint_of_files(&paths, read_clip_file);
	assert_eq!(
		found,
		SAMPLE_CLIPS_FINGERPRINT,
		"{} clip files",
		paths.len()
	);
}

#[test]
fn a_sample_of_model_files_decodes_to_the_same_values() {
	let Some(media) = media_folder() else {
		return;
	};
	let paths = sample(files_below(&media.join("models_X"), &["x"]).unwrap());
	let found = fingerprint_of_files(&paths, read_model_file);
	assert_eq!(
		found,
		SAMPLE_MODELS_FINGERPRINT,
		"{} model files",
		paths.len()
	);
}

#[test]
fn the_text_models_decode_to_the_same_values() {
	let Some(media) = media_folder() else {
		return;
	};
	let paths = files_below(&media.join("models"), &["txt"]).unwrap();
	let found = fingerprint_of_files(&paths, read_text_model);
	assert_eq!(
		found,
		TEXT_MODELS_FINGERPRINT,
		"{} text models",
		paths.len()
	);
}

#[test]
#[ignore = "reads all 4,013 files; prints the fingerprints"]
fn print_the_fingerprints_of_all_files() {
	let Some(media) = media_folder() else {
		return;
	};
	let clips = files_below(&media.join("anims_X"), &["x"]).unwrap();
	let models = files_below(&media.join("models_X"), &["x"]).unwrap();
	println!(
		"all clips   {:#018x}",
		fingerprint_of_files(&clips, read_clip_file)
	);
	println!(
		"all models  {:#018x}",
		fingerprint_of_files(&models, read_model_file)
	);
	let texts = files_below(&media.join("models"), &["txt"]).unwrap();
	println!(
		"text models {:#018x}",
		fingerprint_of_files(&texts, read_text_model)
	);
	println!(
		"sample clips  {:#018x}",
		fingerprint_of_files(&sample(clips), read_clip_file)
	);
	println!(
		"sample models {:#018x}",
		fingerprint_of_files(&sample(models), read_model_file)
	);
}
