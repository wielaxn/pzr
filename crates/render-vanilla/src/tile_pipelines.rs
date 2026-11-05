//! The pipelines of the world pass: how a sprite's pixels are tested against what is already drawn.

use crate::targets::{COLOUR_FORMAT, depth_format};
use crate::vertices::VERTEX_BYTES;

/// Which pixels a pipeline may draw.
#[derive(Clone, Copy)]
pub enum DrawRule {
	/// Pixels the sprite's tile has not drawn on: they need the nearer depth, and now belong to the tile.
	TileIsAbsent,
	/// Pixels the sprite's tile has drawn on: always, over whatever is there.
	TileIsPresent,
	/// Pixels the tile one step west has drawn on: always, whatever the depth; they now belong to the sprite's tile (the
	/// stencil counts up from the west tile's id to this tile's).
	WestTileIsTop,
}

pub fn bind_group_layout_description() -> wgpu::BindGroupLayoutDescriptor<'static> {
	const ENTRIES: [wgpu::BindGroupLayoutEntry; 3] = [
		layout_entry(
			0,
			wgpu::BindingType::Buffer {
				ty: wgpu::BufferBindingType::Uniform,
				has_dynamic_offset: false,
				min_binding_size: None,
			},
		),
		layout_entry(1, texture_binding()),
		layout_entry(2, texture_binding()),
	];
	wgpu::BindGroupLayoutDescriptor {
		label: Some("tile bindings"),
		entries: &ENTRIES,
	}
}

/// The atlases are read texel by texel, so they need no filtering support.
const fn texture_binding() -> wgpu::BindingType {
	wgpu::BindingType::Texture {
		sample_type: wgpu::TextureSampleType::Float { filterable: false },
		view_dimension: wgpu::TextureViewDimension::D2,
		multisampled: false,
	}
}

const fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
	wgpu::BindGroupLayoutEntry {
		binding,
		visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
		ty,
		count: None,
	}
}

struct TestSettings {
	stencil_compare: wgpu::CompareFunction,
	stencil_pass: wgpu::StencilOperation,
	depth_compare: wgpu::CompareFunction,
	depth_write: bool,
}

fn settings_of(rule: DrawRule) -> TestSettings {
	match rule {
		DrawRule::TileIsAbsent => TestSettings {
			stencil_compare: wgpu::CompareFunction::NotEqual,
			stencil_pass: wgpu::StencilOperation::Replace,
			depth_compare: wgpu::CompareFunction::LessEqual,
			depth_write: true,
		},
		DrawRule::TileIsPresent => TestSettings {
			stencil_compare: wgpu::CompareFunction::Equal,
			stencil_pass: wgpu::StencilOperation::Keep,
			depth_compare: wgpu::CompareFunction::Always,
			depth_write: true,
		},
		DrawRule::WestTileIsTop => TestSettings {
			stencil_compare: wgpu::CompareFunction::Equal,
			stencil_pass: wgpu::StencilOperation::IncrementClamp,
			depth_compare: wgpu::CompareFunction::Always,
			depth_write: true,
		},
	}
}

pub fn make_pipeline(
	device: &wgpu::Device,
	module: &wgpu::ShaderModule,
	layout: &wgpu::PipelineLayout,
	rule: DrawRule,
) -> wgpu::RenderPipeline {
	let settings = settings_of(rule);
	let face = wgpu::StencilFaceState {
		compare: settings.stencil_compare,
		fail_op: wgpu::StencilOperation::Keep,
		depth_fail_op: wgpu::StencilOperation::Keep,
		pass_op: settings.stencil_pass,
	};
	let attributes = wgpu::vertex_attr_array![
		0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Float32, 4 => Float32, 5 => Float32, 6 => Float32
	];
	device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("tile pipeline"),
		layout: Some(layout),
		vertex: wgpu::VertexState {
			module,
			entry_point: Some("vertex_main"),
			compilation_options: Default::default(),
			buffers: &[Some(wgpu::VertexBufferLayout {
				array_stride: VERTEX_BYTES as u64,
				step_mode: wgpu::VertexStepMode::Vertex,
				attributes: &attributes,
			})],
		},
		primitive: wgpu::PrimitiveState::default(),
		depth_stencil: Some(wgpu::DepthStencilState {
			format: depth_format(),
			depth_write_enabled: Some(settings.depth_write),
			depth_compare: Some(settings.depth_compare),
			stencil: wgpu::StencilState {
				front: face,
				back: face,
				read_mask: 0xFF,
				write_mask: 0xFF,
			},
			bias: wgpu::DepthBiasState::default(),
		}),
		multisample: wgpu::MultisampleState::default(),
		fragment: Some(wgpu::FragmentState {
			module,
			entry_point: Some("fragment_main"),
			compilation_options: Default::default(),
			targets: &[Some(wgpu::ColorTargetState {
				format: COLOUR_FORMAT,
				blend: Some(wgpu::BlendState {
					color: wgpu::BlendComponent {
						src_factor: wgpu::BlendFactor::SrcAlpha,
						dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
						operation: wgpu::BlendOperation::Add,
					},
					alpha: wgpu::BlendComponent::OVER,
				}),
				write_mask: wgpu::ColorWrites::ALL,
			})],
		}),
		multiview_mask: None,
		cache: None,
	})
}
