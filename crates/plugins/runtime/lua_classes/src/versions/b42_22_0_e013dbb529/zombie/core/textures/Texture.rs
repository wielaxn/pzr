//! The Lua class `zombie.core.textures.Texture`: one picture of the interface, with its size. spec/ui/textures.md: the object stands for a
//! sub-texture of a pack page or a picture file; its size is the trimmed picture, the original size the frame it was cut from.
//! The pixels and the drawing belong to the drawing step.

use std::rc::Rc;

use pz_assets::{ResolvedTexture, TextureRegion};
use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.textures.Texture";
pub const CLASS_NAME: &str = "Texture";
/// The engine's own white texture (spec/ui/textures.md X17).
const WHITE_TEXTURE: &str = "white";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn size_of(c: &Cx<'_, '_, ClientState>) -> Result<pz_assets::TextureSize, Exception> {
	c.state
		.textures
		.borrow()
		.size(c.this_raw()? as usize)
		.ok_or_else(|| Exception("the texture is not part of this client".to_string()))
}

fn texture_of(c: &Cx<'_, '_, ClientState>) -> Result<Rc<ResolvedTexture>, Exception> {
	c.state
		.textures
		.borrow()
		.texture(c.this_raw()? as usize)
		.ok_or_else(|| Exception("the texture is not part of this client".to_string()))
}

/// The size of the image a texture lies in, padded up to powers of two (X11): the numbers its coordinates are fractions of.
fn padded_page(c: &Cx<'_, '_, ClientState>) -> Result<(u32, u32, TextureRegion), Exception> {
	let texture = texture_of(c)?;
	let textures = c.state.textures.borrow().install_textures();
	let (width, height) = textures
		.picture_dimensions(texture.region.picture)
		.ok_or_else(|| Exception("the picture of the texture cannot be read".to_string()))?;
	Ok((width.next_power_of_two(), height.next_power_of_two(), texture.region))
}

/// A texture coordinate: the position in the padded image as a fraction.
fn coordinate(
	c: &Cx<'_, '_, ClientState>,
	pick: fn(&TextureRegion, u32, u32) -> f32,
) -> Result<Return, Exception> {
	let (width, height, region) = padded_page(c)?;
	Ok(Return::Float(pick(&region, width, height)))
}

/// The texture object for a name, or nil (spec/ui/textures.md X1).
fn lookup(
	state: &ClientState,
	name: &str,
) -> Return {
	match state.textures.borrow_mut().object_for(name) {
		Some(object) => object_return(object),
		None => Return::Null,
	}
}

fn object_return(object: usize) -> Return {
	crate::support::client::state_class::object(CLASS_NAME, object as u64)
}

/// The ending of the name of the icon picture of a texture.
const ICON_ENDING: &str = "_Icon";

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getWidth", &[], "int", |c| Ok(Return::Int(i64::from(size_of(c)?.width))))
		.method("getHeight", &[], "int", |c| Ok(Return::Int(i64::from(size_of(c)?.height))))
		.method("getWidthOrig", &[], "int", |c| Ok(Return::Int(i64::from(size_of(c)?.frame_width))))
		.method("getHeightOrig", &[], "int", |c| {
			Ok(Return::Int(i64::from(size_of(c)?.frame_height)))
		})
		.method("getOffsetX", &[], "int", |c| Ok(Return::Int(i64::from(size_of(c)?.offset_x))))
		.method("getOffsetY", &[], "int", |c| Ok(Return::Int(i64::from(size_of(c)?.offset_y))))
		.method("getRealWidth", &[], "int", |_| Ok(Return::Int(0)))
		.method("getRealHeight", &[], "int", |_| Ok(Return::Int(0)))
		.method("getName", &[], "String", |c| {
			let texture = texture_of(c)?;
			let textures = c.state.textures.borrow().install_textures();
			Ok(Return::Text(textures.name_of(&texture)))
		})
		// the texture of the same name with `_Icon` (measured: tests/oracle/ui/probes/W_wear_ui.lua, `Item_Hammer` gives `Item_Hammer_Icon` of the same size); the texture itself when the install has no such one
		.method("splitIcon", &[], "Texture", |c| {
			let texture = texture_of(c)?;
			let textures = c.state.textures.borrow().install_textures();
			let name = format!("{}{ICON_ENDING}", textures.name_of(&texture));
			let split = c.state.textures.borrow_mut().object_for(&name);
			Ok(object_return(split.unwrap_or(c.this_raw()? as usize)))
		})
		// A picture file is read when first drawn; the pack pages and the engine's textures are there from the start (X12).
		.method("isReady", &[], "boolean", |c| {
			Ok(Return::Bool(texture_of(c)?.key.starts_with("pack:")))
		})
		.method("isSolid", &[], "boolean", |c| {
			let solid = c.state.textures.borrow_mut().is_solid(c.this_raw()? as usize);
			Ok(Return::Bool(solid))
		})
		.method("getUseAlphaChannel", &[], "boolean", |c| {
			let solid = c.state.textures.borrow_mut().is_solid(c.this_raw()? as usize);
			Ok(Return::Bool(!solid))
		})
		.method("getWidthHW", &[], "int", |c| Ok(Return::Int(i64::from(padded_page(c)?.0))))
		.method("getHeightHW", &[], "int", |c| Ok(Return::Int(i64::from(padded_page(c)?.1))))
		.method("getXStart", &[], "float", |c| coordinate(c, |r, w, _| r.x as f32 / w as f32))
		.method("getXEnd", &[], "float", |c| {
			coordinate(c, |r, w, _| (r.x + r.width) as f32 / w as f32)
		})
		.method("getYStart", &[], "float", |c| coordinate(c, |r, _, h| r.y as f32 / h as f32))
		.method("getYEnd", &[], "float", |c| {
			coordinate(c, |r, _, h| (r.y + r.height) as f32 / h as f32)
		})
		.static_fn("getWhite", &[], CLASS_NAME, |c| Ok(lookup(c.state, WHITE_TEXTURE)))
		.static_fn("getSharedTexture", &[TEXT], CLASS_NAME, |c| {
			Ok(lookup(c.state, c.text(0).unwrap_or_default()))
		})
		.static_fn("getTexture", &[TEXT], CLASS_NAME, |c| {
			Ok(lookup(c.state, c.text(0).unwrap_or_default()))
		});
	class.build()
}
