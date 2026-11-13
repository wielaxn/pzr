# pz-entities

> **Note**: This is a port of a part of my own game engine, the full engine will probably be released sometime 2027 or 2028, depends on my schedule
> That engine wasn't made for rust, the thing ported from it is the scheduler architecture, anyone is free to incorporate their own versions of it :)
> It also isn't as optimized as it could be, so the performance could be a lot better in a lot of scenarios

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

## Benchmarks

The scheduler is benchmarked, nothing else (the store is `hecs`'s). Three targets in `benches/`, results and reading in
[`docs/performance/ecs-benchmarks.md`](../../docs/performance/ecs-benchmarks.md):

```text
cargo bench -p pz-entities --manifest-path crates/Cargo.toml                       # all three, about 4 minutes
cargo bench -p pz-entities --manifest-path crates/Cargo.toml -- --quick            # the same with small budgets (about 30 s with the build)
cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench scheduler     # the plan's gates, printed PASS or FAIL
cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench vs_bevy       # against the scheduler of `bevy_ecs`
```

`tick` is the earlier row set (one median per case), `scheduler` the grid of the plan with p50, p99 and p99.9 and the gates, `vs_bevy`
the same schedules run by `bevy_ecs` (a development dependency only). Run them when the machine is quiet and note the load average
that each group prints.
