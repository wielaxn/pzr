//! The window library as a resource that only the main thread may use.

use crate::logic::main_thread::MainThread;
use crate::logic::sdl_platform::SdlPlatform;
use crate::types::platform_error::PlatformError;

/// The started window library. Make it on the main thread before the plugin is added; the systems that use it are exclusive, so they
/// run on the thread that runs the frame.
pub struct SdlBackend {
	platform: MainThread<SdlPlatform>,
}

impl SdlBackend {
	/// Starts the window library on the calling thread.
	pub fn start() -> Result<SdlBackend, PlatformError> {
		Ok(SdlBackend {
			platform: MainThread::new(SdlPlatform::start()?),
		})
	}

	/// The library, for the thread that started it.
	pub fn platform(&self) -> &SdlPlatform {
		self.platform.get()
	}

	/// The library, mutably, for the thread that started it.
	pub fn platform_mut(&mut self) -> &mut SdlPlatform {
		self.platform.get_mut()
	}
}
