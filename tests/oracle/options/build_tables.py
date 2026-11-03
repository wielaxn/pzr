#!/usr/bin/env python3
"""Build spec/data/sandbox-options.tsv and spec/data/server-options.tsv from golden explore runs.

usage: build_tables.py --sandbox RUN --server RUN

Reads the lines the dump probes emitted (sandbox_dump.lua, server_dump.lua) and the page lists of the install's
admin screen Lua (read as data: page names and the option names listed under them)."""
import argparse, json, re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import lib, lua_table

ROOT = lib.ROOT
INSTALL = ROOT / ".local" / "oracle-install" / "media"
SCREEN = INSTALL / "lua" / "client" / "OptionScreens" / "ServerSettingsScreen.lua"
TRANSLATE = INSTALL / "lua" / "shared" / "Translate" / "EN" / "Sandbox.json"


def screen_pages():
    """{'INI': [(page, [options])], 'Sandbox': [...]} from the admin screen's settings table (read as data)."""
    text = SCREEN.read_text(errors="replace")
    start = text.index("\nSettingsTable = {") + len("\nSettingsTable = ")
    end = text.index("\nlocal pageByName")
    table = lua_table.parse_table(text[start:end])
    result = {}
    for _, category in sorted(table.items()):
        pages = []
        for _, page in sorted(category["pages"].items()):
            pages.append((page.get("name") or "Presets", [e["name"] for _, e in sorted(page["settings"].items())]))
        result[category["name"]] = pages
    return result


def num(text):
    """The game's own number text without a trailing .0, as Lua prints it."""
    return "" if text == "<nil>" else text


def sandbox_rows(run):
    pages = {}
    for page, names in screen_pages()["Sandbox"]:
        for n in names:
            pages[n] = page
    trans = json.loads(TRANSLATE.read_text())
    by_text = {}
    for k, v in trans.items():
        by_text.setdefault(v, []).append(k)
    rows = []
    for name, s in sorted(lib.sandbox_state(run).items(), key=lambda kv: kv[1]["index"]):
        key = "Sandbox_" + s["short"]
        if trans.get(key) != s["name_text"]:
            alts = [k for k in by_text.get(s["name_text"], []) if "_tooltip" not in k and "_option" not in k]
            preferred = "Sandbox_" + s["value_translation"]
            key = alts[0] if len(alts) == 1 else (preferred if preferred in alts else "|".join(alts) or "?")
        vkey = ""
        if s["type"] == "enum":
            vkey = "Sandbox_" + s["value_translation"] + "_option"
        rows.append([s["index"], name, s["table"].replace("<nil>", ""), s["type"], num(s["default"]), num(s["min"]),
                     num(s["max"]), num(s["num_values"]), pages.get(name, ""), key, vkey])
    return rows


def ini_comments(run):
    """option -> True when the ini the game wrote for this run has a comment line right above it."""
    meta = json.loads((lib.GOLDEN / run / "meta.json").read_text())
    lines = (Path(meta["cachedir"]) / "Server" / "pzr_oracle.ini").read_text().splitlines()
    result = {}
    for i, line in enumerate(lines):
        if "=" in line and not line.startswith("#"):
            result[line.split("=", 1)[0]] = i > 0 and lines[i - 1].startswith("#")
    return result


def server_rows(run):
    comments = ini_comments(run)
    pages = {}
    for page, names in screen_pages()["INI"]:
        for n in names:
            pages[n] = page
    random_defaults = {"ResetID", "ServerPlayerID", "Seed"}
    rows = []
    for name, s in sorted(lib.server_state(run).items(), key=lambda kv: kv[1]["index"]):
        default = "<random>" if name in random_defaults else s["default"]
        rows.append([s["index"], name, s["type"], default, num(s["min"]), num(s["max"]), num(s["num_values"]),
                     pages.get(name, ""), "yes" if comments.get(name) else "no"])
    return rows


ALLOWED = {  # string options with a fixed word list (exact case); the same word lists the game rejects others against
    "contextMenuFont": "Small|Medium|Large", "codeFontSize": "Small|Medium|Large", "inventoryFont": "Small|Medium|Large",
    "tooltipFont": "Small|Medium|Large", "measurementsFormat": "Imperial|Metric", "chatFontSize": "small|medium|large",
    "screenFilter": "nearest|linear", "cycleContainerKey": "control|shift|control+shift|command|command+shift",
}
FIXED_SIZE = {"autozoom": "4", "singleContextMenu": "", "mpTextColor": "3", "targetColor": "", "noTargetColor": "",
              "objHighlightColor": "3", "worldItemHighlightColor": "", "workstationHighlightColor": "",
              "goodHighlightColor": "", "badHighlightColor": ""}


def client_rows(core_run, file_run):
    """The 136 options Core lists (in its order), then the 21 that exist only in options.ini; defaults of the second
    group and the file-only defaults come from the options.ini a fresh dedicated server wrote."""
    meta = json.loads((lib.GOLDEN / file_run / "meta.json").read_text())
    fresh = {}
    for line in (Path(meta["cachedir"]) / "options.ini").read_text().splitlines():
        if "=" in line:
            k, v = line.split("=", 1)
            fresh[k] = v
    bounds = {r[0]: r for r in (l.split("\t") for l in (Path(__file__).parent / "inputs" / "core_bounds.tsv").read_text().splitlines()[1:])}
    rows, listed = [], set()
    for t in lib.out_lines(core_run):
        f = t.split("\t")
        if f[0] != "O":
            continue
        name, typ = f[2], f[3]
        listed.add(name)
        rows.append([f[1], name, typ, f[5] if typ != "array" else f[4], num(f[6]), num(f[7]), ALLOWED.get(name, ""), "listed"])
    for name in sorted(set(fresh) - listed - {"version"}, key=str.lower):
        b = bounds.get(name)
        typ = b[1].replace("int", "integer") if b else ("boolean" if fresh[name] in ("true", "false") else "string")
        rows.append(["", name, typ, fresh[name], b[2] if b else "", b[3] if b else "", ALLOWED.get(name, ""), "file-only"])
    return rows


def write(path, header, rows):
    with open(path, "w") as f:
        f.write("\t".join(header) + "\n")
        for r in rows:
            f.write("\t".join(str(c) for c in r) + "\n")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--sandbox")
    ap.add_argument("--server")
    ap.add_argument("--core")
    ap.add_argument("--core-file")
    a = ap.parse_args()
    if a.sandbox:
        write(ROOT / "spec" / "data" / "sandbox-options.tsv",
              ["index", "name", "table", "type", "default", "min", "max", "values", "page", "name_key", "value_key"],
              sandbox_rows(a.sandbox))
    if a.core:
        write(ROOT / "spec" / "data" / "client-options.tsv",
              ["index", "name", "type", "default", "min", "max", "allowed", "kind"], client_rows(a.core, a.core_file))
    if a.server:
        write(ROOT / "spec" / "data" / "server-options.tsv",
              ["index", "name", "type", "default", "min", "max", "values", "page", "comment"], server_rows(a.server))
