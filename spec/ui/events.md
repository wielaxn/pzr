# Events: the `Events` table, dispatch rules, and every engine event

Ledger ids: ui.events.dispatch.001 to .014 (rules), ui.events.<name>.001 (one row per event, see `.local/ui-work/ledger-C.tsv`)
Tier: exact for names, argument kinds and ordering; statistical for how often per-frame events fire
Pinned build: 42.22 (research-lock.json)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/events.md" (fragment in `.local/ui-work/provenance-C.md`)
Status: checked by `tests/oracle/ui/check_C.py` against the oracle run s1-probes-20261108T041734Z-fdcc77 (probes) and the oracle run s2-census-20261108T042048Z-233547
(call census with the event counters). Rules marked "Measured" carry numbers from those runs. Names, the server-side start order and
the count 267 on the dedicated server are older oracle facts (`.local/lua-api/surface.txt`,
`spec/lua-api/surface.md`). What the two runs did not reach (events with no occasion in the runs, queued firing, reset) is still read
from the original's sources only and stays `source-only` in the ledger.

## Behaviour

Lua listens to the engine through the global table `Events`. Each engine event is a table `Events.<Name>` with two functions,
`Add(fn)` and `Remove(fn)`. The engine fires an event by name with up to eight arguments; every Lua function that was added is
called with those arguments, in the order of adding. Lua can also create its own events (`LuaEventManager.AddEvent(name)`) and fire
any event (`triggerEvent(name, ...)`). An event fired from the thread that runs Lua runs its listeners at once, nested; an event
fired from another thread waits in a queue that is run at the end of a frame.

## Inputs

The engine's firing points (the table below), the calls of Lua to `Events.<Name>.Add/Remove`, `triggerEvent`,
`LuaEventManager.*`, the thread that fires.

## Outputs

Calls of the listeners with the argument values given; log lines for listener errors; the growth of the `Events` table.

## Rules

E1. **Creation.** When the Lua virtual machine is created (start-up, and again for every Lua reset, rule B25 of `boot-and-flow.md`)
    the engine creates the global `Events` and, inside it, one table per engine event name: **263 names** in this build, before any
    Lua file runs. The server's list in `spec/lua-api/surface.md` has 267 because four more are added by the server Lua folder
    (`OnForageRequestZone`, `OnForageSpot`, `OnUseVehicle`, `OnVehicleHorn`). The shared and client Lua folders add up to 12 more:
    `OnExitVehicle`, `OnSwitchVehicleSeat`, `OnForagePool`, `OnDesignationZoneUpdatedNetwork`, `OnSteamFriendStatusChanged`,
    `OnSteamWorkshopItemCreated`, `OnSteamWorkshopItemNotCreated`, `OnSteamWorkshopItemUpdated`, `OnSteamWorkshopItemNotUpdated`,
    `onToggleSearchMode`, `onEnableSearchMode`, `onDisableSearchMode`. **Measured and corrected (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_menu_event_names.lua; the
    census installed its counters on 270 events):** at the main menu `Events` holds **270 names** = 263 + 7. The 7 added by the
    shared and client Lua at start-up are `OnExitVehicle`, `OnSwitchVehicleSeat`, `OnForagePool`,
    `OnDesignationZoneUpdatedNetwork`, `onToggleSearchMode`, `onEnableSearchMode`, `onDisableSearchMode`. The other five (`OnSteamFriendStatusChanged` and the four `OnSteamWorkshopItem...`
    names) are **not** there at the menu: the screens that add them are built later (`Events.OnSteamWorkshopItemCreated` is nil at the
    menu). In a started solo game the table holds **272 names**: `OnUseVehicle` and `OnVehicleHorn` are added when the server Lua folder runs,
    and `OnForageRequestZone` and `OnForageSpot` are **not** added in a client (they exist on the dedicated server only). Names created by
    firing an unknown name (rule E3) come on top; the 4 test events of the probes made the raw counts 274 and 276. The names are case-sensitive; `onUpdateIcon`, `onFillSearchIconContextMenu`, `onLoadModDataFromServer`,
    `onItemFall`, `onAddForageDefs`, `preAdd*Defs` start with a lower-case letter. Source: class E; the server count is an oracle
    fact. Probe: C_menu_event_names.lua (counts `pairs(Events)` at the menu).

E2. **Event table shape.** `Events.<Name>` is a plain Lua table with exactly the keys `Add` and `Remove`, both host functions (not
    Lua closures). `Add` and `Remove` return nothing. Both accept the listener as their first argument and ignore the rest.
    Source: class E. Oracle: the census wraps `ev.Add` and uses it, so `Add` exists as a function (`tests/oracle/ui/census_menu.lua`).

E3. **Creating events from Lua.** `LuaEventManager.AddEvent(name)` makes `Events.<name>` if it does not exist, and returns the
    event; calling it for an existing name changes nothing (listeners stay). Firing an unknown name creates the event too (the
    engine logs `LuaEventManager: adding unknown event "<name>"` at the Lua debug level and checks whether it has listeners; a new
    event has none, so nothing runs). Listeners can therefore only be added to such an event after it exists: `Events.<unknown>` is
    `nil` and indexing it raises a Lua error in the file that did it. The shipped Lua relies on this: for example the client Lua
    calls `LuaEventManager.AddEvent("OnExitVehicle")` before `Events.OnExitVehicle.Add(...)`. `LuaEventManager` also exposes
    `Reset`, `ResetCallbacks`, `RunQueuedEvents`, `triggerEvent` (1 to 8 arguments after the name), `triggerEventGarbage`,
    `triggerEventUnique` (same as `triggerEvent`), `getEvents`, `setEvents`, `register`, `reroute`, `clear` (does nothing),
    `OnTickCallbacks`. Source: class E.


E4. **`Add(fn)`.** Appends `fn` to the end of the event's listener list **only if it is a Lua function**; any other value (nil, a
    table, a number, a host function) is silently ignored, no error, no log. The same function can be in the list several times
    and is then called several times per firing. The shipped Lua is loaded first and the mods after it (B2), so shipped listeners
    run before mod listeners of the same event, and within a file in the order of the `Add` calls.
    A listener added while the event is being dispatched is appended and **is called in the same dispatch** (the loop re-reads the
    list length). Source: class E. Probe: C_event_dispatch.lua.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_event_dispatch.lua):** `Events.PzrC_test` has exactly the keys `Add` and `Remove`, both functions; after
    `AddEvent` of an existing name the listeners stay; with the order A, B, A, C a firing calls A, B, A, C; after `Remove(A)` it calls B,
    A, C (the first A went); `Add(nil)`, `Add({})`, `Add(5)`, `Add("x")` and `Add(print)` raise nothing and add nothing; a listener that
    removes itself and adds N during dispatch gives `adder`, A, N in one pass.

E5. **`Remove(fn)`.** Removes the first occurrence of `fn` (identity of the function value) from the list; if there is none, nothing (quirk Q200)
    happens, no error. Removing during dispatch: when a listener removes itself, the next listener still runs (the loop steps back one
    index); when a listener removes an **earlier** listener, the listener right after the current one is skipped in this dispatch (the
    positions shifted but the loop only steps back when the *current* listener vanished); when it removes a later listener, that one
    is not called. Source: class E (loop reading); quirk: no registry row yet (see questions). Probe: C_event_dispatch.lua.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77):** remove-self with listeners S, A, B calls S, A, B (the next listener is not skipped); remove-earlier with
    F, R, A, B (R removes F) calls F, R, B in the first pass, **A skipped**, and R, A, B in the second pass. The quirk of this rule is
    therefore real (quirk Q200 in `docs/parity/fixes.md`).

E6. **Immediate and queued firing.** An engine firing on the thread that currently owns the Lua state runs all listeners before it
    returns (nested if inside a listener). A firing from any other thread (network, file loading, the main thread while the loader
    thread owns Lua, see B14) is not run: if the event has at least one listener at that moment, the call stores the event and its
    arguments (up to 8) in a queue; at the end of every frame (B7 step 12) the whole queue is run in first-in-first-out order,
    events queued while it runs are appended and run in the same pass; the queue is **not** run in a frame where the screen is the
    loading screen and its loader thread is alive. Events with no listener at firing time are dropped (also in the queued case).
    Source: class E. Oracle: none (needs a thread-spawning situation; the loading screen is the common case, see C_world_boot_events).

E7. **Listener errors.** Each listener is called in protected mode. A Lua error or a host exception inside a listener is logged
    (message with file and line, the Lua stack, and the host stack when there is one; one error line per failed call); the
    remaining listeners of the same firing still run and the firing returns normally to the engine; the failing listener stays in
    the list and runs again the next time. Returned values are ignored. With the debug option "slow Lua events" a listener that took more
    than 250 ms is logged as `SLOW Lua event callback`. Source: class E. Probe: C_event_error_listener.lua (raises a controlled error;
    the coordinator must mark that run as expected-error).

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_event_error_listener.lua, two firings):** the listeners g1, bad, g2 all ran in both firings (g2 after the
    failing one), `triggerEvent` returned normally (a `pcall` around it returned true), the failing listener ran again on the second
    firing, and `client.log` holds two `Lua(Vanilla).bad> Exception thrown` entries (one per call) with the message, the Kahlua
    stack of `error`, the Lua stack and the host stack of the main loop.

E8. **Arguments.** All listeners of one firing receive the same argument values (tables and objects are shared, so a table changed by
    one listener is seen changed by the next). Numbers reach Lua as Lua numbers (the engine passes both integer and fractional
    values as doubles: `OnTick(0)` is the number 0). Booleans are booleans, strings strings, engine objects userdata of the engine
    classes, `nil` is passed as nil. Fewer arguments than the listener declares are nil. Source: class E.

E9. **Global `triggerEvent`.** `triggerEvent(name [, a, b, c, d])` from Lua fires an event with 0 to 4 arguments, in the calling
    thread, exactly like an engine firing (so listeners run at once). `LuaEventManager.triggerEvent` takes up to 8 arguments.
    The event name is created when unknown (E3). Source: class E; shipped Lua calls `triggerEvent` with about 37 different event names.

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_event_dispatch.lua):** argument kinds `7, true, "s", {1}` arrive as number, boolean, string, table; the
    fifth argument of a four-argument firing is nil; two listeners on one firing see the same table (`t.x = 1` set by the first
    is read as 1 by the second). **Global `triggerEvent`** with 0, 1, 2, 3, 4 arguments gave listener argument counts 0, 1, 2, 3, 4;
    `LuaEventManager.triggerEvent` with 0 to 8 arguments gave 0 to 8 (no error for 0, so 0 to 8, not 1 to 8). Probe
    C_event_trigger_overload.lua: five arguments after the name raise a Lua error whose text starts `No implementation found for
    function: triggerEvent(class java.lang.String <name>, class java.lang.Double 1.0, ...` (the argument types are listed) and 4
    arguments reach the listener as 4. A first firing of an unknown name logs `LuaEventManager: adding unknown event "<name>"`
    and `Events.<name>` exists afterwards (nil before).

E10. **Reset.** On a Lua reset or leaving a game (B25) every listener is removed and the event maps are emptied (`Reset`), then
    recreated with the VM. The disconnect screen (B26) and a failed loading screen remove all listeners but keep the events
    (`ResetCallbacks`). Lua code that must survive a reset has to add its listeners again in the new Lua world.

E11. **Hot reload.** A file re-run by `reloadLuaFile(name)` runs with a flag that turns `Events.<Name>.Add` and `.Remove` into
    no-ops and replaces, in place, every existing listener whose function has the same name and the same file as a function
    defined by the file; global tables assigned in the file are updated. Debug feature; not examined further.

E12. **The events of world loading, in order** (loader thread, rule B14; the server order is an oracle fact from
    `.local/lua-api/surface.txt` `fired` rows): `OnPreMapLoad` (main thread, before the thread starts), then
    `OnPreDistributionMerge`, `OnDistributionMerge`, `OnPostDistributionMerge`, `OnInitWorld`, `OnLoadedTileDefinitions(<sprite
    manager>)`, `OnTemplateTextInit`, `OnInitRecordedMedia`, `OnLoadRadioScripts`, `OnInitGlobalModData`, `OnInitSeasons`,
    `OnLoadMapZones`, `preAddForageDefs`, `preAddSkillDefs`, `preAddCatDefs`, `preAddZoneDefs`, `preAddItemDefs`, `onAddForageDefs`,
    `OnLoadedMapZones`, `OnPostMapLoad(<cell>, x, y)`, `OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`, `OnCGlobalObjectSystemInit`;
    and, for a new game, `OnNewGame(<player>, <square>)` while the world is created; `OnSpawnRegionsLoaded(<regions>)` when the spawn
    regions are built (before `OnClimateManagerInit` in the server list). Server list (oracle, 25 rows): `OnGameBoot`,
    `OnSpawnRegionsLoaded`, `OnClimateManagerInit`, `OnPreDistributionMerge`, `OnDistributionMerge`, `OnPostDistributionMerge`,
    `OnInitWorld`, `OnLoadedTileDefinitions`, `OnTemplateTextInit`, `OnInitRecordedMedia`, `OnLoadRadioScripts`, `OnInitGlobalModData`,
    `OnInitSeasons`, `OnLoadMapZones`, `preAddForageDefs`, `preAddSkillDefs`, `preAddCatDefs`, `preAddZoneDefs`, `preAddItemDefs`,
    `onAddForageDefs`, `OnLoadedMapZones`, `OnPostMapLoad`, `OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`, `OnServerStarted`.
    **Measured client order (oracle run s4-census-20261108T044208Z-104541, new solo game; check rule E12):** the list above holds for the client with these additions and
    changes: `OnSpawnRegionsLoaded` comes earlier (when the new-game screens begin, before loading), `OnPreMapLoad` is the first event of loading,
    `OnClimateManagerInit` comes right after it and before the distribution events, `OnInitSeasons` is followed by the weather period events,
    and after `OnPostMapLoad` come `OnCreateLivingCharacter`, `LevelPerk`, `OnNewGame`, `OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`,
    `OnCGlobalObjectSystemInit`, `OnSave`, then on the main thread `OnCreateUI` and `OnCreatePlayer`. `OnGameStart` and `OnLoad` follow after the start-area events
    (`OnSpawnVehicleStart/End`, `OnContainerUpdate`, `OnAIStateChange`, 36 `OnZombieCreate`, `OnClimateTick`) and are adjacent
    (oracle run s5-census-20261108T050335Z-be7a90, check rules E12 and B17o).

E13. **The game clock events.** `EveryOneMinute`, `EveryTenMinutes`, `EveryHours`, `EveryDays` fire from inside the game clock's update
    (once per in-game update, never while the game is paused, rule B21), not from a timer. Per update the engine compares the new
    time with the old: `EveryDays` fires when the time of day passes 24:00 (the day counter has been advanced, so `getGameTime():getDay()`
    already shows the new day); `EveryHours` when the hour number differs from the one at the start of the update;
    `EveryTenMinutes` when the tens-of-minutes digit differs from the stored one; `EveryOneMinute` when the minute stamp (whole world
    age hours times 60 plus minutes of the hour) differs from the stored one. **When several apply in one update they fire in the
    order `EveryDays`, `EveryHours`, `EveryTenMinutes`, `EveryOneMinute`.** Each fires at most once per update: when the game speed
    makes the clock pass several minutes in one update the missed events are not fired (no catch-up). No arguments. Source:
    class E; probe: C_world_clock_events.lua (sets the time of day to cross 10:00).

    **Measured (oracle run s1-probes-20261108T041734Z-fdcc77, probe C_event_dispatch / clock probe; oracle run s2-census-20261108T042048Z-233547, phases hud_idle, pause_menu, world_boot):** `EveryDays`, `EveryHours`,
    `EveryTenMinutes`, `EveryOneMinute` take no arguments. Crossing 10:10 at speed 1 fired `EveryTenMinutes`, `EveryOneMinute`
    in the same update (hour unchanged: no `EveryHours`). Crossing midnight (the time moved from 23:59 to 0:00) fired in one update, in
    this order: `EveryDays`, `EveryHours`, `EveryTenMinutes`, `EveryOneMinute`; when `EveryDays` ran the day counter already showed the
    new day (8 then 9) and the hour and minute 0 and 0. (quirk Q213 below.) **Setting the time of day from Lua** (`getGameTime():setTimeOfDay(t)`) fires
    `EveryTenMinutes` and `EveryOneMinute` at the next update and **no `EveryHours`** even when the hour changed (10:10 to 23:59 gave
    the two events only), before the first `OnTick` after the call. Not observed: crossing an exact hour at speed 1 (the first
    probe start was 3.7 s too far away; fixed in the probe) and the "no catch-up at high speed" claim (the Lua call that changes
    the game speed does not change the clock multiplier, see B21; the probe now sets the multiplier directly). Rates in play: the census saw
    `EveryOneMinute` 8 and `EveryTenMinutes` 1 in 4 minutes of game at the default day length.

    **Measured (oracle run s4-probes-20261108T044532Z-b38ed1, probe C_world_clock_events.lua, rerun with the fixed start):** crossing 10:00 at speed 1 fired `EveryHours`,
    `EveryTenMinutes`, `EveryOneMinute` in one update, in this order, with the hour 10, minute 0 (the hour event fires first of the three).
    With `getGameTime():setMultiplier(1000)` for 60 updates (267 game minutes, 4.4 minutes per update): `EveryOneMinute` fired 60 times (once
    per update), `EveryTenMinutes` 26 times and `EveryHours` 4 times: **no catch-up**; the multiplier set from Lua is the way to change
    the clock rate (not `setGameSpeed`, quirk Q214).
E14. **Events that are defined but never fired.** The engine registers 33 names that nothing in the engine or in the shipped Lua
    fires in this build (rows with side `-` in the table, plus `OnVehicleHorn` whose event only the server Lua creates: for example `OnRenderUpdate`, `OnPreGameStart`, `OnRainStart`,
    `OnPostFloorSquareDraw`, `OnAIStateEnter`). Mods may fire them. Source: class E and a text search of the shipped Lua. Some
    other names are fired only by shipped Lua (`OnDusk`, `OnDawn`, `OnChangeWeather`, the menu-fill events, `OnSpawnRegionsLoaded`,
    `preAdd*Defs`, `onAddForageDefs`, `OnChallengeQuery`, `OnRefreshInventoryWindowContainers`); they are listed with the
    shipped Lua as the source.

E15. **Event firing sites that the client does not reach.** `OnServerStarted`, `OnClientCommand` (server side) and the packet
    handlers only run with a server or a multiplayer connection; in a solo game an in-process server and client exchange the
    commands (`OnClientCommand`/`OnServerCommand` fire in the same process, from the per-frame queue processing of B7 step 1).

### Reading the table

Side: `C` the call site is on the client path (the window client, a solo game, or a client of a server); `B` the call site is in code
used by both the client and the dedicated server; `S` the dedicated server only; `-` never fired. The side is by call site and is
`source-only`. "Arguments" lists the kinds in order: number (Lua number), string, boolean, object (an engine object), table (a Lua
table), none. "When" is the firing condition. "How often" is per frame (`F`), per in-game update (`U`), per occurrence (`on demand`),
or once per game start/boot/load.

## Table of events

| Event | Area | Side | Arguments | When it fires | How often |
|---|---|---|---|---|---|
| `OnGameBoot` | boot and flow | B | none | after the Lua files and textures are loaded at start-up; again after each Lua reset and after leaving a game (B1, B25) | once per boot or reset |
| `OnLoadSoundBanks` | boot and flow | C | none | after the shared and client Lua folders were run at start-up, before OnGameBoot | once per start-up |
| `OnMainMenuEnter` | boot and flow | C | none | every time the main menu screen is entered (start-up, return from a game, explicit Lua reset) | once per entry |
| `OnResetLua` | boot and flow | C | string reason | at the end of an explicit Lua reset, after OnGameBoot and OnMainMenuEnter (B14b) | on demand |
| `OnGameStateEnter` | boot and flow | C | object (the terms screen) | entry of the terms screen; no other screen fires it | once per start-up |
| `OnFETick` | boot and flow | C | number (always 0.0) | each update of the main menu screen | once per frame while the menu is current |
| `OnRenderTick` | boot and flow | C | none | once per frame after the draw, while the render-event flag is on; the flag is on in menus and, after the in-game menu is built at game start, in game (B23) | per frame |
| `OnRenderUpdate` | boot and flow | - | (none) | never fired by the engine or the shipped Lua in this build | never |
| `OnPreGameStart` | boot and flow | - | (none) | never fired in this build | never |
| `OnPreMapLoad` | loading | C | none | loading screen entry, after the server Lua folder ran, before the loader thread starts (B13) | once per game load |
| `OnPreDistributionMerge` | loading | B | none | world init: before the loot/distribution tables merge | once per world load |
| `OnDistributionMerge` | loading | B | none | world init: merge step | once per world load |
| `OnPostDistributionMerge` | loading | B | none | world init: after the merge step | once per world load |
| `OnInitWorld` | loading | B | none | world init, after the distribution events | once per world load |
| `OnLoadedTileDefinitions` | loading | B | object (sprite manager) | after tile definitions (including mods') are read | once per world load |
| `OnTemplateTextInit` | loading | B | none | when the text template tables are built (world init) | once per world load |
| `OnInitRecordedMedia` | loading | B | object (recorded media) | radio/recorded media tables built | once per world load |
| `OnLoadRadioScripts` | loading | B | object (radio script manager), boolean (world is new) | radio scripts loaded | once per world load |
| `OnInitGlobalModData` | loading | B | boolean (world is new) | global mod data created | once per world load |
| `OnInitSeasons` | loading | B | object (season) | erosion/season init | once per world load |
| `OnClimateManagerInit` | loading | B | object (climate manager) | climate manager created | once per world load |
| `OnLoadMapZones` | loading | B | none | before the map zone files are read | once per world load |
| `OnLoadedMapZones` | loading | B | none | after the zones are read and processed | once per world load |
| `preAddForageDefs` | loading | B | table | fired by shipped Lua during OnLoadMapZones handling | once per world load |
| `preAddSkillDefs` | loading | B | table | fired by shipped Lua during OnLoadMapZones handling | once per world load |
| `preAddCatDefs` | loading | B | table | fired by shipped Lua during OnLoadMapZones handling | once per world load |
| `preAddZoneDefs` | loading | B | table | fired by shipped Lua during OnLoadMapZones handling | once per world load |
| `preAddItemDefs` | loading | B | table | fired by shipped Lua during OnLoadMapZones handling | once per world load |
| `onAddForageDefs` | loading | B | table | fired by shipped Lua after the preAdd events | once per world load |
| `OnPostMapLoad` | loading | B | object (cell), number cell x, number cell y | after a map cell was loaded (the first at world init; also later when cells load) | per cell load |
| `OnGameTimeLoaded` | loading | B | none | after the world was initialised, before the global object systems | once per world load |
| `OnSGlobalObjectSystemInit` | loading | B | none | server-side global object systems initialised | once per world load |
| `OnCGlobalObjectSystemInit` | loading | B | none | client-side global object systems initialised | once per world load |
| `OnSpawnRegionsLoaded` | loading | B | table (regions) | fired by shipped Lua when the spawn region list was built (the client: once when the new-game screens begin and once during loading) | twice per new game on the client; once on the server |
| `OnServerStarted` | loading | S | none | dedicated server after its start-up | once per server start |
| `OnCreateUI` | flow | C | none | during the interface manager initialisation when a local player exists (B16) | once per game start (and per UI re-init) |
| `OnCreatePlayer` | player | C | number player index, object player | after the loading screen ends (index 0); for each later added local co-op player | once per player |
| `OnNewGame` | player | C | object player, object square or nil | a new character was created (new game, new co-op player) | once per new character |
| `OnGameStart` | flow | C | none | entering the in-game screen, before OnLoad | once per game start |
| `OnLoad` | flow | C | none | entering the in-game screen, right after OnGameStart | once per game start |
| `OnTick` | tick | B | number tick count | every in-game update (not while paused), after the world update | once per update |
| `OnTickEvenPaused` | tick | B | number (tick count; 0.0 while paused) | start of every in-game update; once per frame with 0.0 when paused | once per frame |
| `OnSleepingTick` | tick | C | number player index, number hour of day | during the interface draw for each sleeping local player | per frame while a player sleeps |
| `OnPlayerUpdate` | tick | C | object player | during the player update, once per player per update | once per update per player |
| `OnPlayerMove` | tick | C | object player | player moved (not on the dedicated server) | per update while moving |
| `OnZombieUpdate` | tick | B | object zombie | during each zombie update | once per update per zombie |
| `OnZombieCreate` | tick | B | object zombie | a zombie object was created | on demand |
| `OnZombieDead` | combat | B | object zombie | a zombie died | on demand |
| `OnPlayerDeath` | combat | C | object player | a local player died | on demand |
| `OnCharacterDeath` | combat | B | object character | any character died (including animals) | on demand |
| `OnCreateLivingCharacter` | player | B | object character, object descriptor | a character object was created (5 calls in the census run: the menu preview survivors, then the player and zombies) | on demand |
| `OnCreateSurvivor` | player | B | object survivor | a survivor (NPC) object created; the main menu creates one at boot for the character preview | once at boot |
| `OnPlayerGetDamage` | combat | C | object character, string cause, number amount | damage applied to the player | on demand |
| `OnPlayerAttackFinished` | combat | C | object player, object weapon | end of an attack swing | on demand |
| `OnHitZombie` | combat | C | object zombie, object attacker, object body part, object weapon | zombie hit | on demand |
| `OnWeaponHitCharacter` | combat | C | object attacker, object target, object weapon, number damage | weapon hit a character | on demand |
| `OnWeaponHitThumpable` | combat | C | object attacker, object weapon, object thumpable | weapon hit a door/window/barricade etc | on demand |
| `OnWeaponHitTree` | combat | C | object attacker, object weapon | weapon hit a tree (also fired by shipped Lua) | on demand |
| `OnWeaponHitXp` | combat | C | object attacker, object weapon, object target, number damage, number 1 | experience from a hit | on demand |
| `OnWeaponSwing` | combat | C | object player, object weapon | swing started | on demand |
| `OnWeaponSwingHitPoint` | combat | C | object player, object weapon | swing reached its hit point | on demand |
| `OnBeingHitByZombie` | combat | - | (none) | never fired in this build | never |
| `OnThrowableExplode` | combat | B | object trap, object square | a thrown trap exploded | on demand |
| `OnAIStateChange` | ai | B | object owner, object new state, object previous state | state machine of a character changed state | on demand |
| `OnAIStateEnter` | ai | - | (none) | never fired in this build | never |
| `OnAIStateExecute` | ai | - | (none) | never fired in this build | never |
| `OnAIStateExit` | ai | - | (none) | never fired in this build | never |
| `OnCharacterCollide` | ai | B | object character, object other | two moving objects collided | on demand |
| `OnObjectCollide` | ai | B | object character, object other | a character collided with an object | on demand |
| `OnCharacterMeet` | ai | - | (none) | never fired in this build | never |
| `OnNPCSurvivorUpdate` | ai | - | (none) | never fired in this build | never |
| `OnTriggerNPCEvent` | ai | B | string type, object data, object definition | meta cell trigger | on demand |
| `OnMultiTriggerNPCEvent` | ai | B | string type, object data, object definition | meta cell trigger | on demand |
| `OnNewSurvivorGroup` | ai | - | (none) | never fired in this build | never |
| `OnCharacterCreateStats` | player | - | (none) | never fired in this build | never |
| `LevelPerk` | skills | B | object character, object perk, number level, boolean increase | a perk level changed | on demand |
| `LogLevelPerk` | skills | B | object character, object perk, number level, boolean | log of a perk level change | on demand |
| `AddXP` | skills | B | object character, object perk, number amount | experience added | on demand |
| `OnEquipPrimary` | inventory | B | object character, object item | primary hand item changed | on demand |
| `OnEquipSecondary` | inventory | B | object character, object item | secondary hand item changed | on demand |
| `OnClothingUpdated` | inventory | B | object character | worn clothing changed (also fired by shipped Lua) | on demand |
| `OnContainerUpdate` | inventory | B | none, or one object (a dead body, a container owner; varies) | a container's contents changed (fired in many places, also by shipped Lua) | on demand |
| `OnFillContainer` | inventory | B | string room or kind, string container type, object container | a container was filled with loot | per container fill |
| `OnMakeItem` | inventory | - | (none) | never fired in this build | never |
| `OnRefreshInventoryWindowContainers` | inventory | C | table inventory page, string stage | fired by shipped Lua while the inventory window rebuilds its container list (stages begin, beforeFloor, buttonsAdded, end) | on demand |
| `OnDynamicMovableRecipe` | inventory | C | object sprite, object recipe, object item, object character | moveable recipe lookup | on demand |
| `SetDragItem` | inventory | C | object item, number player | an item drag started in the world cell | on demand |
| `OnItemFound` | foraging | C | object player, string item type, number amount or distance | foraging result | on demand |
| `onItemFall` | inventory | B | object item | a dropped hand item falls | on demand |
| `OnProcessTransaction` | inventory | C | string kind, object player, object item, number source id, number destination id, table or nil | moveable transaction processed | on demand |
| `OnProcessAction` | inventory | C | string kind, object player, table arguments | build action processed | on demand |
| `OnMechanicActionDone` | vehicle | B | object character, boolean success | vehicle repair action finished | on demand |
| `OnEnterVehicle` | vehicle | B | object character | a character got into a vehicle (also fired by shipped Lua) | on demand |
| `OnExitVehicle` | vehicle | B | object character | left a vehicle (added by Lua; fired by Java and shipped Lua) | on demand |
| `OnSwitchVehicleSeat` | vehicle | C | object character | seat switched (added and fired by shipped Lua) | on demand |
| `OnUseVehicle` | vehicle | B | object player, object vehicle | a player used a vehicle (event added by shipped Lua) | on demand |
| `OnVehicleHorn` | vehicle | B | none (event added by shipped Lua) | the engine never fires it in this build; the name exists so that Lua can fire and listen | never by the engine |
| `OnVehicleDamageTexture` | vehicle | B | object driver | vehicle damage texture update | on demand |
| `OnSpawnVehicleStart` | vehicle | B | object vehicle | vehicle spawn started | on demand |
| `OnSpawnVehicleEnd` | vehicle | B | object vehicle | vehicle spawn finished | on demand |
| `OnPressReloadButton` | input | C | object player, object weapon | reload key pressed | on demand |
| `OnPressRackButton` | input | C | object player, object weapon, boolean shift down | rack key pressed | on demand |
| `OnPressWalkTo` | input | C | number 0, number 0, number 0 | walk-to command | on demand |
| `OnContextKey` | input | C | object player, number milliseconds pressed | context key (sitting only) | on demand |
| `OnKeyStartPressed` | input | C | number key code | key or mouse button went down (mouse: 10000 plus button) | per press |
| `OnKeyPressed` | input | C | number key code | key went down (also on release for keyboard keys when not consumed; see input.md) | per press |
| `OnKeyKeepPressed` | input | C | number key code | key held | per frame while held |
| `OnCustomUIKey` | input | C | number key code | every key change for custom UI | per key change |
| `OnCustomUIKeyPressed` | input | C | number key code | key went down | per press |
| `OnCustomUIKeyReleased` | input | C | number key code | key released | per release |
| `OnMouseMove` | input | C | number x, number y, number window x, number window y | mouse moved over the world (interface did not consume it) | per move |
| `OnMouseDown` | input | C | number x, number y | left button pressed, not consumed by the interface | per press |
| `OnMouseUp` | input | C | number x, number y | left button released, not consumed | per release |
| `OnRightMouseDown` | input | C | number x, number y | right button pressed, not consumed | per press |
| `OnRightMouseUp` | input | C | number x, number y | right button released, not consumed | per release |
| `OnMouseWheel` | input | C | number wheel state | mouse wheel changed | per change |
| `OnObjectLeftMouseButtonDown` | input | C | object tile object, number x, number y | left press on a pickable object | per press |
| `OnObjectLeftMouseButtonUp` | input | C | object tile object, number x, number y | left release on a pickable object | per release |
| `OnObjectRightMouseButtonDown` | input | C | object tile object, number x, number y | right press on a pickable object | per press |
| `OnObjectRightMouseButtonUp` | input | C | object tile object, number x, number y | right release on a pickable object | per release |
| `OnGamepadConnect` | input | C | number controller id | controller plugged in | on demand |
| `OnGamepadDisconnect` | input | C | number controller id | controller removed | on demand |
| `OnJoypadActivate` | input | C | number joypad id | first A press when a local player exists | on demand |
| `OnJoypadActivateUI` | input | C | number joypad id | first A press in menus | on demand |
| `OnJoypadBeforeDeactivate` | input | C | number joypad id | joypad about to be deactivated | on demand |
| `OnJoypadDeactivate` | input | C | number joypad id | joypad deactivated | on demand |
| `OnJoypadBeforeReactivate` | input | C | number joypad id | joypad about to be reactivated | on demand |
| `OnJoypadReactivate` | input | C | number joypad id | joypad reactivated | on demand |
| `OnJoypadRenderUI` | input | C | none | joypad overlay draw | per frame when joypads shown |
| `OnJoypadDebugRenderUIOptionSet` | input | C | boolean, boolean | debug draw options changed | on demand |
| `OnPreUIDraw` | draw | C | none | before the interface elements are drawn in a frame the interface is drawn (B22) | per UI draw |
| `OnPostUIDraw` | draw | C | none | after the interface elements are drawn | per UI draw |
| `OnPostRender` | draw | C | none | after the world was drawn for a player, once per local player | per frame per player |
| `OnPostFloorLayerDraw` | draw | C | number level | after a floor layer is drawn (also from the server GUI) | per layer per frame |
| `OnPostFloorSquareDraw` | draw | - | (none) | never fired in this build | never |
| `OnPostTilesSquareDraw` | draw | - | (none) | never fired in this build | never |
| `OnPostTileDraw` | draw | - | (none) | never fired in this build | never |
| `OnPostWallSquareDraw` | draw | - | (none) | never fired in this build | never |
| `OnPostCharactersSquareDraw` | draw | - | (none) | never fired in this build | never |
| `RenderOpaqueObjectsInWorld` | draw | C | number player, number x, number y, number z, object square | opaque object pass in the chunk renderer | per square per frame |
| `OnResolutionChange` | draw | C | number old width, number old height, number new width, number new height | the screen size changed | on demand |
| `OnDoTileBuilding` | build | - | (none) | never fired in this build | never |
| `OnDoTileBuilding2` | build | C | object drag item, boolean render, number x, number y, number z, object square | placement preview with a joypad | per frame while placing |
| `OnDoTileBuilding3` | build | C | object drag item, boolean render, number x, number y, number z | placement preview when a joypad is bound to the player (x, y, z are the player square) | per frame while placing with a joypad |
| `OnFillInventoryObjectContextMenu` | menu | C | number player, object context, table items | fired by shipped Lua when it builds the inventory item menu | on demand |
| `OnPreFillInventoryObjectContextMenu` | menu | C | number player, object context, table items | before the menu is built (shipped Lua) | on demand |
| `OnFillWorldObjectContextMenu` | menu | C | number player, object context, table objects, boolean test | world context menu (shipped Lua) | on demand |
| `OnPreFillWorldObjectContextMenu` | menu | C | number player, object context, table objects, boolean test | before the world menu is built (shipped Lua) | on demand |
| `OnClickedAnimalForContext` | menu | C | number player, object context, table animals, boolean test | animal context menu | on demand |
| `onFillSearchIconContextMenu` | menu | C | object context, object icon | search icon menu (shipped Lua) | on demand |
| `OnSetDefaultTab` | chat | C | string tab title | default chat tab set | on demand |
| `OnTabAdded` | chat | C | string title, number id | chat tab added | on demand |
| `OnTabRemoved` | chat | C | string title, number id | chat tab removed | on demand |
| `OnAddMessage` | chat | C | object message, number tab id | chat message added | on demand |
| `OnAlertMessage` | chat | C | object message, number tab id | server alert message | on demand |
| `SwitchChatStream` | chat | C | none | chat stream switched | on demand |
| `OnChatWindowInit` | chat | C | none | chat window needs initialising | on demand |
| `OnAdminMessage` | chat | C | string message, number x, number y, number z | admin message with a position | on demand |
| `OnWorldMessage` | chat | - | (none) | never fired in this build | never |
| `OnSave` | save | B | none | during a save, after the settings files and before the cell is written (B27) | once per save |
| `OnPostSave` | save | B | none | after a save finished (exit to menu, quit) | once per exit save |
| `OnServerStartSaving` | save | C | none | server announced a pause for saving | on demand |
| `OnServerFinishSaving` | save | C | none | server finished saving | on demand |
| `EveryOneMinute` | time | B | none | the in-game minute number changed (E13) | once per in-game minute |
| `EveryTenMinutes` | time | B | none | the in-game tens of minutes changed | once per 10 in-game minutes |
| `EveryHours` | time | B | none | the in-game hour changed | once per in-game hour |
| `EveryDays` | time | B | none | the in-game day rolled over | once per in-game day |
| `OnDusk` | time | B | none | fired by shipped Lua at dusk | once per day |
| `OnDawn` | time | B | none | fired by shipped Lua at dawn | once per day |
| `OnChangeWeather` | weather | B | object weather | fired by shipped Lua when the weather changed | on demand |
| `OnWeatherPeriodStart` | weather | B | object weather period | weather period started | on demand |
| `OnWeatherPeriodStage` | weather | B | object weather period | weather stage changed | on demand |
| `OnWeatherPeriodComplete` | weather | B | object weather period | period completed | on demand |
| `OnWeatherPeriodStop` | weather | B | object weather period | period stopped | on demand |
| `OnRainStart` | weather | - | (none) | never fired in this build | never |
| `OnRainStop` | weather | C | none | rain stopped | on demand |
| `OnClimateTick` | weather | B | object climate manager | climate update | per climate update |
| `OnClimateTickDebug` | weather | B | object climate manager | climate debug update | per climate update (debug) |
| `OnThunderEvent` | weather | B | number x, number y, boolean strike, boolean light, boolean rumble | thunder | on demand |
| `OnInitModdedWeatherStage` | weather | B | object period, object stage, number strength | weather stage init | on demand |
| `OnUpdateModdedWeatherStage` | weather | B | object period, object stage, number strength | weather stage update | per update |
| `OnAmbientSound` | sound | C | string name, number x, number y | ambient one-shot played | on demand |
| `OnWorldSound` | sound | B | number x, number y, number z, number radius, number volume, object source | a world noise was made | on demand |
| `OnDeviceText` | radio | B | nil (the guid slot), string codes, number x, number y, number z, string text, object device (radio or television) | radio or television line spoken | on demand |
| `OnRadioInteraction` | radio | - | (none) | never fired in this build | never |
| `OnElectricityChanged` | world | C | none | power state changed | on demand |
| `LoadGridsquare` | world | B | object square | a grid square was loaded | per square |
| `ReuseGridsquare` | world | B | object square | a grid square object was reused | per square |
| `LoadChunk` | world | B | object chunk | a chunk finished loading | per chunk |
| `OnObjectAdded` | world | C | object object | an object was added to a square by a packet | on demand |
| `OnObjectAboutToBeRemoved` | world | C | object object | an object is about to be removed | on demand |
| `OnTileObjectAdded` | world | C | object square, string sprite | a tile object was added by a packet | on demand |
| `OnTileRemoved` | world | B | object object | a tile object was removed | on demand |
| `OnDestroyIsoThumpable` | world | B | object thumpable, nil | a built object destroyed | on demand |
| `OnIsoThumpableLoad` | world | - | (none) | never fired in this build | never |
| `OnIsoThumpableSave` | world | - | (none) | never fired in this build | never |
| `OnMapLoadCreateIsoObject` | world | - | (none) | never fired in this build | never |
| `OnAddBuilding` | world | - | (none) | never fired in this build | never |
| `OnSeeNewRoom` | world | C | object room | a room became visible for the first time | on demand |
| `OnNewFire` | world | B | object fire | a fire object was created | on demand |
| `OnGridBurnt` | world | B | object square | a square burnt out | on demand |
| `OnWaterAmountChange` | world | B | object object, number amount | water amount in an object changed | on demand |
| `OnDeadBodySpawn` | world | B | object body | a dead body object was spawned | on demand |
| `OnMovingObjectCrop` | world | - | (none) | never fired in this build | never |
| `OnAnimalTracks` | world | C | object player, table tracks | animal tracks received | on demand |
| `OnForagePool` | foraging | C | object player, string zone id, table icons | foraging pool packet (event added by client Lua) | on demand |
| `OnForageRequestZone` | foraging | S (event not created in a client) | object player, table focus | server received a foraging request (event added by shipped Lua) | on demand |
| `OnForageSpot` | foraging | S (event not created in a client) | object player, string icon id | foraging spot request | on demand |
| `onToggleSearchMode` | foraging | C | (added by client Lua; fired by Lua) | search mode toggled | on demand |
| `onEnableSearchMode` | foraging | C | (added by client Lua; fired by Lua) | search mode enabled | on demand |
| `onDisableSearchMode` | foraging | C | (added by client Lua; fired by Lua) | search mode disabled | on demand |
| `onUpdateIcon` | foraging | C | (fired by shipped Lua) | foraging icon update | on demand |
| `OnOverrideSearchManager` | foraging | - | (none) | never fired in this build | never |
| `OnFishingActionMPUpdate` | fishing | B | table | fishing action update from the network | on demand |
| `OnChallengeQuery` | challenge | C | none | fired by shipped Lua when the main menu builds the challenge list | on demand |
| `OnLoginState` | multiplayer | - | (none) | never fired in this build | never |
| `OnLoginStateSuccess` | multiplayer | - | (none) | never fired in this build | never |
| `OnConnected` | multiplayer | C | none | the world dictionary of the server was received (end of the connection details) | once per connection |
| `OnConnectFailed` | multiplayer | C | string message | connection failed or was refused | on demand |
| `OnDisconnect` | multiplayer | C | none | the connection closed | on demand |
| `OnConnectionStateChanged` | multiplayer | C | string state, [string text or number] | connection step changed (Connected, ClientVersionMismatch, FormatMessage with queue place) | on demand |
| `OnQRReceived` | multiplayer | C | string message | QR code for two-factor login | on demand |
| `OnGoogleAuthRequest` | multiplayer | C | none | two-factor login requested | on demand |
| `OnScoreboardUpdate` | multiplayer | C | table names, table display names, string steam ids, table pings | scoreboard packet | on demand |
| `OnMiniScoreboardUpdate` | multiplayer | C | none | mini scoreboard changed | on demand |
| `OnServerCommand` | multiplayer | C | string module, string command, table args | server command received (also from the in-process server) | on demand |
| `OnClientCommand` | multiplayer | B | string module, string command, object player, table args | client command received (server; also in-process in solo) | on demand |
| `OnServerWorkshopItems` | multiplayer | C | string kind, ... | workshop item steps during connection | on demand |
| `OnCoopJoinFailed` | multiplayer | C | number player index | a co-op player could not join | on demand |
| `OnCoopServerMessage` | multiplayer | C | string tag, string cookie, string payload | message from the co-op host | on demand |
| `OnReceiveUserlog` | multiplayer | C | string user, table log, nil | user log packet | on demand |
| `OnRolesReceived` | multiplayer | C | none | role list received | on demand |
| `OnNetworkUsersReceived` | multiplayer | C | none | users list received | on demand |
| `OnServerCustomizationDataReceived` | multiplayer | - | (none) | never fired in this build | never |
| `OnServerStatisticReceived` | multiplayer | - | (none) | never fired in this build | never |
| `OnReceiveGlobalModData` | multiplayer | C | string tag, table or boolean | global mod data packet | on demand |
| `onLoadModDataFromServer` | multiplayer | C | object square | mod data for a square received | on demand |
| `SendCustomModData` | multiplayer | C | none | server asks for custom mod data | on demand |
| `OnReceiveItemListNet` | multiplayer | B | object sender, table items, object receiver, number session id, table custom | item list received | on demand |
| `MngInvReceiveItems` | multiplayer | C | table items | inventory manager items | on demand |
| `ServerPinged` | multiplayer | C | string ip, string users | server ping answer | on demand |
| `OnAcceptInvite` | multiplayer | C | string connection string | an invite was accepted | on demand |
| `OnSteamGameJoin` | multiplayer | C | none | the player joined a game via Steam | on demand |
| `OnSteamServerResponded` | steam | C | number server index | server browser answer | on demand |
| `OnSteamServerResponded2` | steam | C | string host, number port, object server | server browser answer | on demand |
| `OnSteamServerFailedToRespond2` | steam | C | string host, number port | server did not answer | on demand |
| `OnSteamRulesRefreshComplete` | steam | C | string host, number port, table rules | rules refreshed | on demand |
| `OnSteamRefreshInternetServers` | steam | C | none | server list refresh done | on demand |
| `OnSteamFriendStatusChanged` | steam | C | string steam id | friend status (event added by client Lua) | on demand; the event exists only after the screen that adds it was built (absent at the menu) |
| `OnSteamWorkshopItemCreated` | steam | C | string item id, boolean accept agreement | workshop item created (event added by client Lua) | on demand; the event exists only after the screen that adds it was built (absent at the menu) |
| `OnSteamWorkshopItemNotCreated` | steam | C | number result | workshop item not created | on demand; the event exists only after the screen that adds it was built (absent at the menu) |
| `OnSteamWorkshopItemUpdated` | steam | C | boolean accept agreement | workshop item updated | on demand; the event exists only after the screen that adds it was built (absent at the menu) |
| `OnSteamWorkshopItemNotUpdated` | steam | C | number result | workshop item not updated | on demand; the event exists only after the screen that adds it was built (absent at the menu) |
| `OnModsModified` | mods | C | none | the mod folders changed while the menu was shown (B9) | on demand |
| `ReceiveFactionInvite` | social | C | object faction, string host, string user | faction invite received | on demand |
| `AcceptedFactionInvite` | social | C | string faction name, string host | faction invite accepted | on demand |
| `SyncFaction` | social | C | string name | faction changed | on demand |
| `SyncFactionServer` | social | - | (none) | never fired in this build | never |
| `ReceiveSafehouseInvite` | social | C | object safehouse, string owner, string user | safehouse invite | on demand |
| `AcceptedSafehouseInvite` | social | C | string title, string owner | safehouse invite accepted | on demand |
| `OnSafehousesChanged` | social | C | none | safehouse list changed | on demand |
| `OnPlayerSetSafehouse` | social | - | (none) | never fired in this build | never |
| `OnWarUpdate` | social | C | none | war list changed | on demand |
| `RequestTrade` | social | C | object sender, object receiver | trade request | on demand |
| `AcceptedTrade` | social | C | object sender, object receiver, boolean accepted | trade answered | on demand |
| `TradingUIAddItem` | social | C | object sender, object receiver, object item | trade item added | on demand |
| `TradingUIRemoveItem` | social | C | object sender, object receiver, number item id | trade item removed | on demand |
| `TradingUIUpdateState` | social | C | object sender, object receiver, number state | trade state changed | on demand |
| `RequestMedicalCheck` | social | C | object target, object requester | medical check request | on demand |
| `AcceptedMedicalCheck` | social | C | object target, object requester | medical check accepted | on demand |
| `ViewTickets` | admin | C | table result | admin ticket list | on demand |
| `ViewBannedIPs` | admin | C | table result | banned IP list | on demand |
| `ViewBannedSteamIDs` | admin | C | table result | banned Steam id list | on demand |
| `RefreshCheats` | admin | C | none | cheat flags changed | on demand |
| `DoSpecialTooltip` | ui | C | object tooltip, object square | tooltip for a world object | on demand |
| `OptionControllerButtonStyleChanged` | options | C | string style label | the option controllerButtonStyle changed | on demand |
| `OptionGamepadBindingPresetChanged` | options | C | string preset name | the option gamepadBindingPreset changed | on demand |
| `OnDesignationZoneUpdatedNetwork` | zones | C | none | designation zone packet (event added by client Lua) | on demand |
| `OnSourceWindowFileReload` | debug | C | (fired by shipped Lua) | debug source window reload | on demand |

## Measured firing counts and argument kinds (oracle run s2-census-20261108T042048Z-233547)

The census run started the stock client with the call counters on, idled in the menu, opened the option screens, started a solo game
(spawn, occupation and appearance screens, loading), played idle at the HUD, opened windows, paused and walked: 8,682 frames, 43 phases.
Counts below are calls of the event in the phase; rates are per second of that phase. The client ran at 60 frames a second.

### Per-frame and frequent events

| Event | menu idle (8,069 ms) | game idle (6,088 ms) | game, pause menu (5,731 ms) | game, walking (4,606 ms) |
|---|---|---|---|---|
| `OnFETick` | 485 (59.5/s) | 0 | 0 | 0 |
| `OnPreUIDraw` | 485 (59.5/s) | 364 (59.8/s) | 343 (59.8/s) | 275 (59.7/s) |
| `OnPostUIDraw` | 485 (59.5/s) | 364 (59.8/s) | 343 (59.8/s) | 275 (59.7/s) |
| `OnRenderTick` | 485 (59.5/s) | 364 (59.8/s) | 344 (60.0/s) | 276 (59.9/s) |
| `OnTickEvenPaused` | 0 | 364 (59.8/s) | 344 (60.0/s) | 276 (59.9/s) |
| `OnTick` | 0 | 364 (59.8/s) | 246 (42.9/s) | 0 |
| `OnPlayerUpdate` | 0 | 364 (59.8/s) | 246 (42.9/s) | 0 |
| `OnZombieUpdate` | 0 | 9459 (1553.7/s) | 6396 (1116.0/s) | 0 |
| `OnPostRender` | 0 | 364 (59.8/s) | 344 (60.0/s) | 276 (59.9/s) |
| `OnMouseMove` | 0 | 364 (59.8/s) | 344 (60.0/s) | 276 (59.9/s) |
| `RenderOpaqueObjectsInWorld` | 0 | 364 (59.8/s) | 344 (60.0/s) | 276 (59.9/s) |
| `OnKeyKeepPressed` | 0 | 0 | 6 (1.0/s) | 241 (52.3/s) |
| `EveryOneMinute` | 0 | 2 (0.3/s) | 1 (0.2/s) | 0 |
| `OnClimateTick` | 0 | 2 (0.3/s) | 1 (0.2/s) | 0 |
| `OnDeviceText` | 0 | 10 (1.6/s) | 7 (1.2/s) | 0 |
| `OnWorldSound` | 0 | 5 (0.8/s) | 1 (0.2/s) | 0 |
| `OnAIStateChange` | 0 | 0 | 5 (0.9/s) | 0 |

Reading: the interface events (`OnPreUIDraw`, `OnPostUIDraw`, `OnRenderTick`) fire once per frame everywhere; `OnFETick` only in the
menu; `OnTickEvenPaused` once per frame in game; `OnTick` and `OnPlayerUpdate` once per unpaused update (so they stop in the pause menu
phase: 246 against 344 frames) and are equal; `OnZombieUpdate` is one call per zombie per update (about 26 zombies in the cell
at the start: 9,459 in 364 updates); `OnMouseMove` fires once per frame while the pointer is over the window; `OnKeyKeepPressed` once per
frame per held key (241 in the walking phase); `OnClimateTick` about once every 3 seconds (2 in the 6,088 ms idle phase); `EveryOneMinute` about once per 3 seconds of play
at the day length of this profile.

### Once-per-load events (loading phases, each exactly once)

`OnPreMapLoad`, `OnPreDistributionMerge`, `OnDistributionMerge`, `OnPostDistributionMerge`, `OnInitWorld`, `OnLoadedTileDefinitions`,
`OnTemplateTextInit`, `OnInitRecordedMedia`, `OnLoadRadioScripts`, `OnInitGlobalModData`, `OnInitSeasons`, `OnLoadMapZones`, `preAddCatDefs`,
`preAddForageDefs`, `preAddItemDefs`, `preAddSkillDefs`, `preAddZoneDefs`, `onAddForageDefs`, `OnLoadedMapZones`, `OnPostMapLoad`,
`OnGameTimeLoaded`, `OnSGlobalObjectSystemInit`, `OnCGlobalObjectSystemInit`, `OnClimateManagerInit`, `OnNewGame`, `OnCreateUI`,
`OnCreatePlayer`, `OnGameStart`, `OnSave` (the new world is saved once while loading), and `OnLoad` (first phase after the loading screen).
`OnSpawnRegionsLoaded` fired twice (once when the new-game screens start, once during loading). Also in the loading phases:
`LoadGridsquare` 12,173, `LoadChunk` 169, `OnFillContainer` 289, `OnZombieCreate` 29, `OnObjectAboutToBeRemoved` 417,
`OnTileRemoved` 423, `OnDeadBodySpawn` 4, `OnSpawnVehicleStart` and `...End` 2 each, `LevelPerk` 10, `OnWeatherPeriodStart` 7,
`OnWeatherPeriodStop` 40. The order of these within the loading phase is not given by the census (the console log gives the first
four trace lines, rule B13 of `boot-and-flow.md`).

### Every event that fired, with the argument kinds the engine passed (89 events; refreshed from oracle run s5-census-20261108T050335Z-be7a90)

Kinds: number = `i` (whole number) or `n` (fraction); `s` string; `b` boolean; `t` table; `u:<Class>` engine object of that class; `nil`. A whole number comes from an integer in the engine and a fraction from a float; Lua sees both as numbers.

| Event | Total in the run | Argument kinds seen |
|---|---|---|
| `EveryOneMinute` | 27 | none |
| `EveryTenMinutes` | 3 | none |
| `LevelPerk` | 10 | `u:IsoPlayer,u:PerkFactory$Perk,i,b` |
| `LoadChunk` | 169 | `u:IsoChunk` |
| `LoadGridsquare` | 11350 | `u:IsoGridSquare` |
| `OnAIStateChange` | 216 | `u:IsoZombie,u:ZombieIdleState,nil` |
| `OnCGlobalObjectSystemInit` | 1 | none |
| `OnChallengeQuery` | 1 | none |
| `OnClimateManagerInit` | 1 | `u:ClimateManager` |
| `OnClimateTick` | 27 | `u:ClimateManager` |
| `OnContainerUpdate` | 4 | none |
| `OnContextKey` | 1 | `u:IsoPlayer,i` |
| `OnCreateLivingCharacter` | 2 | `u:IsoSurvivor,u:SurvivorDesc` |
| `OnCreatePlayer` | 1 | `i,u:IsoPlayer` |
| `OnCreateSurvivor` | 1 | `u:IsoSurvivor` |
| `OnCreateUI` | 1 | none |
| `OnCustomUIKey` | 8 | `i` |
| `OnCustomUIKeyPressed` | 8 | `i` |
| `OnCustomUIKeyReleased` | 8 | `i` |
| `OnDeadBodySpawn` | 1 | `u:IsoDeadBody` |
| `OnDeviceText` | 99 | `nil,s,i,i,i,s,u:IsoRadio`; `nil,s,i,i,i,s,u:IsoTelevision` |
| `OnDistributionMerge` | 1 | none |
| `OnEquipPrimary` | 1 | `u:IsoPlayer,u:HandWeapon` |
| `OnFETick` | 2786 | `i` |
| `OnFillContainer` | 141 | `s,s,u:ItemContainer` |
| `OnGameBoot` | 1 | none |
| `OnGameStart` | 1 | none |
| `OnGameStateEnter` | 1 | `u:TermsOfServiceState` |
| `OnGameTimeLoaded` | 1 | none |
| `OnInitGlobalModData` | 1 | `b` |
| `OnInitRecordedMedia` | 1 | `u:RecordedMedia` |
| `OnInitSeasons` | 1 | `u:ErosionSeason` |
| `OnInitWorld` | 1 | none |
| `OnKeyKeepPressed` | 593 | `i` |
| `OnKeyPressed` | 11 | `i` |
| `OnKeyStartPressed` | 11 | `i` |
| `OnLoad` | 1 | none |
| `OnLoadMapZones` | 1 | none |
| `OnLoadRadioScripts` | 1 | `u:RadioScriptManager,b` |
| `OnLoadSoundBanks` | 1 | none |
| `OnLoadedMapZones` | 1 | none |
| `OnLoadedTileDefinitions` | 1 | `u:IsoSpriteManager` |
| `OnMainMenuEnter` | 1 | none |
| `OnMouseDown` | 3 | `i,i` |
| `OnMouseMove` | 8003 | `i,i,i,i` |
| `OnMouseUp` | 2 | `i,i` |
| `OnMouseWheel` | 2 | `i` |
| `OnNewGame` | 1 | `u:IsoPlayer,u:IsoGridSquare` |
| `OnObjectAboutToBeRemoved` | 719 | `u:IsoTree` |
| `OnObjectCollide` | 28 | `u:IsoZombie,u:IsoWindow` |
| `OnObjectLeftMouseButtonDown` | 3 | `u:IsoObject,i,i` |
| `OnObjectLeftMouseButtonUp` | 196 | `u:IsoObject,i,i` |
| `OnObjectRightMouseButtonDown` | 1 | `u:IsoObject,i,i` |
| `OnObjectRightMouseButtonUp` | 1 | `u:IsoObject,i,i` |
| `OnPlayerMove` | 2 | `u:IsoPlayer` |
| `OnPlayerUpdate` | 5854 | `u:IsoPlayer` |
| `OnPostDistributionMerge` | 1 | none |
| `OnPostMapLoad` | 1 | `u:IsoCell,i,i` |
| `OnPostRender` | 6404 | none |
| `OnPostUIDraw` | 9182 | none |
| `OnPreDistributionMerge` | 1 | none |
| `OnPreMapLoad` | 1 | none |
| `OnPreUIDraw` | 9182 | none |
| `OnRefreshInventoryWindowContainers` | 22 | `t,s` |
| `OnRenderTick` | 9190 | none |
| `OnResolutionChange` | 1 | `i,i,i,i` |
| `OnRightMouseDown` | 1 | `i,i` |
| `OnRightMouseUp` | 1 | `i,i` |
| `OnSGlobalObjectSystemInit` | 1 | none |
| `OnSave` | 1 | none |
| `OnSpawnRegionsLoaded` | 2 | `t` |
| `OnSpawnVehicleEnd` | 1 | `u:BaseVehicle` |
| `OnSpawnVehicleStart` | 1 | `u:BaseVehicle` |
| `OnTemplateTextInit` | 1 | none |
| `OnTick` | 5854 | `i` |
| `OnTickEvenPaused` | 6403 | `i` |
| `OnTileRemoved` | 719 | `u:IsoTree` |
| `OnWeatherPeriodStart` | 11 | `u:WeatherPeriod` |
| `OnWeatherPeriodStop` | 40 | `u:WeatherPeriod` |
| `OnWorldSound` | 55 | `i,i,i,i,i,u:IsoRadio`; `i,i,i,i,i,u:IsoTelevision` |
| `OnZombieCreate` | 38 | `u:IsoZombie` |
| `OnZombieUpdate` | 216261 | `u:IsoZombie` |
| `RenderOpaqueObjectsInWorld` | 6404 | `i,i,i,i,nil`; `i,i,i,i,u:IsoGridSquare` |
| `onAddForageDefs` | 1 | `t` |
| `preAddCatDefs` | 1 | `t` |
| `preAddForageDefs` | 1 | `t` |
| `preAddItemDefs` | 1 | `t` |
| `preAddSkillDefs` | 1 | `t` |
| `preAddZoneDefs` | 1 | `t` |

Events of the table above that did not fire in the run (no occasion: combat, vehicles, chat, multiplayer, admin, weather stages, most
object events) keep their argument kinds read from the original's sources and stay `source-only`.

## Edge cases

- A listener that adds the same event's listener to itself recursively grows the list during dispatch; each dispatch pass ends when
  the list ends, so a listener that always adds a new listener never terminates (the original has no guard).
- Events fired during `OnGameBoot` of a Lua reset (the VM is brand new) have only the listeners added so far in that Lua world.
- `OnTickEvenPaused` does not fire in the main menu: it needs the in-game screen to exist (B21); the per-frame event of the menu is
  `OnFETick`.
- `OnKeyPressed` etc. do not fire while the loading screen is active (keyboard events are muted until loading ends).

## Lua-visible API

`Events.<Name>.Add(fn)`, `Events.<Name>.Remove(fn)`, `triggerEvent(name, ...)`, `LuaEventManager.AddEvent(name)`,
`LuaEventManager.triggerEvent(name, ...)`, `LuaEventManager.ResetCallbacks()`, `LuaEventManager.Reset()`.

## Examined / not examined

Final status of the ledger rows of this spec (2026-11-08): 101 verified (the dispatch rules E3 to E5, E7 to E9, E12 to E14, and the 89
events that fired in the census runs, with their argument kinds), 194 source-only. The source-only rows are: queued firing (E6), reset and
hot reload (E10, E11), the dedicated-server side, and the events that had no occasion in the census runs (combat, vehicles, chat,
multiplayer, admin, social and most object events); for those the argument kinds were read from the sources only.

Examined: every name in the engine's registration list (263), every call site that fires a name, the dispatch loop, the queue, the
reset. Argument kinds were read from the call sites; where a call site passes an engine object the class is not named.
Not examined: the exact conditions under which a combat or network event fires (the table gives the call site's condition in a
phrase); the argument values of the debug events; whether `OnPlayerUpdate` and the combat events also fire on the dedicated
server (side `C` marks the client path only); the behaviour of events that mods add; per-event timing relative to other events
inside a frame except where the flow spec says it. The 11 crafting-logic "events" (`onInputsChanged`, `onStartCraft`, ...) belong to
the crafting component's own listener mechanism (`logic:addEventListener`), not to `Events`, and are not in the table.

## Harness

`ui_events`: the census (`tools/oracle/ui_oracle.py` run with `census|1`) gives the first-firing order and argument kinds; probes
`C_menu_event_names.lua`, `C_event_dispatch.lua`, `C_event_error_listener.lua`, `C_world_clock_events.lua`,
`C_menu_frame_events.lua`, `C_world_frame_order.lua`.
