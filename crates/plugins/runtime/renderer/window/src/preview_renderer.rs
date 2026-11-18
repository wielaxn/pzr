//! The 3D pass of the model previews of the interface (`UI3DModel`): the character of a preview element drawn upright from the front into a picture of
//! the element's size, with the same 3D pass that draws the played character (spec/ui/drawing.md D38). The painter asks for the picture by the
//! element; the interface host hands over the scenes of the frame before it paints.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_render_shared::character_model::preview_placement::preview_rows;
use pz_render_shared::character_model::{BodyPlacement, ClipSampler};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::types::preview_scene::PreviewScene;
use pz_render_shared::view::CANVAS_DEPTH_FORMAT;
use pz_render_ui::{ElementId, ModelSource};
use pz_render_vanilla::model_pass::{
	BodyDraw, BodyLighting, MeshDraw, ModelPass, ModelTarget, PictureScale,
};

const COLOUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The textures one preview draws into: its picture (premultiplied colour), the picture of what floors contributed to it, which the 3D pass writes and
/// a preview has none of, and the depth and stencil buffer the body is tested against.
struct PreviewTarget {
	size: (u32, u32),
	colour: wgpu::TextureView,
	floor: wgpu::TextureView,
	depth: wgpu::TextureView,
}

/// Draws the scenes the interface host gives it into pictures for the painter.
pub struct PreviewRenderer {
	context: GpuContext,
	pass: ModelPass,
	models: CharacterModels,
	install: PathBuf,
	clips: HashMap<String, Option<ClipSampler>>,
	targets: HashMap<ElementId, PreviewTarget>,
	scenes: HashMap<ElementId, PreviewScene>,
}

impl PreviewRenderer {
	/// A renderer on the device that reads the bodies, clothes and clips of `install`.
	pub fn new(
		context: &GpuContext,
		install: &Path,
	) -> PreviewRenderer {
		PreviewRenderer {
			context: context.clone(),
			pass: ModelPass::new(context),
			models: CharacterModels::at(install.to_path_buf()),
			install: install.to_path_buf(),
			clips: HashMap::new(),
			targets: HashMap::new(),
			scenes: HashMap::new(),
		}
	}

	/// The scenes of the frame about to be painted, in place of the last frame's.
	pub fn set_scenes(
		&mut self,
		scenes: Vec<(ElementId, PreviewScene)>,
	) {
		self.scenes = scenes.into_iter().collect();
	}

	/// The body of the scene: its meshes in the pose of its animation (the bind pose without one).
	fn posed_body(
		&mut self,
		scene: &PreviewScene,
	) -> Option<PosedBody> {
		let loaded = match &scene.look {
			Some(look) => self.models.dressed(scene.sex, look),
			None => self.models.body(scene.sex),
		}?;
		let pose = scene.animation.as_ref().and_then(|animation| {
			let sampler = self.clip(&animation.clip)?;
			Some(sampler.pose_at(animation.seconds))
		});
		let body = BodyToDraw {
			meshes: loaded.meshes,
			rest: loaded.rest,
			placement: BodyPlacement {
				feet_pixel: (0.0, 0.0),
				feet_key: 0.0,
				angle: scene.angle,
				sex: scene.sex,
				origin: (0, 0),
			},
			footprint: loaded.footprint,
			own_tile: (0, 0, 0),
			shadow: None,
		};
		Some(PosedBody::of(&body, pose.as_ref()))
	}

	/// The clip of the install, read the first time it is asked for; none (told once) when the install has no such clip.
	fn clip(
		&mut self,
		name: &str,
	) -> Option<&ClipSampler> {
		let install = &self.install;
		self.clips
			.entry(name.to_owned())
			.or_insert_with(|| match ClipSampler::load(install, name) {
				Ok(sampler) => Some(sampler),
				Err(why) => {
					eprintln!("WARNING: a preview animation is left out: {why}");
					None
				}
			})
			.as_ref()
	}

	/// The textures of the element, made again when its size changes.
	fn target(
		&mut self,
		element: ElementId,
		size: (u32, u32),
	) -> &PreviewTarget {
		let stale = self.targets.get(&element).is_none_or(|have| have.size != size);
		if stale {
			let target = make_target(&self.context, size);
			self.targets.insert(element, target);
		}
		&self.targets[&element]
	}

	fn draw(
		&mut self,
		element: ElementId,
		size: (u32, u32),
		body: &PosedBody,
		scene: &PreviewScene,
	) {
		let rows = preview_rows(size, &scene.framing, scene.angle);
		let draw = BodyDraw {
			meshes: body
				.meshes
				.iter()
				.map(|mesh| MeshDraw {
					model: &mesh.model,
					palette: &mesh.palette,
					tint: mesh.tint,
					hue: mesh.hue,
				})
				.collect(),
			rows,
			area: (0, 0, size.0, size.1),
			depth_origin: (0, 0),
			meets_late_layers: false,
			lighting: preview_lighting(),
			scale: PictureScale::NONE,
			shadow: None,
		};
		let context = self.context.clone();
		self.target(element, size);
		let target = &self.targets[&element];
		let mut encoder = context.device.create_command_encoder(&Default::default());
		clear(&mut encoder, target);
		self.pass.record(
			&context,
			&mut encoder,
			&[draw],
			&ModelTarget {
				colour: &target.colour,
				floor: &target.floor,
				depth: &target.depth,
				tiles: None,
				size,
				smallest_key: 0,
				tile_id: 0,
				region: None,
			},
		);
		context.queue.submit([encoder.finish()]);
	}
}

impl ModelSource for PreviewRenderer {
	fn model_picture(
		&mut self,
		element: ElementId,
		size: (u32, u32),
	) -> Option<wgpu::TextureView> {
		let scene = self.scenes.get(&element)?.clone();
		let body = self.posed_body(&scene)?;
		self.draw(element, size, &body, &scene);
		Some(self.targets[&element].colour.clone())
	}
}

fn make_target(
	context: &GpuContext,
	size: (u32, u32),
) -> PreviewTarget {
	let make = |label: &str, format, usage| {
		context
			.device
			.create_texture(&wgpu::TextureDescriptor {
				label: Some(label),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format,
				usage,
				view_formats: &[],
			})
			.create_view(&Default::default())
	};
	let colour_usage =
		wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
	PreviewTarget {
		size,
		colour: make("preview picture", COLOUR_FORMAT, colour_usage),
		floor: make("preview floors", COLOUR_FORMAT, colour_usage),
		depth: make("preview depth", CANVAS_DEPTH_FORMAT, colour_usage),
	}
}

/// Clears the picture to nothing and the depth to the far plane, so the body is tested against an empty scene.
fn clear(
	encoder: &mut wgpu::CommandEncoder,
	target: &PreviewTarget,
) {
	let clear_colour = |view| {
		Some(wgpu::RenderPassColorAttachment {
			view,
			depth_slice: None,
			resolve_target: None,
			ops: wgpu::Operations {
				load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
				store: wgpu::StoreOp::Store,
			},
		})
	};
	let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
		label: Some("preview clear"),
		color_attachments: &[clear_colour(&target.colour), clear_colour(&target.floor)],
		depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
			view: &target.depth,
			depth_ops: Some(wgpu::Operations {
				load: wgpu::LoadOp::Clear(1.0),
				store: wgpu::StoreOp::Store,
			}),
			stencil_ops: Some(wgpu::Operations {
				load: wgpu::LoadOp::Clear(0),
				store: wgpu::StoreOp::Store,
			}),
		}),
		timestamp_writes: None,
		occlusion_query_set: None,
		multiview_mask: None,
	});
}

/// The ambient light on a preview's character, and its one lamp: a direction in the model's frame (from the character's left front and above, as seen
/// from the front) and the lamp's strength.
// fitted: the creation screen's picture of the stock (`create_male.png`), the skin of the body, 4,666 pixels; the grid of ambient 0.4 to 0.6, strength 0.2 to 0.5 and nine lamp directions gave a skin error of 25.5 of 255 (flat light of 1: 76.9, flat 0.7: 33.3); one build, one picture
const AMBIENT: f32 = 0.5;
const LAMP_DIRECTION: [f32; 4] = [0.7, 0.2, -0.6, 0.0];
const LAMP_STRENGTH: f32 = 0.3;

// pzr:dev D630 a preview's character is lit by one ambient and one lamp fitted on a picture of the stock; the stock's own preview lighting is not specified
fn preview_lighting() -> BodyLighting {
	let mut lighting = BodyLighting::FULL_AMBIENT;
	lighting.ambient = [AMBIENT; 3];
	lighting.direction[0] = LAMP_DIRECTION;
	lighting.colour[0] = [LAMP_STRENGTH, LAMP_STRENGTH, LAMP_STRENGTH, 0.0];
	lighting
}
