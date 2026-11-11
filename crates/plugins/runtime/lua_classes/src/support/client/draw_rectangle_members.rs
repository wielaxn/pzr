//! The draw methods that fill a box with a flat colour or stretch a texture over it: `DrawTextureScaledColor`, `DrawTextureScaledCol`,
//! `DrawTextureScaled` (spec/ui/drawing.md D6, D7, D12). The engine has no other rectangle: every panel, border and bar of the shipped
//! interface is made of these.

use pz_ui::Tint;
use pz_ui::logic::draw::rectangle::{RectangleCall, filled_rectangle};
use pz_ui::logic::draw::texture_plain::{ScaledCall, draw_texture_scaled};

use super::ClientState;
use super::draw_arguments::{
	colour_object_arg, number, place_of, push_quad, texture_arg, tint_args,
};
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{DOUBLE, class};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The class of the colour objects the forms with a colour take.
const COLOUR_CLASS: &str = "Color";

/// Adds the rectangle and stretched texture methods to an element class.
pub fn with_rectangle_members(class_def: StateClass<ClientState>) -> StateClass<ClientState> {
	let numbers_and_colour = [DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE];
	let mut with_texture = vec![class("Texture")];
	with_texture.extend(numbers_and_colour);
	let box_with_object =
		vec![class("Texture"), DOUBLE, DOUBLE, DOUBLE, DOUBLE, class(COLOUR_CLASS)];
	let mut result = class_def;
	for name in ["DrawTextureScaledColor", "DrawTextureScaledCol"] {
		result = result.method(name, &with_texture, "void", |c| {
			draw_flat_or_stretched(c, tint_args(c, 5), Skip::OffScreen)
		});
		result = result.method(name, &box_with_object, "void", |c| {
			let tint = colour_object_arg(c, 5).unwrap_or(Tint::white(1.0));
			draw_flat_or_stretched(c, tint, Skip::Never)
		});
	}
	result.method(
		"DrawTextureScaled",
		&[class("Texture"), DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE],
		"void",
		|c| draw_flat_or_stretched(c, Tint::white(number(c, 5)), Skip::NeverAndNeedsTexture),
	)
}

/// Whether a form skips off-screen boxes (the numeric colour forms do), and whether a nil texture draws a flat rectangle (the colour forms do;
/// `DrawTextureScaled` reads the texture's size first and draws nothing without one).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Skip {
	OffScreen,
	Never,
	NeverAndNeedsTexture,
}

/// A rectangle when the texture is nil, else the texture stretched over the box (D6, D12).
fn draw_flat_or_stretched(
	c: &Context<'_, '_>,
	tint: Tint,
	skip: Skip,
) -> Result<pz_lua::Return, pz_lua::Exception> {
	let place = place_of(c)?;
	let (x, y, width, height) = (number(c, 1), number(c, 2), number(c, 3), number(c, 4));
	let skips_off_screen = skip == Skip::OffScreen;
	let quad = match texture_arg(c, 0) {
		None if skip == Skip::NeverAndNeedsTexture => None,
		None => filled_rectangle(
			&place,
			RectangleCall {
				x,
				y,
				width,
				height,
				tint,
				skips_off_screen,
			},
		),
		Some(texture) => draw_texture_scaled(
			&place,
			&texture,
			ScaledCall {
				x,
				y,
				width,
				height,
				tint,
				skips_off_screen,
			},
		),
	};
	push_quad(c, quad);
	nothing()
}
