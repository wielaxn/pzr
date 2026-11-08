//! The pipeline of the final pass, the copy of the window's part of a canvas and the GPU timer.

use pz_render_shared::gpu::GpuContext;

use crate::final_pass::FinalPass;
use crate::gpu_timer::GpuTimer;
use crate::targets::COLOUR_FORMAT;
use crate::window_part::WindowPart;

/// What the final pass keeps. It is built when the first canvas is shown, because the GPU is given to the app after it is made.
#[derive(Default)]
pub struct FinalGpu {
	kit: Option<FinalKit>,
	/// Whether the pass is timed on the GPU, from the host's call before the kit exists.
	timing: bool,
}

/// The pipeline, the part texture and the timer of the final pass.
pub struct FinalKit {
	pub final_pass: FinalPass,
	pub part: WindowPart,
	pub timer: Option<GpuTimer>,
}

impl FinalGpu {
	/// The kit, built on first use.
	pub fn kit(
		&mut self,
		context: &GpuContext,
	) -> &mut FinalKit {
		let timing = self.timing;
		self.kit.get_or_insert_with(|| {
			let timer = GpuTimer::new(context);
			if let Some(timer) = &timer {
				timer.switch(timing);
			}
			FinalKit {
				final_pass: FinalPass::new(context, COLOUR_FORMAT),
				part: WindowPart::default(),
				timer,
			}
		})
	}

	/// Builds the kit now, so the first canvas is not waited for while the pipeline is made.
	pub fn open(
		&mut self,
		context: &GpuContext,
	) {
		self.kit(context);
	}

	/// Starts or stops timing the final pass on the GPU (a no-op when the device has no timestamp queries).
	pub fn measure_gpu_time(
		&mut self,
		on: bool,
	) {
		self.timing = on;
		if let Some(timer) = self.kit.as_ref().and_then(|kit| kit.timer.as_ref()) {
			timer.switch(on);
		}
	}

	/// The GPU time in nanoseconds of the last final pass drawn while measuring; waits for the GPU.
	pub fn last_gpu_nanoseconds(
		&self,
		context: &GpuContext,
	) -> Option<u64> {
		self.kit.as_ref()?.timer.as_ref()?.read(context)
	}
}
