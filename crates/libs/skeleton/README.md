# pz-skeleton

The pose maths of animated models (spec `spec/render/animation-clips.md` AC5, AC7, AC9, AC11 to AC17, AC19b, AC20b, `animation-state.md` AS13, AS18). Pure functions over
`glam` types (`Vec3`, `Quat`, `Mat4`; `f32` throughout, as the game's files and shaders are): no file reading, no ECS, no GPU. The animation plugin
calls them every update and the renderer uploads the skin matrices.

| Module | What | Spec |
|---|---|---|
| `clip` | `Clip`, `BoneTrack`, `RotationKey`, `VectorKey` (plain data the file readers fill), `ClipLibrary` (clips by the set name) | AC2, AC3, AC4 |
| `pose` | `BoneTransform` (local position, rotation, scale), `Pose` (all bones at one instant), `SkinBinding`, `skin_matrices` (model transform times mesh offset, 60 entries) | AC14 |
| `skeleton` | `Skeleton` (bones parent first, at most 60, name lookup ignoring case, model transforms) | AC5, AC14 |
| `sampler` | `sample_clip`, `ClipBinding` (track per bone by name), `sample_vector`, `sample_rotation`: linear position and scale, spherical rotation, the key span rules | AC9 |
| `track_time` | `advance_track_time` (loop by remainder, finish once), `sample_time` (reversed) | AC7 |
| `ease` | `ease` (`2x^2`, then the mirrored curve), `fade_weight` (blend time 0 jumps) | AC13, AS-E |
| `mixer` | `select_tracks` (order by layer, priority, weight; drop faint and finished), `normalise_first_layer`, `share_budget` (the unit budget, highest first), `mix_pose` (bone by bone, leftover from the previous pose, bone masks) | AC11, AC12, AS18 |
| `blend` | `blend_rotations`: the engine's rotation blend (spherical along the shortest arc, plain linear weights when the two are within about 52 degrees, normalised), used by the mixer, the twist step and the re-parenting | AC12, AC19b |
| `twist` | `heading` of a bone, `full_turn`, `twist_step`, `turn_bone_about_vertical`, `twist_upper_body` (the five twist bones turned toward the shoulder twist angle, children following; the shoulders a second time when aiming, the head otherwise), `TwistBones` | AC19b |
| `reparent` | `reparent_bones`: thighs to the root bone, clavicles to Spine1, props to the hands, each track's placement carried onto the new parent's current pose and mixed as the ordinary pass does (`ReparentedBones`) | AC20b |
| `root_motion` | `track_displacement`, `clip_travel`, `root_motion_step`, `clip_speed`, `DeferredAxis`, `MotionScales` (1.6 and 1.1) | AC15 to AC17 |

## Conventions

The model files are in the DirectX row-vector convention. `Mat4::from_cols_array(&file_matrix)` reads a file matrix as the column-vector matrix (the
transpose of a row-major array is the same numbers read by column). A rotation key `[w, x, y, z]` of the file is the **conjugate** quaternion in
column-vector convention (`rotation_from_file_key`); this and the scale, rotation, position order are verified against the stock files in
`pz-data-models/tests/pose_maths_on_stock.rs` (the first instant of `Bob_TPose` gives identity skin matrices for `Skinned/MaleBody`).

## What the oracle checks

- Twist and re-parenting: `tests/golden_dumps.rs` rebuilds the final model matrices of the stock's bone dumps (`.local/golden/player_motion/pose-a` and `pose-b`) from their tracks alone (mix, twist when on, re-parenting): every dump with no weight left to the previous pose, 152 of them, within 0.002 per matrix element (worst 0.0006), and the invented-input turns of AC19b in `src/twist/twist_pass.rs`.
- `ease`: the 21 points measured on the stock server (`check_ease.py`), to 1e-5.
- Root motion: clip travel x 1.6 x node speed / duration reproduces the four player and eight zombie speed rows of `check_root_motion.py` within 1 percent
  (errors in `pz-data-models/tests/pose_maths_on_stock.rs`).
- Weight budget: property test (shares plus leftover equal 1, no share above its weight, served from the last entry down).

## Left for the animation plugin (M3) and why

- The turn of the root-motion vector by the character's body angle and the deferred rotation (the spec gives the rotation scale 1.1 but not the sign
  or the axis convention of the angle); pose adjustments (AC10, unused in stock). The angle variables of the twist and its switch are the animation plugin's (AC19, AC19a).
- Which tracks exist, their weights and speeds (animation-state AS9 to AS18): the plugin owns them and passes `MixTrack`s.
- Inferred, not measured: with unspent budget the previous pose is blended toward the mixed pose by the contributed total; a root-motion node that does
  not use deferred movement does not spend budget; more than 32 tracks drop the lowest.
