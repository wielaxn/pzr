# Mod layout, mod.info and mod loading

Ledger id: data.mods.layout.001        Tier: exact (everything below that Lua or the Lua load order shows was measured; the rules
marked **source only** rest on the decompiled source because only a client or a Steam session shows them)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the mod manager, the `mod.info` reader, the mod file
overlay, the Lua loader and the readers of mod-supplied files, then measured the Lua-visible parts on the dedicated server
with invented scratch mods (about 100 mods in five experiments, all ids and folder names start with `zzm`):

- M1 `tests/oracle/misc/mods_gen.py main` (38 mods) + `probes_mods.lua`: explore run `20261103T202247Z-4d3af1`. The run is
  recorded under `discarded/` on purpose: the runner treats the game's `required mod "..." not found` warning, which the
  experiment provokes by design, as a failed validity check. The probe lines are complete and identical to a valid run.
- M2 `mods_gen.py edge` (29 mods): run `20261103T202812Z-99447c` (discarded for the same reason).
- M3 `mods_gen.py over` (replacing a shipped Lua file): run `20261103T202956Z-c933c4`. M4 `mods_gen.py oneof` (files that can sit
  in both version and common folder): run `20261103T203601Z-15a181`. Profanity word list replaced through the overlay:
  run `20261103T202900Z-1e393a`. M5 `probes_workshop.lua` (`workshop.txt`): run `20261103T203731Z-f36afc`. M6 a `require` cycle:
  run `20261103T203048Z-64766f` (the server dies at start, so the run is discarded).
- Reference reader and checker: `tests/oracle/misc/mod_ref.py` (the rules below in Python): **M1 34 of 34 checks, M2 22 of 22,
  0 differences** (every mod's fields, availability, the enabled list and the order of the Lua files).

Provenance entry: `spec/PROVENANCE.md` (`spec/data/mods-layout.md`). Script files of mods: [item-scripts](item-scripts.md) rule 5
(both folders read) and "Files and order"; tile files: [tile-definitions](tile-definitions.md) F10; texture packs:
[texture-packs](texture-packs.md); maps: [map-files](map-files.md); other small formats: [misc-formats](misc-formats.md).

## 1. Where mods live and what makes a mod

D1. A **mod folder** is a direct sub-folder of a *mods folder* that holds a `mod.info` file in `common/` or in the chosen
    version folder (V1). Nothing else qualifies: a `mod.info` at the mod folder's own top level (the Build 41 layout) is not
    found (measured: `zzm_rootinfo`, listed nowhere, its Lua not run), and a mod whose version folder has no `mod.info` and
    which has no `common/mod.info` is not found even if another folder has one (measured: `zzm_verbare`: `42/mod.info` but
    the chosen folder was `42.22`). A sub-folder named `examplemod` in any letter case is never listed or loaded (measured:
    `ExampleMod` absent from the folder table, `getModInfoByID("ExampleMod")` nil, the server logs `refusing to load`). Files
    in a mods folder are ignored.
D2. The mods folders, in order: the Steam workshop staging folders' `Contents/mods` (workshop uploads in progress), the
    Steam-installed workshop items' `mods` folders, and `<user data folder>/mods` (created when missing). The first two exist
    only when Steam is enabled. The order can be changed with the start option `-modfolders workshop,steam,mods` (a list of
    those three words). The dedicated-server oracle uses `<cachedir>/mods` only. Source: class E read; measured for
    `<cachedir>/mods`.
D3. (quirk Q042) The mod folders found, in the order the operating system lists the folders of each mods folder (not defined by the
    game; the table `getModDirectoryTable()` shows it). When two mod folders carry the same `id`, the folder listed
    first is the mod for that id and the later one is hidden from lookups by id (measured: `zzm_dup1` and `zzm_dup2`, both
    `id=zzm_dupid`; `getModInfoByID` gave `zzm_dup2`, which the file system listed first). Do not rely on it.
D4. `common/` holds files for all game versions; a **version folder** holds files for one game version range. Both
    are read for every mod (rule F2 and the table in section 6). The folder name `42` is the one used in this build.
V1. (quirk Q042) **Choosing the version folder.** Each entry of the mod folder (file or folder) gets a number from its name: split at
    `.`; one part: that integer times 1000; two or more parts: first part times 1000 plus the second part (at most 999);
    a part that is not an integer counts as 0, so `common` and `v42` give 0. The entry with the largest number that is at
    least 42000 (42.0) and at most the game version 42022 (42.22) is the version folder. When none qualifies the version
    folder is the (probably missing) `42.0`. Two entries with the same number: the one the operating system lists last
    wins (not defined by the game; measured: `42.0` won over `42` here). Measured (`zzm_ver` with
    folders `41`, `42`, `42.13`, `42.22`, `42.23`, `43`, `common`, `v42`, `42.1.5`): `42.22` chosen (and the Lua of
    `42.22` and `common` ran, the others did not); a mod with only `common/` has the version folder `42.0`
    (`getVersionDir()` ended in `42.0`, measured). Source: class E read + the measurements.

## 2. The `mod.info` file

Behaviour. A text file of `key=value` lines; unlike most game files it has no comments, no quoting and almost no trimming.
The reader is a chain of "does this line contain ..." tests. Read from the version folder's `mod.info` if it exists, else
`common/mod.info` (they are never merged: measured, `zzm_both` took its name from the version folder and nothing from
common). Read as UTF-8; line breaks `\n` and `\r\n` both work (measured).

I1. (quirk Q040) **Which key a line is.** Take the line as written (not trimmed) and test, in this order, the first test that is true
    decides: it contains `name=`; contains `poster=`; contains `description=`; contains `require=`; contains `incompatible=`;
    contains `loadModAfter=`; contains `loadModBefore=`; starts with `id=`; contains `author=`; contains `modversion=`;
    contains `icon=`; contains `category=`; contains `url=`; contains `pack=`; contains `tiledef=`; starts with
    `versionMax=`; starts with `versionMin=`. Keys are case-sensitive (`Name=` is nothing). "Contains" is anywhere in the
    line, so an earlier key hides a later one: the line `description=has name=inside` is a **name** line (measured:
    name became `description=has inside`), as is a line `# a comment with name= in it`. A line matching no test is ignored,
    which is how comments, blank lines and unknown keys end up ignored. The value is the whole line with **every
    occurrence** of the key text removed (`name=A name=B` gives `A B`; `id=zzm_id=x` gives `zzm_x`, measured).
I2. (quirk Q030) **A leading byte order mark is not removed.** It stays in the first line: a first line `id=...` then does not start with
    `id=` and the mod keeps the id `undefined_id`; a first line `name=...` gives a name that starts with the mark character
    (both measured, `zzm2_bom`, `zzm2_bom2`).
I3. **Values by key** (all measured in M1/M2 unless marked):
    - `name`: used when the value has a non-white-space character; kept exactly (`  My Mod  ` keeps its blanks); the last
      such line wins; default `Unnamed Mod`.
    - `id`: only from a line that starts with `id=` (a line ` id=x` with a blank first is not an id: `undefined_id`); the value
      is trimmed; used when not empty; the last wins; default `undefined_id`. The id is what everything refers to; the folder
      name does not matter (measured: folder `zzm_dirname` with `id=zzm_realid` is enabled by `zzm_realid` only). An id is
      compared exactly, case included (`ZZM_A` finds nothing, measured). The value is not cut at a `#`
      (`zzm2_n5b # comment` was the id).
    - `description`: every description line is appended to the text, with no separator (measured:
      `first part ` + `second part` gave `first part second part`); a trailing backslash is kept in this key (`a\` + ` b` gave `a\ b`); default empty.
    - `author`, `modversion`, `category`: the value as written (not trimmed, may be empty); the last line wins; `""` when never
      given.
    - `url`: the value as written, kept only if it equals or starts with (followed by `/`) one of `https://steamcommunity.com`,
      `https://projectzomboid.com`, `https://theindiestone.com`, `https://pzwiki.net`, letter case exactly, no leading blank;
      otherwise the line is ignored and an earlier accepted url stays (measured: `steamcommunity.com.evil.example`, `HTTPS://`,
      ` https://` rejected; bare host, host with path accepted; `""` when never given).
    - `poster` (may repeat, order kept) and `icon` (last wins): a value with a non-white-space character names an image file,
      untrimmed; the stored path is `<version folder>/<value>` if that file exists, else `<common folder>/<value>` without
      checking it exists (measured: `poster.png` found in `42`, `other.png` from `common`; blank values add nothing). The
      first poster is the picture shown by the mod selector (client; white when it fails to load); the game never
      requires the file.
    - `require`, `incompatible`, `loadModAfter`, `loadModBefore`: remove every `\` (a line continuation habit), cut at `,`;
      the pieces are kept **as they are, not trimmed, empty pieces kept** (correction 2026-11-05, [load-rules](../mods/load-rules.md) R1: empty pieces at the *end* of the list are dropped, so `a,` is `a` and `,` is an empty list) (`a,,b` gives `a`, empty, `b`; an empty value
      gives one empty piece, measured); a later line of the same key replaces the earlier list; nil when no such line.
    - `pack=<file> [type=ui]`: the value is trimmed; empty makes the mod invalid (I5); a value containing `type=` takes the text
      after it as the pack kind: `ui` gives a user-interface pack, any other kind logs `unknown pack type` and counts as a
      normal pack (measured: the mod stays valid); the name is the text before the first blank, and a `type=` with no blank in
      the value makes the mod invalid (measured: `pack=ztype=ui`); a name ending `.floor` is flagged as a floor pack; the
      mod's list of packs gets one entry per line (measured counts: 3 for three lines). The flags value is source only.
      Pack files are read by the texture system ([texture-packs](texture-packs.md)).
    - `tiledef=<name> <number>`: trimmed, split at runs of blanks; exactly two pieces, the second an integer from 100 to
      8189, else the mod is invalid (measured: one piece, number 99, number 8190, non-number, three pieces all gave an invalid
      mod; `  a   100  ` was accepted and a repeated number is accepted at this point). One entry per line. The files are read by
      the tile loader ([tile-definitions](tile-definitions.md) F10, which skips a repeated number).
    - `versionMin`, `versionMax`: trimmed; blank is ignored (it does not clear an earlier value); otherwise the form is digits,
      a dot, digits, then any text (`42.22`, `42.22.1`, `42.5abc`, `042.021` all accepted, kept as `major.minor` + the rest;
      `042.021` shows as `42.21`); a value not of that form, or a minor part above 999, makes the mod invalid (measured:
      `42`, `-42.0`, `42.1000` gave invalid mods). Only `major*1000 + minor` is compared.
I4. A name or description can also come from the mod's translation files (section 7). The reader runs the translation lookup
    after the file is read.
I5. **An invalid mod** (a bad `pack`, `tiledef`, `versionMin` or `versionMax` line, an unreadable translation file, or no
    `mod.info`) is "null": it is logged, `getModInfo` / `getModInfoByID` return nil, it is not in the active list, and it
    cannot satisfy a `require`. Measured: nil for `zzm_vbad`, `zzm2_pack2`, `zzm2_pack3`, `zzm2_td1` to `td5`, `zzm2_v1`,
    `zzm2_v2`, `zzm_trbad` (all appear in the folder table with a nil mod).
I6. The mod's `source` is `Mods`, or `Workshop` when the folder's grandparent is named `Contents`, or `Steam` when it is a
    Steam id (then `getWorkshopID()` is that id); `""` otherwise. Measured `Mods`, `""` only; the rest source only.

## 3. Availability

A1. A mod is **available** when (a) its game-version bounds hold: not (versionMin above 42.22) and not (versionMax below
    42.22), comparing `major*1000+minor` only (measured: `versionMin=42.23` and `versionMax=42.21` unavailable; `42.22`
    and `42.22` available; `versionMax=42.22.1` available; `versionMax=42.22b` available), and (b) every mod in its
    `require` list, taken recursively, exists by exact id **after trimming the piece**, is valid, passes (a) and has its own
    requirements met. A cycle in the lists is cut by remembering the ids already seen (not measured: source only).
    An empty piece (`require=` with an empty value, or `a,,b`) is a mod id `""` that cannot exist: the mod is **unavailable**
    (measured: `zzm_reqblank`, `zzm2_n3` unavailable; `zzm_miss` with a missing mod and `zzm_depmiss` that requires an
    unavailable mod unavailable, `zzm_case` with `ZZM_A` unavailable).
A2. `getModInfoByID(id)` returns any valid mod found in the mod folders, **also an unavailable one** (its `isAvailable()` is
    false); an unavailable mod is simply never enabled. `incompatible`, `loadModAfter` and `loadModBefore` do nothing in the
    engine: they are parsed and shown by the mod selector only (measured: `zzm_inc` incompatible with an enabled `zzm_a`
    was enabled; `zzm_after`/`zzm_before` did not move). The selector Lua uses `getRequire`, `getIncompatible`.

## 4. Which mods are enabled, and in what order

E1. **The list asked for.** On a dedicated server the ini key `Mods=` holds ids separated by `;`: every `\` is removed, pieces
    are trimmed, empty pieces dropped. In the single-player/host client the list comes from the active-mods file (E5).
    The oracle runner writes the dir names of the scratch mods, which equal their ids except where an experiment says otherwise.
    Mods are switched off completely by the game option "mods enabled" (source only).
E2. (quirk Q041) **Resolving the list.** For each listed id, in list order: an empty id is skipped; an id equal to `examplemod` in any
    case is skipped with a warning; an id already enabled is skipped; the mod must exist by exact id and be available (A1),
    otherwise it is dropped with the warning `required mod "<id>" not found` (an unavailable mod is reported with that same
    text). Its `require` pieces are then resolved first, in written order, each by this same procedure **but with the piece
    not trimmed**; if one of them fails, the mod is not enabled (the requirements enabled before the failing one stay
    enabled). Finally the mod itself is appended. So `require=a, b` (a blank after the comma) is "available" but is
    never enabled, because ` b` is not found (measured: `zzm_keys3`, `zzm2_n3`, absent from the enabled list). An id
    in `Mods=` reaches the mod through its `id`, not its folder name (measured: `zzm_dirname` listed by folder name was not
    found; it was enabled, before its user, by a `require=zzm_realid` of another mod).
E3. The result is the **enabled list** (`getActivatedMods()`, measured): the order is: the dependencies of the first listed
    mod, the mod, then those of the next, and so on (listed `zzm_c`, `zzm_a`, then `zzm_b` gave `a b c`: `c` pulled in `b`
    which pulled in `a`; `zzm_inc`, `zzm_after`, `zzm_before` stayed in list order). Every per-mod load below follows this
    list, and a later mod overrides an earlier one. The game's own folder `pzr_oracle` of the experiment was first in the
    list because the runner puts it first.
E4. (quirk Q008) **A `require` cycle** (`a` requires `b`, `b` requires `a`) is judged available, then recurses without end while the list
    is resolved: the Java stack overflows and the server stops at start (measured, run `20261103T203048Z-64766f`: log
    `java.lang.StackOverflowError`, no world). An implementation should reject such a list instead; the original
    behaviour is a crash and is a known difference to avoid copying.
E5. (quirk Q043) **Active-mods file** (client and host, source only): `<user data folder>/mods/default.txt`, script-block syntax:
    `VERSION = 1,` then `mods { mod = <id>, ... }` and `maps { map = <folder>, ... }`. The reader joins the lines **without
    line breaks** before parsing and strips comments, so a `//` comment hides the rest of the file; `VERSION` must be `1` or
    nothing is read; `mod` keys compare ignoring case, values lose every `\` and are trimmed, blank ones are dropped; `map`
    values are trimmed. Before use, missing or unavailable mods and maps are removed from the lists. A legacy
    `<user data folder>/mods/loaded.txt` (one id per line) is merged into `default.txt` once and deleted. A client joining a
    server enables the server's list plus translation-only mods of its own (mods whose files below `media/` are all
    translation files `.txt` or `.json`).

## 5. The file overlay and Lua loading

F1. **Overlay.** After the list is fixed, the game builds one table from relative path to real file. First every file and
    folder under the install's `media` folder (key: the path relative to the install folder, lower-cased, so `media/lua/...`).
    Then, for each enabled mod in
    list order, every file under its `common/` folder and then every file under its version folder (key: the path relative to
    that folder, lower-cased). A key that already exists is replaced by the later file (the game logs `mod "<id>" overrides <path>`
    except for `mod.info` and `poster.png`); folders are keys too. The game then reads a file by looking up its relative
    path in this table (letter case of the lookup does not matter) and uses the real file found. Every read that is
    described as "through the overlay" in the specs works this way. Effects measured: a mod's
    `media/profanity/locales/blacklist_en.txt` replaced the install's `blacklist_EN.txt` ([misc-formats](misc-formats.md) PF1); a
    mod's `media/lua/shared/IWBUMSTempModelCompat.lua` replaced the install's `iwbumstempmodelcompat.lua`.
F2. Within one mod the version folder wins over `common/` for the same relative path (measured for scripts, item-scripts rule 5,
    and for the same-path Lua file below).
F3. **Not through the overlay** (source only): the bullet tracer files, the workshop tag list and the gamepad database are read
    from fixed install paths, so a mod cannot replace them ([misc-formats](misc-formats.md) sections 1, 4, 6; the sprite padding
    file is read from the install's `media` folder directly too). `mod.info` is read from the mod's folders directly. The
    per-mod files of section 6 marked "version, else common" or "common only" are opened at the mod's own folders, which is
    why their folder rules differ from the overlay's (where the version file simply replaces the common file of the same path).
L1. **Lua passes.** On the dedicated server the Lua files of `media/lua/shared` are run, then those of `media/lua/server`; the
    client folder is never run (measured: the `client/` marker of `zzm_same1` did not run). A client runs `shared` then
    `client`, then `server` when hosting. The three folders are separate passes with the rules below.
L2. **Order in a pass.** First the install's files, sorted by the whole lower-cased relative path with ASCII case-insensitive
    comparison (a file `a.lua` before a folder `a/`, `10` before `9`, `_` before letters; see [lua](../../docs/design/lua.md)).
    Then for each enabled mod, in list order, all its `.lua` files of that pass from `common/` **and** the version folder
    taken together and sorted the same way by the path relative to the mod's own folder (so `zzm_mark_both_42.lua` of the
    version folder ran before `zzm_mark_both_common.lua` of `common/`; measured with `zzm_both` and `zzm_ver`).
L3. **One run per relative path.** A relative path (lower-cased) is run once, at the position where it first appears in the
    list of L2, and the file that runs is the one the overlay holds for that path, i.e. the **last** provider: a later mod's file,
    or the version folder's file. Measured: `zzm_same1` and `zzm_same2` both had `media/lua/shared/zzm_same.lua`; the file of
    `zzm_same2` ran, once, at the place `zzm_same1`'s entry has (after `zzm_same1`'s `zzm_only_common.lua`, whose path sorts earlier);
    `Zzm_Case.lua` of one mod and `zzm_case.lua` of another ran as one path (the later file, at the earlier position). A mod
    file at the path of an install file runs in the install file's position and the install file does not run (measured: run
    `...c933c4`, `over_run` logged before a marker of an earlier mod, and the replaced function returned the mod's value).
L4. Shared pass first, then server: the log of M1 (`a b c vok inc after before realid commononly both_42 both_common ver_42.22
    ver_common ver2_42.0 same2_case same1_onlycommon same2_42 same1_server`) equals the reference reader's.
L5. A Lua file in a mod folder that is not enabled is never run. A Lua error in a file is logged and the pass goes on (source only).

## 6. What a mod may supply, and which folder is read

R1. For every item below, "both" means the file or folder is read in `common/` and in the version folder, `common/` first
    (later definitions override earlier ones as the item's spec says); "version, else common" means the version folder's file is
    used when it exists and the `common/` file is read **only if the version file is missing** (never both); "common only"
    means the version folder is not looked at. Source: class E read; measured where stated.

    | Path under `media/` | Read | Spec |
    |---|---|---|
    | `scripts/**` | both (files joined, same path read once from the version folder) | [item-scripts](item-scripts.md), measured |
    | `lua/shared`, `lua/client`, `lua/server` | both, rules L1 to L4 | measured |
    | `lua/shared/Translate/<LANG>/*.json|*.txt` | both, `common/` first | translation specs |
    | `lua/shared/Translate/<LANG>/Mod.json` | both, section 7 | measured |
    | `registries.lua` | version, else common; run as Lua | measured (version file ran, common file did not; common ran when alone) |
    | `sandbox-options.txt` | version, else common | measured (only the version file's option existed; the common-only mod's option existed) |
    | `perks.txt` | version, else common | source only |
    | `clothing/clothing.xml`, `clothing/clothingDecals.xml`, `hairStyles/hairStyles.xml`, `hairStyles/beardStyles.xml`, `voiceStyles/voiceStyles.xml` | version, else common; entries with the name of an earlier entry replace it in place, new ones are appended | source only |
    | `maps/<folder>/map.info` and the map's files | both | [map-files](map-files.md) |
    | `AnimSets/**`, `actiongroups/**`, `anims_X/**` | both, through the overlay | [anim-sets](anim-sets.md), source only |
    | `<name>.tiles` named by `tiledef=`, `texturepacks/<name>.pack` named by `pack=` | through the overlay by name | tile-definitions F10, texture-packs |
    | `fileGuidTable.xml` | both, merged after the install's | source only |
    | `spriteModels.txt`, `seams.txt`, `tileGeometry.txt`, `tileDepthTextureAssignments.txt` | **common only** | source only |
    | `videos/<file>` | per mod in list order: version file else common file; the last mod that has it wins, and any mod's file beats the install's | source only |
    | any other file the game opens by `media/...` path (fonts, shaders, profanity lists, sounds named by a script, ...) | overlay (F1) | measured for profanity |

R2. The game looks for `media/AnimSets` and `media/actiongroups` in the `common/` and the version folder of every enabled mod.
    A mod without them still loads, but the game logs a file-not-found exception for each missing folder (measured: the 38
    mods of M1 had none; the log holds one `NoSuchFileException` per mod and folder). The oracle runner's own scratch mods
    create the empty folders only to keep the log clean.
R3. Mod lookups by the file functions of Lua: `getModFileReader(modId, filename, createIfNull)`, `getModFileWriter(modId,
    filename, createIfNull, append)` and `listFilesInModDirectory(modId, directory)` use the version folder, falling back to
    `common/` (the listing joins both); they refuse names with `..` or absolute paths. Source only.

## 7. Translated name and description (`Mod.json`)

T1. For each language in the language stack (the game language's chain of base languages, then English; applied from the
    last to the first so the game's own language wins), the files `common/media/lua/shared/Translate/<LANG>/Mod.json` then
    `<version>/media/lua/shared/Translate/<LANG>/Mod.json` are read, each a JSON object of text values. For every key the value
    is stored unless the key already has a value and the new one is empty (an empty first value is stored). If the key `name`
    / `description` ended with a value, it **replaces** the mod's name / description (including an empty one). Measured on
    the server (language English): `zzm_tr` with `Plain` / `plain desc` in `mod.info`, `{name: FromCommon, description: ""}`
    in `common/` and `{name: Translated, description: Translated desc}` in the version folder gave `Translated` /
    `Translated desc`; a `DE` file had no effect. A file that is not valid JSON makes the mod invalid (measured:
    `zzm_trbad` nil).

## 8. Publishing: the workshop item folder and `workshop.txt`

W1. A workshop item is a folder holding `workshop.txt`, `preview.png` and a `Contents` folder. The install ships a template,
    `Workshop/ModTemplate/` (a `workshop.txt`, a `preview.png` and `Contents/mods/ModTemplate/` with a `mod.info`, a poster and
    two map folders). The published tree is `Contents/mods/<mod folder>/` (each as D1), optionally `Contents/buildings` and
    `Contents/creative`.
W2. **`workshop.txt` reading** (measured, run `20261103T203731Z-f36afc`, through `SteamWorkshopItem.new(folder)` and
    `readWorkshopTxt()`): each line is trimmed; empty lines and lines starting `#` or `//` are skipped; lines are tested in
    this order and the first prefix wins (case-sensitive): `id=` (value: every `id=` removed; kept only when it is a whole
    number from 0 to 18446744073709551615, else the id is nil; a later line replaces, so a bad later id clears it:
    `id=0` then `id=-3` gave nil), `description=` (each line appended; a line break is added first when the text so far is not
    empty: lines `line one`, empty, `line three` gave `line one\n\nline three`; a leading empty line adds nothing),
    `tags=` (cut at `;`, trailing empty pieces dropped, empty pieces inside kept, every `tags=` line appends to the list),
    `title=` (the last wins; the value is the line with every `title=` removed; `My = Title` survives), `visibility=` (the last wins; any text, an empty value is kept; default `public`), and `version=` which is
    ignored. Other lines, including a line with no `=`, are ignored. A missing file is not an error (all defaults).
    Writing produces `version=1`, `id=`, `title=`, one `description=` per line, `tags=` joined by `;`, `visibility=`. Visibility
    numbers: 0 public, 1 friendsOnly, 2 private, 3 unlisted (anything else public).
W3. **Publish-time checks** (source only; they run in the in-game uploader, Steam required): `Contents` must exist and hold
    only folders; `preview.png` must exist, be a PNG of at most 1,024,000 bytes and square with side 256 or 512; `Contents` may only
    contain `mods`, `buildings`, `creative` (error `FolderNotAllowedInContents`, extra text `buildings/ creative/ mods/`);
    files directly in `Contents` or `mods` are errors; each mod folder needs a `mod.info` (in `common/` or a version
    folder from 42.0 up to the game version) whose first line starting `id=` has a non-empty id; a map folder needs `map.info`;
    no file may end in `.exe .dll .bat .app .dylib .sh .so .zip` (except names ending `pyramid.zip`). The upload description
    appends `Workshop ID: <id>`, `Mod ID: <id>` per mod and `Map Folder: <name>` per map folder. Tags offered come from
    `WorkshopTags.txt` ([misc-formats](misc-formats.md) K1).

## Ranges and edge cases (summary)

- Mod ids: any text except blank; compared exactly; spaces inside are fine. Names and descriptions: any text.
- A mod folder with the same id twice, two version folders with the same number: first listed by the file system wins; avoid.
- An empty `Mods=` / no mods: only the install's files; `getActivatedMods()` empty (plus the oracle's own mod).
- Disabled/unavailable mods are invisible to every loader but still answer `getModInfoByID`.
- Save and load: the enabled list of a world is saved with the world by the save/load code (not specified here); a mod missing at
  load time is reported by the loader (source only).

## Randomness

None.

## Lua-visible API

`getModDirectoryTable()` (list of mod folder paths), `getModInfo(folder)` and `getModInfoByID(id)` (a mod object or nil),
`getActivatedMods()` (list of ids), `isModActive(mod)`, `toggleModActive(mod, active)`, `saveModsFile()`, `getMapFoldersForMod(id)`,
`spawnpointsExistsForMod(id, mapFolder)`, `getModFileReader(modId, filename, createIfNull)`, `getModFileWriter(modId, filename,
createIfNull, append)`, `listFilesInModDirectory(modId, directory)`, `getSteamWorkshopItemMods(workshopId)`,
`getBreakModGameVersion()`. The mod object: `getId`, `getName`, `getDescription`, `getDir`, `getCommonDir`, `getVersionDir`,
`getAuthor`, `getModVersion`, `getUrl`, `getCategory`, `getIcon`, `getPosterCount`, `getPoster(index)`, `getTexture`,
`getRequire`, `getIncompatible`, `getLoadAfter`, `getLoadBefore` (lists of text, nil when never given), `getVersionMin`,
`getVersionMax` (game version objects or nil; `tostring` is `major.minor` plus the suffix), `getPacks`, `getTileDefs` (lists),
`isAvailable`, `getSource`, `getWorkshopID`. `SteamWorkshopItem` with `new(folder)`, `readWorkshopTxt()`, `getID`, `getTitle`,
`getDescription`, `getTags`, `getVisibility`, `getAllowedTags()`.

## Harness

`data_mods` (to build): generate the scratch mods with `tests/oracle/misc/mods_gen.py main|edge`, run the oracle with
`probes_mods.lua`, and compare with the engine's mod manager through `mod_ref.py check` semantics (every mod's getter values,
the enabled list, the Lua marker order); `over`, `oneof` and `prof` for the overlay and the one-of rules; `probes_workshop.lua`
for `workshop.txt`. Duplicate ids, equal-numbered version folders and the folder-table order are file system dependent and are
excluded from the comparison. The `require` cycle is excluded (the original crashes).
