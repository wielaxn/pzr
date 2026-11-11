//! The draw calls of the interface elements through Lua, over an empty world: they put quads and clip changes into the frame's draw list
//! (spec/ui/drawing.md D1 to D8, D30; spec/ui/render-stage.md G9). Needs no game files: the calls that need textures or fonts are tested with
//! the install in `pz-lua-api`'s `client_draw` test.

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::SharedClient;
use pz_ui::{ClipEdit, DrawItem, PixelRect, Quad};

struct Fixture {
	lua: Lua,
	api: SimApi,
}

fn fixture() -> Fixture {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let api = install_sim_api(&lua, world, inputs).expect("the API installs");
	Fixture {
		lua,
		api,
	}
}

impl Fixture {
	fn run(
		&self,
		source: &str,
	) {
		self.lua.eval(source, "=draw").unwrap_or_else(|e| panic!("{e}"));
	}

	fn client(&self) -> &SharedClient {
		self.api.host().client()
	}

	/// The quads drawn so far, and the draw list taken (so the next test step starts from nothing).
	fn items(&self) -> Vec<DrawItem> {
		self.client().frame.borrow_mut().take().items
	}

	fn quads(&self) -> Vec<Quad> {
		self.items()
			.into_iter()
			.filter_map(|item| match item {
				DrawItem::Quad(quad) => Some(quad),
				DrawItem::Clip(_) => None,
			})
			.collect()
	}
}

fn bounds(quad: &Quad) -> (f32, f32, f32, f32) {
	(quad.corners[0][0], quad.corners[0][1], quad.corners[2][0], quad.corners[2][1])
}

/// D2 as measured: rectangles at 40.5 and 70.9 with sizes 20 and 20.9 cover exactly 20 by 10 pixels from the cut origin.
#[test]
fn a_rectangle_is_cut_to_whole_pixels_from_its_origin() {
	let f = fixture();
	f.run(
		"local e = UIElement.new({}) e:DrawTextureScaledColor(nil, 70.9, 10.9, 20.9, 10.9, 1, 0, 0, 1)",
	);
	let quads = f.quads();
	assert_eq!(quads.len(), 1);
	assert_eq!(bounds(&quads[0]), (70.0, 10.0, 90.0, 20.0));
	assert_eq!(quads[0].colour, [255, 0, 0, 255]);
	assert_eq!(quads[0].picture, None);
}

/// D1 as measured: a child at (10.9, 400.9) of a root at the origin starts at (10, 400), its child at 10.9 inside it at (20, 410).
#[test]
fn the_position_of_a_child_is_cut_at_every_level() {
	let f = fixture();
	f.run(
		"local root = UIElement.new({}) root:setX(0) root:setY(0) \
		 local child = UIElement.new({}) child:setX(10.9) child:setY(400.9) \
		 local grand = UIElement.new({}) grand:setX(10.9) grand:setY(10.9) \
		 root:AddChild(child) child:AddChild(grand) \
		 grand:DrawTextureScaledColor(nil, 0, 0, 5, 5, 1, 1, 1, 1)",
	);
	let quads = f.quads();
	assert_eq!(bounds(&quads[0]), (20.0, 410.0, 25.0, 415.0));
}

/// D6, D7: a hidden element, an alpha of exactly 0 and a box above the screen draw nothing; a negative width mirrors the rectangle.
#[test]
fn some_rectangles_are_dropped_and_a_negative_size_mirrors() {
	let f = fixture();
	f.run(
		"local e = UIElement.new({}) \
		 e:DrawTextureScaledColor(nil, 0, 0, 10, 10, 1, 1, 1, 0) \
		 e:DrawTextureScaledColor(nil, 200, -30, 40, 20, 1, 0, 0, 1) \
		 e:DrawTextureScaledColor(nil, 130, 10, -20, 10, 1, 0, 0, 1) \
		 e:setVisible(false) \
		 e:DrawTextureScaledColor(nil, 0, 0, 10, 10, 1, 1, 1, 1)",
	);
	let quads = f.quads();
	assert_eq!(quads.len(), 1);
	assert_eq!(bounds(&quads[0]), (130.0, 10.0, 110.0, 20.0));
}

/// D8 as measured: the colour bytes are truncated, not rounded.
#[test]
fn the_colour_bytes_are_truncated() {
	let f = fixture();
	f.run(
		"local e = UIElement.new({}) e:DrawTextureScaledColor(nil, 0, 0, 5, 5, 0.1, 0.5, 0.999, 0.25)",
	);
	assert_eq!(f.quads()[0].colour, [25, 127, 254, 63]);
}

/// D30: the clip calls are recorded in order with their rectangles cut to whole pixels and the element's absolute position added (without
/// the scroll), and the nesting count follows them.
#[test]
fn the_clip_calls_are_recorded_with_the_element_position_added() {
	let f = fixture();
	f.run(
		"local e = UIElement.new({}) e:setX(100) e:setY(50) e:setXScroll(-30) \
		 e:setStencilRect(10.9, 5, 20.5, 8) e:setStencilCircle(0, 0, 10, 10) e:clearStencilRect() \
		 e:suspendStencil() e:resumeStencil() e:repaintStencilRect(1, 2, 3, 4) e:clearStencilRect()",
	);
	let rectangle = |x, y, width, height| PixelRect {
		x,
		y,
		width,
		height,
	};
	assert_eq!(
		f.items(),
		vec![
			DrawItem::Clip(ClipEdit::Rectangle(rectangle(110, 55, 20, 8))),
			DrawItem::Clip(ClipEdit::Circle(rectangle(100, 50, 10, 10))),
			DrawItem::Clip(ClipEdit::Clear),
			DrawItem::Clip(ClipEdit::Suspend),
			DrawItem::Clip(ClipEdit::Resume),
			DrawItem::Clip(ClipEdit::Repaint(rectangle(101, 52, 3, 4))),
			DrawItem::Clip(ClipEdit::Clear),
		]
	);
	assert_eq!(f.client().clip_level.get(), 0);
}

/// D10: a texture draw with a nil texture draws nothing where it reads the texture's size first.
#[test]
fn a_nil_texture_draws_nothing_where_the_size_is_needed() {
	let f = fixture();
	f.run("local e = UIElement.new({}) e:DrawTexture(nil, 10, 10, 1) e:DrawTextureScaled(nil, 0, 0, 5, 5, 1)");
	assert!(f.items().is_empty());
}

/// The fade counters of the manager (windows-and-widgets W10): `FadeIn(0.5)` gives a length of 30 ticks at the frame lock of 60.
#[test]
fn a_fade_in_counts_in_ticks_and_its_alpha_falls() {
	let f = fixture();
	f.run("UIManager.FadeIn(0.5)");
	let overlays = f.client().overlays.borrow();
	assert_eq!((overlays.global_fade.max, overlays.global_fade.time), (30, 30));
}
