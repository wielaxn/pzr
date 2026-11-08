//! Builds the VM: the pinned LuaJIT source with the project's patch series applied, as a static library.
//!
//! Steps: find the pinned source (the `luajit-src` crate Cargo already downloaded; `PZ_LUAJIT_SRC` overrides the
//! place), copy it into `OUT_DIR`, apply every `luajit-patches/NNNN-*.patch` in order with `patch -p1`, run the
//! LuaJIT makefile with the compiler `cc` selects, and tell Cargo to link `libluajit.a`. Nothing is fetched here.
//! The patch series is the one from the 2.8 spike (docs/plans/spikes/luajit-patches.md); each patch is one
//! behaviour and can be dropped by deleting its file. Why the VM is patched at all, and what each patch is for:
//! `luajit-patches/README.md`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The `luajit-src` crate version whose source the patches were written against.
const PINNED_SOURCE_CRATE: &str = "luajit-src-210.7.4+c6ffc14";

fn main() {
	println!("cargo:rerun-if-changed=build.rs");
	println!("cargo:rerun-if-changed=luajit-patches");
	println!("cargo:rerun-if-env-changed=PZ_LUAJIT_SRC");
	let jit = env::var_os("CARGO_FEATURE_JIT").is_some();
	let out_dir = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
	let work = out_dir.join("luajit-build");

	let source = find_source();
	if work.exists() {
		fs::remove_dir_all(&work).expect("remove the old build directory");
	}
	// The patches name files as `luajit2/src/...`, as in the crate they were written against.
	let tree = work.join("luajit2");
	copy_dir(&source.join("luajit2"), &tree);
	copy_file(&source.join("luajit_relver.txt"), &tree.join(".relver"));
	apply_patches(&work);
	run_make(&tree, jit);

	println!(
		"cargo:rustc-link-search=native={}",
		tree.join("src").display()
	);
	println!("cargo:rustc-link-lib=static=luajit");
	let target = env::var("TARGET").expect("cargo sets TARGET");
	if target.contains("linux") {
		println!("cargo:rustc-link-lib=dylib=m");
		println!("cargo:rustc-link-lib=dylib=dl");
	}
}

/// The directory of the pinned `luajit-src` crate.
fn find_source() -> PathBuf {
	if let Some(path) = env::var_os("PZ_LUAJIT_SRC") {
		return PathBuf::from(path);
	}
	let cargo_home = env::var_os("CARGO_HOME")
		.map(PathBuf::from)
		.or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")))
		.expect("neither CARGO_HOME nor HOME is set");
	let registry = cargo_home.join("registry").join("src");
	let found = fs::read_dir(&registry)
		.into_iter()
		.flatten()
		.flatten()
		.map(|index| index.path().join(PINNED_SOURCE_CRATE))
		.find(|candidate| candidate.join("luajit2").is_dir());
	found.unwrap_or_else(|| {
		panic!(
			"{PINNED_SOURCE_CRATE} not found under {}; run `cargo fetch` or set PZ_LUAJIT_SRC to its directory",
			registry.display()
		)
	})
}

fn apply_patches(work: &Path) {
	let mut patches: Vec<PathBuf> = fs::read_dir("luajit-patches")
		.expect("read luajit-patches")
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| path.extension().is_some_and(|ext| ext == "patch"))
		.collect();
	patches.sort();
	for patch in &patches {
		let absolute = fs::canonicalize(patch).expect("patch path");
		let status = Command::new("patch")
			.args(["-p1", "-s", "--no-backup-if-mismatch", "-i"])
			.arg(&absolute)
			.current_dir(work)
			.status()
			.expect("run `patch` (install it to build pz-lua)");
		assert!(status.success(), "patch {} did not apply", patch.display());
	}
}

fn run_make(work: &Path, jit: bool) {
	let target = env::var("TARGET").expect("cargo sets TARGET");
	assert!(
		!target.contains("msvc"),
		"the LuaJIT build for MSVC targets is not set up yet (roadmap 6.1c)"
	);
	let compiler = cc::Build::new().warnings(false).get_compiler();
	let compiler_line = format!(
		"{} {}",
		compiler.path().display(),
		compiler.cflags_env().to_string_lossy()
	);
	let mut xcflags = vec!["-fPIC"];
	if !jit {
		xcflags.push("-DLUAJIT_DISABLE_JIT");
	}
	let mut make = Command::new("make");
	make.current_dir(work.join("src"))
		.arg("-e")
		.env("STATIC_CC", &compiler_line)
		.env("TARGET_LD", &compiler_line)
		.env("TARGET_AR", "ar rcus")
		.env("BUILDMODE", "static")
		.env("XCFLAGS", xcflags.join(" "));
	if target.contains("linux") {
		make.env("TARGET_SYS", "Linux");
	}
	if target.contains("apple") && env::var_os("MACOSX_DEPLOYMENT_TARGET").is_none() {
		make.env("MACOSX_DEPLOYMENT_TARGET", "11.0");
	}
	let status = make.status().expect("run `make`");
	assert!(status.success(), "the LuaJIT makefile failed");
}

fn copy_file(from: &Path, to: &Path) {
	fs::copy(from, to).unwrap_or_else(|e| panic!("copy {}: {e}", from.display()));
	let mut permissions = fs::metadata(to).expect("metadata").permissions();
	#[allow(clippy::permissions_set_readonly_false)]
	permissions.set_readonly(false);
	fs::set_permissions(to, permissions).expect("make the copy writable");
}

fn copy_dir(from: &Path, to: &Path) {
	fs::create_dir_all(to).expect("create directory");
	for entry in fs::read_dir(from).expect("read directory").flatten() {
		let target = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy_dir(&entry.path(), &target);
		} else {
			copy_file(&entry.path(), &target);
		}
	}
}
