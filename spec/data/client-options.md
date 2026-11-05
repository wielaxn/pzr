# Client options: `options.ini`

Ledger id: data.options.client.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

`options.ini` in the cache folder holds the player's own settings (graphics, sound, interface, controls helpers). The
dedicated server reads and writes the same file with the same code, so the whole format and every numeric range was
measured on the server oracle (experiments E46, E46b, E46c, E46 bounds and frame-rate runs; checker
`tests/oracle/options/check_core_bounds.py`: 220 expectations over 55 numeric options, 2 explained differences, plus the
frame-rate runs). What a **graphical client** does with the values (windows, render settings) is not specified here.
Written by a spec writer who read the decompiled source (class E) for the declaration list and the load/save steps;
rules about word lists are partly **source only** (marked). Provenance entry: `spec/PROVENANCE.md`.

Machine-readable table: [client-options.tsv](client-options.tsv): `index` (position in the Lua-visible list; empty for the
options that exist only in the file), `name`, `type`, `default`, `min`, `max`, `allowed` (word list), `kind`. Defaults
come from `getCore():getOptionByIndex(i):getDefaultValue()` (golden run `20261103T203656Z-c89586`) and, for the file-only
options, from the file a fresh dedicated server wrote (golden scratch of `20261103T201400Z-15ee99`). Note that a real
client's first file differs in `width`/`height` (the server writes 1280 x 720; the client picks the largest display mode
that fits the screen), `language` (the system language, upper case) and `zoomLevels2x` (below). Related:
[server-options](server-options.md) I2 (the same line reader).

## The table

C1. 157 keys: 78 boolean, 49 integer, 12 string, 12 array (including `controller`) and 6 double. 136 are the options
    `getCore():getOptionCount()` lists (in the order of the tsv); 20 exist only in the file (`kind` = `file-only`: window
    size, frame rates, tutorial flags, quality levels...); `controller` is the 21st file-only key and is written only when
    a controller is active (I6). Two of the 136, `macosIgnoreMouseWheelAcceleration` and
    `macosMapHorizontalMouseWheelToVertical`, are **not written on other platforms than macOS**, so a Linux file holds
    154 keys plus the `version` line. Source: golden file and dump.
C2. Numeric ranges (`min`, `max`) were each tested: the value `max` and `min` written in the file survive a load, and
    `max + 1` and `min - 1` are rejected (the option keeps its earlier value). `frameRate` (24 to 244) needs
    `uncappedFPS=false` in the file to be kept (run 244 and 24 kept, 245 and 23 rejected). Source: oracle.
C3. String options with a word list (tsv `allowed`; exact letter case, nothing else is accepted): `contextMenuFont`,
    `codeFontSize`, `inventoryFont`, `tooltipFont` (`Small`, `Medium`, `Large`), `measurementsFormat` (`Imperial`,
    `Metric`), `chatFontSize` (`small`, `medium`, `large`), `screenFilter` (`nearest`, `linear`), `cycleContainerKey`
    (`control`, `shift`, `control+shift`, `command`, `command+shift`). Oracle: `Large` accepted for the first
    group, `Huge` rejected, `large` rejected for `inventoryFont`, `Large` rejected for `chatFontSize`, `ctrl` rejected for
    `cycleContainerKey`, `control+shift` and `linear` accepted, `Imperial` accepted. The full lists come from the source
    (not every word was tried). Other string options (`language`, `seenNews`, `voiceRecordDeviceName`,
    `gamepadBindingPreset`) take any text and **are not cut to their declared length** (`seenNews` of 70
    characters stayed whole).
C4. Boolean words as for the other option files: `true`, `false`, `1`, `0` in any case (`vsync=1` and `borderless=TRUE`
    accepted; `zoom=yes` rejected). Integers are read as decimal numbers and cut (`soundVolume=10.7` is read as 10).
    A rejected value keeps the earlier one (usually the default).
C5. Array options: `targetColor`, `noTargetColor`, `objHighlightColor`, `worldItemHighlightColor`,
    `workstationHighlightColor`, `goodHighlightColor`, `badHighlightColor` (three numbers 0.0 to 1.0, separated by `,`;
    a short list of the three-number lists is filled up with 1.0: `objHighlightColor=0.1,0.2` gave `0.1,0.2,1.0`; `targetColor=1,0,0` is written
    `1.0,0.0,0.0`), `mpTextColor` (three numbers 0 to 1; `0.5,0.5,2.0` rejected whole), `autozoom` (4 booleans, one per
    player slot, padded with false), `singleContextMenu` (4 booleans), `zoomLevels2x` (whole numbers 25 to 250 separated by
    `;`). One bad element rejects the **whole** list and leaves the earlier one (E46: `30;60;300;40` left the list as
    it was). A blank value is a valid empty list.
C6. `zoomLevels2x` has **no default list in the table** (empty), but the first file a game writes (no `options.ini`
    yet) contains `50;75;125;150;175;200`; a file lacking the key (E46b) reads as empty.
C7. Language: `language` empty after a read is replaced by the system language in upper case (`user.language`). Not tested
    on the oracle (the oracle's file always had a value).

## File

I1. Place `<cachedir>/options.ini`. If it does not exist at start the game writes one with the defaults (C6 values
    included) and does not read. Otherwise it reads it as the server option file ([server-options](server-options.md)
    I2) with the version word `version` (lower case). The version is a whole number; the current one is **8**.
I2. A key is matched exactly (`FULLSCREEN` does not match `fullScreen`; ` zoom = false` has the key `zoom `). Unknown keys
    and a line without `=` are ignored. Duplicate keys apply in order. Source: E46 (all of these), no whole-read failure
    case was tried here (it is the same reader as the server file, an empty key fails the read).
I3. (quirk Q048) Upgrade: when the file version is below 8, the options `textureCompression` and `doWindSpriteEffects` are read as
    `false` whatever the file says (E46: version 7 with both `true` gave `false`; E46b: version 8 kept `true`).
I4. (quirk Q048) Side effects of reading that change what is written back (all measured): `uncappedFPS=true` (also the default when the
    key is missing) is turned into `uncappedFPS=false` with `frameRate=60`; `fogQuality`, `viewConeOpacity`, `lightFPS`,
    `frameRate`, `puddles`, `water`, `width`, `height`, `tieredZombieUpdates` are copied into the render and update
    settings and written back from them (the same values for valid input); the `controller` guids are handed to the
    controller manager and written back from it.
I5. After reading, the game **always rewrites the file**: first line `version=8`, then every key in case-insensitive
    alphabetical order of the key name (`3DGroundItem` first, `bPerfReflections` right after `borderless`: the sort compares lower-cased text), as `name=value` with the platform's line end, **no comments and no blank lines**,
    no trailing line end after the last. Values: booleans `true`/`false`, integers plain, doubles Java text (`1.0`),
    arrays joined by their separator. Rejected and unknown input is dropped. The file is also written whenever an
    option is changed in the options screens. Source: golden files.
I6. `controller` is written as one line per active controller guid (`controller=<guid>`), none when there are none; on
    reading, a line holds a list separated by `,` and each element becomes an entry (E46: `controller=guid1,guid2`
    came back as two lines).

## Lua-visible API

`getCore()` returns the single core object. Options: `getOptionCount()` (136), `getOptionByIndex(i)` (0 based; returns an
option object with `getName`, `getType` (`boolean`, `integer`, `double`, `string`, `array`), `getValueAsString`,
`getDefaultValue`, `getMin`, `getMax`, `parse`, `isValidString`, `getTooltip`), and one getter per option with the shape
`getOption<Name>()` (for example `getOptionFontSize`, `getOptionSoundVolume`, `getOptionLanguageName`,
`getOptionClock24Hour`, `getOptionCycleContainerKey`, `getOptionMeasurementFormat`) plus matching setters; a few
others: `getIsoCursorVisibility`, `getMaxZoom`, `getMinZoom`, `getAutoZoom(player)`, `getGoodHighlitedColor`,
`getBadHighlitedColor`, `getObjectHighlitedColor`, `getMpTextColor`, `getNoTargetColor`, `getDefaultZoomLevels`,
`getContentTranslationsEnabled`. Oracle: the getters answered with the loaded values (E46: `getOptionBloodDecals` 5,
`getOptionBorderlessWindow` true, `getOptionLanguageName` `FR`, `getOptionMinChatOpaque` 0.5, `getOptionCount` 136).
The full method list of the object is in golden run `20261103T202924Z-be84c9` (line `M`); behaviour of the
non-option methods is out of scope here.

## Harness

`data_client_options` (to be written): feed the E46 inputs (`inputs/e46_*.ini.txt`) to the engine's reader/writer and compare
the rewritten file with the golden scratch files of runs `20261103T202924Z-be84c9`, `20261103T202948Z-b98e17`,
`20261103T203124Z-a01674` and the bounds runs, byte for byte; compare the table with the dump above.
