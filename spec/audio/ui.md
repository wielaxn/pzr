# Interface audio: what the menus, the HUD and the loading screen send to the sound engine

Ledger ids: audio.ui.boot.001, audio.ui.music.001, audio.ui.surface.001, audio.ui.widgets.001, audio.ui.volumes.001, audio.ui.start.001,
audio.ui.pause.001, audio.ui.video.001, audio.ui.timing.001 (and audio.cat.ui.001 of [categories](categories.md))
Tier: exact for the command sequence of each scenario phase (up to the order of calls inside one audio frame); statistical for timing (windows from the
stock's own spread, section "Timing"); free for what is heard
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer (class E read: yes, for the rules marked `source`; paths only in `.local/class-e-reads/ui-audio-2026-11-11.txt`). Every other
rule is **measured** on the stock client with the call-trace shim (`pzr-audio-trace/1`, [tool-formats](../../docs/dev/tool-formats.md) section 6) and
the scenarios of `tools/parity/audio_trace/scenario.toml`; the run ids are in "Runs". The Lua-visible calls and the sound script names are in
[ui-sounds](../ui/ui-sounds.md); the banks and events in [banks-and-events](banks-and-events.md). Provenance: `spec/PROVENANCE.md`, entry "spec/audio/ui.md".

## Behaviour

The interface makes sound in three ways. (1) The shipped Lua asks the sound surface to play a named UI sound (`getSoundManager():playUISound(name)`);
the sound table turns the name into an FMOD event and the engine starts one instance of it, two-dimensional, with nothing else sent. (2) The engine plays a few
sounds itself: the click that ends the loading screen, the click of its own speed buttons. (3) The engine and the Lua move the mix: the four user volumes,
the music state, and the pause of the game's sound while the game is paused. One music event, started once when the sound system comes up, plays for the whole
session; the screens only move its parameters. Pointer movement, typing, scrolling, dragging and resizing a window, opening a context menu and the credits'
own scroll are silent. The video behind the title screen and the game-mode previews has no audible sound in this build (section "Video").

## Inputs

The pointer and keyboard events the Lua handles; the client options (`soundVolume`, `musicVolume`, `vehicleEngineVolume`, `ambientVolume`,
`jumpScareVolume`, `musicActionStyle`, `musicLibrary`; default 10, 10, 10, 5, 10, 1, 1); whether a local player exists and where; the game's pause state; the
sound scripts (`media/scripts/generated/sounds/sounds_ui.txt`, `sounds_music.txt`) and the banks.

## Outputs

The commands of the audio trace: event instances created, started, stopped and released; VCA and bus commands; global parameter values; the listener pose.

## Runs (stock, silent, behind the client lock; all with FMOD 2.03.09, the shim forcing the no-sound output)

| Label | Scenario | Run ids (`.local/golden/audio/<scenario>-<id>`; the world runs are in `discarded/`, see "Harness") |
|---|---|---|
| MC1 to MC3 | `ui_menu_click` | 20261111T100330Z-b1297d, 20261111T100420Z-e17bf9, 20261111T100510Z-c5c1c2 (the first three, taken by the harness author) |
| MC4 to MC7 | `ui_menu_click` | 20261111T214623Z-72b70c, 20261111T214712Z-e4cd00, 20261111T214801Z-4ad970, 20261111T214850Z-40b47a |
| MS1 to MS3 | `ui_menu_screens` | 20261111T223140Z-1fcfdc, 20261111T223352Z-242196, 20261111T224809Z-adcf97 |
| WH1 to WH3 | `ui_world_hud` | 20261111T223747Z-f73ad6, 20261111T224115Z-b2e107, 20261111T224442Z-0a4876 |
| WO1 to WO3 | `ui_world_hud`, the first version of the script (held-out; in `superseded/`) | 20261111T222154Z-0ec9a5, 20261111T222510Z-8e76d2, 20261111T222827Z-d22ef8 |
| TL | `title_lightning` (video effects on) | 20261111T225405Z-8fe497 |
| TN | the same script, option `doVideoEffects=false` (ui run `lightning-novideo-lightnov-1794437720`) | trace `.local/scratch/audiotrace/lightnov-1794437720.jsonl` |
| BV | `boot_volumes`, options `soundVolume=5 musicVolume=3 vehicleEngineVolume=7 ambientVolume=2 jumpScareVolume=4` | trace `.local/scratch/audiotrace/bootvol-1794437616.jsonl` |
| MP, EL | own FMOD probes (no-sound non-real-time output, the install's banks): the marker times of the music event; the start-to-stop times of one-shot events | `tests/oracle/audio/fmod_music_markers.py` (arguments: seconds of mixer time, output type 4, music state 0) and `tests/oracle/audio/fmod_event_lengths.py` (starts per event, event paths); outputs `.local/scratch/music_markers_*.json`, `event_lengths.json` |
| VA | the video sound observation (rule UA27) | `.local/video-audio/video-audio-20261111T221848Z-d83cc7`, `…221957Z-5da00d` (+ one without the OpenAL stand-in, `…221647Z-346e4b`) |

What else was happening (checked for every run): the update rate is 59.0 to 60.3 per second over each scenario (the validity check); the menu runs have one
stall of 345 to 552 ms at audio frame 325, before the menu is shown (outside every phase), and the options APPLY writes the options file with a stall of 126 to
257 ms (phase `click_apply`); the world runs stall 50 to 156 ms while the crafting and map windows open (phases `crafting_open`, `map_open`) and 133 ms once in
`moodle_set`; none of the other phases has a gap over 50 ms. Lifetimes are therefore given in milliseconds (a frame count stretches with a stall: one APPLY
sound lasted 37 audio frames and 1083 ms). The shim costs under 3 us per call (p99), and the update rate shows no slowdown. Every scenario step starts with a
`mark` written by the Lua, and the pointer is then moved by the runner through the hidden display: the delay from a mark to a sound includes the runner's input
latency (rule UA33), so it is a property of the measurement, not of the game. The options are the defaults (volumes 10, ambient 5), English, no
controller, 1280 by 720, the stock's own Lua with a mod that only adds a logging wrapper around the sound calls (rows `snd` of the mod output). Two
of the first test runs of `ui_menu_screens` hit a Lua error caused by that wrapper (an argument list that did not match) and played no sound; they were
discarded, and the runner's validity check does not look for errors of the game's Lua (open item in the harness task).

## Rules

### Boot (before the first frame)

UA1. **Order of the sound system's start-up commands** (measured MC1 to MC7, identical in all seven, and WH1 to WH3, MS1 to MS3, BV): create the core system with the
header version of FMOD 2.03.09; set the advanced settings; set the software format (sample rate 32000, speaker mode 6, no raw speakers: the raw numbers of the call); initialise Studio with
1024 channels and the core init flags 0x20300 (the raw number of the call); create one DSP, bypass it and add it to the master channel group (its purpose is not known); set the 3D settings (1, 1, 1); load the banks **in this order: `ZomboidSound.strings.bank`, `ZomboidMusic.bank`, `ZomboidSound.bank`,
`ZomboidSoundMP.bank`** (four loads, all success; the radio bank is not loaded); create the channel group `InGameNonBank`; set the four VCAs (UA3); later, once,
the channel group `VOIP` (created at about 6 s, with the music block's frame, although voice chat is off). All of these happen at audio frame 0, before the first Studio update.
The client never sets an output type of its own (no `System_SetOutput` call and no `output_override` line in any run): the shim forces the no-sound type.

UA2. **Listeners.** One listener is set (`FMOD_Studio_System_SetNumListeners(1)`) from the first update on, every frame; in a world its pose is the local player's position with the camera's forward and up
vectors (here forward (-0.707107, -0.707107, 0), up (0, 0, 1)). Measured MC, WH. (The menu's listener pose was not examined.)

UA3. **The four user volumes at start.** At 0.44 to 0.52 s after the sound system came up (MC1 to MC7; before the music), four `VCA_SetVolume` commands in this
order: `vca:/Settings_Sfx`, `vca:/Settings_Music`, `vca:/Settings_Ambience`, `vca:/Settings_VehicleEngines`. Values: `soundVolume / 10`, `musicVolume / 10`, **1.0 always**
(the ambient VCA does not follow `ambientVolume`), `vehicleEngineVolume / 10`. Measured with the default options (all 1, MC1 to MC7) and with `soundVolume=5`,
`musicVolume=3`, `vehicleEngineVolume=7`, `ambientVolume=2` (0.5, 0.3, 1, 0.7; BV). The jump-scare volume has no VCA command anywhere in any run.
The sound scripts' masters `Primary`, `Music`, `Ambient`, `VehicleEngine` line up with these four (measured here for the first time; closes the open link of
[banks-and-events](banks-and-events.md) M1).

### The music event

UA4. **One music instance for the session.** At the first sound update of the game loop (5.25 to 6.47 s after the sound system came up; audio frame 0, before the
first Studio update; MC1 to MC7), in this order and in one frame: eight global parameters set to 0, by id: `MusicActionStyle`, `MusicIntensity`, `MusicThreat`,
`MusicState`, `MusicToggleMute`, `MusicWakeState`, `MusicZombiesTargeting`, `MusicZombiesVisible`; then create an instance of `event:/Music/Main` (the sound script
`MusicCombined`, class A data), set its user data, register an event callback with the mask 2050 (event destroyed and timeline marker), start it; then set the
three reverb slots (0, 1, 2). The instance is never stopped or released in any run (up to 190 s of menu and world); the state of the
instance is read every frame. `source`: if the instance is found not playing it is created and started again, and the Lua key `toggle music` mutes or unmutes it by
setting the instance volume 0 or 1 and flipping `MusicToggleMute` (0 on, 1 muted); not exercised.

UA5. **Global music parameters change only when the value changes.** `MusicState` (measured): 0 at start (menu); 1 at the loading screen (UA21); 2 in the game;
3 in the pause menu and whenever the game is paused (UA22); back to 2 on resume; 4 is the tutorial (`source`, not exercised). `MusicActionStyle`: 0 at start; set to 1 when
the options screen's APPLY stores the second choice of "music action style" (MS1 to MS3, in the same frame as the VCA commands of APPLY, UA20); the option value 1 or
2 maps to 0 or 1. `MusicLibrary` (the option `musicLibrary`) is **never sent**: the banks have no such global parameter. `MusicIntensity`, `MusicThreat`,
`MusicZombiesTargeting`, `MusicZombiesVisible`, `MusicWakeState`: 0 in the menu and, in a world, changed by the player's state (`MusicZombiesVisible` changed once in
WH2; the rest of the music director is a later slice).

UA6. **The title screen's lightning follows a marker of this event.** The event has timeline markers named `ReStart`, `Lightning` and `Break`; the title screen starts
its lightning flash when the callback of UA4 reports `Lightning`. Our own probe (MP: the event started with the menu's parameters, three runs of 1500 s of mixer
time, identical) reports `Lightning` at 26.2 s after the start (26.5 s counting from the first update), then at 12.0, 22.2, 26.2, 12.0, 22.1, 26.2, 12.0 s after each of the next loop starts
(the loops last about 276, 132, 149, 276, 132, 129 and 316 s; the music is the same in all three runs). Measured in the stock with the still background (TN, `doVideoEffects=false`): the picture's mean brightness is constant (0.1314) from 14.8 s to 26.0 s
after the music's start, rises at 26.6 s (0.161), peaks at 27.1 s (0.232) and is back at 28.2 s: one flash at the first marker and none in between. With the video
(TL) the background's own flashes cover it. The shape of the flash is the title screen's, not the sound's (U6 spec). **The sound engine must report
`Lightning` markers of `Music/Main` to the title screen**, which needs the callback of FMOD Studio (mask above).

### The sound surface

UA7. **`playUISound(name)` starts one instance and returns a non-zero handle** (measured: handles are large integers, distinct per call; in the menu the same sequence in
every run; `snd` rows). The commands for one call: create an instance of the event the sound script names, (in a world only, rule UA9) set its 3D attributes, start it.
**Nothing else is sent**: no parameter, no volume, no property (the four footstep parameters the Lua side offers are not sent: the UI events have none; measured
WH1 to WH3). One instance of `UI/Click` per call, even when two calls come in one frame (UA24). The sound script's `volume` (1) and the event's own distance
properties are not sent for the 19 UI sounds.

UA8. **A nil, empty or unknown name returns 0 and sends nothing** (measured: nil in the inventory window's close button, WH1 to WH3; the unknown and empty cases
are `ui-sounds.md` U1, source).

UA9. **Position.** In the menu (no local player) the instance is not positioned (MC, MS: no 3D call). In a world the instance gets one `Set3DAttributes`
**before** the start, with the local player's position (x, y as in the world; z times 3 is `source`, z was 0 in every run), zero velocity, and forward and up vectors that equal the listener's (UA2; the pause menu's
`Exit` sound once carried forward (0, -1, 0)); every sound has its own instance and repeats the call. The first UI sound of a world, the loading screen's
click (UA21), sends forward and up as **zero vectors** and FMOD answers result 31 (invalid parameter); the sound still plays. Ours may send valid vectors; the harness
must not compare the arguments of this call, and must accept result 31 on `Set3DAttributes` of `UI/ClickToStart` (open item in the harness task).

UA10. **End of an instance.** Every instance is released by the client as soon as it has seen it stopped: the client reads the playback state of its instances every
frame; in the frame in which it reads `STOPPED` it calls `EventInstance_Release`. An instance is released **once**, and never stopped by the client when it ran to its end.
The life of an instance is therefore the length of the sample that FMOD chose plus 0 to 100 ms (the time the sample takes to load, `STARTING`, and one frame): see
"Timing".

UA11. **`stopUISound(handle)` while the sound is playing** sends `EventInstance_Stop` with fade-out allowed and, in the same frame, `EventInstance_Release`; after the sound
has ended on its own it sends nothing (the handle is gone; measured by the pointer moving over the menu entries faster than a highlight lasts: MS1 to MS3 phase
`quick_sweep`: 4 stops with release in the same frame, the last highlight released by itself 28 to 30 frames later).

UA12. **Which event a name starts** (class A data, confirmed here for the names the runs used): `UIHighlightMainMenuItem` starts `event:/UI/Highlight`;
`UIActivateMainMenuItem`, `UIActivateButton`, `UIActivateTab`, `UIToggleTickBox`, `UIToggleComboBox` and `UISelectListItem` start `event:/UI/Click`;
`UIPauseMenuEnter` and `UIPauseMenuExit` start `event:/UI/PauseMenu/Enter` and `/Exit`; `UIClickToStart` starts `event:/UI/ClickToStart`. The other UI
names (`UIActivatePlayButton`, the object and vehicle menu names, `UIAchievement`) are in `ui-sounds.md` U8 and were not reached by a scenario.

### What the shipped Lua plays, and when (measured; it falls out of running the shipped Lua, no engine rule beyond UA7 to UA11)

UA13. **Menu entries** (Play or Solo, Options, Mods, Credits, Exit; the pause menu's entries are the same list): when the pointer **enters an entry other than the one it was last
over**, `UIHighlightMainMenuItem`, and the sound the previous entry's highlight returned is stopped (UA11). Moving into empty space and back to the same entry plays again (`source`: leaving an entry clears the remembered one).
Idle at the menu, a pointer in empty space and the ESC key at the main menu are silent (MC1 to MC7: 0 commands in the phases `idle`, `pointer_in_empty`, `hover_off`, `esc_main_menu`).

UA14. **A click on a menu entry plays `UIActivateMainMenuItem` on the mouse press** (not the release): credits, options, Play (MC, MS, WH). The Play entry plays it
**twice in the same frame** (two instances of `UI/Click`, started in consecutive audio frames; MS1 to MS3, 6 of 6): once for the menu's entry handler, once for the new game screen it opens (shipped Lua read; MS3 too).

UA15. **The standard button plays `UIActivateButton` on the mouse release, after a press on the same button, before its action** (6 to 8 audio frames after the mark,
against 2 to 3 for a press: the press is held 3 game frames by the runner). Seen on: BACK, APPLY, ACCEPT and the confirm dialog's buttons of the options screen, the credits
screen's Pause or Resume and speed buttons, the new game screen's BACK, the dialog and text box buttons, the HUD buttons (inventory, crafting, health, map), the inventory
window's collapse and expand buttons. The inventory window's close button first calls `playUISound` with **nil** (UA8, silent) and the page then plays
`UIActivateButton` itself. The engine's own button class (UA24) does the same.

UA16. **A tab plays `UIActivateTab` on the press**, including a press on the tab already open (options tabs 1 to 7 ).
**A tick box plays `UIToggleTickBox` on the release**, once per toggle (two toggles, two sounds). **A combo box plays `UIToggleComboBox` when its list opens and
again when it closes**, whether an entry was chosen (on release) or the click was outside. A choice in the list and a hover add nothing. A row of a list
(crafting, recipes, mods) plays `UISelectListItem` on the press (shipped Lua read; not reached by a final run).

UA17. **Silent, measured (0 commands in the phase):** the credits screen itself (no event, no music state change), ESC at the credits, typing into a text box,
hover over tabs, buttons and the HUD's buttons, a right click that opens the inventory context menu and the choice of its first entry, the world's context menu,
dragging an item (one of three WH runs played `UIActivateTab` where the drop ended over another window; not examined), dragging and resizing the inventory window, hovering a moodle, and the sliders' own
movement apart from their option commands (UA19). (MC, MS, WH.)

UA18. **Other sounds in the same phases are not interface sounds** and belong to their own category: wearing a bag plays the foley events `Character/Foley/RummageInInventory`
then `Character/Foley/Baggage/Equip/BackpackSmall` through the player's emitter (`playSound`), the rummage one stopped 0.3 s after the second starts; the map window plays
`Character/Survival/Map/Open` and `…/Close` through `playSoundLocal` (open a frame after the HUD click, close on ESC). They are listed here only so the interface slice of the
trace can be cut.

### The volume options

UA19. **Every set of a sound option sets the VCA at once**, in the same call, with `value / 10`: `setOptionSoundVolume(v)` sets `vca:/Settings_Sfx`, `setOptionMusicVolume(v)`
sets `vca:/Settings_Music`, `setOptionVehicleEngineVolume(v)` sets `vca:/Settings_VehicleEngines` (a command even when the value did not change); `setOptionJumpScareVolume` sends nothing (measured: the jump-scare slider
changed the option and no VCA command; MS). `setOptionAmbientVolume` is not called by the options screen; the sound engine's ambient setter sets `vca:/Settings_Ambience` to 1.0 whatever the value (`source`; the boot command of UA3). The VCA command carries no fade.

UA20. **The options screen's Lua sets the options at these moments** (measured, MS1 to MS3, WH, MC): when the screen is first shown (sound, music, jump-scare, vehicle
engine, in this order; three VCA commands, the jump-scare one has none, **one audio frame after the click sound of OPTIONS**, in all of MC1 to MC7, MS, WH);
on every slider movement (one command per step of the slider: a drag over eight steps gave eight commands 5 to 6 frames apart); on APPLY and ACCEPT (all four again, after
the button sound in the same or the next frame, and, if the action style changed, `MusicActionStyle`); when BACK finds changes, the confirm dialog's "No" sets the stored values again
(the same four). Reopening the screen sets nothing when nothing differs (observed once) and the sound volume alone once after a revert. The values are 0 to 10; the slider's positions are the Lua's.

### World interface

UA21. **The loading screen and its end** (WH1 to WH3, WO1 to WO3): `UI/Click` started at the Lua's Play (the runner calls the Play button's Lua directly; its sound comes 4 ms after the mod's `loading` row); **3.34 to 3.40 s later** (6 of 6 runs)
`MusicState = 1` and `vca:/Settings_Music` set to `musicVolume / 10` (the title screen is left: the music volume is put back to the option; this is the only music VCA command
of a session start); the click that ends the loading screen starts `event:/UI/ClickToStart` (UA9 for its 3D call) 36.6 to 39.4 s after the loading state began in these runs
(the load time, not a rule); 0.86 to 1.48 s later the game starts: `MusicState = 2` together with about 26 other global parameters in one frame (the ambience slice) and the world's ambience instances (`event:/World/Ambiance` and the objects' loops). The music event is not touched.

UA22. **Pause** (WH, WO: 6 of 6 runs): a pause of the game (ESC, the pause speed button, a window that pauses the game) sends, in this order but within one or two audio frames: the pause
sound (`UIPauseMenuEnter` on ESC; `UI/Click` for a speed button), `FMOD_Studio_Bus_SetPaused(bus:/InGame, true)`, a **`FMOD_Channel_SetPaused(InGameNonBank, true)`** (sic: the pause goes through the channel call
on the group's handle) and `MusicState = 3`. **Resume** sends the sound (`UIPauseMenuExit` on ESC), `FMOD_Studio_Bus_SetPaused(bus:/InGame, false)`, a **`FMOD_ChannelGroup_SetPaused(InGameNonBank, false)`** (the resume
goes through the group call) and `MusicState = 2`. The bus is the in-game bus only: the music, the UI and the voice chat are not paused, so the pause sounds are heard. The two calls on the
group are the same pause; the compare tool treats them as one command. The pause sound's instance outlives the pause (7 s for `Enter`, 4.8 s for `Exit`).

UA23. **ESC in a world** opens the pause menu (`UIPauseMenuEnter`), a second ESC closes it (`UIPauseMenuExit`); an open map window takes the first ESC (it closes: unpause, `MusicState = 2`,
`playSoundLocal(MapClose)`). The pause menu is the main screen again: its entries highlight (UA13), OPTIONS plays `UIActivateMainMenuItem` and sets the options as in UA20 (WH1 to WH3), BACK
plays `UIActivateButton`.

UA24. **The engine's own speed buttons** (`UI/Click` on the release, no `playUISound` call in the Lua; WH, WO): the pause button pauses (UA22), play unpauses. The first button of the speed controls gave no sound
in any run (it is the current state's button; the layout of the buttons is the speed controls' own, `ui/widgets-java.md` V4).

UA25. **The map window pauses the game after it has opened**: the HUD click plays `UIActivateButton` and `playSoundLocal(MapOpen)`; **86 to 90 audio frames after the mark, 60 to 65 after the click sound** (about 1 s; the window's creation stalls
the update 50 to 156 ms in that time) the game is paused (UA22) and `MusicState = 3`.

UA26. **Window drags, resizes, collapse and close**: only the buttons play (UA15). The inventory window's open and close through the HUD button play `UIActivateButton` each. Container buttons of a worn bag (3 here)
played nothing (the click was not checked in a picture): the bag has no open or close sound; `ui-sounds.md` U1 lists the container sounds the Lua plays through `playUISound` when the container has one (not exercised).

### Video

UA27. **The video behind the title screen has no sound, and every video in the install has silent sound.** `media/videos/title_screen_background.bik` has no audio stream (ffprobe).
The 104 other readable `.bik` files (the game-mode previews, the challenge previews, the survival guide) each have a Bink audio stream (stereo, 48000 Hz) whose samples are all digital
silence (ffmpeg volume detection: maximum and mean volume -91 dB in all 104); one `.bk2` file (`guide_combat_2`, a Bink 2 file named by the survival guide text) was not readable by ffmpeg; its audio was not checked.

UA28. **The video library plays its audio through OpenAL, not FMOD, and sends silence.** The client's video library (`libbink64.so`) registers an OpenAL sound system at 48000 Hz, stereo, when it starts
(it loads `libopenal.so` at run time) and opens a source for the videos. Measured with a logging stand-in for `libopenal.so` (VA): one device, one context, one source and one buffer
queue; 2264 buffers of 2048 bytes (stereo, 16 bit, 48000 Hz) queued over 37 s while the title background and the "Apocalypse" and "Outbreak" previews were open; **the largest sample in all 2264 buffers is 0**, and OpenAL's
own output, written to a file instead of a device, is digital silence for the whole run (43 s, every second 0.0). No call of the FMOD trace belongs to a video (MC, MS, WH, TL).

UA29. **Which videos are open at the main menu**: the title background and the "Apocalypse" preview of the new game screen are opened at start (the log's `binkId: 1` and `2`, the files open in `/proc`);
a preview is opened when its game mode is chosen ("Outbreak" at the second choice). Several shipped challenge Lua files name a preview video file.

UA30. **A client with no usable OpenAL device did not survive the intro video in an earlier measurement** (recorded in the comment of `silent_audio_env` in `tools/protocol/capture.py`; not re-measured here): the stock needs an OpenAL device for the video library to start. Ours has
no such need if it plays no video sound (UA27).

UA31. **Decoder options for ours** (the owner decides; licence notes are readings, not advice): (a) **the install's Bink 2 runtime loaded at run time**, like FMOD: `natives/libBink2x64.so` exports the plain C interface of the Bink SDK; measured here with ctypes
and no sound system registered (so no audio device is touched): it opens `title_screen_background.bik` (1920 by 1080, 1800 frames, 60 per second) and `Apocalypse.bik` (1920 by 672, 691 frames), decodes a frame and
copies it to a 32-bit buffer with non-zero pixels. The game itself loads the wrapper `libbink64.so` (a C++ interface with JNI entry points; unsuited to a Rust caller). The SDK is proprietary (Epic Games Tools): loading the
user's own copy at run time is the same situation as the FMOD libraries (`docs/legal-notes.md`); the credits screen names Bink as "Uses Bink Video". (b) **An own decoder** for Bink 1 video (the container and codec are documented
in public multimedia wikis and implemented by FFmpeg, LGPL); video only, since all audio is silent; work and legal reading unmeasured. (c) **No video:** the stock itself falls back to still pictures (the title screen with the
lightning overlay of UA6) when the option "video effects" is off or fewer than 8 GB of memory are present, so a first build can run without any decoder. Whichever is chosen, **no audio decode is needed**.

### Silence and edge cases

UA32. **No sound for anything not listed**: in the traced menu and world, every instance started by the client in a UI phase is in this section's rules; the world's own sounds (ambience, objects, foley, zombies) are the
other slices. A start-up with the sound system failing is not covered.

### Timing (statistical; windows come from the stock's spread, never from ours)

UA33. **Start delay.** From the scenario's mark to the first command: pointer-entry highlight 2 to 3 audio frames; a press-triggered click 2 to 3 (WH and MS: 21 to 28, because the script moves the pointer to the element and waits 300 ms
first); a release-triggered click 6 to 8 after the press's mark (the press is held 3 game frames). This includes the runner's input latency (the pointer is moved by xdotool on a hidden display and acknowledged through a
file polled every 20 ms) and one game frame; **it is not a property of the game**. The rule for ours: the sound starts in the same game frame that handles the input, and the VCA commands of a screen start (UA20) one audio frame after
the click sound's start. Hold-out check (windows from MC1 to MC3 against MC4 to MC7): all start delays inside the window except two values one frame outside (a 3 for a 2 and a 6 for an 8).

UA34. **Instance life = the length of one sample + start latency (mechanism, probe EL).** The events choose among a small fixed set of sub-sounds with equal probability: `UI/Highlight` has 8 (234, 277, 277, 320, 341, 362, 384, 490 ms);
`UI/Click` 8 (896, 981, 1045, 1045, 1130, 1130, 1194, 1429 ms; counts in 120 starts 16, 13, 31, 30, 14, 16); `UI/ClickToStart` 4 (7210, 7594, 8981, 9194); `UI/PauseMenu/Enter` 4 (6741, 6741, 6976, 7210); `UI/PauseMenu/Exit` 4 (4736,
4736, 4736, 4778); `UI/ClickPlay` 4 (7210, 7594, 8981, 9194) (lengths in 21.3 ms mixer steps). Every one of the 293 stock instances (MC, MS, WH, WO) lasted a sample length plus 0 to 100 ms (smallest -3 ms, median 23 ms for `Click`, largest 100 ms):
the extra time is `STARTING`, the poll and one frame. The release call therefore falls 0.23 to 1.53 s after the start for a highlight or click (stock: 300 to 583 ms and 966 to 1517 ms), 7.3 to 9.3 s for the loading click.
Which sub-sound plays is random and not compared; **the window for the life of an instance is [shortest sample - 5 ms, longest sample + 100 ms]** (a mechanism, no fitted constant). The window fitted on MC1 to MC3 alone (frames 59 to 78 for
`Click`) missed 14 of 111 held-out instances; the mechanism window misses none.

Fitted constants: none. UA34's window is derived from the events' own sub-sound lengths (mechanism) and was checked on all 293 stock lives; UA33's windows are the stock's spread
(MC1 to MC7, MS1 to MS3, WH1 to WH3). Fit and hold-out are given apart where a window was first fitted: MC1 to MC3 against MC4 to MC7 and MS (UA33, UA34), WH1 to WH3 against WO1 to WO3
(the lives of `Click`: window of the first set [56, 92] frames, none of the second set's 51 outside; `PauseMenu/Enter` and `ClickToStart` have too few instances for a window of their own and use the
sub-sound lengths).

## Randomness

Which sub-sound an event plays is uniform among its sub-sounds (UA34); it changes the life of the instance only. Nothing else in the interface is random. Measurement: EL (120 starts per event), consistent with 293 stock lives.

## Ranges and edge cases

Two sounds in one frame start two instances (UA14). The 19 UI scripts have no instance limit. A sound started in the frame before a pause plays on (the pause is the in-game bus). `playUISound` during the first Lua load is impossible: the sound system is up
before the Lua (UA1). Muting UI sounds (`setUiSoundMuted(true)`, `ui-sounds.md` U3) makes every call return 0 and send nothing (source; not exercised). Options set to 0 still start every instance (the VCA is 0).

## Lua-visible API

`getSoundManager():playUISound(name): number`, `stopUISound(handle)`, `isPlayingUISound(name|handle)`, `setMusicState(name)` (`MainMenu`, `Loading`, `InGame`, `PauseMenu`, `Tutorial` -> 0 to 4, UA5), `pauseSoundAndMusic`,
`resumeSoundAndMusic`, `getCore():setOptionSoundVolume(v)`, `setOptionMusicVolume`, `setOptionVehicleEngineVolume`, `setOptionAmbientVolume`, `setOptionJumpScareVolume`, `setOptionMusicActionStyle`, `setOptionMusicLibrary`,
the character methods `playSound(name)` and `playSoundLocal(name)` (UA18). Signatures: [lua-audio-api](lua-audio-api.md).

## Harness

`audio_trace` (tool-formats section 6): scenarios `ui_menu_click`, `ui_menu_screens`, `ui_world_hud`, `title_lightning`. Compared per phase on the lists of (function, name) with the order inside one audio frame free, and on the start delay in
audio frames from the mark (UA33, windows from the stock's spread widened by at least one frame) and on the life of an instance in milliseconds (UA34). The slices a first implementation must pass: `ui_menu_click` (boot, hover, click, options volume reset), then
`ui_menu_screens`, then the world's loading and pause slices of `ui_world_hud` (cut by the `state` rows of the mod output for the loading screen). Probes: `tests/oracle/audio/video_audio_probe.py` (video sound), the scenarios `boot_volumes.lua` and
`title_lightning.lua` (run with `--option`, see the table above).
