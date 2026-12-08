//! A picture whose sprites do not fit one atlas: the draws are cut into runs, each run is drawn with an atlas of its own.
//!
//! The runs follow the drawing order, so the picture is the same as with one large atlas: the sprites are drawn one after the other in
//! the same pass with the same depth and stencil, and only the atlas they read from changes between two runs. With a persistent atlas
//! the first run uses it (and leaves it holding those sprites); the later runs get whole atlases of the picture's own.

use super::atlas::{
	Atlas, AtlasDelta, AtlasEntry, AtlasLimits, AtlasPacker, AtlasRect, place_in_rows, upload_of,
};
use super::build::AtlasPacking;

/// The atlas the draws from `first_draw` on read their sprites from, up to the next later atlas.
#[derive(Debug, Clone)]
pub struct LaterAtlas {
	pub first_draw: usize,
	pub atlas: Atlas,
}

/// The sprites of a picture: one entry per distinct image, and for each draw (in drawing order) the image it shows.
pub struct SplitInput<'a> {
	pub slot_of_draw: &'a [usize],
	pub entries: &'a [AtlasEntry<'a>],
	pub names: &'a [&'a str],
}

/// Gives every sprite of the picture a place in the atlas of its run. A sprite too large for an empty atlas gets no place (and is
/// reported once): it is left out of the picture.
pub fn pack_in_runs(
	sprites: &SplitInput<'_>,
	limits: AtlasLimits,
	mut persistent: Option<&mut AtlasPacker>,
) -> AtlasPacking {
	let placeable = placeable_slots(sprites, limits, persistent.as_deref_mut());
	let mut rect_of_sprite = vec![None; sprites.slot_of_draw.len()];
	let mut first: Option<(Atlas, Option<AtlasDelta>)> = None;
	let mut later = Vec::new();
	let mut start = 0;
	if let Some(packer) = persistent {
		let (end, delta) = fill_persistent(packer, sprites, &placeable, &mut rect_of_sprite);
		let (width, height) = packer.size();
		first = Some((empty_atlas(width, height), Some(delta)));
		start = end;
	}
	while start < sprites.slot_of_draw.len() {
		let end = longest_run_from(start, sprites, &placeable, limits);
		let atlas = pack_run(start..end, sprites, &placeable, limits, &mut rect_of_sprite);
		if first.is_none() {
			first = Some((atlas, None));
		} else {
			later.push(LaterAtlas {
				first_draw: start,
				atlas,
			});
		}
		start = end;
	}
	let (atlas, delta) = first.unwrap_or_else(|| (empty_atlas(limits.width, 1), None));
	AtlasPacking {
		atlas,
		delta,
		rect_of_sprite,
		later,
	}
}

/// The later atlases with their first draw counted among the draws that are drawn (the sprites left out have none).
pub fn drawn_runs(
	later: Vec<LaterAtlas>,
	rect_of_sprite: &[Option<AtlasRect>],
) -> Vec<LaterAtlas> {
	later
		.into_iter()
		.map(|run| LaterAtlas {
			first_draw: rect_of_sprite[..run.first_draw].iter().filter(|r| r.is_some()).count(),
			..run
		})
		.collect()
}

fn empty_atlas(
	width: u32,
	height: u32,
) -> Atlas {
	Atlas {
		width,
		height,
		rgba: Vec::new(),
		depth: Vec::new(),
	}
}

/// Which images fit an empty atlas at all. The others are reported (once each with a persistent atlas, which remembers it).
fn placeable_slots(
	sprites: &SplitInput<'_>,
	limits: AtlasLimits,
	mut persistent: Option<&mut AtlasPacker>,
) -> Vec<bool> {
	let mut placeable = vec![true; sprites.entries.len()];
	for &slot in sprites.slot_of_draw {
		let entry = &sprites.entries[slot];
		if !placeable[slot] || limits.can_hold(entry.width, entry.height) {
			continue;
		}
		placeable[slot] = false;
		let first_time =
			persistent.as_deref_mut().is_none_or(|p| p.note_skipped(sprites.names[slot]));
		if first_time {
			// pzr:dev D053 a sprite larger than the largest atlas is left out of the picture and named here, where the original draws it
			eprintln!(
				"pz-render: the sprite {} ({}x{} texels) is larger than the largest atlas ({}x{}); it is not drawn",
				sprites.names[slot], entry.width, entry.height, limits.width, limits.max_height
			);
		}
	}
	placeable
}

/// Places the images in the persistent atlas, which starts over, in the order the draws first show them, until one does not fit. Fills
/// the places of the draws before it and returns the first draw it could not serve, with the sprites to upload.
fn fill_persistent(
	packer: &mut AtlasPacker,
	sprites: &SplitInput<'_>,
	placeable: &[bool],
	rect_of_sprite: &mut [Option<AtlasRect>],
) -> (usize, AtlasDelta) {
	packer.start_over();
	let mut rect_of_slot: Vec<Option<AtlasRect>> = vec![None; sprites.entries.len()];
	let mut uploads = Vec::new();
	let mut end = sprites.slot_of_draw.len();
	for (draw, &slot) in sprites.slot_of_draw.iter().enumerate() {
		if placeable[slot] && rect_of_slot[slot].is_none() {
			let entry = &sprites.entries[slot];
			let Some(rect) = packer.reserve(sprites.names[slot], entry.width, entry.height) else {
				end = draw;
				break;
			};
			uploads.push(upload_of(entry, rect));
			rect_of_slot[slot] = Some(rect);
		}
		rect_of_sprite[draw] = rect_of_slot[slot];
	}
	let (width, height) = packer.size();
	let delta = AtlasDelta {
		generation: packer.generation(),
		width,
		height,
		uploads,
	};
	(end, delta)
}

/// The end of the longest run of draws from `start` whose images (those that fit at all) fit one atlas.
fn longest_run_from(
	start: usize,
	sprites: &SplitInput<'_>,
	placeable: &[bool],
	limits: AtlasLimits,
) -> usize {
	let all = sprites.slot_of_draw.len();
	let fits = |end: usize| {
		let sizes = run_sizes(start..end, sprites, placeable);
		place_in_rows(&sizes, limits).is_ok()
	};
	if fits(all) {
		return all;
	}
	// One draw always fits (an image that does not is not placeable and takes no room); `too_long` is known not to fit.
	let (mut fitting, mut too_long) = (start + 1, all);
	while too_long - fitting > 1 {
		let middle = fitting + (too_long - fitting) / 2;
		if fits(middle) {
			fitting = middle;
		} else {
			too_long = middle;
		}
	}
	fitting
}

/// The distinct placeable images of a run, in the order the run first shows them.
fn run_slots(
	draws: std::ops::Range<usize>,
	sprites: &SplitInput<'_>,
	placeable: &[bool],
) -> Vec<usize> {
	let mut seen = vec![false; sprites.entries.len()];
	let mut slots = Vec::new();
	for &slot in &sprites.slot_of_draw[draws] {
		if placeable[slot] && !seen[slot] {
			seen[slot] = true;
			slots.push(slot);
		}
	}
	slots
}

fn run_sizes(
	draws: std::ops::Range<usize>,
	sprites: &SplitInput<'_>,
	placeable: &[bool],
) -> Vec<(u32, u32)> {
	run_slots(draws, sprites, placeable)
		.into_iter()
		.map(|slot| (sprites.entries[slot].width, sprites.entries[slot].height))
		.collect()
}

/// Makes the atlas of a run and sets the places of its draws.
fn pack_run(
	draws: std::ops::Range<usize>,
	sprites: &SplitInput<'_>,
	placeable: &[bool],
	limits: AtlasLimits,
	rect_of_sprite: &mut [Option<AtlasRect>],
) -> Atlas {
	let slots = run_slots(draws.clone(), sprites, placeable);
	let entries: Vec<AtlasEntry<'_>> =
		slots.iter().map(|&s| copy_of(&sprites.entries[s])).collect();
	let (atlas, rects) = Atlas::pack_within(&entries, limits)
		.expect("the run was chosen so that its images fit one atlas");
	let mut rect_of_slot: Vec<Option<AtlasRect>> = vec![None; sprites.entries.len()];
	for (&slot, &rect) in slots.iter().zip(&rects) {
		rect_of_slot[slot] = Some(rect);
	}
	for draw in draws {
		rect_of_sprite[draw] = rect_of_slot[sprites.slot_of_draw[draw]];
	}
	atlas
}

fn copy_of<'a>(entry: &AtlasEntry<'a>) -> AtlasEntry<'a> {
	AtlasEntry {
		width: entry.width,
		height: entry.height,
		rgba: entry.rgba,
		depth: entry.depth,
		drawn_at_zero: entry.drawn_at_zero,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A square test limit: the atlas is 64 wide and at most 64 tall.
	const SMALL: AtlasLimits = AtlasLimits {
		width: 64,
		max_height: 64,
	};

	fn pixels(
		width: u32,
		height: u32,
	) -> Vec<u8> {
		vec![200; (width * height * 4) as usize]
	}

	fn entry(
		width: u32,
		height: u32,
		rgba: &[u8],
	) -> AtlasEntry<'_> {
		AtlasEntry {
			width,
			height,
			rgba,
			depth: None,
			drawn_at_zero: &[],
		}
	}

	#[test]
	fn images_that_fit_two_atlases_are_cut_into_runs_in_drawing_order() {
		let rgba = pixels(40, 40);
		let entries: Vec<_> = (0..3).map(|_| entry(40, 40, &rgba)).collect();
		let names = ["a", "b", "c"];
		let sprites = SplitInput {
			slot_of_draw: &[0, 1, 2, 0],
			entries: &entries,
			names: &names,
		};
		let packing = pack_in_runs(&sprites, SMALL, None);
		assert!(packing.delta.is_none());
		assert_eq!(
			packing.later.len(),
			3,
			"one 40x40 image per 64x64 atlas, the repeat starts a run"
		);
		let starts: Vec<_> = packing.later.iter().map(|l| l.first_draw).collect();
		assert_eq!(starts, [1, 2, 3]);
		assert!(packing.rect_of_sprite.iter().all(|r| r.is_some()));
	}

	#[test]
	fn a_run_holds_every_image_it_can_before_a_new_atlas_starts() {
		let rgba = pixels(20, 20);
		let entries: Vec<_> = (0..4).map(|_| entry(20, 20, &rgba)).collect();
		let names = ["a", "b", "c", "d"];
		let sprites = SplitInput {
			slot_of_draw: &[0, 1, 2, 3, 0],
			entries: &entries,
			names: &names,
		};
		let packing = pack_in_runs(&sprites, SMALL, None);
		assert!(packing.later.is_empty(), "four 20x20 images and their borders fit 64x64");
	}

	#[test]
	fn an_image_larger_than_an_empty_atlas_is_left_out_and_the_others_still_draw() {
		let big = pixels(100, 10);
		let small = pixels(8, 8);
		let entries = [entry(100, 10, &big), entry(8, 8, &small)];
		let names = ["too wide", "small"];
		let sprites = SplitInput {
			slot_of_draw: &[1, 0, 1],
			entries: &entries,
			names: &names,
		};
		let packing = pack_in_runs(&sprites, SMALL, None);
		assert!(packing.rect_of_sprite[0].is_some());
		assert!(packing.rect_of_sprite[1].is_none());
		assert!(packing.rect_of_sprite[2].is_some());
	}

	#[test]
	fn the_first_run_uses_the_persistent_atlas_and_the_rest_whole_atlases() {
		let rgba = pixels(40, 40);
		let entries: Vec<_> = (0..3).map(|_| entry(40, 40, &rgba)).collect();
		let names = ["a", "b", "c"];
		let sprites = SplitInput {
			slot_of_draw: &[0, 1, 2],
			entries: &entries,
			names: &names,
		};
		let mut packer = AtlasPacker::new(64, 64);
		let packing = pack_in_runs(&sprites, SMALL, Some(&mut packer));
		let delta = packing.delta.expect("the first run is in the persistent atlas");
		assert_eq!(delta.uploads.len(), 1);
		assert_eq!(packer.place_of("a"), packing.rect_of_sprite[0]);
		assert_eq!(packer.place_of("b"), None);
		let starts: Vec<_> = packing.later.iter().map(|l| l.first_draw).collect();
		assert_eq!(starts, [1, 2]);
	}
}
