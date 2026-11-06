# The sound banks: files, events, parameters, buses and VCAs (counts)

Ledger ids: audio.banks.counts.001, audio.banks.script-link.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer on Track C. Class E was not read. Method: our own Studio enumeration, `tools/audio/fmod_probe.py
--with-events`, run with the no-sound output against the install's bank files (full listing in `.local/golden/audio/fmod_probe_events.json`,
not committed; this spec holds counts only), and a cross-check of the sound scripts of the install (`event =` entries, class A data)
against the event paths. Version and loading rules: [fmod-runtime](fmod-runtime.md). Sound script rules: `spec/data/sounds.md`.

## F1. The bank files

All in `media/sound/banks/` (1.4 GB in total):

| File | Size (bytes) | Studio path | Events | Buses | VCAs | Strings |
|---|---|---|---|---|---|---|
| `ZomboidSound.strings.bank` | 217,508 | `bank:/ZomboidSound.strings` | 0 | 0 | 0 | 4,968 |
| `ZomboidSound.bank` | 735,262,432 | `bank:/ZomboidSound` | 4,331 | 214 | 17 | 0 |
| `ZomboidSoundMP.bank` | 39,980,576 | `bank:/ZomboidSoundMP` | 272 | 0 | 0 | 0 |
| `ZomboidMusic.bank` | 669,431,584 | `bank:/ZomboidMusic` | 7 | 0 | 0 | 0 |
| `radio.bank` | 9,185,696 | (none: the bank has no path) | 10 | 0 | 0 | 0 |

Total **4,620 events**: 4,598 with an `event:/` path (4,594 distinct paths: four appear in two banks), 12 snapshots with a `snapshot:/`
path, and 10 with **no path** (all the radio bank's: they can only be reached by their identifier, an open question below). The
strings bank must be loaded for paths to resolve; with it loaded, 4,610 events answer to a path.

Load order that works: strings bank, `ZomboidSound`, `ZomboidSoundMP`, `ZomboidMusic`, `radio` (all five returned success). Other
orders were not tried.

## F2. Event shape

| Property | Count of events |
|---|---|
| 3D (positional) | 4,568 (so 52 are 2D) |
| one-shot (ends by itself) | 4,311 (so 309 loop or run until stopped) |
| streamed from the bank | 40 |
| with a sustain point (key-off) | 136 |
| snapshots (mix states, not sounds) | 12 |
| with at least one parameter | 4,582 (38 have none) |

The longest event runs 432,498 ms (music). All but a few have a hearing range: 4,608 report a maximum distance above 0, the largest is
5,000 (distance units of the event).

By first path segment (`event:/<segment>/...`): Weapon 2,630; Character 733; Remote 430; Object 339; Animal 176; Vehicle 132; World 57;
Zombie 51; Music 16; UI 15; Meta 10; Game 3; _Debug 2; Broadcast 2; _Defaults 2. (`Remote` has 338 weapon and 92 character variants, by name the versions heard from other players; the multiplayer bank
holds 272 of the 430 and the main bank the other 158. That reading of the name is a belief: question audio.banks.remote.001.) The 12 snapshots: `InGame`, `InGame/Action`, `InGame/ActionTransition`,
`InGame/Panic`, `InGame/Death`, `InGame/Deaf`, `InGame/LevelUp`, `InGame/CameraZoomFar`, `InsideReverbExtraLarge`, `MainMenu`,
`PauseMenu`, `PauseMenuActionMusicFadeout`.

## P1. Parameters

- **115 distinct parameter names** across all events, 12,493 + 4,097 + 1,612 + 4 uses by kind: game-controlled (the game sets the value)
  12,493; elevation (automatic, from the vertical angle between listener and event) 4,097; distance (automatic, from the distance to
  the listener) 1,612; direction 4. Events carry 0 to 30 parameters (most: 3, 4 or 5).
- **43 global parameters** (set on the Studio system, shared by all events). 39 of the 115 names are global; 76 are local (set on an
  instance). The most used by events: `HardOfHearing` (global, 4,524 events), `Occlusion` (local, 4,123), `Elevation` (automatic, 3,254),
  `Distance` (automatic, 1,554), `Elevation_CharacterDefault` (830), `WeaponAttachmentPoint` (568), `FootstepMaterial` (497),
  `FootstepMaterial2` (410), `CameraZoom` (global, 396), `CharacterHitResult` (382), `MeleeHitSurface` (307), `CharacterVoicePitch` and
  `CharacterVoiceType` (164 each), `Inside` (global, 124), `LocalPlayer` (87), `RainIntensity` (global, 61).
- The 43 global names: `_WeaponUsed`, `ZoneTrailerPark`, `MusicIntensity`, `ClosestExteriorWallDistance`, `Inside`, `WindIntensity`, `ZoneTown`,
  `CameraZoom`, `CharacterElevation`, `MusicThreat`, `ZoneVegetation`, `RoomTypeEx`, `_MusicInGameState`, `ZoneNav`, `MusicZombiesTargeting`, `RoomType`,
  `Season`, `ZoneDeepForest`, `MusicToggleMute`, `Electricity`, `ZoneFarm`, `MusicActionStyle`, `WorldEvents`, `_MusicActionFadeOut`, `RoomSize`,
  `StreamerMode`, `FogIntensity`, `ZoneForest`, `_Duck_Character_Voice_Local`, `MusicZombiesVisible`, `SnowIntensity`, `MusicWakeState`,
  `_MusicTrackFinished`, `_RainSurfaceHardness`, `ClosestWallDistance`, `ZoneWaterSide`, `TimeOfDay`, `Water`, `HardOfHearing`, `_Underground`,
  `_RainSurfacePuddle`, `RainIntensity`, `MusicState`. Ranges and labelled values are in the golden listing; for example `Season` 0..3,
  `TimeOfDay` 0..5, `RoomTypeEx` 0..265, `MusicState` 0..4, `MusicThreat` and `MusicIntensity` 0..2 (default 1), `Electricity` 0..1 (default 1),
  the `Zone*` values 0..40 (default 40).
  These names are the game-to-mix contract: the engine must set each of them when the matching condition changes, and the list says
  what the game's world tells its sound: weather (rain, wind, snow, fog), season, time of day, indoors (inside, room type and size,
  distance to walls), electricity, zone type (town, forest, farm, trailer park, deep forest, vegetation, water side, nav), camera zoom,
  hearing impairment, streamer mode, underground, and the music director (state, wake state, intensity, threat, action style, zombies
  visible and targeting). When and with which values: [categories](categories.md), a measurement task.

## M1. Mix structure

- **214 buses** in the main bank: `bus:/InGame/Sfx/...` 170, `bus:/InGame/Ambiance/...` 28, plus `Game` (5 in all with UI, menu ambience and
  side-chain sends), `Music` (3 with Action and _OLD), `MusicPause_Legacy`, `MusicPause_Layered`, side-chain sends for armour hits,
  heartbeat, game over and game start, `_Debug` and the master. Reverb, ducking and side-chaining are in the buses and the snapshots,
  not in the game's code.
- **17 VCAs** (the user-volume handles): `Mix_Master`, `Mix_Music`, `Mix_Ambience`, `Mix_Character`, `Mix_CharVoiceSituational_Female`,
  `Mix_CharVoiceSituational_Male`, `Mix_Object`, `Mix_Weather`, `Mix_Zombie`, `Mix_Zombie_Thump`, `Mix_Deaf`, `Settings_Sfx`,
  `Settings_Ambience`, `Settings_Music`, `Settings_VehicleEngines`, `Settings_JumpScares`, `Settings_MusicToggleMute`. The four sound
  master names of the sound scripts (`Primary`, `Ambient`, `Music`, `VehicleEngine`; data.sounds.parse.001) line up with `Settings_Sfx`,
  `Settings_Ambience`, `Settings_Music`, `Settings_VehicleEngines`; this link is **unconfirmed** (belief from names only) until the call
  trace of the oracle shows which handle each option moves.

## L2. Link from the sound scripts to the events

- The stock scripts (`spec/data/sounds.md`) have 3,594 sound names; 3,593 use an `event` clip. They name **3,439 distinct events**, written
  without the `event:/` prefix. **3,403 resolve** to an event of the banks by adding that prefix; **36 do not resolve** (named but absent:
  a dead reference in the stock data, harmless in the original because playing an unknown event does nothing; the list is in the probe's
  cross-check, not stored). 3,403 of the 4,594 distinct `event:/` paths are reachable through a sound script; the other 1,191 are started
  by the engine directly (music, footsteps, voices, `Remote` variants, ambience, weather), by name from code.
- One stock clip is a file (`TutorialZombie`, `media/sound/fzombierand5.wav`, volume 1, max distance 100).

## C1. Loose audio files (for the fallback)

`media/sound/` holds 619 loose files at the top level and in `car/`, `newCar/`, `oldSounds/` (401 `.wav`, 211 `.ogg`, 3 `.sfk` waveform
caches) and `media/music/` holds 39 `.ogg` (63 MB; `ambient/` 7 and `luatriggered/` and others). Of the 3,594 sound script names, **16**
equal the base name of a loose file (for example `ZombieBite`, `LockDoor`, `Thunder`, `LightSwitch`); no other script maps to a loose file.
The loose files are the older generation of the game's sounds. The music that plays in the current build is the one adaptive event
`event:/Music/Main` (12 parameters, streamed) in `ZomboidMusic.bank`, not these files. A client without FMOD can therefore play at best
a legacy subset ([audio design](../../docs/design/audio.md), "Fallback").

## Harness

Planned `audio_banks`: the engine's own enumeration (through its loader) equals the golden counts above (5 banks, 4,620 events, 214 buses,
17 VCAs, 43 global parameters, 4,968 strings, 12 snapshots, 10 pathless events) and resolves 3,403 of 3,439 script events. Exact.
