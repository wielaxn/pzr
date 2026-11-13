//! Chains of single-purpose systems that hand a value to the next: the price of a system in a chain, fused and not, on the pool and on the
//! serial fast path, against the same work as one merged system (docs/design/ecs.md 11.5), and a dead chain, where every system is
//! skipped because its input is empty.

use pz_entities::{
	Access, App, ClosureSystem, In, Out, Plugin, PluginCtx, Runner, StageId, SystemIo,
};

use crate::setups::{POOL_1, POOL_8, SERIAL, Setup, apply};
use crate::stats::{
	Gates, Summary, Work, group_header, measure, quick, row, spin_iterations_per_microsecond,
};
use crate::synthetic::spin;

const LINKS: [u32; 4] = [1, 4, 16, 64];
const LINKS_QUICK: [u32; 2] = [4, 64];
const WORK: [Work; 2] = [Work::Empty, Work::Micros(1)];
/// A fused system costs at most this much more than the same step inside one merged function (nanoseconds).
const FUSED_SYSTEM_LIMIT_NS: f64 = 50.0;
/// A chain of this many systems that are all skipped costs at most this much (nanoseconds).
const DEAD_CHAIN_SYSTEMS: usize = 11;
const DEAD_CHAIN_LIMIT_NS: f64 = 500.0;

/// `chains` independent chains of `links` systems, each handing a value to the next through a channel of its own; or the same work as one
/// system per chain.
struct ChainPlugin {
	chains: u32,
	links: u32,
	iterations: u64,
	merged: bool,
}

impl Plugin for ChainPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for chain in 0..self.chains {
			if self.merged {
				self.add_merged(ctx, chain);
			} else {
				self.add_links(ctx, chain);
			}
		}
	}
}

impl ChainPlugin {
	fn add_merged(
		&self,
		ctx: &mut PluginCtx<'_>,
		chain: u32,
	) {
		let (iterations, links) = (self.iterations, self.links);
		let mut access = Access::default();
		access.write_channel(chain * self.links);
		let system = ClosureSystem {
			name: format!("merged{chain}"),
			access,
			io: SystemIo::default(),
			body: Box::new(move |_| (0..links).for_each(|_| spin(iterations))),
		};
		ctx.add_boxed(StageId(0), Box::new(system));
	}

	fn add_links(
		&self,
		ctx: &mut PluginCtx<'_>,
		chain: u32,
	) {
		let iterations = self.iterations;
		for link in 0..self.links {
			let channel = chain * self.links + link;
			let mut access = Access::default();
			let mut io = SystemIo::default();
			access.write_channel(channel);
			io.produces.push(channel);
			if link > 0 {
				access.read_channel(channel - 1);
				io.consumes.push(channel - 1);
			}
			let system = ClosureSystem {
				name: format!("chain{chain}.link{link}"),
				access,
				io,
				body: Box::new(move |_| spin(iterations)),
			};
			ctx.add_boxed(StageId(0), Box::new(system));
		}
	}
}

pub fn chain_runner(
	chains: u32,
	links: u32,
	iterations: u64,
	merged: bool,
) -> Runner {
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(ChainPlugin {
		chains,
		links,
		iterations,
		merged,
	});
	app.finish().expect("the plan is valid")
}

fn chain_row(
	label: &str,
	links: u32,
	iterations: u64,
	merged: bool,
	setup: Setup,
	fuse: bool,
) -> Summary {
	let mut runner = chain_runner(1, links, iterations, merged);
	runner.set_fusion(fuse);
	apply(&mut runner, setup);
	let summary = measure(|| runner.tick(), None);
	row(label, &summary);
	summary
}

/// The value handed on at link `N` of the dead chain: a type of its own, since one type has one producer.
struct Link<const N: usize>;

fn dead_first(mut out: Out<Vec<Link<0>>>) {
	out.clear();
}

fn dead_link<const FROM: usize, const TO: usize>(
	input: In<Vec<Link<FROM>>>,
	mut out: Out<Vec<Link<TO>>>,
) {
	out.extend(input.iter().map(|_| Link::<TO>));
}

struct DeadChainPlugin;

impl Plugin for DeadChainPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		macro_rules! skipping {
			($(($from:literal, $to:literal)),+) => {
				$( ctx.add_system(StageId(0), dead_link::<$from, $to>).named(concat!("dead_link", $to)).skip_if_empty(); )+
			};
		}
		ctx.add_system(StageId(0), dead_first);
		skipping!((0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 10));
	}
}

pub fn run(gates: &mut Gates) {
	let per_microsecond = spin_iterations_per_microsecond();
	group_header(
		"Chains of systems with handoffs: fused, split, serial, against one merged system",
	);
	let links: &[u32] = if quick() {
		&LINKS_QUICK
	} else {
		&LINKS
	};
	let mut fused_overhead_ns = f64::NAN;
	for &w in &WORK {
		let iterations = w.iterations(per_microsecond);
		for &n in links {
			let tag = format!("{n} systems x {} per system", w.label());
			let merged = chain_row(
				&format!("{tag}: merged into one system, serial"),
				n,
				iterations,
				true,
				SERIAL,
				true,
			);
			let serial = chain_row(
				&format!("{tag}: chain, serial fast path"),
				n,
				iterations,
				false,
				SERIAL,
				true,
			);
			let merged_pool = chain_row(
				&format!("{tag}: merged into one system, pool 1 thread"),
				n,
				iterations,
				true,
				POOL_1,
				true,
			);
			let fused = chain_row(
				&format!("{tag}: chain, pool 1 thread, fused into one task"),
				n,
				iterations,
				false,
				POOL_1,
				true,
			);
			chain_row(
				&format!("{tag}: chain, pool 1 thread, every system its own task"),
				n,
				iterations,
				false,
				POOL_1,
				false,
			);
			chain_row(
				&format!("{tag}: chain, pool 8 threads, fused"),
				n,
				iterations,
				false,
				POOL_8,
				true,
			);
			if w == Work::Empty && n == 64 {
				let serial_per_system = (serial.p50 - merged.p50) / f64::from(n);
				let fused_per_system = (fused.p50 - merged_pool.p50) / f64::from(n);
				fused_overhead_ns = serial_per_system.max(fused_per_system);
			}
		}
	}
	gates.at_most_ns("a system of a fused chain over the same step in one merged function (64 empty systems; the larger of the serial path and the 1-thread pool)", fused_overhead_ns, FUSED_SYSTEM_LIMIT_NS);
	dead_chain(gates);
}

fn dead_chain(gates: &mut Gates) {
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(DeadChainPlugin);
	let mut runner = app.finish().expect("the plan is valid");
	let summary = measure(|| runner.tick(), None);
	row(
		&format!(
			"dead chain of {DEAD_CHAIN_SYSTEMS} systems (first produces nothing, the rest skip), serial"
		),
		&summary,
	);
	gates.at_most_ns(
		&format!("a dead chain of {DEAD_CHAIN_SYSTEMS} systems"),
		summary.p50,
		DEAD_CHAIN_LIMIT_NS,
	);
}
