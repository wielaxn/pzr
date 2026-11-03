//! Opening a GPU for offscreen drawing: the hardware adapter if there is one, else a software adapter.

use std::fmt;

use crate::block_on::block_on;

/// Which kind of adapter to ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterPreference {
    /// The best hardware adapter, then a software one if there is no hardware.
    Automatic,
    /// Only a software adapter (a fallback implementation such as a CPU Vulkan driver).
    SoftwareOnly,
}

/// A GPU device without a window.
pub struct GpuContext {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter_name: String,
    pub backend: String,
    /// The adapter is a software implementation (no GPU found, or asked for).
    pub software: bool,
}

/// Why no GPU could be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuError(pub String);

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GpuError {}

impl GpuContext {
    /// Opens a device. With [`AdapterPreference::Automatic`] a missing hardware adapter falls back to software.
    pub fn open(preference: AdapterPreference) -> Result<GpuContext, GpuError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let hardware = match preference {
            AdapterPreference::Automatic => request_adapter(&instance, false),
            AdapterPreference::SoftwareOnly => None,
        };
        let (adapter, software) = match hardware {
            Some(adapter) => (adapter, false),
            None => match request_adapter(&instance, true) {
                Some(adapter) => (adapter, true),
                None => {
                    return Err(GpuError(
                        "no Vulkan adapter found, hardware or software".to_owned(),
                    ));
                }
            },
        };
        let info = adapter.get_info();
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("pzr offscreen device"),
            ..Default::default()
        }))
        .map_err(|e| GpuError(format!("cannot open {}: {e}", info.name)))?;
        Ok(GpuContext {
            device,
            queue,
            adapter_name: info.name,
            backend: format!("{:?}", info.backend),
            software,
        })
    }
}

fn request_adapter(instance: &wgpu::Instance, software: bool) -> Option<wgpu::Adapter> {
    block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: software,
        compatible_surface: None,
        ..Default::default()
    }))
    .ok()
}
