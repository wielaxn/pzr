//! The GPU a view draws on, shared by every view and by the client that presents their pictures.
//!
//! - [`GpuContext`]: a device and queue, opened without a window or built from the parts a window client opened.
//! - [`block_on`]: waits for the adapter and device requests, which finish without an executor.

mod allocator_report;
mod block_on;
mod canvas_memory;
mod context;
mod video_memory;

pub use block_on::block_on;
pub use canvas_memory::CanvasMemory;
pub use context::{AdapterPreference, GpuContext, GpuError};
pub use video_memory::free_video_bytes;
