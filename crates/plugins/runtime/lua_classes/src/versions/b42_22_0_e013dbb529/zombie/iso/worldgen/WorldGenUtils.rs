//! The Lua class `zombie.iso.worldgen.WorldGenUtils`: the helpers of the world generator's Lua (spec/ui/core-and-misc-api.md, `WorldGenUtils`): `getFiles`
//! lists the `.lua` files below a media path, `getFilesNum` and `getFile` read that list, and `generateSeed` makes the text the seed box starts with.

use std::path::Path;
use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.iso.worldgen.WorldGenUtils";

/// The folder the paths given to `getFiles` are below, and the folder the listed paths start with.
const MEDIA_FOLDER: &str = "media";
const LUA_ENDING: &str = ".lua";
/// The characters of a generated seed and how many of them there are.
const SEED_ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
const SEED_LENGTH: usize = 12;

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "WorldGenUtils", LONG_NAME)
		.method("getFiles", &[TEXT], "void", |c| {
			let files =
				c.host.client().install.borrow().as_deref().map_or_else(Vec::new, |install| {
					lua_files_below(install, c.text(0).unwrap_or_default())
				});
			c.host.client().world_generation.borrow_mut().files = files;
			Ok(Return::Void)
		})
		.method("getFilesNum", &[], "int", |c| {
			Ok(Return::Int(c.host.client().world_generation.borrow().files.len() as i64))
		})
		.method("getFile", &[INT], "String", file_at)
		// pzr:dev D255 the seed text is twelve random lowercase letters and digits; the original's seed format was not measured
		.method("generateSeed", &[], "String", |c| Ok(Return::Text(random_seed(c))))
		.build()
}

fn file_at(c: &Ctx<'_, '_>) -> Result<Return, pz_lua::Exception> {
	let at = usize::try_from(c.int(0)).map_err(|_| fail("index out of range"))?;
	let generation = c.host.client().world_generation.borrow();
	generation.files.get(at).cloned().map(Return::Text).ok_or_else(|| fail("index out of range"))
}

fn random_seed(c: &Ctx<'_, '_>) -> String {
	(0..SEED_LENGTH)
		.map(|_| {
			let at = (c.host.next_fraction() * SEED_ALPHABET.len() as f64) as usize;
			char::from(SEED_ALPHABET[at.min(SEED_ALPHABET.len() - 1)])
		})
		.collect()
}

/// The `.lua` files below `media/<path>`, as paths from the install with forward slashes, sorted.
fn lua_files_below(
	install: &Path,
	path: &str,
) -> Vec<String> {
	let mut found = Vec::new();
	let root = Path::new(MEDIA_FOLDER).join(path);
	collect_lua_files(install, &root, &mut found);
	found.sort();
	found
}

fn collect_lua_files(
	install: &Path,
	folder: &Path,
	found: &mut Vec<String>,
) {
	let Ok(listing) = std::fs::read_dir(install.join(folder)) else {
		return;
	};
	for entry in listing.flatten() {
		let relative = folder.join(entry.file_name());
		match entry.file_type() {
			Ok(kind) if kind.is_dir() => collect_lua_files(install, &relative, found),
			Ok(_) if relative.to_string_lossy().ends_with(LUA_ENDING) => {
				found.push(relative.to_string_lossy().replace('\\', "/"));
			}
			_ => {}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_lua_files_below_a_folder_are_listed_with_their_path_from_the_install() {
		let install =
			std::env::temp_dir().join(format!("pz-worldgen-utils-{}", std::process::id()));
		let folder = install.join("media/lua/server/WorldGen/a/b");
		std::fs::create_dir_all(&folder).unwrap();
		std::fs::write(folder.join("two.lua"), "").unwrap();
		std::fs::write(folder.join("note.txt"), "").unwrap();
		std::fs::write(install.join("media/lua/server/WorldGen/a/one.lua"), "").unwrap();
		let files = lua_files_below(&install, "lua/server/WorldGen/a");
		let _ = std::fs::remove_dir_all(&install);
		assert_eq!(
			files,
			["media/lua/server/WorldGen/a/b/two.lua", "media/lua/server/WorldGen/a/one.lua"]
		);
	}

	#[test]
	fn a_missing_folder_lists_nothing() {
		assert!(lua_files_below(Path::new("/nowhere"), "lua").is_empty());
	}
}
