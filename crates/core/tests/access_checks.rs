//! The two checks that catch access a system did not declare: an optional resource that turns up after the system was registered, and (in a
//! debug build) a resource lock that is held by something the plan did not account for.

use pz_entities::{App, PlanError, Plugin, PluginCtx, PluginKey, Res, ResMut, StageId, deps};

const STAGE: StageId = StageId(0);

struct Seen(u32);

struct Settings(u32);

fn read_settings(
	settings: Option<Res<Settings>>,
	mut seen: ResMut<Seen>,
) {
	seen.0 = settings.map_or(0, |s| s.0);
}

/// Reads `Settings` when the app has it at the time it is built.
struct Reader;

impl Plugin for Reader {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(STAGE, read_settings);
	}
}

/// Inserts `Settings` while it is built.
struct Provider;

impl Plugin for Provider {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Settings(7));
	}
}

/// A reader that is built after the provider, because it depends on it.
struct LaterReader;

impl Plugin for LaterReader {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![Provider]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		Reader.build(ctx);
	}
}

#[test]
fn an_optional_resource_inserted_by_a_later_plugin_is_a_plan_error() {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Seen(0));
	app.add_plugin(Reader);
	app.add_plugin(Provider);
	// `Reader` and `Provider` have no dependency between them, so `Reader` is built first and misses `Settings`.
	match app.finish() {
		Err(PlanError::OptionalResourceInsertedLater {
			system,
			..
		}) => assert!(system.ends_with("read_settings"), "{system}"),
		Err(other) => panic!("another error: {other}"),
		Ok(_) => panic!("the system would never have seen Settings, and the app was accepted"),
	}
}

#[test]
fn an_optional_resource_that_is_there_when_the_system_is_registered_is_read() {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Seen(0));
	app.add_plugin(Provider);
	app.add_plugin(LaterReader);
	let mut runner = app.finish().expect("the reader is built after the provider");
	runner.tick();
	assert_eq!(runner.resources.read::<Seen>().expect("seen").0, 7);
}

#[test]
fn an_optional_resource_that_is_never_inserted_is_fine() {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Seen(5));
	app.add_plugin(Reader);
	let mut runner = app.finish().expect("no provider: the resource stays missing");
	runner.tick();
	assert_eq!(runner.resources.read::<Seen>().expect("seen").0, 0);
}

#[test]
fn an_optional_resource_inserted_after_finish_is_never_seen_by_a_system_registered_without_it() {
	// Not an error the app can report (the app is finished): a program that binds a socket or opens a device after `finish` and hands it to
	// the app as a resource must insert it before `finish`, or have a system that takes it from a resource that is already there.
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Seen(5));
	app.add_plugin(Reader);
	let mut runner = app.finish().expect("plan");
	runner.resources.insert(Settings(7));
	runner.tick();
	assert_eq!(
		runner.resources.read::<Seen>().expect("seen").0,
		0,
		"the system saw a resource inserted after it was registered"
	);
}

/// Takes `Seen` for writing and never lets go, as an undeclared holder of the resource would.
#[cfg(debug_assertions)]
struct Hoarder;

#[cfg(debug_assertions)]
impl Plugin for Hoarder {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(STAGE, |mut seen: ResMut<Seen>| seen.0 += 1).named("write_seen").run_if(
			|resources| {
				std::mem::forget(resources.write::<Seen>());
				true
			},
		);
	}
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "locked by another system")]
fn a_system_that_finds_its_resource_locked_by_someone_else_panics_in_a_debug_build() {
	let mut app = App::new(&[STAGE]);
	app.resources.insert(Seen(0));
	app.add_plugin(Hoarder);
	app.finish().expect("plan").tick();
}
