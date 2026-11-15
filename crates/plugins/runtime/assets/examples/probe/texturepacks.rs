//! Probe `texturepacks`: every sub-texture of every pack with a SHA-256 of its decoded pixels (spec
//! texture-packs.md; format: `tools/parity/data_texturepacks/README.md`).

use std::path::{Path, PathBuf};

use pz_assets::{
	PackPage, RgbaImage, SubTexture, decode_png, read_texture_pack, sub_texture_pixels,
};
use pz_core::hash::sha256_hex;
use pz_probe_kit::ordered::Json;
use pz_probe_kit::{dump, options};

const DEFAULT_OUTPUT: &str = ".local/engine/texturepacks.jsonl";
const PACK_FOLDER: &str = "media/texturepacks";
const PACK_EXTENSION: &str = ".pack";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
	let mut lines = Vec::new();
	for (pack, path) in pack_files(&options.install.join(PACK_FOLDER))? {
		lines.extend(pack_lines(&pack, &path)?);
	}
	dump::write_lines_to(&options.output, options.append, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe texturepacks: {} sub-textures written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

/// The packs of the folder, sorted by name, with the name without `.pack`.
fn pack_files(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
	let entries =
		std::fs::read_dir(folder).map_err(|e| format!("cannot read {}: {e}", folder.display()))?;
	let mut packs: Vec<(String, PathBuf)> = entries
		.filter_map(Result::ok)
		.filter_map(|e| {
			let name = e.file_name().to_string_lossy().into_owned();
			Some((name.strip_suffix(PACK_EXTENSION)?.to_owned(), e.path()))
		})
		.collect();
	packs.sort();
	Ok(packs)
}

fn pack_lines(
	pack: &str,
	path: &Path,
) -> Result<Vec<String>, String> {
	let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let pages =
		read_texture_pack(std::io::Cursor::new(&bytes)).map_err(|e| format!("{pack}: {e}"))?;
	let mut lines = Vec::new();
	for page in &pages {
		let image = decode_png(&bytes[page.png.start as usize..page.png.end as usize])
			.map_err(|e| format!("{pack}/{}: {e}", page.name))?;
		for sub in &page.sub_textures {
			let pixels =
				sub_texture_pixels(&image, sub).map_err(|e| format!("{pack}/{}: {e}", sub.name))?;
			lines.push(sub_texture_line(pack, page, &image, sub, &sha256_hex(&pixels)));
		}
	}
	Ok(lines)
}

fn sub_texture_line(
	pack: &str,
	page: &PackPage,
	image: &RgbaImage,
	sub: &SubTexture,
	pixel_hash: &str,
) -> String {
	Json::object([
		("kind", Json::text("subtexture")),
		("pack", Json::text(pack)),
		("page", Json::text(&page.name)),
		("name", Json::text(&sub.name)),
		("page_w", image.width.into()),
		("page_h", image.height.into()),
		("page_alpha", page.alpha.into()),
		("x", sub.x.into()),
		("y", sub.y.into()),
		("w", sub.width.into()),
		("h", sub.height.into()),
		("ox", sub.offset_x.into()),
		("oy", sub.offset_y.into()),
		("fw", sub.frame_width.into()),
		("fh", sub.frame_height.into()),
		("rgba_sha256", Json::text(pixel_hash)),
	])
	.line()
}
