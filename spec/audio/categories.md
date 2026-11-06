# Sound categories: what the data says and how the engine drives each

Ledger ids: audio.cat.ui.001, audio.cat.footsteps.001, audio.cat.zombies.001, audio.cat.weapons.001, audio.cat.ambient.001,
audio.cat.music.001, audio.cat.radio.001, audio.cat.vehicles.001, audio.cat.weather.001        Tier: exact for the call trace, statistical where a clip is chosen at random
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer on Track C. Class E was not read. Inputs: the event listing and counts of [banks-and-events](banks-and-events.md),
the script categories of `spec/data/sounds.md` (golden `scripts_dump`), the Lua surface of [lua-audio-api](lua-audio-api.md).

**Status of the rules.** This file states **what the data proves** (events, their parameters, 2D or 3D, loop or one-shot, and the script
category and master of the names). It does **not** state when the game starts a sound or which parameter value it sets; those rules are
still **unmeasured** and every "driven by" cell below is a belief from names, marked `unconfirmed`. The measurement method is task A4/A5 of
the design: a call-trace interposer on the oracle client records every start, stop, parameter and pose the game sends to FMOD, scenario by
scenario; then a spec follows from the traces. Nothing here may be implemented as a rule before that.

## Sound script categories (the game's own grouping, 3,594 names)

| Script category | Names | Master | Notes |
|---|---|---|---|
| Item | 2,075 | Primary | Weapons and tools (swing, hit, equip), containers, food |
| Player | 694 | Primary | Character foley, survival actions, voices |
| Object | 351 | Primary | Doors, generators, stoves, gates, televisions |
| Animals | 184 | Primary | Livestock and wildlife |
| Vehicle | 168 | Primary 150, VehicleEngine 18 | Doors, hood, trunk, horn, engine loops |
| Zombie | 55 | Primary | Thumps, bites, voices |
| World | 35 | Ambient 31, Primary 4 | Ambient loops and one-shots |
| UI | 19 | Primary | Interface clicks |
| Meta | 12 | Primary | Scripted distant events (helicopter, gunshots, dog, alarm) |
| Music | 1 | Music | One name |

32 sound names loop. Masters: Primary 3,544; Ambient 31; VehicleEngine 18; Music 1.

## Categories in priority order for a playable game

Priority = what a player misses first. Counts are events in the banks under that path.

| # | Category | Events (3D / one-shot) | What the data shows | Driven by (`unconfirmed` until traced) |
|---|---|---|---|---|
| 1 | **UI clicks** | `event:/UI` 15 (0 3D / 14 one-shot) | Two-dimensional one-shots with no parameters (one loop: main menu lamp, one with one parameter: play button). Script category UI: 19 names. | Lua: `getSoundManager():playUISound(name)`, 66 call sites in 39 files; the shipped Lua picks the name. Easy: no pose, no parameters |
| 2 | **Footsteps and foley** | `event:/Character/Foley/Footsteps` 1 event with 13 parameters (`FootstepMaterial`, `FootstepMaterial2`, `ShoeType`, `CharacterMovementSpeed`, `RainIntensity`, `ZoneForest`, `ZoneDeepForest`, `EquippedBaggageContainer`, `CameraZoom`, `Elevation_CharacterDefault`, distance, occlusion, hearing); `Character/Foley` 261 | One shared footstep event; the surface, shoe, speed, rain and zone come as parameters. The footstep alias table of the Lua loader (`zombie_m`, `human_m`) names script sounds, not events | Engine side per step of a character (animation event), with the material under the foot; `CharacterSoundEmitter` plays footsteps. `unconfirmed` |
| 3 | **Zombie sounds** | `event:/Zombie` 51 (49 / 41): `Voice` 11 loops (`MaleA`, `MaleB`, `MaleC`, `FemaleA` to `C`, five `Sprinter` variants), `Thump` 16, `Bite` 12 | Voices are looping events with `ZombieState`, `PlayerDistance`, `CharacterInside`, `Inside`, `CameraZoom`, `_ZombieHadTargetLock`, `_OccludeZombieVoice`; one event instance per voiced zombie, parameters change with state | Engine side per zombie, not Lua. `unconfirmed`: instance cap per emitter (`maxInstancesPerEmitter` exists in scripts, no Lua view) |
| 4 | **Weapons** | `event:/Weapon` 2,630 (all 3D): Melee 2,154, Firearm 440, Throwable 36; `Remote` 430 | Per-weapon-model events for swing, hit, equip, unequip, attach, detach, break, drop; parameters `WeaponAttachmentPoint`, `MeleeHitSurface`, `CharacterHitResult`, `FirearmInside`, `FirearmRoomSize`, `FirearmDistance`, `_WeaponUsed` (global). Sound script names (Item category) point to them | Lua plays by script name on the item's or character's emitter (288 `playSound` call sites) and the engine for combat results. Remote variants for other players. `unconfirmed` |
| 5 | **Ambient** | `event:/World` 57 (56 / 20), `Meta` 10, `Broadcast` 2; `World/Ambiance` is one looping event with 30 parameters | One ambience mixer event driven by the world: zone kinds, season, time of day, wind, rain, fog, room type and size, wall distance, electricity, underground. The 43 global parameters carry them. Script master Ambient: 31 names | `AmbientStreamManager` (engine): global parameter updates every update, random one-shots and emitters at map points, alarms, gun events. `unconfirmed` |
| 6 | **Weather** | `event:/World/Weather/Thunder` 1 event with 4 parameters (`ThunderDistance`, `Inside`, `CameraZoom`, `CharacterElevation`); rain, wind, snow, fog as globals `RainIntensity`, `WindIntensity`, `SnowIntensity`, `FogIntensity`, `_RainSurfaceHardness`, `_RainSurfacePuddle` | The weather is globals feeding the ambience mix; thunder is a one-shot positioned by a Lua-visible event `OnThunderEvent(x, y, strike, light, rumble)` | Climate state -> globals (engine), thunder through the event handler. `unconfirmed` |
| 7 | **Music** | `event:/Music/Main` 1 streamed event with 12 parameters in `ZomboidMusic.bank`; plus 6 old test events under `_BACKUP/_OLD`, `Music/_InGame/_Death`, `Game/GameOver`, `Game/LevelUp`, `Game/ZombieSurprisedPlayer` | **Adaptive**: one event decides tracks from `MusicState` (0..4), `MusicWakeState` (0..4), `MusicIntensity` and `MusicThreat` (0..2), `MusicActionStyle`, `MusicZombiesVisible`, `MusicZombiesTargeting` (0..50), `ZoneTown`, `_MusicInGameState` (0..9), `_MusicTrackFinished`, `_MusicActionFadeOut`, `MusicToggleMute`. The Lua tables `MusicThreatConfig` and `MusicIntensityConfig` and global `SadisticMusicDirectorTick` feed it | Lua tables + engine director each update; `setMusicState`, `setMusicWakeState`, `playMusic` exist. Needs the real FMOD (no loose-file equivalent plays the same music). `unconfirmed` |
| 8 | **Vehicle engines** | `event:/Vehicle` 132 (130 / 102); per vehicle kind (Jeep, Standard, Van, Sport: 19 each); `Standard/Engine` is one looping event with 18 parameters (`VehicleRPM`, `VehicleSpeed`, `VehicleGear`, `VehicleLoad`, `VehicleBrake`, `VehicleSkid`, `VehicleSteer`, `VehicleTireMissing`, `VehicleRoadMaterial`, `VehicleEngineCondition`, `Direction`, `VehicleDistance`, ...) | Engine loop driven by 14+ continuous parameters; master VehicleEngine (18 names; user volume `Settings_VehicleEngines`). Doors, hood, trunk, horn, alarm are one-shots with distance, occlusion, hearing | Engine side from the vehicle state each tick (physics outputs). `unconfirmed` |
| 9 | **Radio and television** | `event:/Object/Radio` 6, `Object/Television` 7, `Broadcast` 2 (loops, 6 and 8 parameters), `DeviceVolume` on 14 events; `radio.bank` 10 events with no path (streams, 3.8 s to 20 s) | Devices are emitters with a volume parameter; the broadcast lines are data (`media/radio/RadioData.xml`, `spec/data/radio-data.md`); whether any spoken audio exists, and what the 10 pathless events are, is unmeasured | `ZomboidRadio` (Lua-visible, 39 methods) + `DeviceData` (107 methods): device state, channel, volume; sound through the device's emitter. `unconfirmed` |

Also needed for a quiet start: animals (176 events), objects (339: doors, gates, generators, stoves), the `Meta` scripted distant events.

## The two kinds of parameter

1. **Per-event, set at start or while alive**: `Occlusion` (4,123 events: how much the sound is blocked, 0..1; a value from the world: walls and
   doors between source and listener), `HardOfHearing`, `Inside`, `CameraZoom`, `FootstepMaterial`, `ZombieState`, `VehicleRPM`, and the
   rest (76 local names). Automatic ones (`Distance`, `Elevation`, `Direction`) are computed by FMOD from the event pose and the listener pose,
   so the engine only sets the event's 3D attributes and the listener's.
2. **Global**, 43 names, set on the Studio system; the world's state to the mix (weather, time, season, zone, electricity, room, music state).

How the original computes `Occlusion` and the room parameters (`RoomSize`, `ClosestWallDistance`, `ClosestExteriorWallDistance`, `Inside`) is an
open question (audio.occlusion.001): they are the one place where audio needs world data (walls, rooms) and not only positions.

## Measurement plan (what makes this section real)

| Scenario | What the trace must show |
|---|---|
| menu clicks | each `playUISound` name -> event path, instance lifetime |
| walk, run, sprint, sneak on grass, wood, concrete, upstairs | footstep event starts, parameter values per step, interval |
| one zombie idle, aware, chasing, attacking, dying | voice event start, `ZombieState` values, thump and bite events, instance counts with 1, 10, 50 zombies |
| melee swing and hit on zombie, wall, door; firearm shot indoors and outdoors | events, `MeleeHitSurface`, `FirearmInside`, distance |
| day, dusk, night; rain, wind, fog; indoors; power cut | the global parameter table over time |
| music: start, safe, combat, death | the global music parameters, `Music/Main` lifetime |
| vehicle: start, idle, drive, brake, skid | engine parameter table per tick |
| radio on, tune, volume | device events and parameters |

## Harness

Planned `audio_trace` (exact on the sequence of FMOD-level commands up to ordering within a tick, statistical on counts of
random-ambience events), after the call-trace interposer and the engine's FMOD backend exist.
