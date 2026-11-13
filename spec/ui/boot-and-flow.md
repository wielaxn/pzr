# Client boot and flow: from process start to the main menu, into a game and back

Ledger ids: ui.boot.* (see `.local/ui-work/ledger-C.tsv`, rows ui.boot.start.001 to ui.boot.exit.004)
Tier: exact for the order of work and the events; statistical for wall-clock durations; free for the look of the intro screens
Pinned build: 42.22 (research-lock.json)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/boot-and-flow.md" (fragment in `.local/ui-work/provenance-C.md`)
Status of the numbers: the first oracle series (oracle run s1-probes-20261108T041734Z-fdcc77, probes `tests/oracle/ui/probes/C_*.lua`, and oracle run s2-census-20261108T042048Z-233547) was checked with
`tests/oracle/ui/check_C.py`; rules it confirmed carry the measured numbers and are `verified` in the ledger. Constants read from the
original's sources that no probe could reach (the intro-screen fades, loading-screen layout, shutdown order, multiplayer join) are still
`source-only`; the section "Examined / not examined" says why. The stock client of the oracle runs the display at 1280x720, 60 frames a
second and **with sound off** (the engine's silent sound manager), which matters for rules about sounds.

## Behaviour

The client process is one main loop that, once per pass, may run one "frame": poll input, update the interface, update the current
screen (a "state"), draw, and run the Lua events that were queued. The loop passes through a fixed list of screens: an optional logo
screen, a terms screen, the main menu. From the main menu a Lua script starts a game by building a world name and switching to the
queue screen; the queue screen hands over to the loading screen, which builds the world on a worker thread and shows an intro text
or a quick tip; a click ends loading and the in-game screen runs until the player exits, which saves, resets the whole Lua world, and
shows the main menu again.

From Lua the visible facts are: which Lua files are loaded and in what order, which events fire in which order with which arguments,
how often the per-frame and per-tick events fire, what happens to Lua state when the player leaves a game, and which engine calls
change the flow. The look of the logo, the terms dialog, the menu and the loading screen is drawn by the engine and by Lua together
and is covered by `spec/ui/drawing.md` and `spec/ui/render-stage.md`; here only timing and the flow are given.

## Inputs

- The command line (`-cachedir=<dir>`, `-nosound`, `-nosteam`, `-debug`, `-safemode`, `+connect <host:port>`, `+password <text>`,
  `-modfolders <order>`, `-novoip`; unknown arguments are logged and ignored) and the Java properties `debug`, `server`, `nosave`,
  `nozombies` (the oracle runs of this project pass the cache dir and the mod list).
- The cache directory (default `~/Zomboid`; every oracle run uses a scratch directory): `options.ini`, `mods/default.txt`,
  `Lua/*`, `Saves/<mode>/<world>/`, `latestSave.ini`, `console.txt`, `version.txt` (see `spec/ui/options.md` for the files).
- The install: `media/lua/{shared,client,server}`, scripts, texture packs, translations.
- Per frame: keyboard, mouse, joypad state; wall clock.

## Outputs

Lua-observable: events (see `spec/ui/events.md`), global state (`Events`, the loaded Lua files), the files in the cache directory,
`getCore()`, `getWorld()`, `getPlayer()`, `isIngameState()`, `getGameSpeed()`, `isGamePaused()`. Screen: not covered here.

## Rules

### A. Start-up order before the first frame

B1. **Order of the start-up work** (the "boot"). All of this happens before any screen is shown, on the main thread, in this order.
    1. The command line is read and the cache directory chosen; `console.txt` receives all console output (size-limited), a
       `version.txt` is written holding the game version text, one line `revision=<git short sha> pzbullet=<physics lib version>` after
       it. 2. The window is created. The options file is read (rule O1 of `spec/ui/options.md`); when no file exists the defaults are
       taken, the window size is the largest listed display mode strictly smaller than the primary monitor's work area in both
       directions, the language option is the system language upper-cased, and a first `options.ini` is written at once. 3. Fonts are
       loaded (the engine waits until every font is loaded). 4. Steam, server browser, friends and workshop services start (absent
       services are skipped). 5. The mod folders are listed. 6. `mods/reset-mods-42_00.txt` is created if it does not exist and, if it did
       not, `mods/default.txt` is reset to an empty list (this resets the active mods once per release marker). 7. The mods named in
       `mods/default.txt` are activated (rule B8). 8. Languages and translations are read; the fonts are loaded again. 9. A black screen
       with eight lines of the epilepsy warning text (translation keys `UI_EpilepsyWarning_1` to `_8`, centred, white, drawn with the
       largest UI font starting 3.5 lines above the screen centre) is drawn once. 10. The Lua virtual machine is created (a new
       global environment with the engine API installed, `Events` created with all engine-defined event names, rule E2 of
       `spec/ui/events.md`). 11. The first texture packs `UI`, `UI2`, `IconsMoveables`, `RadioIcons`, `ApComUI`, `Mechanics`, `WeatherFx`
       are mounted; perks, sandbox customisation and the item/recipe/entity scripts are loaded; clothing, hair, beard, outfit and
       voice style tables are built. 12. The list of screens is built (rule B3). 13. The controllers are enumerated. 14. The Lua files
       of `shared` and `client` are run (rule B2). 15. The global gameplay constants table is read. 16. The event
       `OnLoadSoundBanks` fires. 17. The world texture packs (`Tiles2x`, `Overlays2x`, `JumboTrees2x`, `JumboTreesBigs2x`,
       `Tiles2x.floor`, `B42ChunkCaching2x`, `B42ChunkCaching2x.floor`, `Clock2x`), the model and animation tables and the voice client
       are loaded. 18. The event `OnGameBoot` fires. Only after step 18 the frame loop begins.
    Source: class E (start sequence of the window class). **Oracle (partial):** the log of a stock client run
    (`.local/scratch/screens-dwell-discover/client/console.txt`) shows, in this order: display created, fonts, `Loading Mods`, `Loading
    Translations`, the seven first texture packs, `Loading Scripts`, `Loading Clothing`, `Loading Lua`, the load warnings of the Lua
    files, the `loaded` print of the two probe mods, the print of an `OnLoadSoundBanks` listener, the eight world texture packs,
    `Loading models and animations`, `Game booting` (the loading text of step 18), then `STATE: exit` lines for the logo and the terms
    screen. The census of first firings gives the frame numbers. The texture pack names are file names under `media/texturepacks`
    (class A).

B2. **Which Lua files are run, and in what order.** At step 14 of B1 the engine runs every `.lua` file under `media/lua/shared`, then
    every `.lua` file under `media/lua/client`. The server folder is run later, at the start of loading a game (rule B16), in the same
    way. Within one root folder the order is:
    - the install's files first, then the files of each active mod in the mod order given by the activation list; a mod's `common`
      folder before its version folder;
    - within the install's list and within each mod's list (one list per root), sorted by the whole relative path, lower-cased, compared
      as plain text without regard to case (so a file `a.lua` sorts before a folder `a/`, `10` before `9`, `_` before letters; the same
      rule the server uses, `docs/design/lua.md` "Load order");
    - a relative path that appears in the install and in a mod is run once, from the mod's copy (the mod replaces the file but the file
      keeps the install's position in the order); a path listed twice is run once.
    A file that cannot be opened is logged and skipped; a file that fails to compile or raises a runtime error while running is
    logged (message, Lua stack, and the Java stack for host errors) and the loading continues with the next file; the file still
    counts as loaded. `require("<name>")` of a file that is already loaded returns its recorded result; a file that requires a file
    still being loaded gets a log warning `recursive require(): <path>` and `nil`; a `require` of a file that is not in a folder
    already opened for loading logs `require("<name>") failed` as a warning and returns nothing (oracle: the client log shows
    `Lua(Vanilla).corpseStorageCheck.lua > require("ISUI/ISInventoryPaneContextMenu") failed` for shared files that require client
    files, because the client folder is registered only when its own loading starts, and `recursive require()` warnings from the
    server world-generation files).
    Source: class E (loader); `docs/design/lua.md` (server measurement). Oracle: the server side was measured with marker files; the
    client log above confirms the warnings and that the server folder runs after the queue screen. The client order itself is
    `inferred` (question QC-boot-order in `.local/ui-work/questions-C.md`).

B3. **The list of screens.** The machine holds the list [logo screen, terms screen, main menu]. The logo screen is left out when the
    debug build option for it is on (debug runs only). The loop begins with the first entry; when a screen finishes the next entry
    is entered; when the end of the list is passed, the machine restarts at entry number 1 (the terms screen) and not at the logo
    (debug runs restart at the start of the list instead). A screen can also be replaced by Lua through `forceChangeState(<screen
    object>)` (rule B11): the current screen is exited and the new one entered at the next update.
    Source: class E. Oracle: none.

B4. **The logo screen** (stock runs only). On entry the interface manager is suspended (no UI updates and no UI drawing, so none of
    `OnPreUIDraw`, `OnPostUIDraw`; interface elements do not exist yet) and the logo alpha starts at 0. Screen 1 shows the studio logo
    centred; screen 2 shows four logos (general arcade, vertex break, arrival, and the FMOD logo with the line "Made with FMOD Studio
    by Firelight Technologies Pty Ltd."). Per update: stage 0 fades in (alpha rises by 0.02 times the game's frame multiplier per
    update, capped at 1), stage 1 holds while a counter of 20 is reduced by the "thirty-per-second" frame multiplier (a multiplier that
    adds up to 1 for every thirtieth of a second of frame time, so the hold is about 0.67 s at any frame rate), stage 2 fades out at
    the same step; after screen 1 comes screen 2, after screen 2 the screen is left. The fade duration depends on the game clock's
    frame multiplier, which was not read here; the probe records the wall time between process start and `OnGameStateEnter`. Left mouse button, Enter (key code 28), Space (57) or Escape (1) jumps to stage 3, which fades
    out at double speed, then leaves. On exit the interface manager is resumed. Values are `source-only`.

B5. **The terms screen.** On entry the event `OnGameStateEnter(<screen object>)` fires; this is the only screen that fires it. If, after
    the listeners returned, the Lua side did not call `<screen>:fromLua0("created")`, the screen sets itself to exit at once. The
    screen leaves (`Continue`) when `<screen>:fromLua0("exit")` is called; until then it stays, drawing nothing but the interface
    elements (the terms dialog is made by Lua, and Lua also decides whether to show it by comparing the option `termsOfServiceVersion`
    with its own constant). On exit all interface elements are cleared (`UIManager` list emptied).
    Lua-visible: `TermsOfServiceState` (class table), `fromLua0(name)`: names `created` and `exit`; any other name raises an
    "unhandled" error. Source: class E; shipped Lua read only for which calls it makes. Oracle: census shows `OnGameStateEnter` once.

B6. **The main menu screen.** On entry (every entry, including each return from a game): the global "client" flag is cleared; the
    list of screen elements is rebuilt (only the title logo); the music state is set to the main-menu state; the window size
    reference scale is the offscreen height over 1080; then the event `OnMainMenuEnter` fires (no arguments). If the machine has less
    than 8 GiB (8589934592 bytes) of physical memory the option doVideoEffects is turned off at this point (`source-only`; a
    persistent side effect on the options object, saved at the next write). Per update while the menu is current: an optional
    server-connection helper screen (rule B19) is updated first; then `OnFETick(0.0)` fires (one number argument, always 0.0); the
    element animation advances; the file watchers and the mod-folder change check run (rule B9); a delayed Lua reset requested with
    `getCore():DelayResetLua(mods, reason)` is executed (rule B14). The menu background is the animated lightning picture or a video
    (`title_screen_background.bik`) when the option doVideoEffects is true. Screen is left only by a forced change.
    Source: class E. Oracle: census shows `OnMainMenuEnter` once at boot and `OnFETick` counts per phase.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_menu_frame_events.lua, 180 menu frames; oracle run s2-census-20261108T042048Z-233547, boot phase):** in every frame of the menu
    `OnFETick`, `OnPreUIDraw`, `OnPostUIDraw` and `OnRenderTick` fire once each, in this order within a pass (180 each in 180 frames;
    8,681 passes in the census run); `OnFETick` receives one argument, the number 0; `OnTick`, `OnTickEvenPaused`, `OnPostRender` and
    `OnPlayerUpdate` fire 0 times. At boot the census saw once each: `OnGameBoot`, `OnLoadSoundBanks`, `OnGameStateEnter(<terms
    screen>)`, `OnMainMenuEnter`, `OnResolutionChange` (four numbers: old width and height, new width and height), and also, from the menu's own set-up,
    `OnChallengeQuery`, `OnCreateSurvivor` and `OnCreateLivingCharacter(<survivor>, <descriptor>)` (the menu builds a survivor object
    for the character preview; five `OnCreateLivingCharacter` calls in the whole run).

### B. The frame

B7. **One frame (client), in order.** A frame is run only when the frame cap allows (rule B20). In order:
    1. a connected client reads and handles network packets; the in-process single-player server and client message queues are
       processed (both are empty queues in a plain solo game); the Steam callbacks run;
    2. mouse state and keyboard state are read; **in the keyboard step the events `OnKeyStartPressed`, `OnKeyPressed`,
       `OnKeyKeepPressed`, `OnCustomUIKey`, `OnCustomUIKeyPressed`, `OnCustomUIKeyReleased` fire** (details in `spec/ui/input.md`);
       joypad state is read; co-op host messages are processed;
    3. if player 0 exists it becomes the current player and the camera character;
    4. **the interface update** (the elements, mouse buttons and wheel: the events `OnMouseDown`, `OnMouseUp`,
       `OnRightMouseDown`, `OnRightMouseUp`, `OnMouseWheel`, `OnMouseMove`, `OnObject*MouseButton*` fire here; details in
       `spec/ui/input.md` and `element-tree.md`); it is skipped while the interface manager is suspended;
    5. a joypad button A press from any joypad fires `OnJoypadActivate(<id>)` if a local player exists, else `OnJoypadActivateUI(<id>)`;
       the first joypad that pressed A becomes the "activated" joypad;
    6. map collision, combat manager bookkeeping, cursor visibility;
    7. **the screen update**: if the game is not paused, the current screen's update runs (in game: rule B21; menu: B6; loading: B15);
       if the game is paused, only the cameras are updated, and while in game the event `OnTickEvenPaused(0.0)` fires;
    8. voice and sound manager updates;
    9. the interface resize check, world-map image loading queue, async file transactions, the screenshot key
       (action `TAKE_SCREENSHOT`) is handled;
    10. **the draw**: the screen draws (in game: for each local player the world, then `OnPostRender` per player, then the text
        pass, then the interface: rule B22); if the render-event flag is on, `OnRenderTick` fires after the draw (rule B23);
    11. the frame is presented, the lighting thread is synchronised;
    12. **queued events run** (rule E6 of `spec/ui/events.md`), unless the screen is the loading screen and its loader thread is alive.
    "Paused" in step 7 is what the Lua global `isGamePaused()` returns: on a solo client, the speed control is at speed 0; for
    a multiplayer client, the server pause; the menu and loading screens are never paused. **Measured (oracle run s1-probes-20261108T041734Z-fdcc77):** at the first
    main menu no speed control exists yet: `getGameSpeed()` is 0 and `isGamePaused()` is false; a new speed control at speed 1 is
    created at every interface initialisation (loading exit, B16); in a started game `getGameSpeed()` is 1.
    Source: class E (main frame function). Oracle: the order of events inside a pass is measured in B21 and B22 (probe
    C_world_frame_order.lua, 300 frames).

B8. **The activation of mods** (steps 7 of B1 and, again, when a game is entered or left). `mods/default.txt` is a script-format text
    with `VERSION = 1`, a block `mods { mod = <id>, ... }` and a block `maps { map = <name>, ... }`; a missing file is an empty list;
    a version other than 1 is read as empty. An obsolete `mods/loaded.txt` (one id per line) is merged into the default list and
    deleted. Mod ids that are not installed and maps that do not exist are removed by the "check missing" step. The ordered list is
    the load order for Lua (B2), scripts, texture packs, tile definitions and translations. Active mods per game: the game's own
    list is stored with the save as `mods.txt` in the same format and written when a game is entered (solo only). Source: class E.

B9. **Mod folder changes while the menu is shown.** The main-menu update checks the mod folders for changed files; once a change was
    noticed and a short delay has passed the cached mod information is rebuilt and the event `OnModsModified` fires (no arguments).
    Source: class E; the delay is `source-only` (not read here). Not examined further.

### C. Starting a game

B10. **What Lua does to start a solo game** (engine calls, in order, for "new game", "load", "tutorial", "challenge" alike): set the
    game mode (`getWorld():setGameMode(...)`), name the world (`getWorld():setWorld(name)`), choose the map (`getWorld():setMap`), set
    sandbox options, create the player description (`getWorld():setLuaPlayerDesc`, spawn position setters), optionally
    `createWorld(name)` (creates the save folder `Saves/<mode>/<name>/`; `deleteSave` removes one) and then
    `GameWindow.doRenderEvent(false)` and `forceChangeState(LoadingQueueState.new())`. A load of an existing save skips `createWorld`.
    Lua-visible: names above; `getLatestSave()` returns the lines of `latestSave.ini` (line 1 world name or path, line 2 game mode)
    as a Lua array, an empty table if the file is missing. Source: class E for engine side; shipped Lua read only to see which calls
    it makes.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probes C_menu_boot_order.lua and C_world_boot_events.lua):** `getLatestSave()` returns an empty table before any
    game; after a solo start from the menu it returns two lines, the world name `2026-11-07_23-17-46` (date, underscore, time with
    dashes) and the game mode `Apocalypse`; `getWorld():getWorld()` is the same name; `getCore():getGameMode()` is `Sandbox` at the
    menu and `Apocalypse` in the game; one active player at index 0; speed 1, not paused.

B11. **`forceChangeState(screen)`** stores the screen as the next screen; at the next screen update (not paused) the current screen
    is exited and the new one entered, and no update of the old screen runs in that step (the next state's first update comes in the
    following update). Source: class E.

B12. **The queue screen** (`LoadingQueueState`). On entry the music state is set to loading; in a connected client a queue request
    is sent to the server. Solo: update returns `Continue` at once, so the screen is entered and left in consecutive updates. A
    connected client waits until the server says "go" (done) or a place in line arrives (the screen then draws the line number); the
    Escape key, joypad A, or a lost connection cancels: the client disconnects with reason "loading-queue-canceled", resets its flags,
    and the machine goes back to a new main menu. Continue leads to a new loading screen; cancel leads to the main menu.

B13. **The loading screen** (`GameLoadingState`); entry (all on the main thread, in order): the previous map images are reset;
    the "loaded as a client" flag is set; "ok to save on exit" is cleared; **the `media/lua/server` Lua files are run** (rule B2; the
    client then has the server's Lua as well); the scripts that need Lua are finished; framebuffers and shaders are made; a
    multiplayer client waits for its id and creates a throw-away world `clienttest<id>`; the world folder must exist (otherwise the
    process exits); the file `latestSave.ini` is written (solo, not tutorial) with two lines `<world>` and `<game mode>`; the
    chunk grid size is computed; the intro timer is reset; the sound manager is purged and the music state set to loading; **the
    event `OnPreMapLoad` fires on the main thread**; the screen decides "new game" when the save has no `map_ver.bin` (a multiplayer
    client always counts as "not new"); the interface manager is suspended; **a worker thread is started** that builds the world.
    For a "not new" game the screen starts with the progress animation and a quick tip; for a new game with the intro texts.

B14. **What the worker thread does, and the events that fire on it.** In order: waits until clothing items are loaded; creates the
    game clock, climate manager, the world, then initialises the world (this is where the map, zones, distribution tables, tile
    definitions, climate, radio, seasons, global mod data and so on are built; the events of this phase are listed in rule E12 of
    `spec/ui/events.md` in firing order); fires **`OnGameTimeLoaded`**; initialises the server-side and client-side global object
    systems (events `OnSGlobalObjectSystemInit`, `OnCGlobalObjectSystemInit`, in that order); initialises tutorial and quests; when
    the save is new or from an older world version the world is saved once (oracle: the client log has a start line and an end line of a world save between the global object system line and the asset wait line, for a multiplayer client's fresh world);
    chat is initialised; waits for texture/animation loading; initialises physics meshes; marks "player created" and "done"
    (log line `game loading took N seconds`; 7 s in the oracle run). **Events fired on this thread run immediately**
    (the thread is registered as the Lua owner thread while it works); events fired by the main thread meanwhile are queued and not run
    until the thread has ended (rule E6). If the thread raises an error, the screen shows the red text of the translation keys
    `UI_GameLoad_UnexpectedError1` and `...2` and the path of `console.txt`; the game does not start.

B15. **What the loading screen shows and when it ends.** Nothing here is a progress bar with a fraction: the engine shows (a) an
    animated walking figure (a sprinting one when the sandbox zombie speed is "sprinters", a door figure while a world conversion is
    running), 196 pixels wide, centred horizontally, drawn 30 pixels above the bottom of the screen, alpha 0.66, fading to 0 over
    200 ms once loading is done and the prompt has been shown; (b) for a new game, the text `UI_Loading` (with its dots removed) and
    an animated dot string (".", "..", "..." appearing at 20, 40, 60 and cleared at 80 ticks of the in-menu multiplier);
    (c) for a new game the three intro texts `UI_Intro1`, `UI_Intro2`, `UI_Intro3`, each fading in for 1 s, holding, fading out for 2 s, at
    the times 0 to 7 s, 7 to 15 s and 15 to 33 s of loading-screen time (hold ends at 5, 13 and 31 s); (d) for a not-new game a quick tip
    chosen at random from the translation keys beginning with `UI_quick_tip` (a joke tip from the keys beginning with
    `UI_quick_tip_joke` with probability 1 in 13), changed every 720 units of the in-menu multiplier; (e) a multiplayer client shows
    the loading status text and, on a Steam connection, a port warning. When the world is built and the player is created, and
    for a new game 33 seconds of loading-screen time have passed (or the tutorial is loading, or debug is on), the prompt `UI_ClickToSkip`
    (or `UI_PressAToStart` with a button icon when a joypad was activated) pulses between alpha 1 and 0.25. The screen ends when
    the prompt has been shown at least once, the world streamer and animation loading are idle, and the left mouse button (or joypad
    A) is pressed: then the UI sound `UIClickToStart` is played (rule U4 of `spec/ui/ui-sounds.md`) and the screen is left. A load
    error or a lost server shows the reason text in red and Escape quits the process (exit code 1).
    All timings `source-only`. "Click to continue" is therefore not available until the world is fully built.

B16. **Leaving the loading screen** (exit of the screen; main thread): the screen fades to black (a short fade, repeated draws with
    a 33 ms sleep per step); the interface manager is initialised (all elements cleared, a new speed control and, if
    a local player exists, clock, tooltip, debug console, moodle, progress bar elements created) and the event
    **`OnCreateUI` fires inside that initialisation when the UI list is created for a player**, then
    **`OnCreatePlayer(0, <player 0>)` fires**; the camera follows the player; music stops; the ambient sound manager is initialised;
    in a solo game the game's own mod list is written to the save as `mods.txt`; the sandbox options are written to the log;
    "ok to save on exit" is set. Order: the interface init (with `OnCreateUI`) is before `OnCreatePlayer`.
    **Measured order (oracle run s4-census-20261108T044208Z-104541, first firings of a new solo game, `evseq` rows):** `OnSpawnRegionsLoaded` (when the new-game screens start),
    then `OnPreMapLoad`, `OnClimateManagerInit`, `OnPreDistributionMerge`, `OnDistributionMerge`, `OnPostDistributionMerge`, `OnInitWorld`,
    `OnLoadedTileDefinitions`, `OnTemplateTextInit`, `OnInitRecordedMedia`, `OnLoadRadioScripts`, `OnInitGlobalModData`, `OnInitSeasons`
    (with many `OnWeatherPeriodStop`/`Start` pairs from the climate set-up), `OnLoadMapZones`, `preAddForageDefs`, `preAddSkillDefs`,
    `preAddCatDefs`, `preAddZoneDefs`, `preAddItemDefs`, `onAddForageDefs`, `OnLoadedMapZones`, `OnPostMapLoad`, `OnCreateLivingCharacter`,
    `LevelPerk` (8, the starting skills), `OnNewGame`, `OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`, `OnCGlobalObjectSystemInit`, `OnSave`,
    and then, after the loading screen ended, `OnCreateUI`, `OnRefreshInventoryWindowContainers` (5), `OnCreatePlayer`, followed by
    the chunk and square loading events. So **`OnCreateUI` comes before `OnCreatePlayer`**, and both come after `OnSave`.
    **Settled (oracle run s5-census-20261108T050335Z-be7a90, full recording of 1,255 runs, the square-load events skipped):** after `OnCreatePlayer` come `OnSpawnVehicleStart`,
    `OnSpawnVehicleEnd`, `OnContainerUpdate`, `OnAIStateChange`, `OnZombieCreate` (36 in two runs: the zombies of the start area are made
    here, on the main thread, before the game screen begins), `OnClimateTick`, then **`OnGameStart` and `OnLoad` back to back (in this order,
    nothing between them)**, then the first draw (`RenderOpaqueObjectsInWorld`), and then the per-frame events. The complete order of
    the client start is therefore: ... `OnSave` (loader thread), `OnCreateUI`, `OnCreatePlayer`, the start-area events, `OnGameStart`,
    `OnLoad`. (Check rules E12 and B17o of `check_C.py` pass.)
    Source: class E. Oracle (partial): in the client log the line `STATE: exit zombie.gameStates.GameLoadingState` is followed by the
    prints of the `OnCreatePlayer` listeners and then by `Game Mode: ...` and the sandbox option lines. The position of `OnCreateUI`
    relative to `OnCreatePlayer` is checked by the census order of first firings once a client census exists.

B17. **Entering the in-game screen** (main thread, in order): shaders and sky settings; the player's username updated; the player's
    inventory items scheduled for processing; the chunk map processes all queued squares (so `LoadGridsquare` has already fired for
    the squares near the player); music state `InGame` (or `Tutorial`); the climate manager is updated once; **`OnGameStart` fires,
    then `OnLoad` fires** (both without arguments); a client sends its player-connect and waits until it has an online id; the
    interface fades in over 0.35 (fade units) from black. The first in-game update then runs on the next pass of the loop.
    Source: class E.

### D. Playing

B18. **Keeping the game state in step with the interface.** `OnGameStart` is the Lua signal that all Lua-side game objects exist (the
    local player object, world and cell). Lua tables created at `OnMainMenuEnter` or `OnGameBoot` still exist (the VM is the same until
    rule B25).

B19. **Joining a server** (menu; outline only, multiplayer details are in `spec/protocol/` and not examined here). Lua builds the
    connection (`connectToServer` family of calls) and the network layer runs the login; on receipt of the connection details the
    main menu creates a helper screen that runs a small step machine in the menu's update: server workshop items, mod check, then
    receipt of the start location, server options (after which `getCore():ResetLua("client", "ConnectedToServer")` is executed:
    a full Lua reset, rule B25, with `OnGameBoot` and `OnMainMenuEnter` firing again and then `OnResetLua("ConnectedToServer")`),
    sandbox options, game time, erosion, global objects, berries and the world dictionary, at which `OnConnected` fires. Failures fire
    `OnConnectFailed(<message>)`. `OnConnectionStateChanged(<state text>[, <text>])` fires as the states change. Afterwards the flow
    continues like a solo start from the queue screen (B12) with the world name `<steamid>_<server name>_player` or `clienttest<id>`.

B20. **The frame cap and update rate.** The loop wakes as often as the thread yields. For a capped rate it adds the elapsed
    nanoseconds to an accumulator and runs a frame only when the accumulator has reached `1,000,000,000 / frameRate` ns (integer
    division), then keeps the remainder (`accumulator mod interval`); a frame that is late is not repeated (no catch-up). A larger
    gap therefore produces one frame, not several. Uncapped runs a frame on every pass. The rate is the option `frameRate` (24 to
    244, default 60; the Lua option screen offers a list of 14 entries mapped by `getCore():setFramerate(index)`: 1 = uncapped, 2 = 244,
    3 = 240, 4 = 165, 5 = 144, 6 = 120, 7 = 95, 8 = 90, 9 = 75, 10 = 60, 11 = 55, 12 = 45, 13 = 30, 14 = 24; index 1 also sets the cap
    to 60 for when uncapped is switched off). When the options file is read, an `uncappedFPS=true` is replaced by false and the cap
    by 60 (rule O4), so "uncapped" never survives a restart. **The game's update runs once per frame** (the client has no separate
    tick; see `docs/design/time-and-determinism.md`, measured: update rate = frame rate on the client). The accumulated frame
    time also feeds the frame-time multipliers used by gameplay rules. `getAverageFPS()` returns the smoothed frame rate, capped at the
    cap when the frame rate is capped. Source: class E; rates measured (`docs/design/time-and-determinism.md`, 2026-11-04).
    Vertical sync is a separate option (`vsync`, applied at once when set).

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_menu_frame_rate.lua):** 300 menu updates in 5,000 ms = 60.00 a second with the cap 60, uncapped false,
    vertical sync false, `getAverageFPS()` 59; the same 60.00 a second in game (300 frames in 5,000 ms, probe C_world_frame_order.lua).
    `uiRenderOffscreen` is on and `uiRenderFPS` 60, so the interface is drawn every frame at 60 frames a second (B22).

B21. **One in-game update** (the screen update of B7 step 7, not paused), in order: a counter of updates since the screen began
    increments (during the first 60, the visible-square recalculation flag of each player is raised); **`OnTickEvenPaused(<n>)` fires**
    with `n` = the number of completed in-game updates, as a Lua number (0 for the first); file watchers; if the player asked to leave
    (rule B24) the exit sequence runs instead; if the server connection was lost the disconnect screen is yielded to (rule B26);
    otherwise: when all players are dead the speed control is set to 1; the player chunk positions are updated; **the world updates**
    (the world update: the cell, every moving object, hence `OnPlayerUpdate`, `OnZombieUpdate`, `OnPlayerMove`, `EveryOneMinute` ...
    and other events from the update of the game clock: rule E13); entity manager, animals, radio; "stuff" (autosave bookkeeping,
    the game clock update, scripts update, world sound update, other managers); **`OnTick(<n>)` fires** with the same `n`
    as `OnTickEvenPaused` had in this update; the music director Lua function `SadisticMusicDirectorTick` is called; `n` increments.
    So within an update: `OnTickEvenPaused(n)` ... world updates and clock events ... `OnTick(n)`.
    While paused (speed 0) none of this runs; instead `OnTickEvenPaused(0.0)` fires once per frame (argument always 0.0) and nothing
    else of the world changes (sounds are paused with the speed change). Source: class E; oracle: C_world_frame_order.lua.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_world_frame_order.lua, 300 frames after the world started; oracle run s2-census-20261108T042048Z-233547, phase hud_idle, 6,088 ms):** in every
    pass the order is `OnTickEvenPaused(n)`, then the player's `OnPlayerUpdate(<player>)` and one `OnZombieUpdate(<zombie>)` per zombie
    in the order of the cell's object list (**corrected, oracle run s4-probes-20261108T044532Z-b38ed1:** the player is not first; with 33 zombies the player came 8th, with 7 zombies
    before and 26 after it in each of the 300 frames, 9,900 zombie calls; the first run had it first with six zombies), then `OnTick(n)`, then the draw part `OnPostRender`, `OnPreUIDraw`, `OnPostUIDraw`, `OnRenderTick`.
    `OnTickEvenPaused` and `OnTick` receive the same number `n` in one update, and `n` grows by exactly 1 per update (2312, 2313,
    2314 ... in the probe: the count is of updates since the game screen began and was 2,312 about 38 seconds after the start). Counts
    in the 300 frames: OnTick = OnTickEvenPaused = OnPlayerUpdate = OnPostRender = OnPreUIDraw = OnPostUIDraw = OnRenderTick = 300.
    Census hud_idle: OnTick 364, OnTickEvenPaused 364, OnPlayerUpdate 364, OnPostRender 364, UI draws 364, OnRenderTick 364 in
    6,088 ms (59.8 a second); `OnMouseMove` 364 (the mouse is over the window; one per frame while the pointer is inside).
    `RenderOpaqueObjectsInWorld` fires once per frame too (5,900 in the run; arguments four numbers and a square or nil).
    **Pause (probe C_world_pause.lua, `setGameSpeed(0)`):** in 60 frames while paused: `OnTick` 0, `OnPlayerUpdate` 0,
    `EveryOneMinute` 0, `OnTickEvenPaused` 60 with the argument 0 each time, interface draws 60, the clock did not move; after
    `setGameSpeed(1)`: `OnTick` 60 in 60 frames. The census pause menu phase (5,731 ms, game paused by the pause menu for part of it)
    shows OnTickEvenPaused 344 against OnTick 246 and OnPlayerUpdate 246: updates stop while paused and the paused frames only fire
    `OnTickEvenPaused`. **Game speeds:** `setGameSpeed(n)` for 2, 3, 4 sets `getGameSpeed()` to n but leaves the clock multiplier
    (`getGameTime():getTrueMultiplier()`) at 1 in all cases (probe: [2,2,1] [3,3,1] [4,4,1]); only the speed buttons of the interface
    set the multipliers 5, 20 and 40, so the Lua call alone does not fast-forward (corrects the first draft of the speed table; quirk Q214).

B22. **The draw order in game**, in one frame: per local player (up to 4 with split screen): the world is drawn, then (when the
    player is not asleep or the fade is not full) **`OnPostRender` fires** once per player; after all players, the offscreen buffer is
    composed; then for each player the text pass; then the interface: the interface manager draws with **`OnPreUIDraw` before** the
    elements and **`OnPostUIDraw` after** them; while a local player sleeps, `OnSleepingTick(<player index>, <hours>)` fires
    during the interface draw once per sleeping player. `OnPreUIDraw` and `OnPostUIDraw` are skipped on frames where the interface
    is not drawn: when the interface is rendered offscreen (option `uiRenderOffscreen`, default true) it is drawn only on frames where
    an accumulator, increased every frame by the thirty-per-second frame multiplier, has reached `30 / uiRenderFPS` (option
    `uiRenderFPS`, 10 to 120, default 60), then reduced modulo that value; and they are skipped while the interface manager is
    suspended. Source: class E.

    The draw order, the cap and the exact interleaving above hold for every frame of the probe, not only the first.

B23. **`OnRenderTick`** fires once per frame after the draw, but only while the render-event flag is on. The flag starts off and is
    set by Lua: `GameWindow.doRenderEvent(true)` is called by the main-menu setup and the terms dialog, and `doRenderEvent(false)`
    by every game start (rule B10). **Corrected after the oracle run:** it also fires in a game. The shipped Lua's `OnGameStart`
    handler builds the in-game pause menu with the main-menu setup, which switches the flag on again, so a started game has the flag
    on. Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_world_frame_order.lua; oracle run s2-census-20261108T042048Z-233547): OnRenderTick 300 of 300 frames in the world probe, 420 of 420 in
    the first census phase after the start, 8,681 in the whole census run (one per frame, menus, loading and game alike). Within a pass
    it fires last, after `OnPostUIDraw` (B22). The short window between the click that starts the game and `OnGameStart` (flag false)
    was not measured.

B24. **Leaving a game** (the user chooses "exit to menu" or "quit"). `getCore():exitToMenu()` and `getCore():quit()` (with a local
    player) set the "exiting" flag (the shipped Lua's pause menu and post-death screen call them). At the next in-game update: a connected client disconnects ("exiting");
    local players are saved to the player database; **the world is saved** (rule B27: `OnSave` fires inside); **`OnPostSave` fires**;
    the client database closes; the screen returns `Continue`. `getCore():quit()` without a local player (main menu) saves the options
    file and ends the process with exit code 0. `getCore():quitToDesktop()` sets the window close flag: the loop ends after the
    current pass and the exit sequence of rule B28 runs.

B25. **The exit of the in-game screen resets the Lua world.** After B24, the in-game screen's exit: the screen fades to black; the
    world, players, sounds and managers are torn down (dozens of singletons reset); **`Events` callbacks are all removed** and the
    event list cleared; the Lua virtual machine is discarded and a **new one is created** (all Lua globals are lost, the old
    environment is wiped); mods are re-activated from `mods/default.txt`; translations, scripts, models, fonts are reloaded; the Lua
    folders `shared` and `client` are run again (B2, not `server`); the global constants table is read; then **`OnGameBoot` fires**
    again. `OnMainMenuEnter` does not fire from this code; it fires when the new main menu screen is entered right after (rule B6),
    so the order observed in Lua after leaving a game is `OnGameBoot`, then `OnMainMenuEnter`. The same sequence in the other order
    (`OnGameBoot`, `OnMainMenuEnter`, then `OnResetLua(<reason>)`) is run by an explicit `getCore():ResetLua(mods, reason)`
    (B14b below). Source: class E; no probe can observe it from inside the old Lua world (the probe and the census are discarded
    with it), so the order is checked from the census file of a run that goes menu, game, menu (question QC-reset-order).

B26. **Connection lost in game.** The in-game update sees the "server disconnected" flag, yields to the disconnect screen (the
    in-game screen is kept below it): on entry all interface elements and all event callbacks are cleared and the Lua function
    the global Lua function whose name joins `ISServerDisconnectUI`, an underscore and `OnServerDisconnectUI` is called with the kick reason; the screen draws the world and the reason text
    (or "Connection to server lost" when empty); it returns `Remain` while updating the interface until Escape is pressed or the process
    exits; then the in-game screen is left and the machine goes to the main menu through B25.

B14b. **Explicit Lua reset** (`getCore():ResetLua(activeMods, reason)`, used when the activated mod set must change before a game, from
    the menu): the same teardown as B25 except the world (none exists), and then in order: `OnGameBoot`, `OnMainMenuEnter`,
    `OnResetLua(<reason string>)`. `getCore():DelayResetLua(mods, reason)` records the request and the menu's next update executes it
    (B6). Source: class E.

B27. **Saving.** A world is saved on exit (B24), at the end of a sleep that ends in a save, by the Lua globals `save(<bool>)` and
    `saveGame()`, by a dialog (modal "save and quit"), and, for a new or converted world, once during loading (B14). There is no
    periodic autosave. A save writes the map version and map name file, the sandbox settings file, world generation settings, the
    statistics and then fires **`OnSave`** (so Lua listeners run after those files exist and before the cell is written), writes a
    thumbnail, the map cell, animals, collisions, global objects, radio, global mod data, world map data, fish schools, entities,
    and vehicles (solo). A multiplayer client saves its map items and visited map only and fires `OnSave`. Nothing is saved
    when the "no save" flag is on or the game is the tutorial. Source: class E; file names are internal and not given here.

B28. **Exit of the process.** The loop stops when the window close flag is set or the render thread asks for closing. Then, on the
    main thread: a connected client stops the world streamer, disconnects ("exit"), stops the voice client; if "ok to save on exit" is
    set (a game is running) the world streamer is stopped, local players are saved, the world is saved (`OnSave` inside), **`OnPostSave`
    fires (if a cell exists)**, and background threads stop; the client disconnects again ("exit-saving", 500 ms sleep when a client);
    databases close; services shut down; logs are zipped. The options file is not written here (it is written when changed:
    rule O2).

B29. **First-run flags.** The first start writes `options.ini` immediately (B1 step 2); the terms screen shows the dialog when the
    option `termsOfServiceVersion` (default -1) differs from the constant in Lua (1 in this build); accepting writes the option
    (`getCore():setTermsOfServiceVersion(v)`, then `saveOptions()`); the survival guide flag, the welcome message flags and the tutorial
    flags are options of the same file (`showSurvivalGuide`, `showWelcomeMessage2`, `shownWelcomeMessageVersion`, `tutorialDone`,
    `showFirstTimeSneakTutorial`, ...).

## Measurements of the start and the loading screen (implementer, U6, 2026-11-12; oracle runs, no source read)

Written by the implementer of interface step U6 from three stock runs of `tools/oracle/ui_oracle.py` (not source): `u6-gamemodes` (probe `tests/oracle/ui/probes/U6_game_modes.lua`, menu), `u6-flow` (`--solo --loading-shots`, pictures of the loading screen at fixed seconds after the solo start, the cache folder's file list) and the earlier `lightning-novideo` and `s5-census` runs. Rules checked by the harness `ui_flow`.

B30. **The game modes** (`GameMode.<CONSTANT>`; measured 11 constants): `APOCALYPSE`, `OUTBREAK`, `RISING`, `EXTINCTION`, `SANDBOX`, `CHALLENGES`, `MULTIPLAYER`, `TUTORIAL`, `TWENTY_HEIGHT_MINUTES_LATER`, `WINTER_IS_COMING`, `TOP_OF_THE_WORLD`. A mode prints as its name (`Apocalypse`, `Outbreak`, `Rising`, `Extinction`, `Sandbox`, `Challenges`, `Multiplayer`, `Tutorial`, `28 Minutes Later`, `Winter is Coming`, `Top Of The World`); with the name `N` its title is the translation key `UI_NewGame_N`, its description `UI_NewGame_N_desc`, its thumbnail `media/ui/playstyleIcons/N.png` and its video `N.bik` (the keys are returned, the Lua translates them). `getCore():getGameMode()` and `getWorld():getGameMode()` are `Sandbox` at the menu.

B31. **The start writes** (stock, new solo game): `latestSave.ini` with two lines, the world's name (a date and time, `yyyy-MM-dd_HH-mm-ss`, made by the Lua from the wall clock: `getTimestamp()` is the wall clock in whole seconds since 1970) and the game mode; the folder `Saves/<mode>/<world name>/` with the world's files; `getLatestSave()` reads the two lines.

B32. **The new game's loading screen** (stock pictures at 1280 by 720, seconds after the mod's `loading` mark, which comes about 2 s before the screen): black; the intro text in the font `Intro`, centred on the middle row (rows 348 to 371), at full brightness (255) while it holds, the three texts of B15 c in turn; the loading text `UI_Loading` with its dots in the small font, rows 662 to 673 centred on the middle, at half brightness (127), shown while the world is built (about 7 s) and gone when it is ready; no walking figure on a new game. The screen after the world is ready shows only the intro text until 33 s have passed.

B33. **The title screen without the video** (`doVideoEffects` false, `lightning-novideo`): four pieces of `media/ui` (`Title.png`, `Title2.png`, `Title3.png`, `Title4.png`) in a 1920 by 1080 plane at (0, 0), (1024, 0), (0, 1024), (1024, 1024), each 1024 wide, scaled by the window's height over 1080; their lit twins `Title_lightning*.png`; the flash is described in `spec/audio/ui.md` UA6 and `QUESTIONS.md` `ui.boot.title.001`.

## Edge cases

- A Lua error in a boot-time file does not stop the boot (B2).
- A forced state change during the loading screen is not specified (Lua does not do it).
- `OnGameStart` and `OnLoad` always come as a pair in this order.
- In a multiplayer client's first menu, `OnConnected` may arrive before `OnCreatePlayer`.
- The loading screen's "click" is the left mouse button only (and joypad A); keyboard keys do not continue.

## Randomness

The quick tip choice (B15d) and the joke tip (1 in 13) are random; the animation of the lightning picture in the menu background is
random (a 1 in 150 chance per frame for the light-off flicker). Not compared.

## Lua-visible API

`forceChangeState`, `LoadingQueueState.new`, `GameWindow.doRenderEvent`, `MainScreenState.getInstance`, `TermsOfServiceState:fromLua0`,
`createWorld`, `deleteSave`, `getLatestSave`, `getWorld`, `getCore():ResetLua`, `getCore():DelayResetLua`, `getCore():exitToMenu`,
`getCore():quit`, `getCore():quitToDesktop`, `isIngameState`, `isGamePaused`, `getGameSpeed`, `setGameSpeed`, `getAverageFPS`,
`save`, `saveGame`, `getTimestamp`, `getTimestampMs`, `reloadLuaFile`, `initUISystem`, `getCore():setFramerate`,
`getPerformance():setFramerate`, `getPerformance():setFramerateUncapped`, `getPerformance():getFramerate`,
`getCore():isDefaultOptions`.

## Examined / not examined

Final status of the ledger rows of this spec (2026-11-08, after the series s1 to s5; `check_C.py`): 17 verified, 1 specified, 19
source-only. The order of `OnGameStart` and `OnLoad` (B16, B17) was settled by the full recording of the series s5; no rule of this spec
is contradicted any more.

Examined: the start sequence, the Lua loading order and its error handling, the list of screens, the logo, terms, menu, queue and
loading screens, the world-load event order, entering and leaving a game, the frame structure, the cap, pause, exit, the reset of
the Lua world.
Observed in the first oracle series (rules marked `verified`): B1 (start-up log order, 12 of 12 marker lines in order), B2 (the
`require ... failed` and `recursive require()` warnings), B6, B10 (latest save), B13 (loading log order, 8 of 8), B17, B20 (60.00 a
second in menu and game), B21 and B22 (order and counts per pass), B23 (corrected), the pause rule and the speed finding.
Still `source-only`, with the reason: B3 (the screen list and the loop index: only the two `STATE: exit` log lines of the logo and
terms screens were seen; the harness skips the intro with scripted input), B4 and B5 timings and constants (no probe can time the
logo; the terms dialog needs the first-run option), B8, B9, B11, B12, B15 (loading-screen layout, intro texts, quick tips: pictures
and fades, no probe), B16 internal order of `OnCreateUI` against `OnCreatePlayer` (the census sums per phase and gives no order
inside a phase; the console log shows only the print of the `OnCreatePlayer` listeners), B14 thread rule, B19, B24 to B28 (exit,
Lua reset, save and shutdown: a probe is lost with the Lua world it runs in; needs a file written from the new world, question
QC-reset-order), B26 (disconnect screen), B29. Not examined: the drawing code of the screens; the multiplayer step machine in detail (workshop download states, mod checks);
the disconnect screen beyond B26; debug screens (the engine has seven debug editor screens reached only with `-debug`); the exact
set of singletons reset in B25 (only their Lua-visible effect is specified); `reloadLuaFile` hot reload semantics (events
registered by a re-run file replace the old closures); behaviour when the render thread fails; the game's crash handler.

## Quirks

- The OnTickEvenPaused argument is the tick counter while the game runs and 0.0 while it is paused.
- `getOptionReloadDifficulty` always returns 2 whatever the option holds (see options spec).
- After returning to the menu the Lua environment is brand new: Lua values stored in globals are gone; values stored in the
  engine (options, cache files) remain.

## Harness

Scenario `ui_boot` (a client run to the main menu, a solo world, an exit and a second menu) with the probes
`tests/oracle/ui/probes/C_menu_boot_order.lua`, `C_menu_frame_events.lua`, `C_world_frame_order.lua`, `C_world_boot_events.lua`,
`C_world_pause.lua`, `C_menu_frame_rate.lua`. Compare script: `tests/oracle/ui/check_C.py <probe run> [--census <census run>]`
(prints PASS, FAIL or NOT-OBSERVED per rule id; the run of 2026-11-08 gave 58 PASS, 0 FAIL, 6 NOT-OBSERVED after the corrections
in this spec).
