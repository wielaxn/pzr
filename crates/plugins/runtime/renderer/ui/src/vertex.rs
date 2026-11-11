//! The vertex of an interface quad and the six vertices (two triangles) of a quad.

use pz_ui::Quad;

/// A corner of a quad: its place in window pixels, its texture coordinates (normalised) and its colour bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
	pub position: [f32; 2],
	pub uv: [f32; 2],
	pub colour: [u8; 4],
}

/// The size in bytes of a vertex.
pub const VERTEX_BYTES: usize = 20;

/// The corners of the two triangles a quad is drawn as: (0, 1, 2) and (0, 2, 3).
const TRIANGLE_CORNERS: [usize; 6] = [0, 1, 2, 0, 2, 3];

/// The vertices of a quad whose texture coordinates were divided by the size of its picture.
pub fn quad_vertices(
	quad: &Quad,
	picture_size: Option<(f32, f32)>,
) -> [Vertex; 6] {
	let uvs = single_texel_uvs(&quad.uvs).unwrap_or(quad.uvs);
	TRIANGLE_CORNERS.map(|corner| {
		let [u, v] = uvs[corner];
		let uv = match picture_size {
			Some((width, height)) => [u / width, v / height],
			None => [0.0, 0.0],
		};
		Vertex {
			position: quad.corners[corner],
			uv,
			colour: quad.colour,
		}
	})
}

/// A quad that samples one texel (a texture of 1 by 1 pixel: the `white` picture of the flat lines and bars) is always sampled nearest, whatever
/// the filter of its picture (spec/ui/textures.md X9): every corner gets the centre of the texel, so no neighbour of the texture on its page
/// blends in. None for any other quad.
fn single_texel_uvs(uvs: &[[f32; 2]; 4]) -> Option<[[f32; 2]; 4]> {
	let spread = |axis: usize| {
		let (low, high) = uvs
			.iter()
			.fold((f32::MAX, f32::MIN), |(low, high), uv| (low.min(uv[axis]), high.max(uv[axis])));
		(low, high - low)
	};
	let ((left, width), (top, height)) = (spread(0), spread(1));
	(width > 0.0 && width <= 1.0 && height > 0.0 && height <= 1.0)
		.then(|| [[left.floor() + 0.5, top.floor() + 0.5]; 4])
}

/// The bytes of vertices for the GPU.
pub fn vertex_bytes(vertices: &[Vertex]) -> Vec<u8> {
	let mut bytes = Vec::with_capacity(vertices.len() * VERTEX_BYTES);
	for vertex in vertices {
		bytes.extend(vertex.position.iter().flat_map(|v| v.to_le_bytes()));
		bytes.extend(vertex.uv.iter().flat_map(|v| v.to_le_bytes()));
		bytes.extend(vertex.colour);
	}
	bytes
}

#[cfg(test)]
mod tests {
	use pz_assets::PictureId;

	use super::*;

	#[test]
	fn a_quad_is_two_triangles_sharing_a_diagonal_with_normalised_coordinates() {
		let quad = Quad {
			corners: [[10.0, 20.0], [30.0, 20.0], [30.0, 40.0], [10.0, 40.0]],
			uvs: [[0.0, 0.0], [32.0, 0.0], [32.0, 64.0], [0.0, 64.0]],
			colour: [1, 2, 3, 4],
			picture: Some(PictureId(0)),
		};
		let vertices = quad_vertices(&quad, Some((64.0, 64.0)));
		let positions: Vec<_> = vertices.iter().map(|v| v.position).collect();
		assert_eq!(
			positions,
			[[10.0, 20.0], [30.0, 20.0], [30.0, 40.0], [10.0, 20.0], [30.0, 40.0], [10.0, 40.0]]
		);
		assert_eq!(vertices[1].uv, [0.5, 0.0]);
		assert_eq!(vertices[2].uv, [0.5, 1.0]);
		assert_eq!(vertices[0].colour, [1, 2, 3, 4]);
		assert_eq!(vertex_bytes(&vertices).len(), 6 * VERTEX_BYTES);
	}

	/// X9: a texture of one pixel is always sampled nearest, so all its corners sample the centre of the texel.
	#[test]
	fn a_quad_of_a_one_pixel_texture_samples_the_texel_centre() {
		let quad = Quad {
			corners: [[0.0, 0.0], [10.0, 0.0], [10.0, 2.0], [0.0, 2.0]],
			uvs: [[363.0, 256.0], [364.0, 256.0], [364.0, 257.0], [363.0, 257.0]],
			colour: [255; 4],
			picture: Some(PictureId(6)),
		};
		let vertices = quad_vertices(&quad, Some((512.0, 512.0)));
		assert!(vertices.iter().all(|v| v.uv == [363.5 / 512.0, 256.5 / 512.0]));
	}
}
