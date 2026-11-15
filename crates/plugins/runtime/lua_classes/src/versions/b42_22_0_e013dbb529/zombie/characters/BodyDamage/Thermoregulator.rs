//! The Lua class `zombie.characters.BodyDamage.Thermoregulator`: the body's temperature simulation that the character window's temperature tab reads. The
//! simulation is not built (spec/sim body temperature), so the object answers the numbers of a body at rest in mild air that the stock's own answered
//! (tests/oracle/ui/probes/W_wear_ui.lua, run `wearui`: a character indoors at 22 degrees).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::classes::zombie::characters::body_damage::thermal_node::node_object;
use crate::support::builder::ClassBuilder;
use crate::support::host::fail;
use crate::support::params::class;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.Thermoregulator";
pub const CLASS_NAME: &str = "Thermoregulator";

// pzr:dev D623 the thermoregulator answers the numbers of a body at rest in air of 22 degrees whatever the weather, the clothes and the work: the temperature rules are not built
/// (getter, answer): the stock's values at rest, the core at its set point.
const AT_REST: [(&str, f64); 38] = [
	("getBodyFluids", 0.9989553689956665),
	("getBodyHeatDelta", -0.06537780910730362),
	("getBodyHeatMultiplier", 2.0000696531496942E-4),
	("getCatchAColdDelta", 1.3433798812911846E-5),
	("getCombatModifier", 1.0),
	("getCoreCelcius", 36.918277740478516),
	("getCoreHeatContractMultiplier", 4.0001393062993884E-4),
	("getCoreHeatDelta", -1.5393912326544523E-4),
	("getCoreHeatExpandMultiplier", 4.000139233539812E-5),
	("getCoreRateOfChange", 0.02071380615234375),
	("getCoreTemperature", 36.918277740478516),
	("getCoreTemperatureUI", 0.49759641289711),
	("getDbg_primTotal", -0.0875670313835144),
	("getDbg_secTotal", -7.781678577885032E-4),
	("getDbg_totalHeat", -0.7696688175201416),
	("getDbg_totalHeatRaw", -2.27095103263855),
	("getDefaultMultiplier", 0.8000278472900391),
	("getEnergy", 0.9994819760322571),
	("getEnergyMultiplier", 1.0003834598068337),
	("getExternalAirTemperature", 22.0),
	("getFatigueMultiplier", 1.0019174503622708),
	("getFluidsMultiplier", 1.0),
	("getHeatGeneration", 1.5012822151184082),
	("getHeatGenerationUI", 0.5000728368759155),
	("getMetabolicRate", 1.5019034147262573),
	("getMetabolicRateDecMultiplier", 3.20011138683185E-4),
	("getMetabolicRateIncMultiplier", 8.000278612598777E-4),
	("getMetabolicRateReal", 1.5012822151184082),
	("getMetabolicTarget", -1.0),
	("getMovementModifier", 1.0),
	("getNodeSize", 17.0),
	("getSetPoint", 37.0),
	("getSimulationMultiplier", 1.0),
	("getSkinCelciusMultiplier", 0.0020000694785267115),
	("getTemperatureAir", 22.0),
	("getTemperatureAirAndWind", 22.0),
	("getThermalDamage", 0.0),
	("getTimedActionTimeModifier", 1.0000004768371582),
];

pub fn build(host: &Rc<Host>) -> ClassDef {
	AT_REST
		.into_iter()
		.fold(ClassBuilder::new(host, CLASS_NAME, LONG_NAME), |b, (name, value)| {
			b.method(name, &[], "double", move |_| Ok(Return::Double(value)))
		})
		.method("getNodeForType", &[class("BodyPartType")], "ThermalNode", |c| {
			let part = c.enum_value_arg(0)?.body_part().ok_or_else(|| fail("not a BodyPartType"))?;
			Ok(node_object(part))
		})
		.build()
}
