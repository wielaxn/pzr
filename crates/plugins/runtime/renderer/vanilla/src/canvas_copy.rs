//! Copying one canvas into another of the same size: a canvas made by drawing a part of the held one again starts as a copy of it.

use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::CANVAS_LAYERS;

/// Copies the colour layers and the depth and stencil buffer of `from` into `to`; both are `size` pixels.
pub fn copy_canvas(
	encoder: &mut wgpu::CommandEncoder,
	from: CanvasTextures<'_>,
	to: CanvasTextures<'_>,
	size: (u32, u32),
) {
	encoder.copy_texture_to_texture(
		from.colour.as_image_copy(),
		to.colour.as_image_copy(),
		wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: CANVAS_LAYERS,
		},
	);
	encoder.copy_texture_to_texture(
		from.depth.as_image_copy(),
		to.depth.as_image_copy(),
		wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
	);
}
