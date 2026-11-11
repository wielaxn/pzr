# Logging: a plan (owner request, 2026-11-10)

Goal: logging for debugging and for people who run the game, **on par with the original's logs and better where we can**: real debug and trace logging
that costs nothing when it is off (compiled out by feature flags, or a null sink at run time). Not scheduled; the order is in "Tasks". Status: plan only.

## Today

- 48 `eprintln!`/`println!` calls in `crates/` outside tests and examples, no levels, no categories, no files, no run-time switch.
- The stock side is specified only in part: `spec/protocol/server-persistence.md` PS6 (the server's `Logs/` set: `user`, `connections`, `chat`, `admin`, `pvp`,
  `DebugLog-server`, line forms, rotation into `logs_<date_time>/`), `spec/data/server-options.md` F6 (`-debuglog=<list>`, `-disablelog=<list>`,
  `-useTimeStampedLogFileNames`, `-debugLogFile`, `-console_dot_txt_size_kb`), `spec/ui/options.md` and `boot-and-flow.md` (`console.txt` gets all console
  output, size limited, `Logs/` files with a date stamp, `logs.zip`, `-debug` and `getDebug()`), `spec/ui/core-and-misc-api.md` (the log-writer calls Lua uses).
  **Not researched:** the stock's debug categories and their defaults, the exact line format of `console.txt` and `DebugLog` (level word, category, frame and
  time fields), the Lua `print` path, what `-debug` switches on, the size limit behaviour, the client's `Logs/` set.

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

- **L0 Research (spec writer, class E read allowed):** the stock's debug categories, defaults, `console.txt` and `DebugLog` line formats, Lua `print`, `-debug`, size limit, the
  client `Logs/` set; oracle: run the stock client and server with `-debuglog` lists and compare the files. Output: `spec/ui/logging.md` and ledger rows.
- **L1 The facade (`pz-log` in `crates/libs/`):** first a spike for the call-site facts (function, type, trait, file) on the `tracing` call-site cache; then the crate, levels, categories as constants per plugin, the features (`log-off`, `log-debug`, `log-trace`, `log-profile`),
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
