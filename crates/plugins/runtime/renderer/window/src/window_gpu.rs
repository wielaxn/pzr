//! Opening the GPU for a window: the Vulkan instance, the surface on the window, an adapter that can draw to it,
//! and the device. The device is handed on as the renderer's own [`GpuContext`], so the renderer draws on the same
//! device that presents.

use pz_render_shared::gpu::{GpuContext, block_on};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::logic::options::AdapterChoice;

/// The GPU, ready to draw and present.
pub struct WindowGpu {
	pub context: GpuContext,
	pub surface: wgpu::Surface<'static>,
	pub adapter: wgpu::Adapter,
}

/// Opens the GPU for the surface on `window`.
pub fn open_for_window<W>(
	window: W,
	choice: &AdapterChoice,
) -> Result<WindowGpu, String>
where
	W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static,
{
	let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
		backends: wgpu::Backends::VULKAN,
		..wgpu::InstanceDescriptor::new_without_display_handle()
	});
	let surface = instance
		.create_surface(window)
		.map_err(|e| format!("cannot make a surface on the window: {e}"))?;
	let (adapter, software) = pick_adapter(&instance, &surface, choice)?;
	let info = adapter.get_info();
	let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
		label: Some("pzr window device"),
		// Timestamp queries time the passes for `--timing`, where the GPU has them.
		required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
		required_limits: device_limits(&adapter),
		..Default::default()
	}))
	.map_err(|e| format!("cannot open {}: {e}", info.name))?;
	Ok(WindowGpu {
		context: GpuContext::from_parts(device, queue, &info, software),
		surface,
		adapter,
	})
}

/// The environment variable that lowers the device's texture side limit, to try the client the way it runs on a small GPU.
pub const TEXTURE_LIMIT_VARIABLE: &str = "PZR_TEXTURE_LIMIT";

/// The device's limits: the defaults, with the largest texture side lowered to the value of [`TEXTURE_LIMIT_VARIABLE`] when it is set
/// to a number (never beyond what the adapter has).
fn device_limits(adapter: &wgpu::Adapter) -> wgpu::Limits {
	// pzr:dev D054 the variable PZR_TEXTURE_LIMIT lowers the texture side limit of the device, so a small GPU can be tried on any machine
	let lowered =
		std::env::var(TEXTURE_LIMIT_VARIABLE).ok().and_then(|text| text.trim().parse::<u32>().ok());
	let mut limits = wgpu::Limits::default();
	if let Some(side) = lowered {
		limits.max_texture_dimension_2d = side.min(adapter.limits().max_texture_dimension_2d);
	}
	limits
}

fn pick_adapter(
	instance: &wgpu::Instance,
	surface: &wgpu::Surface<'_>,
	choice: &AdapterChoice,
) -> Result<(wgpu::Adapter, bool), String> {
	match choice {
		AdapterChoice::Named(text) => named_adapter(instance, surface, text),
		AdapterChoice::SoftwareOnly => request_adapter(instance, surface, true).map(|a| (a, true)),
		AdapterChoice::Automatic => match request_adapter(instance, surface, false) {
			Ok(adapter) => {
				let software = adapter.get_info().device_type == wgpu::DeviceType::Cpu;
				Ok((adapter, software))
			}
			Err(_) => request_adapter(instance, surface, true).map(|a| (a, true)),
		},
	}
}

fn request_adapter(
	instance: &wgpu::Instance,
	surface: &wgpu::Surface<'_>,
	software: bool,
) -> Result<wgpu::Adapter, String> {
	block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
		power_preference: wgpu::PowerPreference::HighPerformance,
		force_fallback_adapter: software,
		compatible_surface: Some(surface),
		..Default::default()
	}))
	.map_err(|e| {
		let kind = if software {
			"software"
		} else {
			"hardware"
		};
		format!("no {kind} Vulkan adapter can draw to the window: {e}")
	})
}

fn named_adapter(
	instance: &wgpu::Instance,
	surface: &wgpu::Surface<'_>,
	text: &str,
) -> Result<(wgpu::Adapter, bool), String> {
	let wanted = text.to_lowercase();
	let adapters = block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN));
	let names: Vec<String> = adapters.iter().map(|a| a.get_info().name).collect();
	adapters
		.into_iter()
		.find(|a| {
			a.get_info().name.to_lowercase().contains(&wanted) && a.is_surface_supported(surface)
		})
		.map(|a| {
			let software = a.get_info().device_type == wgpu::DeviceType::Cpu;
			(a, software)
		})
		.ok_or(format!(
			"no adapter named {text:?} can draw to the window (adapters: {})",
			names.join(", ")
		))
}
