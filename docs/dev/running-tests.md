# Running the tests

How to run the workspace tests without a stalled, killed or crashed run. The rules come from runs that went wrong (VERIFY-ALL, 2026-11-18).

## The wrapper

Every build and test run of an agent goes through the shared lock and a memory cap, so that three agents never build at once and one run cannot
take the machine:

```
cd crates
flock /tmp/pzr-heavy.lock systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0 cargo test --release -p PACKAGE -j 3
```

Check `free -g` first (more than 8 GB free). A package that does not build because of another agent's work in progress: wait and
retry, never revert it.

## Per package, not the whole workspace

`cargo test --workspace` is not a gate while other work is in progress in the tree: one package that does not build stops the run. Run the
packages your change touches with `-p`, and the whole workspace only at a moment the tree is quiet.

## Test binaries that need a setting

| Binary | Run with | Why |
|---|---|---|
| `pz-render-vanilla`, every test file (GPU) | nothing: safe at any `--test-threads` | Every test takes the one GPU lock of its binary (`tests/common/gpu_lock.rs`, `take_the_gpu_for_this_test`) and holds it to the end of the test; a test that holds it more than 300 s stops the run with its name (exit 124). Several test threads that each made, used and dropped a software Vulkan device crashed the driver about one run in twenty (`placeholder_character` SIGSEGV) and a render once spun for 14 minutes (`body_over_scaled_part`). A new GPU test calls `take_the_gpu_for_this_test()` before it opens a context and includes the helper as `#[path = "common/gpu_lock.rs"] mod gpu_lock;` |
| `pz-client --test solo_flow` | nothing: safe at any `--test-threads` | Every session holds a whole game, so the file builds one world at a time (`WORLDS` of `tests/common/world_slots.rs`); before that, all tests at once ran out of the 6 GB cap and the run was killed with no result line (the process, and the whole scope, is gone; it looks like a stall). `worlds_dropped_one_after_another_end_flat` reads the resident size of the whole process, so it also needs the worlds one after another |
| `pz-client --test equip_swap` | nothing: safe at any `--test-threads` | Same reason; the file allows three live worlds (`WORLDS`), which fit in the cap. Its scratch folders are numbered, so two tests never clear one another's |
| `pz-client --test container_sweep` | nothing: safe at any `--test-threads` | One world at a time (`WORLDS` of `world_slots.rs`, limit 1); the reduced sweeps take 30 s together, `-- --ignored` runs the full (70 s), the wide (7 minutes) and the world-click (3 minutes) sweeps one at a time |
| `pz-client --test container_walk` | nothing: safe at any `--test-threads` | One world at a time (`WORLDS` of `world_slots.rs`, limit 1); the two suite tests take 8 s, the `--ignored` walks (12 buildings, 4 gaits: 4 minutes; `PZR_BUILDINGS=40`, `PZR_CONFIG`, `PZR_ONLY_BUILDING` narrow or widen them) fail on purpose until the stock is measured |
| `pz-client --test clothing_layers` | nothing: safe at any `--test-threads` | Reads the install (skipped without); the cut of a covered garment (Jumper_VNeck under Jacket_WhiteTINT keeps 1,289 of 23,943 texels), the folder rules, hat and beard, 4,000 seeded dressings; about 3 s |
| other `pz-client` game tests (`wear_live`, `held_live`, `timed_actions`, `loot_window`, `one_world`, `interact_key`, `loot_fill`, `zombie_live`) | `-- --test-threads=1` when a run is killed or stalls | Each test starts a whole game and the file has no limit on live worlds yet (queue VA-4b); some name their scratch folder by the process id alone, so two tests of one process clear each other's. A new game test takes a slot of `world_slots.rs` and a numbered folder (`equip_swap.rs` is the model) |
| `pz-client --test inventory_ui` (GPU) | `-- --test-threads=1` | A software Vulkan device made by several test threads at once crashed it; it has no GPU lock yet (queue VA-4b) |

Never start a window client from the shell; the tests do not open a window. A run that ends with no result line and no error was killed by the memory cap: look at the number of tests running at once before you suspect the test.

## Time limits

A test that can hang takes a limit of its own that fails the run with a message: the GPU tests of `pz-render-vanilla` have it (the watchdog of `gpu_lock.rs`; it stops the run with exit code 124 and the test's name).
For a run you start yourself, add `timeout 900` in front of `cargo test` for the first run of a file you have not seen finish.
