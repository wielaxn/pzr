# Mod loading rules, measured on the 233 installed Workshop items

Ledger ids: lua.mods.load.001, lua.mods.layout.real.001, data.mods.requirelist.001        Tier: exact (mod manager facts); the Lua error counts are a recorded baseline, not a rule
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance entry: `spec/PROVENANCE.md` (`spec/mods/load-rules.md`). Class E read: no. This spec only measures; every rule it repeats from
[mods-layout](../data/mods-layout.md) (which was written with the decompiled source and invented mods) is cited by its id there.

This is the second, independent check of the mod rules: the first was 100 invented mods; this is **288 real mod folders in 233
Workshop items** (275 of them with a `mod.info` the game accepts), run on the stock dedicated server in 22 batch runs (17 reached the end,
5 died and were split), plus 12 solo runs, a no-mod baseline and one small experiment with invented mods (M7, below). It confirms the rules of mods-layout.md on real data, corrects one of them (R1),
and records what real mods do that the invented ones did not.

## Method (what was run, so the numbers can be repeated)

- Corpus: `~/.steam/steam/steamapps/workshop/content/108600` (233 items, read only; nothing was written there or to `~/Zomboid`).
  Static survey: `tools/parity/mods_load_baseline/survey.py` (folders, build folders, `mod.info` fields through the reference reader
  `tests/oracle/misc/mod_ref.py`, Lua files per pass, shaders, models, Java classes, maps).
- Oracle: the stock server of `.local/oracle-install` (jar hash equals the pin), headless, scratch cache folder per run, port 16361/16362,
  the oracle's `explore` scenario with the probe `tests/oracle/mods/probe_load.lua` (for every mod folder the game found: the mod object's
  getters, then the enabled list and the number of Lua globals). Driver: `tools/oracle/mods_load.py`. Each batch lists up to 20 mod ids in
  `Mods=`; the scratch folder holds all 288 mod folders so `require` chains across items resolve. A batch whose server died was split in
  halves down to single mods (this found the one mod that kills the stock server). Golden: `.local/golden/mods_load/` (`batches/*`,
  `mods.tsv`, `survey.tsv`, the consolidated run folder), never committed.
- **Measured limit of the method (surprise, recorded):** a mod folder that is a *symbolic link* works for `mod.info` reading but not for
  loading scripts: the stock server died at start with a file-not-found on a script path (log: `ScriptManager.Load> Exception thrown`,
  `FileNotFoundException` for a path that begins with the cache folder, then a lower-cased copy of the absolute path) when the enabled
  mod was a link; with real copies it loaded. So the driver copies the batch's mods and their requirements, and links the rest.
  This is a property of the stock game on Linux (case-sensitive file system, link at the mod folder), not of the mods. The same mod
  loads fine as a copy. Registry: Q092 (candidate).
- Lua errors are attributed to a mod by the name the game prints (`Lua((MOD:<name>))`). Script, model and sprite warnings are not
  attributable to a mod inside a batch (the stock itself logs 1,642 ERROR and WARN lines with no mods, run `base0`), so they are not counted per mod.
- Which Lua file ran is **not logged** by the game when nothing goes wrong; the file counts below come from the survey and the
  ordering rules (L2 to L5 of mods-layout), and a Lua error line proves that its file ran.

## Results in numbers (all from `.local/golden/mods_load/mods.tsv`)

| Fact | Count |
|---|---|
| Workshop items / mod folders under them | 233 / 288 (203 items hold one mod folder, 30 hold two or more, one holds nine) |
| Folders the game finds as a mod (a `mod.info` in the version folder or in `common/`) | 275 |
| Folders not found: only a root-level `mod.info` (the Build 41 layout, no `42` or `common` folder) | 12 |
| Folders not found: no `mod.info` at all (a jar and a dll only: `ZombieBuddy_Extensions`) | 1 |
| Folders with a root-level `mod.info` (ignored by the game; 187 of them also have a version folder or `common/`) | 199 |
| Mods enabled and loading (id in the enabled list) | 251 (242 with no Lua message, 7 with failed-`require` warnings, 2 with a Lua exception, see L-R5) |
| Mods the game reports `not found` because they are unavailable | 21 |
| Mods whose id repeats another folder's id (hidden by the game; the other folder loads on its own) | 2 (`EQUIPMENT_UI`, `INVENTORY_TETRIS`, each in two items) |
| Mods that kill the stock server at start | 1 (`BB_CommonSense`) |
| Items with at least one mod that loads | 206 of 233 |
| Mods that run shared or server Lua on a dedicated server / client-only Lua / no Lua | 193 / 32 / 26 (of the 251) |
| Lua files in the enabled mods: shared, client, server | 2,294 / 2,095 / 584 (2,878 run on the dedicated server) |
| Lua files sitting in build folders the game does not pick (never run) | 1,896 |
| Mods using `require=` / dependency edges / ids that no installed folder provides | 151 / 166 / 10 (11 mods) |
| Most required ids | `damnlib` 93, `ZombieBuddy` 6, `Viewpoint` 5 |

## 1. Folder and version-folder rules (confirmed on real mods)

V-R1. The version folder is chosen as mods-layout V1 says (largest numeric folder name from 42.0 to 42.22; the number is first part x 1000
      + second part; a non-number counts as 0; none qualifying gives `42.0`). **Checked on 275 real mods: the game's choice equals the
      reference reader's in every case (0 differences), including 117 mods with two or more eligible folders and 6 with a folder below 42.0**
      (`41`). Version folders chosen by the game for the 251 enabled mods: `42` (73), `42.13` (59), `42.20` (58), `42.0` (37), `42.15` (7),
      `42.16` (7), `42.17` (3), `42.19` (2), `42.20.1` (2), and one each of `42.00`, `42.18`, `42.21`; other folder names seen beside them:
      `LEGACY` (3, counts as 0), `41`, `.vscode`, `media`, `c`, `doc`, `java`. `42.20.1` counts as 42.20 and wins over `42.19` or `42.13`; `42.00` counts as 42.0.
      Source: oracle batches (`getVersionDir` of the mod object), `compare.py --self-test`.
V-R2. Only the chosen folder and `common/` are read; the other build folders are ignored whole (1,896 Lua files never ran). A mod
      with no numeric folder at all (18 of 288, `common` only or a root layout) has version folder `42.0`, which does not exist; its
      `mod.info` must then be in `common/`.
V-R3. **The Build 41 layout is not loadable**: a folder whose only `mod.info` is at its top level (12 vehicle and options mods) is not in
      the game's folder table, not enabled by its id, not reported. 199 mods have such a root `mod.info` next to a `42` folder; the root
      file is ignored there (mods-layout D1, confirmed).
V-R4. Duplicate ids across items: both folders appear in the folder table with the same id; the enabled list holds the id once; each
      folder loads when it is the only one (solo runs `x_dup1`, `x_dup2`). Which of the two the game uses when both exist is the
      file-system order (Q042) and was not isolated here.

## 2. `mod.info` as found in real files

M-R1. Keys seen in the 275 files, by count: `description` 354 lines, `poster` 330, `id` 275, `name` 273, `author` 231, `versionMin` 222, `icon` 220,
      `require` 151, `category` 134, `modversion` 93, `incompatible` 35, `pack` 35, `pzversion` 28, `tiledef` 27, `url` 17, `loadModAfter` 13,
      `javaJarFile` 9, `javaPkgName` 9, `versionMax` 8, `modurl` 8, `tags` 7, `version` 5, `ZBVersionMin` 5, `authors` 4, `loadModBefore` 2,
      `loadfirst` 2, and once each `modVersion`, `loadAfter`, `minVersion`, `loadFirst`, `patreon`, `ZBVersionMax`, `lots`, `workshopid`.
      Keys the game does not know (`pzversion`, `modurl`, `tags`, `version`, `authors`, `loadfirst`, `javaJarFile`, `javaPkgName`, ...) change
      nothing (mods-layout I1: a line matching no test is ignored; `modVersion` with a capital V is not `modversion=`). **The
      keys `loadfirst`, `loadAfter`, `loadFirst` are not the engine's `loadModAfter`/`loadModBefore`, and those two do nothing anyway.**
M-R2. 207 of 275 files use CRLF line ends; none has a byte order mark. CRLF is harmless (measured on the real files and in M7).
M-R3. Ids are free text: 7 mods have ids that start with the Workshop item id and a slash (`1911132112/ManySpawns`), some have spaces and an
      exclamation mark (`GanydeBielovzki's Frockin Splendor! Vol.2`); 74 of 275 differ from their folder name. `Mods=` and `require=` use the id, never the
      folder (mods-layout I3, confirmed). The names printed in error lines are `name=` values, which can differ between mods of one item
      by a leading apostrophe (`'89 Ford Bronco`).
M-R4. `require=` in the wild (151 lines): 139 put a backslash before every id (`require=\damnlib`), 2 do the same and end in a comma
      (`SkillRecoveryJournal`, `errorMagnifier`: `require=\ChuckleberryFinnAlertSystem,\errorMagnifier,`), 8 are plain. See R1 for how the list is cut.
M-R5. `versionMin` values seen: 42.0 (47), 42.13 (60), 42.20 (76), 42.15 to 42.21 (28), 41.x (5); `versionMax` (8 lines): 42.21 (5 mods, the
      same family, each with `versionMin=42.21` too), 42.11, 42.12. A mod whose `versionMax` is below 42.22 is unavailable (A-R1).

## 3. Requirements, availability and the enabled list

R1. **Cutting a `require` / `incompatible` / `loadModAfter` / `loadModBefore` list (correction of mods-layout I3).** Remove every
    backslash, cut at commas. **Empty pieces at the end of the list are dropped**; empty pieces before the end are kept. So `a,` and
    `a,,` are `a`; `,` is an empty list; `,a` is an empty piece then `a`; `a,,b` is `a`, empty, `b`; `a, ` is `a` and a blank piece
    (kept, untrimmed); an empty value (`require=`) is one empty piece. A kept empty or blank piece is the id `""`, which no mod has: the
    mod is unavailable (A-R1). Measured: M7, run `20261105T013720Z-9c0603` (eight invented mods `zzr_t1` to `zzr_t8`, results above) and two real mods that end
    their list in a comma (`SkillRecoveryJournal`, `errorMagnifier`, both enabled by the game). mods-layout I3 said "empty pieces kept" and
    its reference reader dropped none; on the real `require=\a,\b,` lines that made those two mods look unavailable and broke the
    enabled list of 4 batches. The reference reader (`mod_ref.py`) is fixed; its checks on the invented sets M1 and M2 still pass (34 of 34,
    22 of 22). Registry: Q091.
    M7 results (the list the game kept; available / enabled): `zzr_a,` gives [a] yes/yes; `zzr_a,,` [a] yes/yes; `,zzr_a` [empty, a] no/no;
    `,` [] yes/yes; `zzr_a,` + CRLF [a] yes/yes; `\zzr_a,\zzr_b,` [a, b] yes/yes; `zzr_a,,zzr_b` [a, empty, b] no/no; `zzr_a, ` [a, blank] no/no.
A-R1. Availability (mods-layout A1) held for all 275: a mod is unavailable when `versionMin` is above 42.22 or `versionMax` is below it,
      when a required id has no valid folder, or when a required mod is itself unavailable, recursively. **21 of 275 real mods are
      unavailable.** Reasons (exact, from `mods.tsv`): `versionMax` below 42.22: `Viewpoint`, `PZVoxelStudioViewpoint`,
      `ViewpointBloodFX`, `ProjectViewpointShelves`, `BasileDoors3D` (all 42.21), `DynamicTrading` (42.11), `ManySpawnsLouisville` (42.12);
      requires a mod that is unavailable: `ViewpointFences3D`, `ViewpointVisibleLoot` (through `Viewpoint`), `BanditsFrockin` (through two
      `Frockin Splendor` mods);
      requires an id no installed folder has: `ProjectRVInteriorRebaseExpansion1`, `Expansion2`, `MilitaryExpansion1` (`RVInteriorExpansion`,
      `RVInteriorExpansionPart2`, `RVmilitaryaddon`), `BanditsAddOptions`, `BanditsAddOptionsDay1`, `BanditsAddOptionsWeek1` (`Bandits`), `BanditsFirearms`
      (`2256623447/firearmmod`; the installed id is `firearmmod`), `ClimbWall` (`TchernoLib`), `TrueSmoking` (`MoodleFramework`, `StarlitLibrary`),
      `GanydeBielovzki's Frockin Splendor! Vol.2` and `Vol.3` (`...Frockin Backstage!`). The reference reader and the game agree on every one.
A-R2. **What happens on a missing dependency (measured, 21 cases):** the dependent mod is not enabled, none of its Lua runs, and the log
      carries one line per unavailable mod listed in `Mods=`: `WARN : Mod ... loadModAndRequired> required mod "<id>" not found`, naming the
      **listed mod's id, not the missing dependency**. The server still starts. The mod stays visible to `getModInfoByID` with
      `isAvailable() == false`. Mods that are required by an unavailable mod are not removed (the listed ones that are available still
      load, e.g. `ProjectRVInteriorRebase`, required by an unavailable expansion, loads).
E-R1. The enabled list (`getActivatedMods()`) puts the oracle's own mod first, then, for each id in `Mods=` order, its requirements in
      written order (recursively) before the mod itself (mods-layout E3). **Checked on 17 batches that reached the end (4,692 mod rows): the reference reader's
      list equals the game's list in every batch** (after R1), including `damnlib` (required by 93 mods) enabled once, in front of its first user,
      and requirements pulled in that were not in `Mods=` (`ChuckleberryFinnAlertSystem` and `errorMagnifier` in front of the mod that
      needs them).
E-R2. A repeated id in `Mods=` or in a requirement is enabled once, at its first position (confirmed on `damnlib`).

## 4. Lua ordering and what real mods do with it

L-R1. Passes and order are those of mods-layout L1 to L5 (shared then server on a dedicated server; client never; install files first,
      then each enabled mod in list order, the common and version folders together, sorted by path; one run per lower-cased path, by the
      last provider). Real data adds only these facts:
L-R2. **Real mods almost never replace a shipped Lua file.** Of 1,425 shipped Lua files, exactly one is provided by a real mod:
      `media/lua/server/worldgen/biomes/map/bushes.lua`, by two seasons mods (`Project_Seasons_B42` and `Project_Seasons_B42_NORUST`, which
      therefore replace each other when both are on). Mods change behaviour through events and by redefining globals.
L-R3. 61 relative Lua paths are provided by more than one real mod folder (erosion-day files of three mods, `firearms_recipe.lua`
      of two Firearms mods, ...). By L3 only the last provider's file runs; a combination of such mods is order dependent.
L-R4. 32 enabled mods have only client Lua and 26 have no Lua: they load on the dedicated server and do nothing there. Seven mods have a
      server or shared Lua file that `require`s a client file (`ISUI/...`, `TimedActions/...`, `Farming/...`): on the server the `require`
      fails with `WARN : Lua ... Lua((MOD:<name>)).<file>> require("<module>") failed`, the file goes on, and the mod stays enabled
      (`Bandits2`, `DynamicColonies`, `DynamicTradingV2`, `PIE42`, `ProjectRVInteriorRebase`, `SimpleOverhaulTraitsAndOccupations`,
      `Waterpipes`; each reproduced alone). A Lua file that fails with an exception logs it (`ERROR ... Lua((MOD:<name>)).<file>> Exception thrown`
      with the message on the next line) and the pass goes on.
L-R5. Lua errors at load on the stock server (the baseline for our runtime, HB-50): **3 mods**. `DynamicTradingCommon`: 1 exception
      (a null `udpEngine` read at start-up, 7 failed-`require` warnings; same alone). `firearmmodbeta`: 11 exceptions `Tried to register
      duplicate object: firearms:bullets_*` in `registries.lua` **only when `firearmmod` is enabled too** (0 alone): the two Firearms mods
      register the same ids and exclude each other. `BB_CommonSense` died before its Lua finished (below). All other enabled mods load
      with no Lua exception on the server. This says little about the client Lua (2,095 files), which this server never runs.

## 5. Mods that fail on the stock game itself (we do not expect to load them)

F-R1. `BB_CommonSense` (Workshop item 2875848298): the stock server stops at world start and never reaches the running state.
      Log: `IsoPropertyTypeNotFoundException: Property Name not found: WindowShape` while the tile property table is built, then
      `World loading could not proceed, there are script load errors`. The mod's `.tiles` data names a tile property this build does not
      have (made for another build). Every run that held it died (the batch of 20 and each half down to the single mod). Our loader should refuse the world the same way (or reject the mod).
F-R2. The 21 unavailable mods of A-R1 (version window or missing dependencies) are not loaded by the stock either.
F-R3. The 12 Build 41 layout mods and the jar-only `ZombieBuddy_Extensions` are not found by the stock.
F-R4. Mods that need Java or a native agent: 10 mods ship `.class` or `.jar` files (`PZ_Optimization` 1,099 classes; `ZombieBuddy_Extensions` (no `mod.info`), `WindSway`,
      `ZModUnbork`, `ZBPopFix`, `BasileDoors3D`, `Viewpoint`, `ViewpointBloodFX`, `ViewpointRoofs`, `ProjectViewpointShelves`). On the stock server without the agent the **Lua part loads and the Java
      part does nothing**: 5 of them are enabled and load without Lua errors. There is no Java mod support (docs/design/mods.md), so these
      mods can only be expected to load their Lua and data.

## 6. What the mods ship (survey, 288 folders; counts of folders, not files)

Scripts 152, models (`.fbx`, `.x`, `.obj`) 126, sounds 31, texture packs or tile files 27, maps 13 (only used if listed in `Map=`), shaders 4 (3 items, see
mods.md "Mod shaders"), Java 10 (F-R4). Of the 251 enabled mods 118 carry models, 12 maps, 4 shaders, 5 Java files.

## Rules that stay `unconfirmed`

- Which of two folders with one id the game uses when both are present (Q042; filesystem order).
- Whether a mod's Lua files ran in the order L2 for the real mods: the game does not log it. The order is proven only for invented mods.
- Client behaviour (client Lua, the mod list screens, shaders and models) of every real mod: needs the stock client (client lock).
- The enabled set is the batch of 20, not the whole 251 together; interactions between mods across batches (global name clashes) were
  not run. A full-set run (`Mods=` all available ids) is the next step; the harness supports it by listing one batch of all ids.

## Ranges and edge cases

A mod needs `mod.info` in `common/` or the chosen folder; its `id` line may be the only content. A cycle in `require` is the crash of
mods-layout E4 (no real mod has one). Missing `AnimSets`/`actiongroups` folders log an exception per mod and folder (all real mods; noise).
Symbolic links at the mod folder break script loading on Linux (method).

## Randomness

None.

## Lua-visible API

As mods-layout: `getModDirectoryTable()`, `getModInfo(folder)`, `getModInfoByID(id)`, `getActivatedMods()`, and the mod object's `getId`,
`getName`, `getRequire` (a list, index from 0, `size()`), `isAvailable`, `getVersionMin`, `getVersionMax`, `getCommonDir`, `getVersionDir`, `getSource`.

## Harness

`mods_load_baseline` (`tools/parity/mods_load_baseline/`): oracle side done, engine side blocked until pz-lua and the mod manager
exist (step 6.4). `compare.py --self-test` checks the Python reference of these rules against the oracle today (17 batches, 4,692 mod
rows, 0 differences). Experiment M7: `tests/oracle/mods/gen_require_forms.py` with `tests/oracle/misc/probes_mods.lua`.
