//! The Lua class `zombie.ui.NewHealthPanel`: the window of the health tab (spec/ui/widgets-java.md V5). The element made here takes its place, size and
//! visibility like any element; the character it shows, the damage text and the drawing of the body are the HUD step's.

use std::rc::Rc;

use crate::support::client::element_members::with_element_members;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, DOUBLE};
use pz_lua::{ClassDef, ParamType, Return, Value};

pub const LONG_NAME: &str = "zombie.ui.NewHealthPanel";
const CLASS_NAME: &str = "NewHealthPanel";
/// The size of the panel the engine makes, whatever the position it is given (the stock's own, measured: spec/ui/widgets-java.md V5, `ui.javaw.health.001`,
/// and the probe `B_health_panel_gender`): 149 wide for a female character and 151 for a male one, 303 high for both.
const FEMALE_PANEL_WIDTH: f32 = 149.0;
const MALE_PANEL_WIDTH: f32 = 151.0;
const PANEL_HEIGHT: f32 = 303.0;
/// Asks a character whether it is female, through the Lua API the shipped Lua uses.
const ASK_FEMALE: &str =
	"return function(character) return character:getDescriptor():isFemale() end";

/// The width of the panel made for the character given as argument `index`; a nil or unknown character gets the male width (not measured).
// pzr:dev D1236 a health panel made for a nil character is 151 wide and one that has its character set later keeps its width: neither case is measured
fn panel_width(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> f32 {
	if character_is_female(c, index) {
		FEMALE_PANEL_WIDTH
	} else {
		MALE_PANEL_WIDTH
	}
}

fn character_is_female(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> bool {
	let Some(character @ Value::Object(_)) = c.value(index) else {
		return false;
	};
	let asked =
		c.lua().eval(ASK_FEMALE, "=pzr-health-panel").ok().and_then(|made| made.into_iter().next());
	let Some(Value::Function(ask)) = asked else {
		return false;
	};
	matches!(
		ask.call(&[character]).ok().and_then(|answer| answer.into_iter().next()),
		Some(Value::Bool(true))
	)
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[DOUBLE, DOUBLE, ParamType::Object], |c| {
		let width = panel_width(c, 2);
		let id = c.state.tree.borrow_mut().create(CLASS_NAME, None);
		if let Some(element) = c.state.tree.borrow_mut().get_mut(id) {
			element.x = c.float(0) as f32;
			element.y = c.float(1) as f32;
			element.width = width;
			element.height = PANEL_HEIGHT;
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
	STEPS.iter().find(|(above, _)| health > *above).map_or("IGUI_health_Deceased", |(_, key)| key)
}
