use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::SyncSender;

use super::clip_shared::ClipShared;

/// What the render side asks of the worker thread, which owns every handle.
pub enum Command {
	/// Open a file for a clip; the answer is whether the library opened it and agreed with the file's header.
	Open {
		path: PathBuf,
		clip: Arc<ClipShared>,
		reply: SyncSender<bool>,
	},
	/// Show the frame the clip's last request names.
	Show(Arc<ClipShared>),
	/// Close the clip's handle.
	Close(Arc<ClipShared>),
	/// End the worker.
	Stop,
}
