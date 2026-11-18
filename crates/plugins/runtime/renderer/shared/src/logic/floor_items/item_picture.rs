//! The picture of one floor item: its model placed at its place on the square, turned by its own turn, drawn with the orthographic camera of
//! the tile projection (models-scene.md MS3, MS21) into the frame of its square.

use crate::models::{Faces, ModelPicture, Placement, draw_model_shaded, grey_of};

use super::{FloorItem, ItemLook, ItemModel, ModelLight, WorldAttachment};

/// Height units of a model (the models camera's) in one level of the world (models-scene.md MS3).
const HEIGHT_UNITS_PER_LEVEL: f64 = 2.449_49;
/// Key units one height unit adds to a depth key (draw-order.md O2): a level counts 2.
const KEY_PER_HEIGHT_UNIT: f64 = 2.0 / HEIGHT_UNITS_PER_LEVEL;
// fitted: the light a model picture is raised by after its colours are scaled, in levels of 255: stock = 0.68 times the texture plus 12 on the flat tops of
// the newspaper, calculator, pillow, book and apple of `items-g2` (lighting off, noon, clear); held on the other types of that run.
const LIGHT_ADDED_LEVELS: f32 = 12.0;
/// The middle of a square, where its picture frame is centred.
const SQUARE_MIDDLE: f64 = 0.5;

/// The picture of the item, in the frame of its square; `None` when nothing of the model shows.
// pzr:dev D570 each distinct item, place and turn gets its own picture at the full resolution of the screen, where the stock draws each model once into an atlas sheet at a fixed resolution
pub fn item_picture(
	item: &FloorItem,
	look: &ItemLook,
	model: &ItemModel,
) -> Option<ModelPicture> {
	let positions = placed_vertices(item, look, model);
	let placement = Placement {
		translate: [0.0; 3],
		rotate_degrees: [0.0; 3],
	};
	let shades = vertex_shades(item, look, model);
	let mut picture = draw_model_shaded(
		&model.mesh,
		&positions,
		&model.texture,
		placement,
		Faces::Both,
		&shades,
		LIGHT_ADDED_LEVELS,
	)?;
	// one depth for the whole picture: the item's own place (models-scene.md MS21)
	let key = item_key(item);
	let grey = grey_of(key as f32);
	for (depth, pixel) in picture.depth.iter_mut().zip(picture.rgba.chunks(4)) {
		*depth = if pixel[3] > 0 {
			grey
		} else {
			0
		};
	}
	Some(picture)
}

/// How much of its colour each vertex of the model keeps in the light of the day: the model's own share plus its share of the light from above,
/// by the surface direction turned the way the model lies. One number for all vertices of a model that gives no surface directions.
fn vertex_shades(
	item: &FloorItem,
	look: &ItemLook,
	model: &ItemModel,
) -> Vec<f32> {
	let ModelLight {
		own_share,
		from_above_share,
	} = model.light;
	if model.normals.is_empty() || from_above_share == 0.0 {
		return vec![own_share + from_above_share; model.mesh.positions.len()];
	}
	let orientation = if look.lies_flat {
		model.lying
	} else {
		model.standing
	};
	let turn = ((item.turn_degrees + orientation.turn_offset_degrees) as f32).to_radians();
	let (sin, cos) = turn.sin_cos();
	model
		.normals
		.iter()
		.map(|normal| {
			let lying = look
				.world_attachment
				.as_ref()
				.map_or(*normal, |attachment| turn_like_attachment(*normal, attachment));
			let [x, y, up] = orientation
				.axes
				.map(|row| row[0] * lying[0] + row[1] * lying[1] + row[2] * lying[2]);
			let (east, south) = (x * cos - y * sin, x * sin + y * cos);
			let length = (east * east + south * south + up * up).sqrt().max(f32::EPSILON);
			own_share + from_above_share * (up / length).max(0.0)
		})
		.collect()
}

/// A surface direction as the model's `world` attachment turns it (the point's shift does not apply).
fn turn_like_attachment(
	direction: [f32; 3],
	attachment: &WorldAttachment,
) -> [f32; 3] {
	let [rx, ry, rz] = attachment.rotate_degrees.map(f32::to_radians);
	turn_about_z(turn_about_y(turn_about_x(direction, -rx), -ry), -rz)
}

/// A point of the mesh as the model's `world` attachment puts it: the attachment's point at the origin and its turn undone, so the model lies the
/// way the script says it lies on the ground.
fn lie_on_ground(
	point: [f32; 3],
	attachment: &WorldAttachment,
) -> [f32; 3] {
	let moved = [0, 1, 2].map(|axis| point[axis] - attachment.offset[axis]);
	let [rx, ry, rz] = attachment.rotate_degrees.map(f32::to_radians);
	// the turn about x, then y, then z is undone in the opposite order
	turn_about_z(turn_about_y(turn_about_x(moved, -rx), -ry), -rz)
}

fn turn_about_x(
	[x, y, z]: [f32; 3],
	angle: f32,
) -> [f32; 3] {
	let (sin, cos) = angle.sin_cos();
	[x, y * cos - z * sin, y * sin + z * cos]
}

fn turn_about_y(
	[x, y, z]: [f32; 3],
	angle: f32,
) -> [f32; 3] {
	let (sin, cos) = angle.sin_cos();
	[x * cos + z * sin, y, -x * sin + z * cos]
}

fn turn_about_z(
	[x, y, z]: [f32; 3],
	angle: f32,
) -> [f32; 3] {
	let (sin, cos) = angle.sin_cos();
	[x * cos - y * sin, x * sin + y * cos, z]
}

/// The depth key of the item's place: the ground axes from the middle of the square and the height.
fn item_key(item: &FloorItem) -> f64 {
	let (u, v) = (item.offset.0 - SQUARE_MIDDLE, item.offset.1 - SQUARE_MIDDLE);
	u + v + KEY_PER_HEIGHT_UNIT * item.height * HEIGHT_UNITS_PER_LEVEL
}

/// Every corner of the model at its place, as the drawing takes them: the ground axes mirrored and the height second (as for the models of
/// the map's objects).
fn placed_vertices(
	item: &FloorItem,
	look: &ItemLook,
	model: &ItemModel,
) -> Vec<[f32; 3]> {
	let size = (f64::from(look.scale) * model.tiles_per_unit) as f32;
	let orientation = if look.lies_flat {
		model.lying
	} else {
		model.standing
	};
	let turn = ((item.turn_degrees + orientation.turn_offset_degrees) as f32).to_radians();
	let (sin, cos) = turn.sin_cos();
	let origin = (
		(item.offset.0 - SQUARE_MIDDLE) as f32,
		(item.offset.1 - SQUARE_MIDDLE) as f32,
		(item.height * HEIGHT_UNITS_PER_LEVEL) as f32,
	);
	model
		.mesh
		.positions
		.iter()
		.map(|corner| {
			let on_ground = look
				.world_attachment
				.as_ref()
				.map_or(*corner, |attachment| lie_on_ground(*corner, attachment));
			let [x, y, up] = orientation.axes.map(|row| {
				(row[0] * on_ground[0] + row[1] * on_ground[1] + row[2] * on_ground[2]) * size
			});
			let (east, south) = (x * cos - y * sin, x * sin + y * cos);
			[-(origin.0 + east), origin.2 + up, -(origin.1 + south)]
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use pz_assets::RgbaImage;

	use super::super::Orientation;
	use super::*;
	use crate::models::Mesh;

	const FLAT: Orientation = Orientation {
		axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
		turn_offset_degrees: 0.0,
	};

	/// A flat square of one mesh unit across, centred on the model's origin, two triangles facing up, with an opaque red texture.
	fn flat_square() -> ItemModel {
		let corner = |x: f32, y: f32| [x, y, 0.0];
		let positions = vec![
			corner(-0.5, -0.5),
			corner(0.5, -0.5),
			corner(0.5, 0.5),
			corner(-0.5, -0.5),
			corner(0.5, 0.5),
			corner(-0.5, 0.5),
		];
		let corners = positions.len();
		ItemModel {
			mesh: Mesh {
				positions,
				uvs: vec![[0.5, 0.5]; corners],
				joints: vec![[0; 4]; corners],
				weights: vec![[1.0, 0.0, 0.0, 0.0]; corners],
				indices: (0..corners as u32).collect(),
				nodes: Vec::new(),
				skin: None,
				clips: Vec::new(),
				texture_png: Vec::new(),
			},
			texture: RgbaImage {
				width: 2,
				height: 2,
				pixels: [255, 0, 0, 255].repeat(4),
			},
			tiles_per_unit: 1.0,
			standing: FLAT,
			lying: FLAT,
			normals: Vec::new(),
			light: ModelLight {
				own_share: 1.0,
				from_above_share: 0.0,
			},
		}
	}

	fn square_look() -> ItemLook {
		ItemLook {
			mesh: "WorldItems/Square".to_owned(),
			texture: None,
			scale: 1.0,
			world_attachment: None,
			lies_flat: false,
		}
	}

	fn item_at(
		offset: (f64, f64),
		height: f64,
		turn_degrees: f64,
	) -> FloorItem {
		FloorItem {
			square: (0, 0, 0),
			full_type: "Base.Square".to_owned(),
			offset,
			height,
			turn_degrees,
			highlight: None,
		}
	}

	#[test]
	fn a_flat_tile_sized_item_in_the_middle_of_its_square_covers_the_squares_diamond() {
		let picture = item_picture(&item_at((0.5, 0.5), 0.0, 0.0), &square_look(), &flat_square())
			.expect("drawn");
		// a tile is 128 pixels across and 64 down (projection W1), its middle at (64, 224) of the frame
		assert!((picture.width as i32 - 128).abs() <= 2, "width {}", picture.width);
		assert!((picture.height as i32 - 64).abs() <= 2, "height {}", picture.height);
		assert!(picture.offset.0.abs() <= 1, "left {}", picture.offset.0);
		assert!((picture.offset.1 - 192).abs() <= 1, "top {}", picture.offset.1);
	}

	#[test]
	fn a_level_of_height_lifts_the_picture_by_192_pixels() {
		let on_floor = item_picture(&item_at((0.5, 0.5), 0.0, 0.0), &square_look(), &flat_square())
			.expect("drawn");
		let raised = item_picture(&item_at((0.5, 0.5), 0.5, 0.0), &square_look(), &flat_square())
			.expect("drawn");
		assert!((on_floor.offset.1 - raised.offset.1 - 96).abs() <= 1);
	}

	#[test]
	fn a_place_inside_the_square_moves_the_picture_by_the_projection() {
		let middle = item_picture(&item_at((0.5, 0.5), 0.0, 0.0), &square_look(), &flat_square())
			.expect("drawn");
		let east = item_picture(&item_at((0.75, 0.5), 0.0, 0.0), &square_look(), &flat_square())
			.expect("drawn");
		// a quarter of a square east is 16 pixels right and 8 down
		assert!((east.offset.0 - middle.offset.0 - 16).abs() <= 1);
		assert!((east.offset.1 - middle.offset.1 - 8).abs() <= 1);
	}

	#[test]
	fn the_whole_picture_has_the_depth_of_the_items_place() {
		let picture = item_picture(&item_at((0.5, 0.5), 0.0, 30.0), &square_look(), &flat_square())
			.expect("drawn");
		let drawn: Vec<u8> = picture
			.depth
			.iter()
			.zip(picture.rgba.chunks(4))
			.filter(|(_, pixel)| pixel[3] > 0)
			.map(|(depth, _)| *depth)
			.collect();
		assert!(!drawn.is_empty());
		assert!(drawn.iter().all(|depth| *depth == drawn[0]), "one depth value");
	}
}
