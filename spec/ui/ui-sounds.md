# Sounds played by the interface

Ledger ids: ui.sounds.* (rows ui.sounds.play.001 to ui.sounds.music.001; see `.local/ui-work/ledger-C.tsv`)
Tier: exact for which call plays which named sound and for the return values; free for the audible result (the audio engine is specified in `spec/audio/`)
Pinned build: 42.22 (research-lock.json)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/ui-sounds.md" (fragment in `.local/ui-work/provenance-C.md`)
Status: the sound script list is data (class A file `media/scripts/generated/sounds/sounds_ui.txt`) and the call-site counts come from the
shipped Lua text (the same counts are in `spec/audio/lua-audio-api.md`); the behaviour of the call (return values, muted case, emitter
position) was read from the original's sources. The probe `C_ui_sound_calls.lua` ran in oracle run s1-probes-20261108T041734Z-fdcc77, but **the oracle client runs with sound off**,
which installs the engine's silent sound manager: every `playUISound` returned the number 0 (known, unknown, empty and nil names), the
manager has no `isUiSoundMuted`, no handle was ever non-zero, `getUIEmitter()` gave nothing usable. So rules U1 to U8 stay `source-only`
except the new rule U9 below and the script data; they need a run with the audio engine on (the harness must keep the sound muted by
zeroing the volumes, not by switching sound off).

Update 2026-11-11 (spec writer): the playback rules are now measured with the stock's audio call trace and written in [audio/ui](../audio/ui.md) (UA7 to UA12, UA13 to UA26 for the names the Lua plays and when).
It confirms U1 (nil name: no call), U2 (one start; the four parameters of step (c) are **not sent**: the UI events have none; the position is set in a world only and before the start), U4 (the loading click, the engine's
button click on the release), U5 (`MusicState` 0 menu, 1 loading, 2 game, 3 pause) and U7 (the sound option moves its VCA at once). The volume group of the UI events is the question QC-ui-volume-group: the UI events
start outside the in-game bus (a pause of the game does not stop them).

## Behaviour

Interface sounds are played by Lua (`getSoundManager():playUISound(<name>)`) and by three places in the engine. A "UI sound" is any
named sound script played through one shared two-dimensional emitter that belongs to the sound manager; the name is looked up in the
sound scripts (the script files under `media/scripts`), one clip is chosen at random from the sound's clips, and the clip's sound
event is started. In this build there are 19 sounds in the script category `UI`, each with exactly one clip, so the choice is
fixed. Nothing about a click, hover or key press plays a sound by itself: the engine's own interface elements do not play sounds
(except the one engine button class below); the Lua widgets call `playUISound` in their handlers.

## Inputs

The sound name (string), the muted flag, the local player (position), the sound scripts, the sound banks (spec/audio).

## Outputs

A numeric handle (0 when nothing started), an instance in the UI emitter, and the audible event.

## Rules

U1. **`getSoundManager():playUISound(name)`** returns a number: the handle (instance reference) of the started sound, or **0** in each
    of these cases, all silent (no error, no log line of consequence): UI sounds are muted (U3); the name is not a sound script;
    the script has no clips; the clip's sound event does not exist in the loaded banks. Otherwise it starts the clip and returns
    non-zero. Any sound script can be played this way, not only those of category `UI`: the shipped Lua also passes the open and
    close sounds named by container items (`container:getOpenSound()` and `getCloseSound()`), the vehicle radio button sound and
    character shout sounds (`<voice prefix>ShoutHey` for the voice preview), which are sounds of other categories. A nil or empty
    name gives 0 (the lookup fails). Source: class E. Probe: C_ui_sound_calls.lua.

U2. **How the sound starts.** The shared UI emitter is created when the sound system starts (or when Lua first asks for
    `getUIEmitter()`). `playUISound` (a) picks the clip (random among the sound's clips), (b) asks the emitter to start the clip's
    event, (c) if a local player exists (`getPlayer()` not nil) moves the emitter to the player's position (the position of the
    player's reanimated corpse while the player is one), and sets four parameters on the new instance: `FootstepMaterial` = 2,
    `FootstepMaterial2` = 0, `Inside` = 0, `RainIntensity` = 0 (these parameters exist on the footstep event; for UI events they
    are ignored by the audio engine; with no local player none of them are set and the position is not changed, so in the main menu
    the emitter sits at its last position), (d) ticks the emitter once, which moves the instance from "to start" to "playing", and
    (e) runs one update of the audio system so the sound starts in this call, not at the next frame. The sound manager's per-frame
    update also ticks the UI emitter (B7 step 8) and clears its parameter cache when it is empty. The call is synchronous
    (the main thread). Source: class E; the four parameter values are `source-only`.

U3. **Muting.** `getSoundManager():setUiSoundMuted(true)` makes every `playUISound` return 0 at once; `isUiSoundMuted()` returns the
    flag (default false). The flag is not stored in the options file and is reset at every process start; it is not
    reset by a Lua reset or a game start (the sound manager survives them). The shipped Lua uses the setter only in the filming tool of the
    debug menu. `stopUISound` and `isPlayingUISound` still work while muted. Source: class E.

U4. **Sounds the engine plays by itself.**
    - `UIClickToStart` when the loading screen is ended by the player's click (rule B15 of `boot-and-flow.md`), played with the same
      call as U1, before the screen is left.
    - `UIActivateButton` when a button of the engine's button class is released after it was pressed (the class that draws the speed
      control buttons and the close button of engine windows): the sound is played before the button's action is notified; the name is
      a property of the button and an empty name plays nothing. A release without a prior press on that button (the pointer left the
      button and came back) plays nothing; the pointer leaving clears the pressed state.
    - The debug windows of the engine (only in debug runs) play `UISelectListItem`, `UIToggleTickBox`, `UIToggleComboBox`,
      `UIActivateTab`, `UIDocked`, `UIUndocked` through the same call.
    Nothing else in the engine plays a UI sound. In particular mouse hover over a menu entry, text entry, scrolling and key presses
    are silent unless Lua plays a sound in a handler. Source: class E (a text search of all callers).

U5. **The music state set by screens** (not a UI sound call, but heard in menus; `setMusicState` is also a Lua-visible method):
    the main menu sets state `MainMenu` on entry and on a cancelled queue; the queue screen and the loading screen set `Loading`; the
    in-game screen sets `InGame` (`Tutorial` in the tutorial) on entry and when resumed after a yield; changing the game speed from
    running to paused (speed 0) pauses all game sounds and sets `PauseMenu`, and changing from paused to running sets `InGame` and resumes
    them; exiting a game sets `MainMenu`. Music itself (adaptive, one event) is `spec/audio/` territory. Source: class E.

U6. **Handles.** The returned number is an opaque event instance reference; it is unique while the instance lives and can be passed to
    `getSoundManager():stopUISound(handle)` (stops it, with the sound's fade rules) and `isPlayingUISound(handle)`;
    `isPlayingUISound(name)` is true when an instance started with that exact name is waiting to start or playing (an
    instance that has ended is removed at the next tick of the emitter, so the answer turns false one tick after the sound's end).
    `getSoundManager():getUIEmitter()` returns the shared emitter object, so Lua can `playSound`, `setPos`, `setParameterValueByName`,
    `isPlaying`, `stopSound`, `tick` on it; the character creation screen does this for its voice preview (it sets position 0, 0, 0, the
    parameters `CharacterVoicePitch` and `CharacterVoiceType` by name, and ticks it itself). Source: class E.

U7. **The volume channel.** Interface sounds use the same sound system as the effects. The player's volume options act on the
    audio engine's volume groups: `soundVolume` / 10 on the effects group (`getSoundManager():setSoundVolume`), `musicVolume` / 10 on the music group,
    `vehicleEngineVolume` / 10 on the vehicle engine group; the ambient group is always 1.0 (options spec, O7). **Which group a UI event
    belongs to** (and therefore whether the sound-volume option scales the UI clicks) is defined by the sound banks, not by the engine's
    code; this spec does not claim it (`unconfirmed`, question QC-ui-volume-group). The per-clip volume of a script (`volume = ...`) and
    the sound's own user volume (`GameSound:setUserVolume`) are applied by the audio engine (spec/audio/categories.md).

U8. **The 19 sounds of category `UI`** (names are sound script names; the clip's event path is the bank event; class A data
    `sounds_ui.txt`; all have one clip and no other property):

    | Sound name | Event path |
    |---|---|
    | `UIActivateButton` | `UI/Click` |
    | `UIActivateTab` | `UI/Click` |
    | `UIActivateMainMenuItem` | `UI/Click` |
    | `UIActivatePlayButton` | `UI/ClickPlay` |
    | `UIClickToStart` | `UI/ClickToStart` |
    | `UIHighlightMainMenuItem` | `UI/Highlight` |
    | `UISelectListItem` | `UI/Click` |
    | `UIToggleComboBox` | `UI/Click` |
    | `UIToggleTickBox` | `UI/Click` |
    | `UIPauseMenuEnter` | `UI/PauseMenu/Enter` |
    | `UIPauseMenuExit` | `UI/PauseMenu/Exit` |
    | `UIObjectMenuEnter` | `UI/ObjectMenu/Enter` |
    | `UIObjectMenuObjectPickup` | `UI/ObjectMenu/ObjectPickUp` |
    | `UIObjectMenuObjectPlace` | `UI/ObjectMenu/ObjectPlace` |
    | `UIObjectMenuObjectRotate` | `UI/ObjectMenu/ObjectRotate` |
    | `UIObjectMenuObjectRotateOutline` | `UI/ObjectMenu/ObjectRotateOutline` |
    | `UIVehicleMenuOpen` | `UI/VehicleMenu/Open` |
    | `UIVehicleMenuClose` | `UI/VehicleMenu/Close` |
    | `UIAchievement` | `Game/LevelUp` |

    Literal names the shipped Lua passes (from a text search, 66 call sites): `UISelectListItem` 12, `UIActivateTab` 6,
    `UIToggleTickBox` 4, `UIActivateButton` 4, `UIObjectMenuObjectRotateOutline` 3, `UIActivateMainMenuItem` 3, `UIVehicleMenuOpen` 2,
    `UIToggleComboBox` 2, and once each `VehicleRadioButton`, `UIPauseMenuExit`, `UIPauseMenuEnter`, `UIObjectMenuObjectRotate`,
    `UIObjectMenuObjectPlace`, `UIObjectMenuObjectPickup`, `UIObjectMenuEnter`, `UIHighlightMainMenuItem`, `UIActivatePlayButton`; the
    other call sites pass a name held in a widget's `sounds.activate` / `sounds.undisplay` / `switchSound` field, a container's
    open/close sound, or a computed name.

U9. **With sound switched off** (the command line option for no sound, used by the oracle harness) the sound manager is a silent stand-in:
    `playUISound(<any name, empty, nil>)` returns the number 0 and plays nothing; `isUiSoundMuted` and `setUiSoundMuted` do not exist on
    it (calling them raises a Lua error "Object tried to call nil"); the volume getters return 0 and the option setters still store their
    values. Measured (run s1-probes-20261108T041734Z-fdcc77, probe C_ui_sound_calls.lua: `known_type` number, all returns 0, `muted_initial` error).

## Edge cases

- Two `playUISound` calls in one frame start two instances; there is no instance limit for the UI scripts (no
  `maxInstancesPerEmitter` in the 19 scripts).
- Calling `playUISound` before the sound system exists (during the first Lua load) is not possible: the sound manager is created before
  Lua. With sound switched off on the command line (`-nosound`) the dummy sound manager answers every call with 0.
- The call returns before the sound is audible; its handle is valid immediately.

## Randomness

Random choice among clips (not used by the 19 UI sounds). The audio engine may add its own variation (spec/audio).

## Lua-visible API

`getSoundManager():playUISound(name): number`, `stopUISound(handle)`, `isPlayingUISound(name|handle): boolean`, `setUiSoundMuted(boolean)`,
`isUiSoundMuted(): boolean`, `getUIEmitter()`, `setMusicState(name)`, `playMusic`, `StopMusic`, `pauseSoundAndMusic`, `resumeSoundAndMusic`,
`setSoundVolume`, `getSoundVolume`, `setMusicVolume`, `getMusicVolume`, `getAmbientVolume`, `getVehicleEngineVolume`;
`getCore():setOptionSoundVolume` etc. (options spec). See also `spec/audio/lua-audio-api.md`.

## Examined / not examined

Final status of the ledger rows of this spec (2026-11-08): 1 verified, 2 specified (the 19 sound scripts and the call-site counts, data),
7 source-only. The oracle client runs with sound switched off, so every playback rule waits for a run with the audio engine on and the volumes
at zero; the probe `C_ui_sound_calls.lua` is ready for that run.

Examined: the call path of `playUISound` and its callers in the engine, the mute flag, the shared emitter, the engine button, the
screen music states, the UI sound scripts, the volume setters.
Not examined: which FMOD bus the `UI/*` events use; the instance end behaviour inside FMOD; the behaviour of `PlayWorldSound*`
(11 call sites, world sounds, spec/audio); the sound of the pause menu in Lua beyond the names; the case where the sound banks fail to
load.

## Harness

`ui_sounds`: probe `tests/oracle/ui/probes/C_ui_sound_calls.lua` (return values for known, unknown and empty names, `isPlayingUISound`
right after, `stopUISound`, mute). The audio call trace (`docs/design/audio.md`) compares the started event path per name.
