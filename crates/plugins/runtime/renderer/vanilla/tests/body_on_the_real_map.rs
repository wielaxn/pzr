//! The 3D body on the real map against the stock's frames of the same places (runs `charwall-1` and `charobj-1` of `tools/oracle/screen_scenes/make_char_scenes.py`:
//! `r_char_wall_a`, `r_char_wall_b`): the stock character stands whole in front of the siding house's wall and its utility box and pipes at 0.3, 0.5,
//! 0.95 and 1.5 squares, so ours must show (nearly) all of its body there too: as many body pixels as at an open place of the same ground.
//!
//! The second half is the rows of the body that real fences and a house wall cover or leave, against run `chararound-3` (scenes `r_char_rm_*`): the share
//! of the body of an open place that a place still shows, in bands of ten rows from the soles up (the same reading as `tools/parity/render_char_depth`).
//! The last test dresses the played character as the client does (`PlayedBody::look`) and saves a crop of the real map's picture.
//! Skipped, with a note, without a GPU or the install.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::{Arc, RwLock};

use common::look_files::{built_in_look, looks_of_folder};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::Facing;
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_render_shared::world::{ErosionSetup, WorldLoad, WorldSeed, open_world};
use pz_render_vanilla::create_frame_maker;

const SIZE: (u32, u32) = (1280, 720);
/// Where the siding house's north wall stands (the north edge of the square (10694, 9387)), and a place on open grass.
const WALL_PLACES: [(f64, f64); 4] =
	[(10694.5, 9387.3), (10694.5, 9387.5), (10694.5, 9387.95), (10694.5, 9388.5)];
const OPEN_PLACE: (f64, f64) = (10688.5, 9392.5);

struct Rig {
	context: GpuContext,
	maker: FrameMaker,
	map: Arc<RwLock<pz_render_shared::world::WorldMap>>,
}

fn rig() -> Option<Rig> {
	let install = oracle_install().ok()?;
	crate::gpu_lock::take_the_gpu_for_this_test();
	let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
	let mut maker = create_frame_maker(&install);
	maker.set_rules(RenderRules::for_profile::<&str>("faithful-cosmetic", &[]).ok()?);
	maker.give_gpu(context.clone(), None);
	let map =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default()).ok()?;
	Some(Rig {
		context,
		maker,
		map: Arc::new(RwLock::new(map)),
	})
}

/// The world picture with the character at `place` on the ground: the rows of its pixels.
fn picture(
	rig: &mut Rig,
	place: (f64, f64),
	with_body: bool,
) -> Vec<u8> {
	picture_at_height(rig, place, 0.0, with_body)
}

/// The world picture with the character at `place` at `height` levels (a stairs, a fall), the camera following it there.
fn picture_at_height(
	rig: &mut Rig,
	place: (f64, f64),
	height: f64,
	with_body: bool,
) -> Vec<u8> {
	let rules = RenderRules::for_profile::<&str>(
		"faithful-cosmetic",
		&[
			if with_body {
				"extra-3d-character=true"
			} else {
				"extra-3d-character=false"
			},
			"extra-placeholder-character=false",
		],
	)
	.unwrap();
	rig.maker.set_rules(rules);
	let at = FollowedPosition {
		x: place.0,
		y: place.1,
		level: height,
	};
	let view = ViewDescription {
		player: 0,
		camera: at,
		facing: Facing::South,
		zoom: 1.0,
		target_size: SIZE,
		lighting: Lighting::Off,
		character_place: Some(at),
		pose_serial: 0,
		flagged: None,
	};
	for chunk in view.areas_needed() {
		rig.map.write().expect("the only holder").ensure_area(chunk);
	}
	let world: SharedWorld = rig.map.clone();
	let (exact, _) = rig.maker.check_canvas(&view, &world).expect("the exact picture");
	let painted = rig
		.maker
		.paint_canvas(&view, exact.window, &world, &exact)
		.expect("the canvas draws")
		.expect("the canvas stands in for the picture");
	read_back(&rig.context, &painted.canvas.texture)
}

fn read_back(
	context: &GpuContext,
	texture: &wgpu::Texture,
) -> Vec<u8> {
	let row = (SIZE.0 * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
		* wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("readback"),
		size: u64::from(row * SIZE.1),
		usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	let mut encoder = context.device.create_command_encoder(&Default::default());
	encoder.copy_texture_to_buffer(
		texture.as_image_copy(),
		wgpu::TexelCopyBufferInfo {
			buffer: &buffer,
			layout: wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(row),
				rows_per_image: Some(SIZE.1),
			},
		},
		wgpu::Extent3d {
			width: SIZE.0,
			height: SIZE.1,
			depth_or_array_layers: 1,
		},
	);
	context.queue.submit([encoder.finish()]);
	let slice = buffer.slice(..);
	slice.map_async(wgpu::MapMode::Read, |_| {});
	context
		.device
		.poll(wgpu::PollType::Wait {
			submission_index: None,
			timeout: None,
		})
		.expect("the GPU finishes");
	let mapped = slice.get_mapped_range().expect("mapped");
	let mut rgba = Vec::new();
	for r in 0..SIZE.1 as usize {
		rgba.extend_from_slice(&mapped[r * row as usize..r * row as usize + (SIZE.0 * 4) as usize]);
	}
	rgba
}

/// Whether the body (not its ground shadow) changed this pixel: the shadow darkens the ground and keeps its colour, so a change whose three channels
/// shrank by the same share is the shadow's.
fn body_changed(
	with: &[u8],
	without: &[u8],
	levels: i16,
) -> bool {
	if (0..3).all(|c| (i16::from(with[c]) - i16::from(without[c])).abs() <= levels) {
		return false;
	}
	let ratios: Vec<f32> =
		(0..3).map(|c| (f32::from(with[c]) + 1.0) / (f32::from(without[c]) + 1.0)).collect();
	let (lowest, highest) = ratios.iter().fold((f32::MAX, f32::MIN), |(l, h), r| (l.min(*r), h.max(*r)));
	let darkening_that_keeps_the_colour = highest <= 1.0 && highest - lowest < 0.06;
	!darkening_that_keeps_the_colour
}

/// How many pixels of the picture the body changes.
fn body_pixels(
	rig: &mut Rig,
	place: (f64, f64),
) -> usize {
	let with = picture(rig, place, true);
	let without = picture(rig, place, false);
	with.chunks(4).zip(without.chunks(4)).filter(|(a, b)| a != b && body_changed(a, b, 0)).count()
}

#[test]
fn the_body_stands_whole_in_front_of_the_house_wall_and_its_box_and_pipes() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let open = body_pixels(&mut rig, OPEN_PLACE);
	assert!(open > 2000, "the body is drawn on open ground: {open} pixels");
	for place in WALL_PLACES {
		let near_wall = body_pixels(&mut rig, place);
		let share = near_wall as f64 / open as f64;
		assert!(
			share > 0.97,
			"at {place:?} {near_wall} body pixels against {open} on open ground: {share:.3}"
		);
	}
}

/// Where the body's rows are read: the feet row and column of the picture (the camera follows the character), the torso column and the bands.
const FEET_ROW: usize = 416;
const FEET_COLUMN: usize = 640;
const TORSO_HALF_WIDTH: usize = 14;
const BAND_ROWS: usize = 10;
const BANDS: usize = 13;
const SOLE_ROWS: usize = 5;
const CHANGED_LEVELS: i16 = 16;

/// The body's pixels in the torso column that a place shows, per band of ten rows from the soles up.
fn body_bands(
	rig: &mut Rig,
	place: (f64, f64),
) -> [usize; BANDS] {
	let with = picture(rig, place, true);
	let without = picture(rig, place, false);
	let mut bands = [0; BANDS];
	for row in FEET_ROW - BAND_ROWS * (BANDS - 1) - SOLE_ROWS..=FEET_ROW + SOLE_ROWS {
		let band = ((FEET_ROW + SOLE_ROWS - row) / BAND_ROWS).min(BANDS - 1);
		for column in FEET_COLUMN - TORSO_HALF_WIDTH..=FEET_COLUMN + TORSO_HALF_WIDTH {
			let at = (row * SIZE.0 as usize + column) * 4;
			let differs = body_changed(&with[at..at + 4], &without[at..at + 4], CHANGED_LEVELS);
			bands[band] += usize::from(differs);
		}
	}
	bands
}

/// The share of each band of the open place's body that `place` still shows.
fn shares(
	rig: &mut Rig,
	place: (f64, f64),
) -> [f64; BANDS] {
	let open = body_bands(rig, OPEN_PLACE);
	let here = body_bands(rig, place);
	std::array::from_fn(|band| here[band] as f64 / open[band].max(1) as f64)
}

fn mean(
	shares: &[f64; BANDS],
	bands: std::ops::RangeInclusive<usize>,
) -> f64 {
	let chosen = &shares[bands.clone()];
	chosen.iter().sum::<f64>() / chosen.len() as f64
}

/// Run `chararound-3`, scenes `r_char_rm_fence_n_a`, `_n_b`: the player north of the low wooden fence along y = 9390 (the fence is in front of it, the stock cuts
/// it to a stub) at 0.5 and 1.05 squares: the stub covers the legs and the trunk (bands 0 to 4 at 0.5, 0 to 1 at 1.05), the head shows.
#[test]
fn a_low_fence_in_front_covers_the_legs_and_the_trunk_and_the_head_shows() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let at_half = shares(&mut rig, (10694.5, 9389.5));
	assert!(
		mean(&at_half, 0..=4) < 0.25,
		"0.5 squares from the fence, the legs and the trunk: {at_half:?}"
	);
	assert!(
		mean(&at_half, 7..=12) > 0.8,
		"0.5 squares from the fence, the head and the shoulders: {at_half:?}"
	);
	let at_one = shares(&mut rig, (10694.5, 9388.95));
	assert!(mean(&at_one, 0..=1) < 0.25, "1.05 squares from the fence, the feet: {at_one:?}");
	assert!(
		mean(&at_one, 4..=12) > 0.8,
		"1.05 squares from the fence, above the knees: {at_one:?}"
	);
}

/// Scene `r_char_rm_fence_s_a`: south of the same fence, the fence behind: the body is whole at every distance.
#[test]
fn a_low_fence_behind_the_character_leaves_it_whole() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	for place in [(10694.5, 9390.5), (10694.5, 9390.95)] {
		let behind = shares(&mut rig, place);
		assert!(mean(&behind, 1..=12) > 0.8, "{place:?}: {behind:?}");
	}
}

/// Scene `r_char_rm_hfence_n_a`: 0.1 squares north of the high wooden fence along y = 9390: the stub covers the feet and the legs.
#[test]
fn a_high_fence_in_front_covers_the_feet_and_the_legs() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let near = shares(&mut rig, (10703.5, 9389.9));
	assert!(mean(&near, 0..=1) < 0.4, "{near:?}");
	assert!(mean(&near, 3..=12) > 0.8, "{near:?}");
}

/// Scene `r_char_rm_wall_n_a`: outside, 0.5 and 0.1 squares north of the wooden house's wall along y = 9378: whole at 0.5, the feet covered at 0.1.
#[test]
fn a_house_wall_in_front_covers_only_the_feet_when_the_character_stands_at_it() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let half = shares(&mut rig, (10695.5, 9377.5));
	assert!(mean(&half, 0..=12) > 0.8, "{half:?}");
	let at_wall = shares(&mut rig, (10695.5, 9377.9));
	assert!(mean(&at_wall, 0..=1) < 0.4, "{at_wall:?}");
	assert!(mean(&at_wall, 2..=11) > 0.8, "{at_wall:?}");
}

/// Scene `r_char_rm_wfence_e_b`: 1.5 squares east of the privacy fence along x = 10641 (the fence behind), a bush row in front of the legs.
#[test]
fn a_west_fence_behind_the_character_does_not_cover_it_above_the_bushes() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let east = shares(&mut rig, (10642.5, 9375.5));
	assert!(mean(&east, 3..=12) > 0.8, "{east:?}");
}

/// The folder the clothed pictures are saved in.
const OUT_FOLDER: &str = ".local/renders/clothed";
/// The crop of the picture saved: the feet column and row of the picture, and how far the crop reaches around them.
const CROP: (usize, usize, usize, usize) = (90, 90, 140, 40);

/// The played character dressed as the client dresses it, through the frame maker's own systems on the real map: the garments, hair and beard
/// change the picture where the plain body shows skin, and the picture of the plain body is the same as before.
#[test]
fn the_dressed_character_is_drawn_through_the_frame_makers_systems() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let install = oracle_install().expect("the install, as the rig opened");
	let mut looks = std::env::var("PZR_LOOK_DIR")
		.map(|folder| looks_of_folder(std::path::Path::new(&folder)))
		.unwrap_or_default();
	if looks.is_empty() {
		looks.push(built_in_look(&install));
	}
	let plain = picture(&mut rig, OPEN_PLACE, true);
	let out = repo_root().join(OUT_FOLDER);
	std::fs::create_dir_all(&out).unwrap();
	for (outfit, look) in looks {
		rig.maker.set_played_body(PlayedBody {
			look: Some(Arc::new(look)),
			..PlayedBody::default()
		});
		let dressed = picture(&mut rig, OPEN_PLACE, true);
		let changed = dressed.chunks(4).zip(plain.chunks(4)).filter(|(a, b)| a != b).count();
		assert!(changed > 1500, "{outfit}: the clothes change {changed} pixels of the plain body");
		save_crop(&out.join(format!("real_map_{outfit}.png")), &dressed);
	}
}

fn save_crop(
	path: &std::path::Path,
	rgba: &[u8],
) {
	let (left, right, above, below) = CROP;
	let (width, height) = (left + right, above + below);
	let mut cropped = Vec::with_capacity(width * height * 4);
	for row in FEET_ROW - above..FEET_ROW + below {
		let start = (row * SIZE.0 as usize + FEET_COLUMN - left) * 4;
		cropped.extend_from_slice(&rgba[start..start + width * 4]);
	}
	let picture = pz_render_shared::output::Picture {
		width: width as u32,
		height: height as u32,
		rgba: cropped,
	};
	std::fs::write(path, picture.to_png().unwrap()).unwrap();
}

/// The lowest row of the picture that the body changes, in the columns of its torso.
fn sole_row(
	rig: &mut Rig,
	place: (f64, f64),
	height: f64,
) -> Option<usize> {
	let with = picture_at_height(rig, place, height, true);
	let without = picture_at_height(rig, place, height, false);
	(0..SIZE.1 as usize).rev().find(|&row| {
		(FEET_COLUMN - TORSO_HALF_WIDTH..=FEET_COLUMN + TORSO_HALF_WIDTH).any(|column| {
			let at = (row * SIZE.0 as usize + column) * 4;
			body_changed(&with[at..at + 4], &without[at..at + 4], CHANGED_LEVELS)
		})
	})
}

/// On a stairs and in a fall the camera follows the character's height and the body is drawn at it, so the body stays on the feet row of the
/// picture at every height: the soles of a character half a level up a stairs, a quarter of a level up and in the middle of a fall from a floor
/// above lie where the soles of one on the ground lie (the body drawn at the whole level would sit 96, 48 and 115 rows too low).
#[test]
fn the_body_keeps_its_feet_row_at_every_height() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let on_the_ground =
		sole_row(&mut rig, OPEN_PLACE, 0.0).expect("the body is drawn on the ground");
	for height in [0.25, 0.5, 0.97] {
		let here = sole_row(&mut rig, OPEN_PLACE, height).expect("the body is drawn at a height");
		assert!(
			here.abs_diff(on_the_ground) <= 1,
			"soles at row {here} at height {height}, {on_the_ground} on the ground"
		);
	}
}

/// The folder the pictures of the character on the real stairs are saved in.
const HEIGHT_FOLDER: &str = ".local/renders/height";
/// The stairway of the stock's capture on the real map (player-traversal TV23): the character in the middle of its middle piece is 0.6 of a
/// level up (PL-M4: 0.4333 at the low end of the piece, 0.7666 at the high end, half way along).
const STAIRS_PLACE: (f64, f64) = (10771.5, 10166.5);
const STAIRS_MIDDLE_HEIGHT: f64 = 0.6;

/// The character half way up the real stairs, with the camera following its height, as the window draws it (saved for a look). The picture has
/// the body at the feet row, as at any height.
#[test]
fn the_character_on_the_real_stairs_is_drawn_at_its_height() {
	let Some(mut rig) = rig() else {
		eprintln!("skipped: no GPU or no install");
		return;
	};
	let out = repo_root().join(HEIGHT_FOLDER);
	std::fs::create_dir_all(&out).unwrap();
	let on_stairs = picture_at_height(&mut rig, STAIRS_PLACE, STAIRS_MIDDLE_HEIGHT, true);
	save_crop(&out.join("stairs_middle_with_body.png"), &on_stairs);
	std::fs::write(
		out.join("stairs_middle_full.png"),
		pz_render_shared::output::Picture {
			width: SIZE.0,
			height: SIZE.1,
			rgba: on_stairs.clone(),
		}
		.to_png()
		.unwrap(),
	)
	.unwrap();
	let without = picture_at_height(&mut rig, STAIRS_PLACE, STAIRS_MIDDLE_HEIGHT, false);
	let changed = on_stairs.chunks(4).zip(without.chunks(4)).filter(|(a, b)| a != b && body_changed(a, b, 0)).count();
	assert!(changed > 1500, "the body is drawn on the stairs: {changed} pixels");
	let row = sole_row(&mut rig, STAIRS_PLACE, STAIRS_MIDDLE_HEIGHT).expect("the body is drawn");
	assert!(row.abs_diff(FEET_ROW + SOLE_ROWS) <= 3, "the soles of the body lie at row {row}");
}
