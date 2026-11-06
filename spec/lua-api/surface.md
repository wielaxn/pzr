# Lua-visible API surface: classes, class tables, global functions, events

Ledger ids: lua.api.surface.001, lua.api.statics.001, lua.api.globals.001, lua.api.signatures.001, lua.api.events.001
Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-api/surface.md"

## Behaviour

Lua code in the game sees the engine through four kinds of names: (1) classes, each with a table of instance method names
in the global `__classmetatables`; (2) class tables, global tables such as `ArrayList` that hold static functions,
constants and `new`; (3) global functions such as `getPlayer`; (4) events in the global `Events`. This spec is the shape
and the counts of that surface on the stock dedicated server after the shipped Lua has loaded and the server has started.
How a call crosses the bridge is `spec/lua-bridge/lua-java-bridge.md`; what each name does is the spec of its area.
The complete name lists are generated from the user's install (below, "Where the lists live") and are not committed.

Everything here was measured with the oracle scenarios `api_dump` (plain server, names), `api_signatures` (server started
with `-Ddebug=true`, parameter lists) and one control probe for the origin of global functions. Each scenario was run twice
and the two runs have identical body lines (api_dump runs 20261105T013545Z-43918e and 20261105T013607Z-41fe0b;
api_signatures 20261105T013408Z-73a868 and 20261105T013432Z-f3ce38; probes `tools/oracle_mod/media/lua/server/PzrApiDump.lua`).

## Inputs

The installed game build and nothing else: the surface does not depend on the map, the seed, the sandbox settings or the
time (both runs used the same map setup; other settings were not varied, see Ranges).

## Outputs

Lists a harness compares (golden lines of the kinds `class`, `classtable`, `global_function`, `event`, `signatures`).

## Rules

### S. Classes (`__classmetatables`)

- **S1 Count.** `__classmetatables` has 1,044 entries on the plain server. Keys are class values whose `tostring` is
  `class <qualified name>` (1,035 entries) or `interface <qualified name>` (9 entries). The qualified names are in 7
  families by first segment: `zombie` (1,002 classes plus 7 interfaces), `java` (23 plus 2 interfaces), `fmod` (5), `org`
  (3, the vector classes of the maths library and the input library), `se` (2, the VM's own classes).
- **S2 Nested classes** have a `$` between outer and inner name (188 of the 1,044).
- **S3 Method table.** Each value has the key `__index`, a plain table from method name to function. 1,039 values have only
  `__index`; 5 are special (the string class carries the Lua string functions next to `__index`; the random class carries
  `random` and `seed`; the coroutine class carries the coroutine functions; and the two collection entries described in
  the bridge spec M8). 2 entries have no method names: one interface with an empty table, and the vector entry, whose
  `__index` is a function.
  Total method-table entries: 89,782 (inherited methods are repeated in each class, bridge spec M2); smallest 0, median 24,
  90th percentile 164, largest 2,244. 230 classes have 10 names or fewer.
- **S4 Names.** Method names are the names of the engine's methods unchanged: lower camel case, with `get` (4,477 of
  12,091 distinct names), `set` (2,332) and `is` (1,357) the commonest prefixes; 633 distinct names start with a capital
  letter and 33 contain an underscore. There are no renamed or prefixed forms.
- **S5 Overloads appear as one name.** A name with several signatures in the engine is one entry in the table (bridge spec
  O). The table gives no count of signatures; the signature measurement (S9) does.
- **S6 Static methods are not in the instance table.** Instance tables hold public non-static methods only (inherited
  included). Of 9,214 public instance method names the declared-method list shows for 615 classes, 3 are missing from the
  instance table (named in the comparison output of the harness). Static methods are in
  the class table (R below).

### R. Class tables (global tables with a `class` key)

- **R1 Count.** 997 global tables carry a `class` key (999 in debug mode). They belong to 995 classes: every one of
  those classes has a global named by its short name, and two of them have a second, different name (an alias: two
  classes, two extra names). 49 of the 1,044 classes have no global table (43 are nested classes; the other 6 include the
  string, random, vector and coroutine entries): they are reached only through values or through their outer class table.
- **R2 Nested class tables.** A class table holds nested class tables as members under the inner class's short name: 185
  of them, found through 69 of the 997 outer tables, under the inner short name (outer `$` inner in the class name).
  In all 185 cases the inner short name is also the name of a global; where two classes share a short name the global
  resolves to one of them (bridge spec M8).
- **R3 Members and kinds.** Over the 997 global class tables the members are: 11,373 functions (static methods and `new`),
  264 numbers, 213 strings, 154 booleans (static constants of those types, bridge spec V12), 856 integer-looking and 582
  decimal-looking userdata (static constants of other numeric types), 10,199 other userdata (997 `class` values and 9,202
  enum constants and other constants), 185 nested class tables, 8 other tables. The `class` key is in every table.
- **R4 `new`.** 715 of the 997 global class tables have `new` (constructors); 124 of the 185 nested tables do. 96 global
  tables hold only `class`.
- **R5 Static functions.** The functions in a class table other than `new` are the public static methods (the table also
  holds more than the class declares: 7,412 of its function names are not declared public static by the class itself). Of 1,948 public
  static names declared by 615 classes, 3 are not in the class table. 273 static names equal an instance method name of
  the same class.
- **R6 Aliases to oddities.** Entries without an ordinary class table: bridge spec M8.

### G. Global functions

- **G1 Count.** 850 global names have a function value (the oracle mod's own functions, whose names start with `Pzr`,
  excluded). The origin of each, found by offering it where a number is expected (the error text names the callee kind):
  706 are single-signature engine functions, 19 are overloaded engine functions, 102 are defined by Lua code (shipped
  server and shared Lua), 23 belong to the VM's own library (18 base functions such as `pcall`, `print`, `tostring`; 2
  table helpers; 2 loaders; 1 random helper).
- **G2 Names.** Engine global functions mostly start with a lowercase verb (`get` 269, `send` 70, `is` 66 over all 850);
  26 start with a capital (12 engine, 14 Lua-defined).
- **G3 Lua-defined functions are part of the surface.** The 102 Lua-defined global functions exist because the shipped
  Lua defines them; an engine that boots the shipped Lua gets them for free and must not provide them itself.

### E. Events

- **E1 Count.** `Events` has 267 entries (221 start with `On`; the rest are bare names such as the `Every...` timers).
  Their argument shapes, firing times and subscribers are not part of this spec (backlog HB-02).

### D. Debug-mode differences

- **D1** In debug mode `__classmetatables` has 1,047 entries (the class object, the method and the field classes are added
  at start; none appeared later during the run) and there are 999 class tables. The reflection helpers return values only in
  debug mode (bridge spec R1). All counts above are the plain server's.

### P. Parameter lists (debug mode)

- **P1 What can be listed.** The helpers (`getNumClassFunctions`, `getClassFunction`, `getMethodParameterCount`,
  `getMethodParameter`, `getNumClassFields`, `getClassField`) take an instance, so only classes with an instance in hand
  could be listed. By constructing with no arguments, reading constants and enum values, calling zero-argument getters
  of reached objects and instancing one object of each item type, instances were found for 616 of the 1,047 classes
  (356 by `new()`, 143 by constants and enum values, 22 by global getters, 15 by instancing item types, 80 by getters of
  reached objects); 431 had none (381 have a class table, 220 of those with a `new` that gave no instance with no
  arguments; 111 are nested; 8 are interfaces).
- **P2 The list is the declared members of the exact class.** For a class it lists the methods the class itself declares,
  public, protected and private (inherited ones are not repeated): 14,194 methods over the 616 classes, of which 12,213
  public (2,145 static), 1,688 private, 153 protected; and 16,079 fields. Each entry has the full signature text (modifiers,
  return type, declaring class, name, parameter types, `throws` for 361) and the parameter count. The count is the number
  of parameter types in the text for every entry.
- **P3 Parameter counts of the public methods:** 0: 5,418; 1: 4,281; 2: 1,305; 3: 526; 4: 262; 5: 117; 6 to 26: 304
  (largest 26). Commonest parameter types: `int` 2,563, `float` 2,147, text 1,652, `boolean` 1,096, `double` 598.
- **P4 Overloads.** Of 11,162 (class, name, static or not) groups of public declared methods, 701 have more than one
  signature (largest 15), 543 with different parameter counts.
- **P5 Rule S6 and R5 come from comparing these lists with the tables.** A method that is public and non-static in the
  declared list is in the instance table; a public static one is in the class table; non-public ones are mostly absent
  (45 non-public names also appear in the instance table; not explained).
- **P6 Second pass: constructing with arguments (b20, debug mode).** Of the 431 classes without an instance, 251 have a
  class table (global or nested) with `new`. Each was constructed with small argument sets tried in a fixed order
  (no arguments, nil, 0, text, true, an empty list, an empty map, an empty Lua table, then pairs and triples of nil,
  numbers and text, then 4 and 5 numbers) and the first call that returned an instance of a registered class was kept.
  **114 of the 251 gave an instance** (66 with one nil, 22 with no arguments (probably nested classes, which the first crawl did not try; not checked), 6 with two nils, 3 with two numbers, 3 with one text, 3 with a text and a number, 2 with one
  number, 2 with two texts, 2 with three texts, and one each for true, three numbers, three nils, four numbers, five
  numbers); 137 gave none (the summary
  lines say 137; the miss list in the golden has 135 names because two output lines were lost). Constructing never aborted the server, in
  7 chunk runs of up to 40 classes. The 114 classes add 4,510 declared methods (3,711 public, of which 173 static; 693
  private; 69 protected; 37 package-visible); of the public ones 1,840 take no parameters, 1,247 one, 350 two, 169
  three, 46 four, 15 five, 44 six or more. Fields were not listed in this pass. With the first crawl the signatures are known
  for 730 of the 1,047 classes; **317 remain without an instance** (of them 137 have `new` that needed other arguments,
  180 have no usable constructor table). Not tried: construction with Java values as arguments (positions, items,
  characters), instances from a loaded world (needs a player or a bot: squares, objects, zombies, vehicles), and
  factory functions. A repeat of one chunk (40 classes) gave the same hits and the same method sets; the helper's list
  order differs between runs for 6 of 25 hit classes (the first crawl sorts its rows, so its golden does not show it).
  (b20; run ids in `.local/golden/bridge/b20_*.txt`; new golden `pass2_ctor_args.jsonl` next to the first one.)
- **P7 Numeric-width overload groups** (candidates that differ only in numeric parameter width): 33 among the 616 first
  classes and 3 more among the 114 of the second pass (an add-text method of a radio object with float or int
  coordinates, 7 and 8 parameters; one chunk setter with int or byte). Which one runs is the bridge spec O6a.

## Quirks

None found. (The lazy appearance of classes in `__classmetatables` was looked for and not seen: 0 of the 1,047 entries
appeared during the crawl.)

## Ranges and edge cases

- Only the dedicated server's Lua context (shared and server Lua) was measured. A client context has more global
  functions and classes; not measured (docs/plans/roadmap.md, 6.3 entry).
- The surface was not varied by sandbox settings, game mode, or mods. Mods add globals and events but cannot add engine
  classes.
- Where an instance of a class could not be had (317 classes after the second pass, P6), only its names are known, not its
  parameter lists. That is the open item for signatures (QUESTIONS lua.api.signatures.001).
- Two runs per scenario were identical in every compared line; the `via` lines (how an instance was found) vary between
  runs and are not compared.

## Randomness

None. (Getter calls on sample objects in the signature scenario do not change the lists.)

## Lua-visible API

`__classmetatables`, class tables as globals, `Events`, `getNumClassFunctions`, `getClassFunction`, `getNumClassFields`,
`getClassField`, `getClassFieldVal`, `getMethodParameterCount`, `getMethodParameter`, `isDebugEnabled`. Names of classes and
functions are not repeated here: the lists are in the golden runs.

## Where the lists live

`.local/golden/api_dump/<run>/snapshots.jsonl` (3,343 body lines: 1,044 `class`, 1,182 `classtable`, 850 `global_function`,
267 `event`) and `.local/golden/api_signatures/<run>/snapshots.jsonl` (1,047 `signatures` or `no_instance` lines). They come
from the user's install; never committed. The engine's generated glue (step 6.2) is checked against them.

## Harness

`tools/parity/lua_api_surface/` (oracle scenario `api_dump`, optional `api_signatures`; blocked until `pz-lua-api` can list
its surface, `compare.py --self-test` checks the compare logic). Run with
`python3 tools/oracle/run.py --scenario api_dump` and `--scenario api_signatures`.
