//! The Lua class `zombie.core.SpriteRenderer`: the renderer's own draw entry points. Only `renderRect` is built: a flat rectangle in window
//! pixels, dropped when its alpha is exactly 0 (spec/ui/drawing.md D7; the rest of the renderer's calls stay not-yet names).

use std::rc::Rc;

use pz_lua::ClassDef;
use pz_ui::Tint;
use pz_ui::logic::draw::colour::colour_bytes;
use pz_ui::logic::draw::quad_builder::rectangle_quad;

use crate::support::client::draw_arguments::{number, push_quad};
use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, INT};

pub const LONG_NAME: &str = "zombie.core.SpriteRenderer";
pub const CLASS_NAME: &str = "SpriteRenderer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("renderRect", &[INT, INT, INT, INT, DOUBLE, DOUBLE, DOUBLE, DOUBLE], "void", |c| {
			let (x, y) = (c.int(0) as f32, c.int(1) as f32);
			let (width, height) = (c.int(2) as f32, c.int(3) as f32);
			let tint = Tint::new(number(c, 4), number(c, 5), number(c, 6), number(c, 7));
			if let Some(colour) = colour_bytes(tint) {
				push_quad(c, Some(rectangle_quad(x, y, x + width, y + height, colour, None)));
			}
			nothing()
		})
		.build()
}
