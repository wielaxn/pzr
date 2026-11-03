//! Spike for roadmap step 2.4: `hecs` on a zombie-sized workload, and the `pz-entities` facade sketch.
//!
//! Usage: `entity-store-spike [bench [groups]|checks|all]`, for example `bench bg` (release build for numbers).

mod bench;
mod checks;
mod components;
mod facade;
mod harness;
mod workload;

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "all".to_owned());
    let only = args.next().unwrap_or_default();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!("hecs 0.11.2, rayon 1.12, logical cores {threads}, mode {mode}");
    if mode == "checks" || mode == "all" {
        checks::run_all();
    }
    if mode == "bench" || mode == "all" {
        bench::run_groups(&only);
    }
}
