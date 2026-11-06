//! Roadmap step 2.8 spike: the interpreter patch series re-done on LuaJIT, with the JIT kept.
//!
//! One binary per LuaJIT build (stock or patched; see `build.sh`). Modes:
//!   ljp probe <variant> [--jit off|on] [--hotloop N]   run the 770-probe battery three ways (plain, after the
//!                                                       game's stdlib.lua, and after stdlib.lua plus the surface
//!                                                       shim); writes vmprobe_<variant>{,_stdlib,_surface}.jsonl
//!   ljp eval <file> [--jit off|on] [--hotloop N]        run one Lua test file of ours (the `jit` library is visible)
//!   ljp bench <variant> [--jit off|on] [--repeat N]     micro benchmarks, median of N runs
//!   ljp load <variant>                                  shipped-Lua load check (copied from spike 2.2)
//! Outputs go to `.local/spikes/luajit-patches/` (not in the repository).

mod load;

use mlua::{Lua, Table};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

/// The probe battery shared with the oracle mod: the same file runs inside the stock game server.
const PROBE: &str = include_str!("../../../tools/oracle_mod/media/lua/server/PzrLuaVm.lua");
/// Library-surface shim for LuaJIT (spike code): what the game's VM lacks is removed, the Java-side members added.
const SURFACE: &str = include_str!("surface_shim.lua.in");

struct Options {
    jit_on: bool,
    hotloop: Option<u32>,
    repeat: usize,
}

fn options() -> Options {
    let args: Vec<String> = std::env::args().collect();
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    Options {
        jit_on: value("--jit").is_none_or(|v| v != "off"),
        hotloop: value("--hotloop").and_then(|v| v.parse().ok()),
        repeat: value("--repeat").and_then(|v| v.parse().ok()).unwrap_or(9),
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn out_dir() -> PathBuf {
    let dir = repo_root().join(".local/spikes/luajit-patches");
    std::fs::create_dir_all(&dir).expect("create output dir");
    dir
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    let arg = args.get(2).cloned().unwrap_or_default();
    let opts = options();
    match mode {
        "probe" => {
            let install = oracle_path(&repo_root()).expect("no oracle path in .local/config.toml");
            let stdlib = install.join("stdlib.lua");
            probe(&arg, &opts, None, false);
            probe(&arg, &opts, Some(&stdlib), false);
            probe(&arg, &opts, Some(&stdlib), true);
        }
        "eval" => {
            let lua = new_vm(&opts);
            let code = std::fs::read(&arg).expect("read eval file");
            if let Err(e) = lua.load(&code[..]).set_name(format!("@{arg}")).exec() {
                eprintln!("eval failed: {e}");
                std::process::exit(1);
            }
        }
        "bench" => bench(&arg, &opts),
        "load" => load::run(&repo_root(), &out_dir(), &arg),
        _ => {
            eprintln!("usage: ljp probe|eval|bench|load <arg> [--jit on|off] [--hotloop N] [--repeat N]");
            std::process::exit(2);
        }
    }
}

/// Reads the `oracle = "..."` line from the config without a TOML parser.
fn oracle_path(root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join(".local/config.toml")).ok()?;
    let line = text.lines().find(|l| l.trim_start().starts_with("oracle"))?;
    Some(PathBuf::from(line.split('"').nth(1)?))
}

/// A VM with every standard library, with the JIT switched on or off and the hot-loop threshold set.
fn new_vm(opts: &Options) -> Lua {
    // SAFETY: loads the debug and jit libraries too, so tests and the battery see the full library set.
    let lua = unsafe { Lua::unsafe_new() };
    let mut setup = String::new();
    if cfg!(feature = "lua51") {
        return lua;
    }
    if !opts.jit_on {
        setup.push_str("jit.off() ");
    } else if let Some(n) = opts.hotloop {
        setup.push_str(&format!("jit.opt.start('hotloop={n}', 'hotexit=2') "));
    }
    lua.load(&setup).set_name("=jitsetup").exec().expect("jit setup");
    lua
}

/// Runs the shared probe battery and writes one JSON line per probe (same encoder as the oracle mod).
fn probe(variant: &str, opts: &Options, stdlib: Option<&Path>, surface: bool) {
    let lua = new_vm(opts);
    if let Some(path) = stdlib {
        // The game's stdlib.lua reads two iterator functions from the game's table library; stand-ins.
        lua.load("table.ipairs = ipairs table.pairs = pairs").exec().expect("stand-ins");
        let code = std::fs::read(path).expect("read stdlib file");
        lua.load(&code[..]).set_name("=stdlib").exec().expect("run stdlib file");
    }
    if surface {
        // The engine keeps the jit library for itself (JIT control) before the shim hides it from scripts.
        let jit: Table = lua.globals().get("jit").expect("jit library");
        lua.set_named_registry_value("pzr.jit", jit).expect("keep jit");
        lua.load(SURFACE).set_name("=surface").exec().expect("surface shim");
    }
    lua.load(PROBE).set_name("=PzrLuaVm").exec().expect("probe file");
    let api: Table = lua.globals().get("PzrLuaVm").expect("PzrLuaVm global");
    let lines = Rc::new(RefCell::new(Vec::<u8>::new()));
    let run: mlua::Function = api.get("run").expect("run");
    // A probe can take the host script down (an error no protected call catches, or a stopped script). The game's
    // runner records it as "host-abort: <text>" and starts again after it; so does this one.
    let mut from = 1i64;
    let count: i64 = api.get::<mlua::Function>("count").expect("count").call(()).expect("probe count");
    while from <= count {
        let done = Rc::new(std::cell::Cell::new(from - 1));
        let seen = done.clone();
        let sink = lines.clone();
        let json_line: mlua::Function = api.get("jsonLine").expect("jsonLine");
        let name_of: mlua::Function = api.get("name").expect("name");
        let tracking = lua
            .create_function(move |_, (i, name, text): (i64, mlua::LuaString, mlua::LuaString)| {
                seen.set(i);
                let line: mlua::LuaString = json_line.call(("luavm", i, name, text))?;
                let mut s = sink.borrow_mut();
                s.extend_from_slice(&line.as_bytes());
                s.push(b'\n');
                Ok(())
            })
            .expect("create tracking emit");
        match run.call::<()>((tracking, from)) {
            Ok(()) => break,
            Err(error) => {
                let aborted = done.get() + 1;
                let name: mlua::LuaString = name_of.call(aborted).expect("probe name");
                let text = format!("host-abort: {}", abort_text(&error));
                let line: mlua::LuaString = api
                    .get::<mlua::Function>("jsonLine")
                    .expect("jsonLine")
                    .call(("luavm", aborted, name, text))
                    .expect("abort line");
                let mut s = lines.borrow_mut();
                s.extend_from_slice(&line.as_bytes());
                s.push(b'\n');
                from = aborted + 1;
            }
        }
    }
    let text = lines.borrow().clone();
    let tag = match (stdlib.is_some(), surface) {
        (_, true) => "_surface",
        (true, false) => "_stdlib",
        (false, false) => "",
    };
    if surface {
        // Scripts cannot see jit any more; the engine still can.
        let jit: Table = lua.named_registry_value("pzr.jit").expect("kept jit");
        let status: mlua::Function = jit.get("status").expect("jit.status");
        let on: bool = status.call(()).expect("jit.status()");
        let visible: bool = lua.load("return jit ~= nil").eval().expect("visibility check");
        println!("surface: jit hidden from scripts = {}, engine-side jit.status() = {on}", !visible);
    }
    let path = out_dir().join(format!("vmprobe_{variant}{tag}.jsonl"));
    println!("{}: {} probes", path.display(), text.iter().filter(|b| **b == b'\n').count());
    std::fs::write(path, text).expect("write probes");
}

/// The text of an error that reached the host: the message of the runtime error, without the Lua traceback; a
/// stopped script has none ("None", as the game's host reports a missing message).
fn abort_text(error: &mlua::Error) -> String {
    let text = error.to_string();
    let first = text.lines().next().unwrap_or("");
    let first = first.strip_prefix("runtime error: ").unwrap_or(first);
    if first.starts_with("<lightuserdata") { "None".to_string() } else { first.to_string() }
}

/// Micro benchmarks (our own snippets), median of `--repeat` runs, milliseconds.
fn bench(variant: &str, opts: &Options) {
    let cases: &[(&str, &str)] = &[
        (
            "pairs over 100k string keys x10",
            "local t={} for i=1,100000 do t['k'..i]=i end local s=0 for r=1,10 do for k,v in pairs(t) do s=s+v end end",
        ),
        (
            "pairs over 1000-entry table x2000",
            "local t={} for i=1,1000 do t['k'..i]=i end local s=0 for r=1,2000 do for k,v in pairs(t) do s=s+v end end",
        ),
        (
            "pairs over array 1e6 x5",
            "local t={} for i=1,1000000 do t[i]=i end local s=0 for r=1,5 do for k,v in pairs(t) do s=s+v end end",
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
            "array fill + sum 1e6 x3",
            "local s=0 for r=1,3 do local t={} for i=1,1000000 do t[i]=i end for i=1,#t do s=s+t[i] end end",
        ),
        (
            "t[#t+1] append 1e6",
            "local t={} for i=1,1000000 do t[#t+1]=i end",
        ),
        (
            "table.insert 1e6",
            "local t={} for i=1,1000000 do table.insert(t,i) end",
        ),
        (
            "delete+reinsert string keys 20k x20",
            "local t={} for i=1,20000 do t['k'..i]=i end for r=1,20 do for i=1,20000,2 do t['k'..i]=nil end for i=1,20000,2 do t['k'..i]=i end end",
        ),
        (
            "modulo 1e7 (int and negative)",
            "local s=0 for i=1,10000000 do s=s+(i%7)+((-i)%5) end",
        ),
        (
            "modulo 1e7 floats",
            "local s=0 for i=1,10000000 do s=s+(i*0.5)%3.25 end",
        ),
        (
            "tostring 300k fractions",
            "local s=0 for i=1,300000 do s=s+#tostring(i*0.37) end",
        ),
        (
            "tostring 300k integers",
            "local s=0 for i=1,300000 do s=s+#tostring(i) end",
        ),
        (
            "concat number 300k",
            "local s=0 for i=1,300000 do s=s+#('x'..(i/7)) end",
        ),
        (
            "method calls 3e6",
            "local o={n=0} function o:inc() self.n=self.n+1 end for i=1,3000000 do o:inc() end",
        ),
        (
            "float multiply, independent 2e7",
            "local s=0 for i=1,20000000 do s=s+i*0.37 end",
        ),
        (
            "float multiply, dependent chain 2e7",
            "local x=1.0000001 for i=1,20000000 do x=x*1.0000001 end",
        ),
        (
            "float divide 2e7",
            "local s=0 for i=1,20000000 do s=s+i/7.5 end",
        ),
        (
            "vector math: dot and length 5e6",
            "local ax,ay,az,bx,by,bz=1.5,2.5,3.5,0.5,0.25,0.125 local s=0 for i=1,5000000 do local d=ax*bx+ay*by+az*bz s=s+math.sqrt(ax*ax+ay*ay+az*az)+d ax=ax+0.001 end",
        ),
        (
            "math.floor / math.ceil 2e7",
            "local s=0 for i=1,20000000 do s=s+math.floor(i*0.37)+math.ceil(i*0.11) end",
        ),
        (
            "string ops ASCII: # sub byte upper 3e6",
            "local w={'alpha','beta gamma','delta','epsilon zeta eta'} local n=0 for i=1,3000000 do local s=w[i%4+1] n=n+#s+#s:sub(2,4)+s:byte(1)+#s:upper() end",
        ),
        (
            "string find and gsub ASCII 5e5",
            "local s='the quick brown fox jumps over the lazy dog' local n=0 for i=1,500000 do n=n+(s:find('fox',1,true) or 0)+(s:find('%a+',5) or 0)+#s:gsub('o','0') end",
        ),
        (
            "string create and concat 3e6",
            "local n=0 for i=1,3000000 do local s='k'..(i%100) n=n+#s end",
        ),
        (
            "string ops non-ASCII (interpreter) 5e5",
            "local w={'caf\\195\\169','na\\195\\175ve','\\226\\130\\172100','plain'} local n=0 for i=1,500000 do local s=w[i%4+1] n=n+#s+#s:sub(2,4)+s:byte(2)+#s:upper() end",
        ),
        (
            "interpreted multiply (jit.off inner loop) 5e6",
            "local f=function(n) local s=0 for i=1,n do s=s+i*0.37 end return s end for r=1,5 do f(1000000) end",
        ),
    ];
    let lua = new_vm(opts);
    let mode = if cfg!(feature = "lua51") { "puc" } else if opts.jit_on { "jit" } else { "interp" };
    for (name, code) in cases {
        let f = lua.load(*code).into_function().expect("compile bench");
        let mut times: Vec<f64> = (0..opts.repeat)
            .map(|_| {
                let t = Instant::now();
                f.call::<()>(()).expect("run bench");
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "bench\t{variant}\t{mode}\t{name}\t{:.2}\t{:.2}\t{:.2}",
            times[times.len() / 2],
            times[0],
            times[times.len() - 1]
        );
    }
}
