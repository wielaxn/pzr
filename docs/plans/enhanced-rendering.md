# Plan: an enhanced rendering layer on top of a parity baseline (late)

Status: idea only. Not scheduled. It starts only after the baseline renderer reproduces the vanilla look
([roadmap](roadmap.md) step 8.2) and is considered separately from parity.

## Idea

Because the whole engine is rewritten, the renderer can be built so that better lighting, depth and effects (the
kind of visual work done by mods: PZ_Optimization for performance and visual enhancements, and Project Viewpoint
for a full 3D view, which are two unrelated projects) can be added as an optional layer later, without making the
baseline harder to keep in parity.

## What goes where (owner decision, 2026-11-03)

- **Baseline (always on, vanilla):** the performance work from PZ_Optimization ("Optimizations" group),
  upstreamed into the engine with attribution comments ([performance](../performance/approach.md)).
- **Enhanced (`pz-render-enhanced`, opt-in):** everything that changes the look, including the 3D view and
  PZ_Optimization's visual "Enhancements" group (ambient occlusion, reflections, per-pixel and voxel lighting,
  HDR, upscaling, mirrors, relief). These never count toward parity.

## Rules

1. **The baseline is the parity target.** Visual parity is measured with every enhancement off, against
   screenshots of fixed scenes taken from the real game (visual oracle). Enhancements never count toward
   parity, and a baseline difference is a bug.
2. **Enhancements are opt-in client options**, off by default wherever they change the vanilla look.
3. **Gameplay information does not change.** Line of sight, vision cones, darkness, fog and anything else that
   tells a player what they can see must stay as vanilla, unless the option is clearly a client-side convenience
   and is documented as one. Be careful in multiplayer: a brighter night or clearer view can be an advantage.
4. **Visual light is separate from simulation light.** `pz-light` (the gameplay lighting that perception and
   rules use) never reads enhanced visual lighting, and enhancements never write back into the simulation.
5. **The Lua drawing API keeps working.** The shipped UI Lua and mods draw through the engine's 2D drawing
   functions. Enhancements must not change what those calls do.
6. **Assets are the originals.** The world is mostly pre-rendered 2D sprites. The install already carries depth
   data for tiles and per-tile 3D shape data (see "What the install already has"). Characters and vehicles are
   real 3D models. Do not invent or ship assets.

## What the install already has (checked 2026-11-03)

Class A data in the user's install, read at runtime and never copied:

- `media/depthmaps/`: 219 `DEPTH_*.png` files (about 6.2 MB), one per tile sheet, plus
  `media/tileDepthTextureAssignments.txt` assigning depth textures to tiles.
- `media/tileGeometry.txt` (version 2): per-tile 3D boxes (translate, rotate, min, max) grouped by tile set. This
  is real tile shape data that a 3D view can use to build geometry.
- `media/heightmaps/` and `media/geomTextures/`.
- Normal maps: none found by file name. The tile textures are inside `.pack` bundles, so this is **not
  verified**. Check the pack contents before assuming either way.

So less depth and shape work is needed than first assumed; what is missing, if anything, is normals and
lighting detail. Record the exact formats in specs when this work starts.

## Two view modes on one renderer

The renderer is layered so most of it is shared between the vanilla look and a future 3D mode (first and third
person, in the spirit of the Project Viewpoint Workshop mod, which makes the game actually 3D):

| Layer | Holds | Shared |
|---|---|---|
| `gfx` | wgpu device, buffers, textures, pipelines, a render graph of passes | yes |
| `scene` | the snapshot from the sim: world-space tile data, entities, lights, visibility | yes |
| `views` | a camera and the passes that turn a scene into pixels; one module per mode | per mode |
| `overlay` | the 2D drawing the Lua UI and mods call, text, cursors | yes, every mode |

- **Isometric view** reproduces the vanilla look and is the parity target (built first).
- **3D view** is optional and later. It reads the same scene snapshot.
- The split is across crates: `pz-render-shared` (`gfx`, `scene`, `overlay`, pass interfaces) and
  `pz-render-vanilla` (the isometric parity view) exist from the start with real code. `pz-render-enhanced` (the 3D view and
  effects) exists from day one as an empty no-op crate and stays empty until this far-future plan starts.
  Vanilla never depends on it, it depends only on shared, and `pz-client` links it only behind the `enhanced`
  cargo feature (default off).
- A real 3D mode needs geometry built from tile data (wall orientation, heights, floors, roofs, openings), so
  `pz-world` exposes tile structure cleanly. Objects need 3D models: those cannot be shipped by us. Use the
  user's own optional model pack, or generated geometry.
- It is a client-side option. The simulation is identical in both modes. First and third person change what a
  player can see and aim at, so the multiplayer-fairness rule above applies.

### About Project Viewpoint

Project Viewpoint is a third-party Workshop mod (id 3809306528) under an all-rights-reserved licence. It is not
part of PZ_Optimization; the two are unrelated projects. PZ_Optimization's repository only contains a
measurement write-up of Viewpoint, written about someone else's mod. Treat it like Horizon
treats such projects: do not read, copy or decompile its source or jar. It may be run and observed (screenshots,
frame times); the profile of it in PZ_Optimization's repository (`docs/findings-viewpoint-*.md`) is a record of measurements and
ideas. Our 3D mode is designed from our own visual spec.

## Design seams to keep now (baseline work)

- The renderer takes a rich snapshot from the simulation (world-space positions, heights, materials, light
  data, visibility) and does not read live sim state mid-frame.
- Baseline passes write intermediate buffers (colour, depth, light) that later passes can read, instead of
  drawing straight to the screen.
- Effects are a list of passes behind settings, not code woven through the baseline.
- Keep shader source ours, written from a visual spec, not translated from the game's shaders.

## Sources of ideas

PZ_Optimization's `docs/findings-*.md` record what enhancements cost and what went wrong (flicker, depth,
lighting artefacts). Read them as measurements and ideas. Its overrides are decompiled game code (class E) and
its licence is unchecked, so no code is copied from it.

## Later work

When this starts: choose a first small set of enhancements, write a visual spec for each, add a "loaded" and a
"quiet" benchmark for each ([performance](../performance/approach.md)), and record each as an intentional
non-parity feature in the ledger.

## Door shading by side (owner, 2026-11-06; documentation only)

Today a door is shaded as one piece (objects.md D2a, D3, registry Q076). The wanted look, to build only after the ECS rewrite is finished and passing:

- The face of a door seen from outside a building is the darker door. The face seen from inside is the bright door. A door is not required to be wholly bright or wholly dark.
- The sides of the door, where the two faces meet, carry a gradient between the two.
- An open door seen from inside a building is all bright.
- What it needs: a rule for which side the viewer is on (the room and building facts the renderer already reads for the cut-away: the door's square, its edge and the viewer's room), a shading input per door face, and a look that has to be tried by eye. Compare with the stock picture so the faithful profile stays pixel-identical; this is a cosmetic switch, off in `faithful`, proposed on in `clean` (registry Q181, `extra.render.door-sides-shaded`).
- Not before the rewrite: the renderer is moving into the new tree as a pz-specific plugin; build this there.
