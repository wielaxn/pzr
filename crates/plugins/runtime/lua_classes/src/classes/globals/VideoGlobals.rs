//! The global `getVideo`: the video of a file name as a texture (spec/ui/video.md VD15, VD16, VD21).

use std::rc::Rc;

use pz_lua::{MethodDef, Return};

use crate::support::client::ClientState;
use crate::support::client::state_class::{Cx, StateClass, object};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

const CLASS_NAME: &str = "VideoTexture";
const OPTION_DO_VIDEO_EFFECTS: &str = "doVideoEffects";

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(host.client(), "VideoGlobals", "VideoGlobals")
		.static_fn("getVideo", &[TEXT, INT, INT], CLASS_NAME, get_video);
	class.build().statics
}

/// The texture of the video file `name` shown as a picture of the size asked for; nil when the option `doVideoEffects` is off, the name climbs out of
/// the video folder, there is no runtime, or the file does not open.
fn get_video(c: &Cx<'_, '_, ClientState>) -> Result<pz_lua::Return, pz_lua::Exception> {
	let name = c.text(0).unwrap_or_default().to_owned();
	let view = (c.int(1).max(0) as u32, c.int(2).max(0) as u32);
	let found = open_for_lua(c.state, &name, view);
	Ok(found.map_or(Return::Null, |texture| object(CLASS_NAME, texture as u64)))
}

fn open_for_lua(
	state: &ClientState,
	name: &str,
	view: (u32, u32),
) -> Option<usize> {
	// pzr:dev D253 with the option `doVideoEffects` off the call answers nil without asking the runtime
	if !state.options.borrow().flag(OPTION_DO_VIDEO_EFFECTS) {
		return None;
	}
	let install = state.install.borrow().clone()?;
	let mut video = state.video.borrow_mut();
	let found = video.open_video(&install, &mut state.textures.borrow_mut(), name, view);
	for note in video.take_notes() {
		state.log_line(note);
	}
	found
}
