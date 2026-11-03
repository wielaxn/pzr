//! Roadmap step 2.2 spike: load the shipped Lua on an embedded VM with a universal stub environment.
//!
//! Build one VM variant per run: `--features lua51`, `--features luajit` or `--features luajit52`.
//! Usage: `lua-load-spike [repo_root]`. Reads `.local/config.toml`, writes `.local/spikes/lua-load/`.

use mlua::chunk::ChunkMode;
use mlua::{Error, HookTriggers, Lua, Table, Value, VmState};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

mod pertick;

/// Variant name for output files. `LUA_VARIANT` at build time overrides it (used by `patches/build-variant.sh`
/// for builds against a patched Lua source tree).
#[cfg(feature = "lua51")]
const VARIANT: &str = match option_env!("LUA_VARIANT") {
    Some(v) => v,
    None => "lua51",
};
#[cfg(feature = "luajit")]
const VARIANT: &str = match option_env!("LUA_VARIANT") {
    Some(v) => v,
    None => "luajit",
};
#[cfg(feature = "luajit52")]
const VARIANT: &str = match option_env!("LUA_VARIANT") {
    Some(v) => v,
    None => "luajit52",
};

const PRELUDE: &str = include_str!("prelude.lua.in");
/// The probe battery shared with the oracle mod: the same file runs inside the stock game server.
/// Library-surface shim (spike code): removes what the game's VM lacks and adds the Java-side members.
const SURFACE: &str = include_str!("surface_shim.lua.in");
const PROBE: &str = include_str!("../../../tools/oracle_mod/media/lua/server/PzrLuaVm.lua");
const FILE_TIME_LIMIT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Outcome {
    Ok,
    Syntax,
    Runtime,
}

struct FileResult {
    rel: String,
    outcome: Outcome,
    message: String,
    detail: String,
    compile: Duration,
    run: Duration,
    by_require: bool,
}

struct Entry {
    rel: String,
    path: PathBuf,
    done: bool,
    loading: bool,
    value: Option<Value>,
}

#[derive(Default)]
struct State {
    entries: Vec<Entry>,
    by_name: HashMap<String, usize>,
    by_lower: HashMap<String, usize>,
    results: Vec<FileResult>,
    missing: BTreeMap<String, u32>,
    case_fallbacks: Vec<String>,
}

type Shared = Rc<RefCell<State>>;

fn main() {
    if std::env::args().any(|a| a == "--pertick") {
        pertick::run();
        return;
    }
    let root = std::env::args()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let install = oracle_path(&root).expect("no oracle path in .local/config.toml");
    let out_dir = root.join(".local/spikes/lua-load");
    std::fs::create_dir_all(&out_dir).expect("create output dir");
    // LUA_LOAD_ORDER=reverse stresses how much the outcome depends on load order.
    let reverse = std::env::var("LUA_LOAD_ORDER").is_ok_and(|v| v == "reverse");
    println!(
        "variant: {VARIANT} order: {}",
        if reverse { "reverse" } else { "sorted" }
    );
    if let Some(pos) = std::env::args().position(|a| a == "--eval") {
        // Runs one Lua file of our own in a plain VM (unit tests of the patches).
        let file = std::env::args().nth(pos + 1).expect("--eval <file>");
        let lua = Lua::new();
        lua.load(std::fs::read(file).expect("read eval file"))
            .exec()
            .expect("eval");
        return;
    }
    probe(&out_dir, None, false);
    probe(&out_dir, Some(&install.join("stdlib.lua")), false);
    probe(&out_dir, Some(&install.join("stdlib.lua")), true);
    if std::env::args().any(|a| a == "--probe-only") {
        return;
    }
    let lua_dir = install.join("media/lua");
    if std::env::args().any(|a| a == "--bench") {
        bench();
        bench_bridge();
        return;
    }
    let trace = std::env::args().any(|a| a == "--trace");
    for (ctx, roots) in [
        ("client", &["shared", "client"][..]),
        ("server", &["shared", "server"][..]),
        ("all", &["shared", "client", "server"][..]),
    ] {
        run_context(ctx, roots, &lua_dir, &out_dir, reverse, trace);
    }
}

/// Reads the `oracle = "..."` line from the config without a TOML parser.
fn oracle_path(root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join(".local/config.toml")).ok()?;
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("oracle"))?;
    let value = line.split('"').nth(1)?;
    Some(PathBuf::from(value))
}

/// Runs the shared probe battery in a fresh VM with every standard library loaded, prints a summary and
/// writes one JSON line per probe (same encoder as the oracle mod) to `vmprobe_<variant>.jsonl`. With a
/// `stdlib` file, that file runs first and the output is `vmprobe_<variant>_stdlib.jsonl`.
fn probe(out_dir: &Path, stdlib: Option<&Path>, surface: bool) {
    // SAFETY: loads the debug library too, so the battery sees the same library set on every variant.
    let lua = unsafe { Lua::unsafe_new() };
    if let Some(path) = stdlib {
        // The game ships a Lua file of library replacements; run it first to see what it changes.
        // It reads two iterator functions from the game's own table library; stand-ins keep it loadable.
        lua.load("table.ipairs = ipairs table.pairs = pairs")
            .exec()
            .expect("stand-ins");
        let code = std::fs::read(path).expect("read stdlib file");
        lua.load(&code[..])
            .set_name("=stdlib")
            .exec()
            .expect("run stdlib file");
    }
    if surface {
        lua.load(SURFACE)
            .set_name("=surface")
            .exec()
            .expect("surface shim");
    }
    lua.load(PROBE)
        .set_name("=PzrLuaVm")
        .exec()
        .expect("probe file");
    let api: Table = lua.globals().get("PzrLuaVm").expect("PzrLuaVm global");
    let lines = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sink = lines.clone();
    let json_line: mlua::Function = api.get("jsonLine").expect("jsonLine");
    let emit = lua
        .create_function(
            move |_, (i, name, text): (i64, mlua::LuaString, mlua::LuaString)| {
                // Strings stay Lua strings end to end: results can hold bytes that are not UTF-8.
                let line: mlua::LuaString = json_line.call(("luavm", i, name, text))?;
                let mut s = sink.borrow_mut();
                s.extend_from_slice(&line.as_bytes());
                s.push(b'\n');
                Ok(())
            },
        )
        .expect("create emit");
    let run: mlua::Function = api.get("run").expect("run");
    run.call::<()>(emit).expect("probe run");
    let text = lines.borrow().clone();
    println!(
        "-- vm probes: {} lines",
        text.iter().filter(|b| **b == b'\n').count()
    );
    let tag = match (stdlib.is_some(), surface) {
        (_, true) => "_surface",
        (true, false) => "_stdlib",
        (false, false) => "",
    };
    std::fs::write(out_dir.join(format!("vmprobe_{VARIANT}{tag}.jsonl")), text)
        .expect("write probes");
}

/// Files of one root in load order. Measured on the game (spikes/lua-vm-probe note): the whole relative path is
/// compared as one string, ASCII case-insensitive and then bytewise, so `a.lua` sorts before `a/b.lua`.
fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>, reverse: bool) {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
        for p in std::fs::read_dir(dir).expect("read_dir").flatten() {
            let p = p.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else if p.extension().is_some_and(|e| e == "lua") {
                let rel = p
                    .strip_prefix(base)
                    .expect("under base")
                    .to_string_lossy()
                    .into_owned();
                out.push((rel, p));
            }
        }
    }
    let first = out.len();
    walk(dir, base, out);
    out[first..].sort_by_key(|(rel, _)| (rel.to_ascii_lowercase(), rel.clone()));
    if reverse {
        out[first..].reverse();
    }
}

fn run_context(
    ctx: &str,
    roots: &[&str],
    lua_dir: &Path,
    out_dir: &Path,
    reverse: bool,
    trace: bool,
) {
    let mut st = State::default();
    let mut counts = Vec::new();
    for r in roots {
        let base = lua_dir.join(r);
        let mut files = Vec::new();
        collect(&base, &base, &mut files, reverse);
        counts.push(format!("{r}={}", files.len()));
        for (rel, path) in files {
            let name = rel.trim_end_matches(".lua").replace('\\', "/");
            let idx = st.entries.len();
            // First root wins for a module name; later roots only add the entry itself.
            st.by_name.entry(name.clone()).or_insert(idx);
            st.by_lower.entry(name.to_lowercase()).or_insert(idx);
            st.entries.push(Entry {
                rel: format!("{r}/{rel}"),
                path,
                done: false,
                loading: false,
                value: None,
            });
        }
    }
    let total = st.entries.len();
    let shared: Shared = Rc::new(RefCell::new(st));

    // SAFETY: trace mode needs the debug library to name functions; the prelude removes it again.
    let lua = if trace {
        unsafe { Lua::unsafe_new() }
    } else {
        Lua::new()
    };
    if trace {
        lua.globals().set("__PZR_TRACE", true).expect("trace flag");
    }
    let deadline = Rc::new(Cell::new(Instant::now() + FILE_TIME_LIMIT));
    install_host(&lua, &shared, &deadline);
    let stats_fn: mlua::Function = lua
        .load(PRELUDE)
        .set_name("=prelude")
        .call(())
        .expect("prelude");

    let t0 = Instant::now();
    for idx in 0..total {
        load_entry(&lua, &shared, &deadline, idx, false);
    }
    let wall = t0.elapsed();
    if trace {
        write_trace(&lua, &shared, ctx, out_dir);
        return;
    }
    let stats: Table = stats_fn.call(()).expect("stats");

    let st = shared.borrow();
    report(ctx, &counts, &st, wall, out_dir);
    write_surface(ctx, &stats, out_dir);
}

/// Real host pieces needed to get past load: `require`, the two network-role queries (single-player
/// answers), and the per-file time limit hook. Everything else unknown is a stub.
fn install_host(lua: &Lua, shared: &Shared, deadline: &Rc<Cell<Instant>>) {
    let g = lua.globals();
    let (st, dl) = (shared.clone(), deadline.clone());
    let require = lua
        .create_function(move |lua, name: String| {
            let name = name.trim_end_matches(".lua").to_owned();
            let found = {
                let mut s = st.borrow_mut();
                match s.by_name.get(&name).copied() {
                    Some(i) => Some(i),
                    None => {
                        let i = s.by_lower.get(&name.to_lowercase()).copied();
                        if i.is_some() {
                            s.case_fallbacks.push(name.clone());
                        }
                        i
                    }
                }
            };
            let Some(idx) = found else {
                *st.borrow_mut().missing.entry(name.clone()).or_default() += 1;
                return Err(Error::runtime(format!("module '{name}' not found")));
            };
            load_entry(lua, &st, &dl, idx, true);
            Ok(st.borrow().entries[idx]
                .value
                .clone()
                .unwrap_or(Value::Boolean(true)))
        })
        .expect("create require");
    g.set("require", require).expect("set require");
    for name in ["isClient", "isServer"] {
        let f = lua.create_function(|_, ()| Ok(false)).expect("create fn");
        g.set(name, f).expect("set fn");
    }
    let dl = deadline.clone();
    lua.set_hook(
        HookTriggers::new().every_nth_instruction(50_000),
        move |_, _| {
            if Instant::now() > dl.get() {
                Err(Error::runtime("execution time limit exceeded"))
            } else {
                Ok(VmState::Continue)
            }
        },
    )
    .expect("set hook");
}

/// Compiles and runs one entry once, recording the outcome. Failures are recorded, never propagated.
fn load_entry(
    lua: &Lua,
    shared: &Shared,
    deadline: &Rc<Cell<Instant>>,
    idx: usize,
    by_require: bool,
) {
    let (path, rel) = {
        let mut s = shared.borrow_mut();
        let e = &mut s.entries[idx];
        if e.done || e.loading {
            return;
        }
        e.loading = true;
        (e.path.clone(), e.rel.clone())
    };
    if let Ok(Some(mark)) = lua
        .globals()
        .raw_get::<Option<mlua::Function>>("__pzr_file")
    {
        let _ = mark.call::<()>(rel.as_str());
    }
    let mut result = FileResult {
        rel: rel.clone(),
        outcome: Outcome::Ok,
        message: String::new(),
        detail: String::new(),
        compile: Duration::ZERO,
        run: Duration::ZERO,
        by_require,
    };
    let mut value = None;
    match std::fs::read(&path) {
        Err(e) => {
            result.outcome = Outcome::Syntax;
            result.message = format!("read error: {e}");
        }
        Ok(bytes) => {
            let t = Instant::now();
            let compiled = lua
                .load(&bytes[..])
                .set_name(format!("@{rel}"))
                .set_mode(ChunkMode::Text)
                .into_function();
            result.compile = t.elapsed();
            match compiled {
                Err(e) => {
                    result.outcome = Outcome::Syntax;
                    result.message = first_line(&e.to_string());
                }
                Ok(f) => {
                    let saved = deadline.get();
                    deadline.set(Instant::now() + FILE_TIME_LIMIT);
                    let t = Instant::now();
                    let r = f.call::<Value>(());
                    result.run = t.elapsed();
                    deadline.set(saved);
                    match r {
                        Ok(v) => value = (!v.is_nil()).then_some(v),
                        Err(e) => {
                            result.outcome = Outcome::Runtime;
                            result.message = first_line(&e.to_string());
                            result.detail = e
                                .to_string()
                                .lines()
                                .take(14)
                                .collect::<Vec<_>>()
                                .join(" | ");
                        }
                    }
                }
            }
        }
    }
    let mut s = shared.borrow_mut();
    s.entries[idx].loading = false;
    s.entries[idx].done = true;
    s.entries[idx].value = value;
    s.results.push(result);
}

/// First message line with the offending source token removed (`near '...'` becomes `near <tok>`).
fn first_line(msg: &str) -> String {
    let line = msg
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches("syntax error: ");
    match line.find(" near ") {
        Some(p) => format!("{} near <tok>", &line[..p]),
        None => line.to_owned(),
    }
}

/// Message with the file:line prefix and every quoted part removed, for grouping by kind.
fn category(msg: &str) -> String {
    let rest = match msg.find(".lua:") {
        Some(p) => {
            let after = &msg[p + 5..];
            let digits = after.chars().take_while(char::is_ascii_digit).count();
            after[digits..].trim_start_matches(':').trim_start()
        }
        None => msg,
    };
    let mut out = String::new();
    let mut quoted = false;
    for c in rest.chars() {
        match (c, quoted) {
            ('\'', false) => {
                quoted = true;
                out.push_str("'_'");
            }
            ('\'', true) => quoted = false,
            (_, false) => out.push(c),
            _ => {}
        }
    }
    out
}

fn order_tag() -> &'static str {
    if std::env::var("LUA_LOAD_ORDER").is_ok_and(|v| v == "reverse") {
        "_reverse"
    } else {
        ""
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn report(ctx: &str, counts: &[String], st: &State, wall: Duration, out_dir: &Path) {
    let n = |o| st.results.iter().filter(|r| r.outcome == o).count();
    let by_req = st.results.iter().filter(|r| r.by_require).count();
    let compile: Duration = st.results.iter().map(|r| r.compile).sum();
    let run: Duration = st.results.iter().map(|r| r.run).sum();
    println!("== context {ctx} ({})", counts.join(" "));
    println!(
        "files={} ok={} syntax_fail={} runtime_fail={} loaded_early_by_require={by_req}",
        st.results.len(),
        n(Outcome::Ok),
        n(Outcome::Syntax),
        n(Outcome::Runtime)
    );
    println!(
        "time wall={:.0}ms compile_sum={:.0}ms run_sum(incl. nested requires)={:.0}ms",
        ms(wall),
        ms(compile),
        ms(run)
    );
    println!(
        "missing_modules={} (distinct) case_insensitive_require_fallbacks={}",
        st.missing.len(),
        st.case_fallbacks.len()
    );
    let mut cats: BTreeMap<(Outcome, String), u32> = BTreeMap::new();
    for r in st.results.iter().filter(|r| r.outcome != Outcome::Ok) {
        *cats.entry((r.outcome, category(&r.message))).or_default() += 1;
    }
    let mut cats: Vec<_> = cats.into_iter().collect();
    cats.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    for ((o, cat), c) in cats.iter().take(12) {
        let tag = if *o == Outcome::Syntax {
            "syntax"
        } else {
            "runtime"
        };
        println!("  {c:5} {tag}: {cat}");
    }
    let mut text = String::new();
    for r in &st.results {
        let tag = match r.outcome {
            Outcome::Ok => "OK",
            Outcome::Syntax => "SYNTAX",
            Outcome::Runtime => "RUNTIME",
        };
        let early = if r.by_require { " (via require)" } else { "" };
        let _ = writeln!(
            text,
            "{tag}\t{:.2}ms\t{}{early}\t{}",
            ms(r.compile + r.run),
            r.rel,
            r.message
        );
        if !r.detail.is_empty() {
            let _ = writeln!(text, "  DETAIL\t{}", r.detail);
        }
    }
    for m in &st.case_fallbacks {
        let _ = writeln!(text, "CASE_FALLBACK\t{m}");
    }
    for (m, c) in &st.missing {
        let _ = writeln!(text, "MISSING_MODULE\t{c}\t{m}");
    }
    let path = out_dir.join(format!("results_{VARIANT}_{ctx}{}.txt", order_tag()));
    std::fs::write(path, text).expect("write results");
}

type Counts = (u64, u64, u64);

fn read_counts(t: &Table) -> BTreeMap<String, Counts> {
    let mut out = BTreeMap::new();
    for (k, e) in t.pairs::<String, Table>().flatten() {
        let g = |f: &str| e.get::<f64>(f).unwrap_or(0.0) as u64;
        out.insert(k, (g("a"), g("c"), g("i")));
    }
    out
}

fn kind((_, c, i): Counts) -> &'static str {
    match (c > 0, i > 0) {
        (true, true) => "both",
        (true, false) => "function",
        (false, true) => "table",
        (false, false) => "value",
    }
}

fn write_surface(ctx: &str, stats: &Table, out_dir: &Path) {
    let paths = read_counts(&stats.get("paths").expect("paths"));
    let members = read_counts(&stats.get("members").expect("members"));
    let defined: BTreeSet<String> = stats
        .get::<Table>("defined")
        .expect("defined")
        .pairs::<String, Value>()
        .flatten()
        .map(|(k, _)| k)
        .collect();
    let engine = |p: &String| !defined.contains(p.split('.').next().unwrap_or(""));
    let globals: Vec<_> = paths
        .iter()
        .filter(|(p, _)| !p.contains('.') && engine(p))
        .collect();
    let dotted: Vec<_> = paths
        .iter()
        .filter(|(p, _)| p.contains('.') && engine(p))
        .collect();
    let lua_defined = paths
        .keys()
        .filter(|p| !p.contains('.') && !engine(p))
        .count();

    // Event names: second segment of `Events.<name>.Add|Remove` calls, and any `Events.<name>` access.
    let mut registered = BTreeSet::new();
    let mut touched = BTreeSet::new();
    for (p, c) in &dotted {
        let parts: Vec<_> = p.split('.').collect();
        if parts[0] == "Events" && parts.len() >= 2 {
            touched.insert(parts[1]);
            if parts.len() == 3 && matches!(parts[2], "Add" | "Remove") && c.1 > 0 {
                registered.insert(parts[1]);
            }
        }
    }

    let mut text = format!("# api surface: variant={VARIANT} context={ctx}\n");
    let _ = writeln!(text, "# columns: name accesses called indexed kind");
    for (title, rows) in [("globals", &globals), ("paths", &dotted)] {
        let _ = writeln!(text, "[{title}] {}", rows.len());
        for (p, c) in rows {
            let _ = writeln!(text, "{p}\t{}\t{}\t{}\t{}", c.0, c.1, c.2, kind(**c));
        }
    }
    let _ = writeln!(text, "[members] {}", members.len());
    for (p, c) in &members {
        let _ = writeln!(text, "{p}\t{}\t{}\t{}\t{}", c.0, c.1, c.2, kind(*c));
    }
    let _ = writeln!(text, "[events_registered] {}", registered.len());
    for e in &registered {
        let _ = writeln!(text, "{e}");
    }
    let suffix = if ctx == "all" {
        String::new()
    } else {
        format!("_{ctx}")
    };
    let path = out_dir.join(format!("api_surface_{VARIANT}{suffix}{}.txt", order_tag()));
    std::fs::write(path, text).expect("write surface");

    println!(
        "api: engine_globals={} dotted_paths={} member_names={} lua_defined_globals_excluded={lua_defined}",
        globals.len(),
        dotted.len(),
        members.len()
    );
    println!(
        "events: registered_via_Add_or_Remove={} accessed={}",
        registered.len(),
        touched.len()
    );
    let top = |rows: Vec<(&String, Counts)>, label: &str| {
        let mut rows = rows;
        rows.sort_by_key(|(n, c)| (std::cmp::Reverse(c.0), (*n).clone()));
        let list: Vec<_> = rows
            .iter()
            .take(30)
            .map(|(n, c)| format!("{n}:{}", c.0))
            .collect();
        println!("top30 {label}: {}", list.join(" "));
    };
    top(globals.iter().map(|(p, c)| (*p, **c)).collect(), "globals");
    top(members.iter().map(|(p, c)| (p, *c)).collect(), "members");
}

/// Trace mode output: the ordered effect list, then the final contents of the Lua-defined globals, then the
/// per-file outcome list (so a diff can tell a changed effect from a changed load result).
fn write_trace(lua: &Lua, shared: &Shared, ctx: &str, out_dir: &Path) {
    let get = |name: &str| -> mlua::Function {
        lua.globals()
            .raw_get::<mlua::Function>(name)
            .expect("trace function")
    };
    let lines: Table = get("__pzr_trace").call(()).expect("trace list");
    let dump: Table = get("__pzr_dump").call(()).expect("dump list");
    let mut text: Vec<u8> = Vec::new();
    for t in [lines, dump] {
        for line in t.sequence_values::<mlua::LuaString>().flatten() {
            text.extend_from_slice(&line.as_bytes());
            text.push(b'\n');
        }
    }
    for r in &shared.borrow().results {
        let tag = match r.outcome {
            Outcome::Ok => "OK",
            Outcome::Syntax => "SYNTAX",
            Outcome::Runtime => "RUNTIME",
        };
        text.extend_from_slice(format!("R {tag} {} {}\n", r.rel, r.message).as_bytes());
    }
    let tag = std::env::var("LUA_TRACE_TAG").unwrap_or_default();
    let path = out_dir.join(format!("trace_{VARIANT}_{ctx}{tag}.txt"));
    println!("trace {ctx}: {} bytes -> {}", text.len(), path.display());
    std::fs::write(path, text).expect("write trace");
}

/// Micro benchmarks of table-heavy Lua (our own snippets) with the VM chosen at build time: median of five runs.
fn bench() {
    let cases: &[(&str, &str)] = &[
        (
            "array fill+sum 1e6 x3",
            "local t={} for r=1,3 do for i=1,1000000 do t[i]=i end local s=0 for i=1,#t do s=s+t[i] end end",
        ),
        (
            "table.insert 1e6",
            "local t={} for i=1,1000000 do table.insert(t,i) end",
        ),
        (
            "string-key fill 200k + lookup x5",
            "local t={} for i=1,200000 do t['k'..i]=i end local s=0 for r=1,5 do for i=1,200000 do s=s+t['k'..i] end end",
        ),
        (
            "small objects 300k {x=,y=,z=}",
            "local a={} for i=1,300000 do a[i]={x=i,y=i,z=i} end local s=0 for i=1,#a do s=s+a[i].x+a[i].z end",
        ),
        (
            "pairs over 100k string keys x10",
            "local t={} for i=1,100000 do t['k'..i]=i end local s=0 for r=1,10 do for k,v in pairs(t) do s=s+v end end",
        ),
        (
            "ipairs over 1e6 x5",
            "local t={} for i=1,1000000 do t[i]=i end local s=0 for r=1,5 do for _,v in ipairs(t) do s=s+v end end",
        ),
        (
            "delete+reinsert 200k keys x5",
            "local t={} for i=1,200000 do t[i*7+0.5]=i end for r=1,5 do for i=1,200000 do t[i*7+0.5]=nil end for i=1,200000 do t[i*7+0.5]=i end end",
        ),
        (
            "number->string 300k",
            "local s=0 for i=1,300000 do s=s+#tostring(i*0.37) end",
        ),
        (
            "method calls 3e6",
            "local o={n=0} function o:inc() self.n=self.n+1 end for i=1,3000000 do o:inc() end",
        ),
    ];
    let lua = Lua::new();
    for (name, code) in cases {
        let f = lua.load(*code).into_function().expect("compile bench");
        let mut times: Vec<f64> = (0..5)
            .map(|_| {
                let t = Instant::now();
                f.call::<()>(()).expect("run bench");
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("bench\t{VARIANT}\t{name}\t{:.1}", times[2]);
    }
}

/// A stand-in engine object: getter-style methods, like the ones the shipped Lua calls tens of thousands of times.
struct Thing {
    x: f64,
    name: String,
}

impl mlua::UserData for Thing {
    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getX", |_, this, ()| Ok(this.x));
        methods.add_method_mut("setX", |_, this, v: f64| {
            this.x = v;
            Ok(())
        });
        methods.add_method("getName", |_, this, ()| Ok(this.name.clone()));
        methods.add_method("addTo", |_, this, v: f64| Ok(this.x + v));
    }
}

/// Same object, but the class's method table is an ordinary Lua table that Lua can reach through a global
/// (the way mods hook Java methods) and is the `__index` of the userdata.
struct Thing2 {
    x: f64,
}

impl mlua::UserData for Thing2 {
    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field_with(mlua::MetaMethod::Index, |lua| {
            let methods = lua.create_table()?;
            methods.set(
                "getX",
                lua.create_function(|_, this: mlua::UserDataRef<Thing2>| Ok(this.x))?,
            )?;
            methods.set(
                "setX",
                lua.create_function(|_, (mut this, v): (mlua::UserDataRefMut<Thing2>, f64)| {
                    this.x = v;
                    Ok(())
                })?,
            )?;
            lua.globals().set("Thing2Methods", methods.clone())?;
            Ok(methods)
        });
    }
}

/// Bridge costs (step 2.6 addendum): userdata method dispatch, a global function, a plain Lua method, state
/// creation, and whether Lua can reach and change a class's method table the way mods hook Java methods.
fn bench_bridge() {
    fn timed(label: &str, n: u64, mut f: impl FnMut()) {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t = Instant::now();
            f();
            best = best.min(t.elapsed().as_secs_f64());
        }
        println!(
            "bridge\t{VARIANT}\t{label}\t{:.1} ns per op",
            best * 1e9 / n as f64
        );
    }
    let lua = Lua::new();
    let obj = lua
        .create_userdata(Thing {
            x: 1.5,
            name: "thing".into(),
        })
        .expect("userdata");
    lua.globals().set("obj", obj).expect("set obj");
    let tick = lua.create_function(|_, ()| Ok(42.0f64)).expect("global fn");
    lua.globals().set("getTick", tick).expect("set fn");
    lua.load("plain = {x = 1.5} function plain:getX() return self.x end")
        .exec()
        .expect("plain");
    let n = 2_000_000u64;
    let run = |code: &str| {
        let f = lua.load(code).into_function().expect("compile");
        move || f.call::<()>(()).expect("run")
    };
    timed(
        "userdata getter obj:getX()",
        n,
        run("local o=obj for i=1,2000000 do local v=o:getX() end"),
    );
    timed(
        "userdata setter obj:setX(i)",
        n,
        run("local o=obj for i=1,2000000 do o:setX(i) end"),
    );
    timed(
        "userdata method returning a string",
        n,
        run("local o=obj for i=1,2000000 do local v=o:getName() end"),
    );
    timed(
        "host global function getTick()",
        n,
        run("for i=1,2000000 do local v=getTick() end"),
    );
    timed(
        "plain Lua method plain:getX()",
        n,
        run("local o=plain for i=1,2000000 do local v=o:getX() end"),
    );
    // Lifecycle: the game rebuilds its Lua state at launch, on leaving a save, and on debug reload.
    timed("create + drop a VM with all libraries", 200, || {
        for _ in 0..200 {
            drop(Lua::new());
        }
    });
    let obj2 = lua.create_userdata(Thing2 { x: 1.5 }).expect("userdata 2");
    lua.globals().set("obj2", obj2).expect("set obj2");
    timed(
        "userdata getter, method table is a Lua table",
        n,
        run("local o=obj2 for i=1,2000000 do local v=o:getX() end"),
    );
    let hook: String = lua
        .load(
            r#"
            local m = Thing2Methods
            local old = m.getX
            m.getX = function(self) return old(self) + 100 end
            return "hooked getX -> " .. tostring(obj2:getX()) .. "; setX still native: " .. tostring(obj2.setX ~= nil)
            "#,
        )
        .eval()
        .unwrap_or_else(|e| format!("error: {e}"));
    println!("bridge\t{VARIANT}\thook via exposed table\t{hook}");
    // Hooking: can Lua reach the method table of a host class and replace a method?
    let report: String = lua
        .load(
            r#"
            local mt = getmetatable(obj)
            local idx = mt and mt.__index
            local out = { "metatable:" .. type(mt), "__index:" .. type(idx) }
            if type(idx) == "table" then
              local old = idx.getX
              idx.getX = function(self) return old(self) + 100 end
              out[#out + 1] = "hooked getX -> " .. tostring(obj:getX())
            end
            return table.concat(out, " ")
            "#,
        )
        .eval()
        .unwrap_or_else(|e| format!("error: {e}"));
    println!("bridge\t{VARIANT}\thook probe\t{report}");
}
