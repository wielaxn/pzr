#!/usr/bin/env python3
"""Prepares the Lua API surface list that `pz-lua-api` loads at run time (roadmap step 6.2).

    python3 tools/gen_lua_api/gen_lua_api.py [--golden-root DIR] [--out FILE]
    python3 tools/gen_lua_api/gen_lua_api.py --self-test

Reads the local oracle runs `api_dump` (class, class-table, global-function and event names), `api_signatures`
(parameter lists of the classes an instance could be had for) and `lua_globals` (the callback names the data scripts
use) from `.local/golden/`, and writes one text file, by default `.local/lua-api/surface.txt`.

The output is game interface data observed at run time. It is never committed: `.local/` is ignored, and the crate
builds and passes its tests without the file (a small hand-written list stands in). The later `pz-prepare` step will
make the same file from the user's own install; this script is the stand-in until that exists.

File format (UTF-8, one record per line, fields separated by a tab, lists by a comma; the first line is the magic):

    pz-lua-api surface v1
    class     <long name> <index type> <metatable keys> <global names> <instance method names>
    table     <path> <long name of the class> <members as name:kind>
    function  <name> <origin>
    event     <name>
    callback  <dotted name>
    signature <long name of the class> <static 0|1> <return type> <method name> <parameter types>
    constant  <table path> <member> <long name of the value's class, or empty> <text the value prints as>
    shape     <path> <members as name:kind>        (tables the engine makes: package tables and the like)
    fired     <position> <event name> <argument types>   (events that fire before the server start event, in order)

The last three come from the optional `lua_values` run; a list made without it still loads.
Python 3.11+, standard library only. Our own code; it reads data files and copies no game code.
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GOLDEN_ROOT = ROOT / ".local" / "golden"
DEFAULT_OUT = ROOT / ".local" / "lua-api" / "surface.txt"
MAGIC = "pz-lua-api surface v1"
MODIFIERS = {
    "public", "protected", "private", "static", "final", "abstract", "native", "synchronized", "default",
    "strictfp", "transient", "volatile",
}


def latest_valid_run(folder):
    """Newest run folder whose meta.json says valid, or None."""
    for run in sorted((p for p in Path(folder).glob("2*") if p.is_dir()), reverse=True):
        try:
            if json.loads((run / "meta.json").read_text()).get("valid") is True:
                return run
        except (OSError, ValueError):
            continue
    return None


def read_rows(run):
    return [json.loads(line) for line in (run / "snapshots.jsonl").read_text().splitlines() if line.strip()]


def clean(text):
    assert "\t" not in text and "\n" not in text, f"name with a control character: {text!r}"
    return text


def simple_name(qualified):
    """The part after the last dot, array brackets kept."""
    return qualified.rsplit(".", 1)[-1]


def parse_signature(row_class, method):
    """(static, return type, name, parameter types) of a public method line, or None for other lines."""
    text = method["sig"].split(" throws ")[0]
    head = text[: text.index("(")]
    tokens = head.split(" ")
    modifiers = [t for t in tokens if t in MODIFIERS]
    rest = [t for t in tokens if t not in MODIFIERS]
    if "public" not in modifiers or len(rest) != 2:
        return None
    returns, qualified = rest
    name = qualified.rsplit(".", 1)[-1]
    return ("static" in modifiers, simple_name(returns), name, list(method["p"]))


def class_records(rows):
    for row in rows:
        if row.get("kind") == "class":
            fields = [
                "class", row["class"], row["index_type"], ",".join(row["meta_keys"]),
                ",".join(row["globals"]), ",".join(row["methods"]),
            ]
            yield fields


def table_records(rows):
    for row in rows:
        if row.get("kind") == "classtable":
            yield ["table", row["path"], row["class"], ",".join(row["members"])]


def simple_records(rows, kind, record, *keys):
    """Records named `record` made of the `keys` fields of the golden lines of the given kind."""
    for row in rows:
        if row.get("kind") == kind:
            yield [record, *[row[k] for k in keys]]


def signature_records(rows):
    for row in rows:
        if row.get("kind") != "signatures":
            continue
        for method in row["methods"]:
            parsed = parse_signature(row["class"], method)
            if parsed:
                static, returns, name, params = parsed
                yield ["signature", row["class"], "1" if static else "0", returns, name, ",".join(params)]


ENGINE_SHAPE_ROOTS = ("java", "org", "se", "fmod", "zombie", "Hook", "CoopServer", "VoiceManager", "array")


def one_line(text):
    return text.replace("\t", " ").replace("\r", " ").replace("\n", " ")


def value_records(values):
    """The `constant`, `shape` and `fired` records of the lua_values run (an empty run gives none)."""
    for row in values:
        kind = row.get("kind")
        if kind == "constant":
            yield ["constant", row["path"], row["member"], row["class"], one_line(row["text"])]
        elif kind == "shape" and row["path"].split(".")[0] in ENGINE_SHAPE_ROOTS:
            yield ["shape", row["path"], ",".join(row["members"])]
        elif kind == "event_fired":
            yield ["fired", str(row["position"]), row["name"], ",".join(row["arg_types"])]


def build_lines(api_dump, signatures, globals_run, values=()):
    """The surface file as a list of lines; every list sorted so two runs of the generator give equal files."""
    records = []
    records += sorted(class_records(api_dump), key=lambda r: r[1])
    records += sorted(table_records(api_dump), key=lambda r: r[1])
    records += sorted(simple_records(api_dump, "global_function", "function", "name", "origin"), key=lambda r: r[1])
    records += sorted(simple_records(api_dump, "event", "event", "name"), key=lambda r: r[1])
    records += sorted(simple_records(globals_run, "callback", "callback", "name"), key=lambda r: r[1])
    records += sorted(signature_records(signatures), key=lambda r: tuple(r[1:5]))
    by_kind = {}
    for record in value_records(values):
        by_kind.setdefault(record[0], []).append(record)
    records += sorted(by_kind.get("constant", []), key=lambda r: (r[1], r[2]))
    records += sorted(by_kind.get("shape", []), key=lambda r: r[1])
    records += sorted(by_kind.get("fired", []), key=lambda r: int(r[1]))
    return [MAGIC] + ["\t".join(clean(f) for f in record) for record in records]


def generate(golden_root, out):
    runs = {name: latest_valid_run(golden_root / name) for name in ("api_dump", "api_signatures", "lua_globals")}
    missing = [name for name, run in runs.items() if run is None]
    if missing:
        print(f"no valid golden run for: {', '.join(missing)} under {golden_root}", file=sys.stderr)
        return 2
    values_run = latest_valid_run(golden_root / "lua_values")
    if values_run is None:
        print("no valid lua_values run: the list gets no constant values, package tables or event order", file=sys.stderr)
    lines = build_lines(*(read_rows(runs[name]) for name in ("api_dump", "api_signatures", "lua_globals")),
                        read_rows(values_run) if values_run else ())
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n")
    counts = {}
    for line in lines[1:]:
        counts[line.split("\t", 1)[0]] = counts.get(line.split("\t", 1)[0], 0) + 1
    print(f"wrote {out}: " + ", ".join(f"{n} {k}" for k, n in sorted(counts.items())))
    return 0


def self_test():
    sig = {"sig": "public static native float demo.Thing.scale(int,java.lang.String[]) throws demo.Oops", "n": 2,
           "p": ["int", "String[]"]}
    assert parse_signature("demo.Thing", sig) == (True, "float", "scale", ["int", "String[]"])
    private = {"sig": "private void demo.Thing.hidden()", "n": 0, "p": []}
    assert parse_signature("demo.Thing", private) is None
    api = [
        {"kind": "class", "class": "demo.Thing", "index_type": "table", "meta_keys": ["__index"],
         "globals": ["Thing"], "methods": ["scale", "toString"]},
        {"kind": "classtable", "path": "Thing", "class": "demo.Thing", "members": ["class:userdata", "new:function"]},
        {"kind": "global_function", "name": "getThing", "origin": "java"},
        {"kind": "event", "name": "OnThing"},
    ]
    sigs = [{"kind": "signatures", "class": "demo.Thing", "methods": [sig, private]}]
    callbacks = [{"kind": "callback", "name": "Recipe.OnCreate.Thing"}]
    lines = build_lines(api, sigs, callbacks)
    assert lines[0] == MAGIC
    assert lines[1] == "class\tdemo.Thing\ttable\t__index\tThing\tscale,toString", lines[1]
    assert "signature\tdemo.Thing\t1\tfloat\tscale\tint,String[]" in lines
    assert "function\tgetThing\tjava" in lines and "event\tOnThing" in lines
    assert lines == build_lines(api, sigs, callbacks), "output is not deterministic"
    values = [
        {"kind": "constant", "path": "Thing", "member": "MAX", "class": "java.lang.Integer", "text": "7"},
        {"kind": "shape", "path": "Hook", "members": ["Attack:table"]},
        {"kind": "shape", "path": "SomethingShipped", "members": ["x:table"]},
        {"kind": "event_fired", "position": 1, "name": "OnBoot", "arg_types": ["table", "boolean"]},
    ]
    with_values = build_lines(api, sigs, callbacks, values)
    assert "constant\tThing\tMAX\tjava.lang.Integer\t7" in with_values
    assert "shape\tHook\tAttack:table" in with_values and not any("SomethingShipped" in l for l in with_values)
    assert "fired\t1\tOnBoot\ttable,boolean" in with_values
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name, rows in (("api_dump", api), ("api_signatures", sigs), ("lua_globals", callbacks)):
            run = root / name / "20260101T000000Z-aaaaaa"
            run.mkdir(parents=True)
            (run / "meta.json").write_text('{"valid": true}')
            (run / "snapshots.jsonl").write_text("\n".join(json.dumps(r) for r in rows))
        out = root / "out" / "surface.txt"
        assert generate(root, out) == 0 and out.read_text().splitlines() == lines
        assert generate(root / "nothing", root / "x.txt") == 2
    print("self-test ok")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden-root", type=Path, default=GOLDEN_ROOT)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    return generate(args.golden_root, args.out)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
