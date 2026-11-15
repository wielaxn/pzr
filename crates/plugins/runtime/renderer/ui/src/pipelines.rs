//! The pipelines of the interface painter: quads under a clip test or none, with the alpha test on or off, and the two that mark the stencil.

use pz_render_shared::gpu::GpuContext;

use crate::vertex::VERTEX_BYTES;

const SHADER: &str = include_str!("ui.wgsl");
/// The colour of every picture: 8 bits per channel, as the screen shows them.
pub const COLOUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The clip is a stencil of 8 bits a pixel (spec/ui/drawing.md D30).
pub const STENCIL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Stencil8;
const ALPHA_TEST_NAME: &str = "ALPHA_TEST";

/// Which pipeline a step uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PipelineKey {
	/// Quads drawn on the screen; with the clip test they pass only where the stencil equals the reference.
	Draw {
		clip_test: bool,
		alpha_test: bool,
		/// The picture's colour is already multiplied by its alpha (a model preview's picture), so it is added as it is.
		premultiplied: bool,
	},
	/// A mark that raises the stencil where it equals the reference.
	Raise,
	/// A mark that lowers the stencil where it equals the reference.
	Lower,
}

const ALL_KEYS: [PipelineKey; 10] = [
	draw_key(false, false, false),
	draw_key(false, true, false),
	draw_key(true, false, false),
	draw_key(true, true, false),
	draw_key(false, false, true),
	draw_key(false, true, true),
	draw_key(true, false, true),
	draw_key(true, true, true),
	PipelineKey::Raise,
	PipelineKey::Lower,
];

const fn draw_key(
	clip_test: bool,
	alpha_test: bool,
	premultiplied: bool,
) -> PipelineKey {
	PipelineKey::Draw {
		clip_test,
		alpha_test,
		premultiplied,
	}
}

/// The pipelines and the layouts of their bindings.
pub struct Pipelines {
	pub window_layout: wgpu::BindGroupLayout,
	pub picture_layout: wgpu::BindGroupLayout,
	pipelines: Vec<(PipelineKey, wgpu::RenderPipeline)>,
}

impl Pipelines {
	/// Builds the pipelines that draw onto pictures of [`COLOUR_FORMAT`].
	pub fn new(context: &GpuContext) -> Pipelines {
		let device = &context.device;
		let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("interface shader"),
			source: wgpu::ShaderSource::Wgsl(SHADER.into()),
		});
		let window_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("interface window"),
			entries: &[wgpu::BindGroupLayoutEntry {
				binding: 0,
				visibility: wgpu::ShaderStages::VERTEX,
				ty: wgpu::BindingType::Buffer {
					ty: wgpu::BufferBindingType::Uniform,
					has_dynamic_offset: false,
					min_binding_size: None,
				},
				count: None,
			}],
		});
		let picture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
			label: Some("interface picture"),
			entries: &[
				wgpu::BindGroupLayoutEntry {
					binding: 0,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Texture {
						sample_type: wgpu::TextureSampleType::Float {
							filterable: true,
						},
						view_dimension: wgpu::TextureViewDimension::D2,
						multisampled: false,
					},
					count: None,
				},
				wgpu::BindGroupLayoutEntry {
					binding: 1,
					visibility: wgpu::ShaderStages::FRAGMENT,
					ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
					count: None,
				},
			],
		});
		let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
			label: Some("interface layout"),
			bind_group_layouts: &[Some(&window_layout), Some(&picture_layout)],
			immediate_size: 0,
		});
		let pipelines = ALL_KEYS
			.iter()
			.map(|key| (*key, make_pipeline(context, &module, &layout, *key)))
			.collect();
		Pipelines {
			window_layout,
			picture_layout,
			pipelines,
		}
	}

	pub fn get(
		&self,
		key: PipelineKey,
	) -> &wgpu::RenderPipeline {
		&self
			.pipelines
			.iter()
			.find(|(candidate, _)| *candidate == key)
			.expect("every key has a pipeline")
			.1
	}
}

fn stencil_face(
	compare: wgpu::CompareFunction,
	pass_op: wgpu::StencilOperation,
) -> wgpu::StencilFaceState {
	wgpu::StencilFaceState {
		compare,
		fail_op: wgpu::StencilOperation::Keep,
		depth_fail_op: wgpu::StencilOperation::Keep,
		pass_op,
	}
}

/// The stencil state of a pipeline: the compare against the reference, the operation on a pass, and whether the stencil may be written.
fn stencil_state(key: PipelineKey) -> wgpu::StencilState {
	use wgpu::CompareFunction::{Always, Equal};
	use wgpu::StencilOperation::{DecrementClamp, IncrementClamp, Keep};
	let (face, write_mask) = match key {
		PipelineKey::Draw {
			clip_test: false,
			..
		} => (stencil_face(Always, Keep), 0),
		PipelineKey::Draw {
			clip_test: true,
			..
		} => (stencil_face(Equal, Keep), 0),
		PipelineKey::Raise => (stencil_face(Equal, IncrementClamp), 0xFF),
		PipelineKey::Lower => (stencil_face(Equal, DecrementClamp), 0xFF),
	};
	wgpu::StencilState {
		front: face,
		back: face,
		read_mask: 0xFF,
		write_mask,
	}
}

/// The source colour as it is plus the destination by one minus the source alpha, per channel.
const PREMULTIPLIED_BLENDING: wgpu::BlendState = wgpu::BlendState {
	color: wgpu::BlendComponent {
		src_factor: wgpu::BlendFactor::One,
		dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
		operation: wgpu::BlendOperation::Add,
	},
	alpha: wgpu::BlendComponent {
		src_factor: wgpu::BlendFactor::One,
		dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
		operation: wgpu::BlendOperation::Add,
	},
};

fn make_pipeline(
	context: &GpuContext,
	module: &wgpu::ShaderModule,
	layout: &wgpu::PipelineLayout,
	key: PipelineKey,
) -> wgpu::RenderPipeline {
	let (alpha_test, writes_colour, premultiplied) = match key {
		PipelineKey::Draw {
			alpha_test,
			premultiplied,
			..
		} => (alpha_test, true, premultiplied),
		// A mark keeps the pixels of the shape whose picture has alpha above 0 (a circle).
		PipelineKey::Raise | PipelineKey::Lower => (true, false, false),
	};
	let attributes = [
		wgpu::VertexAttribute {
			format: wgpu::VertexFormat::Float32x2,
			offset: 0,
			shader_location: 0,
		},
		wgpu::VertexAttribute {
			format: wgpu::VertexFormat::Float32x2,
			offset: 8,
			shader_location: 1,
		},
		wgpu::VertexAttribute {
			format: wgpu::VertexFormat::Unorm8x4,
			offset: 16,
			shader_location: 2,
		},
	];
	let constants = [(
		ALPHA_TEST_NAME,
		if alpha_test {
			1.0
		} else {
			0.0
		},
	)];
	context.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("interface pipeline"),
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
			format: STENCIL_FORMAT,
			depth_write_enabled: Some(false),
			depth_compare: Some(wgpu::CompareFunction::Always),
			stencil: stencil_state(key),
			bias: wgpu::DepthBiasState::default(),
		}),
		multisample: wgpu::MultisampleState::default(),
		fragment: Some(wgpu::FragmentState {
			module,
			entry_point: Some("fragment_main"),
			compilation_options: wgpu::PipelineCompilationOptions {
				constants: &constants,
				..Default::default()
			},
			targets: &[Some(wgpu::ColorTargetState {
				format: COLOUR_FORMAT,
				// Source over destination, per channel: the colour is the source colour times its alpha plus the destination times one minus
				// that alpha, and the alpha accumulates the same way (spec/ui/drawing.md D9).
				blend: Some(if premultiplied {
					PREMULTIPLIED_BLENDING
				} else {
					wgpu::BlendState::ALPHA_BLENDING
				}),
				write_mask: if writes_colour {
					wgpu::ColorWrites::ALL
				} else {
					wgpu::ColorWrites::empty()
				},
			})],
		}),
		multiview_mask: None,
		cache: None,
	})
}
