//! Video: the install's own Bink runtime loaded at run time, and what plays through it (spec/ui/video.md).
//!
//! The library `natives/libBink2x64.so` is opened by path and its functions looked up by name (`sys`, the only module with `unsafe`); nothing of it
//! is linked at build time, shipped or copied. One worker thread owns every handle (VD10). The render side opens a [`VideoClip`], calls
//! [`VideoClip::tick`] at every draw with the time, and reads the finished picture with [`VideoClip::current_frame`]. Pictures only: no sound system
//! is registered and no audio device is opened (VD9).

#[allow(unsafe_code)]
pub mod sys;

mod credit;
pub mod logic;
pub mod types;
mod video_clip;
mod video_support;
mod worker;

pub use credit::BINK_CREDIT;
pub use logic::library_path::library_path;
pub use types::{ClipFrame, ClipInfo};
pub use video_clip::VideoClip;
pub use video_support::{VideoSupport, VideoUnavailable};
