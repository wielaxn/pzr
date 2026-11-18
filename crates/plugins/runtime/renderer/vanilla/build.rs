//! Assembles the WGSL of each shader module from its WESL parts (one job to a file, `import`s between them) into `$OUT_DIR`, where the passes
//! include it with `include_wesl!`. The parts are in `src/shaders/`; a module is a root file there and the folder of the same name.

/// The root files of the shader modules (below `src/shaders/`) and the name of the assembled artifact.
const MODULES: [(&str, &str); 13] = [
	("tile", "tile"),
	("clear_region", "clear_region"),
	("final_pass", "final_pass"),
	("character", "character"),
	("shadow", "shadow"),
	("aim_marker", "aim_marker"),
	("vision_polygon", "vision_polygon"),
	("weather", "weather"),
	("fog", "fog"),
	("depth_copy", "depth_copy"),
	("smooth_late", "smooth_late"),
	("outline_layer", "outline_layer"),
	("outline_pass", "outline_pass"),
];

fn main() {
	for (file, artifact) in MODULES {
		let root = format!("src/shaders/{file}.wesl");
		let result = wesl::Compiler::default()
			.compile(&root)
			.inspect_err(|e| eprintln!("{e}"))
			.unwrap_or_else(|_| panic!("the shader {root} does not compile"));
		result.emit_rerun_if_changed();
		result.write_artifact(artifact);
	}
	println!("cargo:rerun-if-changed=build.rs");
}
