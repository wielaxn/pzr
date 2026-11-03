//! The timed benchmarks (roadmap step 2.4, items a to g).

use std::hint::black_box;

use hecs::{ChangeTracker, Entity, PreparedQuery};
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use crate::components::*;
use crate::facade::{Bundle, Commands, DirtySet, Entities, EntityId, Satisfies, With};
use crate::harness::{Table, measure, measure_cold};
use crate::workload::{Built, Rng, Spec, build, integrate, random_zombie, think};

const DT: f32 = 0.1;
const RUNS: usize = 15;

type Mover = (&'static mut Position, &'static Velocity);
type Thinker = With<
    (
        &'static mut Position,
        &'static mut Velocity,
        &'static mut Health,
        &'static mut ZombieState,
    ),
    &'static Zombie,
>;
type TagState = With<
    (
        Entity,
        Satisfies<&'static Crawling>,
        Satisfies<&'static Stunned>,
        Satisfies<&'static OnFire>,
        Satisfies<&'static Attacking>,
    ),
    &'static Zombie,
>;

fn pool(threads: usize) -> ThreadPool {
    ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("thread pool")
}

/// Deterministic selection: `Some(extra bits)` for about `per_mille / 1000` of entities each tick.
fn pick(bits: u64, tick: u32, per_mille: u64) -> Option<u64> {
    let mut h = bits ^ (u64::from(tick) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h % 1000 < per_mille).then_some(h >> 16)
}

/// Runs every benchmark group.
pub fn run_groups(only: &str) {
    let start = std::time::Instant::now();
    let groups: [(&str, fn()); 9] = [
        ("a", sequential),
        ("b", parallel),
        ("h", parallel_cold),
        ("i", parallel_batch_sweep),
        ("c", tag_churn),
        ("d", spawn_churn),
        ("e", random_access),
        ("f", handle_round_trip),
        ("g", dirty_tracking),
    ];
    for (name, group) in groups {
        if !only.is_empty() && !only.contains(name) {
            continue;
        }
        group();
        println!(
            "\n(group {name} finished at +{:.0} s)",
            start.elapsed().as_secs_f64()
        );
    }
}

fn sequential() {
    let t = Table::new("(a) sequential iteration, per tick", "us", 1e3);
    for (label, spec, ticks) in [
        (
            "5k zombies + 300 others, no tags",
            Spec::standard(false),
            400,
        ),
        (
            "5k zombies + 300 others, tag combinations",
            Spec::standard(true),
            400,
        ),
        ("50k zombies + 300 others, no tags", Spec::large(), 200),
    ] {
        let n = spec.zombies;
        let arch = build(&spec, 1).entities.layouts();
        let setup = || build(&spec, 1).entities;
        let s = measure(RUNS, ticks, setup, |e, _| {
            for (p, v) in e.query_mut::<Mover>() {
                integrate(p, v, DT);
            }
        });
        t.row(
            &format!("light, query_mut, {label}"),
            s,
            &format!("{arch} layouts"),
        );
        let s = measure(RUNS, ticks, setup, |e, _| {
            let mut q = e.query::<Mover>();
            for (p, v) in q.iter() {
                integrate(p, v, DT);
            }
        });
        t.row(&format!("light, query (runtime borrow), {label}"), s, "");
        let s = measure(
            RUNS,
            ticks,
            || (setup(), PreparedQuery::<Mover>::new()),
            |(e, q), _| {
                for (p, v) in q.query_mut(e.raw_mut()) {
                    integrate(p, v, DT);
                }
            },
        );
        t.row(&format!("light, PreparedQuery, {label}"), s, "");
        let s = measure(RUNS, ticks / 4, setup, |e, _| {
            for (p, v, h, st) in e.query_mut::<Thinker>() {
                think(p, v, h, st, DT);
            }
        });
        t.row(
            &format!("heavy think, query_mut, {label}"),
            s,
            &format!("{:.0} ns per zombie", s.median / f64::from(n)),
        );
    }
    // Reference: the same light kernel over two plain vectors.
    let n = 5_300;
    let s = measure(
        RUNS,
        400,
        || {
            (
                vec![Position::default(); n],
                vec![Velocity { x: 1.0, y: 1.0 }; n],
            )
        },
        |(p, v), _| {
            for (p, v) in p.iter_mut().zip(v.iter()) {
                integrate(p, v, DT);
            }
        },
    );
    t.row("reference: light over two Vecs, 5.3k", s, "no ECS");
}

/// Parallel phase run once per `gap`, as the 10 Hz server would: worker threads are asleep when it starts.
fn cold_ticks(t: &Table) {
    let all = std::thread::available_parallelism().map_or(1, |n| n.get());
    let spec = Spec::standard(false);
    for heavy in [false, true] {
        let kernel = if heavy { "heavy" } else { "light" };
        let s = measure_cold(
            || build(&spec, 1).entities,
            |e| {
                if heavy {
                    for (p, v, h, st) in e.query_mut::<Thinker>() {
                        think(p, v, h, st, DT);
                    }
                } else {
                    for (p, v) in e.query_mut::<Mover>() {
                        integrate(p, v, DT);
                    }
                }
            },
        );
        t.row(
            &format!("{kernel} 5k, one tick every 20 ms: sequential"),
            s,
            "cold",
        );
        for n in [4, 8, all] {
            let pl = pool(n);
            let s = measure_cold(
                || build(&spec, 1).entities,
                |e| {
                    if heavy {
                        par_heavy(e, &pl, 256);
                    } else {
                        par_light(e, &pl, 256);
                    }
                },
            );
            t.row(
                &format!("{kernel} 5k, one tick every 20 ms: {n} threads, batch 256"),
                s,
                "cold",
            );
        }
    }
}

fn par_light(e: &Entities, pool: &ThreadPool, batch: u32) {
    let mut q = e.query::<Mover>();
    let batches: Vec<_> = q.iter_batched(batch).collect();
    pool.install(|| {
        batches.into_par_iter().for_each(|b| {
            for (p, v) in b {
                integrate(p, v, DT);
            }
        });
    });
}

fn par_heavy(e: &Entities, pool: &ThreadPool, batch: u32) {
    let mut q = e.query::<Thinker>();
    let batches: Vec<_> = q.iter_batched(batch).collect();
    pool.install(|| {
        batches.into_par_iter().for_each(|b| {
            for (p, v, h, s) in b {
                think(p, v, h, s, DT);
            }
        });
    });
}

fn parallel() {
    let all = std::thread::available_parallelism().map_or(1, |n| n.get());
    let counts = [2, 4, 8, 16, all];
    let pools: Vec<_> = counts.iter().map(|&n| pool(n)).collect();
    let t = Table::new(
        "(b) parallel batched iteration (rayon), per tick",
        "us",
        1e3,
    );
    for (label, spec, ticks) in [
        ("5k, no tags", Spec::standard(false), 2000),
        ("5k, tag combinations", Spec::standard(true), 2000),
        ("50k, no tags", Spec::large(), 200),
    ] {
        let batch = if spec.zombies > 10_000 { 1024 } else { 256 };
        let setup = || build(&spec, 1).entities;
        for heavy in [false, true] {
            let kernel = if heavy { "heavy" } else { "light" };
            let ticks = if heavy { ticks / 4 } else { ticks };
            let s = measure(RUNS, ticks, setup, |e, _| {
                if heavy {
                    for (p, v, h, st) in e.query_mut::<Thinker>() {
                        think(p, v, h, st, DT);
                    }
                } else {
                    for (p, v) in e.query_mut::<Mover>() {
                        integrate(p, v, DT);
                    }
                }
            });
            t.row(&format!("{kernel} {label}: sequential"), s, "reference");
            for (n, pl) in counts.iter().zip(&pools) {
                let s = measure(RUNS, ticks, setup, |e, _| {
                    if heavy {
                        par_heavy(e, pl, batch);
                    } else {
                        par_light(e, pl, batch);
                    }
                });
                t.row(
                    &format!("{kernel} {label}: {n} threads, batch {batch}"),
                    s,
                    "",
                );
            }
        }
    }
}

fn parallel_cold() {
    let t = Table::new(
        "(b2) parallel phase started from cold worker threads",
        "us",
        1e3,
    );
    cold_ticks(&t);
}

fn parallel_batch_sweep() {
    let t = Table::new("(b3) batch size sweep, 8 threads", "us", 1e3);
    let pl = &pool(8);
    for (label, spec) in [("5k", Spec::standard(false)), ("50k", Spec::large())] {
        let setup = || build(&spec, 1).entities;
        for batch in [32, 128, 512, 2048, 8192] {
            let s = measure(RUNS, 50, setup, |e, _| par_heavy(e, pl, batch));
            t.row(
                &format!("heavy {label}: 8 threads, batch {batch}"),
                s,
                "batch sweep",
            );
        }
    }
}

struct Churn {
    built: Built,
    cmds: Commands,
    marks: Vec<(EntityId, u8, bool)>,
    rng: Rng,
}

fn churn_state(spec: &Spec) -> Churn {
    Churn {
        built: build(spec, 7),
        cmds: Commands::new(),
        marks: Vec::new(),
        rng: Rng::new(99),
    }
}

fn toggle_tag(cmds: &mut Commands, id: EntityId, which: u8, present: bool) {
    match (which, present) {
        (0, false) => cmds.add_tag::<Crawling>(id),
        (0, true) => cmds.remove_tag::<Crawling>(id),
        (1, false) => cmds.add_tag::<Stunned>(id),
        (1, true) => cmds.remove_tag::<Stunned>(id),
        (2, false) => cmds.add_tag::<OnFire>(id),
        (2, true) => cmds.remove_tag::<OnFire>(id),
        (_, false) => cmds.add_tag::<Attacking>(id),
        (_, true) => cmds.remove_tag::<Attacking>(id),
    }
}

fn tag_churn() {
    let t = Table::new(
        "(c) tag toggling, per tick (decide phase + apply)",
        "us",
        1e3,
    );
    let spec = Spec::standard(false);
    for per_mille in [0u64, 50, 200] {
        let pct = per_mille / 10;
        let toggled = 5_000 * per_mille / 1000;
        // Deferred: record into Commands while the query borrow is alive, apply at the boundary.
        let s = measure(
            RUNS,
            100,
            || churn_state(&spec),
            |c, tick| {
                {
                    let mut q = c.built.entities.query::<TagState>();
                    for (e, a, b, f, g) in q.iter() {
                        let id = EntityId::from_backend(e);
                        if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
                            let which = (x % 4) as u8;
                            toggle_tag(&mut c.cmds, id, which, [a, b, f, g][which as usize]);
                        }
                    }
                }
                c.built.entities.apply(&mut c.cmds);
            },
        );
        let layouts = {
            let mut c = churn_state(&spec);
            for tick in 0..100 {
                let mut q = c.built.entities.query::<TagState>();
                for (e, a, b, f, g) in q.iter() {
                    if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
                        let which = (x % 4) as u8;
                        toggle_tag(
                            &mut c.cmds,
                            EntityId::from_backend(e),
                            which,
                            [a, b, f, g][which as usize],
                        );
                    }
                }
                drop(q);
                c.built.entities.apply(&mut c.cmds);
            }
            c.built.entities.layouts()
        };
        t.row(
            &format!("{pct}% (~{toggled}/tick): deferred CommandBuffer"),
            s,
            &format!("{layouts} layouts after 100 ticks"),
        );
        // Inline: decide into a Vec, apply directly between phases.
        let s = measure(
            RUNS,
            100,
            || churn_state(&spec),
            |c, tick| {
                c.marks.clear();
                {
                    let mut q = c.built.entities.query::<TagState>();
                    for (e, a, b, f, g) in q.iter() {
                        if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
                            let which = (x % 4) as u8;
                            c.marks.push((
                                EntityId::from_backend(e),
                                which,
                                [a, b, f, g][which as usize],
                            ));
                        }
                    }
                }
                for &(id, which, present) in &c.marks {
                    let _ = match (which, present) {
                        (0, false) => c.built.entities.add_tag::<Crawling>(id),
                        (0, true) => c.built.entities.remove_tag::<Crawling>(id).map(drop),
                        (1, false) => c.built.entities.add_tag::<Stunned>(id),
                        (1, true) => c.built.entities.remove_tag::<Stunned>(id).map(drop),
                        (2, false) => c.built.entities.add_tag::<OnFire>(id),
                        (2, true) => c.built.entities.remove_tag::<OnFire>(id).map(drop),
                        (_, false) => c.built.entities.add_tag::<Attacking>(id),
                        (_, true) => c.built.entities.remove_tag::<Attacking>(id).map(drop),
                    };
                }
            },
        );
        t.row(
            &format!("{pct}%: inline between phases (Vec of decisions)"),
            s,
            "",
        );
        // Tags as bits in one component: no structural change.
        let s = measure(
            RUNS,
            100,
            || {
                let mut c = churn_state(&spec);
                let ids = c.built.zombies.clone();
                for id in ids {
                    c.cmds.insert(id, TagBits(0));
                }
                c.built.entities.apply(&mut c.cmds);
                c
            },
            |c, tick| {
                for (e, bits) in c
                    .built
                    .entities
                    .query_mut::<With<(Entity, &mut TagBits), &Zombie>>()
                {
                    if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
                        bits.0 ^= 1 << (x % 4);
                    }
                }
            },
        );
        t.row(
            &format!("{pct}%: bits in a TagBits component (in place)"),
            s,
            "no structural change",
        );
    }
}

fn spawn_churn() {
    let t = Table::new(
        "(d) spawn and despawn churn, 2% of 5,000 zombies per tick (100 out, 100 in)",
        "us",
        1e3,
    );
    let spec = Spec::standard(false);
    let per_mille = 20;
    let select = |c: &Churn, tick: u32, out: &mut Vec<EntityId>| {
        out.clear();
        let mut q = c.built.entities.query::<With<Entity, &Zombie>>();
        for e in q.iter() {
            if pick(e.to_bits().get(), tick, per_mille).is_some() {
                out.push(EntityId::from_backend(e));
            }
        }
    };
    let s = measure(
        RUNS,
        100,
        || (churn_state(&spec), Vec::new()),
        |(c, ids): &mut (Churn, Vec<EntityId>), tick| {
            select(c, tick, ids);
            for _ in 0..ids.len() {
                c.cmds.spawn(random_zombie(&mut c.rng));
            }
            for &id in ids.iter() {
                c.cmds.despawn(id);
            }
            c.built.entities.apply(&mut c.cmds);
        },
    );
    t.row(
        "deferred: Commands spawn + despawn, applied at boundary",
        s,
        "",
    );
    let s = measure(
        RUNS,
        100,
        || (churn_state(&spec), Vec::new()),
        |(c, ids): &mut (Churn, Vec<EntityId>), tick| {
            select(c, tick, ids);
            for &id in ids.iter() {
                let _ = c.built.entities.despawn(id);
            }
            for _ in 0..ids.len() {
                c.built.entities.spawn(random_zombie(&mut c.rng));
            }
        },
    );
    t.row("inline: despawn then spawn between phases", s, "");
    let s = measure(
        RUNS,
        100,
        || (churn_state(&spec), Vec::new()),
        |(c, ids): &mut (Churn, Vec<EntityId>), tick| {
            select(c, tick, ids);
            for &id in ids.iter() {
                let _ = c.built.entities.despawn(id);
            }
            let batch: Vec<_> = (0..ids.len())
                .map(|_| random_zombie(&mut c.rng).into_parts())
                .collect();
            c.built.entities.raw_mut().spawn_batch(batch).for_each(drop);
        },
    );
    t.row("inline: despawn, then spawn_batch", s, "");
    let s = measure(
        RUNS,
        100,
        || (churn_state(&spec), Vec::new()),
        |(c, ids): &mut (Churn, Vec<EntityId>), tick| {
            select(c, tick, ids);
        },
    );
    t.row(
        "baseline: selection query only (no change)",
        s,
        "subtract from the rows above",
    );
}

/// Handles to look up, in the orders the cases need.
struct Lookups {
    entities: Entities,
    random: Vec<EntityId>,
    sorted: Vec<EntityId>,
    raws: Vec<u64>,
    slots: Vec<usize>,
}

fn lookups(spec: &Spec) -> Lookups {
    let b = build(spec, 3);
    let mut rng = Rng::new(5);
    let random: Vec<EntityId> = (0..100_000)
        .map(|_| b.zombies[rng.below(b.zombies.len() as u64) as usize])
        .collect();
    let mut sorted = random.clone();
    sorted.sort_by_key(|id| id.to_raw() as u32);
    Lookups {
        entities: b.entities,
        raws: random.iter().map(|id| id.to_raw()).collect(),
        slots: random
            .iter()
            .map(|id| id.to_raw() as u32 as usize)
            .collect(),
        random,
        sorted,
    }
}

fn random_access() {
    let t = Table::new(
        "(e) random access by handle, 100,000 lookups",
        "ns per lookup",
        1e5,
    );
    for (label, spec) in [
        ("5.3k world", Spec::standard(false)),
        ("50k world", Spec::large()),
    ] {
        let case = |name: &str, f: &dyn Fn(&mut Lookups)| {
            let s = measure(RUNS, 1, || lookups(&spec), |l, _| f(l));
            t.row(&format!("{name} ({label})"), s, "");
        };
        case("facade get_mut::<Health>", &|l| {
            for &id in &l.random {
                if let Ok(h) = l.entities.get_mut::<Health>(id) {
                    h.0 += 1.0;
                }
            }
        });
        case("facade get_mut::<Health>, handles sorted by slot", &|l| {
            for &id in &l.sorted {
                if let Ok(h) = l.entities.get_mut::<Health>(id) {
                    h.0 += 1.0;
                }
            }
        });
        case("facade get::<Health> (runtime borrow guard)", &|l| {
            let mut sum = 0.0;
            for &id in &l.random {
                if let Ok(h) = l.entities.get::<Health>(id) {
                    sum += h.0;
                }
            }
            black_box(sum);
        });
        case("raw World::get::<&mut Health>", &|l| {
            for &id in &l.random {
                if let Ok(mut h) = l.entities.raw().get::<&mut Health>(id.to_backend()) {
                    h.0 += 1.0;
                }
            }
        });
        case(
            "u64 -> EntityId::from_raw -> get_mut (Lua call path)",
            &|l| {
                for &raw in &l.raws {
                    if let Some(id) = EntityId::from_raw(raw)
                        && let Ok(h) = l.entities.get_mut::<Health>(id)
                    {
                        h.0 += 1.0;
                    }
                }
            },
        );
        case("EntityRef: 3 component reads per handle", &|l| {
            let mut sum = 0.0;
            for &id in &l.random {
                if let Ok(r) = l.entities.raw().entity(id.to_backend()) {
                    sum += r.get::<&Health>().map_or(0.0, |h| h.0)
                        + r.get::<&Position>().map_or(0.0, |p| p.x)
                        + r.get::<&Velocity>().map_or(0.0, |v| v.x);
                }
            }
            black_box(sum);
        });
        case("reference: Vec<Health> indexed by slot", &|l| {
            let mut v = vec![Health(1.0); 100_000];
            let n = v.len();
            for &s in &l.slots {
                v[s % n].0 += 1.0;
            }
            black_box(&v);
        });
    }
    // Stale handles: every lookup fails.
    let b = build(&Spec::standard(false), 3);
    let mut e = b.entities;
    let stale: Vec<EntityId> = b.zombies.iter().copied().cycle().take(100_000).collect();
    for &id in &b.zombies {
        let _ = e.despawn(id);
    }
    let s = measure(
        RUNS,
        1,
        || (),
        |_, _| {
            let mut stale_count = 0;
            for &id in &stale {
                if e.get::<Health>(id).err() == Some(crate::facade::AccessError::Stale) {
                    stale_count += 1;
                }
            }
            assert_eq!(stale_count, 100_000, "every stale handle must be reported");
        },
    );
    t.row(
        "stale handle (all 100,000 lookups report Stale)",
        s,
        "5.3k world, all despawned",
    );
}

fn handle_round_trip() {
    let b = build(&Spec::standard(false), 3);
    let ids = b.all;
    let s = measure(
        RUNS,
        1,
        || ids.clone(),
        |ids, _| {
            let mut sum = 0u64;
            for _ in 0..20 {
                for id in ids.iter() {
                    let raw = id.to_raw();
                    sum ^= EntityId::from_raw(raw).map_or(0, |i| i.to_raw());
                }
            }
            black_box(sum);
        },
    );
    let n = (ids.len() * 20) as f64;
    println!(
        "\n(f) to_raw + from_raw round trip: {:.2} ns per round trip (median of {RUNS} runs, {} per run)",
        s.median / n,
        ids.len() * 20
    );
}

#[derive(Default)]
struct DirtyState {
    ents: Option<Entities>,
    cmds: Commands,
    set: DirtySet,
    tracker: ChangeTracker<Position>,
    ids: Vec<EntityId>,
    sent: usize,
}

fn dirty_setup(with_bits: bool) -> DirtyState {
    let mut b = build(&Spec::standard(false), 11);
    if with_bits {
        for &id in &b.all {
            b.entities
                .raw_mut()
                .insert_one(id.to_backend(), TagBits(0))
                .ok();
        }
    }
    DirtyState {
        ents: Some(b.entities),
        ..DirtyState::default()
    }
}

fn dirty_tracking() {
    let t = Table::new(
        "(g) change reporting, 5% of 5.3k entities change per tick (change + report)",
        "us",
        1e3,
    );
    let per_mille = 50;
    // Baseline: the change step alone.
    let s = measure(
        RUNS,
        200,
        || dirty_setup(false),
        |d, tick| {
            let e = d.ents.as_mut().expect("world");
            for (en, p) in e.query_mut::<(Entity, &mut Position)>() {
                if pick(en.to_bits().get(), tick, per_mille).is_some() {
                    p.x += 1.0;
                }
            }
        },
    );
    t.row("no reporting (change step only)", s, "baseline");
    // DirtySet.
    let s = measure(
        RUNS,
        200,
        || dirty_setup(false),
        |d, tick| {
            let e = d.ents.as_mut().expect("world");
            for (en, p) in e.query_mut::<(Entity, &mut Position)>() {
                if pick(en.to_bits().get(), tick, per_mille).is_some() {
                    p.x += 1.0;
                    d.set.mark(EntityId::from_backend(en));
                }
            }
            d.sent += d.set.take_live(e).len();
        },
    );
    t.row(
        "DirtySet (per-slot generation + list)",
        s,
        "mark in the change step, drain at send",
    );
    // Dirty marker component through Commands.
    let s = measure(
        RUNS,
        200,
        || dirty_setup(false),
        |d, tick| {
            let e = d.ents.as_mut().expect("world");
            for (en, p) in e.query_mut::<(Entity, &mut Position)>() {
                if pick(en.to_bits().get(), tick, per_mille).is_some() {
                    p.x += 1.0;
                    d.cmds.add_tag::<Dirty>(EntityId::from_backend(en));
                }
            }
            e.apply(&mut d.cmds);
            d.ids.clear();
            for en in e.query::<With<Entity, &Dirty>>().iter() {
                d.ids.push(EntityId::from_backend(en));
            }
            for &id in &d.ids {
                d.cmds.remove_tag::<Dirty>(id);
            }
            e.apply(&mut d.cmds);
            d.sent += d.ids.len();
        },
    );
    t.row(
        "Dirty marker component via Commands",
        s,
        "two structural moves per dirty entity",
    );
    // Flag bit in a component, scanned at send time.
    let s = measure(
        RUNS,
        200,
        || dirty_setup(true),
        |d, tick| {
            let e = d.ents.as_mut().expect("world");
            for (en, p, bits) in e.query_mut::<(Entity, &mut Position, &mut TagBits)>() {
                if pick(en.to_bits().get(), tick, per_mille).is_some() {
                    p.x += 1.0;
                    bits.0 |= 1 << 31;
                }
            }
            d.ids.clear();
            for (en, bits) in e.query_mut::<(Entity, &mut TagBits)>() {
                if bits.0 & (1 << 31) != 0 {
                    bits.0 &= !(1 << 31);
                    d.ids.push(EntityId::from_backend(en));
                }
            }
            d.sent += d.ids.len();
        },
    );
    t.row(
        "flag bit in TagBits, scan at send",
        s,
        "O(all entities) at send",
    );
    // hecs ChangeTracker.
    let s = measure(
        RUNS,
        200,
        || dirty_setup(false),
        |d, tick| {
            let e = d.ents.as_mut().expect("world");
            for (en, p) in e.query_mut::<(Entity, &mut Position)>() {
                if pick(en.to_bits().get(), tick, per_mille).is_some() {
                    p.x += 1.0;
                }
            }
            d.ids.clear();
            let mut changes = d.tracker.track(e.raw_mut());
            for (en, _, _) in changes.changed() {
                d.ids.push(EntityId::from_backend(en));
            }
            d.sent += d.ids.len();
        },
    );
    t.row(
        "hecs ChangeTracker<Position> (clone + compare)",
        s,
        "visits every tracked entity",
    );
}
