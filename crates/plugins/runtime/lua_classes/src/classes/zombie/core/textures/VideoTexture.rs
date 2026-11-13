//! The Lua class `zombie.core.textures.VideoTexture`: a texture whose picture is a playing video (spec/ui/video.md VD15 to VD17). The shipped video
//! panel calls `RenderFrame()` once for every draw and then draws the object like any texture.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.textures.VideoTexture";
pub const CLASS_NAME: &str = "VideoTexture";
const PARENT_CLASS: &str = "Texture";
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.parent(PARENT_CLASS)
		// Brings the picture to the frame the clock gives for this draw (VD17).
		.method("RenderFrame", &[], "void", |c| {
			let object = c.this_raw()? as usize;
			if let Some(clip) = c.state.video.borrow().clip(object) {
				clip.tick(c.state.now_ms.get() / MILLISECONDS_PER_SECOND);
			}
			Ok(Return::Void)
		})
		.build()
}
