# Model files: kinds, layout, loading and caching

Ledger ids: anim.formats.kinds.001, anim.formats.xtext.001, anim.formats.fbx.001, anim.formats.glb.001, anim.formats.pztext.001,
anim.formats.skeleton.001, anim.formats.load.001, anim.formats.cache.001, anim.formats.attach.001
Tier: exact for the file facts (all 6,149 model and animation files of the install were decoded by a reader of our own), source only for the
loader's behaviour (no Lua call reads a loaded mesh)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/models-formats.md". Script side of the same models (the `model` blocks): [models](../data/models.md).
Animation clip files: [animation-clips](animation-clips.md). How the meshes are drawn: [models-scene](models-scene.md); what characters wear:
[models-assembly](models-assembly.md).

Reader: `tools/oracle/pzmodel_read.py` (DirectX text, FBX binary with zlib arrays, FBX ASCII by text search, glTF binary JSON chunk, the game's
own text model). Survey: `tests/oracle/anim/check_formats.py` -> `.local/golden/anim/formats.json`. `python3 tools/oracle/pzmodel_read.py
--survey` reads all of them without a failure (6,149 files in 41 s).

## Behaviour

A model is a mesh in one file and a texture in another. The mesh is either static (a rigid object drawn with one transform) or skinned (each vertex
follows up to four bones of a skeleton that an animation pose moves). A model script (`model` block) names the mesh file, the texture, the shader and
the sizes; the game loads the mesh and its texture when something first needs to draw it, keeps it for the rest of the session and draws it
through the pose of the owner (a character, a vehicle, a held item, a world object).

## File kinds in the install (tier exact)

MF1. `media/models_X` (1,781 `.x`, 2,031 `.fbx`, 59 `.glb`, 60 `.blend`, 4 `.png`, 148 files in `vehicles`, other folders `Skinned`, `Static`, `IsoObject`,
     `WorldItems`, `weapons`, `physics`):
     - `.x`: DirectX text files (`xof 0303txt 0032`), none binary. 1,039 have no skin (static meshes) and 742 have a skin (skinned meshes; 744 skinned
       meshes in them). 1,790 meshes in all, at most **3,311 vertices** in one mesh, 1,777 with one set of texture coordinates and 13 with none.
     - `.fbx`: 1,890 Autodesk binary files (version numbers 7400: 1,121 files, 7300: 766, 7200: 2, 7500: 1) and 141 ASCII files (7.2.0: 17,
       7.3.0: 14, 7.4.0: 110). One geometry per file in 1,884 (up to 8 geometries in 3 files), at most **1,183 vertices** in a geometry; model nodes:
       1,921 meshes, 20 bones (`LimbNode`), 6 empty nodes, 3 lights and 3 cameras; 1,853 files hold one animation take, 34 none, three 3, 8 or 14.
       Only 4 binary files hold a skin (cluster list) - the vehicle and weapon rigs.
     - `.glb`: 59 binary glTF 2.0 files, in `IsoObject` (doors, fences, stairs, ramps, bathroom fixtures: static meshes with animations of their own
       - 117 meshes, 53 skins, 106 animations) and `physics` (collision shapes).
     - `.blend`: Blender sources (59 files, formats 2.79, 3.06, 4.00 and 4.02): **never read by the game**.
     `media/models`: 46 files of the game's own text model format (MF7), all `Vehicles_*` and `Vehicle_*`, for vehicle meshes and wheels (the vehicle
     models in the scripts that name them as `vehicles/Vehicles_...`). `media/anims_X`: 2,232 `.x` animation files (animation-clips AC1). Source: data.
MF2. Which loader handles a file is decided by the file extension of the mesh path (`.x`, `.fbx`, `.gltf`/`.glb`, `.txt`); the folders searched are
     `media/models_X` first, then `media/models` (and the same pair for animations: `media/anims_X`, then `media/anims`). A path in a model script is
     relative to those folders, written without or with the extension and with forward slashes; the mesh path may carry a **mesh name after a
     vertical bar** (`vehicles/ModernCarWithDoors_Martin|DoorFrontLeft_mesh`): the file holds several meshes and the part after the bar picks one by
     name (compared ignoring case, else the node of that name when it carries exactly one mesh). Without a name the first mesh with bones is
     used, and if none has bones, the first mesh. Source: class E; data (the script paths).

## DirectX text files (tier exact)

MF3. A `.x` file has: template declarations (ignored), a `Material` per texture, a `Frame` tree, one `Mesh` per drawable and, in animation files,
     an `AnimTicksPerSecond` block and an `AnimationSet`. The frames form the skeleton: a frame's `FrameTransformMatrix` is its rest transform
     relative to the parent frame (row-vector convention: the translation is the last row); the first frame is `Dummy01` whose matrix is a quarter
     turn about the x axis (z-up authoring space to the game's y-up) and the second is `Bip01`. A mesh lists vertices, faces (triangles: all 1,790 meshes
     in `models_X` have only triangles, and the animation files' leftover mesh too), `MeshNormals`, one `MeshTextureCoords`, a `MeshMaterialList`
     and, when skinned, an `XSkinMeshHeader` (maximum influences per vertex, per face, number of bones) and one `SkinWeights` per bone (bone name,
     the vertex indices, the weights, the 4x4 offset matrix that is the inverse of the bone's rest pose in mesh space).
MF4. Skins in the install: weights per vertex up to 9 in the files (1: 216 meshes, 2: 167, 3: 129, 4: 119, 5: 59, 6: 37, 7: 12, 8: 3, 9: 2); the game
     limits each vertex to its **4 strongest influences** when it loads (the loader flag `LIMIT_BONE_WEIGHTS` with the default limit 4) and
     renormalises. A skinned mesh lists from 1 to 31 bones. The shader's palette holds 60 matrices (MF9). Source: data (counts), class E (the limit).

## Binary FBX and glTF (tier exact for the facts, source only for the loader)

MF5. FBX: the importer applies these steps (a library import with the flags in MF9). Settings in the install's binary files: `UnitScaleFactor` is
     30.48 in 875 files, 91.44 in 805, 2.54 in 72, 100 in 122, 1 in 14 and 100,000 in 2; `UpAxis` is 1 (y) in 1,870 files and 2 (z) in 20;
     `FrontAxis` is 2 in 1,861 files. The unit and axis handling of the importer and the meaning of those factors for the on-screen size is **not
     determined** (question R-fbxunits): the model script's `scale` is what the game's own data uses to size a model, and the factors above are
     authoring leftovers in most files. For an FBX **animation** the loader scales translation keys by 0.01 and applies a quarter turn about x
     to the root; no stock animation is an FBX file. Source: data, class E.
MF6. glTF: meshes, skins and animations are taken as they are (scale 1, no root turn). The `IsoObject` glb files hold the doors and fences of the
     3D object renderer (models-scene MS22). Source: data, class E.

## The game's own text model (tier exact for the layout)

MF7. `media/models/*.txt` (46 files: 45 static `# Project Zomboid Mesh`, 1 skinned `# Project Zomboid Animated Mesh`) begin with comment lines
     (`#` starts a comment line), `# File Version:` `1.00000000`, the model name, the vertex stride (element count, size in bytes - 76 as written even when
     a static file lists three elements - and per element its byte offset and kind: `VertexArray`, `NormalArray`, `TextureCoordArray`, and in
     files with them `TangentArray`, `BlendWeightArray`, `BlendIndexArray`), the vertex count and then per vertex comma-separated lines (position;
     normal; [tangent;] texture coordinate; and for a skinned file four weights and four bone indices), the triangle count and one triangle of three
     vertex indices per line, and for skinned files the bone count, per bone its index, parent index and name, the bind poses and the inverse bind
     poses (4 lines of 4 numbers per matrix). The loader reads the vertex layout from the mode, not from the header numbers (a static file is
     read as position, normal, [tangent], texture coordinate); it reverses the triangle winding only when a `reverse` flag is passed (the callers
     pass false). `Vehicles_Wheel.txt` has 52 vertices in 228 lines. Source: data (headers), class E (the reading order).

## Skeletons

MF8. The human skeleton has the 35 bones listed in animation-clips AC5 and is the same for the male and the female body, the zombie bodies and the
     clothing; every clothing and hair mesh is skinned to it (or is static and attached to a bone, models-assembly MA9). The mannequin skeletons have 46
     bones, the animals 18 to 44. Bone names are matched by text, ignoring case. A mesh bone the animation skeleton does not have is ignored (identity
     skin matrix). The skeleton of a model comes from the `animationsMesh` named in its model script (`animationsMesh = Human` for the body models):
     that script pairs the mesh with the clip folders (animation-clips AC6). Source: data, class E.

## Loading, flags and caching (source only)

MF9. Mesh import flags: instance finding, left-handed conversion, triangulation, joining identical vertices, redundant material removal, mesh
     optimisation and a 4-influence limit (for `.x`, FBX and glTF alike); the model script's `postProcess` (a `;`-separated list, each entry
     `+FLAGNAME` or `-FLAGNAME`) adds or removes flags for that model; the static-model flag decides whether the skin is read. Animation files are
     imported with left-handed conversion and redundant-material removal only. A skinned mesh has per vertex: position (3 floats), normal (3),
     tangent (3), texture coordinate (2), four weights and four bone indices; a static mesh has no weights. A mesh that has an extra transform
     (the product of the scene nodes above it) gets it multiplied into the draw transform. The vertex shader's skin palette holds 60 matrices; skin
     matrices are the animation player's (animation-clips AC14). Source: class E; shader file `media/shaders/basicEffect.vert` (data).
MF10. Loading is asynchronous: the first draw of a model asks the file system for the mesh and the texture, the model shows nothing until its mesh
      and (for characters) its animation player are ready, then appears (a character whose clothes are not ready yet is drawn with the body only and
      the previous clothes until its texture is ready, models-assembly MA5). All animation files named by the `animationsMesh` scripts are loaded at
      start (the wait is part of the loading screen), mod animations when the mod loads. Models are cached by the key of mesh path, texture, static
      flag and shader name: two scripts that give the same four share one model; the cache lives until the session ends; a changed file reloads when
      the game's file watcher notices it (developer feature). A model whose file is missing or unreadable is logged and not drawn (no placeholder).
      Source: class E.
MF11. Sizing: the model script gives `scale` (default 1) and may multiply it by 0.6666667 (`undoCoreScale`); a vehicle model also has the vehicle
      script's `modelScale`; characters are drawn at their own factor (models-scene MS4). The script keys `invertX` (mirror along x), `cullFace`
      (`Back`, `Front`, `None`), `boneWeight` (a bone and weight pair added to the model) are read by the loader and used when the model is drawn
      (cull face: models-scene MS9). Source: class E, data (models.md M3).
MF12. Attachments: an `attachment` block of a model script (id, bone, offset, rotate, scale: [models](../data/models.md) M4 to M5) is the matrix
      `translate(offset) * rotate(x, then y, then z, angles in degrees) * scale(scale)` on the named bone (or on the model itself when no bone). A model is
      attached to another model by matching ids: the child model's attachment of the wanted id is applied inverted on the parent's attachment of
      that id and the bone's pose, so the child's attachment point lands on the parent's. Held and worn items, weapon parts, backpacks and
      belts use this (models-assembly MA10 to MA16). Source: class E.
MF13. The 2,359 stock attachments are on bones named in the human skeleton (hands, pelvis, spine, `Bip01_Prop1`, `Bip01_Prop2`, `Bip01_BackPack` and
      the like), on the vehicle models (their own empty nodes) and on weapon models. Source: data (`models.md` harness: 2,359 attachment blocks).

## Other model users

MF14. World items (`WorldStaticModel`) and corpses are drawn through atlases: a model is drawn once into a texture sheet at a fixed resolution and
      the sheet region is then drawn as a sprite at the item's place; the same holds for dead bodies. (Details of the atlas and its depth in
      models-scene MS2 and MS21.) The 3D object renderer draws moving map objects (doors, gates and fences with `IsoObject` glb or fbx models,
      stairs) from the models listed in `media/scripts/generated/models_isoobject*.txt` and `media/spriteModels.txt` (the sprite-to-model list).
      Source: class E, data.

## Not covered

The exact numeric conversion of FBX units (R-fbxunits), the behaviour of the optimiser step on vertices, texture compression/mipmapping settings
(client option `modelTextureMipmaps`, default false: [client-options](../data/client-options.md)), the sprite model editor, the animation viewer
and the attachment editor (developer tools), and loading models from mods in a non-`media/models_X` folder.

## Randomness

None.

## Lua-visible API

`getScriptManager():getModelScript(name)` with the getters in [models](../data/models.md) M10; `ModelScript`, `ModelAttachment`, `AnimationsMesh`,
`RuntimeAnimationScript`, `SpriteModel`, `SpriteModelManager` (read access to the sprite-model list), `IsoGameCharacter:getModel()`,
`getModelInstance()`, `hasActiveModel()`, `resetModel()`, `resetModelNextFrame()`, `getSpriteModel()`, `setSpriteModelName(name)`, `UI3DModel` (the
preview widget of the character screens). See [animation-api](animation-api.md).

## Harness

`tests/oracle/anim/check_formats.py` (MF1, MF4, MF5 totals), `tools/oracle/pzmodel_read.py --survey` (all files decode). A loader for these files must
decode all of them and report the same counts of meshes, skins and animations.
