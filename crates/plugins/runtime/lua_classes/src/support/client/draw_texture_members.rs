//! The texture draw methods of an element (spec/ui/drawing.md D11 to D24): at the texture's own size, scaled, fitted in a box, partial, tiled,
//! mirrored, sliced, by corners, rotated, lines and polygons.

use pz_assets::ResolvedTexture;
use pz_lua::{Exception, Return};
use pz_ui::logic::draw::shapes::{draw_line, draw_polygon, draw_texture_angle};
use pz_ui::logic::draw::texture_fitted::{
	AspectFit, BoxCall, draw_texture_aspect, draw_texture_icon,
};
use pz_ui::logic::draw::texture_partial::{
	draw_texture_icon_mask, draw_texture_percentage, draw_texture_percentage_bottom_up,
};
use pz_ui::logic::draw::texture_pieces::{
	PartCall, TileBox, Tiling, draw_sub_texture, draw_texture_tiled, draw_texture_tiled_y_offset,
};
use pz_ui::logic::draw::texture_plain::{
	ScaledCall, draw_texture, draw_texture_corners, draw_texture_flipped,
	draw_texture_ignoring_offset, draw_texture_scaled_uniform, draw_texture_slice,
};
use pz_ui::{ElementPlace, Tint};

use super::ClientState;
use super::draw_arguments::{
	colour_object_arg, number, place_of, push_quad, push_quads, texture_arg, tint_args,
};
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{DOUBLE, INT, class};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;
type Class = StateClass<ClientState>;

/// The class of the colour objects the draw methods take (`DrawTextureCol`, `DrawTexture_FlippedX`, ...).
const COLOUR_CLASS: &str = "Color";

/// `n` number parameters.
fn doubles(n: usize) -> Vec<pz_lua::ParamType> {
	vec![DOUBLE; n]
}

/// The parameters of a method that takes a texture first and then `n` numbers.
fn texture_and(n: usize) -> Vec<pz_lua::ParamType> {
	let mut params = vec![class("Texture")];
	params.extend(doubles(n));
	params
}

/// Runs `draw` on the texture given first and the element's place; nothing is drawn for a nil texture.
fn with_texture(
	c: &Context<'_, '_>,
	draw: impl FnOnce(&ElementPlace, &ResolvedTexture) -> Option<pz_ui::Quad>,
) -> Result<Return, Exception> {
	let place = place_of(c)?;
	if let Some(texture) = texture_arg(c, 0) {
		push_quad(c, draw(&place, &texture));
	}
	nothing()
}

/// Adds the texture draw methods to an element class.
pub fn with_texture_members(class_def: Class) -> Class {
	let class_def = plain_and_scaled(class_def);
	let class_def = fitted(class_def);
	let class_def = partial(class_def);
	let class_def = pieces(class_def);
	let class_def = flipped_and_sliced(class_def);
	shapes(class_def)
}

/// D11, D13, D14: `DrawTexture` (two forms), `DrawTextureColor`, `DrawTextureCol`, `DrawTextureScaledUniform`.
fn plain_and_scaled(class_def: Class) -> Class {
	class_def
		.method("DrawTexture", &texture_and(3), "void", |c| {
			let tint = Tint::white(number(c, 3));
			with_texture(c, |place, texture| {
				draw_texture(place, texture, number(c, 1), number(c, 2), tint)
			})
		})
		.method("DrawTexture", &texture_and(12), "void", |c| {
			let tint = tint_args(c, 9);
			let corners = [
				[number(c, 1), number(c, 2)],
				[number(c, 3), number(c, 4)],
				[number(c, 5), number(c, 6)],
				[number(c, 7), number(c, 8)],
			];
			if let Some(texture) = texture_arg(c, 0) {
				push_quad(c, draw_texture_corners(&texture, corners, tint));
			}
			nothing()
		})
		.method("DrawTextureColor", &texture_and(6), "void", |c| {
			let tint = tint_args(c, 3);
			with_texture(c, |place, texture| {
				draw_texture(place, texture, number(c, 1), number(c, 2), tint)
			})
		})
		.method("DrawTextureScaledUniform", &texture_and(7), "void", |c| {
			let tint = tint_args(c, 4);
			with_texture(c, |place, texture| {
				draw_texture_scaled_uniform(
					place,
					texture,
					number(c, 1),
					number(c, 2),
					number(c, 3),
					tint,
				)
			})
		})
		.method(
			"DrawTextureCol",
			&[class("Texture"), DOUBLE, DOUBLE, class(COLOUR_CLASS)],
			"void",
			|c| {
				let tint = colour_object_arg(c, 3).unwrap_or(Tint::white(1.0));
				with_texture(c, |place, texture| {
					draw_texture(place, texture, number(c, 1), number(c, 2), tint)
				})
			},
		)
}

fn box_call(
	c: &Context<'_, '_>,
	first: usize,
	tint: Tint,
) -> BoxCall {
	BoxCall {
		x: number(c, first),
		y: number(c, first + 1),
		width: number(c, first + 2),
		height: number(c, first + 3),
		tint,
	}
}

/// D15, D16: the aspect fits and the icon fit; all take `(tex, x, y, w, h, r, g, b, a)`.
fn fitted(class_def: Class) -> Class {
	let fit = |class_def: Class, name: &str, how: AspectFit| {
		class_def.method(name, &texture_and(8), "void", move |c| {
			let call = box_call(c, 1, tint_args(c, 5));
			with_texture(c, |place, texture| draw_texture_aspect(place, texture, how, call))
		})
	};
	let class_def = fit(class_def, "DrawTextureScaledAspect", AspectFit::Inside);
	let class_def = fit(class_def, "DrawTextureScaledAspect2", AspectFit::InsideTrimmed);
	let class_def = fit(class_def, "DrawTextureScaledAspect3", AspectFit::Cover);
	class_def.method("DrawTextureIcon", &texture_and(8), "void", |c| {
		let call = box_call(c, 1, tint_args(c, 5));
		with_texture(c, |place, texture| draw_texture_icon(place, texture, call))
	})
}

/// D17: the partial fills; all take `(tex, ratio, x, y, w, h, r, g, b, a)`.
fn partial(class_def: Class) -> Class {
	let fill =
		|class_def: Class,
		 name: &str,
		 draw: fn(&ElementPlace, &ResolvedTexture, f64, BoxCall) -> Option<pz_ui::Quad>| {
			class_def.method(name, &texture_and(9), "void", move |c| {
				let call = box_call(c, 2, tint_args(c, 6));
				let ratio = number(c, 1);
				with_texture(c, |place, texture| draw(place, texture, ratio, call))
			})
		};
	let class_def = fill(class_def, "DrawTextureIconMask", draw_texture_icon_mask);
	let class_def = fill(class_def, "DrawTexturePercentage", draw_texture_percentage);
	fill(class_def, "DrawTexturePercentageBottomUp", draw_texture_percentage_bottom_up)
}

/// D19, D20: a part of a texture and the tiled draws.
fn pieces(class_def: Class) -> Class {
	let tiled = |class_def: Class, name: &str, tiling: Tiling| {
		class_def.method(name, &texture_and(8), "void", move |c| {
			let area = tile_box(c);
			if let Some(texture) = texture_arg(c, 0) {
				let place = place_of(c)?;
				push_quads(c, draw_texture_tiled(&place, &texture, tiling, area));
			}
			nothing()
		})
	};
	let class_def = tiled(class_def, "DrawTextureTiled", Tiling::Both);
	let class_def = tiled(class_def, "DrawTextureTiledX", Tiling::Row);
	let class_def = tiled(class_def, "DrawTextureTiledY", Tiling::Column);
	class_def
		.method("DrawTextureTiledYOffset", &texture_and(8), "void", |c| {
			let area = tile_box(c);
			if let Some(texture) = texture_arg(c, 0) {
				let place = place_of(c)?;
				push_quads(c, draw_texture_tiled_y_offset(&place, &texture, area));
			}
			nothing()
		})
		.method(
			"DrawSubTextureRGBA",
			&[
				class("Texture"),
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
				DOUBLE,
			],
			"void",
			|c| {
				let call = PartCall {
					sub_x: number(c, 1) as i32,
					sub_y: number(c, 2) as i32,
					sub_width: number(c, 3) as i32,
					sub_height: number(c, 4) as i32,
					x: number(c, 5),
					y: number(c, 6),
					width: number(c, 7),
					height: number(c, 8),
					tint: tint_args(c, 9),
				};
				with_texture(c, |place, texture| draw_sub_texture(place, texture, call))
			},
		)
}

fn tile_box(c: &Context<'_, '_>) -> TileBox {
	TileBox {
		x: number(c, 1),
		y: number(c, 2),
		width: number(c, 3),
		height: number(c, 4),
		tint: tint_args(c, 5),
	}
}

/// The box of a draw whose width and height are doubles.
fn scaled_call(
	c: &Context<'_, '_>,
	tint: Tint,
) -> ScaledCall {
	ScaledCall {
		x: number(c, 1),
		y: number(c, 2),
		width: number(c, 3),
		height: number(c, 4),
		tint,
		skips_off_screen: false,
	}
}

/// The box of a draw whose width and height are whole numbers (`DrawTexture_FlippedX`, `DrawTextureIgnoreOffset`).
fn whole_call(
	c: &Context<'_, '_>,
	tint: Tint,
) -> ScaledCall {
	ScaledCall {
		width: c.int(3) as f64,
		height: c.int(4) as f64,
		..scaled_call(c, tint)
	}
}

fn colour_arg(c: &Context<'_, '_>) -> Tint {
	colour_object_arg(c, 5).unwrap_or(Tint::white(1.0))
}

/// D21: the mirrored, offset-free and sliced draws; each takes a colour object after the box.
fn flipped_and_sliced(class_def: Class) -> Class {
	let whole = [class("Texture"), DOUBLE, DOUBLE, INT, INT, class(COLOUR_CLASS)];
	let slice = [
		class("Texture"),
		DOUBLE,
		DOUBLE,
		DOUBLE,
		DOUBLE,
		class(COLOUR_CLASS),
		DOUBLE,
		DOUBLE,
		DOUBLE,
		DOUBLE,
	];
	class_def
		.method("DrawTexture_FlippedX", &whole, "void", |c| {
			let call = whole_call(c, colour_arg(c));
			with_texture(c, |place, texture| draw_texture_flipped(place, texture, call))
		})
		.method("DrawTexture_FlippedXIgnoreOffset", &whole, "void", |c| {
			let call = whole_call(c, colour_arg(c));
			with_texture(c, |place, texture| draw_texture_flipped(place, texture, call))
		})
		.method("DrawTextureIgnoreOffset", &whole, "void", |c| {
			let call = whole_call(c, colour_arg(c));
			with_texture(c, |place, texture| draw_texture_ignoring_offset(place, texture, call))
		})
		.method("DrawUVSliceTexture", &slice, "void", |c| {
			let call = scaled_call(c, colour_arg(c));
			let fractions = [number(c, 6), number(c, 7), number(c, 8), number(c, 9)];
			with_texture(c, |place, texture| draw_texture_slice(place, texture, call, fractions))
		})
}

/// D22 to D24: lines, polygons and the rotated texture.
fn shapes(class_def: Class) -> Class {
	class_def
		.method("DrawLine", &texture_and(9), "void", |c| {
			let place = place_of(c)?;
			let texture = texture_arg(c, 0);
			let ends = [(number(c, 1), number(c, 2)), (number(c, 3), number(c, 4))];
			push_quad(
				c,
				draw_line(&place, texture.as_deref(), ends, number(c, 5), tint_args(c, 6)),
			);
			nothing()
		})
		.method("DrawPolygon", &texture_and(12), "void", |c| {
			let place = place_of(c)?;
			let texture = texture_arg(c, 0);
			let points = [
				(number(c, 1), number(c, 2)),
				(number(c, 3), number(c, 4)),
				(number(c, 5), number(c, 6)),
				(number(c, 7), number(c, 8)),
			];
			push_quad(c, draw_polygon(&place, texture.as_deref(), points, tint_args(c, 9)));
			nothing()
		})
		.method("DrawTextureAngle", &texture_and(3), "void", |c| {
			let centre = (number(c, 1), number(c, 2));
			let angle = number(c, 3);
			with_texture(c, |place, texture| {
				draw_texture_angle(place, texture, centre, angle, Tint::white(1.0))
			})
		})
		.method("DrawTextureAngle", &texture_and(7), "void", |c| {
			let centre = (number(c, 1), number(c, 2));
			let (angle, tint) = (number(c, 3), tint_args(c, 4));
			with_texture(c, |place, texture| {
				draw_texture_angle(place, texture, centre, angle, tint)
			})
		})
}
