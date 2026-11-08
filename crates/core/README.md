# pz-entities

The scheduler: plugins add systems to stages (values of a small `Copy` type), a system is a plain function whose
parameters say what it reads and writes, and the planner orders the systems from those declarations. The world is
a plain `hecs::World`; there is no world type, event system or state machine of our own. `API.md` lists the whole
public surface.

A plugin is a type, its dependencies are types, a stage is a value and an ordering set is a marker type, so a
misspelt name does not compile. A system is named after its
function and shown with its plugin in front (`movement::fall`).

```rust
use pz_entities::{App, Plugin, PluginCtx, Query, Res, ResMut, Stage, deps};

#[derive(Clone, Copy, Debug)]
enum Phase {
	Update,
}

impl Stage for Phase {
	fn index(self) -> usize {
		self as usize
	}
}

struct Position(f32);
struct Velocity(f32);
struct Steps(u32);

struct MovementPlugin;

impl Plugin for MovementPlugin {
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.resources.insert(Steps(0));
		ctx.world.spawn((Position(0.0), Velocity(2.0)));
		ctx.add_system(Phase::Update, fall);
		ctx.add_system(Phase::Update, count_steps);
	}
}

fn fall(mut movers: Query<(&mut Position, &Velocity)>) {
	for (position, velocity) in movers.iter() {
		position.0 += velocity.0;
	}
}

fn count_steps(mut steps: ResMut<Steps>) {
	steps.0 += 1;
}

struct ReportPlugin;

impl Plugin for ReportPlugin {
	fn dependencies(&self) -> Vec<pz_entities::PluginKey> {
		deps![MovementPlugin]
	}

	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.add_system(Phase::Update, report);
	}
}

fn report(steps: Res<Steps>) {
	assert!(steps.0 <= 3);
}

let mut app = App::new(&[Phase::Update]);
app.add_plugin(ReportPlugin).add_plugin(MovementPlugin);
let mut runner = app.finish().expect("the plan is valid");
for _ in 0..3 {
	runner.tick();
}
assert_eq!(runner.order(Phase::Update), ["movement::fall", "movement::count_steps", "report::report"]);
```
