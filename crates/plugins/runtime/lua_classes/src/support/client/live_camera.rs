//! The camera of the played character as the window runs it: the numbers the Lua's camera functions and the object picker read (spec/render/camera.md F1, P2,
//! Z9, K10).

/// What the window's camera shows this frame: the offsets of the picture (the pan included, cut toward zero), the pan, and the zoom everything uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveCamera {
	pub offsets: (i32, i32),
	pub pan: (i32, i32),
	pub zoom: f32,
}
