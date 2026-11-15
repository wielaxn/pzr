//! Drawing one posed mesh into a sprite: the picture the stock's model camera makes of a map object standing on a tile.
//!
//! The camera is the orthographic one of the models pass (models-scene.md MS3, MS5): the tile projection of the sprites, one tile along
//! an axis being 64 by 32 pixels, a height unit 78.38 pixels. The picture is made at several times the final resolution and averaged
//! down, which is what the stock gets from drawing models into the doubled chunk picture and reading it back. Each pixel also gets the
//! depth of the model's surface there (draw-order.md O2, models-scene.md MS6), in the grey of a sprite's depth picture.

use pz_assets::RgbaImage;

use super::glb::Mesh;

/// Where the middle of the tile's diamond lies in the 128 by 256 frame of a tile sprite (projection.md S1).
const TILE_MIDDLE_X: f32 = 64.0;
const TILE_MIDDLE_Y: f32 = 224.0;
/// Pixels one tile along an axis moves the picture, across and down (projection.md W1).
const HALF_TILE_WIDTH: f32 = 64.0;
const HALF_TILE_HEIGHT: f32 = 32.0;
/// Pixels one height unit of a model lifts it: the 90.51 pixels of a model unit times the cosine of the 30 degree tilt (MS4: 78.38).
const PIXELS_PER_HEIGHT_UNIT: f32 = 78.3837;
/// Key units one height unit of a model adds: a level is 2.44949 height units (MS3) and counts 2 in the key (draw-order.md O2).
const KEY_PER_HEIGHT_UNIT: f32 = 2.0 / 2.449_49;
/// Depth levels of the picture's grey per key unit (draw-order.md O2a) and the grey range (a tile's depth box is 4 key units).
const LEVELS_PER_KEY: f32 = 64.0;
const GREY_RANGE: f32 = 255.0;
/// Samples per picture pixel along each axis.
const SUPERSAMPLE: usize = 4;
/// A texel more transparent than this is not drawn (the model shader's own test).
const MIN_TEXEL_ALPHA: f32 = 0.01;
const OPAQUE: f32 = 255.0;

/// Where the sprite's model stands in its tile: the model script's translate and rotate (degrees about x, y and z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
	pub translate: [f32; 3],
	pub rotate_degrees: [f32; 3],
}

/// A drawn picture: straight-alpha RGBA of the pixels the model covers, the grey of its depth picture, and where its top-left pixel
/// lies in the tile's 128 by 256 frame (the picture may lie partly outside it: a gate of two squares reaches into the next one).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPicture {
	pub width: u32,
	pub height: u32,
	pub offset: (i32, i32),
	pub rgba: Vec<u8>,
	/// One grey per pixel as in a sprite's depth picture (1 far to 255 near the tile's far corner): the depth of the model's surface.
	pub depth: Vec<u8>,
}

/// One vertex placed in the frame: pixels across and down, and the depth key (tile units along both ground axes plus the height in key
/// units, from the middle of the tile; larger is nearer).
#[derive(Debug, Clone, Copy)]
struct Placed {
	x: f32,
	y: f32,
	key: f32,
}

/// What each sample of the drawing holds.
#[derive(Debug, Clone, Copy)]
struct Sample {
	colour: [f32; 4],
	key: f32,
}

const EMPTY_SAMPLE: Sample = Sample {
	colour: [0.0; 4],
	key: f32::NEG_INFINITY,
};

/// The part of the frame the drawing covers, in whole pixels: its top-left corner and size.
struct Canvas {
	left: i32,
	top: i32,
	width: usize,
	height: usize,
}

/// Which faces of a mesh are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faces {
	/// Only the faces that turn their front to the camera (models-scene.md MS9).
	FrontOnly,
	/// Both sides of every triangle: a model whose winding is not known to face outwards.
	Both,
}

/// Draws the mesh with the given vertex positions (already posed) and its texture; `None` when nothing of it is drawn.
pub fn draw_model(
	mesh: &Mesh,
	positions: &[[f32; 3]],
	texture: &RgbaImage,
	placement: Placement,
) -> Option<ModelPicture> {
	draw_model_faces(mesh, positions, texture, placement, Faces::FrontOnly)
}

/// [`draw_model`] with the faces to draw named.
pub fn draw_model_faces(
	mesh: &Mesh,
	positions: &[[f32; 3]],
	texture: &RgbaImage,
	placement: Placement,
	faces: Faces,
) -> Option<ModelPicture> {
	draw_model_shaded(mesh, positions, texture, placement, faces, &[], 0.0)
}

/// [`draw_model_faces`] with the colour multiplied by a number that varies over the surface and then raised by `add_levels` (of 255): `shades` has one
/// number per vertex of the mesh and is blended across each triangle (a list that is too short leaves the vertices after it unshaded).
pub fn draw_model_shaded(
	mesh: &Mesh,
	positions: &[[f32; 3]],
	texture: &RgbaImage,
	placement: Placement,
	faces: Faces,
	shades: &[f32],
	add_levels: f32,
) -> Option<ModelPicture> {
	let placed = place_vertices(positions, placement);
	let canvas = canvas_of(&placed)?;
	let mut samples = vec![EMPTY_SAMPLE; canvas.width * SUPERSAMPLE * canvas.height * SUPERSAMPLE];
	for triangle in mesh.indices.as_chunks::<3>().0 {
		let corners = triangle.map(|i| i as usize);
		// a model drawn with no shading takes the texture's colours untouched, bit for bit
		let shading = (!shades.is_empty()).then(|| Shading {
			corner_shades: corners.map(|corner| shades.get(corner).copied().unwrap_or(1.0)),
			add_levels,
		});
		fill_triangle(
			mesh,
			&placed,
			corners,
			texture,
			&canvas,
			TriangleStyle {
				faces,
				shading,
			},
			&mut samples,
		);
	}
	average_down(&samples, &canvas)
}

fn canvas_of(placed: &[Placed]) -> Option<Canvas> {
	let low = |value: fn(&Placed) -> f32| placed.iter().map(value).fold(f32::INFINITY, f32::min);
	let high =
		|value: fn(&Placed) -> f32| placed.iter().map(value).fold(f32::NEG_INFINITY, f32::max);
	let (left, top) = (low(|p| p.x).floor(), low(|p| p.y).floor());
	let (right, bottom) = (high(|p| p.x).ceil(), high(|p| p.y).ceil());
	if !(right > left && bottom > top) {
		return None;
	}
	Some(Canvas {
		left: left as i32,
		top: top as i32,
		width: (right - left) as usize + 1,
		height: (bottom - top) as usize + 1,
	})
}

/// Each vertex as frame pixels and a depth key.
fn place_vertices(
	positions: &[[f32; 3]],
	placement: Placement,
) -> Vec<Placed> {
	let turn = rotation(placement.rotate_degrees);
	positions
		.iter()
		.map(|p| {
			let r = apply(&turn, p);
			// the model stands mirrored on its tile: both ground axes run against the tile's (spriteModels.txt rows, checked on the sprites)
			let (u, height, v) =
				(-r[0] + placement.translate[0], r[1], -r[2] + placement.translate[2]);
			Placed {
				x: TILE_MIDDLE_X + HALF_TILE_WIDTH * (u - v),
				y: TILE_MIDDLE_Y + HALF_TILE_HEIGHT * (u + v) - PIXELS_PER_HEIGHT_UNIT * height,
				key: u + v + KEY_PER_HEIGHT_UNIT * height,
			}
		})
		.collect()
}

type Rotation = [[f32; 3]; 3];

/// Turns about x, then y, then z.
fn rotation(degrees: [f32; 3]) -> Rotation {
	let [rx, ry, rz] = degrees.map(f32::to_radians);
	let (sx, cx, sy, cy, sz, cz) = (rx.sin(), rx.cos(), ry.sin(), ry.cos(), rz.sin(), rz.cos());
	let about_x = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
	let about_y = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
	let about_z = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
	product(&about_z, &product(&about_y, &about_x))
}

fn product(
	a: &Rotation,
	b: &Rotation,
) -> Rotation {
	let mut out = [[0.0; 3]; 3];
	for (row, line) in out.iter_mut().enumerate() {
		for (column, slot) in line.iter_mut().enumerate() {
			*slot = (0..3).map(|k| a[row][k] * b[k][column]).sum();
		}
	}
	out
}

fn apply(
	r: &Rotation,
	p: &[f32; 3],
) -> [f32; 3] {
	[0, 1, 2].map(|row| r[row][0] * p[0] + r[row][1] * p[1] + r[row][2] * p[2])
}

/// What a triangle's colour is multiplied by at each corner, and what is added to it after.
#[derive(Clone, Copy)]
struct Shading {
	corner_shades: [f32; 3],
	add_levels: f32,
}

/// Which side of a triangle is drawn and how its colour is shaded, if it is.
#[derive(Clone, Copy)]
struct TriangleStyle {
	faces: Faces,
	shading: Option<Shading>,
}

fn fill_triangle(
	mesh: &Mesh,
	placed: &[Placed],
	corners: [usize; 3],
	texture: &RgbaImage,
	canvas: &Canvas,
	style: TriangleStyle,
	samples: &mut [Sample],
) {
	let TriangleStyle {
		faces,
		shading,
	} = style;
	let scale = SUPERSAMPLE as f32;
	let [a, b, c] = corners.map(|i| placed[i]);
	let at = |p: Placed| ((p.x - canvas.left as f32) * scale, (p.y - canvas.top as f32) * scale);
	let ((ax, ay), (bx, by), (cx, cy)) = (at(a), at(b), at(c));
	let area = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
	if area.abs() < f32::EPSILON {
		return;
	}
	// back faces are not drawn (models-scene.md MS9); a front face runs clockwise on the screen after the mirrored placement (checked on
	// the stock's gates: 5.5 of 255 mean error over the gate tiles with the cull, 6.0 without, 9.0 with it the other way round)
	if faces == Faces::FrontOnly && area > 0.0 {
		return;
	}
	let (wide, high) = (canvas.width * SUPERSAMPLE, canvas.height * SUPERSAMPLE);
	let (x0, x1) = clamp_range(ax.min(bx).min(cx), ax.max(bx).max(cx), wide);
	let (y0, y1) = clamp_range(ay.min(by).min(cy), ay.max(by).max(cy), high);
	for y in y0..=y1 {
		for x in x0..=x1 {
			let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
			let w0 = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / area;
			let w1 = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / area;
			let w2 = 1.0 - w0 - w1;
			if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
				continue;
			}
			let key = w0 * a.key + w1 * b.key + w2 * c.key;
			let slot = &mut samples[y * wide + x];
			if key <= slot.key {
				continue;
			}
			let uv = [0, 1].map(|axis| {
				w0 * mesh.uvs[corners[0]][axis]
					+ w1 * mesh.uvs[corners[1]][axis]
					+ w2 * mesh.uvs[corners[2]][axis]
			});
			let mut texel = bilinear(texture, uv);
			if texel[3] < MIN_TEXEL_ALPHA * OPAQUE {
				continue;
			}
			if let Some(Shading {
				corner_shades,
				add_levels,
			}) = shading
			{
				let shade = w0 * corner_shades[0] + w1 * corner_shades[1] + w2 * corner_shades[2];
				for channel in &mut texel[..3] {
					*channel = (*channel * shade + add_levels).min(OPAQUE);
				}
			}
			*slot = Sample {
				colour: texel,
				key,
			};
		}
	}
}

fn clamp_range(
	low: f32,
	high: f32,
	limit: usize,
) -> (usize, usize) {
	let first = low.floor().max(0.0) as usize;
	let last = (high.ceil().max(0.0) as usize).min(limit - 1);
	(first, last)
}

/// The texture read with a bilinear filter at texture coordinates (0, 0) at the top-left corner, straight alpha as the graphics card does.
fn bilinear(
	texture: &RgbaImage,
	uv: [f32; 2],
) -> [f32; 4] {
	let (w, h) = (texture.width as usize, texture.height as usize);
	let fx = uv[0] * w as f32 - 0.5;
	let fy = uv[1] * h as f32 - 0.5;
	let (x0, y0) = (fx.floor(), fy.floor());
	let (ax, ay) = (fx - x0, fy - y0);
	let texel = |x: f32, y: f32| {
		let xi = (x.max(0.0) as usize).min(w - 1);
		let yi = (y.max(0.0) as usize).min(h - 1);
		let at = (yi * w + xi) * 4;
		[0, 1, 2, 3].map(|c| f32::from(texture.pixels[at + c]))
	};
	let (p00, p10, p01, p11) =
		(texel(x0, y0), texel(x0 + 1.0, y0), texel(x0, y0 + 1.0), texel(x0 + 1.0, y0 + 1.0));
	[0, 1, 2, 3].map(|c| {
		p00[c] * (1.0 - ax) * (1.0 - ay)
			+ p10[c] * ax * (1.0 - ay)
			+ p01[c] * (1.0 - ax) * ay
			+ p11[c] * ax * ay
	})
}

/// The grey of the depth picture for a depth key (draw-order.md O2a: a tile's far corner is key -1 from its middle and grey 255; one key
/// unit is 64 levels). At least 1: grey 0 is a pixel the depth picture does not draw. The model counts one level nearer than the ground
/// plane it stands on, so its foot is not lost to the floor it touches.
pub fn grey_of(key: f32) -> u8 {
	(GREY_RANGE - LEVELS_PER_KEY * (1.0 + key)).round().clamp(1.0, GREY_RANGE) as u8
}

/// The samples of each picture pixel averaged: colour weighted by alpha, alpha the mean, depth key weighted by alpha. The result is trimmed
/// to the pixels with some alpha.
fn average_down(
	samples: &[Sample],
	canvas: &Canvas,
) -> Option<ModelPicture> {
	let wide = canvas.width * SUPERSAMPLE;
	let count = (SUPERSAMPLE * SUPERSAMPLE) as f32;
	let mut pixels = vec![([0u8; 4], 0u8); canvas.width * canvas.height];
	for row in 0..canvas.height {
		for column in 0..canvas.width {
			let (mut colour, mut alpha, mut key) = ([0.0f32; 3], 0.0f32, 0.0f32);
			for dy in 0..SUPERSAMPLE {
				for dx in 0..SUPERSAMPLE {
					let s = samples[(row * SUPERSAMPLE + dy) * wide + column * SUPERSAMPLE + dx];
					let weight = s.colour[3];
					if weight <= 0.0 {
						continue;
					}
					for (sum, value) in colour.iter_mut().zip(s.colour) {
						*sum += value * weight;
					}
					alpha += weight;
					key += s.key * weight;
				}
			}
			if alpha <= 0.0 {
				continue;
			}
			let (rgba, grey) = &mut pixels[row * canvas.width + column];
			for channel in 0..3 {
				rgba[channel] = (colour[channel] / alpha).round().clamp(0.0, OPAQUE) as u8;
			}
			rgba[3] = (alpha / count).round().clamp(0.0, OPAQUE) as u8;
			*grey = grey_of(key / alpha);
		}
	}
	trim(&pixels, canvas)
}

fn trim(
	pixels: &[([u8; 4], u8)],
	canvas: &Canvas,
) -> Option<ModelPicture> {
	let drawn = |row: usize, column: usize| pixels[row * canvas.width + column].0[3] > 0;
	let rows: Vec<usize> =
		(0..canvas.height).filter(|&r| (0..canvas.width).any(|c| drawn(r, c))).collect();
	let columns: Vec<usize> =
		(0..canvas.width).filter(|&c| (0..canvas.height).any(|r| drawn(r, c))).collect();
	let (&top, &bottom) = (rows.first()?, rows.last()?);
	let (&left, &right) = (columns.first()?, columns.last()?);
	let (width, height) = (right - left + 1, bottom - top + 1);
	let mut rgba = Vec::with_capacity(width * height * 4);
	let mut depth = Vec::with_capacity(width * height);
	for row in top..=bottom {
		for column in left..=right {
			let (colour, grey) = pixels[row * canvas.width + column];
			rgba.extend_from_slice(&colour);
			depth.push(if colour[3] > 0 {
				grey
			} else {
				0
			});
		}
	}
	Some(ModelPicture {
		width: width as u32,
		height: height as u32,
		offset: (canvas.left + left as i32, canvas.top + top as i32),
		rgba,
		depth,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	/// One upright unit square of the plane z = 0, x from -1 to 0, y from 0 to 1, with a texture that is opaque red.
	fn upright_square() -> (Mesh, RgbaImage) {
		let mesh = Mesh {
			positions: vec![[-1.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]],
			uvs: vec![[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
			joints: vec![[0; 4]; 4],
			weights: vec![[1.0, 0.0, 0.0, 0.0]; 4],
			indices: vec![0, 2, 1, 2, 3, 1],
			nodes: Vec::new(),
			skin: None,
			clips: Vec::new(),
			texture_png: Vec::new(),
		};
		let texture = RgbaImage {
			width: 2,
			height: 2,
			pixels: [255, 0, 0, 255].repeat(4),
		};
		(mesh, texture)
	}

	const ON_THE_MIDDLE: Placement = Placement {
		translate: [0.0; 3],
		rotate_degrees: [0.0; 3],
	};

	#[test]
	fn a_model_standing_on_the_tile_middle_is_drawn_where_the_projection_puts_it() {
		let (mesh, texture) = upright_square();
		let picture = draw_model(&mesh, &mesh.positions, &texture, ON_THE_MIDDLE)
			.expect("the square is drawn");
		// one tile along an axis is 64 pixels across and 32 down; the square is one tile wide and 78.38 pixels high
		assert_eq!(picture.offset.0, 64);
		assert_eq!(picture.width, 64);
		assert!((picture.offset.1 - 146).abs() <= 1, "top at {}", picture.offset.1);
		let row = 30 * picture.width as usize * 4;
		assert_eq!(
			&picture.rgba[row..row + 4],
			&[255, 0, 0, 255],
			"the left column is whole red where the square is whole"
		);
	}

	#[test]
	fn the_depth_of_a_pixel_follows_its_place_on_the_tile_and_its_height() {
		let (mesh, texture) = upright_square();
		let picture = draw_model(&mesh, &mesh.positions, &texture, ON_THE_MIDDLE).expect("drawn");
		let width = picture.width as usize;
		let at = |row: usize, column: usize| picture.depth[row * width + column];
		// along the edge the key grows eastward, so the grey falls
		assert!(at(30, 1) > at(30, 62), "the near end of the edge has the smaller grey");
		assert!(
			at(2, 1) < at(60, 1),
			"higher on the same upright is nearer the viewer in the key, so a smaller grey"
		);
		assert!(
			picture
				.depth
				.iter()
				.zip(picture.rgba.chunks(4))
				.all(|(grey, p)| (p[3] > 0) == (*grey > 0))
		);
	}

	#[test]
	fn a_model_reaching_out_of_its_frame_is_drawn_whole() {
		let (mesh, texture) = upright_square();
		let beyond_the_frame = Placement {
			translate: [-1.5, 0.0, 0.0],
			rotate_degrees: [0.0; 3],
		};
		let picture =
			draw_model(&mesh, &mesh.positions, &texture, beyond_the_frame).expect("drawn");
		assert!(
			picture.offset.0 < 0,
			"the picture begins {} pixels from the frame's left edge",
			picture.offset.0
		);
	}

	#[test]
	fn a_face_that_turns_its_back_to_the_camera_is_not_drawn() {
		let (mut mesh, texture) = upright_square();
		mesh.indices = vec![0, 1, 2, 2, 1, 3];
		assert!(draw_model(&mesh, &mesh.positions, &texture, ON_THE_MIDDLE).is_none());
	}
}
