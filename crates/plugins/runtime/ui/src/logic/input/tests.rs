//! The routing against the recorded rows of the stock's probe `A_input_down_dispatch` and the other pointer probes (spec/ui/input.md I3 to I16).

use std::cell::RefCell;

use super::button_routines::left_down;
use super::callbacks::{CallbackResult, InputCallbacks};
use super::mouse_pass::{UiEvent, events, route_mouse};
use super::mouse_state::{MOUSE_BUTTON_COUNT, MouseSample, MouseState};
use super::pointer_move::route_move;
use super::root_pass::{route_press, route_release};
use super::routing::Routing;
use super::wheel::route_wheel;
use crate::logic::tree::UiTree;
use crate::types::element_id::ElementId;

/// Records every call as `Name.callback(x,y)` and answers what the test says.
#[derive(Default)]
struct Recorder {
	log: RefCell<Vec<String>>,
	names: RefCell<Vec<String>>,
	answers: RefCell<Vec<(String, CallbackResult)>>,
	absent: RefCell<Vec<String>>,
}

impl Recorder {
	fn name_of(
		&self,
		id: ElementId,
	) -> String {
		self.names.borrow().get(id.index()).cloned().unwrap_or_default()
	}

	fn answer_to(
		&self,
		callback: &str,
		result: CallbackResult,
	) {
		self.answers.borrow_mut().push((callback.to_owned(), result));
	}

	fn take(&self) -> Vec<String> {
		std::mem::take(&mut *self.log.borrow_mut())
	}
}

impl InputCallbacks for Recorder {
	fn has(
		&self,
		_id: ElementId,
		name: &str,
	) -> bool {
		!self.absent.borrow().iter().any(|a| a == name)
	}

	fn call(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[f64],
	) -> CallbackResult {
		if self.absent.borrow().iter().any(|a| a == name) {
			return CallbackResult::Missing;
		}
		let text = arguments.iter().map(|a| format!("{}", *a as i64)).collect::<Vec<_>>().join(",");
		if name != "onFocus" {
			self.log.borrow_mut().push(format!(
				"{}.{}({text})",
				self.name_of(id),
				name.trim_start_matches("on")
			));
		}
		let answers = self.answers.borrow();
		answers
			.iter()
			.find(|(callback, _)| callback == name)
			.map_or(CallbackResult::Answer(true), |(_, r)| *r)
	}
}

struct Scene {
	tree: RefCell<UiTree>,
	recorder: Recorder,
	ids: Vec<ElementId>,
}

impl Scene {
	fn element(
		&mut self,
		name: &str,
		x: f32,
		y: f32,
		w: f32,
		h: f32,
	) -> ElementId {
		let id = self.tree.borrow_mut().create("UIElement", None);
		{
			let mut tree = self.tree.borrow_mut();
			let e = tree.get_mut(id).unwrap();
			(e.x, e.y, e.width, e.height) = (x, y, w, h);
		}
		self.recorder.names.borrow_mut().push(name.to_owned());
		self.ids.push(id);
		id
	}

	/// The scene of the probe: R1 (100,100,200x200) holding C1 (20,20,100x100) that holds G (10,10,40x40), and C2 (150,150,30x30); R2 and R3.
	fn dispatch_probe() -> Scene {
		let mut scene = Scene {
			tree: RefCell::new(UiTree::new()),
			recorder: Recorder::default(),
			ids: Vec::new(),
		};
		scene.recorder.absent.borrow_mut().push("onMouseDoubleClick".to_owned());
		let r1 = scene.element("R1", 100.0, 100.0, 200.0, 200.0);
		let c1 = scene.element("C1", 20.0, 20.0, 100.0, 100.0);
		let g = scene.element("G", 10.0, 10.0, 40.0, 40.0);
		let c2 = scene.element("C2", 150.0, 150.0, 30.0, 30.0);
		let r2 = scene.element("R2", 250.0, 150.0, 200.0, 200.0);
		let r3 = scene.element("R3", 500.0, 100.0, 100.0, 100.0);
		{
			let mut tree = scene.tree.borrow_mut();
			tree.add_child(r1, c1);
			tree.add_child(c1, g);
			tree.add_child(r1, c2);
			tree.set_roots(vec![r1, r2, r3]);
		}
		scene
	}

	fn routing(
		&self,
		pointer: (f32, f32),
	) -> Routing<'_> {
		Routing {
			tree: &self.tree,
			callbacks: &self.recorder,
			now_ms: 0.0,
			pointer,
			control_lost: false,
			modal: None,
		}
	}

	/// A press and a release of one button at a point, as the probe clicks.
	fn click(
		&self,
		point: (f32, f32),
		button: usize,
	) -> Vec<String> {
		let routing = self.routing(point);
		route_press(&routing, button);
		route_release(&routing, button);
		self.recorder.take()
	}
}

fn strings(rows: &[&str]) -> Vec<String> {
	rows.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_press_in_a_grandchild_gives_the_calls_of_the_stock_in_order() {
	let scene = Scene::dispatch_probe();
	assert_eq!(
		scene.click((135.0, 135.0), 0),
		strings(&[
			"R3.MouseDownOutside(-365,35)",
			"R2.MouseDownOutside(-115,-15)",
			"C2.MouseDownOutside(35,35)",
			"G.MouseDown(5,5)",
			"C1.MouseDownOutside(15,15)",
			"R1.MouseDownOutside(35,35)",
			"R3.MouseUpOutside(-365,35)",
			"R2.MouseUpOutside(-115,-15)",
			"C2.MouseUpOutside(-115,-115)",
			"G.MouseUp(5,5)",
			"C1.MouseUpOutside(15,15)",
			"R1.MouseUpOutside(35,35)",
		])
	);
}

#[test]
fn the_right_button_mirrors_the_left_one_in_the_same_scene() {
	let scene = Scene::dispatch_probe();
	assert_eq!(
		scene.click((200.0, 200.0), 1),
		strings(&[
			"R3.RightMouseDownOutside(-300,100)",
			"R2.RightMouseDownOutside(-50,50)",
			"C2.RightMouseDownOutside(100,100)",
			"G.RightMouseDownOutside(80,80)",
			"C1.RightMouseDown(80,80)",
			"R1.RightMouseDownOutside(100,100)",
			"R3.RightMouseUpOutside(-300,100)",
			"R2.RightMouseUpOutside(-50,50)",
			"C2.RightMouseUpOutside(-50,-50)",
			"G.RightMouseUpOutside(70,70)",
			"C1.RightMouseUp(80,80)",
			"R1.RightMouseUpOutside(100,100)",
		])
	);
}

#[test]
fn a_click_on_the_root_only_gives_outside_calls_to_the_children() {
	let scene = Scene::dispatch_probe();
	assert_eq!(
		scene.click((105.0, 105.0), 0),
		strings(&[
			"R3.MouseDownOutside(-395,5)",
			"R2.MouseDownOutside(-145,-45)",
			"C2.MouseDownOutside(5,5)",
			"C1.MouseDownOutside(5,5)",
			"R1.MouseDown(5,5)",
			"R3.MouseUpOutside(-395,5)",
			"R2.MouseUpOutside(-145,-45)",
			"C2.MouseUpOutside(-145,-145)",
			"C1.MouseUpOutside(-15,-15)",
			"G.MouseUpOutside(-25,-25)",
			"R1.MouseUp(5,5)",
		])
	);
}

#[test]
fn a_click_on_nothing_gives_every_root_and_child_an_outside_call() {
	let scene = Scene::dispatch_probe();
	let rows = scene.click((700.0, 600.0), 0);
	assert_eq!(
		rows[..6],
		strings(&[
			"R3.MouseDownOutside(200,500)",
			"R2.MouseDownOutside(450,450)",
			"R1.MouseDownOutside(600,500)",
			"C2.MouseDownOutside(450,350)",
			"C1.MouseDownOutside(580,480)",
			"G.MouseDownOutside(570,470)",
		])
	);
}

#[test]
fn the_first_row_and_column_of_a_child_do_not_take_a_left_press_but_take_a_release_and_a_right_press()
 {
	let scene = Scene::dispatch_probe();
	let left = scene.click((120.0, 120.0), 0);
	assert!(left.contains(&"C1.MouseDownOutside(20,20)".to_owned()), "{left:?}");
	assert!(left.contains(&"R1.MouseDown(20,20)".to_owned()), "{left:?}");
	assert!(left.contains(&"C1.MouseUp(0,0)".to_owned()), "{left:?}");
	let right = scene.click((120.0, 120.0), 1);
	assert!(right.contains(&"C1.RightMouseDown(0,0)".to_owned()), "{right:?}");
	let inner = scene.click((121.0, 121.0), 0);
	assert!(inner.contains(&"C1.MouseDown(1,1)".to_owned()), "{inner:?}");
}

#[test]
fn a_root_is_hit_at_its_first_pixel_and_not_at_its_end() {
	let scene = Scene::dispatch_probe();
	let first = scene.click((100.0, 100.0), 0);
	assert!(first.contains(&"R1.MouseDown(0,0)".to_owned()), "{first:?}");
	let last = scene.click((599.0, 199.0), 0);
	assert!(last.contains(&"R3.MouseDown(99,99)".to_owned()), "{last:?}");
	let past = scene.click((600.0, 199.0), 0);
	assert!(past.iter().all(|row| !row.starts_with("R3.MouseDown(")), "{past:?}");
}

#[test]
fn a_handler_that_answers_nothing_follows_the_consume_flag_on_the_left_and_always_consumes_on_the_right()
 {
	let scene = Scene::dispatch_probe();
	scene.recorder.answer_to("onMouseDown", CallbackResult::Nothing);
	scene.recorder.answer_to("onRightMouseDown", CallbackResult::Nothing);
	let r2 = scene.ids[4];
	let routing = scene.routing((300.0, 200.0));
	assert!(left_down(&routing, r2, (50.0, 50.0)));
	scene.tree.borrow_mut().get_mut(r2).unwrap().consume_mouse_events = false;
	assert!(!left_down(&routing, r2, (50.0, 50.0)));
	assert!(super::button_routines::right_down(&routing, r2, (50.0, 50.0)));
}

#[test]
fn a_handler_that_answers_false_does_not_consume_and_the_walk_goes_on() {
	let scene = Scene::dispatch_probe();
	scene.recorder.answer_to("onMouseDown", CallbackResult::Answer(false));
	let consumed = route_press(&scene.routing((260.0, 200.0)), 0);
	assert!(!consumed);
	let rows = scene.recorder.take();
	assert!(rows.contains(&"R2.MouseDown(10,50)".to_owned()), "{rows:?}");
}

#[test]
fn two_presses_close_together_in_place_and_time_are_a_double_click_for_an_element_with_a_handler() {
	let scene = Scene::dispatch_probe();
	scene.recorder.absent.borrow_mut().clear();
	let r2 = scene.ids[4];
	let mut routing = scene.routing((300.0, 200.0));
	assert!(left_down(&routing, r2, (50.0, 50.0)));
	assert_eq!(scene.recorder.take(), strings(&["R2.MouseDown(50,50)"]));
	routing.now_ms = 400.0;
	assert!(left_down(&routing, r2, (53.0, 50.0)));
	assert_eq!(scene.recorder.take(), strings(&["R2.MouseDoubleClick(53,50)"]));
	routing.now_ms = 800.0;
	left_down(&routing, r2, (53.0, 50.0));
	assert_eq!(
		scene.recorder.take(),
		strings(&["R2.MouseDown(53,50)"]),
		"a third press starts a new pair"
	);
}

#[test]
fn a_press_past_the_interval_is_a_normal_press() {
	let scene = Scene::dispatch_probe();
	let r2 = scene.ids[4];
	let mut routing = scene.routing((300.0, 200.0));
	left_down(&routing, r2, (50.0, 50.0));
	scene.recorder.take();
	routing.now_ms = 566.0;
	left_down(&routing, r2, (50.0, 50.0));
	assert_eq!(scene.recorder.take(), strings(&["R2.MouseDown(50,50)"]));
}

#[test]
fn a_capturing_element_behind_gets_a_press_far_outside_with_its_own_coordinates() {
	let scene = Scene::dispatch_probe();
	let r3 = scene.ids[5];
	scene.tree.borrow_mut().get_mut(r3).unwrap().capture_mouse = true;
	scene.tree.borrow_mut().set_roots(vec![scene.ids[5], scene.ids[4]]);
	let rows = scene.click((140.0, 140.0), 0);
	assert!(rows.contains(&"R3.MouseDown(-360,40)".to_owned()), "{rows:?}");
}

#[test]
fn an_invisible_root_and_a_hidden_modal_are_ignored_but_a_capturing_one_is_over() {
	let scene = Scene::dispatch_probe();
	let (r1, r2) = (scene.ids[0], scene.ids[4]);
	scene.tree.borrow_mut().get_mut(r1).unwrap().visible = false;
	let rows = scene.click((105.0, 105.0), 0);
	assert!(rows.iter().all(|row| !row.starts_with("R1.")), "{rows:?}");
	let mut routing = scene.routing((300.0, 200.0));
	routing.modal = Some(r1);
	scene.tree.borrow_mut().get_mut(r1).unwrap().visible = true;
	assert_eq!(super::root_pass::over_test(&routing, r2), super::root_pass::OverTest::Ignore);
}

#[test]
fn the_wheel_goes_to_the_element_under_the_pointer_and_a_true_answer_stops_the_walk() {
	let scene = Scene::dispatch_probe();
	let routing = scene.routing((300.0, 200.0));
	assert!(route_wheel(&routing, 1));
	assert_eq!(scene.recorder.take(), strings(&["R2.MouseWheel(-1)"]));
	assert!(route_wheel(&routing, -1));
	assert_eq!(scene.recorder.take(), strings(&["R2.MouseWheel(1)"]));
}

#[test]
fn a_move_gives_the_outside_routine_to_roots_the_pointer_is_off_even_behind_a_consumer() {
	let scene = Scene::dispatch_probe();
	scene.recorder.answer_to("onMouseMove", CallbackResult::Answer(true));
	let routing = scene.routing((300.0, 200.0));
	let consumed = route_move(&routing, (10.0, 20.0));
	assert!(consumed);
	let rows = scene.recorder.take();
	assert!(rows.contains(&"R3.MouseMoveOutside(10,20)".to_owned()), "{rows:?}");
	assert!(rows.contains(&"R2.MouseMove(10,20)".to_owned()), "{rows:?}");
	assert!(rows.contains(&"R1.MouseMoveOutside(10,20)".to_owned()), "{rows:?}");
}

fn mouse_with(
	pointer: (f32, f32),
	left: bool,
	wheel: i32,
) -> MouseSample {
	let mut buttons = [false; MOUSE_BUTTON_COUNT];
	buttons[0] = left;
	MouseSample {
		pointer,
		buttons,
		wheel,
	}
}

fn names(events_fired: &[UiEvent]) -> Vec<String> {
	events_fired
		.iter()
		.map(|e| {
			let args =
				e.arguments.iter().map(|a| format!("{}", *a as i64)).collect::<Vec<_>>().join(",");
			format!("{}({args})", e.name)
		})
		.collect()
}

#[test]
fn an_unconsumed_left_click_gives_the_events_of_the_world_row_and_a_consumed_one_only_the_held_frames()
 {
	let scene = Scene::dispatch_probe();
	scene.recorder.answer_to("onMouseDown", CallbackResult::Answer(false));
	scene.recorder.answer_to("onMouseUp", CallbackResult::Answer(false));
	let mut mouse = MouseState::default();
	let mut all = Vec::new();
	for (frame, down) in [true, true, true, false].into_iter().enumerate() {
		mouse.refresh(&mouse_with((900.0, 700.0), down, 0), frame as f64 * 16.0);
		let routing = scene.routing((900.0, 700.0));
		let (fired, _) = route_mouse(&routing, &mut mouse, true, &mut || {});
		all.extend(names(&fired));
		mouse.remember_pointer();
	}
	assert_eq!(
		all,
		strings(&[
			"OnMouseDown(900,700)",
			"OnKeyStartPressed(10000)",
			"OnKeyPressed(10000)",
			"OnMouseMove(900,700,900,700)",
			"OnKeyKeepPressed(10000)",
			"OnMouseMove(900,700,900,700)",
			"OnKeyKeepPressed(10000)",
			"OnMouseMove(900,700,900,700)",
			"OnMouseUp(900,700)",
			"OnMouseMove(900,700,900,700)",
		])
	);
	let scene = Scene::dispatch_probe();
	let mut blocked = MouseState::default();
	blocked.refresh(&mouse_with((300.0, 200.0), true, 0), 0.0);
	let routing = scene.routing((300.0, 200.0));
	let (fired, consumed) = route_mouse(&routing, &mut blocked, true, &mut || {});
	assert!(consumed.left && blocked.is_blocked_for_game(0));
	assert!(names(&fired).iter().all(|e| !e.starts_with(events::MOUSE_DOWN)));
}

#[test]
fn the_wheel_always_fires_its_event() {
	let scene = Scene::dispatch_probe();
	let mut mouse = MouseState::default();
	mouse.refresh(&mouse_with((300.0, 200.0), false, 1), 0.0);
	let routing = scene.routing((300.0, 200.0));
	let (fired, _) = route_mouse(&routing, &mut mouse, false, &mut || {});
	assert_eq!(names(&fired), vec!["OnMouseWheel(1)".to_owned()]);
}
