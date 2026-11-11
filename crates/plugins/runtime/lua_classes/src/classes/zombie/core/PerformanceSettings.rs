//! The Lua class `zombie.core.PerformanceSettings`: the frame rate lock and the quality numbers the options screen shows and the interface reads
//! (spec/ui/scaling.md S15, spec/ui/windows-and-widgets.md W21). The options file feeds them with the options step.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT};

pub const LONG_NAME: &str = "zombie.core.PerformanceSettings";
pub const CLASS_NAME: &str = "PerformanceSettings";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getFramerate", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.frame_rate.get())))
		})
		.method("setFramerate", &[INT], "void", |c| {
			c.state.performance.frame_rate.set(c.int(0) as i32);
			nothing()
		})
		.method("isFramerateUncapped", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.performance.uncapped.get()))
		})
		.method("setFramerateUncapped", &[BOOLEAN], "void", |c| {
			c.state.performance.uncapped.set(c.bool(0));
			nothing()
		})
		// the interface is drawn directly at the menu, so the number is the frame rate lock (S15)
		.method("getUIRenderFPS", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.frame_rate.get())))
		})
		.method("getFogQuality", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.fog_quality.get())))
		})
		.method("setFogQuality", &[INT], "void", |c| {
			c.state.performance.set_fog_quality(c.int(0) as i32);
			nothing()
		})
		.method("getViewConeOpacity", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.view_cone_opacity.get())))
		})
		.method("setViewConeOpacity", &[INT], "void", |c| {
			c.state.performance.set_view_cone_opacity(c.int(0) as i32);
			nothing()
		})
		.method("getPuddlesQuality", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.puddles_quality.get())))
		})
		.method("setPuddlesQuality", &[INT], "void", |c| {
			c.state.performance.set_puddles_quality(c.int(0) as i32);
			nothing()
		})
		.method("getWaterQuality", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.water_quality.get())))
		})
		.method("setWaterQuality", &[INT], "void", |c| {
			c.state.performance.water_quality.set(c.int(0) as i32);
			nothing()
		})
		.method("getLightingFPS", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.performance.lighting_fps.get())))
		})
		.method("setLightingFPS", &[INT], "void", |c| {
			c.state.performance.set_lighting_fps(c.int(0) as i32);
			nothing()
		})
		.build()
}
