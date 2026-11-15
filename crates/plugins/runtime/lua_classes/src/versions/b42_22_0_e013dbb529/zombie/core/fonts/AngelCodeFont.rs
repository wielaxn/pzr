//! The Lua class `zombie.core.fonts.AngelCodeFont`: one font of the font set, as `getFontFromEnum` hands it out. Its object names the font by
//! its place in the enumeration; the sizes are those of the loaded font (spec/ui/fonts-and-text.md F8, F20).

use std::rc::Rc;

use std::sync::Arc;

use pz_assets::LoadedFont;
use pz_lua::{ClassDef, Exception, Return};
use pz_ui::logic::draw::text_measure::{measure_height, measure_width};

use crate::classes::zombie::ui::text_manager::{
	FONT_CLASS, FONT_NAMES, font_of_object, is_sdf_font,
};
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.fonts.AngelCodeFont";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The loaded font the object stands for.
fn font_here(c: &Cx<'_, '_, ClientState>) -> Result<Arc<LoadedFont>, Exception> {
	font_of_object(c.state, c.this_raw()?)
		.ok_or_else(|| Exception("the font is not part of this client".to_string()))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, FONT_CLASS, LONG_NAME)
		.method("getLineHeight", &[], "int", |c| {
			Ok(Return::Int(i64::from(font_here(c)?.font.line_height())))
		})
		.method("getHeight", &[TEXT], "int", |c| {
			let font = font_here(c)?;
			Ok(Return::Int(i64::from(c.text(0).map_or(0, |text| measure_height(&font, text)))))
		})
		.method("getWidth", &[TEXT], "int", |c| {
			let font = font_here(c)?;
			Ok(Return::Int(i64::from(c.text(0).map_or(0, |text| measure_width(&font, text)))))
		})
		.method("isSdf", &[], "boolean", |c| {
			let place = c.this_raw()? as usize;
			Ok(Return::Bool(FONT_NAMES.get(place).is_some_and(|name| is_sdf_font(name))))
		})
		.build()
}
