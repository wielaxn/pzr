//! Measures how long the final pass takes on the GPU with timestamp queries, when the device has them.

use std::sync::atomic::{AtomicBool, Ordering};

use pz_render_shared::gpu::GpuContext;

const TIMESTAMP_BYTES: u64 = 16;

/// The query set and the buffers the timestamps of the final pass are written to and read from.
pub struct GpuTimer {
	pub(crate) enabled: AtomicBool,
	query_set: wgpu::QuerySet,
	resolved: wgpu::Buffer,
	readback: wgpu::Buffer,
	period_ns: f32,
}

impl GpuTimer {
	/// The timer of a device; `None` when it has no timestamp queries.
	pub fn new(context: &GpuContext) -> Option<GpuTimer> {
		if !context.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
			return None;
		}
		let buffer = |label, usage| {
			context.device.create_buffer(&wgpu::BufferDescriptor {
				label: Some(label),
				size: TIMESTAMP_BYTES,
				usage,
				mapped_at_creation: false,
			})
		};
		Some(GpuTimer {
			enabled: AtomicBool::new(false),
			query_set: context.device.create_query_set(&wgpu::QuerySetDescriptor {
				label: Some("final pass time"),
				ty: wgpu::QueryType::Timestamp,
				count: 2,
			}),
			resolved: buffer(
				"timestamps",
				wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
			),
			readback: buffer(
				"timestamps readback",
				wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
			),
			period_ns: context.queue.get_timestamp_period(),
		})
	}

	/// Starts or stops timing.
	pub fn switch(
		&self,
		on: bool,
	) {
		self.enabled.store(on, Ordering::Relaxed);
	}

	pub(crate) fn writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
		wgpu::RenderPassTimestampWrites {
			query_set: &self.query_set,
			beginning_of_pass_write_index: Some(0),
			end_of_pass_write_index: Some(1),
		}
	}

	pub(crate) fn resolve(
		&self,
		encoder: &mut wgpu::CommandEncoder,
	) {
		encoder.resolve_query_set(&self.query_set, 0..2, &self.resolved, 0);
		encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.readback, 0, TIMESTAMP_BYTES);
	}

	/// The time of the last measured pass; waits for the GPU.
	pub fn read(
		&self,
		context: &GpuContext,
	) -> Option<u64> {
		let slice = self.readback.slice(..);
		let (sender, receiver) = std::sync::mpsc::channel();
		slice.map_async(wgpu::MapMode::Read, move |result| {
			let _ = sender.send(result);
		});
		context.wait_until_idle();
		receiver.recv().ok()?.ok()?;
		let nanoseconds = {
			let mapped = slice.get_mapped_range().ok()?;
			let at = |index: usize| {
				u64::from_le_bytes(mapped[index * 8..index * 8 + 8].try_into().expect("8 bytes"))
			};
			(at(1).saturating_sub(at(0)) as f64 * f64::from(self.period_ns)) as u64
		};
		self.readback.unmap();
		Some(nanoseconds)
	}
}
