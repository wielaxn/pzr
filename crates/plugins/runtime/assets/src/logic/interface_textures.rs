//! The textures the interface Lua asks for by name: the sub-textures of the interface packs and the loose picture files of the install,
//! with their sizes. spec/ui/textures.md X1 (lookup by name), X3 (the order of the packs), X4 (file names are matched without regard to
//! case). The sizes and the place of each texture in its image are kept; the pixels of an image are read when it is first drawn
//! ([`InterfaceTextures::load_picture`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::image::{ImageError, RgbaImage, decode_png};
use super::texture_pack::{PackFile, read_range};
use super::tile_packs::pack_path;
use crate::types::live_picture::LivePicture;
use crate::types::picture_id::PictureId;
use crate::types::picture_source::PictureSource;
use crate::types::resolved_texture::ResolvedTexture;
use crate::types::texture_region::TextureRegion;

/// The interface packs in the order they are registered; for a name in several of them the first wins (X3).
pub const INTERFACE_PACKS: [&str; 7] =
	["UI", "UI2", "IconsMoveables", "RadioIcons", "ApComUI", "Mechanics", "WeatherFx"];

/// The ending a picture name may carry; it is dropped before the pack lookup (X1 step 3), lower case only.
const PICTURE_SUFFIX: &str = ".png";
/// The start of the key of a pack texture (and of an engine texture): the rest is its bare name.
const PACK_KEY_PREFIX: &str = "pack:";
/// The alpha of an opaque pixel.
const OPAQUE: u8 = 255;
/// The bytes before the size in a PNG file: the signature, the length and the name of the first chunk.
const PNG_HEADER_BYTES: usize = 16;
/// How many bytes of a PNG file hold the width and height after the header.
const PNG_SIZE_BYTES: usize = 8;

/// The size of one texture: the trimmed picture, the frame it was cut from and where the trimmed picture sits in that frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureSize {
	pub width: i32,
	pub height: i32,
	pub frame_width: i32,
	pub frame_height: i32,
	pub offset_x: i32,
	pub offset_y: i32,
}

impl TextureSize {
	/// A whole picture file: no trim, the frame is the picture.
	pub(crate) fn whole(
		width: i32,
		height: i32,
	) -> TextureSize {
		TextureSize {
			width,
			height,
			frame_width: width,
			frame_height: height,
			offset_x: 0,
			offset_y: 0,
		}
	}
}

/// The sub-textures of the interface packs by name, and the install they were read from.
#[derive(Debug, Default)]
pub struct InterfaceTextures {
	install: PathBuf,
	packed: HashMap<String, (TextureSize, TextureRegion)>,
	/// The install's picture files by lower-cased relative path, for names that are files (X4).
	files: HashMap<String, PictureId>,
	/// Every image the textures sample from: the pages of the interface packs first, then the picture files.
	pictures: Vec<PictureSource>,
	/// The pictures the engine replaces while it runs (playing videos), registered after the install was read. They are numbered from
	/// [`LIVE_PICTURE_BASE`] so a number never meets a picture of the install.
	live: Mutex<Vec<Arc<dyn LivePicture>>>,
}

/// The number of the first live picture; the pictures of the install are numbered from 0 and never reach it.
pub const LIVE_PICTURE_BASE: u32 = 0x8000_0000;

impl InterfaceTextures {
	/// Reads the sizes of the interface packs and lists the picture files below `media` of the install. A pack that is missing is skipped,
	/// so an install without the interface packs gives textures that are all missing.
	pub fn read_install(install: &Path) -> InterfaceTextures {
		let mut packed = HashMap::new();
		let mut pictures = Vec::new();
		for (name, rgb) in ENGINE_TEXTURES {
			let picture = PictureId(pictures.len() as u32);
			pictures.push(PictureSource::Solid {
				rgb,
				side: ENGINE_TEXTURE_SIDE,
			});
			let side = ENGINE_TEXTURE_SIDE as i32;
			packed.insert(
				name.to_string(),
				(
					TextureSize::whole(side, side),
					TextureRegion {
						picture,
						x: 0,
						y: 0,
						width: side,
						height: side,
					},
				),
			);
		}
		for pack in INTERFACE_PACKS {
			let Ok(pack_file) = PackFile::open(&pack_path(install, pack)) else {
				continue;
			};
			for (page_number, page) in pack_file.pages().iter().enumerate() {
				let picture = PictureId(pictures.len() as u32);
				pictures.push(PictureSource::PackPage {
					pack,
					page: page_number,
				});
				for sub in &page.sub_textures {
					packed.entry(sub.name.clone()).or_insert((
						TextureSize {
							width: sub.width,
							height: sub.height,
							frame_width: sub.frame_width,
							frame_height: sub.frame_height,
							offset_x: sub.offset_x,
							offset_y: sub.offset_y,
						},
						TextureRegion {
							picture,
							x: sub.x,
							y: sub.y,
							width: sub.width,
							height: sub.height,
						},
					));
				}
			}
		}
		let mut listed = HashMap::new();
		list_pictures(install, &install.join("media"), &mut listed);
		let mut names: Vec<String> = listed.keys().cloned().collect();
		names.sort();
		let mut files = HashMap::new();
		for name in names {
			files.insert(name.clone(), PictureId(pictures.len() as u32));
			pictures.push(PictureSource::File(listed.remove(&name).expect("the name was listed")));
		}
		InterfaceTextures {
			install: install.to_path_buf(),
			packed,
			files,
			pictures,
			live: Mutex::new(Vec::new()),
		}
	}

	/// The bare names of the pack textures that start with `prefix`, sorted.
	pub fn packed_names_starting(
		&self,
		prefix: &str,
	) -> Vec<String> {
		let mut names: Vec<String> = self.packed.keys().filter(|name| name.starts_with(prefix)).cloned().collect();
		names.sort();
		names
	}

	/// Registers a picture the engine replaces while it runs; the number it is known by.
	pub fn register_live_picture(
		&self,
		picture: Arc<dyn LivePicture>,
	) -> PictureId {
		let mut live = self.live.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		live.push(picture);
		PictureId(LIVE_PICTURE_BASE + live.len() as u32 - 1)
	}

	/// The live picture a number stands for, when it is one.
	pub fn live_picture(
		&self,
		picture: PictureId,
	) -> Option<Arc<dyn LivePicture>> {
		let index = picture.0.checked_sub(LIVE_PICTURE_BASE)? as usize;
		self.live.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(index).cloned()
	}

	/// The size of the texture a name stands for: the pack sub-texture of the bare name, else the sub-texture of the exact name, else a
	/// picture file of that relative path (X1 steps 3, 4 and 7), or none.
	pub fn size_of(
		&self,
		name: &str,
	) -> Option<TextureSize> {
		self.resolve(name).map(|texture| texture.size)
	}

	/// What a name stands for: a key that is the same for every spelling of the same texture (X7), its size and where its picture lies.
	pub fn resolve(
		&self,
		name: &str,
	) -> Option<ResolvedTexture> {
		if !name.ends_with(".txt") && !name.contains("/mods/") {
			let bare = bare_name(name);
			if let Some((size, region)) = self.packed.get(&bare) {
				return Some(ResolvedTexture {
					key: format!("pack:{bare}"),
					size: *size,
					region: *region,
				});
			}
		}
		if let Some((size, region)) = self.packed.get(name) {
			return Some(ResolvedTexture {
				key: format!("pack:{name}"),
				size: *size,
				region: *region,
			});
		}
		let key = without_dot_segments(&name.replace('\\', "/").to_ascii_lowercase());
		let picture = *self.files.get(&key)?;
		let PictureSource::File(path) = self.pictures.get(picture.0 as usize)? else {
			return None;
		};
		let size = picture_size(path)?;
		Some(ResolvedTexture {
			key: format!("file:{key}"),
			size,
			region: TextureRegion {
				picture,
				x: 0,
				y: 0,
				width: size.width,
				height: size.height,
			},
		})
	}

	/// Where the pixels of an image come from.
	pub fn picture_source(
		&self,
		picture: PictureId,
	) -> Option<&PictureSource> {
		self.pictures.get(picture.0 as usize)
	}

	/// Decodes an image: a page of an interface pack, or a picture file.
	pub fn load_picture(
		&self,
		picture: PictureId,
	) -> Result<RgbaImage, ImageError> {
		let missing = |what: &str| ImageError::Decode(format!("{what} is not available"));
		if let Some(live) = self.live_picture(picture) {
			let (width, height) = live.size();
			return Ok(RgbaImage { width, height, pixels: live.current().pixels.to_vec() });
		}
		match self.picture_source(picture).ok_or_else(|| missing("the picture"))? {
			PictureSource::File(path) => {
				let bytes = std::fs::read(path).map_err(|e| ImageError::Decode(e.to_string()))?;
				decode_png(&bytes)
			}
			PictureSource::Solid {
				rgb,
				side,
			} => Ok(solid_square(*rgb, *side)),
			PictureSource::PackPage {
				pack,
				page,
			} => {
				let pack_file = PackFile::open(&pack_path(&self.install, pack))
					.map_err(|e| ImageError::Decode(e.to_string()))?;
				let bytes =
					pack_file.page_png(*page).map_err(|e| ImageError::Decode(e.to_string()))?;
				decode_png(&bytes)
			}
		}
	}

	/// The name `getName` gives a texture (X13): the bare name of a pack texture, the absolute path of a picture file.
	pub fn name_of(
		&self,
		texture: &ResolvedTexture,
	) -> String {
		match (
			texture.key.strip_prefix(PACK_KEY_PREFIX),
			self.picture_source(texture.region.picture),
		) {
			(Some(name), _) => name.to_string(),
			(None, Some(PictureSource::File(path))) => path.to_string_lossy().into_owned(),
			_ => texture.key.clone(),
		}
	}

	/// The size of the image a picture is: a page of a pack, a picture file, or an engine square. None when it cannot be read.
	pub fn picture_dimensions(
		&self,
		picture: PictureId,
	) -> Option<(u32, u32)> {
		if let Some(live) = self.live_picture(picture) {
			return Some(live.size());
		}
		match self.picture_source(picture)? {
			PictureSource::File(path) => {
				let size = picture_size(path)?;
				Some((size.width as u32, size.height as u32))
			}
			PictureSource::Solid {
				side,
				..
			} => Some((*side, *side)),
			PictureSource::PackPage {
				pack,
				page,
			} => {
				let (file, pages) = PackFile::open(&pack_path(&self.install, pack)).ok()?.into_parts();
				let image = &pages.get(*page)?.png;
				let header_end = image.start + (PNG_HEADER_BYTES + PNG_SIZE_BYTES) as u64;
				let header = read_range(&file, &(image.start..header_end.min(image.end))).ok()?;
				let header = header.get(..PNG_HEADER_BYTES + PNG_SIZE_BYTES)?;
				let number = |at: usize| {
					u32::from_be_bytes(header[at..at + 4].try_into().expect("four bytes"))
				};
				Some((number(PNG_HEADER_BYTES), number(PNG_HEADER_BYTES + 4)))
			}
		}
	}

	/// The install the textures were read from.
	pub fn install(&self) -> &Path {
		&self.install
	}
}

/// The path without its `.` segments and with each `folder/..` pair taken out, so that two spellings of one file give one texture (X4, X7); a `..`
/// that has no folder before it stays and so finds nothing.
fn without_dot_segments(path: &str) -> String {
	let mut kept: Vec<&str> = Vec::new();
	for segment in path.split('/') {
		match segment {
			"." => {}
			".." if kept.last().is_some_and(|last| *last != "..") => {
				kept.pop();
			}
			other => kept.push(other),
		}
	}
	kept.join("/")
}

/// A square of one opaque colour.
fn solid_square(
	rgb: [u8; 3],
	side: u32,
) -> RgbaImage {
	let pixels = (0..side * side).flat_map(|_| [rgb[0], rgb[1], rgb[2], OPAQUE]).collect();
	RgbaImage {
		width: side,
		height: side,
		pixels,
	}
}

/// The name without folders and without a lower-case `.png` ending, with backslashes read as slashes (X1 step 3).
fn bare_name(name: &str) -> String {
	let slashed = name.replace('\\', "/");
	let without_ending = slashed.strip_suffix(PICTURE_SUFFIX).unwrap_or(&slashed);
	without_ending.rsplit('/').next().unwrap_or_default().to_string()
}

/// Lists the `.png` files below `folder` by their lower-cased path relative to the install.
fn list_pictures(
	install: &Path,
	folder: &Path,
	files: &mut HashMap<String, PathBuf>,
) {
	let Ok(entries) = std::fs::read_dir(folder) else {
		return;
	};
	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			list_pictures(install, &path, files);
		} else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))
			&& let Ok(relative) = path.strip_prefix(install)
		{
			files.insert(relative.to_string_lossy().to_ascii_lowercase(), path);
		}
	}
}

/// The textures the engine makes itself, registered before the packs so that they win over a pack sub-texture of the same name (X3, X17): the
/// name, the colour, and the side of the square.
const ENGINE_TEXTURES: [(&str, [u8; 3]); 2] = [("white", [255; 3]), ("black", [0; 3])];
/// The side of the engine's own textures (X17).
const ENGINE_TEXTURE_SIDE: u32 = 32;

/// The size of a PNG file, read from its header.
fn picture_size(path: &Path) -> Option<TextureSize> {
	use std::io::Read;
	let mut header = [0u8; PNG_HEADER_BYTES + PNG_SIZE_BYTES];
	std::fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
	let number = |at: usize| i32::from_be_bytes(header[at..at + 4].try_into().expect("four bytes"));
	Some(TextureSize::whole(number(PNG_HEADER_BYTES), number(PNG_HEADER_BYTES + 4)))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_bare_name_drops_folders_and_a_lower_case_ending() {
		assert_eq!(bare_name("media/ui/Foo.png"), "Foo");
		assert_eq!(bare_name("media\\ui\\Foo.png"), "Foo");
		assert_eq!(bare_name("Foo"), "Foo");
		assert_eq!(bare_name("Foo.PNG"), "Foo.PNG");
	}

	#[test]
	fn two_spellings_of_one_path_meet_and_a_leading_parent_stays() {
		assert_eq!(without_dot_segments("media/../media/ui/circle.png"), "media/ui/circle.png");
		assert_eq!(without_dot_segments("media/./ui/a.png"), "media/ui/a.png");
		assert_eq!(without_dot_segments("../etc/passwd"), "../etc/passwd");
	}

	#[test]
	fn a_picture_file_gives_its_header_size() {
		let folder =
			std::env::temp_dir().join(format!("pz-assets-textures-{}", std::process::id()));
		std::fs::create_dir_all(folder.join("media/ui")).unwrap();
		let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
		bytes.extend_from_slice(b"IHDR");
		bytes.extend_from_slice(&48i32.to_be_bytes());
		bytes.extend_from_slice(&20i32.to_be_bytes());
		std::fs::write(folder.join("media/ui/Plain_Name.png"), bytes).unwrap();
		let textures = InterfaceTextures::read_install(&folder);
		let size = textures
			.size_of("media/UI/plain_name.png")
			.expect("a file matches without regard to case");
		assert_eq!((size.width, size.height), (48, 20));
		assert_eq!(textures.size_of("media/ui/missing.png"), None);
		std::fs::remove_dir_all(&folder).unwrap();
	}
}
