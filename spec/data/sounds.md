# Sound scripts: game sounds and their clips

Ledger id: data.sounds.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T181359Z-365855` and `20261103T181426Z-bdcb8a` (identical lines;
3594 sounds, 10 categories), the rule checker `tests/oracle/script_kinds/check_rules.py` (recomputes every sound's
category, loop flag, master, clips, the list order and the category lists from the install's scripts: 0 differences)
and experiment E28 with invented scripts (`tests/oracle/script_kinds/`). Rules that rest on the source alone say
"source only". Provenance entry: `spec/PROVENANCE.md`. Examples are invented.

Shared file format: [item-scripts](item-scripts.md); generic block rules and hash order O1:
[craft-recipes](craft-recipes.md). Sibling specs: [evolved-recipes](evolved-recipes.md), [fixing](fixing.md),
[timed-actions](timed-actions.md), [models](models.md).

Evidence: golden runs above; E28 explore run `20261103T181506Z-4c9e2d` (mod `T34`: script `e28_sounds.txt`; probe
`probes/scripts.lua`).

## Behaviour

A `sound` block maps a game sound name (what Lua and Java code pass when they play a sound) to one or more clips: an
audio event of the original's sound banks or a sound file, with volume, pitch and distance settings. The game picks a
clip at random each time it plays the sound. This spec covers what the scripts say and what Lua reads back; playing
audio belongs to the client's audio step. Every sound of the stock scripts has exactly one clip; 3593 use a sound event and one
(`TutorialZombie`) a sound file.

## Inputs

All script files (item-scripts "Files and order"): 3596 stock sound blocks in 3594 names (`generated/sounds`, 150 files);
two names are defined twice (M4). 3596 clip blocks.

## Outputs

- The list `getScriptManager():getAllGameSounds()`: every sound script (an object with only the script getters of V1).
- The sound table: every sound that has at least one clip, readable through `GameSounds` (V2).

## Grammar of a sound block

```
sound <Name>
{
    category = <text>,  loop = <boolean>,  master = <name>,  is3D = <boolean>,  maxInstancesPerEmitter = <integer>,
    clip
    {
        event = <text>,  file = <path>,  volume = <number>,  pitch = <number>,
        distanceMin = <integer>,  distanceMax = <integer>,  reverbFactor = <number>,  reverbMaxRange = <number>,
        stopImmediate = <any>,
    }
}
```

S1. The block's name is the header text after the word `sound` with every occurrence of that exact lowercase text
    removed, trimmed. The block is identified by module and name; the sound table is keyed by the name alone (S11).
S2. (quirk Q028, Q032) Entries follow the generic block rules (craft-recipes P1) for where they end: an entry is the text up to a comma and
    text after the last comma before a closing brace is dropped (E28 `ZzSndNoComma`: the clip's last entry
    `event = ZzEv` without a comma was lost, leaving a clip with every default; E28 `ZzSndLast`: `loop = true` after the
    clip block and without a comma was lost). **But the entry is read differently from other kinds**: it is cut at every
    `=`, trailing empty pieces are dropped, key and value are the trimmed first and second pieces, and nothing after a
    second `=` is read (`event = ZzA=ZzB` is `ZzA`, E28 `ZzSndEqIn`). An entry that leaves fewer than two pieces (no `=`,
    or an `=` with nothing after it, not even a space) removes the sound (E28 `ZzSndNoEq`: `category,`; an `=` followed by
    a space gives an empty value instead: E28 `ZzSndEmptyValue` category empty; two commas in a row leave an empty
    piece and remove the sound, source only). **Keys are case-sensitive**: `Category` and `Event` were ignored (E28
    `ZzSndUpper`). Unknown keys are ignored. A repeated key: the last wins (E28 `ZzSndRepeatKey`).
S3. Sound keys:

| Key | Value | Effect |
|---|---|---|
| `category` | text | `getCategory`; default `General` |
| `loop` | boolean | `isLooped`: true exactly when the text equals `true` ignoring case; default false |
| `master` | `Primary`, `Ambient`, `Music` or `VehicleEngine`, exact case | `getMasterName`; default `Primary`; any other text (including `primary`) removes the sound (E28 `ZzSndBadMaster`, `ZzSndMasters3`) |
| `is3D` | boolean | default true; no Lua view (source only) |
| `maxInstancesPerEmitter` | integer | default -1; text that is not an integer gives -1 and keeps the sound (E28 `ZzSndBadInst`); no Lua view (source only) |
| `Enabled`, `DebugOnly` | text | as for every script kind (evolved-recipes E3): a disabled sound is not in the list or the table (E28 `ZzSndDisabled` absent) |

S4. Clips. Each child block whose first header word is exactly `clip` adds one clip, in order; other child blocks are
    ignored (E28 `ZzSndNonClipBlock`). Clip keys (exact case):

| Key | Value | Effect |
|---|---|---|
| `event` | text | `getEvent`: the name of an audio event |
| `file` | path text | `getFile`: a sound file |
| `volume`, `pitch` | decimal (32-bit float) | `getVolume`, `getPitch`; default 1; text that is not a number removes the sound (E28 `ZzSndBadVol`) |
| `distanceMin`, `distanceMax` | integer | `hasMinDistance`/`getMinDistance`, `hasMaxDistance`/`getMaxDistance`; the "has" answer is true only when the key was given; the getters answer 10 when it was not (E28 `ZzSndOnlyMin`, `ZzSndOnlyMax`); negative numbers accepted (E28 `ZzSndNegDist`); text that is not an integer (also `1.5`) removes the sound (E28 `ZzSndBadDist`) |
| `reverbFactor`, `reverbMaxRange` | decimal | defaults 0 and 10; no Lua view (source only); not a number removes the sound (source only) |
| `stopImmediate` | any | `isStopImmediate` is true when the key is present, whatever its value (E28 `ZzSndStop`: `false` is true) |

    A clip with no keys is a clip with every default (event and file unset, volume 1, pitch 1).
S5. A sound with no `clip` block is a loaded script but has no sound: it is not in the sound table (V2) (E28
    `ZzSndNoClip`; `GameSounds.isKnownSound` false; its category has no entry). An engine must keep the script in the
    script list (S9).
S6. Reading errors (S2, S3, S4) remove the sound and loading continues (E28: `ZzSndNoEq`, `ZzSndBadMaster`,
    `ZzSndBadDist`, `ZzSndBadVol`, `ZzSndMasters3` absent from the list).

### Defined again (data.sounds.parse.001)

S7. (quirk Q012) **A sound defined again replaces the earlier definition completely** (unlike items, recipes and models): before the
    later definition is applied the sound is reset to its defaults (category `General`, not looped, master `Primary`,
    `is3D` true, maxInstancesPerEmitter -1, no clips). E28 `ZzSndDup`: the first block had category `ZzCat1`, `loop` and
    two clips; after the second block (a single clip) the sound is in `General`, not looped, with that one clip. This is
    the same rule for definitions in another file or a mod. `getLoadedScriptBodyCount` counts every definition. Stock: two
    names are defined twice and show only their last definition.
S8. (quirk Q033) If the later definition fails to read the sound is removed whole (source only).

## Order

S9. `getAllGameSounds` lists the sounds in hash order (craft-recipes O1) of the names, modules in the order first met,
    N the number of loaded sounds of the module (including sounds with no clip). Stock: all 3594 positions
    reproduced (`order` field of the golden).
S10. The sound table is filled from that list in order, skipping sounds with no clip; a sound table entry of the same
     name replaces the earlier entry in its place (source only; two modules with the same sound name). The
     categories are the distinct categories of the table (`GameSounds.getCategories`, sorted by text, stock: `Animals`,
     `Item`, `Meta`, `Music`, `Object`, `Player`, `UI`, `Vehicle`, `World`, `Zombie`) and `GameSounds.getSoundsInCategory`
     returns a category's sounds in table order (E28 `ZzCatOrder`: `C`, `B`, `A`, the list order of those names). All 10
     stock category lists reproduced.
S11. The table is keyed by the sound name without module. `GameSounds.getSound(name)` on a name that is not in the table
     creates a new sound named so, in category `AUTO`, with one clip (event or file found by name when audio is loaded)
     (source only; do not use it to probe).

## Lua view

V1. A sound script (element of `getAllGameSounds`): only the script getters (`getScriptObjectName`,
    `getScriptObjectFullType` = `<module>.<name>`, `getScriptObjectType` `Sound`, `getScriptVersion`,
    `getLoadedScriptBodyCount`, `getObsolete`, `isEnabled`, `isDebugOnly`).
V2. `GameSounds.isKnownSound(name)`, `GameSounds.getSound(name)` (S11), `GameSounds.getCategories()`,
    `GameSounds.getSoundsInCategory(category)`. A sound: `getName`, `getCategory`, `isLooped`, `getMasterName`,
    `getUserVolume` (1 unless the user's sound settings file says otherwise; a client matter), `getMaxDistanceOfClips`
    (the largest `distanceMax` among clips that have one, as a number; 0 when none has: E28 `ZzSndOnlyMin` 0,
    `ZzSndOnlyMax` 50, `ZzSndFull` 40), `getRandomClip()` (one of the clips, uniformly at random), `numClipsUsingParameter`
    (needs the audio engine). A clip: `getEvent`, `getFile`, `getVolume`, `getPitch`, `hasMinDistance`, `getMinDistance`,
    `hasMaxDistance`, `getMaxDistance`, `isStopImmediate`, `getEffectiveVolume`, `getEffectiveVolumeInMenu` (volume times
    the sound's user volume; not compared). The dump writes each clip as `<event or nil>|<file or nil>|<volume>|<pitch>|<min
    or ->|<max or ->|<stop immediate>` with numbers to seven decimals, and lists the distinct clips of 400 draws
    sorted (every sound has at most a few clips, so 400 draws find them all; two runs were identical).
V3. Script versions follow evolved-recipes E8 (reproduced for all 3594).

## Randomness

`getRandomClip` chooses among the clips with equal probability (source only; stock sounds have one clip each, so no
stock draw is random).

## Not specified

Playing sounds (the audio engine, events, banks, 3D positioning, reverb, the master volumes and the user's sound
options file), the use of `is3D` and `maxInstancesPerEmitter`, and the lookup rules of the sound names the game code
and Lua pass. These belong to the client audio step.

## Lua-visible API

Names and signatures only. Script manager: `getAllGameSounds()` (a copy of the list), `getGameSound(name)` (a sound
script). `GameSounds`: `isKnownSound(name)`, `getSound(name)`, `getCategories()`, `getSoundsInCategory(category)`,
`previewSound(name)`, `stopPreview()`, `isPreviewPlaying()`, `loadINI()`, `saveINI()`. `GameSound`: getters of V2,
`setUserVolume(number)`. `GameSoundClip`: getters of V2.

## Harness

Scenario `scripts_dump`, harness `data_scripts` (`tools/parity/data_scripts/`), kinds `sound` (every sound script's
getters and `extra`: `known`, the clip list, the sound's getters) and `sound_category` (`extra.sounds`). Stock only; the
experiment rules are checked by the E28 runs.
