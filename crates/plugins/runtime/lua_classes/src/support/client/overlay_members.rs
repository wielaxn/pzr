//! The manager members that set the overlays of the interface frame and draw a texture by window position: the fades, the paused label's
//! switches and `UIManager.DrawTexture` (spec/ui/windows-and-widgets.md W3, W10, W12; spec/ui/element-tree.md T37).

use pz_lua::Return;
use pz_ui::logic::draw::texture_plain::{ScaledCall, draw_texture, draw_texture_scaled};
use pz_ui::{ElementPlace, Tint};

use super::ClientState;
use super::draw_arguments::{number, push_quad, texture_arg};
use super::state_class::{StateClass, nothing};
use crate::support::params::{BOOLEAN, DOUBLE, INT, class};

type Class = StateClass<ClientState>;

/// The player index a call names, when it is one of the four fades.
fn player_of(index: i64) -> Option<usize> {
	usize::try_from(index).ok().filter(|player| *player < pz_ui::types::overlay_state::PLAYER_FADES)
}

/// Adds the fade, paused label and `DrawTexture` members to the manager class.
pub fn with_overlay_members(class_def: Class) -> Class {
	fades(class_def)
		.static_fn("setShowPausedMessage", &[BOOLEAN], "void", |c| {
			c.state.overlays.borrow_mut().show_paused_message = c.bool(0);
			nothing()
		})
		.static_fn("setVisibleAllUI", &[BOOLEAN], "void", |c| {
			c.state.overlays.borrow_mut().all_interface_visible = c.bool(0);
			show_the_moodles(c.state, c.bool(0));
			nothing()
		})
		.static_fn("DrawTexture", &[class("Texture"), DOUBLE, DOUBLE], "void", |c| {
			if let Some(texture) = texture_arg(c, 0) {
				push_quad(
					c,
					draw_texture(
						&ElementPlace::WINDOW,
						&texture,
						number(c, 1),
						number(c, 2),
						Tint::white(1.0),
					),
				);
			}
			nothing()
		})
		.static_fn(
			"DrawTexture",
			&[class("Texture"), DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE],
			"void",
			|c| {
				if let Some(texture) = texture_arg(c, 0) {
					let call = ScaledCall {
						x: number(c, 1),
						y: number(c, 2),
						width: number(c, 3),
						height: number(c, 4),
						tint: Tint::white(number(c, 5)),
						skips_off_screen: false,
					};
					push_quad(c, draw_texture_scaled(&ElementPlace::WINDOW, &texture, call));
				}
				nothing()
			},
		)
}

/// Hides the moodle panels that are shown when all the interface is hidden and shows those it hid when all the interface is shown again (the stock: the Escape menu
/// hides the moodle panel, the hotbar's own update follows the panel's shown state; `spec/ui/escape-and-wheel.md` EW5).
fn show_the_moodles(
	state: &ClientState,
	shown: bool,
) {
	let mut tree = state.tree.borrow_mut();
	let mut hidden = state.moodles_hidden_by_all_ui.borrow_mut();
	if shown {
		for id in hidden.drain(..) {
			if let Some(element) = tree.get_mut(id) {
				element.visible = true;
			}
		}
		return;
	}
	for id in state.moodle_panels.borrow().iter() {
		if let Some(element) = tree.get_mut(*id).filter(|element| element.visible) {
			element.visible = false;
			hidden.push(*id);
		}
	}
}

fn fades(class_def: Class) -> Class {
	class_def
		.static_fn("FadeIn", &[DOUBLE], "void", |c| {
			c.state.overlays.borrow_mut().global_fade.start(c.float(0), false);
			nothing()
		})
		.static_fn("FadeOut", &[DOUBLE], "void", |c| {
			c.state.overlays.borrow_mut().global_fade.start(c.float(0), true);
			nothing()
		})
		.static_fn("FadeIn", &[DOUBLE, DOUBLE], "void", |c| start_player_fade(c, false))
		.static_fn("FadeOut", &[DOUBLE, DOUBLE], "void", |c| start_player_fade(c, true))
		.static_fn("getFadeAlpha", &[], "Double", |c| {
			let alpha = c.state.overlays.borrow().global_fade.alpha();
			Ok(Return::Double(alpha.unwrap_or(f64::NAN)))
		})
		.static_fn("getFadeAlpha", &[DOUBLE], "float", |c| {
			let alpha = player_of(c.float(0) as i64)
				.and_then(|player| c.state.overlays.borrow().player_fades[player].alpha());
			Ok(Return::Float(alpha.unwrap_or(f64::NAN) as f32))
		})
		.static_fn("setFadeBeforeUI", &[INT, BOOLEAN], "void", |c| {
			if let Some(player) = player_of(c.int(0)) {
				c.state.overlays.borrow_mut().player_fades[player].before_interface = c.bool(1);
			}
			nothing()
		})
		.static_fn("setbFadeBeforeUI", &[BOOLEAN], "void", |c| {
			c.state.overlays.borrow_mut().global_fade.before_interface = c.bool(0);
			nothing()
		})
		.static_fn("isbFadeBeforeUI", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.overlays.borrow().global_fade.before_interface))
		})
		.static_fn("isShowPausedMessage", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.overlays.borrow().show_paused_message))
		})
		.static_fn("getFadeInTime", &[], "Double", |c| {
			Ok(Return::Double(f64::from(c.state.overlays.borrow().global_fade.time)))
		})
		.static_fn("getFadeInTimeMax", &[], "Double", |c| {
			Ok(Return::Double(f64::from(c.state.overlays.borrow().global_fade.max)))
		})
		.static_fn("setFadeInTime", &[DOUBLE], "void", |c| {
			c.state.overlays.borrow_mut().global_fade.time = c.float(0).max(0.0) as i32;
			nothing()
		})
		.static_fn("setFadeInTimeMax", &[DOUBLE], "void", |c| {
			c.state.overlays.borrow_mut().global_fade.max = c.float(0) as i32;
			nothing()
		})
		.static_fn("setFadeTime", &[DOUBLE, DOUBLE], "void", |c| {
			if let Some(player) = player_of(c.float(0) as i64) {
				c.state.overlays.borrow_mut().player_fades[player].time = c.float(1) as i32;
			}
			nothing()
		})
}

/// `FadeIn(player, seconds)` and `FadeOut(player, seconds)`: the seconds are truncated to a whole number **before** they are multiplied (W12).
fn start_player_fade(
	c: &super::state_class::Cx<'_, '_, ClientState>,
	fading_out: bool,
) -> Result<Return, pz_lua::Exception> {
	if let Some(player) = player_of(c.float(0) as i64) {
		let seconds = c.float(1).trunc();
		c.state.overlays.borrow_mut().player_fades[player].start(seconds, fading_out);
	}
	nothing()
}
