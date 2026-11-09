# User interface research: completeness argument

Ledger ids: ui.census.*, ui.coverage.*
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/ as a set"

Owner requirement (2026-11-07): the same whole-system research for the user interface as for the camera, with no guessing and no partial
sample. This file says what was searched, in what order, what the searches found, what is covered, and what was deliberately left out, so
a reader can judge whether the set is complete. Numbers are from the oracle runs named in `spec/ui/call-census.md` and the checkers
`tests/oracle/ui/check_A.py`, `check_B.py`, `check_C.py`.

## 1. The question the research answers

What must an engine do so that the shipped interface Lua (the `ISUI` toolkit and the screens built on it) and Lua mods run on it unmodified
and the player sees and feels the same game. The engine side of that is: the element tree and its frame, the drawing calls, textures and
fonts and text, translations, scaling, input and focus, the options and their files, the events and the order of the boot, and a set of
small engine-made widgets. The Lua side (what `ISUI` does with these) is not specified; it runs from the install.

## 2. How coverage was established (the searches, in order)

1. **Dynamic call census (ground truth for "what is called").** The stock client was run under the oracle with every engine function that Lua can
   reach wrapped by a counter (instance methods of all 1,044 exposed classes, functions of the class tables, global functions, the Lua
   library tables, the Lua callbacks the engine invokes on interface tables, all events), and driven through 43 stretches of a scripted visit:
   main menu (idle, hover), the options screen with each of its seven pages, the three new-game screens, the loading of the world, the HUD at
   rest and with the mouse over the world, the inventory (open, tooltip, context menu, drag, equipment), a world context menu, window drag,
   the crafting window, the health and the four other character windows, the world map (open, interact, close), a modal dialog, text entry, the
   pause menu, walking. Result (union of three runs of the visit, since the world differs a little from run to run): **2,452 distinct names** (1,664 engine names + 29 library functions + 745 Lua-callback pairs + 14 global
   functions the Lua defines). Every one of the 1,664 engine names is already in the server-context name list; none is client-only
   (`ui.census.client-only.001`). `spec/ui/call-census.md` lists them with screens, calls per frame and whether a specification names them.
2. **Static name list (upper bound of what could be called).** All 1,101 client and shared Lua files were read as data for the global function
   names and method names they use (names only): 591 global function names and 4,442 method names that some exposed class has
   (`tests/oracle/ui/static_census.py`). The dynamic census saw 84 of those 591 global function names called (and 1,380 instance method names,
   129 class-table functions); the other global names belong to screens and features the visit did not reach (below).
3. **Name-by-name cross check against the specifications.** Every census engine name was searched for in `spec/ui/*.md` and in every other
   spec and design document. Round one found 1,014 of 1,601 names missing from `spec/ui` (63 percent); three further rounds covered the
   interface-owned ones (input, elements, textures, fonts, options, core, audio, network); the table in `call-census.md` ("spec" column)
   now shows 1,002 names named in `spec/ui`, 365 only in another specification (map, simulation, audio), and 297 in none. The 297 are
   getters of the simulation that the HUD reads (world, items and players: crafting inputs, containers, clothing, food, weather, the
   randomized-building definitions run at world load) plus 8 texture-class names and 1 other; they are listed in `.local/ui-work/missing-names.tsv`
   (not committed) and their behaviour belongs to the simulation specs.
4. **Member tables of the engine classes that the interface owns.** Every Lua-visible member of the element class (160 names) and of the
   interface manager class table (138 names) is mapped to the rule that covers it (`element-tree.md`, "Coverage"); the 133 key constants of the keyboard table
   were read from the game's keyboard class; the 270 event names at the menu (272 in a game) are each a row of `events.md`;
   the 157 keys of the options file are a table in `options.md`; the 34 fonts of the font set were measured (`fonts-and-text.md`); the
   languages of the translation folder are listed in `translations.md`.
5. **Source read (class E) for the rules**, one engine class family at a time: the element and manager classes, the game window loop, the game
   states, the event manager, the core options class, the texture and font classes, the text manager, the translator, the input classes. Every rule
   carries its source; every number read from source was either reproduced by an oracle probe (status `verified`, `specified`) or kept
   `source-only` with the reason.
6. **Oracle probes and checkers.** 107 probe scripts (`tests/oracle/ui/probes`) run at the menu and in the solo world; 3 checkers compare the rows
   and pictures with the rules and print PASS / FAIL / NOT-OBSERVED per rule (`check_A.py`, `check_B.py`, `check_C.py`); extra runs at 1920x1080
   and 1024x768 and with the Chinese interface language for the scaling and font rules.

## 3. What each area covers, and its state

Ledger `spec/ledger/ui.tsv`, 673 rows at the end of the first research day (one per behaviour; the per-event rows are one row each): 280 `verified`, 92 `specified`, 299 `source-only`, 2 `unspecified`. Meaning: `verified` = confirmed by an oracle run,
`specified` = measured in part, `source-only` = read from the original's source and not observable or not yet observed (reason in the row's notes),
`unspecified` = open.

| Area (ledger prefix) | Spec | What it covers |
|---|---|---|
| tree, clip, cursor | element-tree.md | creation, parenting, z-order, visibility, enable, anchors, scroll, hit test, update/render order, stencil clip, deferred add and remove, small members, member coverage table |
| input, joypad, windows | input.md, joypad.md, windows-and-widgets.md | pointer and key dispatch, capture, double click, wheel, focus, text entry, key binding, pointer modes, controller focus and bindings, windows' saved layout, fades, blink, tooltips and menus (engine side) |
| widgets, javaw, luaw | widgets-java.md | engine-made widgets the Lua uses (transition, moodles, health panel, radial menu and bar, vehicle gauge, speed controls, text box), names found by the census |
| draw, tex, font, text, l10n | drawing.md, textures.md, fonts-and-text.md, translations.md | draw primitives and their arithmetic, colour quantisation, textures by name and pack, fonts and measuring, wrapping, languages |
| scale, stage | scaling.md, render-stage.md | resolution, font size option, no UI scale, viewports and split screen, the order of the stages after the world and the final pass |
| boot, events | boot-and-flow.md, events.md | start, Lua load order, screens, loading, frame order, pause, exit, reset; every event, dispatch rules |
| options, core, sounds | options.md, core-and-misc-api.md, ui-sounds.md | options file and getters/setters, key file, other persistent files, core object names, UI sounds |
| census | call-census.md | the work list for the Lua runtime |

## 4. What was deliberately not covered, and why

- **Screens the census did not visit:** multiplayer and server screens, the mods screen, challenges, the radio and vehicle windows, controller menus,
  the debug windows, the chat window, the survival guide, the credits (question `ui.census.screens.001`). Their engine names are bounded by the static list
  but their counts are unmeasured.
- **Controller (joypad) values:** the host has no virtual controller, so the controller rules stay `source-only` except the shape of the API
  (`joypad.md`).
- **Sound:** the oracle client runs with the audio engine silent (sound manager in its silent form), so UI sound calls returned 0 and rules U1 to U8
  stay `source-only`; see the audio specification and its call-trace plan.
- **Two or more local players:** not observable with one display and keyboard (rules marked source-only).
- **Names whose behaviour is simulation state** (278 above): covered by concept in the simulation specs; a name-level table is not written.
- **Newer data-driven 2D interface family and the debug editor screens:** not used by the shipped Lua of this build on the visited screens
  (17 of the 29 engine-made widget classes under the interface package have no use in the shipped client Lua; the 12 that have are covered in `widgets-java.md`, `element-tree.md` and `fonts-and-text.md`).
- **World-side mouse picking and the world context menu content:** the picker and the Lua context menus build on the simulation; only the engine
  primitives are specified (`input.md`, `widgets-java.md`).
- **The map screen** has its own specification set (`map-*.md`, written by another session); the census names of the map classes are counted there.
- **Timing of the logo and terms screens, loading-screen layout, quick tips:** pictures and fades with no probe.
- **Window resize while running, fullscreen and monitor switching:** need a harness extension (`scaling.md`).

## 5. What would change the conclusion

A new screen with an engine name outside the 1,664; a name used on a visited screen that the wrappers could not see (a function copied to a local
before the mod loaded: the mod loads after every shipped file); a rule read from source whose probe is `source-only`. The rows of the third kind are
the list of residual risk: `grep source-only spec/ledger/ui.tsv`.
