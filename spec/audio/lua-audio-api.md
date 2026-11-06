# The Lua-visible sound API of the pinned build

Ledger ids: audio.lua.surface.001, audio.lua.calls.001, audio.lua.soundbank.001        Tier: exact (names and shapes); behaviour is in [categories](categories.md)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer on Track C. Class E was not read. Sources: the oracle API dumps `.local/golden/api_dump/20261105T013607Z-41fe0b`
(classes, globals, events; two identical runs) and `.local/golden/api_signatures/20261105T013432Z-f3ce38` (reflected signatures), class D
lists; call-site counts from a text search of the install's shipped Lua for the names (counts of call sites only; no function body is
described here). The one place the shipped Lua's content was read: the table loader `shared/SoundBanks/SoundBanks.lua` (data tables and the
loader's loop), summarised in S3. Names and signatures are the interface and are kept exactly; arguments are written in Java types as the
oracle prints them (`String`, `float`, `long`, `boolean`, and class names for objects).

## S1. What the game exposes for sound

There are 13 sound-related classes in the exposure list with a method count each (Java built-ins `equals`, `getClass`, `hashCode`, `toString`,
`notify`, `wait` excluded from the interface), plus 23 global functions and 6 events.

| Class (Lua global) | Methods | What it stands for |
|---|---|---|
| `SoundManager` (via `getSoundManager()`) | 75 | The client's sound hub: UI sounds, music, world sounds at a square, volumes, pause |
| `FMODSoundEmitter` (also `BaseSoundEmitter`, `DummySoundEmitter`, `CharacterSoundEmitter`, `DummyCharacterSoundEmitter`) | 40, 38, 38, 32, 29 | A positional sound source owned by an object, a character or a vehicle |
| `FMODSoundBank` (`getFMODSoundBank()`, also `getBaseSoundBank()` dummy) | 9 | The table of voices and footsteps by alias |
| `FMODAudio`, `FMODDebugEventPlayer`, `EmitterType` | 12, 22, 10 | A loose audio handle; the debug panel's event player; the emitter kinds `Footstep`, `Voice`, `Extra` |
| `GameSounds`, `GameSound`, `GameSoundClip`, `GameSoundScript` | 5(+static), 15, 20, 34 | Sound scripts (specified: `spec/data/sounds.md`) |
| `AmbientStreamManager` / `BaseAmbientStreamManager` (`getAmbientStreamManager()`) | 21 / 20 | Ambient emitters, random ambient one-shots, alarms, gunfire events, thunder |
| `WorldSoundManager` (`getWorldSoundManager()`) | 21 | Noise that zombies and animals hear (**simulation**, not audio; see S5) |
| `ZomboidRadio` and the radio classes (`RadioAPI`, `DeviceData` 107, `RadioChannel`, `RadioScript`, ...) | 39 and others | Radio and television channels, broadcasts, device state; the sound is the devices' emitters |
| `MusicThreatConfig`, `MusicThreatStatus(es)`, `MusicIntensityConfig`, `MusicIntensityEvent(s)` | 13, 8, 12, 9, 10, 12 | Tables that the music director reads (threat levels, intensity events) |
| `SLSoundManager` and `StorySound`, `StorySoundEvent`, `EventSound`, `DataPoint` | 18, 11, 9, 13, 9 | Random "story" sounds around the player |
| `CraftBenchSounds` (entity component) | 23 | A workbench's sound name |
| `VoiceStyle`, `VoiceStyles` | 10, 8 | Character voice kinds (`getAllVoiceStyles`, `getVoiceStylesInstance`) |

Counts are the oracle's method counts including inherited ones. The full signature lists of the first eight rows (297 public
signatures) are in `.local/golden/audio/sound_signatures.txt` (produced from the signatures run, not committed).

## S2. Signatures the engine must provide first

Grouped by what a call does, with the argument shapes of the oracle. "Audio" is the opaque handle type the old calls return; the new
calls return a `long` id.

**Playing at the screen (UI and music)**: `SoundManager.playUISound(String): long`; `stopUISound(long)`; `isPlayingUISound(String|long): boolean`;
`setUiSoundMuted(boolean)`, `isUiSoundMuted(): boolean`; `getUIEmitter(): FMODSoundEmitter`; `playMusic(String)`; `playMusicNonTriggered(String, float)`;
`stopMusic(String)`; `StopMusic()`; `setMusicState(String)`; `setMusicWakeState(IsoPlayer, String)`; `IsMusicPlaying()`, `isPlayingMusic()`;
`getCurrentMusicName(): String`, `getCurrentMusicLibrary(): String`, `getMusicPosition(): float`; `FadeOutMusic(String, int)`; `DoMusic(String, boolean)`;
`playAmbient(String)`, `playNightAmbient(String)`.

**Playing in the world**: `PlayWorldSound(String, [boolean,] IsoGridSquare, float, float, float, [int,] boolean): Audio` (three overloads),
`PlayWorldSoundWav(...)` (loose file variants), `PlayWorldSoundImpl(String, boolean, int, int, int, float, float, float, boolean)`,
`PlaySound(String, boolean, float [, float]): Audio`, `PlaySoundWav(...)`, `PlayJukeboxSound(String, boolean, float)`, `playImpactSound(IsoGridSquare,
AmmoType [, MaterialType])`, `playDamageSound(IsoGridSquare, MaterialType)`, `playDestructionSound(IsoGridSquare, MaterialType)`;
globals `playServerSound` and `sendPlaySound` for sounds all clients hear (argument shapes not in the signature run: unmeasured).

**Emitters** (`getEmitter()` of an object, `getSoundEmitter` style getters): `playSound(String): long`, `playSound(String, IsoObject|IsoGridSquare|
IsoGameCharacter)`, `playSound(String, int, int, int)`, `playSound(String, boolean)`, `playSoundLooped(String): long`, `playAmbientSound(String): long`,
`playClip(GameSoundClip, IsoObject): long`, `stopSound(long): int`, `stopSoundByName(String): int`, `stopSoundDelayRelease(long): int`,
`stopOrTriggerSound(long)`, `stopOrTriggerSoundByName(String)`, `stopAll()`, `isPlaying(String|long): boolean`, `isEmpty(): boolean`,
`setPos(float, float, float)`, `set3D(long, boolean)`, `setVolume(long, float)`, `setVolumeAll(float)`, `setPitch(long, float)`,
`setParameterValueByName(long, String, float)`, `setParameterValue(long, <parameter description>, float)`, `isUsingParameter(long, String)`,
`setTimelinePosition(long, String)`, `triggerCue(long)`, `hasSustainPoints(long)`, `randomStart()`, `restart(long)`, `tick()`; a character's emitter adds
`playFootsteps` and `playVocals` (argument shapes unmeasured: the signature run did not cover that class). A sound id (`long`) is per emitter.

**Mix and options**: `getSoundVolume`/`setSoundVolume`, `getMusicVolume`/`setMusicVolume`, `getAmbientVolume`/`setAmbientVolume`,
`getVehicleEngineVolume`/`setVehicleEngineVolume` (all `float`); `pauseSoundAndMusic([boolean])`, `resumeSoundAndMusic()`;
`GameSound.getUserVolume`/`setUserVolume(float)`; `GameSounds.loadINI()`, `saveINI()`.

**Ambient and weather**: `AmbientStreamManager.addAmbient(String, int, int, int, float)`, `addAmbientEmitter(float, float, int, String)`,
`addDaytimeAmbientEmitter(...)`, `addBlend(String, float, boolean, boolean, boolean, boolean)`, `addRandomAmbient([boolean])`, `doAlarm(RoomDef)`,
`doGunEvent()`, `doOneShotAmbients()`, `handleThunderEvent(int, int)`, `checkHaveElectricity()`, `isParameterInsideTrue()`.

**Voices and footsteps by alias**: `FMODSoundBank.addVoice(String alias, String sound, float priority)`, `addFootstep(String alias, String grass,
String wood, String concrete, String upstairs)`, `getVoice(String)`, `getFootstep(String)`.

**World noise** (simulation): `WorldSoundManager.addSound(Object source, int x, int y, int z, int radius, int volume [, ...])` with seven overloads,
`addSoundRepeating`, `getHearingMultiplier`, `getSoundAttract`; global `addSound(...)`, `AddWorldSound(...)`.

**Debug and tools**: global `getFMODEventPathList()` (used by the debug event panel only), `FMODDebugEventPlayer` (22 methods),
`SoundManager.dumpEventInstancesToTextFile()`, `debugScriptSounds()`, `testSound`, `reloadSoundFiles`.

**Globals and events**: `getSoundManager`, `getFMODSoundBank`, `getBaseSoundBank`, `getAmbientStreamManager`, `getWorldSoundManager`,
`getZomboidRadio`, `getRadioAPI`, `getSLSoundManager`, `getFMODEventPathList`, `isSoundPlaying`, `stopSound`, `pauseSoundAndMusic`,
`resumeSoundAndMusic`, `playServerSound`, `sendPlaySound`, `addSound`, `AddWorldSound`, `reloadSoundFiles`, `testSound`, `doLoadSoundbanks`,
`SadisticMusicDirectorTick`, `getAllVoiceStyles`, `getVoiceStylesInstance`. Events: `OnLoadSoundBanks`, `OnAmbientSound`, `OnThunderEvent(x, y,
strike, light, rumble)`, `OnWorldSound`, `OnLoadRadioScripts`, `OnRadioInteraction`.

## S3. What the shipped Lua calls (call-site counts; ranks the work)

Text search over the install's `media/lua` (client, server and shared), counting call sites of each name; counts can include commented code and
are approximate to a few percent.

| Call | Sites | Files |
|---|---|---|
| emitter `playSound(` | 288 | 149 |
| emitter `stopSound(` | 190 | (82 files for the stop, play-looped and is-playing group, 299 sites) |
| `isPlaying(` | 99 | |
| `getEmitter()` | 191 | 83 |
| emitter `setVolume(` | 40 | |
| `getSoundManager():playUISound` | 66 | 39 |
| `getSoundManager():PlayWorldSound` | 11 (plus `PlayWorldSoundWav` 7) | |
| `getSoundManager():playMusic` | 2; `StopMusic` 1; `setMusicState` 1; `PlaySound` 1 | |
| `setParameterValueByName` | 4; `setParameterValue` 1 | 3 |
| `addSound(` (world noise) | 46; `AddWorldSound` 1 | 27 |
| `sendPlaySound` 3, `playServerSound` 3 | 6 | 6 |
| radio and TV (`getZomboidRadio`, `DeviceData`) | 124 | 31 |
| `pauseSoundAndMusic` / `resumeSoundAndMusic` | 5 | 3 |
| volume getters and setters | 1 | 1 |
| `getFMODEventPathList` | 1 | the debug panel |

Reading: the Lua layer almost only does three things: play and stop a **named sound script** on an emitter (the script name, never an
event path), play a UI sound by name, and set a few emitter parameters. Music, ambience, footsteps, voices, weapons and zombies are started
by the engine side, not by Lua. So the first engine milestone for the Lua surface is: `getSoundManager()`, `playUISound`, the emitter
methods above on every object kind that has `getEmitter()`, `getFMODSoundBank()`, and silent success for the rest.

## S4. The sound bank table loader

`shared/SoundBanks/SoundBanks.lua` runs on the event `OnLoadSoundBanks` (function `doLoadSoundbanks`). It loops five tables and calls the bank
object: `addSound`, `addAmbientSound`, `addGlobalSound`, `addVoice`, `addFootstep`. In the pinned build only the last two are exposed by
`FMODSoundBank` (9 methods: `addFootstep`, `addVoice`, `getFootstep`, `getVoice` and Java built-ins). The three others would fail with a Lua
error if their tables had live entries; they have none (every entry of the base, ambient and global tables is commented out). Live entries:
**14 voices** (aliases such as `MaleZombieIdle`, `FemaleHeavyBreath`, priorities 1 to 4; the `sound` field is a sound script name) and **2
footstep sets** (`zombie_m`, `human_m`, each with a script name for grass, wood, concrete and upstairs). The engine must run this loader with
the real Lua and keep the voice and footstep tables, because the engine side picks a voice or footstep sound through them. Stock error
count of the API-dump run does not include this loader.

## S5. Sound heard by zombies is not audio

`WorldSoundManager` and the global `addSound` / `AddWorldSound` feed the zombie hearing rules (radius, volume, which zombies come). That
is simulation, headless, and exists on the dedicated server. It is specified with the zombie rules, not here. The audio layer must not
be involved in it: a server without audio still produces world noise. When a Lua call both plays a sound and makes noise, the two effects are
separate calls in the shipped code.

## S6. Behaviour left to measure

For each call above: what the oracle does on a dedicated server (no audio: the calls are accepted and ignored, to confirm by the API-dump
harness), what the client does (events started, positions, parameters: the call trace in [categories](categories.md)), return values
(ids of `long` kind: the first value, whether they repeat, 0 or -1 on failure). Not measured yet: all of it. Ledger rows are `unspecified`
except the surface (names and shapes) which is `specified`.
