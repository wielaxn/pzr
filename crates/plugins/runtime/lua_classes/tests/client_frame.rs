//! The client's frame through Lua, over an empty world: the update of the elements (tick gate, order, resize pass), the render order, the live
//! lists of elements, the z-order and hit-test members (spec/ui/element-tree.md T6, T8, T11, T13, T15, T17, T18, T20 to T25, T30 to T32, T35, T37).
//! Needs no game files.

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::client::lua_callbacks::LuaElementCallbacks;

/// The time between two frames in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;

struct Fixture {
	lua: Lua,
	api: SimApi,
	frame: RefCell<u32>,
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
		frame: RefCell::new(0),
	}
}

impl Fixture {
	fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=frame").unwrap_or_else(|e| panic!("{e}"))
	}

	fn text(
		&self,
		source: &str,
	) -> String {
		self.run(source).first().and_then(Value::as_text).expect("a text")
	}

	fn client(&self) -> &SharedClient {
		self.api.host().client()
	}

	/// One frame of the interface: the update, then the render order.
	fn frame(&self) {
		let now = {
			let mut frame = self.frame.borrow_mut();
			*frame += 1;
			f64::from(*frame) * FRAME_MS
		};
		let client = self.client();
		let callbacks = LuaElementCallbacks::new(client, &self.lua);
		let mut clock = client.frame_clock.get();
		pz_ui::update_interface(&client.tree, &mut clock, now, &callbacks)
			.expect("no root has a parent");
		client.frame_clock.set(clock);
		pz_ui::render_roots(&client.tree, false, &callbacks);
	}

	fn frames(
		&self,
		count: u32,
	) {
		for _ in 0..count {
			self.frame();
		}
	}
}

#[test]
fn update_callbacks_run_on_ticks_parent_before_child_and_hidden_elements_too() {
	let f = fixture();
	f.run(
		"LOG = {} \
		 local function mk(name) local t = {} function t.update() LOG[#LOG + 1] = name end return UIElement.new(t) end \
		 local parent, child, other = mk('parent'), mk('child'), mk('other') \
		 child:setVisible(false) parent:AddChild(child) UIManager.AddUI(parent) UIManager.AddUI(other)",
	);
	f.frames(12);
	// 12 frames of 16.7 ms are 200 ms: two ticks, each in the order parent, child, other.
	assert_eq!(f.text("return table.concat(LOG, ',')"), "parent,child,other,parent,child,other");
}

#[test]
fn a_disabled_element_and_its_subtree_are_neither_updated_nor_drawn() {
	let f = fixture();
	f.run(
		"LOG = {} \
		 local function mk(name) local t = {} function t.update() LOG[#LOG + 1] = 'u' .. name end function t.render() LOG[#LOG + 1] = 'r' .. name end return UIElement.new(t) end \
		 local parent, child = mk('p'), mk('c') parent:AddChild(child) parent:setEnabled(false) UIManager.AddUI(parent)",
	);
	f.frames(12);
	assert_eq!(f.text("return tostring(#LOG)"), "0");
}

#[test]
fn an_element_draws_prerender_then_children_then_render() {
	let f = fixture();
	f.run(
		"LOG = {} \
		 local function mk(name) local t = {} function t.prerender() LOG[#LOG + 1] = name .. 'p' end function t.render() LOG[#LOG + 1] = name .. 'r' end return UIElement.new(t) end \
		 local a, a1, a2 = mk('a'), mk('a1'), mk('a2') a:AddChild(a1) a:AddChild(a2) UIManager.AddUI(a)",
	);
	f.frames(2);
	assert_eq!(f.text("return table.concat(LOG, ',', 1, 6)"), "ap,a1p,a1r,a2p,a2r,ar");
}

#[test]
fn a_width_change_runs_the_resize_pass_and_onresize_hears_the_new_size() {
	let f = fixture();
	f.run(
		"SEEN = {} \
		 local t = {} function t.onResize(self, w, h) SEEN[#SEEN + 1] = w .. 'x' .. h end \
		 local e = UIElement.new(t) e:setWidth(100) e:setHeight(50) UIManager.AddUI(e) EL = e",
	);
	f.frames(2);
	f.run("SEEN = {} EL:setWidth(260)");
	f.frames(1);
	assert_eq!(f.text("return table.concat(SEEN, ',')"), "260x50");
	f.frames(2);
	assert_eq!(f.text("return tostring(#SEEN)"), "1");
}

#[test]
fn anchored_children_follow_their_parent_at_the_next_update() {
	let f = fixture();
	f.run(
		"local parent, child = UIElement.new({}), UIElement.new({}) \
		 parent:setWidthSilent(100) parent:setHeightSilent(100) child:setWidthSilent(20) child:setHeightSilent(20) child:setX(70) child:setY(70) \
		 child:setAnchorLeft(false) child:setAnchorTop(false) child:setAnchorRight(true) child:setAnchorBottom(true) \
		 parent:AddChild(child) UIManager.AddUI(parent) P, C = parent, child",
	);
	f.frames(2);
	f.run("P:setWidth(140) P:setHeight(130)");
	assert_eq!(f.text("return C:getX() .. ',' .. C:getY()"), "70,70");
	f.frames(1);
	assert_eq!(f.text("return C:getX() .. ',' .. C:getY()"), "110,100");
}

#[test]
fn onscrollposchanged_is_called_only_when_an_offset_changes() {
	let f = fixture();
	f.run(
		"CALLS = {} local t = {} function t.onScrollPosChanged(self, x, y) CALLS[#CALLS + 1] = x .. ',' .. y end \
		 local e = UIElement.new(t) e:setYScroll(-5) e:setYScroll(-5) e:setXScroll(-2)",
	);
	assert_eq!(f.text("return table.concat(CALLS, ';')"), "0,-5;-2,-5");
}

#[test]
fn the_root_list_and_the_child_list_are_live_views() {
	let f = fixture();
	f.run("local a, b = UIElement.new({}), UIElement.new({}) a:AddChild(b) KIDS = a:getControls() A = a B = b");
	assert_eq!(f.text("return tostring(KIDS:size())"), "1");
	f.run("A:ClearChildren()");
	assert_eq!(f.text("return tostring(KIDS:size())"), "0");
	f.run("UIManager.AddUI(A) ROOTS = UIManager.getUI()");
	assert_eq!(f.text("return tostring(ROOTS:size())"), "0");
	f.frames(1);
	assert_eq!(f.text("return tostring(ROOTS:size())"), "1");
	assert_eq!(f.text("return tostring(ROOTS:get(0) == A)"), "true");
	assert_eq!(f.text("return tostring(UIManager.getUI() == ROOTS)"), "true");
}

#[test]
fn bring_to_top_moves_a_root_at_the_next_update_and_a_child_when_its_parent_updates() {
	let f = fixture();
	f.run(
		"local function mk() return UIElement.new({}) end \
		 local a, b, c = mk(), mk(), mk() UIManager.AddUI(a) UIManager.AddUI(b) UIManager.AddUI(c) A, B, C = a, b, c \
		 local k1, k2 = mk(), mk() c:AddChild(k1) c:AddChild(k2) K1, K2 = k1, k2",
	);
	f.frames(2);
	let order = "local ui = UIManager.getUI() local n = {} \
		for i = 0, ui:size() - 1 do n[#n + 1] = (ui:get(i) == A and 'A') or (ui:get(i) == B and 'B') or 'C' end return table.concat(n)";
	assert_eq!(f.text(order), "ABC");
	f.run("A:bringToTop()");
	assert_eq!(f.text(order), "ABC");
	f.frames(1);
	assert_eq!(f.text(order), "BCA");
	f.run("K1:bringToTop()");
	f.frames(1);
	assert_eq!(f.text("local c = C:getControls() return tostring(c:get(1) == K1)"), "true");
}

#[test]
fn really_visible_needs_the_whole_chain_and_a_listed_root() {
	let f = fixture();
	f.run(
		"local p, k = UIElement.new({}), UIElement.new({}) p:AddChild(k) P, K = p, k UIManager.AddUI(p)",
	);
	assert_eq!(f.text("return tostring(K:isReallyVisible())"), "false");
	f.frames(1);
	assert_eq!(f.text("return tostring(K:isReallyVisible())"), "true");
	f.run("P:setVisible(false)");
	assert_eq!(
		f.text("return tostring(K:isVisible()) .. tostring(K:isReallyVisible())"),
		"truefalse"
	);
}

#[test]
fn a_point_is_over_the_front_element_and_the_draw_height_cap_shortens_it() {
	let f = fixture();
	f.run(
		"local back, front = UIElement.new({}), UIElement.new({}) back:setWidth(100) back:setHeight(100) front:setWidth(100) front:setHeight(100) front:setX(50) \
		 UIManager.AddUI(back) UIManager.AddUI(front) BACK, FRONT = back, front",
	);
	f.frames(1);
	assert_eq!(f.text("return tostring(BACK:isPointOver(10, 10)) .. tostring(BACK:isPointOver(60, 10)) .. tostring(FRONT:isPointOver(60, 10))"), "truefalsetrue");
	f.run("BACK:setMaxDrawHeight(40)");
	assert_eq!(
		f.text("return tostring(BACK:isPointOver(10, 39)) .. tostring(BACK:isPointOver(10, 41))"),
		"truefalse"
	);
	f.run("setMouseXY(10, 10)");
	assert_eq!(f.text("return tostring(BACK:isMouseOver())"), "true");
}

#[test]
fn the_stencil_calls_count_the_nesting_and_clamping_stays_in_the_parent() {
	let f = fixture();
	f.run(
		"local e = UIElement.new({}) e:setStencilRect(0, 0, 10, 10) e:setStencilRect(2, 2, 5, 5) E = e",
	);
	assert_eq!(f.client().clip_level.get(), 2);
	f.run("E:clearStencilRect()");
	assert_eq!(f.client().clip_level.get(), 1);
	f.run("local p, k = UIElement.new({}), UIElement.new({}) p:setX(100) p:setWidth(50) p:AddChild(k) KID = k");
	assert_eq!(
		f.text("return KID:clampToParentX(20) .. ',' .. KID:clampToParentX(500)"),
		"100,150"
	);
}

/// The clip edits of the frame in progress, as their names (`Rectangle`, `Clear`...), and the quads between them as `Quad`.
fn draw_list(f: &Fixture) -> Vec<String> {
	f.client()
		.frame
		.borrow()
		.items
		.iter()
		.map(|item| match item {
			pz_ui::DrawItem::Clip(edit) => {
				format!("{edit:?}").split('(').next().unwrap_or_default().to_owned()
			}
			pz_ui::DrawItem::Quad(_) => "Quad".to_owned(),
		})
		.collect()
}

/// The first frame lists the roots the Lua added; the errors it raised are forgotten so the tests count their own.
fn list_the_roots(f: &Fixture) {
	f.frame();
	f.client().callback_errors.borrow_mut().clear();
}

/// One frame with the draw list and the clip nesting of the last one thrown away, as the interface frame does at its start.
fn fresh_frame(f: &Fixture) {
	f.client().frame.borrow_mut().items.clear();
	f.client().clip_level.set(0);
	f.client().clip_suspended.set(false);
	f.frame();
}

/// A broken window that turned a clip on and raised an error, drawn before a healthy one that draws a rectangle.
const BROKEN_THEN_HEALTHY: &str = "local broken, healthy = {}, {} \
	local b, h = UIElement.new(broken), UIElement.new(healthy) \
	function broken.render() b:setStencilRect(0, 0, 10, 10) error('broken window') end \
	function healthy.render() h:DrawTextureScaledColor(nil, 0, 0, 5, 5, 1, 1, 1, 1) end \
	UIManager.AddUI(b) UIManager.AddUI(h)";

#[test]
fn a_failed_render_leaves_its_clip_open_for_the_rest_of_the_frame_unless_the_switch_closes_it() {
	let f = fixture();
	f.run(BROKEN_THEN_HEALTHY);
	list_the_roots(&f);
	fresh_frame(&f);
	assert_eq!(
		draw_list(&f),
		["Rectangle", "Quad"],
		"the original's leak: the healthy window draws inside the broken one's clip"
	);
	assert_eq!(f.client().clip_level.get(), 1);
	assert_eq!(f.client().callback_errors.borrow().len(), 1);

	f.client().close_failed_clips.set(true);
	fresh_frame(&f);
	assert_eq!(
		draw_list(&f),
		["Rectangle", "Clear", "Quad"],
		"the switch closes the clip when the broken window's drawing ends"
	);
	assert_eq!(f.client().clip_level.get(), 0);
	let errors = f.client().callback_errors.borrow();
	assert_eq!(errors.len(), 2, "the error is still raised and kept: {errors:?}");
	assert!(errors[1].starts_with("render: "), "{errors:?}");
}

#[test]
fn a_failed_prerender_whose_render_closes_the_clip_is_not_closed_twice() {
	let f = fixture();
	f.client().close_failed_clips.set(true);
	f.run(
		"local t = {} local e = UIElement.new(t) \
		 function t.prerender() e:setStencilRect(0, 0, 10, 10) error('broken') end \
		 function t.render() e:clearStencilRect() end \
		 UIManager.AddUI(e)",
	);
	list_the_roots(&f);
	fresh_frame(&f);
	assert_eq!(draw_list(&f), ["Rectangle", "Clear"]);
	assert_eq!(f.client().clip_level.get(), 0);
}

#[test]
fn a_failed_child_closes_only_its_own_clips_and_a_healthy_window_is_untouched() {
	let f = fixture();
	f.client().close_failed_clips.set(true);
	f.run(
		"local parent, child = {}, {} local p, k = UIElement.new(parent), UIElement.new(child) \
		 function parent.prerender() p:setStencilRect(0, 0, 50, 50) end \
		 function parent.render() p:clearStencilRect() end \
		 function child.render() k:setStencilRect(0, 0, 10, 10) k:suspendStencil() error('broken') end \
		 p:AddChild(k) UIManager.AddUI(p)",
	);
	list_the_roots(&f);
	fresh_frame(&f);
	assert_eq!(draw_list(&f), ["Rectangle", "Rectangle", "Suspend", "Clear", "Resume", "Clear"]);
	assert_eq!(f.client().clip_level.get(), 0);
	assert!(!f.client().clip_suspended.get());
}
