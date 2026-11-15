//! The Lua class `zombie.ui.NewHealthPanel`: the window of the health tab (spec/ui/widgets-java.md V5). The element made here takes its place, size and
//! visibility like any element; the character it shows, the damage text and the drawing of the body are the HUD step's.

use std::rc::Rc;

use crate::support::client::element_members::with_element_members;
use crate::support::client::state_class::{StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, DOUBLE};
use pz_lua::{ClassDef, ParamType, Return};

pub const LONG_NAME: &str = "zombie.ui.NewHealthPanel";
const CLASS_NAME: &str = "NewHealthPanel";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[DOUBLE, DOUBLE, ParamType::Object], |c| {
		let id = c.state.tree.borrow_mut().create(CLASS_NAME, None);
		if let Some(element) = c.state.tree.borrow_mut().get_mut(id) {
			element.x = c.float(0) as f32;
			element.y = c.float(1) as f32;
			element.visible = false;
		}
		Ok(object(CLASS_NAME, u64::from(id.0)))
	})
	.method("SetCharacter", &[ParamType::Object], "void", |_| nothing())
	.method("setMovable", &[BOOLEAN], "void", |_| nothing())
	// pzr:dev D295 the damage text is the one of the overall health, which reads 100 until the injury rules exist, so it reads "OK"
	.method("getDamageStatusString", &[], "String", |c| {
		let key = damage_text_key(FULL_HEALTH);
		let text = c.state.texts.borrow().get_text_or_null(key, &[]);
		Ok(Return::Text(text.unwrap_or_else(|| key.to_owned())))
	})
	.build()
}

/// The overall health the damage text is chosen for (the body does not lose health yet: D295).
const FULL_HEALTH: f32 = 100.0;

/// The text key of the damage a character with overall health `health` has (spec/ui/widgets-java.md V5; the keys are spelled so, `Crital` included).
fn damage_text_key(health: f32) -> &'static str {
	const STEPS: [(f32, &str); 9] = [
		(90.0, "IGUI_health_Slight_damage"),
		(80.0, "IGUI_health_Very_Minor_damage"),
		(70.0, "IGUI_health_Minor_damage"),
		(60.0, "IGUI_health_Moderate_damage"),
		(50.0, "IGUI_health_Severe_damage"),
		(40.0, "IGUI_health_Very_Severe_damage"),
		(20.0, "IGUI_health_Crital_damage"),
		(10.0, "IGUI_health_Highly_Crital_damage"),
		(0.0, "IGUI_health_Terminal_damage"),
	];
	if health >= 100.0 {
		return "IGUI_health_ok";
	}
	STEPS
		.iter()
		.find(|(above, _)| health > *above)
		.map_or("IGUI_health_Deceased", |(_, key)| key)
}
