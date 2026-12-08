//! One atlas holding the colour and the depth of every sprite a frame draws.
//!
//! A picture whose sprites do not fit one atlas is cut into runs of draws that each get an atlas of their own (`atlas_split`); the
//! limits of one atlas are [`AtlasLimits`].

use std::fmt;

/// Pixels of clamped border around each sprite, so scaled sampling does not pick up a neighbour.
pub const ATLAS_PADDING: u32 = 1;
const ATLAS_WIDTH: u32 = 4096;
const ATLAS_MAX_HEIGHT: u32 = 8192;
const RGBA_BYTES: usize = 4;

/// The size one atlas may have: its width, and the height it may grow to (the height is rounded up to a power of two).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasLimits {
	pub width: u32,
	pub max_height: u32,
}

impl AtlasLimits {
	/// What the atlas of a harness frame may be: 4096 wide, up to 8192 tall.
	pub const HARNESS: AtlasLimits = AtlasLimits {
		width: ATLAS_WIDTH,
		max_height: ATLAS_MAX_HEIGHT,
	};

	/// The limits of a whole atlas on a GPU whose textures may be `side` texels on a side: the harness's, cut down to the side.
	pub fn within_side(side: u32) -> AtlasLimits {
		AtlasLimits {
			width: ATLAS_WIDTH.min(side),
			max_height: ATLAS_MAX_HEIGHT.min(side),
		}
	}

	/// Whether a sprite of `width` by `height` fits an empty atlas of these limits, with its border.
	pub fn can_hold(
		&self,
		width: u32,
		height: u32,
	) -> bool {
		width + ATLAS_PADDING * 2 <= self.width && height + ATLAS_PADDING * 2 <= self.max_height
	}
}

/// A sprite's place in the atlas, in texels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasRect {
	pub x: u32,
	pub y: u32,
	pub width: u32,
	pub height: u32,
}

/// The sprites do not fit one atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasError {
	pub needed_height: u32,
	pub max_height: u32,
}

impl fmt::Display for AtlasError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		write!(
			f,
			"the sprites need an atlas {} texels tall, more than {}",
			self.needed_height, self.max_height
		)
	}
}

impl std::error::Error for AtlasError {}

/// Bytes of one depth texel: the level, then 255 where the texel is drawn at all and 0 where it is not (level 0 alone does not say, as a
/// texel can be drawn at level 0).
pub const DEPTH_TEXEL_BYTES: usize = 2;
/// The "drawn" byte of a depth texel that is drawn.
const DEPTH_DRAWN: u8 = 255;

/// Colour (RGBA, straight alpha) and depth ([`DEPTH_TEXEL_BYTES`] per texel) side by side at the same texel positions.
#[derive(Debug, Clone)]
pub struct Atlas {
	pub width: u32,
	pub height: u32,
	pub rgba: Vec<u8>,
	pub depth: Vec<u8>,
}

/// A sprite to place: its size and pixels.
pub struct AtlasEntry<'a> {
	pub width: u32,
	pub height: u32,
	pub rgba: &'a [u8],
	pub depth: Option<&'a [u8]>,
	/// The pixels (ascending) drawn at depth level 0; any other pixel of `depth` is drawn where its level is above 0.
	pub drawn_at_zero: &'a [u32],
}

impl AtlasEntry<'_> {
	/// The depth texel of pixel `source`: its level and whether it is drawn; nothing for a sprite without a depth picture.
	fn depth_texel(
		&self,
		source: usize,
	) -> [u8; DEPTH_TEXEL_BYTES] {
		let Some(levels) = self.depth else {
			return [0, 0];
		};
		let level = levels[source];
		let drawn = level > 0 || self.drawn_at_zero.binary_search(&(source as u32)).is_ok();
		[level, u8::from(drawn) * DEPTH_DRAWN]
	}
}

impl Atlas {
	/// Packs the entries in rows (tallest first) and returns the atlas with each entry's rect, in entry order.
	pub fn pack(entries: &[AtlasEntry<'_>]) -> Result<(Atlas, Vec<AtlasRect>), AtlasError> {
		Atlas::pack_within(entries, AtlasLimits::HARNESS)
	}

	/// [`Atlas::pack`] for an atlas of at most the given size.
	pub fn pack_within(
		entries: &[AtlasEntry<'_>],
		limits: AtlasLimits,
	) -> Result<(Atlas, Vec<AtlasRect>), AtlasError> {
		let sizes: Vec<(u32, u32)> = entries.iter().map(|e| (e.width, e.height)).collect();
		let rects = place_in_rows(&sizes, limits)?;
		let height = rects
			.iter()
			.map(|r| r.y + r.height + ATLAS_PADDING)
			.max()
			.unwrap_or(1)
			.next_power_of_two();
		let mut atlas = Atlas {
			width: limits.width,
			height,
			rgba: vec![0; (limits.width * height) as usize * RGBA_BYTES],
			depth: vec![0; (limits.width * height) as usize * DEPTH_TEXEL_BYTES],
		};
		for (entry, rect) in entries.iter().zip(&rects) {
			atlas.paint(entry, rect);
		}
		Ok((atlas, rects))
	}

	/// Copies a sprite in and extends its edge colour one texel outward, fully transparent.
	fn paint(
		&mut self,
		entry: &AtlasEntry<'_>,
		rect: &AtlasRect,
	) {
		let (w, h) = (entry.width as i64, entry.height as i64);
		let pad = i64::from(ATLAS_PADDING);
		for row in -pad..h + pad {
			for column in -pad..w + pad {
				let source = (row.clamp(0, h - 1) * w + column.clamp(0, w - 1)) as usize;
				let inside = (0..h).contains(&row) && (0..w).contains(&column);
				let target = ((i64::from(rect.y) + row) * i64::from(self.width)
					+ i64::from(rect.x)
					+ column) as usize;
				let mut pixel = [0u8; RGBA_BYTES];
				pixel.copy_from_slice(&entry.rgba[source * RGBA_BYTES..(source + 1) * RGBA_BYTES]);
				if !inside {
					pixel[3] = 0;
				}
				self.rgba[target * RGBA_BYTES..(target + 1) * RGBA_BYTES].copy_from_slice(&pixel);
				if inside {
					self.depth[target * DEPTH_TEXEL_BYTES..(target + 1) * DEPTH_TEXEL_BYTES]
						.copy_from_slice(&entry.depth_texel(source));
				}
			}
		}
	}
}

/// Shelf packing: sprites sorted by height, placed left to right, a new row when the width is used up.
pub fn place_in_rows(
	sizes: &[(u32, u32)],
	limits: AtlasLimits,
) -> Result<Vec<AtlasRect>, AtlasError> {
	let mut order: Vec<usize> = (0..sizes.len()).collect();
	order.sort_by_key(|&i| std::cmp::Reverse(sizes[i].1));
	let mut rects = vec![
		AtlasRect {
			x: 0,
			y: 0,
			width: 0,
			height: 0
		};
		sizes.len()
	];
	let (mut x, mut y, mut row_height) = (ATLAS_PADDING, ATLAS_PADDING, 0);
	for i in order {
		let (w, h) = sizes[i];
		if x + w + ATLAS_PADDING > limits.width {
			x = ATLAS_PADDING;
			y += row_height + ATLAS_PADDING * 2;
			row_height = 0;
		}
		rects[i] = AtlasRect {
			x,
			y,
			width: w,
			height: h,
		};
		x += w + ATLAS_PADDING * 2;
		row_height = row_height.max(h);
	}
	let needed = y + row_height + ATLAS_PADDING;
	let too_wide = sizes.iter().any(|&(w, _)| w + ATLAS_PADDING * 2 > limits.width);
	if needed > limits.max_height || too_wide {
		Err(AtlasError {
			needed_height: needed,
			max_height: limits.max_height,
		})
	} else {
		Ok(rects)
	}
}

/// Shelf heights are rounded up to a multiple of this, so a shelf serves sprites of nearly the same height.
const SHELF_HEIGHT_STEP: u32 = 16;
/// A sprite may stand on a shelf taller than itself by up to this share of its height (one in this many), but at least two steps: a tall
/// sprite of a height of its own then does not take a whole shelf for itself.
const SHELF_SLACK_DIVISOR: u32 = 4;

/// The new pixels of one sprite for a persistent atlas: the sprite grown by [`ATLAS_PADDING`] on every side, to be written at
/// `(rect.x - ATLAS_PADDING, rect.y - ATLAS_PADDING)`.
#[derive(Debug, Clone)]
pub struct AtlasUpload {
	pub rect: AtlasRect,
	pub rgba: Vec<u8>,
	/// [`DEPTH_TEXEL_BYTES`] bytes a texel.
	pub depth: Vec<u8>,
}

/// What a frame adds to the persistent atlas. `generation` changes when the atlas started over: the picture memory has to be
/// cleared and every sprite of the frame is in `uploads`.
#[derive(Debug, Clone)]
pub struct AtlasDelta {
	pub generation: u64,
	pub width: u32,
	pub height: u32,
	pub uploads: Vec<AtlasUpload>,
}

/// One row of sprites of nearly the same height.
struct Shelf {
	top: u32,
	height: u32,
	next_x: u32,
}

/// Gives sprites a place in one atlas that stays for the whole run. A sprite is placed (and its pixels produced) once, when it is
/// first asked for.
pub struct AtlasPacker {
	width: u32,
	height: u32,
	shelves: Vec<Shelf>,
	next_shelf_top: u32,
	places: crate::fast_hash::FastMap<String, AtlasRect>,
	generation: u64,
	/// The sprites too large for any atlas that were reported already.
	skipped: std::collections::HashSet<String>,
}

impl AtlasPacker {
	pub fn new(
		width: u32,
		height: u32,
	) -> AtlasPacker {
		AtlasPacker {
			width,
			height,
			shelves: Vec::new(),
			next_shelf_top: ATLAS_PADDING,
			places: crate::fast_hash::FastMap::default(),
			generation: 0,
			skipped: std::collections::HashSet::new(),
		}
	}

	/// Remembers that a sprite too large for any atlas is left out; true the first time for this name.
	pub fn note_skipped(
		&mut self,
		name: &str,
	) -> bool {
		self.skipped.insert(name.to_owned())
	}

	pub fn generation(&self) -> u64 {
		self.generation
	}

	pub fn size(&self) -> (u32, u32) {
		(self.width, self.height)
	}

	/// Forgets every place; the next sprites start at the top again.
	pub fn start_over(&mut self) {
		self.shelves.clear();
		self.next_shelf_top = ATLAS_PADDING;
		self.places.clear();
		self.generation += 1;
	}

	/// The place of a sprite already in the atlas.
	pub fn place_of(
		&self,
		name: &str,
	) -> Option<AtlasRect> {
		self.places.get(name).copied()
	}

	/// Finds room for a sprite of `width` by `height` and remembers it under `name`; `None` when the atlas is full.
	pub fn reserve(
		&mut self,
		name: &str,
		width: u32,
		height: u32,
	) -> Option<AtlasRect> {
		let (x, y) = self.find_room(width, height)?;
		let rect = AtlasRect {
			x,
			y,
			width,
			height,
		};
		self.places.insert(name.to_owned(), rect);
		Some(rect)
	}

	fn find_room(
		&mut self,
		width: u32,
		height: u32,
	) -> Option<(u32, u32)> {
		let step = width + ATLAS_PADDING * 2;
		let atlas_width = self.width;
		let tallest_wanted = height + (height / SHELF_SLACK_DIVISOR).max(SHELF_HEIGHT_STEP * 2);
		let fits = |shelf: &Shelf| {
			shelf.height >= height
				&& shelf.height < tallest_wanted
				&& shelf.next_x + step <= atlas_width
		};
		if let Some(shelf) =
			self.shelves.iter_mut().filter(|s| fits(s)).min_by_key(|shelf| shelf.height)
		{
			let at = (shelf.next_x, shelf.top);
			shelf.next_x += step;
			return Some(at);
		}
		let shelf_height = height.div_ceil(SHELF_HEIGHT_STEP) * SHELF_HEIGHT_STEP;
		let top = self.next_shelf_top;
		if step + ATLAS_PADDING > self.width {
			return None;
		}
		if top + shelf_height + ATLAS_PADDING > self.height {
			return self.find_room_on_taller_shelf(width, height);
		}
		self.next_shelf_top = top + shelf_height + ATLAS_PADDING * 2;
		self.shelves.push(Shelf {
			top,
			height: shelf_height,
			next_x: ATLAS_PADDING + step,
		});
		Some((ATLAS_PADDING, top))
	}

	/// With no room for a new shelf, a sprite may stand on any shelf at least as tall as it that has width left: wasteful, but better than
	/// starting the atlas over while there is room.
	fn find_room_on_taller_shelf(
		&mut self,
		width: u32,
		height: u32,
	) -> Option<(u32, u32)> {
		let step = width + ATLAS_PADDING * 2;
		let atlas_width = self.width;
		let shelf = self
			.shelves
			.iter_mut()
			.filter(|s| s.height >= height && s.next_x + step <= atlas_width)
			.min_by_key(|s| s.height)?;
		let at = (shelf.next_x, shelf.top);
		shelf.next_x += step;
		Some(at)
	}
}

/// The pixels of a sprite with its clamped, fully transparent border, ready to be written into an atlas.
pub fn upload_of(
	entry: &AtlasEntry<'_>,
	rect: AtlasRect,
) -> AtlasUpload {
	let (w, h) = (i64::from(entry.width), i64::from(entry.height));
	let pad = i64::from(ATLAS_PADDING);
	let block_width = (w + 2 * pad) as usize;
	let block_height = (h + 2 * pad) as usize;
	let mut rgba = vec![0u8; block_width * block_height * RGBA_BYTES];
	let mut depth = vec![0u8; block_width * block_height * DEPTH_TEXEL_BYTES];
	for row in -pad..h + pad {
		for column in -pad..w + pad {
			let source = (row.clamp(0, h - 1) * w + column.clamp(0, w - 1)) as usize;
			let inside = (0..h).contains(&row) && (0..w).contains(&column);
			let target = ((row + pad) as usize) * block_width + (column + pad) as usize;
			let pixel = &entry.rgba[source * RGBA_BYTES..(source + 1) * RGBA_BYTES];
			rgba[target * RGBA_BYTES..(target + 1) * RGBA_BYTES].copy_from_slice(pixel);
			if !inside {
				rgba[target * RGBA_BYTES + 3] = 0;
			} else {
				depth[target * DEPTH_TEXEL_BYTES..(target + 1) * DEPTH_TEXEL_BYTES]
					.copy_from_slice(&entry.depth_texel(source));
			}
		}
	}
	AtlasUpload {
		rect,
		rgba,
		depth,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn solid(
		width: u32,
		height: u32,
		rgba: [u8; 4],
	) -> Vec<u8> {
		rgba.iter().copied().cycle().take((width * height) as usize * RGBA_BYTES).collect()
	}

	#[test]
	fn sprites_do_not_overlap_and_keep_their_pixels() {
		let red = solid(3, 2, [255, 0, 0, 255]);
		let blue = solid(2, 4, [0, 0, 255, 255]);
		let depth = vec![9u8; 8];
		let entries = [
			AtlasEntry {
				width: 3,
				height: 2,
				rgba: &red,
				depth: None,
				drawn_at_zero: &[],
			},
			AtlasEntry {
				width: 2,
				height: 4,
				rgba: &blue,
				depth: Some(&depth),
				drawn_at_zero: &[],
			},
		];
		let (atlas, rects) = Atlas::pack(&entries).unwrap();
		let texel =
			|x: u32, y: u32| ((y * atlas.width + x) as usize, (y * atlas.width + x) as usize * 4);
		let (_, red_at) = texel(rects[0].x, rects[0].y);
		assert_eq!(atlas.rgba[red_at..red_at + 4], [255, 0, 0, 255]);
		let (blue_depth, blue_at) = texel(rects[1].x + 1, rects[1].y + 3);
		assert_eq!(atlas.rgba[blue_at..blue_at + 4], [0, 0, 255, 255]);
		assert_eq!(atlas.depth[blue_depth * DEPTH_TEXEL_BYTES..][..DEPTH_TEXEL_BYTES], [9, 255]);
		let apart = rects[0].x + rects[0].width < rects[1].x
			|| rects[1].x + rects[1].width < rects[0].x
			|| rects[0].y + rects[0].height < rects[1].y
			|| rects[1].y + rects[1].height < rects[0].y;
		assert!(apart);
	}

	#[test]
	fn the_border_repeats_the_edge_colour_without_alpha() {
		let green = solid(2, 2, [0, 200, 0, 255]);
		let (atlas, rects) = Atlas::pack(&[AtlasEntry {
			width: 2,
			height: 2,
			rgba: &green,
			depth: None,
			drawn_at_zero: &[],
		}])
		.unwrap();
		let at = ((rects[0].y * atlas.width + rects[0].x - 1) as usize) * 4;
		assert_eq!(atlas.rgba[at..at + 4], [0, 200, 0, 0]);
	}

	#[test]
	fn too_many_big_sprites_are_an_error_not_a_panic() {
		let big = solid(4000, 1000, [1, 2, 3, 255]);
		let entries: Vec<_> = (0..9)
			.map(|_| AtlasEntry {
				width: 4000,
				height: 1000,
				rgba: &big,
				depth: None,
				drawn_at_zero: &[],
			})
			.collect();
		assert!(Atlas::pack(&entries).is_err());
	}

	#[test]
	fn persistent_places_do_not_overlap_and_are_remembered() {
		let mut packer = AtlasPacker::new(256, 256);
		let sizes = [(40, 30), (40, 30), (100, 10), (30, 60), (200, 20)];
		let rects: Vec<AtlasRect> = sizes
			.iter()
			.enumerate()
			.map(|(i, (w, h))| packer.reserve(&format!("s{i}"), *w, *h).expect("room"))
			.collect();
		for (i, a) in rects.iter().enumerate() {
			assert_eq!(packer.place_of(&format!("s{i}")), Some(*a));
			for b in &rects[i + 1..] {
				let apart = a.x + a.width + ATLAS_PADDING <= b.x.saturating_sub(ATLAS_PADDING)
					|| b.x + b.width + ATLAS_PADDING <= a.x.saturating_sub(ATLAS_PADDING)
					|| a.y + a.height + ATLAS_PADDING <= b.y.saturating_sub(ATLAS_PADDING)
					|| b.y + b.height + ATLAS_PADDING <= a.y.saturating_sub(ATLAS_PADDING);
				assert!(apart, "{a:?} meets {b:?}");
			}
		}
	}

	#[test]
	fn a_full_persistent_atlas_says_so_and_starting_over_empties_it() {
		let mut packer = AtlasPacker::new(64, 128);
		assert!(packer.reserve("big", 60, 60).is_some());
		assert!(packer.reserve("more", 60, 60).is_none());
		let generation = packer.generation();
		packer.start_over();
		assert_eq!(packer.generation(), generation + 1);
		assert_eq!(packer.place_of("big"), None);
		assert!(packer.reserve("more", 60, 60).is_some());
	}

	#[test]
	fn tall_sprites_of_unlike_heights_share_a_shelf_when_little_is_lost() {
		let mut packer = AtlasPacker::new(4096, 4096);
		let first = packer.reserve("a", 700, 1000).expect("room");
		let second = packer.reserve("b", 700, 850).expect("room");
		assert_eq!(first.y, second.y);
		let small = packer.reserve("c", 50, 20).expect("room");
		assert_ne!(small.y, first.y, "a small sprite does not take a tall shelf");
	}

	#[test]
	fn a_full_atlas_still_takes_a_sprite_on_a_taller_shelf_with_width_left() {
		let mut packer = AtlasPacker::new(256, 128);
		let tall = packer.reserve("tall", 100, 100).expect("room");
		assert!(packer.reserve("another tall", 100, 100).is_some());
		assert!(packer.reserve("third tall", 100, 100).is_none(), "the shelf is full");
		let small = packer.reserve("small", 10, 10).expect("the shelf has width left");
		assert_eq!(small.y, tall.y);
	}

	#[test]
	fn whole_atlas_limits_follow_the_texture_side_of_the_gpu() {
		let limits = AtlasLimits::within_side(2048);
		assert_eq!((limits.width, limits.max_height), (2048, 2048));
		assert_eq!(AtlasLimits::within_side(16384), AtlasLimits::HARNESS);
		assert!(limits.can_hold(2046, 2046));
		assert!(!limits.can_hold(2047, 10));
		assert!(!limits.can_hold(10, 2047));
	}

	#[test]
	fn an_atlas_that_cannot_hold_the_entries_says_how_tall_it_would_have_to_be() {
		let big = solid(40, 40, [1, 2, 3, 255]);
		let entries: Vec<_> = (0..3)
			.map(|_| AtlasEntry {
				width: 40,
				height: 40,
				rgba: &big,
				depth: None,
				drawn_at_zero: &[],
			})
			.collect();
		let limits = AtlasLimits {
			width: 64,
			max_height: 64,
		};
		let error = Atlas::pack_within(&entries, limits).unwrap_err();
		assert_eq!(error.max_height, 64);
		assert!(error.needed_height > 64);
	}

	#[test]
	fn an_upload_has_the_sprite_in_the_middle_and_a_transparent_border_with_no_depth() {
		let green = solid(2, 2, [0, 200, 0, 255]);
		let levels = vec![7u8; 4];
		let entry = AtlasEntry {
			width: 2,
			height: 2,
			rgba: &green,
			depth: Some(&levels),
			drawn_at_zero: &[],
		};
		let rect = AtlasRect {
			x: 5,
			y: 5,
			width: 2,
			height: 2,
		};
		let upload = upload_of(&entry, rect);
		let block_width = 4;
		assert_eq!(upload.rgba.len(), block_width * block_width * 4);
		assert_eq!(upload.rgba[0..4], [0, 200, 0, 0], "corner border: edge colour, no alpha");
		let middle = (block_width + 1) * 4;
		assert_eq!(upload.rgba[middle..middle + 4], [0, 200, 0, 255]);
		assert_eq!(upload.depth[0..DEPTH_TEXEL_BYTES], [0, 0], "the border is not drawn");
		let first_texel = (block_width + 1) * DEPTH_TEXEL_BYTES;
		assert_eq!(upload.depth[first_texel..first_texel + DEPTH_TEXEL_BYTES], [7, 255]);
	}

	// ledger: render.order.depth.002
	#[test]
	fn a_texel_drawn_at_level_zero_is_told_from_one_that_is_not_drawn() {
		let green = solid(2, 1, [0, 200, 0, 255]);
		let levels = [0, 0];
		let entry = AtlasEntry {
			width: 2,
			height: 1,
			rgba: &green,
			depth: Some(&levels),
			drawn_at_zero: &[1],
		};
		let rect = AtlasRect {
			x: 5,
			y: 5,
			width: 2,
			height: 1,
		};
		let upload = upload_of(&entry, rect);
		let block_width = 4;
		let texel = |column: usize| {
			let at = (block_width + 1 + column) * DEPTH_TEXEL_BYTES;
			[upload.depth[at], upload.depth[at + 1]]
		};
		assert_eq!(texel(0), [0, 0], "level 0 and not drawn");
		assert_eq!(texel(1), [0, 255], "level 0 and drawn");
	}
}
