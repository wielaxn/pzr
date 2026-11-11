use super::anchors::Anchors;
use super::click_mark::ClickMark;
use super::element_id::ElementId;

/// The width and height of a fresh element, in pixels (spec/ui/element-tree.md T1).
pub const FRESH_ELEMENT_SIZE: f32 = 256.0;
/// The value of "no cap" for the draw height and "no player" for the player settings (T1).
pub const NOT_SET: i32 = -1;

/// One element of the interface tree: a widget of the shipped Lua with its place, size and flags.
///
/// Position and size are stored as 32-bit floats, as the Lua sees them rounded (T4); the scroll offsets are doubles; the draw-height cap
/// and the scroll height are whole numbers.
#[derive(Clone, Debug)]
pub struct Element {
	/// The class name the element was made as (`UIElement`, `UITextBox2`, ...); the Lua object it answers as.
	pub class_name: String,
	/// The slot of the Lua table this element was made for, in the list the host keeps; none for an element made without one.
	pub table_slot: Option<usize>,
	pub x: f32,
	pub y: f32,
	pub width: f32,
	pub height: f32,
	pub visible: bool,
	pub enabled: bool,
	pub anchors: Anchors,
	pub x_scroll: f64,
	pub y_scroll: f64,
	pub scroll_height: i32,
	pub max_draw_height: i32,
	pub scroll_children: bool,
	pub scroll_with_parent: bool,
	pub always_on_top: bool,
	pub back_most: bool,
	pub follow_game_world: bool,
	pub capture_mouse: bool,
	pub consume_mouse_events: bool,
	pub want_key_events: bool,
	pub want_extra_mouse_events: bool,
	pub force_cursor_visible: bool,
	/// Whether the root render draws the element by itself (a fresh element does; the object tooltip does not).
	pub default_draw: bool,
	/// Whether the element stays usable while the tutorial holds the player's control.
	pub ignore_loss_of_control: bool,
	/// Whether children outside the parent's vertical range are still drawn (T23).
	pub render_clipped_children: bool,
	/// The text `ButtonClicked` stored; the generic element does nothing else with it (T35).
	pub clicked_value: String,
	pub player_context: i32,
	pub render_this_player_only: i32,
	/// The name `setUIName` gave, empty when none.
	pub name: String,
	pub parent: Option<ElementId>,
	/// The children, back-most first.
	pub children: Vec<ElementId>,
	/// Whether the element is marked "size changed": `setWidth` or `setHeight` gave a new value since the element's last resize pass (T8).
	pub size_changed: bool,
	/// The width and height the element last settled at: each is the value before the latest `setWidth` or `setHeight` that changed it, and
	/// the current one after a pass or a call that forgets the change (T8).
	pub remembered_size: (f32, f32),
	/// The children asked to come to the top since this element's last update; they move to the end of the child list at that update (T18).
	pub raised_children: Vec<ElementId>,
	/// The click the left-down routine last recorded on this element; a second click that is close enough in place and time is a double click
	/// (spec/ui/input.md I5, I12). Presses elsewhere do not clear it.
	pub click_mark: Option<ClickMark>,
}

impl Element {
	/// A fresh element with the defaults of T1.
	pub fn fresh(
		class_name: &str,
		table_slot: Option<usize>,
	) -> Element {
		Element {
			class_name: class_name.to_string(),
			table_slot,
			x: 0.0,
			y: 0.0,
			width: FRESH_ELEMENT_SIZE,
			height: FRESH_ELEMENT_SIZE,
			visible: true,
			enabled: true,
			anchors: Anchors::default(),
			x_scroll: 0.0,
			y_scroll: 0.0,
			scroll_height: 0,
			max_draw_height: NOT_SET,
			scroll_children: false,
			scroll_with_parent: true,
			always_on_top: false,
			back_most: false,
			follow_game_world: false,
			capture_mouse: false,
			consume_mouse_events: true,
			want_key_events: false,
			want_extra_mouse_events: false,
			force_cursor_visible: false,
			default_draw: true,
			ignore_loss_of_control: false,
			render_clipped_children: true,
			clicked_value: String::new(),
			player_context: NOT_SET,
			render_this_player_only: NOT_SET,
			name: String::new(),
			parent: None,
			children: Vec::new(),
			size_changed: false,
			remembered_size: (FRESH_ELEMENT_SIZE, FRESH_ELEMENT_SIZE),
			raised_children: Vec::new(),
			click_mark: None,
		}
	}
}
