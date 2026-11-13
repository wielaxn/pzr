# Logging: a plan (owner request, 2026-11-10)

Goal: logging for debugging and for people who run the game, **on par with the original's logs and better where we can**: real debug and trace logging
that costs nothing when it is off (compiled out by feature flags, or a null sink at run time). Not scheduled; the order is in "Tasks". Status: plan only.

## Today

- 48 `eprintln!`/`println!` calls in `crates/` outside tests and examples, no levels, no categories, no files, no run-time switch.
- The stock side is specified only in part: `spec/protocol/server-persistence.md` PS6 (the server's `Logs/` set: `user`, `connections`, `chat`, `admin`, `pvp`,
  `DebugLog-server`, line forms, rotation into `logs_<date_time>/`), `spec/data/server-options.md` F6 (`-debuglog=<list>`, `-disablelog=<list>`,
  `-useTimeStampedLogFileNames`, `-debugLogFile`, `-console_dot_txt_size_kb`), `spec/ui/options.md` and `boot-and-flow.md` (`console.txt` gets all console
  output, size limited, `Logs/` files with a date stamp, `logs.zip`, `-debug` and `getDebug()`), `spec/ui/core-and-misc-api.md` (the log-writer calls Lua uses).
  **Researched (L0, 2026-11-11):** [spec/ui/logging.md](../../spec/ui/logging.md) (LG1 to LG34, tagged `must match` or `ours free`): the 76 categories and their defaults, the line format of
  `console.txt` and the DebugLog file, the Lua `print` and `writeLog` paths, what `-debug` switches on, the console size limit (the file is emptied at the limit; the stock keeps no
  previous copy, so "the previous one kept" below is an extension, not parity), the client's `Logs/` set and `logs.zip`, the crash facts, the identity rule (D240). Open: QUESTIONS "Logging, spec writer 2026-11-11".

## What we want

1. **One facade for the whole engine.** Levels `error`, `warn`, `info`, `debug`, `trace`; a **category** per plugin and per subsystem (net, lua, world, nav, animation, render, audio,
   settings, save, input, player, zombies ...), so one switch turns one area up. Recommended: the `tracing` crate (macros, targets as categories, spans for timing,
   subscriber layers) with `tracing-subscriber` for the sinks; a third-party crate with a justification row in `xtask/src/allowed.rs` as the conventions ask. Alternative: a
   small own facade over `log`. The owner decides; the rest of this plan holds for both.
2. **Zero cost when off.**
   - **Compile time:** cargo features map to the crate's `max_level` features: release builds compile out `debug` and `trace` unless `--features log-debug` / `log-trace`
     is given; a `log-off` build keeps only `error`. Hot paths (per-update systems, per-pixel loops) use `trace` only, so a default release build has no code there.
   - **Run time:** a category that is off is one cached branch (the facade's callsite cache) and no formatting; the null sink drops everything with no allocation. A test
     proves a disabled `debug!` does not evaluate its arguments.
3. **Parity files, in the stock's layout** (names and line forms from the specs above, our own message texts):
   - `console.txt` in the cache directory: all console output, size limited (`console_dot_txt_size_kb`), the previous one kept as the stock does.
   - `Logs/<date>_<kind>.txt` sets: client `DebugLog`, `user`, `chat`, `admin`, `pvp`, `connections` for the server; the previous set moved into `logs_<date_time>/`; the
     `useTimeStampedLogFileNames` switch; `-debuglog=<list>` and `-disablelog=<list>` with the stock's category names as aliases of ours.
   - `-debug` mode and `getDebug()` for Lua (the Lua class side is part of the UI task U5).
   - The Lua `print` and the log writers Lua calls (`DebugLog`/`DebugType` style calls the shipped Lua and mods make) go to the same sinks with the stock's category, so mod
     authors see the same console they do today.
4. **Filters with globs, changeable while running** (owner, 2026-11-10: pick the logs you need, not everything):
   - **Directive list:** `--log 'net.*=debug,nav.path*=trace,-net.packet.*,*=warn'`. A directive is a glob on the category path (dots separate the levels: `net.packet.login`)
     and an optional level; `-GLOB` removes a category; the most specific glob wins, later directives win ties. `?`, `*`, `**` (across levels) and `{a,b}` are enough.
     The same list goes in the settings file (`[log] filter = ...`) and an environment variable.
   - **Cheap by design:** a filter is compiled once into a matcher over the category names. Each call site (one per macro use, with its category and level) caches
     one answer, "on" or "off", together with the filter's **generation number**. The check at run time is one relaxed atomic load of the generation and one load of the
     call site's cached answer; the glob is matched **only when the generation changed** (once per call site after a filter change), never per message. A call site that
     is off formats nothing and allocates nothing. L1 has a benchmark gate: a disabled call site costs about as much as an untaken branch (the budget is set when
     measured: no per-message glob match, no lock, no allocation), and a test counts matcher runs to prove it.
   - **Where a line came from, and filtering on it (owner, 2026-11-10):** every call site knows five static facts, and a filter can match any of them, alone or all at once:
     the **category**, the **module path**, the **trait name**, the **type name** and the **function name**, and the **file path** (relative to the repository, with the line).
     A directive is a set of selectors joined with AND, then a level: `cat=net.* file=**/nav/** =trace`, `fn=*step* type=Player* =debug`, `trait=WorldView =trace`,
     `file=crates/plugins/simulation/zombies/** =debug`; a bare glob with no selector is a category glob (the form above). Several directives combine as before
     (most specific wins). Because all five facts are fixed when the code is compiled, a filter on any mix of them is still **one cached answer per call site and
     generation**: no extra cost per message, whatever selectors are used. Only the value filters (`--log-where`) look at run-time values.
   - **How the engine gets the facts:** the module path and the file and line come from the compiler (`module_path!`, `file!`, `line!`); the function name comes from the
     facade's macros through the nested-item `type_name` trick, a compile-time constant with no run-time cost (our systems are free functions, one per file, so the function
     name is the system's name and the file path names the system too); the type and trait names need help, because Rust gives no way to ask "which impl am I in":
     the facade has an attribute macro, `#[pz_log::source]`, for `impl` and `trait` blocks that records the type and the trait for every log call inside, and a plain
     `Self`-type fallback inside methods. L1 starts with a small spike that proves the three (function, type and trait, file) work with the `tracing` call-site cache, or says
     which of them need an own facade instead.
   - **In every log line:** the same facts, in a form that reads well: `[t=18234 f=18240] DEBUG nav.path | pz_nav::Finder::search (crates/plugins/simulation/nav/src/logic/search.rs:88) message`.
     `--log-source=full|short|none` chooses how much (short: `Finder::search`; none: category only), the JSON lines carry each fact as its own field, and a crash report's last
     lines use the full form. The trait is shown as `Type as Trait` where the call sits in a trait impl.
   - **Change it while the game runs:** the debug console command `log set GLOB[=LEVEL]`, `log add`, `log remove`, `log list` and `log reset`; the settings file reloaded
     on a signal or a command (`log reload`); a **control file** (`<cache>/log.filter`, polled twice a second, an empty or missing file means "as configured"); and
     the Lua call the shipped debug UI uses where the stock has one. A change bumps the generation, so it takes effect on the next call of each site, with no restart
     and no pause. Each change is itself logged at `info` ("log filter changed: old, new").
   - **Value filters (opt-in, a different cost):** `--log-where entity=zombie:12`, `chunk=337,298`, `player=0`, `square=10690,9377,0`, `plugin=nav`. A call site may carry
     such a key; the filter is then checked **after** the category answer is "on", so categories that are off never pay for it. Use: "trace the path finder, but only for
     this zombie", "log the world only for this chunk".
5. **Engine-specific debug logs people can use** (the stock has no equivalent; all off unless asked, all behind the filter above, all at `debug` or `trace`):
   - **Schedule and systems:** each stage's systems in order with their run times (`sched.stage.*`, `sched.system.*`), systems skipped by a run condition, the fixed-tick
     catch-up count, the resource and component each system reads and writes (the declared access), and a one-shot dump of the resolved schedule at start.
   - **Settings:** the resolved value of every switch, number, key and stock option with the layer it came from (`settings.resolve.*`), which `--set` won.
   - **World and saves:** chunk load, unload, dirty and write with the cause (`world.chunk.*`, `save.chunk.*`), the square and object counts, the erosion step applied.
   - **Net:** each packet in and out by id and name with size and the peer (`net.packet.<name>`), session phase changes, the queue the answer-delay lines hold, the server's
     checks (speed, anti-cheat) with the numbers.
   - **Lua:** every engine function a script called and how long it took (`lua.call.<class>.<method>`, the census tool made permanent), a Lua error with the Lua stack
     and the file and line, the events fired and their listeners in order (`lua.event.<name>`), a stub that returned a neutral value ("not yet": once per name).
   - **Simulation:** nav requests and the route found, zombie senses and target changes, fight rounds with the dice, the player's gait, turn and aim decisions per update
     (`player.step`: the step, the source, the clip travel), the animation node and track weights changed (`anim.node.*`), the vision cone result per observer.
   - **Render:** per frame pass times, draw and sprite counts, atlas growth and eviction, texture loads from the install, a shader compile, a canvas resize and the texture limit
     in force (`render.*`).
   - **Replay and bug reports:** `--log-bundle` packs the logs, the settings, the seed, the version and the position log of the session into one file with machine paths and
     the user name removed.
   - A **correlation id** per entity so one zombie can be followed through nav, senses, fight and animation by `entity=zombie:12`.
6. **Output and safety** (the plumbing under the above):
   - `--log-format json`: one JSON object per line (time, tick, frame, level, category, message, fields); the harness drivers read it instead of scraping text. Every
     text line also carries the tick and the frame (the stock's `f:` and `t:` fields).
   - An in-memory ring buffer of the last N lines at `debug`, kept even when the files are off, written out by a panic hook with the panic, the tick, the seed and the
     version, so a bug report needs no re-run.
   - Repeated identical lines collapse into "repeated N times"; a rate limit per category.
   - Passwords and tokens never reach a log at any level (a test over the login path, and a test that a registered server address and player name never appear in a default report, in any section).
   - A start-up banner: version, pinned build, profile and every switch that differs from the default.
7. **Rules for code:** `crates/` has no `println!`/`eprintln!` outside the log sink and the command-line output that is a program's result (xtask `check-logging`
   enforces it); a message says what happened and the values; an error carries the cause chain; no message text is copied from the original (docs/dev/conventions.md).

## Crash reports (owner, 2026-11-10)

Extremely detailed, because a report is the only thing a person can send us and we cannot ask them to reproduce. No parity with the original's crash output is needed: people
send that to The Indie Stone, and a crash of this engine must **not** go to them. So the top of every report says where it goes.

- **The top of the report: the links, ten times.** The first lines are a banner repeated ten times (and once more at the bottom, and on the console when the crash happens):
  "THIS IS A CRASH OF THE PZR ENGINE, NOT OF PROJECT ZOMBOID. DO NOT SEND IT TO THE INDIE STONE. REPORT IT HERE: <issues link> / <discord link>". The two links are two
  constants in one file (`crates/libs/log/src/report_links.rs`) that the owner sets; until they are set the banner prints `<ISSUES LINK NOT SET>` and a release build
  check (`xtask check-release`) fails while they are. The banner is plain text first so that no viewer, paste site or truncation can hide it.
- **What it holds (all of it, one text file and one JSON file, `Logs/crash-<date_time>.txt` and `.json`):**
  - **The failure:** the panic message and location, or the signal, or the fatal error with its cause chain; the thread name and id; a symbolised backtrace of that
    thread and of every other thread (release builds keep line tables for this: a cargo profile setting, no runtime cost); the async or Lua frames above it.
  - **What the engine was doing:** the tick and frame numbers, the stage and the system that was running (the scheduler records it in one atomic before each system), the
    systems that ran in the last ten ticks and their times, the fixed-tick catch-up state, the pause and game-speed state.
  - **The last log lines:** the ring buffer (item 6 above) at `debug` whatever the filter said, so the lines leading to the crash exist even with logging off.
  - **Version and build:** the engine version, the git revision and whether the tree was dirty, the build profile and features (`log-*`), the rustc version, the pinned game
    build and its checksums (`research-lock.json`), the hash of every loaded data file kind, the install's version file.
  - **Settings:** the profile and every setting that differs from the default (the start-up banner's list), the command line (paths and secrets removed), the stock options
    that differ, the mods and their load order, the Lua files loaded.
  - **The machine:** OS and kernel, CPU model and cores, memory total and free, the display server and scale, every GPU adapter wgpu saw with its backend, driver, device
    limits (texture size, buffer sizes) and the adapter in use, the surface format and size, the SDL version, the audio backend, the disk space of the cache directory.
  - **The world:** the seed, the player's position and level, the chunk and room, the counts of loaded chunks, entities by kind, zombies, items, the number of squares
    drawn, the save name as a hash, the in-game time and date, the sandbox values that differ, the world's last save time.
  - **The scripting state:** the Lua VM state (the script that was running, the Lua stack with file and line, the call in progress, the event being fired and its
    listener, memory in use, the GC state), the last 50 engine-function calls from Lua when `lua.call.*` was on, and any `not yet` stub hit.
  - **Render and audio:** the last frame times (the last 120), the pass in progress, atlas and texture memory, a wgpu validation message or device-lost reason, the shader
    that failed with the compiler message, the audio device state.
  - **Net:** the session phase, the server address as `server#N` by default, the last 50 packet ids and sizes in and out (never their contents), the time since the last packet,
    the last disconnect reason.
  - **Input:** the last 30 *action names* the input plugin produced (never raw keys and never text entry, so a typed password cannot be in a report).
  - **Resources:** the process's memory and threads, open files count, the time since start, and the largest allocations if the allocator tracks them (feature `log-alloc`).
- **Hangs and native crashes:** a watchdog thread writes the same report (without the panic) when the frame or the tick makes no progress for N seconds (a hang report, the
  process keeps running); a signal handler for a native crash (LuaJIT, FMOD, a driver) writes a minimal report with the thread's native backtrace using only
  async-signal-safe calls, and the next start completes it from the ring dump and offers it. A marker file means "the last run crashed": the next start prints the
  banner, the report's path and asks nothing else.
- **Privacy by default, because reports are pasted into public issues (owner, 2026-11-10):** redacted unless the person turns it off.
  - **Always out:** the user name and home path (`<home>`), passwords, tokens and Steam ids.
  - **Redacted by default:** server addresses and host names (shown as `server#1` and so on, the same value gets the same label inside one report, and the port class only:
    `local`, `lan` or `internet`), and **player names**: the local player, other players, the account name and the character name (`player#1`, `player#2`, the same rule). The
    same filter runs over the ring-buffer lines, the Lua stack, the command line, the settings, the mods list and the net section, by value (every name the engine knows is
    registered with the redactor when it is learned, so a name inside a log message is caught too), not by field only.
  - **Switch:** `--crash-redact=default|none|strict` (settings file `[crash] redact`). `strict` also hashes the save name, the seed, the world position and the mod names;
    `none` keeps everything but the always-out items.
  - A second copy that is **not** redacted is kept locally (`crash-<date_time>.full.txt`, never sent anywhere by us) for the person who wants to send it privately. The report
    says which fields were redacted and with which mode, and how to ask for the full copy.
- **A tool:** `pz-crash-report` (or `--crash-report FILE`) re-reads a report: it prints the summary, the failing system, the last lines and the machine, and checks that
  the banner and the links are present. Tests: a deliberate panic in a system, in a Lua call, in a render pass and a deliberate hang each produce a complete report with the
  banner ten times, no secret, the system's name and the ring lines.
- **Tasks:** L8 the report writer and the panic hook (after L1, uses the ring buffer); L9 the watchdog and the native signal handler; L10 the reader tool and the
  release check. The owner supplies the two links.

## Tasks

- **L0 Research (DONE 2026-11-11, spec writer; refined tasks L1 to L5 in `docs/plans/agent-queue.md`, "Logging pass"):** the stock's debug categories, defaults, `console.txt` and `DebugLog` line formats, Lua `print`, `-debug`, size limit, the
  client `Logs/` set; oracle: run the stock client and server with `-debuglog` lists and compare the files. Output: `spec/ui/logging.md` and ledger rows.
- **L1 The facade (`pz-log` in `crates/libs/`; DONE 2026-11-12 as the crate with both sets, the spike and decision are in "L1 spike and decision" below; wiring of flags, filters and call sites is L2 and L3):** first a spike for the call-site facts (function, type, trait, file) on the `tracing` call-site cache; then the crate, levels, categories as constants per plugin, the features (`log-off`, `log-debug`, `log-trace`, `log-profile`),
  the null sink, the console and file sinks, size-limited `console.txt`, the dated sets and their rotation, the output and safety items (6).
  Tests: zero evaluation when off, rotation, size limit, ring dump, JSON schema, secrets never logged.
- **L2 Filters, settings and command line:** the glob matcher over the five facts and the generation-cached call sites (in L1's crate, after its spike), `--log`, `--log-where`, `[log]`, the env variable, the control file, `--list-log-categories`, the stock's `-debuglog`/`-disablelog` aliases, the debug console commands (`log set|add|remove|list|reset|reload`).
- **L3 Migrate the 48 call sites** to categories and levels, then the engine debug logs of item 5, one plugin at a time with the plugin's other work; xtask `check-logging`; each plugin declares its categories next to its other declarations.
- **L4 Server logs:** the `user`, `connections`, `chat`, `admin`, `pvp` files in the line forms of PS6, written by the net, chat and admin plugins; harness: the stock proxy
  captures against our server's files.
- **L5 Lua side:** `print`, the `DebugLog`-style writers and `getDebug()` into the sinks (with U5).
- **L6 Tools:** the harness drivers read the JSON log; `--log-bundle`; the profiler spans into the profiler output.
- **L7 Docs:** a user page (where the logs are, how to turn a category up, how to report a bug with a bundle) and a developer page (how a plugin adds categories, which level for what).

Order: L0 and L1 first (one spec writer, one implementer, no shared files), then L2, L3, then L4 to L7 as the server, chat and Lua work reach them.

## L1 spike and decision: an own facade, no `tracing` (implementer, 2026-11-12)

**Question.** Can the `tracing` call-site cache carry the five static facts (category, module path, function, type and trait, file and line) so that a filter on any mix is one cached answer per call site and generation? Spike: a scratch crate (not committed) with a custom `Subscriber`, three call sites and counters.

**Result for `tracing`, and what it showed.**
- Category (`target`), module path, file and line are in every call site's `Metadata` for free. The cache works as the plan says: three sites called three times each gave 3 `register_callsite` calls, and after `rebuild_interest_cache()` one more call per site (6 in all), never one per message. A site whose interest is `never` cost 0.37 ns.
- The function, type and trait can be in `Metadata` only through the call site's `name`, which has to be a constant `&'static str`. The `type_name` trick the plan names is not a constant expression, so each function would need `#[pz_log::source]` (or a hand-written constant) to pack `function\x01type\x01trait` into the name. The spike did this by hand and the subscriber read all five facts at registration. It works, but it asks an attribute on every function that logs.
- The blocking point is the two sets. `tracing` caches **one** interest per site. Our compat set decides by the stock category's level and our native set by the glob filter, so a site is often "on" for one set and "off" for the other. With a mixed answer ("sometimes") `tracing` calls `enabled()` on every event (6 of 6 in the spike), and a per-set answer then needs a side table keyed by the site, looked up per message. That is the "one cached answer per call site and generation" requirement lost for exactly the case we have.

**Own facade (built, crate `pz-log`).** A call site is a `static` holding one 64-bit word: the generation in the upper bits and the **set mask** (compat, native, ring) in the lower. The check is two relaxed loads and a compare; on a mismatch the logger's filters run once and the word is stored. So the answer for both sets and any selector is one cached value per site and generation, and a test counts the filter's questions (2 sites, 1,000 calls each: 2 questions; a filter change or `advance_generation()`: 2 more). The five facts need no attribute: the macro declares a function inside the call and keeps a pointer to a function that returns `type_name_of_val` of it; the compiler prints `crate::mod::Type<_>::method::marker`, `<crate::Type<_> as crate::Trait>::method::marker`, `crate::mod::function::marker` and `...::{{closure}}::marker`, and `SourceFacts::parse` reads function, type and trait from it **once per site, when a filter or a sink first asks**. No cost at run time, no attribute. Measured (release, `cargo run --release -p pz-log --example disabled_cost`): a disabled `debug!` in a function that is not inlined costs the same as a call of an empty function (0.93 ns per iteration both); a written `info!` (compat console file and DebugLog file, two unbuffered writes) about 600 ns.

**Limits.** Rust documents the text of `type_name` as best effort, so the forms above are pinned by tests (`source_facts`, `native_set`); a toolchain change that breaks them fails a test. For a generic impl the type reads `Finder<_>`; a trait's default method gives the trait where a type would be (the type is not known there). `#[pz_log::source]` was **not** built; if a case needs the real type, it is the fallback and the facts struct already has the fields.

**Decision.** Own facade. `tracing` gives us ecosystem we would not use (we need the stock's exact line shape, two sets and our own filters), and the one thing it is good at, the per-site interest cache, is what the two-set design breaks. The only third-party crate is `libc` (local time for the stamps), already in the build through `wgpu` and `sdl3`; no `xtask` row is needed (the allowed table lists workspace crates, `pz-log` has an empty row) and the justification is in `docs/dev/conventions.md`, "Third-party crates".

## Two log sets: compat and native (owner, 2026-11-11)

- **Compat logs (default).** What the stock writes, in the stock's shapes and file names (`spec/ui/logging.md`, the `must match` rules: `console.txt`, `server-console.txt`, `Logs/` with `user`, `connections`, `chat`, `admin`, `pvp`, `cmd`, the level words and category names of `-debuglog` and `-disablelog`). Tools, log shippers, admin scripts and mods that read stock logs keep working. Only what the stock logs goes here, so nothing is added that a stock reader would trip on, beyond the identity line of D240 (LG33).
- **Native logs (opt in, can run beside compat or instead of it).** Our own: finer categories (`engine.args`, `net.transport`, `render.scene` and the rest of the proposed column in `spec/ui/logging-categories.tsv`), our own source fields (file, line, function, type, trait: the glob filters of the plan), spans and timings, JSON lines, our own file names and folder, with our paths and our names for things instead of the Java ones. Free format, so it can change between versions; a version number sits in its header.
- **One call, two outputs.** A log call carries its native category and level. A table maps a native category to the stock category it also appears under, if any (the `proposed_pzr_category` column read the other way); only those calls are written to the compat set, in the stock's line shape. A call with no stock equivalent goes to the native set only, so the compat files stay what a stock reader expects. Switches: `--log-compat=on|off` (default on), `--log-native=off|on|json` (default off), the same keys in the `[log]` settings, filters apply per set (a `-debuglog` list drives the compat set, the glob filters drive the native set).
- **What this changes in the tasks.** L1: the sinks are two sets behind the one facade; the compat sink is the one the L0 spec describes, the native sink is the plan's own design (JSON, spans, glob filters); the category map is data. L2: `-debuglog` and `-disablelog` act on the compat set, `--log` and `--log-where` on the native set. L3: each of the 46 sites gets a native category and, only if the stock logs the same thing, a stock one. L5: Lua `print` is a compat line (category Lua) and a native line.
- **Why.** The stock's format is shaped by Java (class names and thread fields, 76 coarse categories). Insisting on it everywhere would make our own debugging worse; dropping it would break the tools that read it. Two sets give both. The identity rule (D240) keeps a compat file from being mistaken for a stock one.

### Lua lines in both sets (owner, 2026-11-11)

- **The Lua logging is the same in both sets.** The shipped Lua's `print`, the `DebugLog`-style writers and the Lua error blocks (LG14) go to the compat set exactly as the stock writes them and also to the native set. The two sets differ only for the engine's own log calls.
- **The native set carries Lua lines with our source fields.** For a Lua `print` or error the native line gets the Lua file and line of the caller, the function name, the mod the file belongs to (from the path: install, workshop id, mod folder), and for an error the stack as data (frames with file, line, function) instead of text only. We own the LuaJIT fork, so the caller facts come from the runtime's own debug interface at the call (one `getinfo`-style lookup, done only when the native set is on and the level passes the filter; zero cost when it is off). The same glob filters then work on Lua: by file, by function, by mod.
- **What it needs.** L5 (the Lua side) writes both outputs from one hook on `print` and the writers; the caller lookup lives in the Lua host crate next to the print binding; the compat line stays byte-shaped as LG-rules say, with no extra fields. Test: one Lua `print` from a mod file gives one compat line in the stock shape and one native line with file, line, function and mod; with the native set off the lookup is not made (a counter in a test).

#### Filtering Lua lines like Rust lines (owner, 2026-11-11)

- **Same directive language, Lua facts.** The selectors of the Rust filters apply to a Lua line with the Lua call's own facts: `file=` matches the Lua file path (install-relative for the game's files, `workshop/<id>/...` or the mod folder for mods), `fn=` the Lua function name (a global, a method as `Class:method`, or `<anonymous>`), `type=` the Lua class (the `ISXxx` or table name the method hangs on, when the runtime can tell), `mod=` (new, Lua only: the mod id) and `cat=` as for Rust. `trait=` and `module=` have no Lua meaning and never match a Lua line. A level on a Lua line comes from the writer used (`print` is general, an error is error, `DebugLog` writers carry their own), and a Lua category from its stock category (`lua`, `mod`, or the one the writer names), so `cat=lua.* =off file=**/ISUI/** =debug` reads the same as a Rust directive.
- **One cached answer per Lua call site too.** A Lua call site is a function and line in a chunk, known when the chunk is loaded. The filter result is cached per (call site, generation) in a table the host keeps, so a `print` in a hot loop costs one table lookup when filtered out, not a debug lookup and a glob match each time. The caller lookup of the previous section is made only on a cache miss. A change of the filter bumps the generation, as for Rust.
- **Same switches.** `log set`, `log add`, `log list`, the control file and `--log` / `--log-where` take Lua selectors with no new syntax beyond `mod=`. `--log-where` can match Lua call arguments only through the line text (a Lua call has no typed fields), so a value filter on Lua means a substring or pattern on the message.
- **Hot reload of Lua** (the debug-mode `reloadLuaFile`) clears the call-site cache of that file.
- **Compat set unaffected.** The compat set filters only by the stock's category lists (`-debuglog`, `-disablelog`), as the stock does; the Lua selectors drive the native set.
- **Test (part of L2 and L5):** a mod file and a game file each `print` in a loop of 1,000 calls; `file=` and `mod=` and `fn=` directives turn exactly the matching lines on and off, a directive change takes effect on the next call, a filtered-out `print` makes no caller lookup (counter), and the compat file stays the same under every native filter.
