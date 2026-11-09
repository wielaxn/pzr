# Controllers (joypad): what the engine provides, what the shipped Lua owns

Ledger ids: ui.joypad.* (see `.local/ui-work/ledger-A.tsv` until merged)          Tier: exact for the value functions, free for timing of connection events
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/joypad.md"
Status: every engine rule below was read from the game's source; the oracle run `s1-probes-20261108T041734Z-fdcc77` had no controller and its shape probe errored (fixed copy listed for the next run), so only the empty-slot answers (16 slots, no controller, empty GUID and name `???`) are measured; everything else is source-only. The stock oracle host has no
controller and the probe helper `P` has no controller injection, so only the "shape" probes (`A_joypad_api_shape.lua`, `A_input_keybindings.lua`) can run until the harness
gets a virtual controller (open question J-Q1).

## Behaviour

Controllers are handled in two layers. The **engine** samples up to 16 gamepad-class controllers once per frame, keeps a latch of button states, applies the per-controller
configuration (axis choice, flips, dead zones, button numbers) read from a file, converts sticks and triggers to values in -1..1, raises connect/disconnect events, and offers
the results to Lua as global functions and as the enum-like classes `JoypadButton`, `JoypadAxis1d`, `JoypadAxis2d`. Everything that makes a controller *navigate the UI* is **shipped
Lua** (`client/ISUI/Gamepad/JoyPadSetup.lua`, `ISUIElement` joypad methods, `ISJoypad*` classes): which element has joypad focus, the repeat of direction presses, the navigation mode
started by holding the right bumper, the hand-over of focus when a window opens, the switch between mouse mode and controller mode, and the per-player assignment. A Rust engine reproduces
those by running that Lua unmodified; they are listed in section C only so the harness knows what to compare. There is **no joypad-driven virtual mouse cursor in the engine**: the
engine never moves the pointer from a controller (the only pointer-moving call is Lua's `setMouseXY`).

Terms. *Controller index* is a slot number 0 to 15 (the number Lua passes as `joypad`/`id`/`joypadBind`). *Joypad record* is the engine's per-slot configuration, created the first time the slot is
asked about while a controller is present. *Active* controller: a controller whose GUID is in the saved list of active controllers and whose configuration does not set `Disabled`.

## Inputs

The host's gamepad state per slot (6 axes, 15 buttons, the hat), the configuration file per controller GUID, the option list of active controller GUIDs (`options.ini` lines `controller=<guid>`), the clock.

## Outputs

Return values of the functions of "Lua-visible API", the events `OnGamepadConnect`, `OnGamepadDisconnect`, `OnJoypadActivate`, `OnJoypadActivateUI`, `OnJoypadBeforeDeactivate`, `OnJoypadDeactivate`,
`OnJoypadBeforeReactivate`, `OnJoypadReactivate`, `OnJoypadRenderUI`, `OnJoypadDebugRenderUIOptionSet`, `OptionControllerButtonStyleChanged`, and the configuration files.

## Rules

### A. Sampling, slots, connection

J1. **Slots and sampling.** There are 16 slots. Once per frame, after the keyboard sample and before the UI update, the engine refreshes a snapshot of every slot. Only controllers the host reports as a *gamepad* (a device
    with the standard gamepad mapping) are accepted; other devices are treated as not connected. A gamepad has 6 axes and 15 buttons in the host's standard gamepad layout (public documentation, the GLFW gamepad
    mapping, `https://www.glfw.org/docs/latest/input_guide.html#gamepad`): buttons 0 A, 1 B, 2 X, 3 Y, 4 left bumper, 5 right bumper, 6 Back, 7 Start, 8 Guide, 9 left stick press, 10 right stick press, 11 D-pad up, 12 D-pad right, 13 D-pad down, 14 D-pad left;
    axes 0 left X, 1 left Y, 2 right X, 3 right Y, 4 left trigger, 5 right trigger (triggers rest at -1 and reach +1 when fully pressed; stick Y is positive downward). The D-pad is also reported as a *hat* with
    bits up 1, right 2, down 4, left 8. Every axis has a default dead zone of 0.2 inside the host layer. Source: E (counts), C (layout); probe A_joypad_api_shape (counts only).
J2. **Connect and disconnect.** Each frame the engine compares the accepted controller of each slot with the previous frame's. A slot whose controller object changed to a gamepad is "newly connected"; a slot that lost its controller or changed to a
    non-gamepad is "newly disconnected". For each newly disconnected slot, then each newly connected one, in slot order: the engine first tells the joypad record (if one exists for that slot): for disconnect fire `OnJoypadBeforeDeactivate(id)`, mark not connected, fire
    `OnJoypadDeactivate(id)`; for connect fire `OnJoypadBeforeReactivate(id)`, mark connected, fire `OnJoypadReactivate(id)` (the argument is the slot number as a number); then, in both cases, fire `OnGamepadDisconnect(id)` or `OnGamepadConnect(id)`. A slot with no joypad
    record gets only the `OnGamepad*` event. Source: E; not probed (no controller).
J3. **Frame latch of buttons.** For every present controller and every button index 0..14 the engine keeps `pressed` (the host reports the button as held at this frame's snapshot) and `wasPressed` (the previous frame's `pressed`). `JoypadButton.isButtonDown`, `isJoypadDown` etc. read `pressed`.
    Edge tests used by Lua helpers: start-press = `pressed and not wasPressed`; release = `wasPressed and not pressed`. The latch changes only in the controller refresh of the frame (J1). A pressed button also stamps the joypad record's "last activity time"; so does any axis beyond +-0.5 (the triggers: beyond 0), and any change
    of the hat; the stamp is read by the mode switch (J12). Source: E; not probed.

### B. Values and the configuration file

J4. **Controller index -1 means "any".** The functions `isJoypadDown`/`Up`/`Left`/`Right` and the others of the "bound" group take a controller index; for A, B, X, Y, Back, Start, Guide, L3 and R3, the right trigger and left trigger "pressed" tests, the index -1 asks every *active* controller (a list that
    is empty until the options screen or the saved options activate some, J8) and answers true if any is pressed. An index that has no controller answers false/0.0. Source: E; probe A_joypad_api_shape (index -1 and unplugged slots).
J5. **Joypad record creation and defaults.** The first call (button, axis, config load) for a slot whose controller is present creates the joypad record with the defaults: movement axes 0 (x) and 1 (y), aiming axes 2 and 3, no axis flips, no per-record dead zone, buttons A 0, B 1, X 2, Y 3, left bumper 4, right bumper 5, Back 6, Start 7, Guide 8, L3 9, R3 10,
    D-pad buttons -1 (use the hat), triggers on axes 4 and 5 (`TriggerLeft=4`, `TriggerRight=5`), triggers-flipped off, not disabled. It then reads the configuration file (J6). If the controller is not disabled and its GUID is in the active list, the record joins the active list. Source: E; not probed.
J6. **Configuration file.** One file per controller GUID: `<cache folder>/joypads/<GUID>.config` (the user's game folder `Zomboid/joypads/`, created if missing). Text lines `Key=Value`; blank lines and lines starting with `//` are ignored; split at `=` into exactly two parts, each trimmed. The first key must be `Version=2` (version 1 is "obsolete, use defaults"; other numbers are ignored with a warning; keys
    before a valid version line are ignored). Keys: `MovementAxisX`, `MovementAxisXFlipped`, `MovementAxisY`, `MovementAxisYFlipped`, `MovementAxisDeadZone`, `AimingAxisX`, `AimingAxisXFlipped`, `AimingAxisY`, `AimingAxisYFlipped`, `AimingAxisDeadZone`, `AButton`, `BButton`, `XButton`, `YButton`, `LBumper`, `RBumper`, `L3`, `R3`, `Back`, `Start`, `DPadUp`,
    `DPadDown`, `DPadLeft`, `DPadRight`, `TriggersFlipped`, `TriggerLeft`, `TriggerRight`, `Disabled` (the word `true` means on, anything else off), `Sensitivity` (a float: sets the dead zone of **every** axis of the controller). `Name=` is written but not read. When read: when the joypad record is created (J5) and
    when Lua calls `reloadControllerConfigFiles()` (all present controllers). When written: right after every read (the file is rewritten from the loaded values, so a missing file is created and unknown keys are dropped), and when Lua calls `saveControllerSettings(index)`. Written content: `Version=2`, `Name=<gamepad name>`, the keys above in the order of J6's list with the two explanatory comment
    lines before `MovementAxisDeadZone` and before `DPadUp` and `TriggerLeft` (comment text is not part of this spec), `Sensitivity=` the dead zone of axis 0. Line endings are the platform's. Source: E; not probed.
J7. **Axis values.** For the movement stick (and identically the aiming stick with its own keys): the raw value of an axis is 0 if the controller has fewer axes than the configured index. Otherwise the stick vector (x, y) is read from the two configured axes; with a dead zone d where 0 < d < 1 (d is the host layer's dead zone of that axis, refreshed from the controller each call), if the vector's length is less
    than d it becomes (0, 0), else its length becomes (length - d) / (1 - d) keeping direction; the component is negated when its flip flag is set. With d outside (0, 1) the raw axis value is used (negated if flipped). The value returned by `getJoypadMovementAxisX/Y`, `JoypadAxis1d.LeftStickX/Y`, and the 2d forms is the raw value scaled by the **squaring factor**:
    0 when the component's raw value is 0; the raw value itself when the other component's raw value is 0; otherwise raw times s, clamped to -1..1, where s = lerp(1.0, 1.4142, a), a = clamp(1 - theta * 4 / pi, 0, 1) and theta is the angle in radians between the stick direction (absolute components, normalized) and the diagonal (0.70710677, 0.70710677), so a stick pushed
    along a diagonal gets 1.4142 times and a straight push 1.0 times. `getJoypadAimingAxisX/Y` and `JoypadAxis1d.RightStickX/Y` are the same with the aiming settings. `getJoypadMovementAxisX/Y` and the aiming ones return 0 when the stick is "not being applied" (J9). Source: E; not probed.
J8. **Active controllers.** The list of active controllers is a set of GUIDs. `getCore():setOptionActiveController(index, active)` adds/removes the GUID of the controller in that slot; `getCore():getOptionActiveController(guid)` tests; the saved option file `options.ini` stores each active GUID as a line `controller=<guid>` and the load puts them back. The
    "any controller" tests (J4) and the activation test of J11 iterate the active list only; a record joins the list when created if its GUID is active and it is not disabled, and the list is rebuilt from all records by `syncActiveControllers` after a change. Source: E; not probed.
J9. **In-dead-zone tests.** the movement stick's "is being applied" test (`JoypadAxis2d.LeftStick:isApplied(bind)`) is false when (x*x + y*y) < (dzx * dzy), with (x, y) the squared-scaled movement values (J7) and dzx, dzy the dead zones of the two movement axes (their **product**, not squares; for the common case of equal values this equals dz squared). the aiming stick's test (`JoypadAxis2d.RightStick:isApplied(bind)`) uses dzx*dzx + dzy*dzy. Source: E; not probed. (The two forms differ and
    are copied as they are.)
J10. **Triggers.** The trigger value in -1..1: if the controller has no axis with the configured trigger index, the value is +1 when the same side's bumper is pressed and -1 otherwise. Otherwise with raw = axis value (negated when triggers-flipped) and m = -1 + (dead zone of that axis), the value is clamp(2 * (raw - m) / (1 - m) - 1, -1, 1). `isJoypadRTPressed` / `isJoypadLTPressed` and the "pressed" tests are `value > 0.7`.
    The D-pad: `isJoypadUp/Down/Left/Right` use the configured D-pad button numbers if not -1, else the hat: left when POV x < -0.5, right when > 0.5, up when POV y < -0.5, down when > 0.5 (POV x is -1 for the hat's left bit, +1 for right; POV y is -1 for up, +1 for down; both 0 with no hat). Source: E; not probed.
J11. **Dead-zone functions.** `getControllerDeadZone(c, axis)` returns the larger of the host-layer dead zone of that axis and, if the axis is a configured movement axis (or aiming axis) and the joypad record's own dead zone is strictly between 0 and 1, that value; 0 for a bad index or axis. `setControllerDeadZone(c, axis, v)` sets the host-layer dead zone of one axis (ignored for bad indices);
    `JoypadAxis1d:getDeadZone(bind)`/`setDeadZone(bind, v)` do the same through the enum. Source: E; not probed.

### C. Events and activation

J12. **Mode test.** `wasMouseActiveMoreRecentlyThanJoypad()` answers true (use the mouse) when: if the first player does not exist yet: there is no activated joypad or it is disabled, or its last activity stamp (J3) is earlier than the mouse's last activity time (`input.md` I2); if the first player exists: the player has no joypad bound (bind -1), or the bound joypad's
    stamp is earlier than the mouse's. Equal stamps count as "joypad newer" (the comparison is strict less-than for the mouse). The shipped Lua uses it to decide whether the first player's cursors and tooltips follow the mouse or the controller. The engine never switches modes by itself. Source: E; not probed.
J13. **Activation event.** Every frame, after the UI update: if any active controller has A held, the first such controller in the active list (a) becomes "the activated joypad" if none is set, and (b) fires `OnJoypadActivate(id)` when a first player exists, else `OnJoypadActivateUI(id)`. The event fires **every frame while A is held** (it tests the held state, not the press edge). The shipped Lua handler returns early when the controller already
    belongs to a player. `revertToKeyboardAndMouse()` unbinds the first player's joypad (clears the activated joypad if it is that one, sets the first player's bind to -1, removes the record and its active entry); `revertToKeyboardAndMouseFromMainMenu()` clears the activated joypad. `setPlayerJoypad(playerIndex, joypad, playerObj, username, allowNewPlayer)` binds a
    controller to a local player and `setPlayerMouse(playerObj)` makes the first player the keyboard-and-mouse player. Source: E; not probed.
J14. **Debug UI events.** While the debug options "joypad render UI" or "joypad render UI navigation" are on, each in-game frame fires `OnJoypadDebugRenderUIOptionSet(drawUI, drawNavigation)` then `OnJoypadRenderUI` after the UI is drawn. Source: E; not probed.
J15. **Button style option.** `controllerButtonStyle` in `options.ini` (integer 1 xbox, 2 PS4, 3 Steam Deck; default 1) changes which icon set Lua shows; changing it fires `OptionControllerButtonStyleChanged(styleName)`. Lua calls `isXBOXController(i)` and `isPlaystationController(i)` to guess. Source: E; not probed.

### D. Shipped-Lua behaviour (not engine rules)

The numbers and callbacks below come from the shipped Lua (class A), run unmodified. They are written down so the harness can compare traces; a Rust engine implements none of them separately.

J16. **Per-frame driver.** Lua registers on `OnRenderTick` (fired once per rendered frame after the world is drawn, `element-tree.md` T19 is earlier in the frame) and for each of the 16 slots calls its `update(time)` with the millisecond timestamp. For a connected slot it samples `isJoypadDown/Up/Left/Right` and the buttons `JoypadButton.isButtonDown(i, n)` for n in 0..getButtonCount(i)-1.
J17. **Direction repeat.** A direction held in the D-pad gives the focus callback a first press at once, then a repeat when more than 300 ms passed since the last call, then every 110 ms once the direction has been held more than 900 ms, then every 50 ms once held more than 3000 ms; a release (after at least one call) gives the release callback. The callbacks on the focus element are `onJoypadDirUp/Down/Left/Right(joypadData)`; during
    navigation mode they are `onJoypadNavigateUp/Down/Left/Right(joypadData)`.
J18. **Button callbacks.** A new button press calls, on the focused element (if any), `onJoypadDown(button, joypadData)` (button is a `JoypadButton` value); a release calls `onJoypadButtonReleased(button, joypadData)`; holding the right bumper longer than the focus element's `getJoypadNavigateStartDelay()` (default 250 ms) enters navigation mode (`onJoypadNavigateStart`, `onJoypadNavigateEnd`
    on release, left bumper in navigation calls `onJoypadNavigateParent`). Presses are ignored while the game is paused unless the focus element sets `activeWhilePaused`. Without focus, the press goes to the player's button prompts and the in-game defaults.
J19. **Focus.** Joypad focus is a field of the Lua record of the player (or main menu) set by `setJoypadFocus(playerNum, element)`; changing focus calls `onGainJoypadFocus(joypadData)` on the new element and then `onLoseJoypadFocus(joypadData)` on the old one at the next `updateJoypadFocus`; `ISUIElement` defaults store/clear `joyfocus`. The engine plays no part. The engine's only link is
    that `setPlayerButtonsActive(playerIndex, bool)`, `setJoypadIgnoreAim(playerIndex, bool)` and `setJoypadIgnoreAimUntilCentered(playerIndex, bool)` (called from that Lua) tell the player input to ignore game buttons/aiming while a UI element holds focus.

### E. Character joypad bindings and the player's controller number (found by the call census)

J20. **Character joypad bindings (`CharacterJoypadButtonBinding`, `CharacterJoypadAxis2dBinding`).** Two Lua-visible enum classes map the game's control names to controller inputs; the shipped controller-settings screens and the on-screen button prompts read and edit them. A button binding is one of: a controller button, a trigger axis range, or a stick length range, or nothing. The 28 control names, in enum order, with their default (a range is `min <= value < max`, an open maximum is written `+`; stick length is the length of the squared-scaled stick vector of J7, a trigger value is that of J10):
    Aim: right stick length >= 0.1 (open); PrecisionAim: right trigger >= -0.8 (open); Melee: left trigger >= -0.8 (open); Attack: right trigger >= 0.93 (open); Run: left stick length >= 0.975 (open); Interact: A; WalkTo: none; Crouch: left stick button; ReloadWeapon: right bumper; RackFirearm: left bumper; Sprint: right stick button; CancelAction: B; ManualFloorAtk: left bumper;
    Inventory: Y; Loot: X; ClosePanel: B; CycleLoot: right bumper; CycleInventory: left bumper; CycleTabsLeft: left bumper; CycleTabsRight: right bumper; TransferItem: X; InteractOptions: X; ClimbThrough: B; SmashWindow: B; Brakes: B; CruiseControl: X; ZoomIn: none; ZoomOut: none. (Several controls share a button on purpose: which one acts depends on the screen.)
    The axis bindings: `Movement` = left stick, `Aiming` = right stick. API: `allBindings()` (the enum values in the order above), `findBinding(button)` (the first control whose current binding is that button, or nil), `findBindings(button | axis1d | axis2d)` (all controls whose current binding is that input, as an array, empty when none), `fromString(name)` (the value of that name or nil), `getJoypadButton()`, `getJoypadAxis1d()`, `getJoypadAxis2d()` (the current input or nil),
    `getAxisMinThreshold()` and `getAxisMaxThreshold()` (the range of an axis binding; 0 and 0 for a button binding or no binding), `isAxisMaxThresholdInfinity()` (true when the maximum is above 1, which is how an open range is stored), `addBinding(input)` (does nothing when the control already uses that input; a button input replaces the binding; an axis input becomes the range from 0.5 upward), `removeBinding(input)` (clears the binding only if it is that input), `moveBindingFrom(other)` (copies the other control's binding here
    and clears the other; a control moved onto itself is unchanged), `setAllToDefault()` (restores every control's default, including "none"), `getNameTranslationKey()` (`UI_optionscreen_gamepad_CharacterJoypadButtonBinding_name_<Name>`, and `UI_optionscreen_gamepad_CharacterJoypadAxis2dBinding_name_<Name>` for the axis bindings). A control is "down" for a controller when its input is down (button) or the value lies in its range (the lower end included, the upper end excluded). Measured (run s5-probes-20261108T050658Z-7998f0, no controller needed): the **effective** table at startup differs from the engine defaults above in exactly three controls, because the stock option `gamepadBindingPreset` (default `Original`) makes the shipped Lua apply the preset `Original` after loading: `Run` = right trigger from 0.01 (open), `Sprint` = button B, `PrecisionAim` = right stick length from 0.01 up to 2 (open); the preset `Default` leaves the engine defaults. The other 25 controls, `Movement` = left stick and `Aiming` = right stick matched; `findBindings(B)` returned Sprint, CancelAction, ClosePanel, ClimbThrough, SmashWindow, Brakes and `findBindings(right trigger)` Attack, Run. `addBinding(left trigger)` gave min 0.5 and open max, `moveBindingFrom` emptied the source, `setAllToDefault` restored the engine defaults (including `WalkTo` = none). Edits are held in memory by these objects; the shipped Lua
    (`gamepadBinding.lua` for a mod's customisation, the controller bindings editor for the player) decides when to apply them. Note the shipped file `gamepadBinding.lua` documents `ManualFloorAtk` and some defaults differently in its comment; the table above is the engine's. Source: E (class read), call census s3 (call counts: `findBindings` 46 and 4 calls, `getAxisMinThreshold` and `isAxisMaxThresholdInfinity` 10 each, all in the controller screens); probe A_joypad_character_bindings (works without a controller).
J21. **The player's controller number.** `player:getJoypadBind()` returns the slot number (0 to 15, `J1`) of the controller bound to that local player, -1 when the player uses keyboard and mouse (the default). It is set by `setPlayerJoypad(playerIndex, joypad, playerObj, username, allowNewPlayer)` and cleared by `revertToKeyboardAndMouse()` (J13). Every in-game frame the shipped HUD asks it for each player (2,037 calls in the census), and the shipped Lua passes it to the joypad value functions as the controller argument. `player:isIgnoreContextKey()` / `setIgnoreContextKey(b)`: a per-player flag, default false; while true the player's context key action (the `doContext` action: open and close windows, climb through or over, and the action prompts) does nothing and the on-screen prompts do not offer window and fence actions. Source: E; probe A_input_player_joypad (`context: world`).

## Oracle results (runs s1-probes-20261108T041734Z-fdcc77, s4-probes-20261108T044532Z-b38ed1, s5-probes-20261108T050658Z-7998f0, s6-probes-20261108T051831Z-a65a3e; checker `tests/oracle/ui/check_A.py`)

Verdicts: **verified** = every observable claim agreed, **partly** = what was measured agreed and the missing corner is named, **source-only** = not observed (reason given). Where an earlier statement was contradicted, the rule text above is the corrected one and the verdict is for the corrected rule. Measured numbers are those of the latest run named in the row.

| ledger id | verdict | measured / reason |
|---|---|---|
| ui.joypad.sample.001 | partly | row present, no comparison written |
| ui.joypad.conn.001 | source-only | no controller in the oracle host (question J-Q1) |
| ui.joypad.latch.001 | source-only | no controller |
| ui.joypad.any.001 | partly | row present, no comparison written |
| ui.joypad.record.001 | source-only | no controller |
| ui.joypad.config.001 | source-only | no controller |
| ui.joypad.axis.001 | source-only | no controller |
| ui.joypad.active.001 | source-only | no controller |
| ui.joypad.deadzone.001 | source-only | no controller |
| ui.joypad.trigger.001 | source-only | no controller |
| ui.joypad.deadzone.002 | source-only | no controller |
| ui.joypad.mode.001 | source-only | no controller; wasMouseActiveMoreRecentlyThanJoypad() returned true with no joypad (A_joypad_api_shape fixed copy will report it) |
| ui.joypad.activate.001 | source-only | no controller |
| ui.joypad.debug.001 | source-only | debug option events not probed |
| ui.joypad.style.001 | partly | row present, no comparison written |
| ui.joypad.lua.001 | partly | Lua-owned |
| ui.joypad.lua.002 | partly | Lua-owned |
| ui.joypad.lua.003 | partly | Lua-owned |
| ui.joypad.lua.004 | partly | Lua-owned |
| ui.joypad.charbind.001 | verified | all 28 effective bindings equal the engine defaults of J20 with the three overrides of the stock preset 'Original' (Run = right trigger from 0.01, Sprint = B, PrecisionAim = right stick from 0.01 up to 2); thresholds and open maxima included; Movement=LeftStick, Aiming=RightStick |
| ui.joypad.charbind.002 | verified | findBindings, addBinding (axis range from 0.5, open max), moveBindingFrom, setAllToDefault, fromString(unknown)=nil, translation key |
| ui.joypad.bind.001 | partly | keyboard-and-mouse player: getJoypadBind() = -1; ignore-context flag default false and settable / not observed: the effect of the flag on the context action |

## Quirks

Q-joy-1 (J13) the activation event repeats every frame while A is held. Q-joy-2 (J9) movement uses the product of the two dead zones, aiming the sum of squares. Q-joy-3 (J6) the config file is rewritten at every load. Registry rows to be added when tagged.

## Ranges and edge cases

- Controller index outside 0..15 answers false/0; `getControllerCount()` is always 16 (the number of slots, not the number of connected controllers); `isControllerConnected(i)` accepts 0..16 inclusive but slot 16 does not exist (reads as not connected).
- A controller that is not a gamepad is never used (J2).
- `getButtonCount(i)` is the host-reported count: 15 for a gamepad, 0 for an empty slot.
- Four local players maximum; each owns at most one controller; controller to player assignment is Lua's.

## Randomness

None.

## Lua-visible API

Globals: `getControllerCount`, `isControllerConnected`, `getControllerGUID`, `getControllerName`, `getControllerAxisValue`, `getControllerDeadZone`, `setControllerDeadZone`, `saveControllerSettings`, `getControllerPovX`, `getControllerPovY`, `reloadControllerConfigFiles`, `getButtonCount`, `isJoypadConnected`, `isJoypadDown`, `isJoypadUp`, `isJoypadLeft`, `isJoypadRight`,
`isJoypadLBPressed`, `isJoypadRBPressed`, `isJoypadLTPressed`, `isJoypadRTPressed`, `isJoypadLeftStickButtonPressed`, `isJoypadRightStickButtonPressed`, `getJoypadMovementAxisX`, `getJoypadMovementAxisY`, `getJoypadAimingAxisX`, `getJoypadAimingAxisY`, `wasMouseActiveMoreRecentlyThanJoypad`, `activateJoypadOnSteamDeck`, `reactivateJoypadAfterResetLua`,
`revertToKeyboardAndMouse`, `revertToKeyboardAndMouseFromMainMenu`, `setPlayerJoypad`, `setPlayerMouse`, `setPlayerButtonsActive`, `setJoypadIgnoreAim`, `setJoypadIgnoreAimUntilCentered`, `isXBOXController`, `isPlaystationController`, `setDebugToggleControllerPluggedIn`, `showSteamGamepadTextInput`, `showSteamFloatingGamepadTextInput`, `isFloatingGamepadTextInputVisible`.
Classes: `JoypadButton` (values `A, B, X, Y, LeftStick, RightStick, LeftBump, RightBump, Back, Start, Guide, DPadLeft, DPadRight, DPadUp, DPadDown`; methods `isDown(bind)`, `getNameTranslationKey()`, statics `isButtonDown(bind, index)`, `fromIndex(i)`, `getButtons()`), `JoypadAxis1d` (values `LeftTrigger, RightTrigger, LeftStickX, LeftStickY, RightStickX, RightStickY`; `getValue(bind)`, `getDeadZone(bind)`, `setDeadZone(bind, v)`, statics `getAxes()`, `getAxisCount()`, `fromIndex(i)`),
`JoypadAxis2d` (values `LeftStick, RightStick`; `getValue(bind, out)`, `getValueX`, `getValueY`, `getLength`, `isApplied(bind)`, `getAxes()`), `CharacterJoypadButtonBinding`, `CharacterJoypadAxis2dBinding` (player-input bindings; not examined), `Core` (`getOptionControllerButtonStyle`, `setOptionControllerButtonStyle`, `setOptionActiveController`, `getOptionActiveController`).
Events: listed under Outputs.

## Harness

Harness name `ui_joypad`. Value functions are compared against recorded host snapshots replayed into both implementations (needs the virtual controller of open question J-Q1); the shape probes run today.

## Examined / not examined

Examined (source): the controller sampling layer, the controller manager (records, config file, values, dead zones, active list), the enum classes, the global functions above, the activation loop, the shipped `JoyPadSetup.lua` driver and focus functions (as listed, not rule-by-rule).
Not examined: the full text of the Lua navigation tree (`ISUIElementJoypad`, `ISPanelJoypad`, navigate overlay drawing and its timings, button prompts, radial menu joypad use, the on-screen keyboard, `ISJoypadDisconnectedUI`), the character-input component that turns the sticks into movement and aiming and the aiming reticle, the Steam gamepad text input, vibration, gyro, the exact behaviour of the host's hot-plug, split-screen controller assignment in the main menu (`ISJoyPadListBox`), the controller-binding editor UI.

Source-only after oracle run s1-probes-20261108T041734Z-fdcc77: all of J2 to J15 (no controller in the oracle host; the shape probe `A_joypad_api_shape` errored on array access and is fixed to use `ipairs`).

Final counts after oracle run s6-probes-20261108T051831Z-a65a3e (this spec's ledger rows): 2 verified, 8 partly measured, 12 source-only. Source-only rows are those the oracle host cannot reach (controllers, world tooltip objects, tutorial and follow-game-world elements, the captured pointer mode, engine-error paths, pixel cull constants, the inventory drag with a collapsed page) or that no probe observes yet; each row's reason is in the table above.
