//! Running a canvas step so that a GPU error becomes an error value: a texture the device refuses (too large, out of memory) does not
//! panic the scene thread, it fails the step and the caller falls back.

use pz_render_shared::gpu::{GpuContext, block_on};

/// Runs `step` with the device's validation and out-of-memory errors collected instead of raised. `Err` carries the first error the
/// device reported; a step's own error is passed through as its message.
pub fn guarded<T, E: std::fmt::Display>(
	context: &GpuContext,
	step: impl FnOnce() -> Result<T, E>,
) -> Result<T, String> {
	let memory_scope = context.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
	let validation_scope = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
	let result = step();
	let validation = block_on(validation_scope.pop());
	let memory = block_on(memory_scope.pop());
	if let Some(error) = validation.or(memory) {
		return Err(error.to_string());
	}
	result.map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::gpu::GpuContext;

	/// A device whose texture side limit is `limit`, or `None` on a machine with no adapter.
	fn device_with_limit(limit: u32) -> Option<GpuContext> {
		let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
			backends: wgpu::Backends::VULKAN,
			..wgpu::InstanceDescriptor::new_without_display_handle()
		});
		let adapter =
			block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
		let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
			label: Some("small texture limit"),
			required_limits: wgpu::Limits {
				max_texture_dimension_2d: limit,
				..wgpu::Limits::default()
			},
			..Default::default()
		}))
		.ok()?;
		Some(GpuContext::from_parts(device, queue, &adapter.get_info(), false))
	}

	fn make_texture(
		context: &GpuContext,
		side: u32,
	) -> Result<wgpu::Texture, String> {
		Ok(context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("canvas under test"),
			size: wgpu::Extent3d {
				width: side,
				height: side / 2,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: wgpu::TextureFormat::Rgba8Unorm,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
			view_formats: &[],
		}))
	}

	#[test]
	fn a_texture_over_the_device_limit_is_an_error_not_a_panic() {
		let Some(context) = device_with_limit(1024) else {
			eprintln!("no Vulkan adapter on this machine: skipped");
			return;
		};
		assert_eq!(context.max_texture_side(), 1024);
		let refused = guarded(&context, || make_texture(&context, 2048));
		assert!(refused.is_err(), "a 2048 wide texture on a 1024 device was accepted");
		let allowed = guarded(&context, || make_texture(&context, 1024));
		assert!(allowed.is_ok(), "{:?}", allowed.err());
	}

	#[test]
	fn a_step_error_comes_back_as_its_message() {
		let Some(context) = device_with_limit(1024) else {
			return;
		};
		let failed = guarded(&context, || Err::<(), _>("the world has no chunk"));
		assert_eq!(failed, Err("the world has no chunk".to_owned()));
	}
}
