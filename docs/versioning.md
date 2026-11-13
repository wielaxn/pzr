# Versioning

## Pinned build

The project targets exactly one game build until it works. The pin lives in `research-lock.json` at the
repository root: Steam app id and build id, the game's version constant, and the SHA-256 and size of
`projectzomboid.jar`. Oracle runs, golden outputs and specs record the build they were made against.

Nothing is ported to a newer build until the engine runs the pinned one. Do not update the install while work
on the pin is in progress; Steam updates can be paused or the build held back in the Steam beta settings.

## Porting to a new build

Compare behaviour, not source:

1. Update the stock oracle install and record the new pin.
2. Rerun all data and format harnesses first. Differences point at changed data files and formats.
3. Rerun oracle scenarios and compare the new golden outputs with the old ones. Differences point at changed
   behaviour.
4. Diff the shipped data and Lua files between builds as text. This is reading the game's data, not decompiled
   code.
5. Spec writers update specs for changed behaviour. Implementers update the engine from the specs.
6. Do not diff decompiled sources to find changes. Use oracle differences, then read class E only where an
   oracle difference needs explaining, and log it.

## The game's own version

The game reports its version in its sources and logs; the pin records the value we saw. Treat the Steam build
id as the authority for "which build", because the jar can be unchanged between small updates.

## Keeping previous builds as references (owner idea, 2026-11-04)

The pinned build (42.22, Steam build id in `research-lock.json`) is a prerelease branch. The owner's account of it: it adds ladders
and better crowbar mechanics over the build before it, and Build 42 has been out for a while. Decision: keep earlier builds as local
references, and use them to learn what changed. Reasons and rules:

- **What it buys.** (1) A diff between builds is a map of what is unstable: specs for behaviour that changed recently are the ones to
  trust least, and the ones to recheck first when porting. (2) A behaviour that differs only in the prerelease may be a prerelease
  bug; if the earlier build and later stable builds agree with each other and not with the pin, treat it as a candidate fix in the
  quirk registry, not a quirk to copy ([fixes](parity/fixes.md)). (3) It makes the port to a stable or later build mostly a
  diff review, since the owner reports only two features were added. (4) A second oracle shows which of our harness differences are
  ours and which are the game's own drift.
- **How.** Install each reference build next to the pin as its own oracle install (`.local/oracle-install-<build id>`, the
  same recipe as the pin: scratch copy, never the real `~/Zomboid`), pinned by Steam build id (the manifest id for the depot, from
  the owner's own install through Steam). Record every kept build in `research-lock.json` under `reference_builds` with its
  build id, version string and jar hash. Never commit any of it.
- **What to diff, in this order.** (1) File lists and hashes of the whole install (new, removed, changed files). (2) Data files as
  text: scripts, tile definitions, maps, translations, XML, the shipped Lua (this is reading the game's data, class A and D, which
  is allowed). (3) Oracle outputs: rerun the data and format harness dumps and the oracle scenarios on the reference install and
  compare goldens; the golden id already records the build. (4) Only where an oracle difference needs explaining may a spec writer
  diff the decompiled sources (class E, outside the repository, logged in provenance); do not use a source diff to discover
  changes, as above.
- **Storage.** A full install is several GB; keep the full install only for the pin and for one previous build. For older ones keep
  the file list, hashes, the shipped Lua and scripts, and the map and texture manifests, which is enough to diff.
- **Tool (planned).** `tools/build_diff.py` takes two install paths and prints the changed, added and removed files, text diffs of
  scripts, Lua and XML, counts per file group, and which ledger rows and harnesses read the changed groups, so the reviewer knows
  what to rerun. Not built.
- **To confirm first.** Which earlier build the owner means (the previous stable or the previous prerelease), its Steam build id and
  whether the owner's Steam account can install it (Steam beta branch or a pinned manifest). Nothing is installed until the owner
  says which.

## What the pinned prerelease changed (from the official patch notes the owner pasted, 2026-11-04; summarised in our words)

Source: public patch notes (class C). The owner pasted them without a version heading; they are assumed to be the notes of the
pinned build (42.22) and must be confirmed against the version string in `research-lock.json`. They show the prerelease changed
**much more than ladders and crowbars**; the list is also the expected-differences checklist for the first build diff
(`tools/build_diff.py`, planned): every item below should show up as a diff, and an unlisted diff is a surprise to explain.

| Area | Changes | Affects our work |
|---|---|---|
| New features | usable ladders (fixed in place; zombies cannot climb them); crowbars force open doors, windows, locked fence gates (not security or jail doors) with a success chance by door type, Strength and Burglar bonus, crowbar damage on failure, muscle strain; more XXL trees visible while driving; pushing zombies while holding items revamped (blocking items dropped); no sleeping with a Bad Smell moodle; open ammo boxes and do other actions while walking (umbrella, rip clothing, battery, candle, propane, cigarettes); server backup speed-ups | new sim rules to specify later (ladders, forced entry, push); timed actions list changes (check data_scripts timed actions); moodle rules |
| Mapping and data | tile definition fixes; transparent commercial glass windows fixed; map binary files now come from text `.source` files and are generated during development; biome map updated; **depthmap textures updated**; tile definitions moved to a `tile_definitions` folder, `.tiles` files removed and generated from `.txt`; custom maps can have town preview videos | tile and map readers and goldens (already built on the pinned build, so consistent); **render depth rule and `fix-sprite-strays` depend on the depth pictures (check a depth-picture diff when porting)**; modding of maps |
| Rendering | dropped or 3D-placed items now fade when walls obscure them; walls no longer overlap objects built behind them; vegetation updates with the seasons in real time; vegetation visibility fixed when entering certain player-made buildings; flashlight lens on/off textures; carpet footstep fix | interior and erosion render specs: these are behaviours of the pin (R-seasonlight, item fade, the vegetation visibility case); recheck any spec rule marked source only |
| Balance and recipes | encumbrance fixes for some moveables; metal sawing recipes consolidated; makeshift radio encumbrance by tile value; lighter refill recipe; raccoon skull necklaces; Toasters and coffee machines need grid or generator power; Strength XP for tree cutting from the context menu; crop sowing path fix; pillows count on 4-tile beds' SE tile; deadbolt fix; fence corner jumping fix | recipes, items, moveables and bed specs are measured on the pin and stay valid; these are candidates for "fixed in the pin" if we ever diff older builds |
| Multiplayer | more cheats guarded; "doppelganger" character at chunk edges fixed; **damage calculations moved server-side**; trailer and towing desync fixes; vehicle disappearing after reconnect fixed; `All Known On Start` map option fixed; many client and server errors fixed (stack overflow in the item container character lookup, entity-already-registered freeze, burn-walls hang with multi-tile objects); chat, connection-info, clothing-update and structure-vanishing fixes | protocol and ownership specs (`simulation-ownership.md`: re-check "damage" ownership: the notes say damage moved to the server in this build, our ownership run measured position and health only); desync plan leads; packet specs for damage |
| Animals and other | animal deaths, deleted animals from full hutches, chicken chunk-leave crash, does producing milk for kits, infinite animal corpses; many UI, controller and translation fixes; building stories not loading by approach direction; zombie spawn error; crash on 10976x6692 harvest; bones lodged in zombies | later animal specs and sim cases |
| Technical | the game's own sort and array-list classes removed (Java's current sort is used); clicking Save in the depth-texture editor no longer pauses; a "Useless" zombie toggle in the horde manager (debug) | **sort stability and tie order of any list the engine sorts is now Java's standard sort**: matters for ordering rules we copy from the oracle (the translucent late pass order, hash orders) |

Consequences recorded for the plan:

1. The pin is **not** "ladders and crowbars only". Treat the pinned behaviour as the reference regardless; the notes are a map of what
   was recently touched, i.e. where bugs and instability are likeliest.
2. Several items are "fixed in the pin" (multiplayer damage on the server, doppelganger, trailers, toasters). Where our oracle
   measures behaviour that these fixes touch, record it as the pin's behaviour; a quirk that the notes say was fixed is **not** a quirk
   to copy.
3. The first build diff against the previous build is a validation of the diff tool: it must find the listed changes (depth maps,
   tile definitions layout, vegetation seasons, items fading, ladder and crowbar data) and flag anything else.

## The decompiled reference folder is named by build (owner, 2026-11-12)

`../pzr-reference/pz/42.22.0-e013dbb529/` holds the decompile of the pinned jar (game version 42.22, revision `e013dbb529`, the text `getVersion()` returns); `../pzr-reference/pz/current` is a symlink to the pinned build and is the path that the rulebook, the tools and the spec writers use. A newer build is decompiled into its own folder beside it (`pz/<version>-<revision>/`) and `current` does not move until a version port ([versioning](versioning.md), the `version-port` skill) pins it. Note from the owner's own Steam install: `~/Zomboid/version.txt` there reads `42.22.2 3d39148846`, a newer build than the pin; the oracle copy `.local/oracle-install` (what every tool and agent reads) stays the pinned build.
