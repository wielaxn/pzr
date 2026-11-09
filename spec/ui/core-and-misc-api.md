# Core, mode, sandbox, mods, map and utility names the interface calls

Ledger ids: ui.core.* (see `.local/ui-work/ledger-C.tsv`)
Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/core-and-misc-api.md" (fragment in `.local/ui-work/provenance-C.md`)
Status: written from the original's sources (class E) for the names the call census (`spec/ui/call-census.md`) found that no other spec
named, then checked with `tests/oracle/ui/check_C.py` against the oracle run s5-probes-20261108T050658Z-7998f0 (probes `C_core_misc_api.lua`, `C_audio_misc.lua`). Rules
carrying "Measured" are `verified`; the quirk Q210 and the rules about the dedicated server, multiplayer and sound stay `source-only`
(reasons in "Examined / not examined").
Quirks are cited as (quirk Q2xx), `docs/parity/fixes.md`.

## Behaviour

The interface Lua asks the engine many small questions: what mode the process runs in, which debug and platform flags are set, what the
sandbox settings are, which mods are active, which maps exist, how fast the screens may draw. The answers come from a few global
flags and option objects. This spec gives each answer; names that only read simulation state (players, items, world) are listed in the
final table and belong to the sim specs.

## Inputs

Process mode flags (client, server, debug), platform, the sandbox option object, the mod lists, the map folders, performance settings.

## Outputs

Return values to Lua; a few stored flags that other engine code reads.

## Rules

### A. Mode and platform

N1. **Mode globals.** `isClient()` is true only in a client that is connected to a server (false in the menu, in a solo game and on
    the dedicated server). `isServer()` is true only in the dedicated server process (false in every client, solo included).
    `isMultiplayer()` is `isClient() or isServer()`. `isDemo()` is always false. `isDebugEnabled()` is true when the process was
    started in debug mode (`-debug`). The global `getDebug()` is true in debug mode **or** on a dedicated server started with its own
    debug flag; `getCore():getDebug()` is the debug-mode flag alone. `getCore():isDedicated()` is the same as `isServer()`.
    In the oracle client all of these are false. Source: class E (the global function table and the core object). Probe: C_core_misc_api.lua.

N2. **Platform and Steam.** `getSteamModeActive()` is true when the process runs with the Steam services (false with `-nosteam`
    and in the oracle runs). `isSteamRunningOnSteamDeck()` is true only in Steam mode on a Steam Deck. `isSystemMacOS()` is true when the
    operating system name contains `OS X`; `isSystemWindows()` when it starts with `Win`. `getFileSeparator()` returns the operating
    system's path separator (a one-character string, `/` on Linux). `getStreamModeActive()` is the option `vehicleStreamerMode`
    (options.md). Source: class E.

N3. **Quit cooldown.** `isQuitCooldown()` is true when the safety system says the local player must wait before disconnecting:
    on a server with PvP and the safety system on and a disconnect delay above 0, while any local player still has a cooldown
    left. Otherwise (every solo game, every server without those settings) false. Source: class E (reading of the first
    condition only; the per-player cooldown arithmetic is not specified here).

### B. Core object

N4. **Small Core members.** `getCore():setIsSelectingAll(b)` stores a flag. While the flag is on, the mouse is over the inventory
    window and the control key is down, a held movement key (forward, backward, left or right) whose key code is 30 (the key A) is
    treated as not held by the character input, so that "select all" in the inventory does not walk the character; the shipped Lua
    sets the flag true while the inventory pane has focus and false when it loses it. `setSelectedMap(name)` / `getSelectedMap()`
    store a text only (the map selected on the map-choice screen; not saved). `getBulletVersion()` returns the version text of the
    physics library (`1.0.0.28` in this build; oracle: the second line of `version.txt`). `getDefaultZoomLevels()` returns a Lua
    list (java list, `size()` and `get(i)`) of the zoom levels in percent in this order: 250, 225, 200, 175, 150, 125, 100, 75,
    50, 25 (the levels of the zoom choices; data in the engine, `source-only`). The option `zoomLevels2x` keeps only entries of
    this list: when the option text is applied, each `;`-separated number that equals a level is kept once, 100 is always added, and
    the result is sorted from largest to smallest; unknown numbers and empty parts are dropped silently (options.md O12).
    `getCore():setConsoleDotTxtSizeKB(n)` clamps n to 512 to 102400.

N5. **Voice test members.** `getCore():setTestingMicrophone(b)` switches the voice system's microphone test on or off.
    `getMicVolumeIndicator()` returns the current microphone loudness as a whole number (0 when no receive buffer exists, that is when
    voice is off); `getMicVolumeError()` is true when there is no receive buffer or the microphone reported an error (so true when
    voice is off); `getServerVOIPEnable()` is the flag for server voice chat: **true** in a solo client and the menu (measured, corrects the first draft: the
    flag defaults to true and a server changes it). Measured (oracle run s5-probes-20261108T050658Z-7998f0): voice off gives indicator 0, error true, server flag true. Source: class E.

N6. **Performance settings object** (`getPerformance()`; options.md O12 for the option keys): `getFramerate()` is the frame cap,
    `isFramerateUncapped()` the uncapped flag, `getFogQuality()` 0 to 2, `getWaterQuality()` 0 to 2, `getPuddlesQuality()` 0 to 2,
    `getViewConeOpacity()` 0 to 5, `getLightingFPS()` the lighting update rate (default 15), `getUIRenderFPS()` the option
    `uiRenderFPS` when the interface is drawn offscreen and the frame cap otherwise. Setters: `setViewConeOpacity(n)` clamps n to 0
    to 5; `setFogQuality(n)` clamps to 0 to 2; `setPuddlesQuality(n)` sets 0 for n outside 0 to 2; `setLightingFPS(n)` clamps to 1 to
    120. `SystemDisabler.getUncappedFPS()` and `getEnableAdvancedSoundOptions()` are two flags that default to false and that nothing in
    the engine sets (Lua may call their setters); the shipped Lua reads them to decide whether to show the unlimited frame-rate choice
    and the advanced sound page. Source: class E (performance settings and the system-disabler flags). Measured values (stock):
    cap 60, lighting 15, view cone 3, fog 0, water 0, puddles 0, `getUIRenderFPS` 60 (C_menu_frame_rate.lua).

### C. Sandbox options

N7. **The sandbox object.** `getSandboxOptions()` returns the one options object of the process (the same object every time).
    `getOptionByName(name)` returns the option named `name` (names are the sandbox variable names, for example `Zombies`,
    `DayLength`, `Basement.SpawnFrequency`) or nil for an unknown name; `set(name, value)` on an unknown name fails with "unknown SandboxOption"
    (a host exception: logged, the call returns nothing, the script goes on; boot-and-flow bridge rule E3 of `spec/lua-bridge`). An option object offers `getValue`, `setValue`, `getDefaultValue` (the integer options' declared
    default, an integer); the other members of option objects belong to the sandbox spec. Members used by the screens: `getAllClothesUnlocked()` (the option `AllClothesUnlocked`),
    `getTimeSinceApo()` (the option `TimeSinceApo`, an integer), `isUnstableScriptNameSpam()` (always false in this build),
    `resetToDefault()` (every option back to its default), `copyValuesFrom(other)` (every option takes the value of the option with the same
    index in `other`; nil raises), `toLua()` (writes every option into the global table `SandboxVars`, creating the nested tables
    of dotted names), `loadGameFile(presetName)` (see N8). A text option's `getSplitCSVList()` returns a set of the value text with all
    white space removed and split at commas (an empty text gives a set holding one empty string).

N8. **Preset files.** `loadGameFile(name)` runs `media/lua/shared/Sandbox/<name>.lua` (the installed presets: the file must `return` a
    table of sandbox values), forgetting any earlier run of that file, and copies every value found into the options; a missing
    file is not an error: the call returns true and changes nothing; a file that does not return a table, or a Lua error, is logged and
    the call returns false. User presets are separate (`Sandbox Presets/<name>.cfg` in the cache, `getSandboxPresets()` lists the names
    without the extension, sorted by text; `deleteSandboxPreset(name)` removes one; a preset name must not contain `/`, `\`, `:`, `;`, `"`
    or `.`, and must not be empty). Source: class E.

N9. **The shutoff draws.** `randomWaterShut(m)` and `randomElectricityShut(m)` turn the "water shutoff" / "electricity shutoff" choice
    `m` (2 to 9; the sandbox choice index) into a day number: for m = 2, 3, 4, 5, 6 water is a uniform whole number in [0, 30), [0, 60), [0,
    180), [0, 360), [0, 1800) and electricity [14, 30), [14, 60), [14, 180), [14, 360), [14, 1800); for m = 7, 8 both are in [60, 180)
    and [180, 360); for m = 9 both give 2147483647 (never); any other m gives -1 (no shutoff at a set time; the world starts with
    services on). Measured ({S5}, 400 draws each): water for choices 2, 3, 5 had maxima 29, 59, 359 (ranges ending at 30, 60, 360: the upper bound is excluded;
    never the bound itself), electricity 29, 59, 359 from minimum 14; choice 6: water 2 to 1795, electricity 18 to 1797; choices 7 and 8: 60 to
    179 and 180 to 359; choice 9: 2147483647 every time; choice 1: -1 every time. Default sandbox (Zombies 4, default 4, TimeSinceApo 1,
    AllClothesUnlocked false) read back.
    The values are random (statistical tier). `source-only`.

### D. Mods and maps

N10. **Active mod lists.** `ActiveMods.getById(id)` returns the list named `id` (compared ignoring case after trimming); an unknown id
     creates an empty list that stays for the process; a nil or blank id raises. The ids in use: `default` (the list in `mods/default.txt`,
     edited by the mod screen), `currentGame` (the list of the game being started or running) and `loaded` (the set actually loaded
     in the current Lua world). A list has `getMods()` (a java list of ids) and `getMapOrder()` (map names). `copyFrom(other)` replaces
     the two lists with copies of the other's. `ActiveMods.requiresResetLua(list)` is true when the list's mods differ (order matters)
     from the loaded set: the menu then runs `getCore():ResetLua(list, reason)` before starting a game (boot-and-flow.md B14b).
     Source: class E (the active-mods list class).

N11. **Map groups.** A `MapGroups` object (constructed from Lua) groups map folders. `createGroups()` lists the map folders of the active
     mods of the list `currentGame` (the `media/maps/<name>` folders of every active mod, both its common and its version folder, except a
     folder named `challengemaps`) and of the installed game, keeps those that have a `map.info` file, and merges maps that name each
     other in `lots=` lines of `map.info` (read line by line, trimmed) into one group, so a mod map that builds on the base map shares its
     group. `getNumberOfGroups()` is the number of groups; `getMapDirectoriesInGroup(i)` lists a group's folders (index out of range:
     a logged host exception, no value returned); `setWorld(i)` sets the world map to the group's folders joined with `;`. **Measured (oracle run s5-probes-20261108T050658Z-7998f0, installed game, no mods):** one group of 11 folders in this order: `Echo Creek, KY`,
     `March Ridge, KY`, `Rosewood, KY`, `Fallas Lake, KY`, `Brandenburg, KY`, `Riverside, KY`, `Irvington, KY`, `Valley Station, KY`, `West Point, KY`,
     `Ekron, KY`, `Muldraugh, KY` (the same text as the map option of the started game); a bad index returns nothing. The order with mods was
     not examined. `createRegionFile()` (a global) builds a Lua list of
     `{name, file}` records, one per map folder of the selected world map (the text split at `;`, trimmed) that has a
     `spawnpoints.lua`, with `file` = `media/maps/<folder>/spawnpoints.lua`; when the world map is `DEFAULT` it first resolves it
     through a map group and raises if there is more than one group. `getLotDirectories()` returns the list of lot folders of the world map
     setting (11 entries at the menu of the installed game, the same eleven folders, as a java list). `setSpawnRegion(name)` sets the chosen spawn region of a
     multiplayer client (a no-op elsewhere).

N12. **Map info.** `getMapInfo(dir)` (the text up to the first `;` is used) returns a table about the map folder, or nil if the map is unknown:
     `description`, `dir`, `lots` (see the quirk), `thumb`, `title`, `worldmap`, `spawnSelectImagePyramid`, `zoomX`, `zoomY`, `zoomS`
     (numbers), `demoVideo`, `only_for_game_mode`; a key whose value is nil is absent (measured for `Muldraugh, KY`: keys `demoVideo`,
     `description`, `dir`, `lots`, `spawnSelectImagePyramid`, `title`, `zoomS`, `zoomX`, `zoomY`, with `lots` an empty table: the base map has no
     lot lines, so the quirk below could not be seen; unknown map: nil). **Quirk Q210:** the `lots` table never holds more than one entry: every lot folder of
     the map is written to the key 1.0, so only the last survives (a map with two lot folders reports one).

N13. **Save and file tests.** `checkSaveFolderExists(name)` is true if `Saves/<name>` exists in the cache (name relative to the saves
     folder; the game mode folder is part of it, for example `Sandbox/demo`); `fileExists(path)` tests a path inside the game files or
     the active mods (the lookup that resolves a game file name, so a mod can shadow a file); `sanitizeWorldName(text)` replaces spaces with `_`,
     deletes `/ \ ? * < > : |` and trims the result. `getOnlinePlayers()` returns a java list of the players of the server (on the server
     and on a client the connected players; an empty list in solo and in the menu).

### E. Lua helpers

N14. **Table helpers.** `copyTable(t)` returns a new table with every entry of `t`, tables copied recursively (a deep copy that has no
     cycle guard: a table that contains itself overflows the stack), other values shared; metatables are not copied; `copyTable(nil)` returns
     an empty table. `copyTable(to, from)` first empties `to` and then fills it the same way, returning `to`. `mergeTable(t1, t2, ...)`
     returns a new array holding the entries 1 to `#ti` of each table in turn (nil entries inside skipped, other keys ignored). `#ti` is the
     length of the table: a table whose first entry is nil has length 0 and adds nothing (measured: merging `{1,2}`, `{3}`, `{nil,5}`,
     `{a=1}` gives `{1,2,3}`, not 4 entries; deep copy and `copyTable(to, from)` as described: measured).

N15. **Type tests.** `instanceof(value, "ClassName")` is false for nil; true when the value is an object of the engine class of that
     name (or a subclass; the names are the Lua-visible class names of the class tables), or, for the names `LuaClosure`, `LuaJavaInvoker`,
     `PZNetKahluaTableImpl`, `KahluaTableImpl`, when the value has that representation; an unknown name gives false.
     `typeof(value)` returns the engine class's simple name for an object, the string stored under the key `Type` for a table that has one, and
     the Lua type name otherwise (`nil`, `number`, ...). `isTable(x)` (and `isFunction`, `isNil`) are plain Lua functions of the shipped
     `shared/env.lua`, not engine functions: `isTable(x)` is `type(x) == "table"`.

N16. **`string.sort(a, b)`** (a function the game adds to the string library) compares two strings by their UTF-16 code units and returns
     true when `a` is **greater** than `b`, false otherwise (also false for equal strings). The shipped Lua uses it as `not
     string.sort(a, b)`, which is "a is not greater than b" and is also true for equal strings (quirk Q211: the comparator is not a strict
     order: it answers true for equal strings, which a sort may not rely on). `string.len`, `string.gsub`,
     `string.gmatch` and the other standard string functions: `spec/lua-vm/unicode-strings.md` and `error-texts.md`.

### F. Survival guide

N17. **Survival guide entries.** The survival guide is a registry of entries made at start-up (about 100 base entries, in registration order)
     that mods can extend. `SurvivalGuideEntry.getAll()` returns them as a java list in registration order. An entry has `getTitle()`
     (a translation key made of the entry id), `getDescription()` (a translation key; only entries with a sub category have one),
     `getSubCategory()` (the id of the parent entry, nil for a top-level category), `getCategoryImage()` (the texture name of the
     category), and two lists of key names: keyboard actions (a binding name such as `Forward`, `Interact`, or a translation key for a
     mouse button) and controller button icons (markup such as `<JOYPAD:AButton,28,28>`). **Measured (oracle run s5-probes-20261108T050658Z-7998f0):** 96 entries in this build (the probe's list, kept in
     `.local/ui-work/survival-guide-ids.tsv`, not in `spec/data/` because the ids and keys are game data). Every title key has the form
     `SurvivalGuide_<id>_title`; a top-level category (15 of the 96, the first is `movement`) also has a `SurvivalGuide_<id>_category_image` key and a
     description; sub-category entries (81) have a title and the parent id; the parent ids seen are movement, interactable, combat, crafting,
     ranching, character, vehicles, food_and_water, farming, fishing, cleaning and others (the TSV has all). Registration order: movement
     first.

### G. Audio members

N18. **Hand-off to the audio spec.** The audio names found by the census are part of the sound features of characters and items:
     - **Measured (oracle run s5-probes-20261108T050658Z-7998f0):** `setConditionNoSound(2)` on a new axe (condition maximum 13) gives 2, `(-5)` gives 0 and the item reports broken,
       `(maximum + 50)` gives 13, `setCondition(1)` then gives 1; `playSoundLocal` of an unknown sound returns the number 0 (sound off);
       `setBreakSound("x")` then `getBreakSound()` gives `x`; `triggerMusicIntensityEvent` of an unknown event, the health-panel check and the
       listener fix ran without an error.
     - `getPlayer():playSoundLocal(name)` starts the sound on the character's own emitter without sending it to other players
       (the plain `playSound` also sends it over the network in multiplayer); it returns the same kind of handle as `playUISound` (0 when
       the sound is off or unknown).
     - `GameSounds.fix3DListenerPosition(inMenu)` places the sound engine's listener: with `inMenu` true at the origin facing a fixed
       direction; false at each local player's position (height times 3) facing the isometric camera direction (components -0.7071,
       -0.7071, 0), skipping a player with the deaf trait; it does nothing when sound is off. (`source-only`: the numbers come from
       the source; the audio spec owns the listener model.)
     - `item:setConditionNoSound(n)` sets the condition like `setCondition(n)` (clamped to 0 .. condition maximum; broken when 0) but
       plays neither the break sound nor the damaged sound; `setCondition(n)` plays the break sound when the condition goes from above 0 to 0 and the
       damaged sound when it goes down. The same for `ComboItem`, `DrainableComboItem` and `Radio` objects (inherited). The cheat
       setting "unlimited condition" and the tutorial keep an item from losing condition.
     - `thumpable:setBreakSound(name)` stores the sound name that plays when the object is destroyed; `getBreakSound()` returns it.
     - `MusicIntensityConfig.checkHealthPanelVisible(character)` (called by the health window): for a player, the first
       time a bitten body part is seen it stores the world age in hours under the mod-data key `HealthPanel_SeeBite` of the player and
       triggers the music intensity event `HealthPanel_SeeBite`; it never triggers twice until `restoreToFullHealth(character)` (called
       when the player is restored to full health) clears the key. `player:triggerMusicIntensityEvent(id)` triggers the
       event of that id on the player's intensity list. The numbers of the events are the music tables (spec/audio).

## Edge cases

- `isClient()` is also false while a client connects (until the connection details arrive).
- `getMapInfo` for a map folder of a mod uses the mod's `map.info`.
- `sanitizeWorldName("")` returns the empty string; the caller must check.

## Randomness

N9 (uniform integers). The tip and preview random numbers belong to the screens.

## Lua-visible API

All names in the table below.

## Examined / not examined

Final status of the ledger rows of this spec (2026-11-08): 18 verified, 5 source-only (see below for the reasons).

Examined: the global functions, the Core members, the sandbox members, the mod list, map group creation, the performance setters, the
string sort, the audio hand-offs, as listed. Verified by the oracle run s5-probes-20261108T050658Z-7998f0: N1, N2, N4 to N7, N9 (with the excluded bound), N10, N11 (installed game only), N12
(keys), N13 to N17, N18 (condition, break sound, no errors). Source-only, with the reason: Q210 (the base map has no lot lines: needs a
mod map with two), N3 (needs a PvP server), N5 with voice on, N8 (only the missing preset was tried), N18 listener and music rules (sound
off: only "no error" observed), the effect of `setIsSelectingAll` (needs key input over the inventory). Not examined: the order and priority
inside map groups with mods; the per-player safety cooldown; the microphone test internals; the sandbox option screen members.

## Quirks

Q210 (getMapInfo lots), Q211 (string.sort); Q212 (out-of-range options, options.md O3), Q213 and Q214 (events.md E13, boot-and-flow.md B21) are registered in `docs/parity/fixes.md` too.

## Harness

`ui_core`: probes `tests/oracle/ui/probes/C_core_misc_api.lua` (menu) and `C_audio_misc.lua` (world); `tests/oracle/ui/check_C.py`.

## Names found by the call census

Disposition: rule id; "sim API getter, behaviour in spec X"; "not behaviour". (Names the census listed that belong to the world, items
and player simulation are left to their specs and are not in this table.)

| Name (class or global) | Disposition |
|---|---|
| `isClient`, `isServer`, `isMultiplayer`, `isDemo`, `isDebugEnabled`, `getDebug`, `Core:getDebug`, `Core:isDedicated` | N1 |
| `getSteamModeActive`, `isSteamRunningOnSteamDeck`, `isSystemMacOS`, `getFileSeparator` | N2 |
| `isQuitCooldown` | N3 |
| `Core:setIsSelectingAll`, `Core:setSelectedMap`, `Core:getBulletVersion`, `Core:getDefaultZoomLevels` | N4 |
| `Core:getMicVolumeIndicator`, `Core:getMicVolumeError`, `Core:getServerVOIPEnable`, `Core:setTestingMicrophone` | N5 |
| `PerformanceSettings:getFogQuality`, `getLightingFPS`, `getPuddlesQuality`, `getUIRenderFPS`, `getViewConeOpacity`, `getWaterQuality`, `isFramerateUncapped`, `setViewConeOpacity`; `SystemDisabler.getUncappedFPS`, `getEnableAdvancedSoundOptions` | N6 |
| `getSandboxOptions`, `SandboxOptions:getOptionByName`, `getAllClothesUnlocked`, `getTimeSinceApo`, `isUnstableScriptNameSpam`, `resetToDefault`, `copyValuesFrom`, `toLua`, `IntegerSandboxOption:getDefaultValue`, `StringSandboxOption:getSplitCSVList` | N7 |
| `SandboxOptions:loadGameFile` | N8 |
| `SandboxOptions:randomWaterShut`, `randomElectricityShut` | N9 |
| `ActiveMods.getById`, `ActiveMods:copyFrom` | N10 |
| `MapGroups:createGroups`, `MapGroups:getNumberOfGroups`, `createRegionFile`, `getLotDirectories`, `setSpawnRegion` | N11 |
| `getMapInfo` | N12 (quirk Q210) |
| `checkSaveFolderExists`, `fileExists`, `sanitizeWorldName`, `getOnlinePlayers` | N13 |
| `copyTable`, `mergeTable` | N14 |
| `instanceof`, `typeof`, `isTable` | N15 (`isTable` is Lua-defined) |
| `string.sort` (as `String:sort`), `String:len`, `String:gsub`, `String:gmatch` | N16; `len`, `gsub`, `gmatch`: spec/lua-vm/unicode-strings.md |
| `SurvivalGuideEntry.getAll`, `getTitle`, `getDescription`, `getSubCategory`, `getCategoryImage` | N17 |
| `IsoPlayer:playSoundLocal`, `GameSounds.fix3DListenerPosition`, `ComboItem/DrainableComboItem/Radio:setConditionNoSound`, `IsoThumpable:setBreakSound`, `MusicIntensityConfig:checkHealthPanelVisible`, `IsoPlayer:triggerMusicIntensityEvent` | N18 |
| `Thermoregulator:getCoreTemperatureUI` | sim API getter (body temperature shown by the health window), behaviour in the body-skills / temperature specs |
| `WorldGenUtils:getFiles(path)`, `getFilesNum()`, `getFile(i)` | `getFiles` lists every `.lua` file under a game-media path recursively (paths relative to the install, forward slashes) into the object; `getFilesNum()` is the count; `getFile(i)` is the i-th (0-based; out of range raises). Debug tool of the world generator; not behaviour of the interface |
| `WorldMapSettings:getFileVersion` | sim API getter (version number read from the world map settings file), behaviour in spec/ui/map-view.md |
| `ErosionConfig:getDebug`, `ErosionConfig$Debug:getEnabled`, `ErosionMain:getConfig`, `ErosionSeason:getDawn`, `getDusk` | sim API getters, erosion spec |
| `BasementsV1:*`, `Basements.getAPIv1` | basements spec (map session) |
| `DebugType:debugln`, `printStackTrace`, `warn` | log writers: write a line (or the stack) to the log under the debug type; not behaviour of the interface |
| `PZMath.clampFloat`, `clamp_01` | `clampFloat(v, min, max)` and `clamp_01(v)` return v limited to the range (0 to 1); pure maths |
| `HaloTextHelper.addTextWithArrow`, `ItemCodeOnCreate.*`, `CharacterProfessionDefinition.getCharacterProfessionDefinition`, `getCharacterProfessionDefinition`, `CreditsRole*`, `XuiManager.GetDefaultSkin`, `Translator.getMoveableDisplayName` | other specs (windows-and-widgets, items, translations) |
| `ModData.getOrCreate`, `SGlobalObjects.*`, `CGlobalObjects.registerSystem`, `MapItem.getSingleton`, `VehicleType.getTypeFromName`, `DesignationZoneAnimal.getAllZones`, `ItemPickerJava.fillContainer`, `RainManager.isRaining`, `getZomboidRadio`, `getTileOverlays`, `getContainerOverlays`, `getPuddlesManager`, `getSearchMode`, `getHairStylesInstance`, `copyClothingItem`, `colorToTable`, `screenToIsoX`, `screenToIsoY`, `ZombRand`, `ZombRandFloat`, `instanceItem`, `getCheatTypes` | sim API getter or helper; behaviour in the world, items and player specs (not researched here) |
