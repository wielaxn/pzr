//! Roadmap step 2.7: per-tick Lua cost on a fake world. One process runs one workload on one VM variant.
//!
//! Engine objects are `mlua` userdata (one Rust type per fake class, so each class has its own method table that is
//! an ordinary Lua table, as in the bridge benchmark of spike 2.6). Classes are described from Lua (`__defclass`);
//! the generated methods are plain host functions: getters, setters, constants and no-op draw calls.

use super::*;
use mlua::{AnyUserData, MultiValue, UserData, UserDataRef, Variadic};
use std::collections::HashMap;

type Ten = (Value, Value, Value, Value, Value, Value, Value, Value, Value, Value);

thread_local! {
    static CLASSES: RefCell<HashMap<String, ClassInfo>> = RefCell::new(HashMap::new());
    static DRAWS: Cell<u64> = const { Cell::new(0) };
}

struct ClassInfo {
    slots: HashMap<String, usize>,
    defaults: Vec<Value>,
    create: fn(&Lua, Vec<Value>) -> mlua::Result<AnyUserData>,
}

/// A fake engine object of class number `C`; fields live in numbered slots.
struct Obj<const C: usize> {
    slots: RefCell<Vec<Value>>,
}

impl<const C: usize> UserData for Obj<C> {
    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field_with(mlua::MetaMethod::Index, |lua| {
            lua.globals().get::<Table>(format!("__PzrClass{C}"))
        });
    }
}

fn create_obj<const C: usize>(lua: &Lua, slots: Vec<Value>) -> mlua::Result<AnyUserData> {
    lua.create_userdata(Obj::<C> {
        slots: RefCell::new(slots),
    })
}

/// `NIL` in a class spec (the string "\0nil") stands for a real nil, which a Lua table cannot hold.
fn denil(v: Value) -> Value {
    match &v {
        Value::String(s) if s.as_bytes() == b"\0nil" => Value::Nil,
        _ => v,
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Builds the method table of class `C` from the spec table and registers the constructor.
fn define_class<const C: usize>(lua: &Lua, name: &str, spec: &Table) -> mlua::Result<Table> {
    let methods = lua.create_table()?;
    let mut slot_of: HashMap<String, usize> = HashMap::new();
    let mut defaults = Vec::new();
    if let Ok(fields) = spec.get::<Table>("fields") {
        let mut names: Vec<(String, Value)> = fields.pairs::<String, Value>().flatten().collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        for (i, (field, default)) in names.into_iter().enumerate() {
            slot_of.insert(field.clone(), i);
            defaults.push(denil(default));
            let cap = capitalise(&field);
            let get = lua.create_function(move |_, this: UserDataRef<Obj<C>>| {
                Ok(this.slots.borrow()[i].clone())
            })?;
            methods.set(format!("get{cap}"), get.clone())?;
            methods.set(format!("is{cap}"), get)?;
            let set = lua.create_function(move |_, (this, v): (UserDataRef<Obj<C>>, Value)| {
                this.slots.borrow_mut()[i] = v;
                Ok(())
            })?;
            methods.set(format!("set{cap}"), set)?;
        }
    }
    if let Ok(alias) = spec.get::<Table>("alias") {
        for (method, field) in alias.pairs::<String, String>().flatten() {
            let Some(&i) = slot_of.get(&field) else {
                return Err(mlua::Error::runtime(format!("{name}: alias to unknown field {field}")));
            };
            if method.starts_with("set") {
                let f = lua.create_function(move |_, (this, v): (UserDataRef<Obj<C>>, Value)| {
                    this.slots.borrow_mut()[i] = v;
                    Ok(())
                })?;
                methods.set(method, f)?;
            } else {
                let f = lua.create_function(move |_, this: UserDataRef<Obj<C>>| {
                    Ok(this.slots.borrow()[i].clone())
                })?;
                methods.set(method, f)?;
            }
        }
    }
    if let Ok(consts) = spec.get::<Table>("consts") {
        for (method, value) in consts.pairs::<String, Value>().flatten() {
            let value = denil(value);
            let f = lua.create_function(move |_, _: Ten| Ok(value.clone()))?;
            methods.set(method, f)?;
        }
    }
    if let Ok(noop) = spec.get::<Table>("noop") {
        for method in noop.sequence_values::<String>().flatten() {
            let f = lua.create_function(|_, _: Ten| {
                DRAWS.with(|d| d.set(d.get() + 1));
                Ok(())
            })?;
            methods.set(method, f)?;
        }
    }
    if let Ok(builtin) = spec.get::<Table>("builtin") {
        for (method, kind) in builtin.pairs::<String, String>().flatten() {
            let f = match kind.as_str() {
                // Text width: seven pixels a character, like a fixed-width font. Argument 3 is the text.
                "measure" => lua.create_function(|_, (_t, _f, s): (Value, Value, Option<mlua::LuaString>)| {
                    Ok(s.map_or(0.0, |s| s.as_bytes().len() as f64 * 7.0))
                })?,
                other => return Err(mlua::Error::runtime(format!("unknown builtin {other}"))),
            };
            methods.set(method, f)?;
        }
    }
    lua.globals().set(format!("__PzrClass{C}"), methods.clone())?;
    CLASSES.with(|c| {
        c.borrow_mut().insert(
            name.to_owned(),
            ClassInfo {
                slots: slot_of,
                defaults,
                create: create_obj::<C>,
            },
        )
    });
    Ok(methods)
}

macro_rules! by_index {
    ($idx:expr, $f:ident($($a:expr),*)) => {
        match $idx {
            0 => $f::<0>($($a),*), 1 => $f::<1>($($a),*), 2 => $f::<2>($($a),*), 3 => $f::<3>($($a),*),
            4 => $f::<4>($($a),*), 5 => $f::<5>($($a),*), 6 => $f::<6>($($a),*), 7 => $f::<7>($($a),*),
            8 => $f::<8>($($a),*), 9 => $f::<9>($($a),*), 10 => $f::<10>($($a),*), 11 => $f::<11>($($a),*),
            12 => $f::<12>($($a),*), 13 => $f::<13>($($a),*), 14 => $f::<14>($($a),*), 15 => $f::<15>($($a),*),
            16 => $f::<16>($($a),*), 17 => $f::<17>($($a),*), 18 => $f::<18>($($a),*), 19 => $f::<19>($($a),*),
            20 => $f::<20>($($a),*), 21 => $f::<21>($($a),*), 22 => $f::<22>($($a),*), 23 => $f::<23>($($a),*),
            24 => $f::<24>($($a),*), 25 => $f::<25>($($a),*), 26 => $f::<26>($($a),*), 27 => $f::<27>($($a),*),
            28 => $f::<28>($($a),*), 29 => $f::<29>($($a),*), 30 => $f::<30>($($a),*), 31 => $f::<31>($($a),*),
            32 => $f::<32>($($a),*), 33 => $f::<33>($($a),*), 34 => $f::<34>($($a),*), 35 => $f::<35>($($a),*),
            36 => $f::<36>($($a),*), 37 => $f::<37>($($a),*), 38 => $f::<38>($($a),*), 39 => $f::<39>($($a),*),
            _ => Err(mlua::Error::runtime("too many fake classes")),
        }
    };
}

/// A Java-style list handed to Lua: `size`, `get` (zero based), `add`, `contains` and friends.
struct JList(RefCell<Vec<Value>>);

impl UserData for JList {
    fn add_methods<M: mlua::UserDataMethods<Self>>(m: &mut M) {
        m.add_method("size", |_, this, ()| Ok(this.0.borrow().len() as f64));
        m.add_method("isEmpty", |_, this, ()| Ok(this.0.borrow().is_empty()));
        m.add_method("get", |_, this, i: f64| {
            this.0
                .borrow()
                .get(i as usize)
                .cloned()
                .ok_or_else(|| mlua::Error::runtime("list index out of range"))
        });
        m.add_method("add", |_, this, v: Value| {
            this.0.borrow_mut().push(v);
            Ok(true)
        });
        m.add_method("contains", |_, this, v: Value| Ok(this.0.borrow().iter().any(|x| *x == v)));
        m.add_method("indexOf", |_, this, v: Value| {
            Ok(this.0.borrow().iter().position(|x| *x == v).map_or(-1.0, |p| p as f64))
        });
        m.add_method("remove", |_, this, v: Value| {
            let mut l = this.0.borrow_mut();
            match l.iter().position(|x| *x == v) {
                Some(p) => {
                    l.remove(p);
                    Ok(true)
                }
                None => Ok(false),
            }
        });
        m.add_method("clear", |_, this, ()| {
            this.0.borrow_mut().clear();
            Ok(())
        });
    }
}


/// Calls every handler in the list for each of `count` argument sets; returns (calls, errors).
fn fire(
    handlers: &Table,
    stats: Option<&Table>,
    count: usize,
    args_for: impl Fn(usize) -> Vec<Value>,
) -> mlua::Result<(f64, f64)> {
    let fs: Vec<mlua::Function> = handlers.sequence_values::<mlua::Function>().flatten().collect();
    let mut ns = vec![0u128; fs.len()];
    let mut errs = vec![0u32; fs.len()];
    let mut first: Vec<Option<String>> = vec![None; fs.len()];
    let timed = stats.is_some();
    let mut total_errors = 0.0;
    for i in 0..count {
        for (h, f) in fs.iter().enumerate() {
            let args = MultiValue::from_iter(args_for(i));
            let t = if timed { Some(Instant::now()) } else { None };
            let r = f.call::<()>(args);
            if let Some(t) = t {
                ns[h] += t.elapsed().as_nanos();
            }
            if let Err(e) = r {
                errs[h] += 1;
                total_errors += 1.0;
                if first[h].is_none() {
                    first[h] = Some(e.to_string());
                }
            }
        }
    }
    if let Some(stats) = stats {
        for h in 0..fs.len() {
            let e: Table = stats.get(h + 1)?;
            e.set("calls", e.get::<f64>("calls").unwrap_or(0.0) + count as f64)?;
            e.set("ns", e.get::<f64>("ns").unwrap_or(0.0) + ns[h] as f64)?;
            e.set("errs", e.get::<f64>("errs").unwrap_or(0.0) + errs[h] as f64)?;
            if let Some(m) = &first[h] {
                e.set("err", m.clone())?;
            }
        }
    }
    Ok(((count * fs.len()) as f64, total_errors))
}

/// Registers the host side of the fake engine: `__defclass`, `__new`, `__list`, global constants.
pub fn install_fake_engine(lua: &Lua) -> mlua::Result<()> {
    let g = lua.globals();
    let next_class = Rc::new(Cell::new(0usize));
    g.set(
        "__defclass",
        lua.create_function(move |lua, (name, spec): (String, Table)| {
            let idx = next_class.get();
            next_class.set(idx + 1);
            by_index!(idx, define_class(lua, &name, &spec))
        })?,
    )?;
    g.set(
        "__new",
        lua.create_function(|lua, (class, init): (String, Option<Table>)| {
            let (create, mut slots, index) = CLASSES.with(|c| {
                let c = c.borrow();
                let info = c.get(&class).ok_or_else(|| mlua::Error::runtime(format!("no fake class {class}")))?;
                Ok::<_, mlua::Error>((info.create, info.defaults.clone(), info.slots.clone()))
            })?;
            if let Some(init) = init {
                for (k, v) in init.pairs::<String, Value>().flatten() {
                    let i = *index
                        .get(&k)
                        .ok_or_else(|| mlua::Error::runtime(format!("{class} has no field {k}")))?;
                    slots[i] = denil(v);
                }
            }
            create(lua, slots)
        })?,
    )?;
    g.set(
        "__list",
        lua.create_function(|lua, items: Option<Table>| {
            let v: Vec<Value> = items.map(|t| t.sequence_values::<Value>().flatten().collect()).unwrap_or_default();
            lua.create_userdata(JList(RefCell::new(v)))
        })?,
    )?;
    // __gconst(name, value): a host global function that returns a fixed value (getPlayer, getCell, ...).
    g.set(
        "__gconst",
        lua.create_function(|lua, (name, value): (String, Value)| {
            let f = lua.create_function(move |_, _: Ten| Ok(value.clone()))?;
            lua.globals().set(name, f)
        })?,
    )?;
    // __gindex(name, table): a host global function f(i) returning table[i + 1] (getSpecificPlayer).
    g.set(
        "__gindex",
        lua.create_function(|lua, (name, table): (String, Table)| {
            let f = lua.create_function(move |_, (i, _r): (f64, Variadic<Value>)| table.raw_get::<Value>(i as i64 + 1))?;
            lua.globals().set(name, f)
        })?,
    )?;

    // __fire_each(handlers, list, stats): the engine calling every handler once per object (zombie update and
    // similar); __fire_once(handlers, ...): once with the given arguments. `stats[i]` (optional) is a table that gets
    // calls, errors, ns and the first error text added for handler i.
    g.set(
        "__fire_each",
        lua.create_function(|_, (handlers, objs, stats): (Table, AnyUserData, Option<Table>)| {
            let list = objs.borrow::<JList>()?;
            let n = list.0.borrow().len();
            fire(&handlers, stats.as_ref(), n, |i| vec![list.0.borrow()[i].clone()])
        })?,
    )?;
    g.set(
        "__fire_once",
        lua.create_function(|_, (handlers, stats, args): (Table, Option<Table>, Variadic<Value>)| {
            let args: Vec<Value> = args.into_iter().collect();
            fire(&handlers, stats.as_ref(), 1, |_| args.clone())
        })?,
    )?;
    let epoch = Instant::now();
    g.set(
        "getTimestampMs",
        lua.create_function(move |_, _: ()| Ok(epoch.elapsed().as_millis() as f64))?,
    )?;
    g.set(
        "getTimestamp",
        lua.create_function(move |_, _: ()| Ok(epoch.elapsed().as_secs() as f64))?,
    )?;
    g.set("__draws", lua.create_function(|_, _: ()| Ok(DRAWS.with(Cell::get) as f64))?)?;
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------

struct Options {
    workload: String,
    ticks: usize,
    warmup: usize,
    setup_game: bool,
    jit_off: bool,
    mods: Vec<String>,
    zombies: usize,
    players: usize,
    items: usize,
    jit_trace: bool,
    profile: bool,
}

fn arg_value(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == name).and_then(|p| args.get(p + 1).cloned())
}

fn parse_options() -> Options {
    let num = |name: &str, default: usize| arg_value(name).and_then(|v| v.parse().ok()).unwrap_or(default);
    Options {
        workload: arg_value("--pertick").expect("--pertick <workload>"),
        ticks: num("--ticks", 2000),
        warmup: num("--warmup", 500),
        setup_game: arg_value("--setup").is_none_or(|v| v == "game"),
        jit_off: std::env::var("PZR_JIT").is_ok_and(|v| v == "off"),
        mods: arg_value("--mods").map(|v| v.split(',').map(str::to_owned).collect()).unwrap_or_default(),
        zombies: num("--zombies", 1000),
        players: num("--players", 1),
        items: num("--items", 60),
        jit_trace: std::env::args().any(|a| a == "--jit-trace"),
        profile: std::env::args().any(|a| a == "--profile"),
    }
}

const SETUP_FAKEWORLD: &str = include_str!("fakeworld.lua.in");
const SETUP_WORKLOADS: &str = include_str!("workloads.lua.in");
const TRACE_HOOK: &str = include_str!("jittrace.lua.in");
const WORKSHOP: &str = "/.local/share/Steam/steamapps/workshop/content/108600";

/// Lua folders of one Workshop item: the `common` and the newest numbered version folder of each of its mods.
fn mod_lua_roots(item: &str) -> Vec<(String, PathBuf)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mods_dir = PathBuf::from(format!("{home}{WORKSHOP}/{item}/mods"));
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(&mods_dir) else { return out };
    for m in rd.flatten() {
        let mut versions: Vec<PathBuf> = std::fs::read_dir(m.path())
            .map(|r| r.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
            .unwrap_or_default();
        versions.sort();
        let pick: Vec<PathBuf> = versions
            .iter()
            .filter(|p| p.file_name().is_some_and(|n| n == "common"))
            .chain(versions.iter().rev().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("42"))).take(1))
            .cloned()
            .collect();
        for v in pick {
            let lua = v.join("media/lua");
            if lua.is_dir() {
                out.push((format!("mod{item}"), lua));
            }
        }
    }
    out
}

fn find_vmdef(root: &Path) -> Option<Vec<u8>> {
    let build = root.join(".local/spikes/lua-load/target-luajit/release/build");
    let mut stack = vec![build];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.file_name().is_some_and(|n| n == "vmdef.lua") {
                return std::fs::read(p).ok();
            }
        }
    }
    None
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[idx]
}

fn json_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '"' => "\\\"".to_owned(),
            '\\' => "\\\\".to_owned(),
            c if (c as u32) < 32 => " ".to_owned(),
            c => c.to_string(),
        })
        .collect()
}

pub fn run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let install = oracle_path(&root).expect("no oracle path in .local/config.toml");
    let lua_dir = install.join("media/lua");
    let opt = parse_options();

    // Files in load order: shared, client, server; shipped before mod files within a root.
    let mut st = State::default();
    let mut counts = Vec::new();
    let mod_roots: Vec<(String, PathBuf)> = opt.mods.iter().flat_map(|m| mod_lua_roots(m)).collect();
    for r in ["shared", "client", "server"] {
        let mut sources: Vec<(String, PathBuf)> = vec![(r.to_owned(), lua_dir.join(r))];
        for (tag, dir) in &mod_roots {
            sources.push((format!("{tag}/{r}"), dir.join(r)));
        }
        for (label, base) in sources {
            if !base.is_dir() {
                continue;
            }
            let mut files = Vec::new();
            collect(&base, &base, &mut files, false);
            counts.push(format!("{label}={}", files.len()));
            for (rel, path) in files {
                let name = rel.trim_end_matches(".lua").replace('\\', "/");
                let idx = st.entries.len();
                st.by_name.entry(name.clone()).or_insert(idx);
                st.by_lower.entry(name.to_lowercase()).or_insert(idx);
                st.entries.push(Entry {
                    rel: format!("{label}/{rel}"),
                    path,
                    done: false,
                    loading: false,
                    value: None,
                });
            }
        }
    }
    let total = st.entries.len();
    let shared: Shared = Rc::new(RefCell::new(st));

    // SAFETY: the trace hook needs the jit and debug libraries; the benchmark workloads never touch them.
    let lua = unsafe { Lua::unsafe_new() };
    let jit_global: Option<Table> = lua.globals().get("jit").ok();
    let has_jit = jit_global.is_some();
    install_fake_engine(&lua).expect("fake engine");
    if has_jit {
        lua.globals().set("__jit", jit_global.clone()).ok();
    }
    lua.globals().set("__getinfo", lua.load("return debug.getinfo").eval::<Value>().unwrap_or(Value::Nil)).ok();
    lua.globals().set("__collectgarbage", lua.load("return collectgarbage").eval::<Value>().unwrap_or(Value::Nil)).ok();
    let cfg = lua.create_table().expect("cfg");
    for (k, v) in [("zombies", opt.zombies), ("players", opt.players), ("items", opt.items)] {
        cfg.set(k, v as f64).expect("cfg");
    }
    lua.globals().set("__cfg", cfg).expect("cfg");

    if opt.jit_trace {
        // The LuaJIT build generates `jit/vmdef.lua` (error and bytecode names); it is not embedded, so read it from
        // the build output and register it as a module.
        if let Some(code) = find_vmdef(&root) {
            let loader = lua.load(code).set_name("=vmdef").into_function().expect("vmdef");
            let package: Table = lua.globals().get("package").expect("package");
            let preload: Table = package.get("preload").expect("preload");
            preload.set("jit.vmdef", loader).expect("preload set");
        }
        lua.load(TRACE_HOOK).set_name("=jittrace").exec().expect("trace hook");
    }
    if opt.setup_game {
        lua.load("table.ipairs = ipairs table.pairs = pairs").exec().expect("stand-ins");
        let code = std::fs::read(install.join("stdlib.lua")).expect("stdlib");
        lua.load(&code[..]).set_name("=stdlib").exec().expect("stdlib run");
        lua.load(SURFACE).set_name("=surface").exec().expect("surface");
    }
    lua.load(SETUP_FAKEWORLD).set_name("=fakeworld").exec().unwrap_or_else(|e| panic!("fakeworld: {e}"));

    let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_secs(5)));
    install_host(&lua, &shared, &deadline);
    let _stats: mlua::Function = lua.load(PRELUDE).set_name("=prelude").call(()).expect("prelude");

    let t0 = Instant::now();
    for idx in 0..total {
        load_entry(&lua, &shared, &deadline, idx, false);
    }
    let load_ms = ms(t0.elapsed());
    // The load phase used an instruction-count hook (and stub bookkeeping); both must be gone before timing,
    // because LuaJIT does not compile traces while a hook is set.
    lua.remove_hook();
    lua.load("if __pzr_lean then __pzr_lean() end").exec().ok();
    let (ok, syntax, runtime) = {
        let s = shared.borrow();
        let n = |o| s.results.iter().filter(|r| r.outcome == o).count();
        (n(Outcome::Ok), n(Outcome::Syntax), n(Outcome::Runtime))
    };
    if std::env::args().any(|a| a == "--stubdebug") {
        lua.globals().set("__pzr_stub_debug", true).expect("debug flag");
    }
    if opt.jit_off {
        lua.load("__jit.off()").exec().expect("jit.off");
    }
    if opt.jit_trace {
        lua.load("__jit_reset()").exec().expect("trace reset");
    }

    lua.load(SETUP_WORKLOADS).set_name("=workloads").exec().unwrap_or_else(|e| panic!("workloads: {e}"));
    let setup: mlua::Function = lua.globals().get::<Table>("W").and_then(|w| w.get("prepare")).expect("W.prepare");
    // Watchdog for the setup: an endless loop in a fake-world corner becomes an error with a traceback.
    let wd_start = Instant::now();
    lua.set_hook(HookTriggers::new().every_nth_instruction(1_000_000), move |lua, _| {
        if wd_start.elapsed() > Duration::from_secs(20) {
            let mut where_ = String::new();
            for level in 0..10 {
                lua.inspect_stack(level, |d| {
                    where_ += &format!(" {}:{}", d.source().short_src.unwrap_or_default(), d.current_line().unwrap_or(0));
                });
            }
            Err(Error::runtime(format!("workload setup watchdog: 20 s; stack:{where_}")))
        } else {
            Ok(VmState::Continue)
        }
    })
    .expect("watchdog");
    let prepared = setup.call::<()>(opt.workload.clone());
    lua.remove_hook();
    if let Err(e) = prepared {
        println!("RESULT {{\"workload\":\"{}\",\"error\":\"{}\"}}", opt.workload, json_escape(&e.to_string()));
        return;
    }
    let tick: mlua::Function = lua.globals().get::<Table>("W").and_then(|w| w.get("tick")).expect("W.tick");
    let call = |f: &mlua::Function| -> Result<(), String> { f.call::<()>(()).map_err(|e| e.to_string()) };

    let mut first_error = String::new();
    let mut errors = 0usize;
    for _ in 0..opt.warmup {
        if let Err(e) = call(&tick) {
            errors += 1;
            first_error = e;
        }
    }
    let mem_before_gc = lua.used_memory();
    let mut times = Vec::with_capacity(opt.ticks);
    for _ in 0..opt.ticks {
        let t = Instant::now();
        let r = call(&tick);
        times.push(t.elapsed().as_secs_f64() * 1e6);
        if let Err(e) = r {
            errors += 1;
            first_error = e;
        }
    }
    // Allocation per tick: collector stopped, a fixed number of ticks, memory difference.
    lua.gc_collect().ok();
    lua.gc_stop();
    let probe_ticks = 200usize;
    let m0 = lua.used_memory();
    for _ in 0..probe_ticks {
        let _ = call(&tick);
    }
    let alloc_bytes = (lua.used_memory().saturating_sub(m0)) as f64 / probe_ticks as f64;
    lua.gc_restart();
    let draws: f64 = lua.load("return __draws()").eval().unwrap_or(0.0);
    let steady_mem = lua.used_memory();
    let _ = mem_before_gc;

    let mut sorted = times.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = times.iter().sum::<f64>() / times.len().max(1) as f64;
    let extra: String = lua
        .globals()
        .get::<Table>("W")
        .and_then(|w| w.get::<mlua::Function>("report"))
        .and_then(|f| f.call::<String>(opt.profile))
        .unwrap_or_default();
    let jit_report: String = if opt.jit_trace {
        lua.load("return __jit_report()").eval::<String>().unwrap_or_default()
    } else {
        String::new()
    };
    println!(
        "RESULT {{\"variant\":\"{VARIANT}\",\"jit\":\"{}\",\"setup\":\"{}\",\"workload\":\"{}\",\"ticks\":{},\"median_us\":{:.3},\"mean_us\":{:.3},\"p99_us\":{:.3},\"p999_us\":{:.3},\"min_us\":{:.3},\"alloc_bytes_per_tick\":{:.0},\"errors\":{},\"first_error\":\"{}\",\"load_ms\":{:.0},\"files_ok\":{ok},\"files_syntax\":{syntax},\"files_runtime\":{runtime},\"draw_calls\":{:.0},\"lua_mem_kb\":{},\"extra\":{},\"jit_report\":\"{}\"}}",
        if !has_jit { "none" } else if opt.jit_off { "off" } else { "on" },
        if opt.setup_game { "game" } else { "raw" },
        opt.workload,
        times.len(),
        percentile(&sorted, 0.5),
        mean,
        percentile(&sorted, 0.99),
        percentile(&sorted, 0.999),
        sorted.first().copied().unwrap_or(0.0),
        alloc_bytes,
        errors,
        json_escape(&first_error),
        load_ms,
        draws,
        steady_mem / 1024,
        if extra.is_empty() { "{}".to_owned() } else { extra },
        json_escape(&jit_report),
    );
    let _ = MultiValue::new();
}
