# Physics: what the engine must provide, and the options for a shared `pz-physics`

Status: options study, written 2026-11-05 by a spec writer, harness author and design researcher (Track C; the decompiled source, `../pzr-reference/` and the
shipped Lua's behaviour were **not** read; the closed native physics library was neither disassembled nor opened, as
[native subsystems](native-subsystems.md) requires). **Nothing is decided; the owner decides.** Facts are measured on the pinned build (42.22) with the
stock client and server (spec: [spec/sim/physics.md](../../spec/sim/physics.md), checker `tests/oracle/sim/check_physics.py`). Statements about other
projects come from their public pages (listed in "Sources"); statements marked *unverified* are beliefs to test.

Owner direction (2026-11-05): the repository will need a physics crate of its own, shared by vehicles, zombies and ragdolls. The original uses a native Bullet
library; we need not use Bullet if it is not required. **Bit-exact parity with Bullet is not required** (and is close to impossible without Bullet): "basically the
same" within a stated tolerance is enough, **but weird and edge cases must still work and end in the same kind of outcome** as in the original.

## 1. What the original uses its physics library for (measured)

The full measurements are in the spec; this is the list the design needs.

| # | Use | What the oracle showed | Who runs it |
|---|---|---|---|
| U1 | **Driven vehicles** (chassis, four wheels with suspension, engine force through gears, brakes, steering) | Rigid body on a client, 60 updates a second; speed rises at a constant rate in a gear (no drag was visible), brakes are a constant deceleration, releasing the throttle brakes the car at about the rate it accelerates | The driver's client (spec W2, V2 of `simulation-ownership`) |
| U2 | **Vehicle against the static world** (walls, fences, kerbs, trees) and against **other vehicles** | Impacts stop a car within a few updates; a car pressed against a kerb or wall with the throttle open stays put with the engine at its rev limit; two cars spawned on the same square are pushed apart by about 2 tiles in 5 updates and rest | Client |
| U3 | **Vehicle against zombies and players** | Damage and kill follow the speed rules already specified (`vehicles.md` H1 to H3). **On the real path no interaction was seen**: 45 drives through standing script-made zombies at 7 to 48 km/h did nothing (spec Z1, cause open), so the push, the throw and the ragdoll are unmeasured | Client |
| U4 | **Ragdolls**: a zombie or player body as 11 rigid parts joined by 10 joints (4 hinges, 6 cone twists), with per-part mass, shape, damping, friction and sleeping thresholds, pushed by per-weapon impulses | The data is in `spec/data/ragdolls.md`; the client has a cap on bodies simulated at once (option, default 20, range 5 to 60). **A ragdoll was never entered** in the oracle: killed or knocked-down zombies (1, 8 and 30 at once) fall and lie 4 to 6 s as animation, flags false (spec Z2) | Client |
| U5 | **Trailers**: a point constraint between two vehicles with linear and angular limit constants | The limits are exposed constants; not driven in the oracle yet (open) | Client |
| U6 | **Not the physics library:** character collision with walls, doors, windows and fences | Square-edge rules (`movement-combat.md` W1 to W3) and the stop distances of `client-rates.md` O4; there is no rigid body for a walking character | `pz-nav` and the character code |

Network authority: a vehicle nobody drives is static on the server; the driver's client simulates and sends vehicle state (packets 71 and 72 of the type list, unreliable and
reliable, channel 8; their fields are *source only*, not in any capture; see the open items). The server relays and limits the speed. Other clients receive state.

## 2. Fidelity classes (the bar the options are judged on)

1. **Numbers within a stated tolerance** (class 1): top speed per vehicle, acceleration time to a speed, braking distance, turning circle, impact speed in
   and out, damage strength, mass and centre of mass. The measured laws, with the tolerance the checker uses (spec rules in brackets): gear-1 acceleration = 0.95 x engine force / mass within 7 percent (A1); the throttle ramp 37 updates from 0 to 1 (A2); shift speeds 42 to 68 km/h by vehicle and a lower constant acceleration in the next gear, 0.55 to 0.63 of gear 1 (A3); engine braking 0.70 to 1.00 of the gear-1 acceleration (E1); braking at a constant 12.4 to 15.6 m/s2 whatever the speed, with a latency of 2 to 3 updates (B1); steering curvature 0.12 to 0.19 per unit of the steering value with a ceiling that falls with speed (S1, T1); vehicle-against-vehicle impacts plastic with a common speed 0.26 to 0.57 of the speed before contact and rest within about a second (I1). Not measured, so no tolerance yet: top speed, reverse, full turning circle, grass against street, other vehicles (237 of 241).
2. **Qualitative outcome classes in edge cases** (class 2): the same *kind* of result as the original (stays, slides, flips, launches, clips through, gets stuck, takes damage), and, where the original varies, a similar mix. The catalogue is in the spec ("Edge cases").
3. **Free** (class 3): visual jitter, the exact path of a ragdoll's limbs, settling noise, sleeping micro-motion.

Nothing in class 1 or 2 may depend on a data file that only the shipped vehicles satisfy (the compatibility rule): vehicle scripts from mods run on the same model.

## 3. What the engine must provide

From the table above, the physics crate needs:

1. A **rigid-body world** stepped at a fixed rate (the client's 60 a second; the server may step vehicles at 10 or not at all), with sleeping.
2. **Collision shapes**: boxes and other shapes from the vehicle script's physics shapes, capsules or spheres for ragdoll parts, and **static geometry** for walls, fences, trees, kerbs and furniture, fed from the world each time chunks change (a one-way input: the world builds shapes, the physics crate does not read the world).
3. A **ray-cast vehicle model**: per-wheel suspension (rest length, stiffness, damping, compression, travel), wheel friction, engine force by gear with the rpm limits, brake force, steering with the speed-dependent clamp (data spec V33), roll influence, centre-of-mass offset.
4. **Contact response** that gives, for each contact, the impulse or relative speed that the damage rules need (vehicle damage is a function of crash strength; zombie damage of the vehicle speed).
5. **Joints** for ragdolls: hinge and cone twist with limits, plus motors or none (stock ragdolls use limits only), and **kinematic bodies** to hand a character's animated pose to a ragdoll and back.
6. **Constraints** between vehicles (trailer point constraint with limits).
7. **Queries**: ray casts and shape overlaps (for "is a vehicle on this square", for zombies and bullets).
8. **Activation budget**: the original caps how many ragdolls are simulated at once (client option, default 20, range 5 to 60); the crate needs a cap and a cheap fallback for the rest.
9. Determinism fixed by seed and step count (our rule, [time-and-determinism](time-and-determinism.md)); no wall-clock input.

## 4. The options

### (a) A small custom purpose-built solver

A raycast vehicle (about 400 lines of well-known maths), a sequential-impulse rigid-body solver for boxes against boxes and against static boxes and capsules, and a simplified ragdoll (articulated body with distance and angle limits, or rigid parts with the same joints).

- **Fidelity risk:** the numbers of class 1 are easy (the measured laws are simple: constant force over mass, constant braking deceleration). Class 2 is the risk: rollover, wedging, contact stacking and ragdoll piles are exactly what a young solver gets wrong (tunnelling, jitter, explosions at overlap). Every such case becomes our own bug to find.
- **Determinism:** the best of all options: plain `f32`/`f64` code with a fixed operation order, no SIMD differences, the same on every platform if no libm calls differ (`sin` and `cos` from `libm`, or a table). Fully ours.
- **Performance:** can be the fastest, because it is built for few vehicles and many simple capsules; but nothing is free: broad phase for thousands of zombies, ragdoll limits, sleeping, all to be written.
- **Weight and licence:** none beyond the code; no new dependency.
- **Portability:** perfect (pure Rust, no dependency).
- **Effort:** large and open-ended (see section 7).

### (b) Rapier (`rapier3d`) or another maintained Rust crate

Rapier is a Rust physics engine (Apache-2.0) with rigid bodies, colliders, impulse and multibody joints, continuous collision detection, a **ray-cast vehicle controller** and a character controller, and a **parallel** option [R1 to R4]. Its documentation says that with the `enhanced-determinism` feature it is deterministic across platforms that follow IEEE 754-2008 (not with the 8-wide SIMD option; the `parallel` feature gives the same result whatever the thread count), and without the feature only on the same machine and compiler [R2].

- **Fidelity risk:** medium. The vehicle controller matches the *kind* of model the measurements show (force at the wheels, no drag, brake force at the wheels, steering angle), so class 1 should be reachable by tuning the same script numbers. Class 2 depends on the contact solver and on the ray-cast vehicle details (roll influence, friction slip, suspension force limit), which differ in small ways from any other engine; some edge cases may differ in kind (wedging at kerbs, flipping thresholds). Whether Rapier can express a *cone twist* limit as the stock ragdolls use is **unverified**: spherical joints with limit axes may need a compound of joints (first thing to test).
- **Determinism:** good with `enhanced-determinism` and a fixed step; that gives reproducible runs on every platform we ship and identical replays; we need nothing bit-for-bit with the vanilla client (section 6).
- **Performance:** designed for many bodies, SIMD-batched contact solving and optional rayon parallelism; it must be measured for thousands of zombies *as capsules* and a few hundred ragdolls (the engine should not make zombies rigid bodies at all, section 5).
- **Weight and licence:** pure Rust, Apache-2.0 [R1]; pulls `nalgebra` and `parry` (also Apache-2.0); adds compile time but no C++ toolchain. Needs an entry in `THIRD_PARTY_NOTICES.md`.
- **Portability:** pure Rust, compiles to WebAssembly and ARM [R1, R2]; fits the far-future platform list ([platforms](../plans/platforms.md)) better than any C++ option.
- **Effort:** a thin layer of ours on top (vehicle tuning, shape building from chunks, ragdoll construction from the script data, activation budget); medium.

Other Rust crates (Avian is built on Bevy's ECS and does not suit our entity store; `parry3d` is collision only) were not studied in depth.

### (c) Bullet itself

Two ways, both with the same engine the original uses:

**(c1) Bullet as a C++ dependency through a `-sys` crate or hand-written bindings.** Bullet is zlib-licensed [B1], very widely used, has the ray-cast vehicle, ragdoll constraints (hinge, cone twist), CCD, and a documented determinism rule: deterministic on the same binary and platform when stepped with fixed time steps, **not** across platforms or different binaries [B2, B3]. The Rust crates found (`rsbullet` and `rsbullet-core`, which bundle Bullet and wrap its **PyBullet C API**; `rubullet-sys`, unmaintained since 2021) cover the robotics client API, which has no ray-cast vehicle; for the vehicle we would write our own C++ shim (the `cxx` crate or similar) [B4, B5].
- *Fidelity risk:* the lowest *if* the original is stock Bullet at a compatible version with default solver settings, which we cannot see (not read, not disassembled); the original's own wrapper code around Bullet is TIS's and is not Bullet. Same engine does not mean same numbers: our step rate, shapes and parameters would still have to be tuned to the measurements, and Bullet's behaviour is not bit-reproducible against a different build anyway.
- *Determinism / portability / weight:* C++ build (CMake or cc), a large dependency, harder on mobile and consoles (possible but extra work), native code in a project that otherwise has `unsafe` only in the audio loader; zlib licence is fine.
- *Effort:* medium to large (bindings and a shim to maintain), cost recurring on every platform.

**(c2) Loading the user's installed `libPZBullet64.so` at run time**, as the audio plan loads FMOD ([audio](audio.md)).
- This is *not* a plain C API: the library is a JNI library whose entry points take a Java environment pointer; calling it from Rust means faking the small part of the JNI function table that it uses. Its exported names and signatures are in the jar's JNI declarations (class E), readable only by a spec writer on Track P, not by a Track C implementer; reading the library's exports with a tool is itself close to the line the rule draws ("never disassemble, decompile or otherwise reverse engineer"), so this study did not do it.
- It needs the user's install at run time, so it works only on the platforms where the game is installed (the platforms plan says consoles and phones have no install), and the legal reading (does running the user's installed library from another program stay within the licence) is the same open question as for FMOD, with the same answer to ask of The Indie Stone ([legal notes](../legal-notes.md)).
- *Fidelity:* the original's own behaviour for free, including every edge case, **if** the call interface can be used faithfully. *Determinism:* tied to the library build. *Verdict for the baseline:* not as the default, because a fallback is needed anyway for platforms without an install; possible later as an optional "exact" backend and as a **measuring tool** (it is the oracle for the physics), but that use needs the Track P decision of the owner and a legal answer. Not recommended to start there.

### (d) Jolt Physics through `joltc-sys` or `rolt` (not in the brief; listed because it fits the ragdoll and vehicle needs)

Jolt is MIT-licensed C++17 with a wheeled-vehicle constraint, ragdolls with swing-twist constraints and a documented **cross-platform deterministic** build option (about 8 percent slower; the same binary is deterministic by default) [J1, J2]. The Rust bindings found are early (`joltc-sys` is "an early work in progress", `rolt` is best-effort safe) [J3]. It has the same C++ build and portability cost as (c1) and a less proven Rust story than Rapier; keep it as the fallback if Rapier fails the ragdoll or edge-case tests.

## 5. Design choices that hold for every option

- **Zombies are not rigid bodies.** Their movement and collision with the world are the square-edge rules and capsule pushes of `pz-nav` (measured: spec U6). Only the **ragdoll of a dead or knocked-down body** is a physics object, and only while it is simulated (the original caps this too). A crowd of thousands of zombies costs the physics crate nothing until a vehicle hits them or they die.
- **Vehicles are rigid bodies with a ray-cast vehicle model**; one per vehicle that a client drives or that moves; parked vehicles are static boxes (the server's view too).
- **The crate takes shapes and gives results; it never reads the world.** A thin adapter in `pz-vehicles` builds static colliders from the world's squares.
- **Determinism rule:** the same inputs and the same step count give the same result in our engine on every platform we ship; we do not need to equal the vanilla client's physics (section 6).

## 6. Determinism and multiplayer interoperation

The vanilla client runs its own physics locally for the vehicle it drives and **sends the state** (position, orientation, velocities, wheel data; fields unmeasured); the server relays it, so no other peer re-simulates the driver's vehicle, and nothing needs to match vanilla physics bit for bit. What must match:

- **Bit for bit with vanilla:** nothing. Not the solver, not the float order.
- **Statistically:** the *rates* that matter to a player who sees a vanilla-driven vehicle on our client (smooth motion between state packets) and to the damage rules (the speed of an impact). Our client driving among vanilla clients must send state that looks like a plausible car; a car that accelerates at the measured law and stops at the measured deceleration does.
- **With a vanilla server** the vehicle driven by our client sends the same state packets and is limited by the same speed limit option (70 by default, `simulation-ownership` V2).
- The open point is how a vanilla client treats the **state of a vehicle it does not drive** (extrapolation, interpolation, local collision); that is the receiving side's code, to be measured with a capture (open item).

## 7. Performance, effort and the crate graph

**Many zombies and ragdolls.** The cost lives in ragdolls and in vehicle contacts, not in zombies (section 5). With the original's own cap on simulated ragdolls (default 20), a few dozen active ragdolls of 11 bodies and 10 joints each are small for any of the options; Rapier's multibody or impulse joints, Bullet and Jolt all handle that; a custom solver must prove it. A horde piling on a stopped vehicle or a car driving through a crowd is the stress case to measure.

**Effort in steps** (a step is a measurable result, not a time; the owner sets the order):

| Option | Steps |
|---|---|
| (a) custom | 1 raycast vehicle fitted to the curves; 2 box-box and box-static contacts; 3 sleeping and stacking; 4 rollover and wedge cases; 5 ragdoll joints and limits; 6 piles and activation cap; 7 tuning loop against all edge cases. Largest and least bounded |
| (b) Rapier | 1 spike: one vehicle's acceleration and braking curves, one edge case; 2 static colliders from chunks; 3 vehicle tuning for the first four vehicles, then all scripts; 4 ragdoll from the script data (cone twist test first); 5 activation cap and kinematic hand-over; 6 edge-case catalogue; 7 performance run |
| (c1) Bullet | 1 bindings and shim for the vehicle; 2 build on the three desktop targets; then as (b) 2 to 7. Adds permanent build cost |
| (c2) installed library | 1 legal answer; 2 Track P read of the JNI surface; 3 a JNI stand-in; 4 the same calls as the original; no tuning. Desktop with an install only; fallback still needed |

**Where it sits in the crate graph.** `pz-physics` would be a **foundation-level crate that depends on `pz-core` only** (and the chosen third-party crates), with no knowledge of the world, nav, Lua, rendering or networking, like `pz-vision`. Crates that would depend on it:

- `pz-vehicles` (the vehicle model, static colliders from the world through `pz-world` and `pz-nav` on its side),
- `pz-actors` or `pz-zombies` for the ragdoll bodies (the ragdoll builds from the script data of `pz-data-characters` on the actor side; recommend the ragdoll *construction* in `pz-actors` and the *simulation* in `pz-physics`),
- `pz-sim` (composition: one physics phase in the tick order, currently `vehicles` is the last phase),
- `pz-client` only through `pz-sim`.

The one-way rule of `cargo xtask check-deps` (`xtask/src/allowed.rs`) needs: a new row `("pz-physics", &["pz-core"])` (plus `pz-probe-kit` dev only), `pz-vehicles`, `pz-actors`, `pz-zombies` and `pz-sim` each gaining `pz-physics`; no cycle appears because `pz-physics` depends on nothing above `pz-core`. The architecture table also needs the new row and the `pz-vehicles` description changed from "physics (a native subsystem)" to "uses `pz-physics`".

## 8. Evaluation against the fidelity classes

(Edge-case results are in the spec; this table names the classes of risk each option carries.)

| Criterion | (a) custom | (b) Rapier | (c1) Bullet C++ | (c2) installed library | (d) Jolt |
|---|---|---|---|---|---|
| Class 1 numbers | easy to fit | fit by tuning the vehicle controller | fit by tuning (closest model) | exact | fit by tuning |
| Class 2 edge cases | **highest risk**, all ours | medium: contact and vehicle details differ | lowest if stock | exact | medium |
| Ragdoll joints (hinge, cone twist) | to write | hinge yes; cone twist **to test** | yes | exact | yes (swing-twist) |
| Determinism across platforms | best | yes with `enhanced-determinism` | same binary only | build-bound | optional build flag |
| Build weight / toolchain | none | Rust only | C++ | none (run-time load) | C++ |
| Portability (consoles, phones) | best | very good | harder | none without install | harder |
| Licence | none | Apache-2.0 | zlib | contract question | MIT |
| Maintenance | ours | upstream active, pre-1.0 (API changes) | upstream, issue tracker closed | none | upstream active; Rust bindings early |

## 8b. Edge cases an option would likely fail (from the catalogue of the spec, section "Edge cases")

| Case (spec id) | Original's outcome class | Likely failure by option |
|---|---|---|
| Car pinned on a kerb or wall with the throttle held (X1, A5, I4) | stays; engine at its rev limit; no creep, no damage; creeps along the edge by 0.001 degree per update | (a) creep or jitter from a young contact solver; (b) a ray-cast vehicle pushed into a wall can climb or creep through wheel friction and suspension force: needs a tuned friction slip and sleeping; (c) as (b) with Bullet's own numbers; this is the **first edge case to test** |
| Steering input at 40 to 55 km/h into the road edge (X2) | stops dead within 0.7 s, turns 27 to 34 degrees, does not roll | (b), (c), (d): a low centre of mass and roll influence from the script decide whether the car trips on the edge and rolls; Rapier's wheel side-friction may differ from the original's, so a car may roll or may slide where the original stops dead |
| Two vehicles spawned on one square (X3) | pushed apart by 1.9 tiles in 5 updates, no launch | (a) none if we cap the correction; (b), (c), (d): deep penetration gives a large separating impulse and a **launch** unless the penetration correction is limited (Rapier and Bullet both have such a limit; it must be set); this is the second edge case to test |
| Vehicle into vehicle at 14 to 65 km/h (X6, I1, I2) | plastic: one common speed, no bounce, rest in about 1 s | restitution 0 and high contact friction in every engine; the common-speed fraction (0.40 at 42 km/h against 0.50 for perfectly plastic) is the number to match, as is the part damage from the impact speed |
| Driver leaves a moving car (X4, B2) | brakes at about 12 m/s2 | ours, in the vehicle layer, in every option |
| Script gives a speed or angles (X5) | ignored | ours (the Lua API must ignore the call on a driven vehicle) |
| Ragdoll landing, piles, many at once (sim.physics.ragdoll.001) | not observed: the oracle never entered a ragdoll, so the class-2 target for ragdolls is **undefined** until a trigger is found | (a) the largest risk (limits, piles, tunnelling); (b) cone-twist and pile stability to test; (c) and (d) have the joints |
| Rollover, wall wedge, slopes, water, trailers (not run) | unknown | cannot be judged; they are the first things the oracle must be asked once a wall, a ramp and a long straight are found (question sim.physics.edge.001) |

## 9. Recommendation and the first experiment (the owner decides)

**Recommendation: (b), Rapier, behind a thin `pz-physics` of our own, with zombies kept out of the rigid-body world and with the option (a) kept as the exit if Rapier fails an edge case that matters.** Reasons: the measured vehicle laws are simple and match the kind of model Rapier's ray-cast controller implements; it is pure Rust and keeps the platform plan open; its cross-platform determinism is documented; and the work that is ours (shapes from chunks, ragdoll construction, damage hooks, activation cap) is needed whichever engine is under it. Option (c2) is the best *measuring tool* and a possible later exact backend, not a base.

**First experiment (a day or two of work, nothing in `crates/`):** a throwaway program under `spikes/` that builds one vehicle (CarNormal: mass 1,114, engine force 4,000, wheel and suspension numbers from its script) in Rapier with `enhanced-determinism`, and compares with the oracle numbers of the spec: (1) the gear-1 acceleration law and the shift to the next gear, (2) the braking deceleration from 20 and 40 km/h, (3) **two hard edge cases**: the kerb pin (a car pressed against a fixed box at full throttle must stay put with its wheels spinning at the rev limit and no creep for 1,000 updates) and the overlap spawn (two cars made inside one another must be pushed about 2 tiles apart within 5 updates and rest, without a launch), plus the vehicle-into-vehicle impact at 27 and 42 km/h (common speed fractions 0.54 and 0.40, no bounce), (4) ten bodies of 11 parts dropped on a car roof for the ragdoll joint test (cone twist), and (5) a step-time measurement with 20 active ragdolls and 5 vehicles. Pass: class 1 numbers inside the spec's tolerances, the edge cases in the same class, ragdoll joints stable. A fail on (3) or (4) is the signal to try (d) or to widen (a).

## 10. Open items and owner decisions

- **Owner decides:** the option; whether a Track P read of the JNI surface for (c2) is allowed as a measuring tool; whether the server steps vehicles at all (the original does not for an unattended vehicle).
- **Not measured yet (see the spec):** why a driven car passes through script-made zombies and what makes a body a ragdoll (the whole ragdoll behaviour: duration, displacement, effect on gameplay), the vehicle packets' fields and rate (needs a capture of a driving client), trailers, water and slopes (no ramp or water was found near the spawn), top speed of most vehicles (the straight road is 100 tiles), rollover thresholds (see the spec), a vanilla client's handling of remote vehicle state.
- **Upstream facts to re-check at the time of building:** Rapier's current version and any breaking change (it is pre-1.0), the cone-twist question, `enhanced-determinism` with the chosen SIMD settings.

## Sources (public pages, read 2026-11-05)

- R1 Rapier README and licence (Apache-2.0): https://github.com/dimforge/rapier
- R2 Rapier determinism guide: https://rapier.rs/docs/user_guides/rust/determinism/
- R3 Rapier getting started (features, versions): https://rapier.rs/docs/user_guides/rust/getting_started/
- R4 Rapier ray-cast vehicle controller: https://docs.rs/rapier3d/latest/rapier3d/control/struct.DynamicRayCastVehicleController.html
- B1 Bullet licence (zlib): https://github.com/bulletphysics/bullet3/blob/master/LICENSE.txt
- B2 Bullet repository (features, status): https://github.com/bulletphysics/bullet3
- B3 Bullet determinism discussion (forums): https://pybullet.org/Bullet/phpBB3/viewtopic.php?p=38309 and https://hub.jmonkeyengine.org/t/nondeterminism-in-bullet/43396
- B4 `rsbullet` (bundles Bullet, wraps the PyBullet C API): https://docs.rs/crate/rsbullet/0.5.0/source/README.md
- B5 `rubullet-sys` (2021, unmaintained): https://lib.rs/crates/rubullet-sys
- J1 Jolt Physics (MIT, vehicles, ragdolls, determinism): https://github.com/jrouwe/JoltPhysics
- J2 Jolt cross-platform determinism option: https://jrouwe.github.io/JoltPhysics/_core_8h_source.html
- J3 Rust bindings: https://lib.rs/crates/rolt and https://github.com/Bantarus/jolt-rust
