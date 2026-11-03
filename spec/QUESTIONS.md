# Questions for spec writers

Implementers add behaviour questions here (what should happen, not how the original does it). Spec writers answer by
writing or updating a spec, then remove the question and link the spec.

Format:

```
- [<ledger id or area>] <question>   (asked by: implementer session date)
```

## Open

- [render.* / step 8.2 first pass] Open rendering questions the first pass could not settle (spec/render/*.md). Written
  by the spec writer for the next spec writer (not asked by an implementer):
  R-flat: how sprites with no entry in `tileDepthTextureAssignments.txt` (floors, ground cover, vegetation, roofs) are ordered
  against objects and characters (flat depth per tile? the floor layer?); R-sametile: whether the same-tile list order rule holds
  for every depth picture and for objects with a height; R-items: floor items (position, height on a surface, order against
  furniture and characters; a placed item at a height falls to the floor within seconds in the scene, so measure with items at
  rest); R-shadow: the blob shadow's size and alpha, shadows of walls and trees, corpses; R-jumbo: the drawn extents of the
  jumbo tree sprites (384 by 512 and 896 by 1024 frames: top edge matches, other edges are cut by the fade; needs a scene
  with the player far from the tree); R-colour: why an unlit sprite's colours differ from the pack's (mean difference about
  10 of 255 on walls; a contrast or tint stage); R-windowalpha: why windows have targets 0.1, 0.308, 0.412; R-fadespeed: a timed
  scene for the fade step constants (0.07 up, 0.02 down per frame, tree 0.045 per 30th second) and the open-door target 0.6;
  R-tree: the tree fade area, with a background frame so the tree's alpha can be solved; R-cutaway: the exact selection of the
  cut-down walls (per wall segment, with the peek-through-window variants and multi-room buildings); R-lightobjects: how dark
  objects are in unseen squares; R-night: night, dusk and light sources (client-side climate overrides do not change the
  light; the server's clock probably has to); R-fullbright: a way to see the whole scene with lighting (debug options leave
  never-seen squares black; try marking squares seen from Lua, or a second player's cone); window sizes other than 16 to 9; the
  hide-roof rules for a player on level 1 inside a building; stairs, water, snow, rain splashes, fog, the world map and the
  mouse-over highlights.   (noted by: spec writer session 2026-11-03)

- [render.* / M1 first slice, implementer] Behaviour questions from the first offscreen renderer (what should happen; the
  numbers are in `tools/parity/render_scene/README.md` and the roadmap log):
  R-depthmodes: which value of a depth picture is "d" in `draw-order.md` O2. The spec reads the palette index. 187 of the 219
  pictures are palette pictures whose palette greys fall by about one per index (index 1 is grey 254), 27 are grey-alpha,
  3 colour and 1 grey. The renderer takes the grey as a graphics card samples it (palette expanded, red or grey channel)
  and d = grey / 255. Reason: on the floor preset (`preset_depthmaps_01_0`) the grey runs from 254 at the diamond's north
  corner to 129 at its south corner, so `4 (1 - d)` spans exactly 0 to 2 key units north to south, as a floor must; the index
  reading spans 4 to 2, which made upper-floor ceiling sprites show through roofs in the golden scenes (r_doorway). The two
  readings agree on the wall presets the spec measured. Please confirm which is meant, and what a palette whose entry 0 is
  not black (`DEPTH_furniture_seating_indoor_01`) and the grey-alpha pictures mean (is the alpha a mask?).
  R-flat (provisional rule in use): sprites with no depth picture (and jumbo trees, whose frame is not 128 by 256) are
  placed on the ground plane of their tile: key = x + y + 2 z + (rows below the north corner) / 32, clamped to 0 to 2.
  R-seen: with lighting off the stock still blacks out squares "never seen", which depends on the session's history (frames of
  one run show lit squares behind a player who faces away). A scene mechanism that starts every shot from a known seen set (or a
  rule for what the first frame shows) is needed before the black areas can be compared; until then lighting off lights every
  square. R-roofhistory: object alpha is per object and per session; the golden listing of r_house_out shows roof sprites at
  alpha 0.056 with target 1.0, and the g1, g2 and r_light frames draw the same house without a roof. What is the alpha of an
  object that was never faded (a fresh world), and how fast does a faded one come back (A2 gives 0.07 per frame)? R-erosion:
  the stock object lists show `e_newgrass_1_N` for the map's `blends_grassoverlays_01_M`, `d_plants_1_N` for
  `vegetation_groundcover_01_M` (which has no texture in any pack) and `f_bushes_1_N` for `vegetation_foliage_01_M`; the rule
  and the numbering belong to erosion. R-extrabuilding: the stock listings of `r_doorway` and `r_indoor` hold a wooden
  structure (floor, `walls_exterior_wooden_01_25`, door and frame) at 10694 to 10698 / 9378 that neither the map files nor the
  `world_region` golden have. R-cutaway-drawing: how a cut wall is drawn (a stub sprite, a clipped sprite, which height), not
  only which walls are cut.   (noted by: implementer session 2026-11-03)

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
- [data.animsets.format.001 / data.actiongroups.format.001] The resolved animation sets and action groups are not
  reachable from Lua on the dedicated server. What observation could confirm the inheritance rules X1 to X6 (a debug
  getter on a client, character variables during scripted actions, or a decision to accept a source-only
  structural harness)?   (noted by: spec writer session 2026-11-03)
- [data.tiles.props.001] Deferrals L3 (47 sprites edited by the shipped start-up Lua) and L4 (90 sprites added by
  erosion lookups) in tools/parity/data_tiles/scenario.toml need the owner's acceptance.   (noted by: spec writer
  session 2026-11-03)

- [data.animsets.format.001 / X1] X1 says an `x_include` path is relative to the including file "unless it is a file
  id". What does a file id look like, and what does it resolve to? The engine treats every include and extends path as
  relative to the file that names it.   (asked by: implementer session 2026-11-03)
- [data.animsets.format.001 / X1, X2] Does an included file's own `x_include` or `x_extends` apply before its
  children are taken (X1), and is a root's `x_include` applied before or after its `x_extends` (X2)? The engine applies
  the include first on the file's own root, takes the included root's children unresolved, then resolves the extends
  chain.   (asked by: implementer session 2026-11-03)
- [data.animsets.format.001 / X3, X5] When an element has child elements, what happens to its text, and does a
  child element with only white space count as text-only? The engine keeps the child's text when it is not blank,
  else the parent's, and treats white space as no text.   (asked by: implementer session 2026-11-03)

- [data.maps.lotpack.001 / P8] Mod maps whose `map.info` lacks `fixed2x=true` get their tile names renamed through a
  fixed table of old to new names. No stock folder needs it; specifying the table needs a measured list (an
  experiment with an old-format mod map) or a decision to leave such maps unsupported.   (noted by: spec writer
  session 2026-11-03)
- [data.maps.intensity.001 / Z3] The seeded zombie intensity noise masks (sandbox `ZombieVoronoiNoise`, on by
  default) are not specified; the map_dump goldens turn them off. A dump with the setting on, over all cells, for
  two seeds, would let a spec state the mask from measurements.   (noted by: spec writer session 2026-11-03)
- [data.maps.basements.001 / B6] Basement placement draws in an order that depends on the game's internal table of
  map definitions. A measured placement list (the save's `map_basements.bin` for a few seeds) is needed before an
  implementer can reproduce placements exactly; otherwise accept placement as statistical.   (noted by: spec writer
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
- [data.options.server.001] The conversion of spawn points to world squares (spec S3) and the `SpawnPoint` option can only be observed with a joining client or a world-creation packet capture; needs a harness on the protocol side (`CreatePlayer` exchange).   (asked by: spec writer session 2026-11-03)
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

## Owner decisions (2026-11-03; recorded by assistant; the questions above stay open until a spec answers them)

- data.tiles.props.001, L3 and L4: deferrals stay accepted (the scenario file already records the acceptance). L3
  closes when the shipped Lua runs on our runtime (phase 6); L4 closes with erosion (phase 5). Re-run the harness
  with the deferrals removed at that point.
- data.maps.zones.001: no harness now. Write `zones_dump` when the shipped Lua runs on our runtime (phase 6).
- data.animsets.format.001 / data.actiongroups.format.001: try the client oracle first (screenshot oracle, step 8.2a)
  for a getter or an observable result. If none exists, accept a source-only structural harness, marked
  unconfirmed in the spec.
- data.maps.lotpack.001 / P8: old-format mod maps (no `fixed2x=true`) unsupported until a mod needs them. Known
  difference, to list in the release notes. Revisit if the mod compatibility run (step 6.4) finds one.
- data.maps.basements.001 / B6: new-world basement placement is statistical, not the same list for the same seed.
  Saves made by the original keep their own placement (read from the save), so no existing world changes.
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
