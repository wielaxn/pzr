# Options: `options.ini`, the Lua option accessors, key bindings and the other files of the cache directory

Ledger ids: ui.options.* (rows ui.options.file.001 to ui.options.sound.00x, one row per key group; see `.local/ui-work/ledger-C.tsv`)
Tier: exact (file format, key names, ranges, defaults, accessors)
Pinned build: 42.22 (research-lock.json)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/options.md" (fragment in `.local/ui-work/provenance-C.md`)
Status: the key names and the stock file's values are oracle facts (a stock `options.ini` written by the real client in
`.local/golden/screens/cut-g1/client_options.ini` and in `.local/scratch/screens-dwell-discover/client/options.ini`; the `Lua/` files
of a stock client in `.local/scratch/screens-dwell-discover/client/Lua/`). The ranges and defaults in the table come from reading
the original's option declarations. They were checked with `tests/oracle/ui/check_C.py` against the oracle run s1-probes-20261108T041734Z-fdcc77 (probes
`C_options_roundtrip`, `C_options_ranges`, `C_options_side_effects`, `C_menu_files`, and the `options.ini` the stock client of that run
wrote): the file layout, all 155 keys, the 28 round trips, the rejection rules, the derived getters and the file API are confirmed
(`verified`). Not reachable in that run: the effect of the volume setters (the client ran with sound off), the first-run branch and
malformed files (the profile already had an options file), and the parse rule for text lists; those stay `source-only`.

## Behaviour

Player settings live in `options.ini` in the cache directory. The engine owns a fixed set of named options, each with a kind, a
range and a default. The file is read once at start-up and written whenever the Lua option screens, the first start, the resolution
or window mode change, and the quit-from-menu path ask for it. Lua reads and changes the options through `getCore()`; a change is
kept in memory and takes effect (and, for some, an engine side effect such as a volume change or a new font) at once; it reaches the
file only when something calls `getCore():saveOptions()`. Other persistent state of the interface (key bindings, window layout,
saved outfits, sandbox presets, active mods, the server list) lives in other files, most of them written by Lua through the file API.

## Inputs

`<cache>/options.ini` (absent on a first run), the Lua calls, the display (list of modes, monitor work area), the system language.

## Outputs

`<cache>/options.ini`; values returned by the getters; side effects of some setters (sound volumes, fonts, v-sync).

## Rules

### A. The file

O1. **Location and format.** `<cache>/options.ini`. One option per line, `name=value`, no sections. The first line is `version=8`
    (the option file version). Then every option sorted by name **ignoring case** (so `3DGroundItem` first, `autozoom` before
    `badHighlightColor`, `bPerfReflections` between `borderless` and `celsius`, `showWelcomeMessage2` after `shownWelcomeMessageVersion`
    ... the order of the stock file). Lines end with the platform line separator, there is no empty line and **no separator after
    the last line**. The option named `controller` is written as one line per active controller (`controller=<guid>`) and not at
    all when none is active; every other option is exactly one line. Booleans are written `true` or `false`; integers in decimal;
    decimals with Java's shortest text (`1.0`, `0.98`, `0.01`); lists of values joined by their separator with no spaces (`,`
    for most lists, `;` for `zoomLevels2x`). Oracle: `client_options.ini` (155 keys including `version`).

O2. **Reading.** Done once, before the window exists (B1 step 2). If the file does not exist: first-run (O6). Otherwise lines are
    read in order; each line is trimmed; empty lines and lines starting with `#` are ignored; a line without `=` is logged
    (`<file>:<line> <text>`) and ignored; the line is split at the **first** `=` (so values may contain `=`); `version` is read as
    an integer (a non-number is logged `expected version number`); every other pair is offered to the option of that exact name
    (names are case-sensitive); an unknown name is ignored silently; the value text is passed to the option's parse (O3). The file is
    read in two passes in effect: first the engine sets all four `autozoom` entries to false, empties `language` and empties the
    `controller` list; then the pairs are applied. Source: class E. Probe: none for malformed files (would need a prepared options
    file; question QC-options-malformed).

O3. **Option kinds and parse rules** (an out-of-range value is rejected, not clamped: quirk Q212).
    - **Boolean**: accepts `true`, `false`, `1`, `0` (any case); anything else is logged
      (`ERROR BooleanConfigOption.parse() "<name>" string=<text>"`) and the value is unchanged.
    - **Integer**: the text is parsed as a decimal number (so `5.9` is accepted) and truncated toward zero; an unparsable text is logged
      and ignored; a value outside the range is **rejected, not clamped**: `ERROR: IntegerConfigOption.setValue() "<name>" <v> is
      less than min=<m>` (or greater than max) is logged and the old value stays. The same holds for a Lua call of the matching setter.
    - **Double**: same as integer without truncation; `NaN` text is rejected by the range check; out-of-range logged and ignored.
    - **String with a list of values**: the text must equal one of the listed values exactly (case-sensitive); otherwise
      `ERROR: StringConfigOption.setValueFromObject() "<name>" value "<text>" is unknown` is logged and the value stays.
    - **String without a list**: any text; `nil` becomes the empty string. (A maximum length is stored for `language`, `seenNews`
      and `voiceRecordDeviceName`; its enforcement was not examined.)
    - **List** (`autozoom`, the colour options, `mpTextColor`, `singleContextMenu`, `zoomLevels2x`): split at the separator; every part
      is parsed by the element kind and must be valid for the whole text to be accepted (otherwise the whole list is logged and
      ignored, the old value stays); an empty or blank text gives an empty list; lists with a fixed size are padded with the element
      default or cut to size. Colours have three numbers 0.0 to 1.0 (`mpTextColor` three; the others accept any count).
    A value that equals the current one raises no change callback; the options `controllerButtonStyle` and `gamepadBindingPreset`
    fire the events `OptionControllerButtonStyleChanged(<label>)` and `OptionGamepadBindingPresetChanged(<preset>)` when their value
    changes. Source: class E. Probe: C_options_ranges.lua.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_options_ranges.lua):** `setOptionBloodDecals` (0 to 10, stored 10): 11 and -1 rejected (stays 10), 0
    accepted, 5.9 stored as 5; `setOptionFontSize` (1 to 6): 7 and 0 rejected, 1 accepted; `setOptionClockFormat` (1 to 2): 3 and 0
    rejected; `setOptionTooltipFont`: `Huge` and `small` (wrong case) rejected, `Large` accepted; `setOptionChatFadeTime` (0.0 to 10.0): 10.5
    and -0.5 rejected, 10 accepted; `setOptionUIRenderFPS` (10 to 120): 9 and 121 rejected, 10 and 120 accepted. All restored. The 28
    set/read/restore round trips of probe C_options_roundtrip.lua (15 integer, 5 boolean-style, 5 text, 2 decimal, 1 filter) read back the
    stored value after the restore, and the change was visible between: no setter had to save. Stock file of the run
    (`client_options.ini`): 155 lines, `version=8` first, the rest sorted ignoring case, no final line end, every stock value inside its
    table range or value list, `uncappedFPS=false`, `frameRate=60` (check rules O1, O3t and O4).

O4. **After reading** (the engine copies some options to its performance settings and normalises others): the frame cap
    (`frameRate`), uncapped flag, fog quality, view cone opacity, water, puddle quality and lighting rate are applied; **if
    `uncappedFPS` was `true` it is replaced by `false` and the cap is set to 60**; the window width and height become `width` and
    `height`; the per-player zoom, the three performance settings (`perfSkybox`, `perfPuddles`, `bPerfReflections`) are remembered as
    "values at load" (`getPerfSkyboxOnLoad`, `getPerfPuddlesOnLoad`, `getPerfReflectionsOnLoad`: the option screen compares them
    with the current values to say "restart needed"); every active controller GUID is activated; `tieredZombieUpdates` is applied; the
    code font is applied from `codeFontSize`; if `language` is empty it becomes the system language upper-cased (`user.language`,
    two letters, for example `EN`); the file is **written again at once**, so every start normalises the file. Version rules: for
    `version` below 8 the options `textureCompression` and `doWindSpriteEffects` are forced to false whatever the file says.

O5. **When the file is written.** `getCore():saveOptions()` writes it (all keys, sorted, with the current values; the performance,
    window and lighting values are copied from the live settings first). The engine calls it: at the end of reading (O4), on first
    run (O6), in `setResolution(...)`, in `setWindowed(...)`, in `getCore():quit()` from the main menu (no local player), and
    when the first-run language is set. The shipped Lua calls it from the Apply buttons of the option screens and from about 15
    other places (accepting the terms, closing tutorials and first-time dialogs, the co-op and multiplayer screens). **No
    setter saves by itself**, and the engine does not write the file when the game exits; a setting changed without a later
    `saveOptions()` is lost at exit. Source: class E; shipped Lua read for the list of callers only. Oracle: stock file.

O6. **First run** (no `options.ini`). The options keep their declared defaults; `language` is the system language upper-cased; if that
    language is on the list of keyboards with a different key layout, the French-style keyboard flag is set (not persisted);
    the window size is the largest listed display mode whose width is strictly less than the width of the primary monitor's work
    area and whose height is strictly less than its height (if none, 0 by 0); `zoomLevels2x` is set to `50;75;125;150;175;200`; and the
    file is written. The window of a first run is requested full-screen at the desktop size; after the window exists the stored
    `fullScreen` is set from the actual display state (so it is false when the display did not grant full screen, as in the
    oracle's virtual display). If the GPU memory cannot be queried, texture compression is turned on. On a Steam Deck the defaults are
    changed (font size 2, one-menu contexts, container switch 1, auto zoom, zoom levels `75;125;150;175;200`, camera panning on,
    texture compression on, voice off).
    Source: class E.

### B. The options

The table lists every key the engine knows (157 names, the first column is the key in `options.ini`). Kind and range are those of
the original's declaration (`source-only`); "stock" is the value in the oracle file `client_options.ini` (which differs from the
default where the harness or the shipped Lua changed it; `-` = not in the file); "Lua accessors" are the `Core` methods of the Lua
class `Core` that read or write it (`get`/`set`/`is` names as in the class table). Keys marked `file only` are not in the list that
`getCore():getOptionCount()` counts (21 keys: written and read, but they exist as the engine's own settings, copied in and out
at read and write time).

| Key | Kind | Range or values (list: element min, max, default) | Default | Stock file | Lua accessors on `Core` | File only |
|---|---|---|---|---|---|---|
| `3DGroundItem` | boolean | true/false | `true` | `true` | `isOption3DGroundItem`, `setOption3DGroundItem` |  |
| `actionProgressBarSize` | integer | 1 to 4 | `1` | `1` | `getOptionActionProgressBarSize`, `setOptionActionProgressBarSize` |  |
| `aimTextureIndex` | integer | 0 to 17 | `0` | `0` | `getOptionAimTextureIndex`, `setOptionAimTextureIndex` |  |
| `ambientVolume` | integer | 0 to 10 | `5` | `0` | `getOptionAmbientVolume`, `setOptionAmbientVolume` |  |
| `autoDrink` | boolean | true/false | `true` | `true` | `getOptionAutoDrink`, `setOptionAutoDrink` |  |
| `autoProneAtk` | boolean | true/false | `true` | `true` | `isOptionAutoProneAtk`, `setOptionAutoProneAtk` |  |
| `autoRevealPrintMediaMapLocations` | boolean | true/false | `false` | `false` | `getOptionAutoRevealPrintMediaMapLocations`, `setOptionAutoRevealPrintMediaMapLocations` |  |
| `autoWalkContainer` | boolean | true/false | `false` | `false` | `getOptionAutoWalkContainer`, `setOptionAutoWalkContainer` |  |
| `autozoom` | array | list of boolean separated by ",", fixed size 4 | (empty) | `false,false,false,false` | `getAutoZoom`, `setAutoZoom` |  |
| `badHighlightColor` | array | list of decimals 0.0 to 1.0 separated by "," | `1.0,0.0,0.0` | `1.0,0.0,0.0` | `getBadHighlitedColor`, `setBadHighlitedColor` |  |
| `bloodDecals` | integer | 0 to 10 | `10` | `10` | `getOptionBloodDecals`, `setOptionBloodDecals` |  |
| `borderless` | boolean | true/false | `false` | `false` | `getOptionBorderlessWindow`, `setOptionBorderlessWindow` |  |
| `bPerfReflections` | boolean | true/false | `true` | `true` | `getPerfReflections`, `setPerfReflections` |  |
| `celsius` | boolean | true/false | `false` | `false` | `isCelsius`, `setCelsius` |  |
| `chatFadeTime` | double | 0.0 to 10.0 | `0.0` | `0.0` | `getOptionChatFadeTime`, `setOptionChatFadeTime` |  |
| `chatFontSize` | string | one of small, medium, large | `medium` | `medium` | `getOptionChatFontSize`, `setOptionChatFontSize` |  |
| `chatOpaqueOnFocus` | boolean | true/false | `true` | `true` | `getOptionChatOpaqueOnFocus`, `setOptionChatOpaqueOnFocus` |  |
| `clock24Hour` | boolean | true/false | `true` | `true` | `getOptionClock24Hour`, `setOptionClock24Hour` |  |
| `clockFormat` | integer | 1 to 2 | `1` | `1` | `getOptionClockFormat`, `setOptionClockFormat` |  |
| `clockSize` | integer | 1 to 2 | `2` | `2` | `getOptionClockSize`, `setOptionClockSize` |  |
| `codeFontSize` | string | one of Small, Medium, Large | `Medium` | `Medium` | `getOptionCodeFontSize`, `setOptionCodeFontSize` |  |
| `colorblindPatterns` | boolean | true/false | `false` | `false` | `getOptionColorblindPatterns`, `setOptionColorblindPatterns` |  |
| `contentTranslationsEnabled` | boolean | true/false | `true` | `true` | `getContentTranslationsEnabled`, `setContentTranslationsEnabled` |  |
| `contextMenuFont` | string | one of Small, Medium, Large | `Medium` | `Medium` | `getOptionContextMenuFont`, `setOptionContextMenuFont` |  |
| `controller` | array | list of string ("", 256) separated by "," | (empty) | - | (none; engine setting) | yes |
| `controllerButtonStyle` | integer | 1 to 3 | `1` | `1` | `getOptionControllerButtonStyle`, `setOptionControllerButtonStyle` |  |
| `corpseShadows` | boolean | true/false | `true` | `true` | `getOptionCorpseShadows`, `setOptionCorpseShadows` |  |
| `crosshairTextureIndex` | integer | 0 to 2 | `0` | `0` | `getOptionCrosshairTextureIndex`, `setOptionCrosshairTextureIndex` |  |
| `cycleContainerKey` | string | one of control, shift, control+shift, command, command+shift | `shift` | `shift` | `getOptionCycleContainerKey`, `setOptionCycleContainerKey` |  |
| `dblTapJogToSprint` | boolean | true/false | `false` | `false` | `isOptiondblTapJogToSprint`, `setOptiondblTapJogToSprint` |  |
| `disableLightningDuringStorms` | boolean | true/false | `false` | `false` | `getOptionDisableLightningDuringStorms`, `setOptionDisableLightningDuringStorms` |  |
| `doContainerOutline` | boolean | true/false | `true` | `true` | `getOptionDoContainerOutline`, `setOptionDoContainerOutline` |  |
| `doDoorSpriteEffects` | boolean | true/false | `true` | `true` | `getOptionDoDoorSpriteEffects`, `setOptionDoDoorSpriteEffects` |  |
| `doVideoEffects` | boolean | true/false | `true` | `true` | `getOptionDoVideoEffects`, `setOptionDoVideoEffects` |  |
| `doWindSpriteEffects` | boolean | true/false | `false` | `false` | `getOptionDoWindSpriteEffects`, `setOptionDoWindSpriteEffects` |  |
| `dropItemsOnSquareCenter` | boolean | true/false | `false` | `false` | `getOptionDropItemsOnSquareCenter`, `setOptionDropItemsOnSquareCenter` |  |
| `enableDyslexicFont` | boolean | true/false | `false` | `false` | `getOptionEnableDyslexicFont`, `setOptionEnableDyslexicFont` |  |
| `enableLeftJoystickRadialMenu` | boolean | true/false | `true` | `true` | `getOptionEnableLeftJoystickRadialMenu`, `setOptionEnableLeftJoystickRadialMenu` |  |
| `focusloss` | boolean | true/false | `true` | `true` | `getOptionPauseOnFocusloss`, `setOptionPauseOnFocusloss` |  |
| `fogQuality` | integer | 0 to 2 | `0` | `0` | (none; engine setting) | yes |
| `fontSize` | integer | 1 to 6 | `6` | `6` | `getOptionFontSize`, `setOptionFontSize` |  |
| `frameRate` | integer | 24 to 244 | `60` | `60` | (none; engine setting) | yes |
| `fullScreen` | boolean | true/false | `false` | `false` | `isFullScreen`, `setResolution`, `setScreenSize`, `setWindowed` |  |
| `gamepadBindingPreset` | string | text (callback on change) | `Original` | `Original` | `getOptionGamepadBindingPreset`, `setOptionGamepadBindingPreset` |  |
| `goodHighlightColor` | array | list of decimals 0.0 to 1.0 separated by "," | `0.0,1.0,0.0` | `0.0,1.0,0.0` | `getGoodHighlitedColor`, `setGoodHighlitedColor` |  |
| `gotNewBelt` | boolean | true/false | `false` | `false` | `setGotNewBelt` | yes |
| `height` | integer | 0 to 16384 | `720` | `480` | (none; engine setting) | yes |
| `highResPlacedItems` | boolean | true/false | `true` | `true` | `getOptionHighResPlacedItems`, `setOptionHighResPlacedItems` |  |
| `ignoreProneZombieRange` | integer | 1 to 5 | `2` | `2` | `getIgnoreProneZombieRange`, `getOptionIgnoreProneZombieRange`, `setOptionIgnoreProneZombieRange` |  |
| `inventoryContainerSize` | integer | 1 to 3 | `1` | `1` | `getOptionInventoryContainerSize`, `setOptionInventoryContainerSize` |  |
| `inventoryFont` | string | one of Small, Medium, Large | `Medium` | `Medium` | `getOptionInventoryFont`, `setOptionInventoryFont` |  |
| `iso_cursor` | integer | 0 to 6 | `5` | `5` | `getIsoCursorAlpha`, `getIsoCursorVisibility`, `setIsoCursorVisibility` |  |
| `jumpScareVolume` | integer | 0 to 10 | `10` | `0` | `getOptionJumpScareVolume`, `setOptionJumpScareVolume` |  |
| `language` | string | text up to 64 | (empty) | `EN` | `getOptionLanguageName`, `setOptionLanguageName` |  |
| `leaveKeyInIgnition` | boolean | true/false | `false` | `false` | `getOptionLeaveKeyInIgnition`, `setOptionLeaveKeyInIgnition` |  |
| `lightFPS` | integer | 5 to 60 | `15` | `15` | (none; engine setting) | yes |
| `lockCursorToWindow` | boolean | true/false | `false` | `false` | `getOptionLockCursorToWindow`, `setOptionLockCursorToWindow` |  |
| `macosIgnoreMouseWheelAcceleration` | boolean | true/false | `true` | - | `getOptionMacOSIgnoreMouseWheelAcceleration`, `setOptionMacOSIgnoreMouseWheelAcceleration` |  |
| `macosMapHorizontalMouseWheelToVertical` | boolean | true/false | `true` | - | `getOptionMacOSMapHorizontalMouseWheelToVertical`, `setOptionMacOSMapHorizontalMouseWheelToVertical` |  |
| `mapViewPause` | boolean | true/false | `true` | `true` | `getOptionMapViewPause`, `setOptionMapViewPause` |  |
| `maxActiveRagdolls` | integer | 5 to 60 | `20` | `20` | `getMaxActiveRagdolls`, `setMaxActiveRagdolls` |  |
| `maxChatOpaque` | double | 0.0 to 1.0 | `1.0` | `1.0` | `getOptionMaxChatOpaque`, `setOptionMaxChatOpaque` |  |
| `maxCrosshairOffset` | integer | 0 to 11 | `5` | `5` | `getOptionMaxCrosshairOffset`, `setOptionMaxCrosshairOffset` |  |
| `maxTextureSize` | integer | 1 to 4 | `1` | `1` | `getMaxTextureSize`, `getOptionMaxTextureSize`, `setOptionMaxTextureSize` |  |
| `maxVehicleTextureSize` | integer | 1 to 4 | `2` | `2` | `getMaxVehicleTextureSize`, `getOptionMaxVehicleTextureSize`, `setOptionMaxVehicleTextureSize` |  |
| `measurementsFormat` | string | one of Imperial, Metric | `Metric` | `Metric` | `getOptionMeasurementFormat`, `setOptionMeasurementFormat` |  |
| `meleeOutline` | boolean | true/false | `false` | `false` | `getOptionMeleeOutline`, `setOptionMeleeOutline` |  |
| `minChatOpaque` | double | 0.0 to 1.0 | `1.0` | `1.0` | `getOptionMinChatOpaque`, `setOptionMinChatOpaque` |  |
| `modelTextureMipmaps` | boolean | true/false | `false` | `false` | `getOptionModelTextureMipmaps`, `setOptionModelTextureMipmaps` |  |
| `moodleSize` | integer | 1 to 7 | `7` | `7` | `getOptionMoodleSize`, `setOptionMoodleSize` |  |
| `mpTextColor` | array | list of decimals 0.0 to 1.0 separated by ",", fixed size 3 | (empty) | `1.0,1.0,1.0` | `getMpTextColor`, `setMpTextColor` |  |
| `musicActionStyle` | integer | 1 to 2 | `1` | `1` | `getOptionMusicActionStyle`, `setOptionMusicActionStyle` |  |
| `musicLibrary` | integer | 1 to 3 | `1` | `1` | `getOptionMusicLibrary`, `setOptionMusicLibrary` |  |
| `musicVolume` | integer | 0 to 10 | `10` | `0` | `getOptionMusicVolume`, `setOptionMusicVolume` |  |
| `noTargetColor` | array | list of decimals 0.0 to 1.0 separated by "," | `1.0,1.0,1.0` | `1.0,1.0,1.0` | `getNoTargetColor`, `setNoTargetColor` |  |
| `objHighlightColor` | array | list of decimals 0.0 to 1.0 separated by "," | `0.98,0.56,0.11` | `0.98,0.56,0.11` | `getObjectHighlitedColor`, `setObjectHighlitedColor` |  |
| `panCameraWhileAiming` | boolean | true/false | `true` | `true` | `getOptionPanCameraWhileAiming`, `setOptionPanCameraWhileAiming` |  |
| `panCameraWhileDriving` | boolean | true/false | `false` | `false` | `getOptionPanCameraWhileDriving`, `setOptionPanCameraWhileDriving` |  |
| `perfPuddles` | integer | 0 to 3 | `0` | `0` | `getPerfPuddles`, `setPerfPuddles` |  |
| `perfSkybox` | integer | 0 to 2 | `1` | `1` | `getPerfSkybox`, `setPerfSkybox` |  |
| `populateServerListOnStart` | boolean | true/false | `false` | `false` | `isPopulateServerListOnStart`, `setPopulateServerListOnStart` |  |
| `precipitationSpeedMultiplier` | double | 0.01 to 1.0 | `1.0` | `1.0` | `getOptionPrecipitationSpeedMultiplier`, `setOptionPrecipitationSpeedMultiplier` |  |
| `progressBar` | boolean | true/false | `false` | `false` | `setOptionProgressBar` |  |
| `puddles` | integer | 0 to 2 | `0` | `0` | (none; engine setting) | yes |
| `rackProgress` | boolean | true/false | `true` | `true` | `getOptionRackProgress`, `setOptionRackProgress` |  |
| `radialMenuKeyToggle` | boolean | true/false | `true` | `true` | `getOptionRadialMenuKeyToggle`, `setOptionRadialMenuKeyToggle` |  |
| `reloadDifficulty` | integer | 1 to 3 | `2` | `2` | `setOptionReloadDifficulty` |  |
| `reloadRadialInstant` | boolean | true/false | `false` | `false` | `getOptionReloadRadialInstant`, `setOptionReloadRadialInstant` |  |
| `renderPrecipIndoors` | boolean | true/false | `true` | `true` | `isRenderPrecipIndoors`, `setRenderPrecipIndoors` |  |
| `renderPrecipitation` | integer | 1 to 3 | `1` | `1` | `getOptionRenderPrecipitation`, `setOptionRenderPrecipitation` |  |
| `reticleCameraZoom` | boolean | true/false | `false` | `false` | `getOptionReticleCameraZoom`, `setOptionReticleCameraZoom` |  |
| `reticleMode` | integer | 0 to 1 | `0` | `0` | `getOptionReticleMode`, `setOptionReticleMode` |  |
| `reticleTextureIndex` | integer | 0 to 6 | `0` | `0` | `getOptionReticleTextureIndex`, `setOptionReticleTextureIndex` |  |
| `riversideDone` | boolean | true/false | `false` | `false` | `isRiversideDone`, `setRiversideDone` | yes |
| `rosewoodSpawnDone` | boolean | true/false | `false` | `false` | (none; engine setting) | yes |
| `screenFilter` | string | one of nearest, linear | `nearest` | `nearest` | `getOptionScreenFilter`, `setOptionScreenFilter` |  |
| `searchModeOverlayEffect` | integer | 1 to 4 | `1` | `1` | `getOptionSearchModeOverlayEffect`, `setOptionSearchModeOverlayEffect` |  |
| `seenNews` | string | text up to 64 | (empty) | (empty) | `getSeenUpdateText`, `setSeenUpdateText` |  |
| `shoulderButtonContainerSwitch` | integer | 1 to 3 | `1` | `1` | `getOptionShoulderButtonContainerSwitch`, `setOptionShoulderButtonContainerSwitch` |  |
| `showAimTexture` | boolean | true/false | `false` | `false` | `getOptionShowAimTexture`, `setOptionShowAimTexture` |  |
| `showChatTimestamp` | boolean | true/false | `false` | `false` | `isOptionShowChatTimestamp`, `setOptionShowChatTimestamp` |  |
| `showChatTitle` | boolean | true/false | `false` | `false` | `isOptionShowChatTitle`, `setOptionShowChatTitle` |  |
| `showConnectionInfo` | boolean | true/false | `false` | `false` | `isOptionShowConnectionInfo`, `setOptionShowConnectionInfo` |  |
| `showCraftingXP` | boolean | true/false | `true` | `true` | `getOptionShowCraftingXP`, `setOptionShowCraftingXP` |  |
| `showCursorWhileAiming` | boolean | true/false | `false` | `false` | `getOptionShowCursorWhileAiming`, `setOptionShowCursorWhileAiming` |  |
| `showFirstAnimalZoneInfo` | boolean | true/false | `true` | `true` | `getOptionShowFirstAnimalZoneInfo`, `setOptionShowFirstAnimalZoneInfo` |  |
| `showFirstTimeSearchTutorial` | boolean | true/false | `true` | `true` | `isShowFirstTimeSearchTutorial`, `setShowFirstTimeSearchTutorial` | yes |
| `showFirstTimeSneakTutorial` | boolean | true/false | `true` | `true` | `isShowFirstTimeSneakTutorial`, `setShowFirstTimeSneakTutorial` | yes |
| `showItemModInfo` | boolean | true/false | `true` | `true` | `getOptionShowItemModInfo`, `setOptionShowItemModInfo` |  |
| `shownWelcomeMessageVersion` | double | 0.0 to 1000.0 | `0.0` | `0.0` | `getShownWelcomeMessageVersion`, `setShownWelcomeMessageVersion` | yes |
| `showReticleTexture` | boolean | true/false | `true` | `true` | `getOptionShowReticleTexture`, `setOptionShowReticleTexture` |  |
| `showServerInfo` | boolean | true/false | `false` | `false` | `isOptionShowServerInfo`, `setOptionShowServerInfo` |  |
| `showSurvivalGuide` | boolean | true/false | `true` | `false` | `getOptionShowSurvivalGuide`, `setOptionShowSurvivalGuide` |  |
| `showValidTargetReticleTexture` | boolean | true/false | `true` | `true` | `getOptionShowValidTargetReticleTexture`, `setOptionShowValidTargetReticleTexture` |  |
| `showWelcomeMessage2` | boolean | true/false | `true` | `true` | `getOptionShowWelcomeMessage`, `setOptionShowWelcomeMessage` |  |
| `showYourUsername` | boolean | true/false | `true` | `true` | `isShowYourUsername`, `setShowYourUsername` |  |
| `sidebarSize` | integer | 1 to 6 | `6` | `6` | `getOptionSidebarSize`, `setOptionSidebarSize` |  |
| `simpleClothingTextures` | integer | 1 to 3 | `1` | `1` | `getOptionSimpleClothingTextures`, `setOptionSimpleClothingTextures` |  |
| `simpleWeaponTextures` | boolean | true/false | `false` | `false` | `getOptionSimpleWeaponTextures`, `setOptionSimpleWeaponTextures` |  |
| `singleContextMenu` | array | list of boolean separated by "," | (empty) | `false,false,false,false` | `getOptionSingleContextMenu`, `setOptionSingleContextMenu` |  |
| `soundVolume` | integer | 0 to 10 | `10` | `0` | `getOptionSoundVolume`, `getRealOptionSoundVolume`, `setOptionSoundVolume` |  |
| `targetColor` | array | list of decimals 0.0 to 1.0 separated by "," | `1.0,1.0,1.0` | `1.0,1.0,1.0` | `getTargetColor`, `setTargetColor` |  |
| `temperatureDisplayCelsius` | boolean | true/false | `false` | `false` | `getOptionDisplayAsCelsius`, `getOptionTemperatureDisplayCelsius`, `setOptionDisplayAsCelsius` |  |
| `termsOfServiceVersion` | integer | -1 to 1000 | `-1` | `1` | `getTermsOfServiceVersion`, `setTermsOfServiceVersion` | yes |
| `textureCompression` | boolean | true/false | `false` | `false` | `getOptionTextureCompression`, `setOptionTextureCompression` |  |
| `tieredZombieUpdates` | boolean | true/false | `true` | `true` | `getOptionTieredZombieUpdates`, `setOptionTieredZombieUpdates` | yes |
| `timedActionGameSpeedReset` | boolean | true/false | `true` | `true` | `getOptionTimedActionGameSpeedReset`, `setOptionTimedActionGameSpeedReset` |  |
| `toggleToAim` | boolean | true/false | `false` | `false` | `isToggleToAim`, `setToggleToAim` |  |
| `toggleToRun` | boolean | true/false | `false` | `false` | `isToggleToRun`, `setToggleToRun` |  |
| `toggleToSprint` | boolean | true/false | `true` | `true` | `isToggleToSprint`, `setToggleToSprint` |  |
| `tooltipFont` | string | one of Small, Medium, Large | `Small` | `Small` | `getOptionTooltipFont`, `setOptionTooltipFont` |  |
| `tutorialDone` | boolean | true/false | `false` | `false` | `isTutorialDone`, `setTutorialDone` | yes |
| `uiRenderFPS` | integer | 10 to 120 | `60` | `60` | `getOptionUIRenderFPS`, `setOptionUIRenderFPS` |  |
| `uiRenderOffscreen` | boolean | true/false | `true` | `true` | `getOptionUIFBO`, `setOptionUIFBO` |  |
| `uncappedFPS` | boolean | true/false | `true` | `false` | (none; engine setting) | yes |
| `updateSneakButton` | boolean | true/false | `true` | `false` | `getOptionUpdateSneakButton`, `setOptionUpdateSneakButton` | yes |
| `usePhysicsHitReaction` | boolean | true/false | `true` | `true` | `getOptionUsePhysicsHitReaction`, `setOptionUsePhysicsHitReaction` |  |
| `validTargetReticleTextureIndex` | integer | 0 to 6 | `3` | `3` | `getOptionValidTargetReticleTextureIndex`, `setOptionValidTargetReticleTextureIndex` |  |
| `vehicleEngineVolume` | integer | 0 to 10 | `10` | `0` | `getOptionVehicleEngineVolume`, `setOptionVehicleEngineVolume` |  |
| `vehicleStreamerMode` | boolean | true/false | `false` | `false` | `getOptionStreamerMode`, `setOptionStreamerMode` |  |
| `vehiclesWarningShow` | boolean | true/false | `false` | `false` | `isVehiclesWarningShow`, `setVehiclesWarningShow` | yes |
| `viewConeOpacity` | integer | 0 to 5 | `3` | `3` | (none; engine setting) | yes |
| `voiceAGCMode` | integer | 1 to 3 | `2` | `2` | `getOptionVoiceAGCMode`, `setOptionVoiceAGCMode` |  |
| `voiceEnable` | boolean | true/false | `true` | `false` | `getOptionVoiceEnable`, `setOptionVoiceEnable` |  |
| `voiceMode` | integer | 1 to 3 | `3` | `3` | `getOptionVoiceMode`, `setOptionVoiceMode` |  |
| `voiceRecordDeviceName` | string | text up to 256 | (empty) | (empty) | `getOptionVoiceRecordDeviceName`, `setOptionVoiceRecordDevice`, `setOptionVoiceRecordDeviceName` |  |
| `voiceVADMode` | integer | 1 to 4 | `3` | `3` | `getOptionVoiceVADMode`, `setOptionVoiceVADMode` |  |
| `voiceVolumeMic` | integer | 0 to 10 | `10` | `0` | `getOptionVoiceVolumeMic`, `setOptionVoiceVolumeMic` |  |
| `voiceVolumePlayers` | integer | 0 to 10 | `5` | `0` | `getOptionVoiceVolumePlayers`, `setOptionVoiceVolumePlayers` |  |
| `vsync` | boolean | true/false | `false` | `false` | `getOptionVSync`, `setOptionVSync` |  |
| `water` | integer | 0 to 2 | `0` | `0` | (none; engine setting) | yes |
| `width` | integer | 0 to 16384 | `1280` | `640` | (none; engine setting) | yes |
| `workstationHighlightColor` | array | list of decimals 0.0 to 1.0 separated by "," | `0.56,0.98,0.11` | `0.56,0.98,0.11` | (none; engine setting) |  |
| `worldItemHighlightColor` | array | list of decimals 0.0 to 1.0 separated by "," | `0.5,1.0, 1.0` | `0.5,1.0,1.0` | `getWorldItemHighlightColor`, `setWorldItemHighlightColor` |  |
| `worldMapBrightness` | double | 0.0 to 1.0 | `1.0` | `1.0` | `getOptionWorldMapBrightness`, `setOptionWorldMapBrightness` |  |
| `zoom` | boolean | true/false | `true` | `true` | `getOptionZoom`, `setOptionZoom` |  |
| `zoomLevels2x` | array | list of integers 25 to 250 separated by ";" | (empty) | `25;50;75;125;150;175;200;250` | `getOptionZoomLevels2x`, `setOptionZoomLevels2x`, `setScreenSize` |  |

Notes on the table. (0) A list option whose default is shown as (empty) starts as that many elements of the element default: `autozoom` and `singleContextMenu` four times `false`, `mpTextColor` three times `1.0`, `zoomLevels2x` no element. (1) The stock values `soundVolume=0`, `musicVolume=0`, `ambientVolume=0`, `jumpScareVolume=0`, `vehicleEngineVolume=0`, the
voice volumes, `voiceEnable=false`, `width=640`, `height=480` (this run) come from the oracle harness (audio silenced, small window), not from
the game. (2) `showSurvivalGuide=false`, `updateSneakButton=false`, `zoomLevels2x=25;50;75;125;150;175;200;250` and `termsOfServiceVersion=1` are
set by the shipped Lua (option screens, terms dialog) during the run that wrote the file; the engine's own first-run values are the
defaults in the table (and `zoomLevels2x` `50;75;125;150;175;200`, O6). (3) `workstationHighlightColor` has no Lua accessor in this
build; the engine keeps it. (4) `macosIgnoreMouseWheelAcceleration` and `macosMapHorizontalMouseWheelToVertical` are listed by
`getOptionCount()` but written only on macOS. (5) The default of `worldItemHighlightColor` in the declaration is the text
`0.5,1.0, 1.0` (a space before the last number); it reads as 0.5, 1.0, 1.0.

### C. Accessors that do more than get and set one key

O7. **Side effects of setters** (applied at once):
    - `setOptionSoundVolume(v)`: also sets the master volume of the effects group of the sound engine to `v / 10`
      (`getOptionSoundVolume()` returns the integer 0 to 10; `getRealOptionSoundVolume` exists too). The same for
      `setOptionMusicVolume(v)` (music group), `setOptionVehicleEngineVolume(v)` (vehicle engine group). `setOptionAmbientVolume(v)`
      stores `v` in the option but **sets the ambience group to 1.0 regardless of `v`**; `getAmbientVolume()` of the sound
      manager returns 1.0. `setOptionJumpScareVolume` only stores. The four volumes are applied from the file at start-up in the same
      way (`/ 10`). Volume 0 to 10 are the only legal values.
    - `setOptionVSync(b)` sets the option and switches the display's v-sync at once on the render thread.
    - `setOptionCodeFontSize(name)` stores and selects the code font (`Small`, `Medium`, `Large`; other names select `Small`).
    - `setOptionTooltipFont(name)` stores and refreshes the object tooltip font.
    - `setOptionUIFBO(b)` stores and, when the in-game screen is current, switches offscreen interface rendering at once.
    - `setOptionTieredZombieUpdates(b)` stores and switches the zombie update scheduler.
    - `setOptionScreenFilter(text)` stores (`nearest` or `linear`) and `getScreenFilter()` returns 9728 for `nearest` and 9729 for
      `linear` (the OpenGL constants), changing the sampling of the final pass (`spec/render/final-pass.md`).
    - `setOptionVoiceEnable(b[, restart])`, `setOptionVoiceMode`, `...VADMode`, `...AGCMode`, `...VolumeMic`, `...VolumePlayers`,
      `setOptionVoiceRecordDeviceName` also push the value to the voice system; `setOptionVoiceRecordDevice(i)` with `i >= 1` stores
      the name of record device `i - 1` (`getOptionVoiceRecordDevice()` returns 1 + the index of the stored name, 0 when absent or when
      sound is off).
    - `setPerfSkybox`, `setPerfPuddles`, `setPerfReflections` store only; the "on load" getters keep the values read at start.
    - `setOptionActiveController(index, bool)` activates a controller by its GUID (adds/removes it in the list that is written as
      the `controller` lines); `getOptionActiveController(guid)` tests it.
    - `setAutoZoom(player, b)` also tells the camera buffer.
    - `setObjectHighlitedColor`, `setTargetColor`, `setNoTargetColor`, `setGoodHighlitedColor`, `setBadHighlitedColor`,
      `setWorldItemHighlightColor`, `setMpTextColor` write r, g, b (alpha is not stored; the getters return alpha 1.0).
    `getMpTextColor()`: when no colour has been stored, a random bright colour is picked once (each channel
    `(random 0..134 + 120) / 255`) and stored (random, not compared).

O8. **Getters that do not return the stored value** (quirk Q207). `getOptionReloadDifficulty()` always returns 2. `isOptionProgressBar()` (quirk Q207)
    always returns true. `getOptionTextureCompression()` is the stored flag AND the build's "texture compression allowed" test.
    `getOptionUsePhysicsHitReaction()` is false in multiplayer and on the server. `getOptionFontSizeReal()` returns the stored
    `fontSize` for 1 to 5; for 6 ("auto") it returns a size from the screen height h: `s = floor((h - 1080) / 132) + 1`, clamped
    to 0..10; `s=0` gives 1, `s=1` gives 2, `s=2,3` give 3, `s=4,5,6` give 4, `s=7..10` give 5. `getIsoCursorAlpha()` maps the
    stored `iso_cursor` 0 to 6 to 0.0, 0.05, 0.1, 0.15, 0.3, 0.5, 0.75. `getIgnoreProneZombieRange()` maps `ignoreProneZombieRange`
    1 to 5 to -1.0, 1.5, 2.0, 2.5, 3.0. `isOptionSimpleClothingTextures(isZombie)` is false for stored 1, `isZombie` for 2, true for 3.
    `getOptionControllerButtonStyleString()` is the label of the style code. `getVersionNumber()` is `42.22`, `getVersion()` is
    `42.22.0 e013dbb529` (oracle: `version.txt`), `getGameVersion()` an object with `getMajor()` 42, `getMinor()` 22.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_options_side_effects.lua; screen height 720):** `getIsoCursorAlpha()` for `iso_cursor` 0 to 6 =
    0, 0.05, 0.1, 0.15, 0.3, 0.5, 0.75 (floats: 0.05000000074505806 and so on); `getIgnoreProneZombieRange()` for 1 to 5 = -1, 1.5, 2,
    2.5, 3; `getOptionFontSizeReal()` for sizes 1 to 6 = 1, 2, 3, 4, 5, 1 (6 gives 1 at height 720 because floor((720 - 1080) / 132) + 1
    is negative and clamps to 0); `getOptionReloadDifficulty()` is 2 after `setOptionReloadDifficulty(1)`; `isOptionProgressBar()` is true after
    `setOptionProgressBar(false)`; `isOptionSimpleClothingTextures(false/true)` for 1, 2, 3 = false/false, false/true, true/true;
    `getOptionCount()` = 136 and `getOptionByIndex(0)` is `reticleMode` (integer, value 0): declaration order. `getOptionTextureCompression()` is
    false and `getOptionUsePhysicsHitReaction()` true in this solo client. **Not observable in the run:** the sound-volume effects
    and the ambient rule (the client ran with sound off: the sound manager reported 0 for all volumes and `getAmbientVolume` 0, which is
    the silent manager's answer, not the engine's 1.0); `setOptionAmbientVolume(3)` did store 3.

O9. **Accessors without a key** (kept in memory only): `getOptionModsEnabled`/`setOptionModsEnabled` (default true; when false no
    mods are loaded on the next load), `getOptionOnStartup(name)`/`setOptionOnStartup(name, value)` (a per-process map; the option
    screens use it to compare "values at start"), `isDefaultOptions()` (true when no file existed at start), `isAnimPopupDone`,
    `isModsPopupDone`, `isShowFirstTimeVehicleTutorial`, `isShowFirstTimeWeatherTutorial`, `isShowPing`, `isForceSnow`,
    `isZombieGroupSound`, `isCollideZombies`, `isDisplayCursor`, `isDisplayPlayerModel`, `isFlashIsoCursor`, `isNoSave`, `isAzerty`,
    `getBlinkingMoodle`, `getPoisonousBerry`, `getPoisonousMushroom`, `getSelectedMap`, `getAccountUsed`, `isTutorial`, `isChallenge`,
    `getChallengeID`, `getGameMode`/`setGameMode`. None is written to the file. `getOptionCount()` returns 136 and `getOptionByIndex(i)`
    returns the i-th option object (0-based, in declaration order, not sorted) with `getName()`, `getValueAsString()`, `getType()`.

### D. Window, resolution, frame rate

O10. **Resolution and window mode.** `getCore():getScreenWidth()/getScreenHeight()` return the current window size (the options
    `width`, `height` hold the last saved size). `getCore():setResolution("<w>x<h>")` splits at `x`, trims, changes the display mode
    (or the virtual size when the game viewport is used), and saves the options. `setResolutionAndFullScreen(w, h, full)` does the
    same without saving. `setWindowed(b)` switches full screen (`fullScreen=!b` stored) and saves. A change of the screen size
    fires `OnResolutionChange(oldW, oldH, newW, newH)` once (not when the size is unchanged), recreates the offscreen buffers, and
    logs `Screen resolution changed from <w>x<h> to <w>x<h> fullScreen=<bool>`. `supportRes(w, h)` is true when the display lists a
    full-screen-capable mode of that size. `fullScreen` and `borderless` apply at the next window creation.

O11. **The list of resolutions.** `getCore():getScreenModes()` returns a Lua array (1-based) of strings `"<w> x <h>"` (single spaces).
    The first call creates `<cache>/Lua/screenresolution.ini` listing the display's modes in the display's order, **de-duplicated
    on width and height**, one per line as `<w> x <h> ` (trailing space, CRLF line end); later calls read the file back (each line
    trimmed). The list is therefore frozen after the first call. Oracle: stock file `screenresolution.ini` of 195 bytes starts
    `320 x 200`, `320 x 240`, `640 x 350`, `640 x 400`, `720 x 400`, `640 x 480`, `720 x 480`, `768 x 480`, ... (the windowing system's
    mode list).

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_menu_files.lua):** `getScreenModes()` returned 16 entries, the first `320 x 200`, `320 x 240`, `640 x 350`,
    `640 x 400`, `720 x 400`, `640 x 480`, `720 x 480`, `768 x 480`, `800 x 500`, `864 x 486` (width, space, `x`, space, height; no trailing space
    in the returned strings). The file API ran as specified in O15: write creates; a second write with append gives three lines; a
    write without append leaves one; names with `..` are refused (writer and reader return nil, a warning `relative paths not allowed` per call); the extensions `bin` and `lua` are
    refused (nil); a reader on a missing file without the create flag is nil, with the flag it returns a reader and the file exists
    afterwards; a name with a sub folder creates the folder.

O12. **Frame cap, v-sync, interface frame rate.** The options `frameRate` (24 to 244, default 60), `uncappedFPS`, `lightFPS`
    (lighting update rate, 5 to 60, default 15; `setLightingFPS` clamps to 1 to 120), `uiRenderFPS` (10 to 120, default 60),
    `uiRenderOffscreen`, `vsync`, `water` (0 to 2), `puddles` (0 to 2; `setPuddlesQuality` > 2 or < 0 gives 0), `fogQuality` (0 to 2),
    `viewConeOpacity` (0 to 5) are applied through the performance settings object (`getPerformance()`), see rule B20 of
    `boot-and-flow.md`. `getPerformance():setFramerate(n)` sets the cap to n; `setFramerateUncapped(b)` sets the flag.

### E. Key bindings (engine side)

O13. **The binding table.** The engine holds a table name to binding: key code, alternative key code, and flags shift, ctrl, alt. The
    table is filled by Lua: `getCore():addKeyBinding(name, key, altKey, shift, ctrl, alt)` (all required) adds or replaces the entry;
    `getCore():reinitKeyMaps()` empties it. `getKey(name)` returns the key code (0 when unbound or unknown), `getAltKey(name)` the
    alternative code, `getKeyBinding(name)` an object (name, key, altKey, shift, ctrl, alt; for an unknown name the "empty"
    binding named `empty` with all zero). Key codes are the keyboard scan codes of the original (for example 1 Escape, 17 W,
    57 Space, 42 and 54 shift, 29 and 157 ctrl, 56 and 184 alt) and 10000 plus the button number for mouse buttons (10000 left,
    10001 right). `isKey(name, code)` is true when `code` equals the binding's key or alt key **and** the modifier test passes:
    a binding for a modifier key itself needs that modifier down; a binding with shift/ctrl/alt flags needs those down; two
    bindings on the same key that differ in modifiers are told apart by which set matches the keys currently down (the one
    whose modifiers match wins; the other reports "not pressed"); a mouse-button code passes when that button is down. The names
    of the actions are in the Lua global class `KeybindId` (ids are the same strings the bindings file uses, for example `Main Menu`).
    The probe for the lookups, the constants and the modifier cases is written in `spec/ui/input.md` (rules I22, I28, I29; probe
    `A_input_keybindings.lua`); it is not repeated here.

O14. **The bindings file** is written and read by Lua, not by the engine: `<cache>/Lua/keysB42.ini` through the file API (O15).
    Observed format (oracle: stock client file, 95 lines): first line `VERSION=2`; then sections `[Player Control]`, `[Combat]`,
    `[Vehicle]`, `[UI]` ... one line per action `Action name=key:<code>` with optional `;altCode:<code>` and flags `;shift:true`,
    `;ctrl:true`, `;alt:true`; a key code of 0 means unbound. If `keysB42.ini` does not exist and an old `keys.ini` does, Lua reads the
    old file. The file is created empty at first read (`getFileReader(name, true)`). Bindings of actions that mods add are appended
    in the same file by Lua. Source: oracle file; shipped Lua read to see which calls it makes.

### F. The files of the cache directory

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77):** `keysB42.ini` of the stock profile has 95 lines, first line `VERSION=2`, sections `[Player Control]`,
    `[Combat]`, `[Vehicle]`, `[UI]`, `[Hotkeys]`, `[Multiplayer]`, `[Voice]`, `[NPC Interaction]`, `[Audio]`, `[Debug]`, `[Search Mode]`.

O15. **The Lua file API (all that Lua can do to the cache).** `getFileWriter(name, createIfMissing, append)` opens `<cache>/Lua/<name>`
    for writing (UTF-8) and returns a writer with `write` and `close`; `getFileReader(name, createIfMissing)` opens it for reading
    and returns a line reader (`readLine`, `close`) or nil; `cacheFileExists(name)` tests `<cache>/Lua/<name>`;
    `getModFileWriter/getModFileReader(modId, name, ...)` use the mod's folder (or `<cache>/mods/<name>` without a mod id);
    `serverFileExists(name)` tests `<cache>/Server/<name>`. A name containing `..` is refused (a log warning
    `relative paths not allowed`; the function returns nil/false). Writers only accept the extensions `ini`, `cfg`, `txt`, `log`,
    `json`; others return nil. Missing folders in the name are created. `append=false` truncates.

O16. **Files the engine itself reads or writes** (cache directory names, oracle: stock client scratch directory):
    - `options.ini` (O1); `console.txt` (all console output); `version.txt` (two lines: `42.22.0 e013dbb529`, then
      `revision=e013dbb529 pzbullet=1.0.0.28`, no final newline); `logs.zip`, `Logs/` (log files with a date stamp);
    - `latestSave.ini` (two lines, CRLF: the world name and the game mode; written when a solo game starts loading; the world name is
      the timestamp text `2026-11-07_22-41-06` for a game started from the menu, oracle `motion-camx1/client/latestSave.ini`);
    - `mods/default.txt` (active mods, script format, B8), `mods/reset-mods-42_00.txt` (marker);
    - `Saves/<mode>/<world>/` (one folder per game; `mods.txt` inside in the same script format; world files not specified here);
    - `Sandbox Presets/*.cfg` (sandbox presets, names listed sorted by `getSandboxPresets()` without the extension);
    - `db/ServerList.db` or `db/ServerListSteam.db` (the saved server list, a database; `getServerList()`; the deprecated
      `getServerListFile()` returns `ServerList.txt` or `ServerListSteam.txt`);
    - `joypads/<guid>.config` (per-controller axis and button mapping, `Version=2`, keys `Name`, `MovementAxisX`, `MovementAxisXFlipped`,
      ..., `AButton`, `BButton`, `XButton`, `YButton`, `LBumper`, `RBumper`, `L3`, `R3`, `Back`, `Start`, `DPadUp/Down/Left/Right`,
      `TriggersFlipped`, `TriggerLeft`, `TriggerRight`; read at connect time, lines beginning `//` and blank lines ignored, a
      version of 1 means "defaults"; saved by `saveControllerSettings(i)`);
    - `Lua/screenresolution.ini` (O11), `Workshop/`, `Recording/`, `Crafting/`, `messaging/`, `Server/` (server settings), `tmp/`;
    - the debug editors keep `<name>-options.ini` files (only in debug runs).

O17. **Files only Lua writes** (names found in the shipped Lua; all through the file API into `<cache>/Lua/`): `keysB42.ini` (O14),
    `layout.ini` (window positions and sizes of the in-game windows, read when a game starts and written on `OnPostSave`), `entityLayout.ini`,
    `emote.ini`, `ModOptions.ini` (mod option values), `pz_modlist_settings.cfg` (mod list screen), `invited.ini`, `host.ini` (co-op host
    settings), `CheatPanel.ini`, `saved_outfits.txt`, `saved_builds.txt`, `statisticsDebug.log`, `LuaGlobals.log`,
    `forageMissingItems.log`. In a fresh stock client these exist after a menu visit as empty files: `entityLayout.ini`, `layout.ini`,
    `saved_builds.txt`, `saved_outfits.txt` (oracle). Their formats are the shipped Lua's and are not specified here.

### G. Gamepad, language, terms, survival guide

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, main menu of a fresh profile):** files present in `<cache>/Lua`: `keysB42.ini`, `saved_outfits.txt`,
    `saved_builds.txt`, `screenresolution.ini`; absent: `keys.ini`, `layout.ini`, `entityLayout.ini`, `ModOptions.ini`, `host.ini`,
    `invited.ini`, `emote.ini`, `CheatPanel.ini`, `pz_modlist_settings.cfg` (so `layout.ini` and `entityLayout.ini` are created
    later than the menu, not at it: the earlier scratch listing had them after a game). `getSandboxPresets()` has 0 entries,
    `getServerList()` 0 entries and `getServerListFile()` returns `ServerList.txt` (no Steam). `version.txt` rule: `getVersion()` =
    `42.22.0 e013dbb529`, `getVersionNumber()` = `42.22`, `getGameAndBuildVersion()` = `42.22.0`, major 42, minor 22.

O18. Gamepad: the options `controllerButtonStyle` (1 to 3), `gamepadBindingPreset` (text, default `Original`), `shoulderButtonContainerSwitch`
     (1 to 3), `enableLeftJoystickRadialMenu`, `radialMenuKeyToggle`, `reloadRadialInstant`, `controller` (active GUIDs, O1); the
     per-controller file is O16.
O19. Language: option `language` (the code the translation system uses; set by `setOptionLanguageName`, read by the translation
     loader at the next Lua reset or start-up; `contentTranslationsEnabled` selects content translation files); the language list comes from
     the translations (see `spec/ui/translations.md`).
O20. Flags kept in the file: `termsOfServiceVersion` (-1 to 1000, default -1; the terms dialog compares it with Lua's constant), `showSurvivalGuide`
     (default true; the stock oracle file has false), `showWelcomeMessage2`, `shownWelcomeMessageVersion`, `tutorialDone`,
     `showFirstTimeSneakTutorial`, `showFirstTimeSearchTutorial`, `showFirstAnimalZoneInfo`, `riversideDone`, `rosewoodSpawnDone`,
     `vehiclesWarningShow`, `gotNewBelt`, `seenNews`.

## Edge cases

- Duplicate keys in the file: the last one wins (each line is applied in order).
- A key with an empty value (`seenNews=`): applied as an empty string; for a number the parse fails and is logged.
- `width`/`height` of 0 are legal in the file (range 0 to 16384).
- `zoomLevels2x` elements are integers 25 to 250 separated by `;`.
- Options not in the list are ignored, including those of other builds.
- `getCore():getOptionByIndex` returns objects whose `getValueAsString` gives the text that would be written.

## Randomness

`mpTextColor` first value (O7). Nothing else.

## Lua-visible API

The option getters and setters of `Core` named in the table above (the `Option` accessors, the colour accessors, the auto zoom and performance accessors), plus `getScreenModes`,
`setResolution`, `setResolutionAndFullScreen`, `setWindowed`, `saveOptions`, `loadOptions`, `isFullScreen`, `isDefaultOptions`,
`addKeyBinding`, `reinitKeyMaps`, `getKey`, `getAltKey`, `getKeyBinding`, `isKey`, `getVersion`, `getVersionNumber`,
`getGameVersion`, `getSaveFolder` of `Core`; `getFileWriter`, `getFileReader`, `getModFileWriter`, `getModFileReader`, `cacheFileExists`,
`serverFileExists`, `getSandboxPresets`, `getServerList`, `getLatestSave`, `saveControllerSettings` as globals; `KeybindId`, `Keyboard`
(constants).

## Examined / not examined

Final status of the ledger rows of this spec (2026-11-08): 16 verified, 12 source-only (sound-volume effects and the ambient rule: the
oracle client ran with sound off; first run and malformed files: the profile existed; text-list parsing; the colour and microphone
setters; the controller files; the language and flag options; window changes).

Examined: every option declaration of the class behind `getCore()`, the file reader and writer, the accessor bodies, the file API,
the controller file, the stock files of a real client run.
Not examined: the formats of the Lua-owned files beyond `keysB42.ini`; the account database of the server list; the exact keys of
`Saves/` world folders; the key code constants beyond the ones read here; how `maxLength` is enforced; the options of the
dedicated server (a different file).

## Quirks

- Changing the ambient volume has no audible effect.
- `getOptionReloadDifficulty` and `isOptionProgressBar` ignore the stored value.
- An out-of-range value is rejected rather than clamped.
- `uncappedFPS` cannot persist.
- `showItemModInfo` shares its key text with `showCraftingXP` in the retired writer; the current writer writes both keys.

## Harness

`ui_options`: probes `tests/oracle/ui/probes/C_options_roundtrip.lua`, `C_options_ranges.lua`, `C_menu_files.lua`,
`C_options_side_effects.lua`; plus a diff of a stock `options.ini` against the table above (`tests/oracle/ui/` compare script by
the coordinator).
