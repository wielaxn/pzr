//! The members every interface element class has: its place and size, its flags, its children and the link to the Lua table it was made
//! for. spec/ui/element-tree.md T1 to T15, T25, T30 to T33, T35. Several classes (`UIElement`, `UITextBox2`, the 3D model and map elements) are
//! elements, so each of their files adds these members to its own description.
//!
//! The frame (update, render order) is `pz-ui`'s and runs in the host. The draw calls (rectangles, textures, text, the clip) are added by
//! `clip_members`, `draw_rectangle_members`, `draw_texture_members` and `draw_text_members`; the input is the step after them.

use pz_lua::{Exception, ParamType, Return, Value};
use pz_ui::{Element, ElementId};

use super::ClientState;
use super::clip_members::with_clip_members;
use super::draw_rectangle_members::with_rectangle_members;
use super::draw_text_members::with_text_members;
use super::draw_texture_members::with_texture_members;
use super::element_lists::live_list;
use super::list_key::ListKey;
use super::lua_callbacks::LuaElementCallbacks;
use super::state_class::{Cx, StateClass, nothing, object};
use crate::support::params::{BOOLEAN, DOUBLE, INT, TEXT};

/// The slot-free table name of an element made without a table: the engine names it `UI: <number>` (T33).
const UNNAMED_PREFIX: &str = "UI: ";
const TYPE_FIELD: &str = "Type";
const NAME_FIELD: &str = "name";

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

pub(super) fn element_of(c: &Context<'_, '_>) -> Result<ElementId, Exception> {
	let id = ElementId(c.this_raw()? as u32);
	match c.state.tree.borrow().get(id) {
		Some(_) => Ok(id),
		None => Err(Exception("the element is not part of this interface".to_string())),
	}
}

/// Runs `f` on the element the method was called on.
fn read<R>(
	c: &Context<'_, '_>,
	f: impl FnOnce(&Element) -> R,
) -> Result<R, Exception> {
	let id = element_of(c)?;
	let tree = c.state.tree.borrow();
	Ok(f(tree.get(id).expect("element_of checked the element")))
}

/// Changes the element the method was called on.
fn write(
	c: &Context<'_, '_>,
	f: impl FnOnce(&mut Element),
) -> Result<Return, Exception> {
	let id = element_of(c)?;
	let mut tree = c.state.tree.borrow_mut();
	f(tree.get_mut(id).expect("element_of checked the element"));
	nothing()
}

/// A getter of a number, answered as a double (the Lua sees the stored float widened, T4).
fn number(
	class: StateClass<ClientState>,
	name: &str,
	get: fn(&Element) -> f64,
) -> StateClass<ClientState> {
	class.method(name, &[], "Double", move |c| Ok(Return::Double(read(c, get)?)))
}

/// A getter of a flag.
fn flag(
	class: StateClass<ClientState>,
	name: &str,
	get: fn(&Element) -> bool,
) -> StateClass<ClientState> {
	class.method(name, &[], "boolean", move |c| Ok(Return::Bool(read(c, get)?)))
}

/// A setter of a flag.
fn set_flag(
	class: StateClass<ClientState>,
	name: &str,
	set: fn(&mut Element, bool),
) -> StateClass<ClientState> {
	class.method(name, &[BOOLEAN], "void", move |c| write(c, |e| set(e, c.bool(0))))
}

/// A flag with its getter and setter.
fn flag_pair(
	class: StateClass<ClientState>,
	getter: &str,
	setter: &str,
	get: fn(&Element) -> bool,
	set: fn(&mut Element, bool),
) -> StateClass<ClientState> {
	set_flag(flag(class, getter, get), setter, set)
}

/// Adds the members of an interface element to a class.
pub fn with_element_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = place_and_size(class);
	let class = scroll(class);
	let class = flags(class);
	let class = links(class);
	let class = where_it_is(class);
	let class = with_clip_members(class);
	let class = with_rectangle_members(class);
	let class = with_texture_members(class);
	let class = with_text_members(class);
	names(class)
}

fn place_and_size(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = number(class, "getX", |e| f64::from(e.x));
	let class = number(class, "getY", |e| f64::from(e.y));
	let class = number(class, "getWidth", |e| f64::from(e.width));
	let class = number(class, "getHeight", |e| f64::from(e.height));
	let class = class
		.method("setX", &[DOUBLE], "void", |c| write(c, |e| e.x = c.float(0) as f32))
		.method("setY", &[DOUBLE], "void", |c| write(c, |e| e.y = c.float(0) as f32))
		.method("setWidth", &[DOUBLE], "void", |c| resize(c, Axis::Width, Memory::Remember))
		.method("setHeight", &[DOUBLE], "void", |c| resize(c, Axis::Height, Memory::Remember))
		.method("setWidthSilent", &[DOUBLE], "void", |c| resize(c, Axis::Width, Memory::Forget))
		.method("setHeightSilent", &[DOUBLE], "void", |c| resize(c, Axis::Height, Memory::Forget))
		.method("setWidthOnly", &[DOUBLE], "void", |c| resize(c, Axis::Width, Memory::Keep))
		.method("setHeightOnly", &[DOUBLE], "void", |c| resize(c, Axis::Height, Memory::Keep))
		.method("ignoreWidthChange", &[], "void", forget_size_change)
		.method("ignoreHeightChange", &[], "void", forget_size_change);
	let class = class
		.method("getAbsoluteX", &[], "Double", |c| {
			let id = element_of(c)?;
			Ok(Return::Double(f64::from(c.state.tree.borrow().absolute_x(id))))
		})
		.method("getAbsoluteY", &[], "Double", |c| {
			let id = element_of(c)?;
			Ok(Return::Double(f64::from(c.state.tree.borrow().absolute_y(id))))
		});
	let class = anchor_pair(class, "isAnchorLeft", "setAnchorLeft", |e| &mut e.anchors.left);
	let class = anchor_pair(class, "isAnchorRight", "setAnchorRight", |e| &mut e.anchors.right);
	let class = anchor_pair(class, "isAnchorTop", "setAnchorTop", |e| &mut e.anchors.top);
	anchor_pair(class, "isAnchorBottom", "setAnchorBottom", |e| &mut e.anchors.bottom)
}

/// An anchor flag with its getter and setter. Every anchor setter settles the remembered size, so the change so far is not followed by the anchors (T8).
fn anchor_pair(
	class: StateClass<ClientState>,
	getter: &str,
	setter: &str,
	flag: fn(&mut Element) -> &mut bool,
) -> StateClass<ClientState> {
	class
		.method(getter, &[], "boolean", move |c| {
			let id = element_of(c)?;
			let mut tree = c.state.tree.borrow_mut();
			let element = tree.get_mut(id).expect("element_of checked the element");
			Ok(Return::Bool(*flag(element)))
		})
		.method(setter, &[BOOLEAN], "void", move |c| {
			let id = element_of(c)?;
			let on = c.bool(0);
			let mut tree = c.state.tree.borrow_mut();
			*flag(tree.get_mut(id).expect("element_of checked the element")) = on;
			tree.forget_size_change(id);
			nothing()
		})
}

/// Which side of the element a size call changes.
#[derive(Clone, Copy)]
enum Axis {
	Width,
	Height,
}

/// What a size call does with the remembered size (spec/ui/element-tree.md T8, T35).
#[derive(Clone, Copy)]
enum Memory {
	/// Marks the element resized and remembers the size before the call.
	Remember,
	/// Changes the size without marking the element resized, and settles the remembered size.
	Forget,
	/// Changes the size and leaves the memory as it was.
	Keep,
}

fn resize(
	c: &Context<'_, '_>,
	axis: Axis,
	memory: Memory,
) -> Result<Return, Exception> {
	let id = element_of(c)?;
	let value = c.float(0) as f32;
	let mut tree = c.state.tree.borrow_mut();
	match (memory, axis) {
		(Memory::Remember, Axis::Width) => tree.set_width(id, value),
		(Memory::Remember, Axis::Height) => tree.set_height(id, value),
		(Memory::Forget | Memory::Keep, _) => {
			let element = tree.get_mut(id).expect("element_of checked the element");
			match axis {
				Axis::Width => element.width = value,
				Axis::Height => element.height = value,
			}
			if matches!(memory, Memory::Forget) {
				tree.forget_size_change(id);
			}
		}
	}
	nothing()
}

fn forget_size_change(c: &Context<'_, '_>) -> Result<Return, Exception> {
	let id = element_of(c)?;
	c.state.tree.borrow_mut().forget_size_change(id);
	nothing()
}

fn scroll(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = number(class, "getXScroll", |e| e.x_scroll);
	let class = number(class, "getYScroll", |e| e.y_scroll);
	let class = number(class, "getScrollHeight", |e| f64::from(e.scroll_height));
	let class = number(class, "getMaxDrawHeight", |e| f64::from(e.max_draw_height));
	// The offsets are stored unclamped; a changed offset is reported to the table's `onScrollPosChanged` (T6).
	class
		.method("setXScroll", &[DOUBLE], "void", |c| set_scroll(c, Axis::Width))
		.method("setYScroll", &[DOUBLE], "void", |c| set_scroll(c, Axis::Height))
		.method("setScrollHeight", &[DOUBLE], "void", |c| {
			write(c, |e| e.scroll_height = c.float(0) as i32)
		})
		.method("setMaxDrawHeight", &[DOUBLE], "void", |c| {
			write(c, |e| e.max_draw_height = c.float(0) as i32)
		})
		.method("clearMaxDrawHeight", &[], "void", |c| write(c, |e| e.max_draw_height = -1))
}

/// Stores a scroll offset (`Width` stands for x, `Height` for y); a changed value is reported to the table's `onScrollPosChanged(x, y)` (T6).
fn set_scroll(
	c: &Context<'_, '_>,
	axis: Axis,
) -> Result<Return, Exception> {
	let id = element_of(c)?;
	let value = c.float(0);
	let (x, y, changed) = {
		let mut tree = c.state.tree.borrow_mut();
		let element = tree.get_mut(id).expect("element_of checked the element");
		let stored = match axis {
			Axis::Width => &mut element.x_scroll,
			Axis::Height => &mut element.y_scroll,
		};
		let changed = *stored != value;
		*stored = value;
		(element.x_scroll, element.y_scroll, changed)
	};
	if changed {
		LuaElementCallbacks::new(c.state, c.lua()).call(
			id,
			"onScrollPosChanged",
			&[Value::Number(x), Value::Number(y)],
		);
	}
	nothing()
}

fn flags(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = flag_pair(class, "isVisible", "setVisible", |e| e.visible, |e, on| e.visible = on);
	let class = flag_pair(class, "isEnabled", "setEnabled", |e| e.enabled, |e, on| e.enabled = on);
	let class = flag_pair(
		class,
		"isCapture",
		"setCapture",
		|e| e.capture_mouse,
		|e, on| e.capture_mouse = on,
	);
	let class = flag_pair(
		class,
		"isAlwaysOnTop",
		"setAlwaysOnTop",
		|e| e.always_on_top,
		|e, on| e.always_on_top = on,
	);
	let class = flag_pair(
		class,
		"isConsumeMouseEvents",
		"setConsumeMouseEvents",
		|e| e.consume_mouse_events,
		|e, on| e.consume_mouse_events = on,
	);
	let class = flag_pair(
		class,
		"isWantKeyEvents",
		"setWantKeyEvents",
		|e| e.want_key_events,
		|e, on| e.want_key_events = on,
	);
	let class = flag_pair(
		class,
		"isWantExtraMouseEvents",
		"setWantExtraMouseEvents",
		|e| e.want_extra_mouse_events,
		|e, on| e.want_extra_mouse_events = on,
	);
	let class = flag_pair(
		class,
		"isForceCursorVisible",
		"setForceCursorVisible",
		|e| e.force_cursor_visible,
		|e, on| e.force_cursor_visible = on,
	);
	let class = flag_pair(
		class,
		"getScrollChildren",
		"setScrollChildren",
		|e| e.scroll_children,
		|e, on| e.scroll_children = on,
	);
	let class = flag_pair(
		class,
		"getScrollWithParent",
		"setScrollWithParent",
		|e| e.scroll_with_parent,
		|e, on| e.scroll_with_parent = on,
	);
	let class = flag_pair(
		class,
		"isDefaultDraw",
		"setDefaultDraw",
		|e| e.default_draw,
		|e, on| e.default_draw = on,
	);
	let class = flag_pair(
		class,
		"isFollowGameWorld",
		"setFollowGameWorld",
		|e| e.follow_game_world,
		|e, on| e.follow_game_world = on,
	);
	let class = flag_pair(
		class,
		"isIgnoreLossControl",
		"setIgnoreLossControl",
		|e| e.ignore_loss_of_control,
		|e, on| e.ignore_loss_of_control = on,
	);
	let class = set_flag(class, "setRenderClippedChildren", |e, on| e.render_clipped_children = on);
	class
		.method("backMost", &[], "void", |c| write(c, |e| e.back_most = true))
		.method("isBackMost", &[], "boolean", |c| Ok(Return::Bool(read(c, |e| e.back_most)?)))
		.method("setPlayerContext", &[INT], "void", |c| {
			write(c, |e| e.player_context = c.int(0) as i32)
		})
		.method("getPlayerContext", &[], "int", |c| {
			Ok(Return::Int(i64::from(read(c, |e| e.player_context)?)))
		})
		.method("setRenderThisPlayerOnly", &[INT], "void", |c| {
			write(c, |e| e.render_this_player_only = c.int(0) as i32)
		})
		.method("getRenderThisPlayerOnly", &[], "int", |c| {
			Ok(Return::Int(i64::from(read(c, |e| e.render_this_player_only)?)))
		})
}

fn links(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let element_class = ParamType::Class("UIElement".to_string());
	class
		.method("AddChild", std::slice::from_ref(&element_class), "void", |c| {
			let parent = element_of(c)?;
			let child = child_arg(c)?;
			c.state.tree.borrow_mut().add_child(parent, child);
			nothing()
		})
		.method("RemoveChild", std::slice::from_ref(&element_class), "void", remove_child)
		.method("RemoveControl", std::slice::from_ref(&element_class), "void", remove_child)
		.method("ClearChildren", &[], "void", |c| {
			let parent = element_of(c)?;
			c.state.tree.borrow_mut().clear_children(parent);
			nothing()
		})
		.method("bringToTop", &[], "void", |c| {
			let id = element_of(c)?;
			c.state.tree.borrow_mut().request_bring_to_top(id);
			nothing()
		})
		.method("BringToTop", std::slice::from_ref(&element_class), "void", |c| {
			let parent = element_of(c)?;
			let child = child_arg(c)?;
			c.state.tree.borrow_mut().bring_child_to_end(parent, child);
			nothing()
		})
		.method("getControls", &[], "ArrayList", |c| {
			let id = element_of(c)?;
			Ok(live_list(c.state, ListKey::Children(id)))
		})
		.method("setParent", std::slice::from_ref(&element_class), "void", |c| {
			let parent = child_arg(c)?;
			write(c, |e| e.parent = Some(parent))
		})
		.method("getParent", &[], "UIElement", |c| {
			let parent = read(c, |e| e.parent)?;
			let tree = c.state.tree.borrow();
			Ok(match parent.and_then(|p| tree.get(p).map(|e| (p, e))) {
				Some((id, element)) => object(&element.class_name, u64::from(id.0)),
				None => Return::Null,
			})
		})
		.method("setTable", &[ParamType::LuaTable], "void", |c| {
			let table = c.table(0).ok_or_else(|| Exception("a table is needed".to_string()))?;
			let slot = remember_table(c.state, table);
			write(c, |e| e.table_slot = Some(slot))
		})
		.method("getTable", &[], "KahluaTable", |c| {
			let slot = read(c, |e| e.table_slot)?;
			Ok(match slot.and_then(|s| c.state.element_tables.borrow().get(s).cloned()) {
				Some(table) => Return::Value(Value::Table(table)),
				None => Return::Null,
			})
		})
}

/// Whether the element can be seen, and where the pointer is relative to it (T11, T30 to T32, T35, T25).
fn where_it_is(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let element_class = ParamType::Class("UIElement".to_string());
	class
		.method("isReallyVisible", &[], "boolean", |c| {
			let id = element_of(c)?;
			Ok(Return::Bool(c.state.tree.borrow().is_really_visible(id)))
		})
		.method("isPointOver", &[DOUBLE, DOUBLE], "boolean", |c| {
			let id = element_of(c)?;
			let over = c.state.tree.borrow().is_point_over(id, c.float32(0), c.float32(1));
			Ok(Return::Bool(over))
		})
		.method("isMouseOver", &[], "boolean", |c| {
			let id = element_of(c)?;
			let (x, y) = c.state.pointer.get();
			Ok(Return::Bool(c.state.tree.borrow().is_point_over(id, x, y)))
		})
		.method("isOverElement", &[DOUBLE, DOUBLE], "boolean", |c| {
			let id = element_of(c)?;
			let over = c.state.tree.borrow().is_over_element(id, c.float32(0), c.float32(1));
			Ok(Return::Bool(over))
		})
		.method("getXScrolled", std::slice::from_ref(&element_class), "Double", |c| {
			let id = element_of(c)?;
			Ok(Return::Double(c.state.tree.borrow().x_scrolled(id, child_arg(c)?)))
		})
		.method("getYScrolled", std::slice::from_ref(&element_class), "Double", |c| {
			let id = element_of(c)?;
			Ok(Return::Double(c.state.tree.borrow().y_scrolled(id, child_arg(c)?)))
		})
		.method("clampToParentX", &[INT], "int", |c| clamp_to_parent(c, Axis::Width))
		.method("clampToParentX", &[DOUBLE], "int", |c| clamp_to_parent(c, Axis::Width))
		.method("clampToParentY", &[INT], "int", |c| clamp_to_parent(c, Axis::Height))
		.method("clampToParentY", &[DOUBLE], "int", |c| clamp_to_parent(c, Axis::Height))
		.method("onResize", &[], "void", |c| {
			let id = element_of(c)?;
			let callbacks = LuaElementCallbacks::new(c.state, c.lua());
			pz_ui::run_resize_pass(&c.state.tree, id, &callbacks);
			nothing()
		})
}

/// `clampToParentX` and `clampToParentY`: the coordinate is a whole number; a number with a fraction is cut toward zero as the call makes it whole.
fn clamp_to_parent(
	c: &Context<'_, '_>,
	axis: Axis,
) -> Result<Return, Exception> {
	let id = element_of(c)?;
	let value = c.float(0) as i32;
	let tree = c.state.tree.borrow();
	let clamped = match axis {
		Axis::Width => tree.clamp_to_parent_x(id, value),
		Axis::Height => tree.clamp_to_parent_y(id, value),
	};
	Ok(Return::Int(i64::from(clamped)))
}

fn child_arg(c: &Context<'_, '_>) -> Result<ElementId, Exception> {
	c.object_raw(0)
		.map(|raw| ElementId(raw as u32))
		.ok_or_else(|| Exception("the argument is not an interface element".to_string()))
}

fn remove_child(c: &Context<'_, '_>) -> Result<Return, Exception> {
	let parent = element_of(c)?;
	let child = child_arg(c)?;
	c.state.tree.borrow_mut().remove_child(parent, child);
	nothing()
}

/// Keeps a Lua table for an element and returns its slot.
pub fn remember_table(
	state: &ClientState,
	table: pz_lua::Table,
) -> usize {
	let mut tables = state.element_tables.borrow_mut();
	tables.push(table);
	tables.len() - 1
}

/// The text an element prints as: the class name and the element's number, so that every element has a text of its own.
pub fn element_text(raw: u64) -> String {
	format!("zombie.ui.UIElement@{raw:x}")
}

fn names(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		// pzr:dev D750 an element prints as its class name and its number in hexadecimal, so that every element has a text of its own (the Escape menu keeps each element's shown state under that text); the stock prints the class name and its identity hash
		.method("toString", &[], "String", |c| Ok(Return::Text(element_text(c.this_raw()?))))
		.method("setUIName", &[TEXT], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_string();
			write(c, |e| e.name = name)
		})
		.method("getUIName", &[], "String", |c| Ok(Return::Text(ui_name(c)?)))
		.method("setClickedValue", &[TEXT], "void", |c| {
			let value = c.text(0).unwrap_or_default().to_string();
			write(c, |e| e.clicked_value = value)
		})
		.method("getClickedValue", &[], "String", |c| {
			Ok(Return::Text(read(c, |e| e.clicked_value.clone())?))
		})
		.method("ButtonClicked", &[TEXT], "void", |c| {
			let value = c.text(0).unwrap_or_default().to_string();
			write(c, |e| e.clicked_value = value)
		})
}

/// The name of the element: the one set; else the table's `Type` (with `: name` when the table has a `name`); else `UI: ` and a number
/// (spec/ui/element-tree.md T33).
fn ui_name(c: &Context<'_, '_>) -> Result<String, Exception> {
	let (name, slot) = read(c, |e| (e.name.clone(), e.table_slot))?;
	if !name.is_empty() {
		return Ok(name);
	}
	let table = slot.and_then(|s| c.state.element_tables.borrow().get(s).cloned());
	let text_of = |table: &pz_lua::Table, field: &str| table.get_str(field).ok()?.as_text();
	if let Some(table) = table
		&& let Some(kind) = text_of(&table, TYPE_FIELD)
	{
		return Ok(match text_of(&table, NAME_FIELD) {
			Some(name) => format!("{kind}: {name}"),
			None => kind,
		});
	}
	Ok(format!("{UNNAMED_PREFIX}{}", c.this_raw()?))
}

/// Makes an element of the class for the table (if any) and returns it as the Lua object.
pub fn new_element(
	c: &Context<'_, '_>,
	class_name: &str,
) -> Return {
	let slot = c.table(0).map(|table| remember_table(c.state, table));
	let id = c.state.tree.borrow_mut().create(class_name, slot);
	object(class_name, u64::from(id.0))
}
