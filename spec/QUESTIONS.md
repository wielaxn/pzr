# Questions for spec writers

Implementers add behaviour questions here (what should happen, not how the original does it). Spec writers answer by
writing or updating a spec, then remove the question and link the spec.

Format:

```
- [<ledger id or area>] <question>   (asked by: implementer session date)
```

## Open

- [render.objects.translucent.001 / R-translucent-chunks] In what order are the chunks of one level drawn in the late pass of furniture (`spec/render/objects.md` T2)?
  Inside a chunk the order is y then x; across a chunk border the stock must draw one chunk's whole set before the next. Which chunk first (screen order? by
  coordinate)? Needs a scene with two table pieces and a chair on both sides of a chunk border (x or y a multiple of 8) and the same pair inside a chunk.
  (noted by: interior spec writer 2026-11-04)
- [render.items.position.001 / R-items-order] Where do floor items stand in the late pass against furniture of other squares (`items-on-surfaces.md` I4)? Source says per
  square after its furniture; not measured (our renderer draws no items yet, the stock frames show items on desks).   (noted by: interior spec writer 2026-11-04)
- [render.items.height.001 / R-items-height, R-items-model] How is a floor item's height chosen when it is placed (17 of 65 differ from the object's surface; kitchen items 8 units
  low, items on a fridge top at 0), and what picture does each item get (a lying model, a flat icon; which items)? The positions are specified, the pictures are not.
  (noted by: interior spec writer 2026-11-04)
- [render.objects.door.001 / R-doormodel] Why are closed west-edge doors 25 to 28 of 255 brighter than their flat sprite in the stock while north-edge doors equal it
  (`objects.md` D2)? Needs the model path (mesh, texture, shader inputs with the lighting off) of `standard_door` and `pair_door`; the second step is to measure
  open doors and doors with the lighting on. Visible in `r_doorway` (the door is 17 percent darker in ours).   (noted by: interior spec writer 2026-11-04)
- [render.objects.place.001 / R-switchpx] Why is the west-wall light switch `lighting_indoor_01_1` drawn one pixel lower than S1 in the stock (and `industry_01_11` one right
  and one low)? Maybe the on and off pictures of a switch are different sprites. Low priority, invisible at normal scale.   (noted by: interior spec writer 2026-11-04)
- [render.overlays.container.001 / R-tv-overlay] Which televisions get an overlay sprite (tile index plus 16: four of eight in seven buildings), and when?   (noted by: interior spec writer 2026-11-04)
- [render.overlays.order.001 / R-overlay-order] Draw order of the overlay sprite against the first attached sprite, and the alpha factors (V1, V2 of `overlays.md`), are source only:
  needs a scene with a shelf (overlay sprite) that also has an attached grime sprite, and a faded host.   (noted by: interior spec writer 2026-11-04)
- [data.maps.spawnpoints.draw.001 / S4] Edges the spawn draw (`crates/data/src/maps/spawn_draw.rs`) had to choose, all unmeasured:
  (1) which block `{position = "center"}` draws from (the spec says "the 32 by 32 block at the centre cell"; the engine takes the
  block's south-west square from the caller); (2) whether a `SpawnPoint` option of blanks only, or the default padded with blanks
  (`" 0,0,0"`), counts as unset (engine: blanks only and exactly `0,0,0` are unset; a padded default is the valid point 0, 0, 0);
  (3) whether parts such as `1.5`, `+3` or numbers beyond 32 bits are whole numbers (engine: optional sign and digits that fit
  32 bits); (4) the order of profession lists inside a region for the list of all points (engine: profession names sorted, which
  decides which single point the quirk leaves out of the fallback draw); (5) what a player gets when no region has a point
  (engine: square 0, 0, 0 on level 0); (6) whether half of an odd safehouse height or width rounds down (engine: whole division);
  (7) a drawn point that gives no square (not a table, no `posX`): engine treats it as no point and goes to the fallback list.
  (noted by: implementer session 2026-11-04)
- [data.animsets.format.001 / X1 to X5] Edges of the XML inheritance the reader (`crates/data/src/animsets/`) had to choose; the
  reference tool `tools/oracle/pzxml_inherit.py` and the spec differ or are silent: (1) an element key: the reference names an
  unnamed element `node_<position>`, so a child named `node_0` finds the parent's unnamed element at position 0, while X4 says a
  parent element without a name is never found by name; the engine follows the reference; (2) a file named by `x_include` or
  `x_extends` that is not in the install (27 stock anim set files extend files that do not exist: `player/actions/RackRifle.xml`
  and others): the engine fails the file like an unreadable one (the reader sees nothing), which is what the reference does; does
  the original skip the missing parent and keep the file, or fail it?; (3) a ring of files (the original would not end): the engine
  fails every file of the ring; (4) whether file ids compare ignoring case (engine: exactly) and whether a blank `x_include`
  or `x_extends` names nothing (engine: yes).   (noted by: implementer session 2026-11-04)
- [data.maps.zones.001 / Z1a] An entry of `objects.lua` with a missing or non-number field makes the shipped loader raise a Lua
  error that ends the registration of the rest (source only, unmeasured); the engine skips the entry. Measure with a scratch
  map folder before the zone harness exists?   (noted by: spec writer session 2026-11-04)

- [render.* / step 8.2 first pass] Open rendering questions the first pass could not settle (spec/render/*.md). Written
  by the spec writer for the next spec writer (not asked by an implementer):
  R-flat: how sprites with no entry in `tileDepthTextureAssignments.txt` (floors, ground cover, vegetation, roofs) are ordered
  against objects and characters (flat depth per tile? the floor layer?); R-sametile: whether the same-tile list order rule holds
  for every depth picture and for objects with a height; R-items: floor items (position, height on a surface, order against
  furniture and characters; a placed item at a height falls to the floor within seconds in the scene, so measure with items at
  rest); R-shadow: the blob shadow's size and alpha, shadows of walls and trees, corpses; R-jumbo: the drawn extents of the
  jumbo tree sprites (384 by 512 and 896 by 1024 frames: top edge matches, other edges are cut by the fade; needs a scene
  with the player far from the tree); R-colour: ANSWERED 2026-11-03 (final pass, `spec/render/final-pass.md`); R-windowalpha: why windows have targets 0.1, 0.308, 0.412; R-fadespeed: a timed
  scene for the fade step constants (0.07 up, 0.02 down per frame, tree 0.045 per 30th second) and the open-door target 0.6;
  R-tree: the tree fade area, with a background frame so the tree's alpha can be solved; R-cutaway: the exact selection of the
  cut-down walls (per wall segment, with the peek-through-window variants and multi-room buildings); R-lightobjects: how dark
  objects are in unseen squares; R-night: night, dusk and light sources (client-side climate overrides do not change the
  light; the server's clock probably has to); R-fullbright: a way to see the whole scene with lighting (answered in part: the scene key `look_around` of the screen oracle
  leaves only the shadow behind obstacles black, `spec/render/lighting.md` Li5); window sizes other than 16 to 9; the
  hide-roof rules for a player on level 1 inside a building; stairs, water, snow, rain splashes, fog, the world map and the
  mouse-over highlights.   (noted by: spec writer session 2026-11-03)

- [render.* / M1 first slice, implementer] Behaviour questions from the first offscreen renderer (what should happen; the
  numbers are in `tools/parity/render_scene/README.md` and the roadmap log):
  R-depthmodes: ANSWERED 2026-11-03 for the 187 palette pictures (d is the grey, not the index: `spec/render/draw-order.md` D2). Still open: the
  27 grey-alpha pictures, the 3 colour pictures and the one grey picture (the renderer takes the red or grey channel and treats alpha 0 as
  "not drawn"), and what a palette whose entry 0 is not black (`DEPTH_furniture_seating_indoor_01`) means.
  R-flat (provisional rule in use): sprites with no depth picture (and jumbo trees, whose frame is not 128 by 256) are
  placed on the ground plane of their tile: key = x + y + 2 z + (rows below the north corner) / 32, clamped to 0 to 2.
  R-seen: partly answered 2026-11-03 (`spec/render/lighting.md` Li5): the black is squares never inside the view cone; the scene key `look_around`
  does not clear the far ones, a long dwell at the place does (old g1 shots); needed: a warm-up that makes every square in the window seen. R-roofhistory: ANSWERED 2026-11-03 (draw-order A1: a never-faded roof is at alpha 1.0; the return speed is still R-fadespeed). R-erosion: ANSWERED 2026-11-03 for the start of a world (`spec/render/erosion.md`).
  R-extrabuilding: the stock listings of `r_doorway` and `r_indoor` hold a wooden
  structure (floor, `walls_exterior_wooden_01_25`, door and frame) at 10694 to 10698 / 9378 that neither the map files nor the
  `world_region` golden have. R-cutaway-drawing: how a cut wall is drawn (a stub sprite, a clipped sprite, which height), not
  only which walls are cut.   (noted by: implementer session 2026-11-03)

- [render.* / 2026-11-03 spec writer, depth, final pass, erosion, lights] Open points left by the revision (spec/render/*.md):
  R-chardepth: how a character's depth is formed against tiles (the first rule was withdrawn; with the corrected depth reading no
  linear key separates the 20,637 overlap pixels of the player and a wall piece; a clean experiment needs the character without
  its shadow and walls on both sides, or a different object). R-zoomfilter: the sampling of tile sprites at zoom factors other than 1.0
  (zoomed out a filtered read fits better than nearest, zoomed in no variant fits as well). Implementer 2026-11-03, still open: our choice is
  premultiplied bilinear with the quad left where projection Z2 puts it; measured on the r_zoom wall piece (interior eroded by 3, pixels both
  frames show, mean absolute error of 255 against the stock frame): zoom 0.25 / 0.5 / 0.75 / 1.0 / 1.25 / 1.5 / 1.75 / 2.0 / 2.5 is 3.11 / 2.83 /
  2.02 / 0.30 / 1.83 / 1.83 / 1.96 / 1.20 / 2.26 (nearest: 3.08 / 2.95 / 2.60 / 0.30 / 2.69 / 2.83 / 2.90 / 2.54 / 3.36; bilinear with the corner
  rounded: 1.41 at 1.25, 1.70 at 1.5, 1.63 at 1.75 but worse at 0.75 and 2.5). A rule that snaps in some zooms and not in others, or the
  stage that makes the zoomed-in frames differ from every variant, is not known. R-ui: whether the UI is drawn after
  the final pass. R-erosion-table: the position-fixed numbers of erosion (per-square number, soil class, noise) are tables and noise
  functions the oracle can only see through their effects; for exact squares the implementer needs them (decision: a Track P
  module that carries the tables, or statistical parity only). R-erosion-calendar: the season calendar for years other than 1993
  (boundaries are noise of the year). R-erosion-clock: the client's season object reads different days in different runs of the same
  default world (128 of 139 against 86 of 142) while the pictures always match 86 of 142. R-erosion-walls: wall cracks, vines, street
  cracks, flower beds and the growth after the start beyond one point (clock 90). R-fadespeed and the others of the first
  entry are unchanged.   (noted by: spec writer session 2026-11-03)

- [data.evolvedrecipes.parse.001 / data.fixing.parse.001 / data.timedactions.parse.001 / data.models.parse.001 /
  data.sounds.parse.001] Engine probe `scripts` for harness `data_scripts` (format in
  tools/parity/data_scripts/README.md); until it exists the harness is `named_only` in tools/parity/runner.toml. Two
  engine-side points the specs fix by measurement: a fixing without `Require` makes `FixingManager.getFixes` fail for
  every item (fixing F10), and a sound defined twice is replaced, not merged (sounds S7).   (noted by: spec writer
  session 2026-11-03)
- [gameplay.cooking.evolved.001 / gameplay.fixing.repair.001 / gameplay.muscle.strain.001] Not specified yet: adding an
  ingredient to an evolved recipe, repairing with a fixing, muscle strain from a timed action (Track P candidates).
  (noted by: spec writer session 2026-11-03)

- [data.items.display.001] Do mod `ItemName.json` files change item display names on a client with mods? On the
  dedicated server they do not (item-derived-properties N2).   (asked by: spec writer session 2026-11-03)
- [data.items.parse.001 / I7] An item `Tags` element that names no registered tag adds no tag, but I7 says the Lua view
  of the set then holds a null element in its place (its size counts it). How does the items dump encode that element
  (a JSON null inside `{"set":[...]}`, or nothing)? The engine leaves it out; no stock item has one.   (asked by:
  implementer session 2026-11-03)

- [data.texturepacks.format.001] 143 sub-texture names occur in more than one stock texture pack (spec
  texture-packs C8). Which one does a lookup by name give the client? Needs a client oracle or a decision to read
  the source only.   (noted by: spec writer session 2026-11-03)
- [data.tiles.props.001] Deferrals L3 (47 sprites edited by the shipped start-up Lua) and L4 (90 sprites added by
  erosion lookups) in tools/parity/data_tiles/scenario.toml need the owner's acceptance.   (noted by: spec writer
  session 2026-11-03)


- [data.maps.lotpack.001 / P8] Mod maps whose `map.info` lacks `fixed2x=true` get their tile names renamed through a
  fixed table of old to new names. No stock folder needs it; specifying the table needs a measured list (an
  experiment with an old-format mod map) or a decision to leave such maps unsupported.   (noted by: spec writer
  session 2026-11-03)
- [data.maps.folders.001 / D5] When a map folder name exists both in the install's `media/maps` and in an enabled
  mod's (or in two mods), which one does the `Map` setting load? The engine looks in the mods first, later-loaded
  mods first, then the install. Also unspecified, with the engine's choice: a square's tile number outside the
  cell's tile table places nothing for that tile (like P6); a building record's room number outside the cell's room
  list is skipped; a building without rectangles has empty bounds and enters no chunk.   (asked by: implementer
  session 2026-11-03)
- [data.maps.zones.001] Zone registration is shipped Lua calling engine functions; a `zones_dump` harness (every zone
  of the server's lists and the zones at a square grid) is proposed for when the shipped Lua runs on our runtime.
  Owner decision wanted: harness now with an engine-side routing table, or wait for phase 6.   (noted by: spec
  writer session 2026-11-03)

- [data.evolvedrecipes.parse.001 / L1] Item `EvolvedRecipe` lists: L1 says the `;` entries are not trimmed one by
  one, but item-scripts I6 trims every list element and refuses an empty one. They differ only for text such as
  `Soup:1 ;Stew:2` (a space before the `;`) or `Soup:1;;Stew:2`. Which is right for this key? The engine follows I6
  (trim, refuse empty elements) and then reads L2 on each element.   (asked by: implementer session 2026-11-03)
- [data.fixing.parse.001 / F4] `Require` with empty pieces (`Base.Axe;;Base.Saw`, `Base.Axe;`, or `Require = ` with
  no text): is an empty piece an item of the required list? The engine appends every piece between `;` as written
  (trimmed), empty ones included, so `Base.Axe;` requires the item `` as well.   (asked by: implementer session
  2026-11-03)
- [data.timedactions.parse.001 / T3, T4] `muscleStrainParts` with empty pieces (`Hand_L;;Hand_R`, `;`, `Hand_L;`):
  does an empty piece count as a body part for `hasMuscleStrain`? The engine skips blank pieces, so `;` alone is no
  part.   (asked by: implementer session 2026-11-03)
- [data.models.parse.001 / M4] The id of an attachment when the header has more than one word after `attachment`
  (`attachment A B`) or separators other than one space. The engine takes the first word as the id and ignores the
  rest.   (asked by: implementer session 2026-11-03)
- [data.sounds.parse.001 / S4] Clip keys `reverbFactor` and `reverbMaxRange` are said to remove the sound when they are
  not a number (source only, no Lua view). The engine does not read these keys, so such a sound loads. An experiment
  with an invented sound would settle it; until then a mod with such a value differs.   (asked by: implementer
  session 2026-11-03)

- [data.vehicles.parse.001 / data.vehicletemplates.parse.001 / data.scripts.misc.001] Engine probe `scripts` must also write
  the lines of the kinds added to harness `data_scripts` on 2026-11-03 (README format): `vehicle` and `vehicle_template`
  (the part lists need the vehicle object's view, spec vehicles T4), `mannequin`, `sound_timeline`, `animation_mesh`,
  `physics_shape`, `clock`, `engine_rpm`, `runtime_animation`, `ragdoll`, `physics_hit_reaction`. Engine-side points the
  specs fix by measurement: the stock keys `brakingForce`, `frontEndHealth`, `rearEndHealth`, `seatNumber` are NOT read
  (vehicles V8: every stock vehicle's front and rear end health is 100); the block reader skips the character after a
  closing brace (script-kinds S10); a top level vehicle entry without a value removes the vehicle (vehicles G3);
  copying a passenger from a template loses its positions' area (vehicles P4).   (noted by: spec writer session 2026-11-03)
- [data.traits.parse.001 / data.professions.parse.001] OWNER DECISION NEEDED: `getDescription` of a trait or profession
  is rewritten by the shipped Lua when the game boots (character-definitions C10), so the oracle's value can only be
  matched once the Lua runs on the engine (phase 6). Accept a deferral of `getDescription` for the `trait` and
  `profession` lines (closes in phase 6, like data.tiles L3) and add the two kinds to `[compare] kinds` of
  tools/parity/data_scripts/scenario.toml? Until then the two kinds are in the golden and the rule checker only.
  (asked by: spec writer session 2026-11-03)
- [data.scripts.misc.001] Ragdoll scripts (66 blocks; the 24 `*_anchor` blocks are not in the script table and are used by
  the physics step) and physics hit reactions (10 blocks) are only listed (names, versions); their values (joint
  limits, body dynamics, impulses per body part) are not specified. They belong to the physics work (phase 5).
  Clocks, physics shapes, animation meshes, engine RPM tables and runtime animations are specified from the source only
  (small-kinds): an oracle could read them only through a client or through the physics and sound systems.
  (noted by: spec writer session 2026-11-03)
- [data.vehicles.parse.001] Vehicle sounds, the siren and the values listed under "Not visible to Lua" in
  spec/data/vehicles.md are source only. A client oracle (screenshots or audio) could check them in phase 8; the engine
  needs them only for sound, physics and rendering.   (noted by: spec writer session 2026-11-03)

- [protocol.names.001] packet-ids.tsv labels each of the 303 packet type ids with plain words derived from the declared
  type names (for example "player update reliable"). Is that acceptable for the clean-room rule against names from the
  decompiled source, or should the labels be rewritten from behaviour once each type is specified? The ids themselves
  are the wire interface.   (noted by: spec writer session 2026-11-03)
- [protocol.transport.001] Not observed: how the stock server resends a reliable frame (timer, backoff), when it
  sends a NAK, the idle timeout that drops a silent client, how it reacts to an unknown reliable index, an ordering
  gap or a split piece count of 0 or above 12, and the exact payload size at which a message is split (between 1,298
  and 1,799 bytes). A lossy-link run (a proxy that drops or delays datagrams, `tools/protocol/proxy.py` extended) would
  answer them.   (noted by: spec writer session 2026-11-03)
- [protocol.login.details.001] The connection-details download carries the sandbox options, game time, erosion
  configuration, initial global objects, a reset id, two plant names and the world dictionary (item and sprite id
  tables) after the server options; they are 129,268 of 133,350 bytes and are not specified. The world dictionary is
  needed by any server that wants to talk to the stock client.   (noted by: spec writer session 2026-11-03)
- [protocol.save.001] Saved structures nested in packets without length prefixes: character description, worn items, human
  visual (character creation, connected player), body damage, stats, nutrition (packets 167, 168), experience (172), the
  inventory item save (tables, containers) and the map chunk body (packet 40 after its 17-byte header). Each needs its
  own spec before the packets that carry them can be fully decoded or produced.   (noted by: spec writer session 2026-11-03)
- [protocol.client.authority.001] Which client-sent values the server accepts as authoritative (position and speed
  in player updates, hits, loot) is not measured; the packet layouts are specified, the validation rules (anti-cheat
  checks, rate limits) are not. Needs a scenario that sends out-of-range values to the stock server with
  `login_probe.py` extended past the login.   (noted by: spec writer session 2026-11-03)
- [protocol.checksum.001] How are the three 32-character digests in the checksum packet computed (which files, in which
  order, which hash)? An implementer can answer "all ok" as the server, but a client that must pass a stock server's
  check needs the algorithm.   (noted by: spec writer session 2026-11-03)
- [protocol.malformed.001] (implementer, Rust codec) How should a receiver treat malformed field values inside an
  otherwise well-formed packet: a string whose bytes are not valid UTF-8, a list count below zero, a boolean byte that
  chooses which fields follow but is neither 0 nor 1, a Lua table type code that is not specified (inventory item,
  dead body)? The Rust codec keeps such a packet as raw bytes (undecoded) and does not repair it. Please give the
  observed behaviour of the stock server and client (dropped, kicked, repaired).
- [protocol.transport.002] (implementer, Rust codec) How many pieces may one split message have, and what does a
  receiver do with a split piece whose count is 0, whose index is not below the count, or whose count differs from the
  other pieces of the same message? Only counts up to 12 were seen. The codec rejects those pieces and bounds a message
  at 1,024 pieces as a memory safety limit that has no spec source.

- [data.vehicles.parse.001 / data.vehicletemplates.parse.001 / data.traits.parse.001 / data.professions.parse.001 /
  data.scripts.misc.001] Done by the engine (2026-11-03): the probe `scripts` writes all the lines above except
  `ragdoll` and `physics_hit_reaction`, which stay in `pending_kinds`; the `getDescription` deferral for `trait` and
  `profession` is in tools/parity/data_scripts/scenario.toml (the engine writes the text before the Lua rewrite,
  C5). The two older questions on the probe lines and the owner decision can be removed. Edge cases the specs leave
  open; the engine's choice is in brackets, none is visible in the stock scripts or the golden:
  (1) vehicles L1 says a lightbar block with an entry "enables the siren", but `getHasSiren` stays false for the stock
  vehicles that have such a block and take it from `hasSiren` only [the block adds the `lightbar` part and leaves
  `getHasSiren` alone; is there another visible effect?];
  (2) vehicles V9a "every wheel": the stock burnt vehicles show that crawl-through wheels keep their radius and offset
  [only the `wheel` list is scaled]; a `crawlThroughWheel` block without an id [fails the vehicle like a `wheel` without
  one, V9d];
  (3) vehicles G3 blank entries: `lua { a = 1,, }` has an empty entry without `=` [an error, like any lua entry without
  `=`; in other nested blocks a blank entry is ignored];
  (4) vehicles T3 `soundMap` with two spaces between the words [three pieces, ignored]; `canAttach`, `zombieType` and
  `itemType` with an empty piece at the end (`A;`) [empty pieces at the end are dropped, those in the middle kept;
  `specialKeyRing` drops all empty pieces];
  (5) vehicles V19/V20 a template that copies or pastes itself [`template =` of a template being read is an unknown
  template; `template!` of a template being pasted removes the vehicle];
  (6) vehicles G2 and script-kinds S10 say the skipped character applies to every kind read with the generic block rules:
  models are now read that way (E29 model run equal); sounds, timed actions and the module level of the item files are
  not [unchanged]; and in a vehicle a `}}` that leaves a block open at the end of the text [the open blocks are closed
  at the end and the vehicle loads];
  (7) character definitions: a `UIName` entry missing [empty label]; `GrantedTraits` naming an unregistered trait
  [kept as written]; two blocks of one name [the later replaces the earlier]; the exclusion closure C7 looks up the
  granted trait definitions among the definitions created so far [reproduces all 97 stock lists];
  (8) small kinds: engine RPM table with a key other than `VERSION` at the top level [ignored], with no `VERSION`
  [fine], repeated [starts again]; runtime animation names "compare ignoring case" [exact names], a repeated one
  [starts again], a number that does not read in a command [0]; clock `textureInfo` with a count other than four
  numbers [unchanged], blank [four NaN], `rgba` and `handOffset` with another count [unchanged / 0 0 0];
  (9) which of `mannequin`, `soundTimeline` and the other seven kinds take `Enabled`/`DebugOnly` [all seven do, K1].
  (asked by: implementer session 2026-11-03)
- [data.options.sandbox.001] Do you want the load-bearing bugs kept bug-compatible? Three measured behaviours look like mistakes of the original: a sandbox file value that is a Lua number 0 or 1 is rejected for boolean options (all values go through text); the VERSION-below-6 day length upgrade has no effect; a mod option whose name has two dots makes the saved server file unloadable. The spec states them as the rules; an engine author may want a decision on whether to match them.   (asked by: spec writer session 2026-11-03)
- [data.options.client.001] The `language` default on a real client, the macOS-only options and the real client's first `width`/`height` need a graphical client run; only the dedicated server's file was measured.   (asked by: spec writer session 2026-11-03)

- [data.clothing.outfits.001 / O13] Zombie outfit choice and appearance seeding are not in the appearance specs: how a zombie in a
  zone gets its outfit (zone definitions table `ZombiesZoneDefinition`, the random outfit pickers O13), how the outfit random
  generator is seeded per zombie (persistent outfit ids) so that the same zombie always looks the same after a reload, and how
  appearance is saved and synced. Needs a spec writer with a zombie spawning oracle (server `addZombiesInOutfit` and a world
  with loaded cells); the server explore scenario here only had a survivor description to dress.
- [data.hair.styles.001 / H10] Hair and beard growth (120 and 480 hours, sleeping time) is source only: it needs a player
  character. Reproduce with a server player or the screenshot oracle before the implementer relies on the numbers.
- [data.hair.styles.001 / H8] The sorted lists `getAllHairStyles`, `getAllBeardStyles`, `getAllVoiceStyles` sort by the translated
  text, so the engine needs `getText` with the shipped `Translate/<language>/IG_UI.json`; confirm that the language of a dedicated
  server is the one the owner wants for parity (the oracle used English), and what the sort does for a language whose
  texts are missing.
- [data.clothing.items.001 / I7] 209 of the 1,812 stock `textureChoices` names (for example `bk\f_hair_*`) do not resolve to a loose
  texture or a texture pack sub-texture by the rule "media/textures/<name>.png"; are they unused leftovers or does the texture lookup
  have another search path (needs the client oracle or a render spec; the server cannot see textures).
- [data.clothing.outfits.001 / G2] A mod's `common/media/fileGuidTable.xml` is merged before its version table (source only); and the
  consequence of a guid or path occurring in two mods' tables (the later wins for both lookups, G3) was measured only inside
  one mod and with a mod redeclaring a game path. Test two mods that declare the same new path before relying on it for load-order
  rules.
- [data.clothing.items.001 / O9] `m_SpawnWith` guids always get the prefix `game-` even for a mod's outfit (measured), so a mod item
  cannot spawn another mod item that way. Confirm with the owner that parity wants this limit kept (it looks like an original
  defect) or fixed behind a toggle.
- [data.misc.formats.001 / S4] SpritePaddingSettings.xml: do the capitalised `ZoomedIn`/`NotZoomed`/`ZoomedOut` elements of the stock `IsoPadding` group take effect (the reader's class names that group's fields without explicit element names)? Only matters for the older, non-default floor renderer; needs a client oracle run with the chunk renderer switched off, or can be left (the default renderer ignores the file).   (noted by: spec writer session 2026-11-03, agent E)
- [data.misc.formats.001 / client-only rules] Tracer drawing (T5), font metrics (N7), font search and size rules (N3, N4), shader file names and old-GL rewriting (H1 to H3), gamepad loading (G2) and text mesh resolution (M1) are source only because the dedicated server shows none of them. Decide whether a client oracle run (one run per rule family: a scripted shot with a recorded frame, `MeasureStringX` and `getFontHeight` values from the client for a list of strings, the shader program build log) is wanted before the implementer relies on them. The FMOD event list inside the banks was not extracted (no server view of events).   (noted by: spec writer session 2026-11-03, agent E)
- [data.mods.layout.001 / E4] A `require` cycle between two mods crashes the original at start (stack overflow, measured). Confirm the engine should reject the list with an error instead of copying the crash (recorded as a known difference).   (noted by: spec writer session 2026-11-03, agent E)
- [data.mods.layout.001 / D3, V1] Two mod folders with one id, or two version folders with the same number (`42` and `42.0`), are resolved by the operating system's directory order in the original. Decide the engine's order (suggested: sorted by folder name, case-insensitive, so a run is repeatable) and list it as a known difference.   (noted by: spec writer session 2026-11-03, agent E)
- [data.mods.layout.001 / E2] `require=a, b` (a blank after the comma) is judged available but is never enabled in the original, because the dependency lookup does not trim the piece. Keep this (parity) or trim and list it as a known difference? Mods written with spaces after the commas exist in the wild and silently fail in the original.   (noted by: spec writer session 2026-11-03, agent E)

- [data.clothing.outfits.001 / G2, X8] Unmeasured edges of the shared XML loader and the guid table; the engine's choice is in brackets, none is exercised by the harness. (1) A `fileGuidTable.xml` whose root is not `fileGuidTable`, or an entry without a `path` or a `guid` [adds nothing]. (2) An `x_extends` value that is neither a guid of the table nor a file that exists [the file is read as if it had no `x_extends`]; the relative path is taken from the extending file's folder and found in the same source, else in the latest source that has it; a guid is tried before a path [guid first]. (3) An `x_extends` or `x_include` loop [stops after 64 steps / an include reads the other file raw]. (asked by: implementer 2026-11-03)
- [data.hair.styles.001 / H3] An `alternate` element that has a `category` equal to the asked one but no `style` attribute [treated as not matching; the next alternate or the style's own name is used]. (asked by: implementer 2026-11-03)
- [data.hair.styles.001 / C2, C4, C6] Unmeasured edges of the hair definition tables. (1) A chance number with a fraction (`Bob:12.5`) [cut to the whole part, then added up]. (2) The text `random` in another case (`Random`) [only `random` exactly is the redraw; `null` is any case as the spec says]. (3) A `haircutColor` entry that is not three numbers [the common colour drawn first is kept; the table still reads]. (4) A `null` entry in a `haircutColor` list [the common colour drawn first is kept]. (5) A chance list that cannot be read (C2: breaks the reading of the whole table) [the outfit table holds no rows for the run; the error is returned to the caller]. (6) A hair draw for an outfit name that does not exist [the engine API draws like any outfit name; the original's character keeps its previous hair colour when dressed in an unknown outfit (golden `colour ZzO_HairE`), which needs a character object]. (asked by: implementer 2026-11-03)
- [data.clothing.outfits.001 / O6] (1) Body location ids compared with the item script's `BodyLocation` or `CanBeEquipped` text: case sensitive [exact]; an item whose location is not in the group is not worn [skipped]. (2) A later item script with a clothing item name but no location [replaces the earlier script, so the clothing item gives no item]. (asked by: implementer 2026-11-03)

## Answered (2026-11-03, spec writer; pointers only)

- xpAward `z:`: a failed first read in the dump, not game behaviour (craft-recipes R6; goldens re-recorded).
- Energy without `Color`: fluids.md E1 (white; a `Color` without three parts changes nothing).
- `getExistsAsVanilla` of entity recipes: craft-recipes N3 (follows the last file read, like `isVanilla`).
- `getItems` and per-item amounts: craft-recipes L3 (names only).
- Tags without a measured hash: craft-recipes T2, T3 (all 464 registered tags have a value; generator rule).
- Linking errors V2, V4, V6: craft-recipes V7 (refuse to start the world, naming the recipe).
- C6 Durability `Material` names: item-derived-properties C6 (27 names, case-sensitive).
- Item fluid container filters and initial amount: item-derived-properties C5a, C5b.

- Vehicle block reading, `template` and `template!`, part merging, finishing (scale), crawl offsets: spec/data/vehicles.md.
- Traits and professions: spec/data/character-definitions.md. Mannequins and sound timelines: spec/data/small-kinds.md.
  The note "vehicle scripts index getters raise an uncatchable error" (previous scripts_dump note): vehicles V31.

- [data.items.recipelists.001] The six recipe-derived item values: spec/data/craft-recipes.md U1 to U7 (also corrects
  the item-derived-properties "Deferred" note on ResearchableRecipes names).

- Q-registry: spec/data/item-derived-properties.md R1, R2 (registry id), R3, R4 (script version).
- Q-display: item-derived-properties N1 to N5.
- Q-merge-keys: spec/data/item-scripts.md M5a.
- Q-layout: item-scripts.md Files and order 5 and grammar rule 12.
- Q-clamp: item-scripts.md I5.
- SoundParameter shape: item-derived-properties D21; `item-key-kinds.tsv` corrected to `other`.
- Which keys treat `null` or blank as no value (I1): item-scripts.md I1.
- I9 module prefix and `Base.null`: item-derived-properties D16 to D18.
- `Key=` and `Key==`: item-scripts.md grammar rule 9 (also: text after the last comma is dropped).
- Mod file replacing a base file, order and case: item-scripts.md Files and order 4.
- Type-dependent defaults (isSpice, isKeepOnDeplete, isDisappearOnUse, isSurvivalGearLoot, isMedicalLoot):
  item-derived-properties D6, D7, D12, D13.
- Moveable weight (`Base.Antlers_Wall`): item-derived-properties D22, D23 (deferred).
- `LearnedRecipes` lowercasing: item-scripts.md I9 (kept as written; the scripts differ).
- The 25 properties not produced: item-derived-properties (D1 to D22, C1 to C7) and its "Deferred" table.

## Answered (2026-11-04, spec writer, render pass: cut-away walls, vision)

- R-cutaway (which walls are cut), R-roofhistory (why the house south of the player has no roof in old and fresh runs), R-windowalpha (0.1, 0.308, 0.412 and the rest are
  the distance formula), R-cutaway-drawing (the stub is a mask block of `wallcutaways.png`), the door target 0.4 or 0 and the other targets on cut squares: spec/render/cutaway.md C1 to C14
  (flags exact, 356 of 356 inside and 540 of 540 outside). R-fadespeed: C16 (windows 0.07 m up and 0.02 m down per frame, roofs; trees source only). R-ui: the user interface is drawn after the
  final pass (source order of the frame: world, final pass, floating text, UI; the 204 of the error box equals 0.8 times 255, which the pass would have made 205).
- data.texturepacks.format.001: ANSWERED (texture-packs C8: the pack loaded first wins; 119 of 143 decided by the client's lookup). The 209 unresolved `textureChoices`: 8 hair names with a `bk\` prefix that the lookup never finds (clothing-outfits I7).
- Still open from that pass: R-cutaway-pixels (the picture of the cut stub to the pixel: the colour test cannot separate mask blocks on busy backgrounds), R-cutaway-outline
  (the dark outline of the stub), R-cutaway-peek (the player at a window or in a doorway: C8 is source only), R-los-state (the open or closed state of doors and curtains is not in the
  object listing; add per object `isOpen` to the client mod to finish the model of vision.md), R-los-native (the native line test and the cone), R-tree (stencil area of the tree fade),
  R-chardepth (characters.md CH2 formula untested), R-shadow (CH3 untested), R-zoomfilter and night (not touched in this pass).

## Owner decisions (2026-11-03; recorded by assistant; the questions above stay open until a spec answers them)

- data.tiles.props.001, L3 and L4: deferrals stay accepted (the scenario file already records the acceptance). L3
  closes when the shipped Lua runs on our runtime (phase 6); L4 closes with erosion (phase 5). Re-run the harness
  with the deferrals removed at that point.
- data.maps.zones.001: no harness now. Write `zones_dump` when the shipped Lua runs on our runtime (phase 6).
- data.animsets.format.001 / data.actiongroups.format.001: ANSWERED 2026-11-04 (spec writer): the inheritance rules
  X1 to X4 are confirmed through the street file, which goes through the same routine (E55); the trees themselves have
  no oracle view; the harness is structural (spec/data/anim-sets.md, "What is left"). A client run with
  `getAnimationDebug()` could still confirm node selection; not run.
- data.maps.lotpack.001 / P8: old-format mod maps (no `fixed2x=true`) unsupported until a mod needs them. Known
  difference, to list in the release notes. Revisit if the mod compatibility run (step 6.4) finds one.
- data.maps.basements.001 / B6: SUPERSEDED 2026-11-04 (spec writer): placement is exact, a function of the seed text
  (55 saved worlds and E52 reproduced); the engine can place exactly the original's basements for a seed. The
  owner's earlier decision (statistical) may now be changed to exact (map-extras B6, tools/oracle/pzmap_basements.py).
  Saves made by the original keep their own placement (read from the save).
- Decision (2026-11-03, assistant under the owner's standing "whatever you think is best if parity holds" delegation;
  owner may overrule): trait and profession `getDescription` is deferred in the `data_scripts` harness, same class
  as the accepted tile deferral L3. The shipped Lua rewrites it at boot, so the engine matches it when the Lua runs
  (phase 6). Add the `trait` and `profession` kinds to the harness with that one deferral, closes_in phase 6. No
  other field is deferred.
- Decision (2026-11-03, assistant under the owner's standing delegation; owner may overrule): protocol.names.001. The
  packet type ids and field layouts are the interface; the labels in `packet-ids.tsv` are ours. Keep the plain-word
  labels for now, but they derive from declared type names, so the release audit must replace any label that still
  mirrors the original's naming with our own wording. Code in `pz-protocol` uses the labels, not source names.
- [data.entities.components.001 / C5] The Lua print text of a CraftBench's `getFluidInputChannels()` set is unreliable for sets of more than one
  channel (E32 printed `[NO_CHANNEL,Channel_Red]` for `Channel_Red;Channel_Blue`); stock uses no channels. Is a harness comparison of the
  printed text needed?   (noted by: spec writer session 2026-11-03)
- [data.translations.001 / L2, L3, R1] Languages with a `base`, a language folder supplied by a mod, and a `language.json` with a bad `version` or no `language_name` could not be tried: the dedicated server reads its language list before the mods are active and no Lua function re-reads the list. Is a client-side oracle run (step 8.2a) wanted for them, or is the source-only rule enough while no stock language uses `base`?   (noted by: spec writer session 2026-11-03)
- [data.translations.001 / M3] Mod translation files reach the tables on a client after the mods are chosen (source only: the server needs a second `Translator.loadFiles()`). Is one client observation of a mod `ItemName.json` and `UI.json` wanted before the engine relies on it?   (noted by: spec writer session 2026-11-03)
- [data.translations.001 / X4] The formatting fallback (X4) was fixed from many measured forms but the full set of Java format specifiers is large. Should the engine implement the whole Java format language for `getText`, or only `%%`, `%n$s`, `%s` plus the measured failure results? Mods can write anything; the shipped data uses only the first three.   (noted by: spec writer session 2026-11-03)
- [data.radio.data.001 / G9] The radio line effect codes (`BOR+1`, `PAN+1,FEA+1`, `RCP=<recipe>`) are passed through untouched by the loader and interpreted by shipped Lua (`ISRadioInteractions`). They need a spec of their own (what each code changes, how often) when the Lua does not run unmodified. Also not specified: when a channel airs its lines (script day, stamps, air counter) and the saved radio state. Which of these is wanted next?   (noted by: spec writer session 2026-11-03)
- [data.radio.data.001 / R1] The advert segment draws were measured as 74% (an advert) and about 49.5% (before the broadcast) from 1,234 eligible stock broadcasts; whether the segment itself is uniform over the advert script's broadcasts was not measured. Is a distribution check of which segment is chosen needed for the harness?   (noted by: spec writer session 2026-11-03)
- [data.options.sandbox.001 / V1, data.options.server.001 / I3] Does number text with blanks around it (`" 5"`, `"5 "`) count as a number for integer, enum and double options? The engine trims blanks (the usual text-to-number rule) because nothing was measured; boolean words with blanks are rejected as measured. (asked by: implementer 2026-11-03)
- [data.options.sandbox.001 / F3] A positional key (`[1] = 5`) inside a named table of the `SandboxVars` file (`ZombieLore = { [1] = 5 }`): does it fail the load as at the top level (E40j), or is it ignored? The engine fails only on top-level positional keys. (asked by: implementer 2026-11-03)
- [data.options.client.001 / C5] A colour list with more than three numbers (`1,0,0,1`) and an array option given an empty list for colours (blank value): is the list cut to three, rejected, or filled with 1.0? The engine cuts to three and fills a blank colour with 1.0,1.0,1.0. (asked by: implementer 2026-11-03)
- [data.options.sandbox.001 / M2] Integer and enum mod options with `min`, `max`, `default` or `numValues` written with a decimal point (`default = 2.5`): skipped or cut? The engine skips the block (whole numbers only). (asked by: implementer 2026-11-03)
- [data.options.client.001 / I6] Two `controller=` lines in one file: does the second replace the first list or add to it? The engine replaces. (asked by: implementer 2026-11-03)
- [data.translations.001 / K3] The spec says `Translator.getMoveableDisplayName` and `getMoveableDisplayNameOrNull` both remove `'` from the name before the lookup, but the oracle (T3 after reload) answers `getMoveableDisplayName("Zz Quote's Name")` with the name unchanged while the `OrNull` form (T6) finds `Zz_Quotes_Name`. The engine follows the oracle: only the `OrNull` form removes `'`. Please confirm and correct K3. (asked by: implementer 2026-11-03)
- [data.translations.001 / X5] A missing key whose own text needs an argument that was not given (`getText("UI_Zz%s")` with no arguments): the engine returns the key unformatted (the found-text rule X4a); not measured. (asked by: implementer 2026-11-03)
- [data.ragdolls.parse.001 / G6, G9] A ragdoll or hit reaction script defined twice where the first definition fails and the second is good: the script is out of the table; does the second definition still add its record to the physics list? The engine adds it (each good definition adds a record whatever happened to the script). (asked by: implementer 2026-11-03)
- [data.scripts.legacy.001 / L2, L4, L6] Does a repeated definition of an `itemFilter`, `fluidFilter` or `uniquerecipe` reset the script first (as `stringList` does) or accumulate? The engine accumulates keys, lists and items; `legacy recipe` appends sources as the spec says. An empty piece in an item filter list (`items = Base.Axe/`) is added as the empty text by the engine. (asked by: implementer 2026-11-03)
- [data.entities.components.001 / C9] A `Resources` blueprint line with a bad piece count or word: the spec says both "fails the entity" (C9) and "a failure there stops the world" (N6, lines turned into blueprints after all scripts are read). The engine reports it as a world-start error and keeps the entity. A fifth piece other than `StackAny` is accepted. (asked by: implementer 2026-11-03)
- [data.entities.components.001 / N4] An entity naming a template that is defined later in the files (or in a later mod): is it found? The engine finds only templates read before the entity. (asked by: implementer 2026-11-03)
- [data.xui.skins.001 / K14] A `Double` style variable with a value that is not a number: `isValueSet` and the shown string? The engine keeps the text and shows `0.0`. A system colour name is looked up in the `color` rows of system-colors.tsv only (not the colour-blind palette `cb` rows). (asked by: implementer 2026-11-03)
- [protocol.login.charcreate.001] The create-player request (packet 5, client to server) holds three saved structures that the spec leaves open; the bot (`tools/protocol/charcreate.py`) writes them from the three stock requests (cap10, cap11, cap12; byte exact) and the stock server accepts the result with other names and professions. Please specify, with oracle evidence: (1) the description part after the profession: 8 zero bytes, the voice, then 4 zero bytes and an i32 that was 0, 2 and 3 in the three requests (what is it?); (2) the worn-item record: location, clothing asset, item type, a tint, two i32 (-1, 0 or 1: base texture and texture choice?) and the tint again; (3) the visual part: a 4-byte head (`2c 95 40 40` for the two women, `3c 95 40 40` for the man), -1, a byte 2 or 3 (skin texture?), 0xff, the style strings (a man has two, "Full" then "GrungeyBehindEars": which is the beard and which the hair?), three 18-byte tables of zeros, the 4-byte mark `00 00 00 06`, and `95 40 40` twice (hair and beard colour?); (4) which trait and profession names are valid and how the server reacts to an unknown one; (5) the answer's 10 bytes before the position (`01 01` and 8 zeros) and the rest of the 3,6xx-byte saved player. Also: the server let a bot reach "fully connected" without ever sending the checksum packet (packet 0) although `DoLuaChecksum` was true; is the check only run when the client sends it?   (asked by: harness author 2026-11-03)

- [data.system.colors.001] The game's colour count function reports 142 while its name list holds 144 colours (explore run `20261103T204312Z-f129c4`, `tests/oracle/entities/probes/colors.lua`). Which two names does the count leave out, and does any Lua read the count? The engine returns the measured 142 and lists all 144 names.   (asked by: implementer session 2026-11-03)

- [data.maps.spawnpoints.001 / S1] The helper `mergeTable` that the stock point files call is run as "a new list with the items of each list in turn" (the result for the four stock maps equals E47 line for line). Its behaviour for arguments that are not lists, and for tables with text keys, is not measured; the engine refuses a non-list argument.   (asked by: implementer session 2026-11-03)
- [time.rates.001] (harness author, 2026-11-04) The game scales its per-update time step by a frame-time multiplier that is smoothed: after a lasting change of the update duration it equals 30 x the duration in seconds (4.5 at 150 ms, 9.0 at 300 ms, 0.5 at 60 frames per second), but one 1 s stall moves it only from 3.0 to 3.14, so the world clock loses the stall (15.5 game seconds per wall second with a 1 s stall every 30 s, against 16.0). Needed from a spec: the exact smoothing (how many updates it averages, any clamp), what the game clock, thirst, hunger and zombie walking multiply by, and the cases where the multiplier jumps (sleep: 120 x). Observations: `docs/design/time-and-determinism.md`, "Measured rates" (server runs `stall1000`, `burn150`, `burn300`, `bot1_sleep`).
- [time.rates.002] (harness author, 2026-11-04) Which client-side rules run once per frame with the multiplier and which per game time; observed: zombie walking distance per wall second and thirst per game hour did not change between 30 and about 2,000 frames per second beyond 2%, while the solo game clock moved 16.07 game seconds per wall second at 60 frames per second and 15.8 at 144 (about 1.5%). Needed: the intended time unit of each client-side rule (combat, vehicles, animation events) so our client step (60 Hz default) and the server's 10 Hz can be chosen per rule.

- [render.erosion.* / 2026-11-04 spec writer research] Status of the erosion open points after `spec/render/erosion-research.md`. R-erosion-table: ANSWERED. The draw table (8,100 numbers), soil table, noise seeds and layers are code constants, readable by the oracle with the debug reflection helpers (server started with `-Ddebug=true`); an independent noise model reproduces 34,176 squares bit for bit and 544 soil classes; the growth decision of plain natural squares matches on 8,647 of 8,648. Recommendation: Track C by extracted tables plus the noise function, no Track P crate; owner decisions open: (a) whether the 90 by 90 table is committed under `spec/data/` or generated from `.local/golden/erosion/`, (b) the engine's solo mode uses the static table (recommended). R-erosion-calendar: ANSWERED (season starts are noise of the year; the model equals the oracle on every date of 1970 to 2060 at all five Temperature settings; `spec/data/erosion-calendar.tsv`). R-erosion-clock: ANSWERED (the client's season object keeps the pre-sync default date, 22 August 2012, which is exactly 128 of 139; the pictures use the server's object). R-erosion-walls: SCOPED, not measured (overlays are invisible in the sprite lists and a fresh chunk has no neighbours; harness steps in the research note, section 5). New: R-erosion-solo (single player draws from a per-world generator, source only, no solo oracle run), R-erosion-zone (season day counts follow the host time zone's spring-forward change; dates do not; Q064), R-erosion-reload (a saved square keeps noise and draw number as bytes; source only; needs a save and load run).   (noted by: spec writer session 2026-11-04)

- [data.erosion.* / 2026-11-04 spec writer, table freeze] R-erosion-table: CLOSED by `spec/data/erosion.md` (engine-facing, exact tier). The draw table of 8,100 numbers is a
  literal list, not the output of any generator (searched: Java's generator over all 2^48 states in three readings, five 32-bit generators over all 2^32 seeds; no hit);
  it is NOT committed (owner decision 2026-11-03): the engine makes it with a local prepare step from the user's own install (stock dedicated server in debug mode,
  one scratch save, 25 seconds), checks its SHA-256, and refuses to run erosion without it. Everything else is algorithmic or a small committed table: the noise
  (public permutation `erosion-permutation.tsv`, layer settings `erosion-noise.tsv`, algorithm R4), the soil table `erosion-soil.tsv`, the choice lists `erosion-lists.tsv`,
  the kinds `erosion-kinds.tsv`, the chances (cosine ramps R21, table kept `erosion-chances.tsv`), the calendar (R42, `erosion-calendar.tsv` as a test aid). Soil classes 0 and
  9 and every choice list are confirmed by 2,900 more chunks (29 server runs; 0 disagreements; all tree and bush slots sampled; plant slots 2 and up are unreachable). The single
  miss of the first report is a natural floor that is not exterior (R11). Clock rule corrected: the time unit is a whole number (28, 72, 144, 288, 720). Registry: Q064 kept-gap,
  Q065 introduced, Q066 kept-gap (`docs/parity/fixes.md`). Still open: R-erosion-solo (needs a solo oracle run), R-erosion-reload (needs a save and load run),
  R-erosion-walls (walls, street cracks, flower beds, wall vines, snow; the harness drops wall vine records and counts them), the `d_generic` category, and an owner decision
  whether a route that reads the draw table without starting the game (the jar's class file) may be used for the prepare step (not specified; opens the jar's code). Next: harness author
  `data_erosion`, then the implementer (order in the spec).   (noted by: spec writer session 2026-11-04)

- [data.erosion.* / harness author 2026-11-04] Cosmetic: the Constants table of `spec/data/erosion.md` counts 464 rows for `erosion-lists.tsv`; the file has 459 data rows (464 lines including the comment lines and the header). All 36 lists equal `rules.json`, so the harness gates on the lists. Please correct the number when the spec is next edited.   (asked by: harness author 2026-11-04)

- [lua.bridge.overload-order.001] (spec writer, 2026-11-04) Which signature runs for the game's own overloaded methods whose candidates differ only in numeric parameter width (int, long, float, double)? The choice is the Java runtime's method listing order (spec/lua-bridge/lua-java-bridge.md O6), measured only for `java.lang.Math`, `Integer`, `Long`, `Float` and `Double`. To measure the rest, a debug-mode server must list the signatures of each exposed class with `getNumClassFunctions`/`getClassFunction`, which need an instance, so a scratch scenario would construct or fetch one instance per class (about 1,000 classes, many constructible only through the world) and then call each ambiguous method with width-revealing numbers. Not done; the shipped Lua uses almost none of these overloads, so it matters for mods.  (noted by: spec writer session 2026-11-04)

- [data.erosion.* / implementer 2026-11-04] Cosmetic wording in `spec/data/erosion.md` R42: "ends N days after 22 December" and "between the end of winter and the start of summer it is spring" leave open whether the following season starts on 22 December + N or on the day after. The calendar dumps decide it: the next season (spring after winter, autumn after summer) begins on the date the count ends on (22 December + N, 22 June + N), and the season before that date still has the winter or summer (check D, 166,190 dates, 0 differences). Please state it in R42. The engine follows the dumps. Also noted, no action needed: the spec's noise cell rule says "integer part taken modulo 255" and a negative coordinate is not covered; the engine wraps it (euclidean remainder) instead of failing; the stock map has none.   (noted by: implementer session 2026-11-04)

- [render.order.ties.001 / R-tieorder, implementer 2026-11-04] Which of two opaque sprite pixels of ground-level tiles one step apart
  in y (north tile and the tile south of it) shows when their depths are exactly equal, for sprite pairs other than a roof-edge sprite
  against a wall? In four scenes 23 of 27 sampled exact ties showed the northern tile's pixel, but the same kind of tie on the upper
  level (roofs) shows the southern one; what decides it (kind of object, level, position in the tile's list)? Also: does the larger-x
  tile win over its west neighbour for sprites two tiles apart, and is the x rule one of equal depth planes or of the draw order?
- [time.rates.001] ANSWERED in part by spec/time/frame-time-multiplier.md (spec writer, 2026-11-04): the server's multiplier is 30 / a rate smoothed by 5 percent per update with a +1 rise cap (verified on stored series); the client's is 30 times the frame time (mean verified at 12 caps; single-frame form and the 2.5 clamp are source only). Still open: the exact first updates of a server run (0.5 then 3.1), the client clamp (needs a starved client), and the hosted (listen) server rate (needs the stock client's host menu and the client lock).
- [net.own.* / 2026-11-04 spec writer] Ownership of zombies, player position, health and world items is specified in spec/protocol/simulation-ownership.md. Open: what a real client reports and the server accepts for zombies (46 client to server), hits (152 to 162), body damage (24), item transactions (120) and vehicles (68 to 86): needs layouts decoded from stock-client captures (item 3 of the same task) and a stock client for driving and fighting; the bots cannot produce them.

- [render.erosion.* / R-flat, implementer 2026-11-04] The bare winter bush pictures `f_bushes_1_0` to `f_bushes_1_63` (and the flower pictures from 80 up) have a depth cell with no depth at all (every index 0), and the stock draws them (winter bushes in the January survey ero-e1, r_ero_b). Rule in use until a spec answers: a sprite whose depth cell holds no depth at all is drawn like a sprite with no depth picture (R-flat's provisional rule), not discarded pixel by pixel. Please say what the stock does for such sprites and whether pixels with depth 0 inside a cell that has other depth are drawn.
- [render.erosion.* / R-treebush, implementer 2026-11-04] In `r_tree_far` (scene of fresh-tree-far) a bush on a square in front of a tree draws over the tree's crown in our frame; the stock's crown covers it. The object lists of the 121 listed squares are equal, so it is draw order (trees are in the translucent pass without depth writes, draw-order O1): what exactly decides it for a bush on a tile east or south of a tree?
- [render.erosion.* / R-seasonlight, implementer 2026-11-04] In January and October the stock frame of the same world is tinted by the season's light (mean RGB of r_ero_b in January: stock 88, 92, 56; ours 91, 98, 39 with the same objects), so the changed share is about 80 percent at an RMSE under 6. What colour or factor does the season add to the lighting-off frame (the sidecar's `daylight` is 0.8494 at the default start, 0.9375 in January, 0.8783 in April and 0.8986 in October, and `globalLight` 0.3533, 0.3538, 0.3605 and 0.8)?

- [render.erosion.* / R-treebush, owner and assistant 2026-11-04] Second case besides `r_tree_far`: in `r_ero_b` (reference run `ero-e0`) the small
  spruce near x 1085, y 125 (frame 1280 by 720) is visibly narrower in ours: the sprite top, trunk and foot are at the same pixels, but the
  stock's lower-right branches reach about 25 pixels further right over the flowering bush (stock branch tips at crop x about 111, ours
  about 86; crop origin 1020, 0), and in ours pale green bush foliage is drawn over the upper left of the crown. Cause: the tree against bush
  sprite order (the bush wins in ours, the tree wins in stock). What is needed: the rule for which sprite wins between a tree and a bush on
  neighbouring squares (list place, depth key, a late pass for foliage like the Translucent late pass for furniture?). Crops:
  `.local/renders/notes/spruce_stock_vs_ours_r_ero_b_5x.png` (stock left, ours right). Regression check to add when fixed: stock-branch pixels
  over the right bush present, no bush pixels over the crown top left.   (noted by: owner and assistant)
  Owner observation (2026-11-04): the tip of the spruce is still visible in ours but not its sides, which fits a draw-order cause: the tree is
  drawn before (under) bush sprites that sit at or below its crown height, so only the part of the crown above them shows; the bush
  winning against the tree's sides but not the tip suggests the rule depends on the vertical position (rows) of the overlap, as a
  per-pixel depth key would (the tree's depth picture says the sides are nearer than the bush on the squares behind and beside it, or the
  tree's squares are drawn earlier in y then x order with no depth between kinds). To test first: the depth keys of the tree and bush sprites
  at the covered pixels, and whether stock draws trees in a later pass like the Translucent furniture pass.
  Owner doubts the alternative (2026-11-04): that the "missing sides" are a second tree behind the spruce whose trunk and branches line up with it
  exactly; unlikely. Test to rule it out: list every object with a tree sprite on the squares around the spruce (stock listing in the `ero-e0`
  sidecar for `r_ero_b`, our `r_ero_b.squares.json`) and compare the counts per square between stock and ours; if the tree objects are equal,
  the cause is draw order.
