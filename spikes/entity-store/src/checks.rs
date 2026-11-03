//! Design-question checks. Each prints a verdict and the evidence it observed.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Barrier;

use hecs::{Entity, World};

use crate::components::*;
use crate::facade::{AccessError, Commands, DirtySet, Entities, EntityId, EventQueue, With};
use crate::workload::{Spec, build};

/// Runs `f`, returning the panic message instead of printing it.
fn panics<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(previous);
    result.map_err(|payload| {
        payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_else(|| "non-string panic payload".to_owned())
    })
}

fn verdict(question: &str, yes: bool, evidence: &str) {
    println!(
        "- {question}: **{}**. {evidence}",
        if yes { "yes" } else { "no" }
    );
}

/// Runs every check.
pub fn run_all() {
    println!("\n### Design questions\n");
    query_borrow_with_commands();
    reserved_ids_in_phase();
    borrow_conflicts();
    disjoint_threads();
    stale_handles();
    generation_wrap();
    change_detection();
    facade_behaviour();
}

fn query_borrow_with_commands() {
    let b = build(&Spec::standard(false), 1);
    let mut e = b.entities;
    let before = e.len();
    let mut cmds = Commands::new();
    let mut recorded = 0;
    {
        let mut q = e.query::<With<(Entity, &Health), &Zombie>>();
        for (en, h) in q.iter() {
            if h.0 > 1.5 {
                cmds.add_tag::<Stunned>(EntityId::from_backend(en));
                recorded += 1;
            }
        }
    }
    e.apply(&mut cmds);
    let stunned = e.query::<&Stunned>().iter().count();
    verdict(
        "Q1 hold a query borrow while a command buffer records changes",
        recorded > 0 && stunned == recorded && e.len() == before,
        &format!(
            "recorded {recorded} tag additions inside a live query loop, applied after it: {stunned} entities now stunned. Applying (`&mut` world) while the query is alive is a compile error (borrow checker), which is the intended phase-boundary rule."
        ),
    );
}

fn reserved_ids_in_phase() {
    let b = build(&Spec::standard(false), 1);
    let mut e = b.entities;
    let mut cmds = Commands::new();
    let mut made = None;
    {
        let mut q = e.query::<With<Entity, &Zombie>>();
        if let Some(parent) = q.iter().next() {
            let id = e.reserve();
            cmds.spawn_reserved(
                id,
                GroundItemBundle {
                    position: Position::default(),
                },
            );
            made = Some((EntityId::from_backend(parent), id));
        }
    }
    let (_, id) = made.expect("a zombie exists");
    let visible_before = e.query::<&GroundItem>().iter().count();
    e.apply(&mut cmds);
    let visible_after = e.query::<&GroundItem>().iter().count();
    verdict(
        "Q1b get the id of a deferred spawn inside a phase (to store in a relationship component)",
        e.contains(id) && visible_after == visible_before + 1 && e.get::<Position>(id).is_ok(),
        &format!(
            "`Entities::reserve` (`&self`) works under a shared query; the reserved entity is invisible to queries until applied ({visible_before} items before, {visible_after} after). Not possible under `query_mut` (that holds `&mut`); reserve ids before the loop there."
        ),
    );
}

fn borrow_conflicts() {
    println!("- Q2 runtime borrow conflicts (evidence: caught panic messages):");
    let b = build(&Spec::standard(false), 1);
    let e = b.entities;
    let id = b.zombies[0];

    let two_mut = panics(|| {
        let mut a = e.query::<&mut Position>();
        let _first = a.iter();
        let mut b2 = e.query::<&mut Position>();
        let _second = b2.iter();
    });
    println!("  - two `&mut Position` queries alive together: {two_mut:?}");

    let guard_then_query = panics(|| {
        let _read = e.get::<Position>(id).expect("component");
        let mut q = e.query::<&mut Position>();
        let _it = q.iter();
    });
    println!(
        "  - `get::<Position>` guard held, then `query::<&mut Position>`: {guard_then_query:?}"
    );

    let double_get = panics(|| {
        let w = e.raw();
        let _a = w.get::<&mut Health>(id.to_backend());
        let _b = w.get::<&mut Health>(id.to_backend());
    });
    println!("  - `get::<&mut Health>` twice for one entity: {double_get:?}");

    let target_read = panics(|| {
        let mut q = e.query::<&mut Position>();
        for p in q.iter() {
            p.x += 1.0;
            let _other = e.get::<Position>(id).map(|r| r.x);
        }
    });
    println!(
        "  - reading another entity's Position while iterating `&mut Position`: {target_read:?}"
    );

    let stale = {
        let mut e2 = Entities::new();
        let x = e2.spawn(GroundItemBundle {
            position: Position::default(),
        });
        e2.despawn(x).expect("live");
        (e2.get::<Position>(x).err(), e2.get::<Health>(x).err())
    };
    let vehicle =
        b.all[usize::try_from(Spec::standard(false).players + Spec::standard(false).animals)
            .expect("small")];
    let missing = e.get::<Health>(vehicle);
    println!(
        "  - stale or absent are `Result`s, not panics: stale -> {stale:?}; missing component -> {:?}",
        missing.as_ref().err()
    );
    verdict(
        "Q2 conflicts panic (not Result)",
        two_mut.is_err()
            && guard_then_query.is_err()
            && double_get.is_err()
            && target_read.is_err(),
        "every conflict above panicked with `<type> already borrowed` (or `uniquely`). Avoidance in phase functions: take `&mut Entities` and use `query_mut` (a conflict becomes a compile error); use shared `query` only for read-only or provably disjoint work; never hold a `get` guard across another access; read other entities' data from a copy taken before the loop.",
    );
}

fn disjoint_threads() {
    let b = build(&Spec::large(), 1);
    let e = b.entities;
    let (n_pos, n_health) = std::thread::scope(|s| {
        let a = s.spawn(|| {
            let mut n = 0;
            for p in e.query::<&mut Position>().iter() {
                p.x += 1.0;
                n += 1;
            }
            n
        });
        let c = s.spawn(|| {
            let mut n = 0;
            for h in e.query::<&mut Health>().iter() {
                h.0 += 1.0;
                n += 1;
            }
            n
        });
        (a.join().expect("thread a"), c.join().expect("thread b"))
    });
    verdict(
        "Q3 two disjoint queries (`&mut Position`, `&mut Health`) on two threads over one World",
        n_pos > 0 && n_health > 0,
        &format!(
            "`&World` is `Sync`; both threads finished ({n_pos} positions, {n_health} healths) with no panic. Borrows are per component column per archetype."
        ),
    );

    let barrier = Barrier::new(2);
    let overlap = std::thread::scope(|s| {
        let a = s.spawn(|| {
            let mut q = e.query::<&mut Position>();
            let _it = q.iter();
            barrier.wait();
            barrier.wait();
        });
        let c = s.spawn(|| {
            barrier.wait();
            let r = panics(|| {
                let mut q = e.query::<&Position>();
                let _it = q.iter();
            });
            barrier.wait();
            r
        });
        a.join().expect("thread a");
        c.join().expect("thread b")
    });
    verdict(
        "Q3b overlapping access from two threads blocks and waits",
        overlap.is_ok(),
        &format!(
            "it does not wait: the second thread got {overlap:?}. A conflict is a panic that depends on timing, so parallel phases must declare disjoint components by construction."
        ),
    );
}

fn stale_handles() {
    let mut e = Entities::new();
    let a = e.spawn(GroundItemBundle {
        position: Position {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        },
    });
    let raw_a = a.to_raw();
    e.despawn(a).expect("live");
    let b = e.spawn(GroundItemBundle {
        position: Position {
            x: 9.0,
            y: 9.0,
            z: 0.0,
        },
    });
    let (slot_a, gen_a) = a.slot_and_generation();
    let (slot_b, gen_b) = b.slot_and_generation();
    let back = EntityId::from_raw(raw_a);
    let mut cmds = Commands::new();
    cmds.insert(a, Health(5.0));
    cmds.despawn(a);
    e.apply(&mut cmds);
    let ok = slot_a == slot_b
        && gen_b == gen_a + 1
        && back == Some(a)
        && !e.contains(a)
        && e.get::<Position>(a).err() == Some(AccessError::Stale)
        && e.contains(b)
        && e.get::<Health>(b).err() == Some(AccessError::Missing)
        && e.get::<Position>(b).map(|p| p.x).ok() == Some(9.0)
        && EntityId::from_raw(0).is_none()
        && EntityId::from_raw(u64::from(u32::MAX)).is_none();
    verdict(
        "F1 stale handle after despawn is detected, never silently reused",
        ok,
        &format!(
            "slot {slot_a} was reused: old handle generation {gen_a}, new generation {gen_b}. Old handle: `contains` false, `get` -> Stale. Round trip `from_raw(to_raw)` returned the same id and is still stale. Deferred commands recorded against the old handle (insert Health, despawn) were dropped on apply: the new occupant kept its data and no Health. `from_raw(0)` and a zero generation are rejected."
        ),
    );
}

fn generation_wrap() {
    let mut w = World::new();
    let slot = 5u64;
    let first_gen = Entity::from_bits((1u64 << 32) | slot).expect("bits");
    let last_gen = Entity::from_bits((u64::from(u32::MAX) << 32) | slot).expect("bits");
    w.spawn_at(last_gen, (Health(1.0),));
    w.despawn(last_gen).expect("live");
    // Slots 0..5 are free as well; spawn until slot 5 comes back.
    let mut reused = None;
    for _ in 0..8 {
        let n = w.spawn((Health(2.0),));
        if n.id() == slot as u32 {
            reused = Some(n);
        }
    }
    let aliased = reused.is_some_and(|n| n == first_gen) && w.contains(first_gen);
    verdict(
        "F2 generation counter wraps (an old handle becomes valid again after 2^32 - 1 reuses of one slot)",
        aliased,
        &format!(
            "forced with `spawn_at` at generation u32::MAX: the slot came back at generation {:?}, equal to a handle issued long before, and `contains` of that old handle is {}. At 10 ticks per second a slot reused once per tick takes about 13.6 years to wrap, so this is a documented limit, not a practical risk.",
            reused.map(|n| n.to_bits().get() >> 32),
            w.contains(first_gen)
        ),
    );
}

fn facade_behaviour() {
    let mut e = Entities::new();
    let mut set = DirtySet::new();
    let a = e.spawn(GroundItemBundle {
        position: Position::default(),
    });
    set.mark(a);
    set.mark(a);
    let listed_once = set.len() == 1;
    e.despawn(a).expect("live");
    let b = e.spawn(GroundItemBundle {
        position: Position::default(),
    });
    set.mark(b);
    let taken = set.take_live(&e);
    verdict(
        "D1 DirtySet dedupes, survives slot reuse, and drops despawned entities",
        listed_once && taken == vec![b] && set.is_empty(),
        "marked `a` twice (listed once), despawned it, spawned `b` in the same slot and marked `b`; `take_live` returned only `b`, and `b`'s mark was not swallowed by `a`'s stale entry.",
    );

    let mut q = EventQueue::new();
    q.send(1);
    let invisible = q.iter().count() == 0;
    q.advance();
    q.send(2);
    let seen: Vec<_> = q.iter().copied().collect();
    verdict(
        "E1 event queue shows events sent in the previous phase only",
        invisible && seen == vec![1],
        "an event sent this phase is invisible until `advance`; after `advance` only the earlier event is readable.",
    );

    let mut e = Entities::new();
    let z = e.spawn(ZombieBundle {
        position: Position::default(),
        velocity: Velocity::default(),
        health: Health(1.0),
        state: ZombieState::Idle,
        target: Target(None),
    });
    e.add_tag::<Crawling>(z).expect("live");
    let had = e.has_tag::<Crawling>(z);
    let removed = e.remove_tag::<Crawling>(z).expect("live");
    let removed_again = e.remove_tag::<Crawling>(z).expect("live");
    e.get_mut::<Health>(z).expect("health").0 = 7.0;
    verdict(
        "T1 facade tag add/remove and typed access behave",
        had && removed
            && !removed_again
            && !e.has_tag::<Crawling>(z)
            && e.get::<Health>(z).map(|h| h.0).ok() == Some(7.0),
        "add, `has_tag`, remove (true then false), and a mutation through `get_mut` all observed.",
    );
}

fn change_detection() {
    let b = build(&Spec::standard(false), 1);
    let mut e = b.entities;
    let mut tracker = hecs::ChangeTracker::<Position>::new();
    let first = tracker.track(e.raw_mut()).added().count();
    let moved: Vec<_> = b.zombies.iter().take(100).copied().collect();
    for &id in &moved {
        e.get_mut::<Position>(id).expect("live").x += 1.0;
    }
    // Writing the same value back is not a change: detection is by comparison, not by write.
    e.get_mut::<Position>(b.zombies[200]).expect("live").x += 0.0;
    let changed = {
        let mut changes = tracker.track(e.raw_mut());
        changes.changed().count()
    };
    assert_eq!(first, e.raw().len() as usize);
    assert_eq!(changed, 100);
    verdict(
        "Q4 hecs flags or stamps written components by itself",
        false,
        &format!(
            "a write through `&mut` leaves no trace. The only support is `hecs::ChangeTracker<T>`, an opt-in helper that stores a hidden copy of every tracked component and compares on each `track` call (it saw {first} added, then {changed} changed after 100 real writes and one same-value write). Cost is in table (g)."
        ),
    );
}
