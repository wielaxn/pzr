//! Makes the pin table from `research-lock.json` at the repository root: the one place that names the pinned build, so the table
//! cannot drift from it (spec mods.pzr.install.001, PM6.5).

use std::path::PathBuf;

fn main() {
	let lock_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../research-lock.json");
	println!("cargo:rerun-if-changed={}", lock_path.display());
	let text = std::fs::read_to_string(&lock_path).unwrap_or_else(|error| {
		panic!(
			"research-lock.json is needed at {}: {error}",
			lock_path.display()
		)
	});
	let lock: serde_json::Value = serde_json::from_str(&text).expect("research-lock.json is JSON");
	let table = pin_table(&lock);
	let out =
		PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("pinned.rs");
	std::fs::write(out, table).expect("the pin table is written");
}

fn pin_table(lock: &serde_json::Value) -> String {
	let app_id = lock["steam_app_id"].as_u64().expect("steam_app_id");
	let build_id = lock["steam_build_id"].as_str().expect("steam_build_id");
	let version = lock["game_version_constant"]
		.as_str()
		.expect("game_version_constant");
	let jar_sha256 = lock["jar"]["sha256"].as_str().expect("jar.sha256");
	let jar_size = lock["jar"]["size_bytes"].as_u64().expect("jar.size_bytes");
	format!(
		"/// The pinned build, written from `research-lock.json` when the crate is built.\n\
		 pub const PINNED: Pin<'static> = Pin {{\n\
		 \tversion: {version:?},\n\
		 \tapp_id: {app_id},\n\
		 \tbuild_id: {build_id:?},\n\
		 \tjar_size: {jar_size},\n\
		 \tjar_sha256: {jar_sha256:?},\n\
		 }};\n"
	)
}
