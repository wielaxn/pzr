//! The boundary steps that carry Rust events to Lua, on the scheduler: events posted in a tick reach the handlers the same tick, in
//! the order posted, a failing handler is reported and does not stop the others, and a thread without a Lua host reports the loss.

use pz_entities::{App, Runner};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::{
	EventArgument, HostApi, HostRole, LuaEvent, LuaEventErrors, LuaEvents, LuaPlugin, SurfaceList,
	clear_registry, install_registry, install_surface_with,
};
use pz_stages::SimStage;

/// A VM with the event registry installed and the registry handed to this thread's delivery steps.
fn booted_lua() -> Lua {
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let host = HostApi::new(HostRole::DedicatedServer);
	install_surface_with(&lua, &SurfaceList::default(), &host.classes())
		.expect("the classes install");
	host.install_globals(&lua).expect("the globals install");
	let registry = host.event_registry().expect("the registry is installed");
	registry.add_event("OnTick").expect("the event is made");
	install_registry(registry);
	lua
}

fn runner_with_lua() -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(LuaPlugin::new());
	app.finish().expect("the Lua plugin plans")
}

fn post(
	runner: &Runner,
	event: LuaEvent,
) {
	runner.resources.write::<LuaEvents>().expect("the mailbox").post(event);
}

fn text_global(
	lua: &Lua,
	name: &str,
) -> String {
	lua.eval(&format!("return {name}"), "=read")
		.expect("the global reads")
		.first()
		.and_then(Value::as_text)
		.unwrap_or_default()
}

#[test]
fn posted_events_reach_their_handlers_in_the_order_posted() {
	let lua = booted_lua();
	lua.exec("seen = ''; Events.OnTick.Add(function(n) seen = seen .. n .. ',' end)", "=setup")
		.unwrap();
	let mut runner = runner_with_lua();
	for number in 1..=3 {
		post(&runner, LuaEvent::named("OnTick").with(EventArgument::Number(f64::from(number))));
	}
	runner.tick();
	assert_eq!(text_global(&lua, "seen"), "1,2,3,");
	assert!(runner.resources.read::<LuaEvents>().unwrap().is_empty());
	clear_registry();
}

#[test]
fn a_failing_handler_is_reported_and_the_next_one_still_runs() {
	let lua = booted_lua();
	lua.exec("ran = 'no'; Events.OnTick.Add(function() error('boom') end); Events.OnTick.Add(function() ran = 'yes' end)", "=setup").unwrap();
	let mut runner = runner_with_lua();
	post(&runner, LuaEvent::named("OnTick"));
	runner.tick();
	assert_eq!(text_global(&lua, "ran"), "yes");
	let errors = runner.resources.write::<LuaEventErrors>().unwrap().take();
	assert_eq!(errors.len(), 1);
	assert!(errors[0].starts_with("OnTick: "), "{errors:?}");
	clear_registry();
}

#[test]
fn an_event_with_no_host_on_the_thread_is_reported() {
	clear_registry();
	let mut runner = runner_with_lua();
	post(&runner, LuaEvent::named("OnTick"));
	runner.tick();
	let errors = runner.resources.write::<LuaEventErrors>().unwrap().take();
	assert_eq!(errors, vec!["OnTick: no Lua host on this thread".to_owned()]);
}

#[test]
fn the_delivery_steps_sit_at_the_start_and_the_end_of_the_tick() {
	let runner = runner_with_lua();
	let first = runner.order(SimStage::Clock);
	let last = runner.order(SimStage::Audio);
	assert_eq!(first, vec!["lua::deliver_lua_events_at_tick_start"]);
	assert_eq!(last, vec!["lua::deliver_lua_events_at_tick_end"]);
}
