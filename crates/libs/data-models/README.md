# pz-data-models

Readers for the model and animation files of the install (specs `spec/render/models-formats.md`, `spec/render/animation-clips.md`). Pure functions
over bytes: no file is opened by a reader, and nothing here touches the ECS or the GPU.

| Module | Reads | Spec |
|---|---|---|
| `x_text` | DirectX text files (`xof 0303txt 0032`): the 1,781 model files of `media/models_X` (frames, meshes with normals and one set of texture coordinates, materials, skin weights with their offset matrices) and the 2,232 clip files of `media/anims_X` (frame tree, tick rate, the animation set as a `pz_skeleton::Clip`) | MF3, MF4, AC1 to AC5 |
| `pz_text` | The game's own text model format of `media/models` (45 static, 1 skinned: vertices by the declared layout, triangles, bones, bind poses, inverse bind poses, skin offsets, stored animations) | MF7 |
| `fbx` | FBX files (binary 7.2 to 7.5 and ASCII), through the `ufbx` crate: meshes (triangulated, with the skin clusters), unit and axis settings, node counts, animation takes | MF5 |
| `glb` | Binary glTF, through the `gltf` crate: meshes, skins, animations as `Clip`s (rotations stored in the file order of the DirectX clips) | MF6 |
| `install` | A sorted file listing below a folder and `decode_files`, a threaded read-and-decode (the survey and the tests use it) | |
| `types` | The plain data: `XFile`, `Frame`, `Mesh`, `Skin`, `SkinBone`, `Material`, `Matrix4` (sixteen numbers as the file writes them) | |

The DirectX text and text-model readers are our own code. FBX and glTF are standard formats, so they go through third-party crates (`ufbx` 0.11.5, which needs a C compiler at build time, and `gltf` 1.4.1; both pinned, listed in `THIRD_PARTY_NOTICES.md`) and are mapped into plain types here. The stock install has no binary `.x` file; FBX animation is not turned into a `Clip` (no stock animation is an FBX file, MF5), the take names and times are listed.

## Things to know

- `x_text::XParts` says what to keep. A clip file's leftover mesh is skipped by brace matching (`read_clip_file`), a model file's animation set likewise
  (`read_model_file`). Skipping (a `memchr` search for the next brace, quote or comment) and a fast path for plain decimal numbers
  (`decimal.rs`, equal to `str::parse` bit for bit, other shapes fall back to it) are why the text loads quickly: on one thread 0.33 s for the
  2,232 clips (532 MB of file bytes) and 0.11 s for the 1,781 models (148 MB), 0.05 s and 0.016 s on eight threads, plus 0.22 s for the
  2,031 FBX files and 4 ms for the 59 glb files (release build, files in the page cache). Reading the files is now about 45 % of that time.
- A clip keeps all its keys in three lists (`rotation_keys`, `scale_keys`, `position_keys`) and each bone track holds a range into them, so a clip is
  four allocations plus one name per bone.
- Matrices stay in the file's row-vector convention. `XFile::skeleton()` builds the `pz_skeleton::Skeleton` (the sixteen numbers read as columns are the
  transpose, which is the column-vector matrix); rotation keys are `[w, x, y, z]` and `pz_skeleton::rotation_from_file_key` reads them.
- The frames of a model or clip file are **not** the bind pose. The skin offsets of `Skinned/MaleBody.x` are the inverse of the pose that the clip
  `Bob/Bob_TPose.x` holds at its first instant (tested in `tests/pose_maths_on_stock.rs`: skin matrix = identity within 1.3e-3).
- `Skin::limit_influences` keeps the four strongest bones of each vertex and renormalises (MF4).
- Mesh faces are triangles in every stock file; a polygon with more corners is split into a fan.
- Clip names are the animation set's name, not the file name (AC4): `pz_skeleton::ClipLibrary` keeps the first definition of a name and counts the
  others (which definition the game keeps is not measured, question R-clipdup); names are matched ignoring case, which the spec does not state.

## Tests

`cargo test --release -p pz-data-models` reads the install of `.local/config.toml` and checks the totals of `tests/oracle/anim/check_formats.py`
(2,232 clips, 88,731 animated bones, 5 name clashes, durations per file and skeleton variants per folder against `.local/golden/anim/formats.json`;
a fingerprint of every decoded value of a sample of files (`tests/decoded_values.rs`; `-- --ignored --nocapture` prints those of all files),
1,781 model files, 1,790 meshes, 744 skinned, influences per vertex and bone counts; in `tests/standard_formats.rs` 2,031 FBX files by version, units,
axes, node kinds, geometries, takes and influences, and 59 glb files with 117 meshes, 53 skins, 106 animations), one test per file kind on a stock file, and the pose maths
against the files (root-motion speeds, skin offsets). A test skips with a message when the install or `.local` is missing. No game file is committed.
`cargo run --release -p pz-data-models --example models_survey [-- THREADS]` prints the load times.
