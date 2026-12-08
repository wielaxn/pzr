//! Sprite images by name, decoded from the packs when first needed.

use std::collections::{BTreeMap, HashSet};

use crate::fast_hash::FastMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pz_assets::{SubTexture, SubTextureRef, TexturePacks, cut_sub_textures};

use super::cut_masks::{CutMasks, MaskPart};
use super::depth_source::{DepthAssignments, DepthSheets, DepthWish, SpriteDepth};
use crate::models::ModelPicture;

/// Decoding more pages side by side than this gains little and takes the cores of the rest of the game. A decoded page is about 4 MB, so
/// this also bounds the pages in flight at a few tens of MB.
const MAX_DECODE_THREADS: usize = 8;

/// The pixels of the sprites asked for from one page, by the sprite's place in the page's list; `None` for a sprite that could not be cut.
type CutSprites = Vec<(SubTextureRef, Option<Vec<u8>>)>;

/// Reads a page's image from its pack and cuts the wanted sprites out of it row by row, so the page is never held whole. A page that cannot
/// be read or decoded has no sprites.
// pzr:opt D390 a page is decoded row by row for the sprites asked for and dropped, not cut into every sprite and kept (276 render_scene shots byte for byte equal)
fn cut_wanted(
	packs: &TexturePacks,
	page: usize,
	wanted: &[usize],
) -> CutSprites {
	let at = |sub| SubTextureRef {
		page,
		sub,
	};
	let textures: Vec<&SubTexture> = wanted.iter().map(|&sub| packs.sub_texture(at(sub))).collect();
	let cut = packs.page_png(page).ok().and_then(|png| cut_sub_textures(&png, &textures).ok());
	let mut cut = cut.unwrap_or_else(|| vec![None; wanted.len()]).into_iter();
	wanted.iter().map(|&sub| (at(sub), cut.next().flatten())).collect()
}

/// The sub-textures asked for, grouped by page.
fn wanted_by_page(pending: &[(&str, SubTextureRef)]) -> BTreeMap<usize, Vec<usize>> {
	let mut wanted: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
	for (_, at) in pending {
		wanted.entry(at.page).or_default().push(at.sub);
	}
	for subs in wanted.values_mut() {
		subs.sort_unstable();
		subs.dedup();
	}
	wanted
}

/// A sprite's trimmed image with its place inside the untrimmed frame.
#[derive(Debug, Clone)]
pub struct SpriteImage {
	pub name: String,
	pub width: u32,
	pub height: u32,
	/// Where the trimmed image sits inside its frame (pixels from the frame's top-left).
	pub offset: (i32, i32),
	pub frame: (i32, i32),
	/// Straight-alpha RGBA, rows from the top.
	pub rgba: Vec<u8>,
	/// One depth level per pixel (draw-order.md D1), `None` when the sprite has no depth picture. Level 0 means "not drawn" except at
	/// the pixels of `drawn_at_zero`.
	pub depth: Option<Vec<u8>>,
	/// The pixels (row times width plus column, ascending) the depth picture draws at level 0, the nearest.
	pub drawn_at_zero: Vec<u32>,
}

/// The sprites of an install's tile packs and their depth pictures.
pub struct SpriteLibrary {
	packs: TexturePacks,
	assignments: DepthAssignments,
	depth_sheets: DepthSheets,
	masks: CutMasks,
	images: FastMap<String, Option<Arc<SpriteImage>>>,
	/// Packs that could not be read, for the run's manifest.
	pub problems: Vec<String>,
}

impl SpriteLibrary {
	/// Reads the packs, the depth assignments and the depth pictures of an install.
	pub fn open(install: &Path) -> SpriteLibrary {
		SpriteLibrary::with_packs(TexturePacks::open(install), install)
	}

	/// Opens the depth assignments and the depth pictures of an install over packs the assets plugin has read.
	pub fn with_packs(
		packs: TexturePacks,
		install: &Path,
	) -> SpriteLibrary {
		let problems = packs.problems().to_vec();
		SpriteLibrary {
			packs,
			assignments: DepthAssignments::open(install),
			depth_sheets: DepthSheets::open(install),
			masks: CutMasks::open(install),
			images: FastMap::default(),
			problems,
		}
	}

	/// Loads every named sprite not loaded yet. The pages they are on are read and decoded side by side on the machine's cores; each page is
	/// decoded once for all the sprites asked for from it and dropped at once, so only the sprites themselves stay in memory. Names with no
	/// sub-texture stay missing.
	pub fn load<'a>(
		&mut self,
		names: impl IntoIterator<Item = &'a str>,
	) {
		let mut pending: Vec<(&str, SubTextureRef)> = Vec::new();
		let mut queued: HashSet<&str> = HashSet::new();
		for name in names {
			if self.images.contains_key(name) || !queued.insert(name) {
				continue;
			}
			match self.packs.find(name) {
				Some(at) => pending.push((name, at)),
				None => {
					self.images.insert(name.to_owned(), None);
				}
			}
		}
		let mut cut = self.cut_sprites(wanted_by_page(&pending));
		let mut with_pixels: Vec<(&str, SubTextureRef, Vec<u8>)> = Vec::new();
		for (name, at) in pending {
			match cut.remove(&at).flatten() {
				Some(rgba) => with_pixels.push((name, at, rgba)),
				None => {
					self.images.insert(name.to_owned(), None);
				}
			}
		}
		let depth = self.depth_levels_of(&with_pixels);
		for ((name, at, rgba), depth) in with_pixels.into_iter().zip(depth) {
			let image = self.image_from(name, at, rgba, depth);
			self.images.insert(name.to_owned(), image.map(Arc::new));
		}
	}

	/// Cuts the wanted sprites out of their pages, on up to [`MAX_DECODE_THREADS`] threads.
	fn cut_sprites(
		&self,
		wanted: BTreeMap<usize, Vec<usize>>,
	) -> FastMap<SubTextureRef, Option<Vec<u8>>> {
		let pages: Vec<(usize, Vec<usize>)> = wanted.into_iter().collect();
		if pages.is_empty() {
			return FastMap::default();
		}
		let next = AtomicUsize::new(0);
		let workers = std::thread::available_parallelism()
			.map_or(1, usize::from)
			.min(MAX_DECODE_THREADS)
			.min(pages.len());
		let packs = &self.packs;
		std::thread::scope(|scope| {
			let handles: Vec<_> = (0..workers)
				.map(|_| {
					scope.spawn(|| {
						let mut done = Vec::new();
						while let Some((page, subs)) =
							pages.get(next.fetch_add(1, Ordering::Relaxed))
						{
							done.extend(cut_wanted(packs, *page, subs));
						}
						done
					})
				})
				.collect();
			handles.into_iter().flat_map(|handle| handle.join().unwrap_or_default()).collect()
		})
	}

	/// The depth levels of the cut sprites, from the depth pictures of their tilesets: each picture is read once for all of them.
	fn depth_levels_of(
		&mut self,
		sprites: &[(&str, SubTextureRef, Vec<u8>)],
	) -> Vec<Option<SpriteDepth>> {
		let wishes: Vec<DepthWish<'_>> = sprites
			.iter()
			.map(|(name, at, _)| {
				let texture = self.packs.sub_texture(*at);
				DepthWish {
					depth_source: self.assignments.source_of(name),
					offset: (texture.offset_x, texture.offset_y),
					size: (texture.width.max(0) as u32, texture.height.max(0) as u32),
					frame: (texture.frame_width, texture.frame_height),
				}
			})
			.collect();
		self.depth_sheets.depths_for(&wishes)
	}

	/// The image of a sprite whose pixels were cut and whose depth levels were read.
	fn image_from(
		&self,
		name: &str,
		at: SubTextureRef,
		rgba: Vec<u8>,
		depth: Option<SpriteDepth>,
	) -> Option<SpriteImage> {
		let texture = self.packs.sub_texture(at);
		let (width, height) =
			(u32::try_from(texture.width).ok()?, u32::try_from(texture.height).ok()?);
		let (levels, drawn_at_zero) = match depth {
			Some(depth) => (Some(depth.levels), depth.drawn_at_zero),
			None => (None, Vec::new()),
		};
		Some(SpriteImage {
			name: name.to_owned(),
			width,
			height,
			offset: (texture.offset_x, texture.offset_y),
			frame: (texture.frame_width, texture.frame_height),
			rgba,
			depth: levels,
			drawn_at_zero,
		})
	}

	/// Makes the cut-down version of a loaded sprite (cutaway.md C9) and returns its name; the sprite's own name when it is not loaded
	/// or the masks are missing. `parts` say which mask block covers which columns of the sprite's frame.
	pub fn cut_version(
		&mut self,
		name: &str,
		parts: &[MaskPart],
	) -> String {
		let cut_name = format!("{name}@cut{}", describe(parts));
		if self.images.contains_key(&cut_name) {
			return cut_name;
		}
		let cut = self
			.get(name)
			.filter(|_| self.masks.is_available())
			.map(|image| Arc::new(self.masks.cut(&image, parts, cut_name.clone())));
		match cut {
			Some(image) => {
				self.images.insert(cut_name.clone(), Some(image));
				cut_name
			}
			None => name.to_owned(),
		}
	}

	/// A loaded sprite repainted with the left-to-right mirror of another (objects.md D2a: the closed west-edge door keeps its own shape,
	/// alpha and depth picture and takes the colours of the closed north-edge door turned round), the mirror moved `shift_left` pixels to
	/// the left. Where the mirror has no colour the sprite keeps its own. Returns the new sprite's name, or the sprite's own name when
	/// either is not loaded. The mirror turns about the middle of the frame, which is the middle of the tile's diamond.
	pub fn repainted_with_mirror_of(
		&mut self,
		name: &str,
		picture: &str,
		shift_left: i32,
	) -> String {
		let repainted_name = format!("{name}{REPAINT_SUFFIX}{picture}@{shift_left}");
		if self.images.contains_key(&repainted_name) {
			return repainted_name;
		}
		let (Some(own), Some(source)) = (self.get(name), self.get(picture)) else {
			return name.to_owned();
		};
		let mirror = mirror_left_to_right(&source, shift_left);
		let image = repaint(&own, &mirror, repainted_name.clone());
		self.images.insert(repainted_name.clone(), Some(Arc::new(image)));
		repainted_name
	}

	/// A loaded sprite replaced by the picture the stock's model camera makes of its tile (objects.md D2a, models-scene.md MS22), under a new
	/// name. The picture is the model's own: its colours, its shape (a gate of two squares reaches into the next one) and the depth of its
	/// surface at each pixel, not the flat sprite's (a flat sprite has none, and the floors of the squares in front cut it). Returns the
	/// sprite's own name when it is not loaded or the model cannot be drawn; either answer is remembered.
	pub fn drawn_from_model(
		&mut self,
		name: &str,
		draw: impl FnOnce() -> Option<ModelPicture>,
	) -> String {
		let modelled_name = format!("{name}{MODEL_SUFFIX}");
		if let Some(made) = self.images.get(&modelled_name) {
			return if made.is_some() {
				modelled_name
			} else {
				name.to_owned()
			};
		}
		let image = self.get(name).and_then(|own| {
			let picture = draw()?;
			Some(SpriteImage {
				name: modelled_name.clone(),
				width: picture.width,
				height: picture.height,
				offset: picture.offset,
				frame: own.frame,
				depth: Some(picture.depth),
				drawn_at_zero: Vec::new(),
				rgba: picture.rgba,
			})
		});
		let kept = image.is_some();
		self.images.insert(modelled_name.clone(), image.map(Arc::new));
		if kept {
			modelled_name
		} else {
			name.to_owned()
		}
	}

	/// Makes the sprite of a picture drawn for it alone (a floor item's model, `floor_items`), under its own name, unless the name has an image or
	/// a remembered failure already. The picture lies in the frame of a tile sprite. Returns whether the name now has an image.
	pub fn drawn_alone(
		&mut self,
		name: &str,
		draw: impl FnOnce() -> Option<ModelPicture>,
	) -> bool {
		if let Some(made) = self.images.get(name) {
			return made.is_some();
		}
		let image = draw().map(|picture| SpriteImage {
			name: name.to_owned(),
			width: picture.width,
			height: picture.height,
			offset: picture.offset,
			frame: TILE_FRAME,
			depth: Some(picture.depth),
			drawn_at_zero: Vec::new(),
			rgba: picture.rgba,
		});
		let kept = image.is_some();
		self.images.insert(name.to_owned(), image.map(Arc::new));
		kept
	}

	/// A loaded sprite; `None` when the name has no image (or was not loaded).
	pub fn get(
		&self,
		name: &str,
	) -> Option<Arc<SpriteImage>> {
		self.images.get(name).cloned().flatten()
	}
}

/// The frame of a tile sprite (projection.md S1): 128 by 256 pixels, the middle of the tile's diamond at (64, 224).
const TILE_FRAME: (i32, i32) = (128, 256);
/// The suffix of the name of a sprite replaced by the picture of its model.
const MODEL_SUFFIX: &str = "@model";
/// The suffix of the name of a sprite repainted with a mirrored picture.
const REPAINT_SUFFIX: &str = "@repaint:";
/// Opaque enough to give its colour to a sprite: any alpha above zero.
const NO_COLOUR_ALPHA: u8 = 0;

/// The sprite turned left to right about the middle of its frame, then moved `shift_left` pixels to the left; the depth picture turns too.
fn mirror_left_to_right(
	image: &SpriteImage,
	shift_left: i32,
) -> SpriteImage {
	let (width, height) = (image.width as usize, image.height as usize);
	let flip_rows = |values: &[u8], per_pixel: usize| -> Vec<u8> {
		let mut out = Vec::with_capacity(values.len());
		for row in values.chunks(width * per_pixel).take(height) {
			for pixel in row.chunks(per_pixel).rev() {
				out.extend_from_slice(pixel);
			}
		}
		out
	};
	SpriteImage {
		name: image.name.clone(),
		width: image.width,
		height: image.height,
		offset: (
			image.frame.0 - (image.offset.0 + image.width as i32) - shift_left,
			image.offset.1,
		),
		frame: image.frame,
		rgba: flip_rows(&image.rgba, 4),
		depth: image.depth.as_ref().map(|depth| flip_rows(depth, 1)),
		drawn_at_zero: turned_places(&image.drawn_at_zero, image.width),
	}
}

/// The places of pixels in a picture `width` pixels wide after the picture is turned left to right, ascending again.
fn turned_places(
	places: &[u32],
	width: u32,
) -> Vec<u32> {
	let mut turned: Vec<u32> = places
		.iter()
		.map(|&place| {
			let (row, column) = (place / width, place % width);
			row * width + (width - 1 - column)
		})
		.collect();
	turned.sort_unstable();
	turned
}

/// `own` with the colour of every pixel that `colours` covers taken from `colours`; alpha and depth stay `own`'s.
fn repaint(
	own: &SpriteImage,
	colours: &SpriteImage,
	name: String,
) -> SpriteImage {
	let mut rgba = own.rgba.clone();
	for row in 0..own.height as i32 {
		for column in 0..own.width as i32 {
			let frame_x = own.offset.0 + column;
			let frame_y = own.offset.1 + row;
			let (source_x, source_y) = (frame_x - colours.offset.0, frame_y - colours.offset.1);
			let inside = (0..colours.width as i32).contains(&source_x)
				&& (0..colours.height as i32).contains(&source_y);
			if !inside {
				continue;
			}
			let from = (source_y as usize * colours.width as usize + source_x as usize) * 4;
			let to = (row as usize * own.width as usize + column as usize) * 4;
			if colours.rgba[from + 3] > NO_COLOUR_ALPHA {
				rgba[to..to + 3].copy_from_slice(&colours.rgba[from..from + 3]);
			}
		}
	}
	SpriteImage {
		name,
		rgba,
		..own.clone()
	}
}

/// A name for a set of mask parts, so each version of a sprite is made once.
fn describe(parts: &[MaskPart]) -> String {
	parts
		.iter()
		.map(|(pick, (from, to))| {
			format!("{}-{from}-{to}", pick.map_or("0".to_owned(), |p| p.label()))
		})
		.collect::<Vec<_>>()
		.join("+")
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A 2 by 1 sprite in a 8 by 4 frame, left pixel red, right pixel blue, at frame column 1.
	fn two_pixels(
		name: &str,
		left: [u8; 4],
		right: [u8; 4],
	) -> SpriteImage {
		SpriteImage {
			name: name.to_owned(),
			width: 2,
			height: 1,
			offset: (1, 0),
			frame: (8, 4),
			rgba: [left, right].concat(),
			depth: Some(vec![10, 20]),
			drawn_at_zero: Vec::new(),
		}
	}

	#[test]
	fn sprites_asked_for_are_grouped_by_page_without_repeats() {
		let at = |page, sub| SubTextureRef {
			page,
			sub,
		};
		let pending = [("a", at(2, 5)), ("b", at(1, 9)), ("c", at(2, 3)), ("d", at(2, 5))];
		let wanted = wanted_by_page(&pending);
		assert_eq!(wanted.get(&1), Some(&vec![9]));
		assert_eq!(wanted.get(&2), Some(&vec![3, 5]));
		assert_eq!(wanted.len(), 2);
	}

	#[test]
	fn names_that_no_pack_holds_stay_missing_and_are_remembered() {
		let mut library = SpriteLibrary::with_packs(
			TexturePacks::open(Path::new("no install here")),
			Path::new("no install here"),
		);
		library.load(["no_such_sprite_0", "no_such_sprite_0"]);
		assert!(library.get("no_such_sprite_0").is_none());
		assert!(library.images.contains_key("no_such_sprite_0"));
	}

	#[test]
	fn a_mirror_turns_the_pixels_drawn_at_level_zero_with_the_picture() {
		let mut image = two_pixels("a", [255, 0, 0, 255], [0, 0, 255, 255]);
		image.drawn_at_zero = vec![0];
		assert_eq!(mirror_left_to_right(&image, 0).drawn_at_zero, vec![1]);
		assert_eq!(turned_places(&[0, 2, 3, 4], 3), vec![0, 2, 4, 5]);
	}

	#[test]
	fn a_mirror_turns_the_picture_and_its_depth_about_the_middle_of_the_frame() {
		let image = two_pixels("a", [255, 0, 0, 255], [0, 0, 255, 255]);
		let mirror = mirror_left_to_right(&image, 0);
		assert_eq!(mirror.offset, (5, 0));
		assert_eq!(mirror.rgba, [[0, 0, 255, 255], [255, 0, 0, 255]].concat());
		assert_eq!(mirror.depth, Some(vec![20, 10]));
		assert_eq!(mirror_left_to_right(&image, 2).offset, (3, 0));
	}

	#[test]
	fn a_repainted_sprite_keeps_its_shape_and_takes_colours_where_the_mirror_has_some() {
		let own = two_pixels("own", [9, 9, 9, 200], [8, 8, 8, 255]);
		// The mirror covers only the own sprite's right pixel (frame column 2), with an opaque green.
		let colours = SpriteImage {
			width: 1,
			offset: (2, 0),
			rgba: vec![0, 255, 0, 255],
			depth: None,
			..two_pixels("colours", [0; 4], [0; 4])
		};
		let repainted = repaint(&own, &colours, "new".to_owned());
		assert_eq!(repainted.rgba, [[9, 9, 9, 200], [0, 255, 0, 255]].concat());
		assert_eq!(repainted.depth, own.depth);
		assert_eq!(repainted.offset, own.offset);
	}

	fn model_picture(
		offset: (i32, i32),
		width: u32,
		height: u32,
	) -> ModelPicture {
		ModelPicture {
			width,
			height,
			offset,
			rgba: [10, 20, 30, 255].repeat((width * height) as usize),
			depth: vec![77; (width * height) as usize],
		}
	}

	fn library_with(sprite: SpriteImage) -> SpriteLibrary {
		let mut library = SpriteLibrary::with_packs(
			TexturePacks::open(Path::new("no install here")),
			Path::new("no install here"),
		);
		library.images.insert(sprite.name.clone(), Some(Arc::new(sprite)));
		library
	}

	#[test]
	fn a_model_picture_replaces_the_flat_sprite_with_its_own_shape_and_depth() {
		let flat = SpriteImage {
			name: "gate".to_owned(),
			width: 4,
			height: 4,
			offset: (10, 20),
			frame: (128, 256),
			rgba: [1, 2, 3, 255].repeat(16),
			depth: None,
			drawn_at_zero: Vec::new(),
		};
		let mut library = library_with(flat);
		let name = library.drawn_from_model("gate", || Some(model_picture((11, 20), 4, 4)));
		assert_eq!(name, "gate@model");
		let image = library.get(&name).expect("the replacement is stored");
		assert_eq!((image.width, image.offset, image.frame), (4, (11, 20), (128, 256)));
		assert_eq!(
			image.depth.as_deref(),
			Some(&[77u8; 16][..]),
			"the depth is the model's, though the flat sprite had none"
		);
	}

	#[test]
	fn a_model_that_cannot_be_drawn_leaves_the_flat_sprite_and_the_try_is_remembered() {
		let flat = SpriteImage {
			name: "gate".to_owned(),
			width: 4,
			height: 4,
			offset: (10, 20),
			frame: (128, 256),
			rgba: [1, 2, 3, 255].repeat(16),
			depth: None,
			drawn_at_zero: Vec::new(),
		};
		let mut library = library_with(flat);
		assert_eq!(library.drawn_from_model("gate", || None), "gate");
		let mut asked_again = false;
		let again = library.drawn_from_model("gate", || {
			asked_again = true;
			Some(model_picture((11, 20), 4, 4))
		});
		assert_eq!(again, "gate");
		assert!(!asked_again, "the model is not drawn again for a sprite whose drawing failed");
	}
}
