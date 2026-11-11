use pz_assets::DEFAULT_FONT;
use pz_lua_classes::support::client::ClientState;
use pz_ui::logic::draw::colour::colour_bytes;
use pz_ui::logic::draw::overlays::{PAUSED_BOX_ALPHA, fade_rectangle, paused_label};
use pz_ui::logic::draw::player_viewport::player_rectangle;
use pz_ui::logic::draw::quad_builder::rectangle_quad;
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use pz_ui::{ElementPlace, PixelRect, Tint};

/// The key of the text of the paused label.
const PAUSED_TEXT_KEY: &str = "IGUI_GamePaused";
/// How many local players the interface frame draws a fade for; the game state sets it (a menu has none).
const LOCAL_PLAYERS: usize = 1;

/// The fade overlays whose switch matches `before_interface` (spec/ui/render-stage.md G7 items 3 and 6, windows-and-widgets.md W11): the global
/// one over the whole screen, then each local player's over the player's rectangle. They are drawn only when a camera character exists and the
/// alpha is above 0.
pub fn draw_fades(
	client: &ClientState,
	before_interface: bool,
) {
	let state = client.overlays.borrow().clone();
	if !state.camera_character_exists {
		return;
	}
	let screen = client.screen.get();
	let mut frame = client.frame.borrow_mut();
	if state.global_fade.before_interface == before_interface
		&& let Some(alpha) = state.global_fade.alpha()
	{
		let whole = PixelRect {
			x: 0,
			y: 0,
			width: screen.0 as i32,
			height: screen.1 as i32,
		};
		if let Some(quad) = fade_rectangle(whole, alpha) {
			frame.push_quad(quad);
		}
	}
	for (player, fade) in state.player_fades.iter().take(LOCAL_PLAYERS).enumerate() {
		if fade.before_interface != before_interface {
			continue;
		}
		if let Some(alpha) = fade.alpha()
			&& let Some(quad) =
				fade_rectangle(player_rectangle(player, LOCAL_PLAYERS, screen), alpha)
		{
			frame.push_quad(quad);
		}
	}
}

/// The label of a paused game (G7 item 5, G10): when the label switch is on, the game is paused, no modal dialog is shown and the interface is
/// visible, a black box at 0.75 alpha and the text, centred, in white. The width is measured in the `Small` font; the text is drawn in the
/// default font.
pub fn draw_paused_label(client: &ClientState) {
	let state = client.overlays.borrow().clone();
	if !(state.show_paused_message
		&& state.game_paused
		&& !state.modal_visible
		&& state.all_interface_visible)
	{
		return;
	}
	let Some(font) = client.fonts.borrow().font(DEFAULT_FONT) else {
		return;
	};
	let text = client
		.texts
		.borrow()
		.get_text(PAUSED_TEXT_KEY, &[])
		.unwrap_or_else(|| PAUSED_TEXT_KEY.to_string());
	let label =
		paused_label(client.screen.get(), measure_width(&font, &text), font.font.line_height());
	let mut frame = client.frame.borrow_mut();
	let area = label.box_area;
	if let Some(colour) = colour_bytes(Tint::new(0.0, 0.0, 0.0, PAUSED_BOX_ALPHA)) {
		frame.push_quad(rectangle_quad(
			area.x as f32,
			area.y as f32,
			(area.x + area.width) as f32,
			(area.y + area.height) as f32,
			colour,
			None,
		));
	}
	let call = TextCall {
		x: f64::from(label.text_centre_x),
		y: f64::from(label.text_top),
		tint: Tint::white(1.0),
		anchor: TextAnchor::Centre,
		skips_off_screen: false,
	};
	for quad in draw_text(&ElementPlace::WINDOW, &font, &text, call) {
		frame.push_quad(quad);
	}
}

/// The picture of the pointer the engine draws in the captured mode (spec/ui/render-stage.md G13).
const CURSOR_PICTURE: &str = "media/ui/cursor_white.png";

/// The pointer picture drawn after the interface when the pointer is captured and visible: at the pointer minus (1, 1), at its own size, white and
/// opaque (G13, V12). It is not part of the interface's list of draws and the fades do not touch it.
pub fn draw_software_cursor(client: &ClientState) {
	let input = &client.input;
	if !pz_ui::engine_draws_pointer(input.cursor_visible.get(), input.lock_cursor.get()) {
		return;
	}
	let Some(object) = client.textures.borrow_mut().object_for(CURSOR_PICTURE) else {
		return;
	};
	let Some(texture) = client.textures.borrow().texture(object) else {
		return;
	};
	let (x, y) = client.pointer.get();
	let quad = pz_ui::logic::draw::texture_plain::draw_texture(
		&ElementPlace::WINDOW,
		&texture,
		f64::from(x) - 1.0,
		f64::from(y) - 1.0,
		Tint::white(1.0),
	);
	if let Some(quad) = quad {
		client.frame.borrow_mut().push_quad(quad);
	}
}
