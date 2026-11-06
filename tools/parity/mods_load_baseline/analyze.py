#!/usr/bin/env python3
"""Turns the batches of tools/oracle/mods_load.py plus the static survey into the per-mod table (HB-06).

usage: analyze.py [--dir .local/golden/mods_load]
Reads  <dir>/survey.tsv and <dir>/batches/*/{snapshots.jsonl,server.log,meta.json}
Writes <dir>/mods.tsv (one row per mod id), <dir>/summary.json, and prints the totals.

A mod's result comes from the deepest batch that held it and reached the end marker (the driver splits a batch whose
server died, down to single mods). Lua errors are attributed by the mod name the game prints in `Lua((MOD:<name>))`.
Standard library only.
"""
import argparse, collections, csv, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DEFAULT_DIR = ROOT / ".local/golden/mods_load"
MOD_ROW = re.compile(r"^MOD (?P<folder>.+?) \| id=\[(?P<id>.*?)\] name=\[(?P<name>.*?)\] \| require=(?P<req>.*?) \| available=(?P<avail>\w+) "
                     r"vmin=(?P<vmin>\S+) vmax=(?P<vmax>\S+) \| commonDir=(?P<cdir>.*?) versionDir=(?P<vdir>.*?) source=(?P<src>.*)$", re.S)
LUA_ERR = re.compile(r"^ERROR: .*?> Lua\(\(MOD:(?P<name>.+?)\)\)\.(?P<file>.+?)> (?P<what>.*)$")
LUA_ERR2 = re.compile(r"Lua\(\(MOD:(?P<name>.+?)\)\)\.(?P<file>[^(\s>]+)")
TS = re.compile(r"\bst:[0-9,]+")


def classify(text):
    """One word for the kind of a first error message."""
    t = text.lower()
    rules = [("tile-property-unknown", "property name not found"), ("duplicate-registration", "duplicate object"), ("attempt-to-index-nil", "attempt to index"),
             ("attempt-to-call-nil", "attempt to call"), ("attempt-other", "attempt to"),
             ("require-failed", "require"), ("file-not-found", "filenotfound"), ("file-not-found", "nosuchfile"),
             ("nil-pointer", "nullpointer"), ("illegal-argument", "illegalargument"), ("class-cast", "classcast"),
             ("script-parse", "script"), ("syntax", "syntax"), ("syntax", "unexpected symbol"),
             ("index-out-of-range", "outofbounds"), ("number-format", "numberformat")]
    for word, needle in rules:
        if needle in t:
            return word
    return "other"


def load_batch(path):
    meta = json.loads((path / "meta.json").read_text())
    rows = [json.loads(l) for l in (path / "snapshots.jsonl").read_text().splitlines() if l.strip()]
    texts = [r["text"] for r in rows if r.get("kind") == "out"]
    log = (path / "server.log").read_text(errors="replace").splitlines()
    return meta, texts, log


def parse_probe(texts):
    mods, active, globals_line = {}, [], ""
    for t in texts:
        m = MOD_ROW.match(t)
        if m:
            mods[m["folder"]] = m.groupdict()
        elif t.startswith("DIR "):
            name = t[4:].rsplit(" -> ", 1)[0]
            mods[name] = {"folder": name, "id": "", "invalid": True}
        elif t.startswith("ACTIVE "):
            active = t[7:].split(",")
        elif t.startswith("GLOBALS "):
            globals_line = t[8:]
    return mods, active, globals_line


def lua_errors(log):
    """{mod name: [(file, first message line)]} for every `Lua((MOD:name))` error line pair of the log."""
    out = collections.defaultdict(list)
    for i, line in enumerate(log):
        m = LUA_ERR.match(line)
        if m and m["what"].startswith("Exception thrown"):
            detail = log[i + 1].strip() if i + 1 < len(log) else ""
            out[m["name"]].append((m["file"], detail))
    return out


def lua_warnings(log):
    """{mod name: [warning text]} for `WARN : Lua ... at Lua((MOD:name)).file> text` lines (failed requires and similar)."""
    out = collections.defaultdict(list)
    for line in log:
        m = re.match(r"^WARN : .*? at Lua\(\(MOD:(?P<name>.+?)\)\)\.(?P<file>.+?)\s*> (?P<text>.*)$", line)
        if m:
            out[m["name"]].append(f"{m['file']}: {m['text']}")
    return out


NOISE_ORIGINS = ("ZipBackup.writeBackupArchive", "AdvancedAnimator$1.visitFileFailed", "GameServer.main")


def crash_cause(log):
    """The first exception the stock logged that is not known start-up noise: (origin, exception text)."""
    for i, line in enumerate(log):
        m = re.match(r"^ERROR: .*?st:[0-9,]+(?: at \S+)?\s*> ?(?P<origin>\S*)\s*>? ?Exception thrown", line)
        if line.startswith("ERROR:") and line.rstrip().endswith("Exception thrown") and i + 1 < len(log):
            origin = line.split(">", 1)[1].rsplit(">", 1)[0].strip() if ">" in line else ""
            if any(n in line for n in NOISE_ORIGINS) or "Lua((MOD:" in line:
                continue
            return origin, log[i + 1].strip()
    return "", ""


def other_lines(log):
    """Normalised ERROR and WARN lines without time stamps, for the baseline comparison."""
    return [TS.sub("st:", l) for l in log if l.startswith(("ERROR:", "WARN :"))]


GAME_VERSION = 42 * 1000 + 22


def version_int(text):
    major, _, minor = text.partition(".")
    return int(major) * 1000 + int(minor.split(".")[0] or 0)


def unavailable_reason(mid, by_id, seen=None):
    """Why the rule A1 of the spec makes the mod unavailable: its own version bounds, a required id that no folder has,
    or a required mod that is itself unavailable (checked recursively)."""
    seen = seen or {mid}
    row = by_id[mid][0]
    if row["vmin"] and version_int(row["vmin"]) > GAME_VERSION:
        return f"versionMin={row['vmin']}"
    if row["vmax"] and version_int(row["vmax"]) < GAME_VERSION:
        return f"versionMax={row['vmax']}"
    for dep in [x.strip() for x in row["require"].split("|")]:
        if dep in seen:
            continue
        seen.add(dep)
        if dep not in by_id:
            return f"requires-missing:{dep}"
        inner = unavailable_reason(dep, by_id, seen)
        if inner:
            return f"requires-unavailable:{dep} ({inner})"
    return ""


def write_golden(base, table, summary):
    """The consolidated run folder: meta.json (valid, scenario mods_load, the pinned build) and one snapshot line per mod."""
    import hashlib, os
    from datetime import datetime, timezone
    lock = json.loads((ROOT / "research-lock.json").read_text())
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    dest = base / run_id
    dest.mkdir()
    (dest / "snapshots.jsonl").write_text("".join(json.dumps({"scenario": "mods_load", "kind": "mod", **row}, separators=(",", ":")) + "\n"
                                                  for row in table))
    meta = {"run_id": run_id, "scenario": "mods_load", "build_id": lock["steam_build_id"], "game_version": lock["game_version_constant"],
            "jar_sha256": lock["jar"]["sha256"], "valid": summary["not_run"] == 0, "mod_rows": len(table), "outcomes": summary["outcomes"],
            "batches": len(summary["batches"])}
    (dest / "meta.json").write_text(json.dumps(meta, indent=1, default=dict) + "\n")
    print(f"golden run folder {dest} valid={meta['valid']}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", type=Path, default=DEFAULT_DIR)
    ap.add_argument("--golden", action="store_true", help="also write the consolidated run folder for the parity runner")
    args = ap.parse_args()
    survey = list(csv.DictReader((args.dir / "survey.tsv").open(), delimiter="\t"))
    by_id = collections.defaultdict(list)
    for r in survey:
        if r["id"]:
            by_id[r["id"]].append(r)
    base_other = collections.Counter()
    base_dir = args.dir / "batches" / "base0"
    if base_dir.exists():
        base_other = collections.Counter(other_lines(load_batch(base_dir)[2]))
    results = {}   # id -> dict
    solos = {}     # id -> the mod run alone (batches s_<id>): its own Lua error and warning counts
    batch_stats = []
    for bdir in sorted((args.dir / "batches").iterdir()):
        if bdir.name.startswith("s_") and (bdir / "meta.json").exists():
            smeta, stexts, slog = load_batch(bdir)
            if smeta["wait_result"] == "end-marker":
                smods, _, _ = parse_probe(stexts)
                names = {m["name"] for m in smods.values() if m.get("id") == smeta["ids"][0]}
                serr, swarn = lua_errors(slog), lua_warnings(slog)
                solos[smeta["ids"][0]] = {"errors": sum(len(serr.get(n, [])) for n in names), "warns": sum(len(swarn.get(n, [])) for n in names),
                                          "first": next((e[1] for n in names for e in serr.get(n, [])), "")}
            else:
                solos[smeta["ids"][0]] = {"errors": -1, "warns": -1, "first": "server " + smeta["wait_result"]}
            continue
        if not bdir.name.startswith("b") or bdir.name == "base0" or not (bdir / "meta.json").exists():
            continue
        meta, texts, log = load_batch(bdir)
        ended = meta["wait_result"] == "end-marker"
        extra = collections.Counter(other_lines(log)) - base_other
        batch_stats.append({"label": meta["label"], "ids": len(meta["ids"]), "result": meta["wait_result"], "wall_s": meta["wall_s"],
                            "new_error_warn_lines": sum(extra.values())})
        if not ended:
            if len(meta["ids"]) == 1:
                results[meta["ids"][0]] = {"outcome": "server-dies", "batch": meta["label"], "cause": crash_cause(log)}
            continue
        mods, active, glob = parse_probe(texts)
        by_name = collections.defaultdict(list)
        for f, m in mods.items():
            if m.get("id") is not None:
                by_name[m.get("name", "")].append(m)
        errs = lua_errors(log)
        warns = lua_warnings(log)
        for mid in meta["ids"]:
            rows = by_id.get(mid, [])
            farm, matched = None, None
            for fname, info in meta["farm"].items():
                if any(info["item"] == r["item"] and info["folder"] == r["folder"] for r in rows):
                    p = mods.get(fname)
                    if p and p.get("id") == mid:
                        farm, matched = p, (info["item"], info["folder"])
                        break
            res = {"batch": meta["label"], "loaded": mid in active, "probe": farm, "active_len": len(active), "lua_errors": [],
                   "lua_warns": [], "outcome": "", "row": matched}
            if farm:
                for e in errs.get(farm["name"], []):
                    res["lua_errors"].append(e)
                res["lua_warns"] = warns.get(farm["name"], [])
            results[mid] = res   # the deepest batch is processed last (labels sort a, b after the parent)
    # write the table
    cols = ["id", "item", "folder", "outcome", "loaded", "available", "survey_chosen", "game_version_dir", "version_dir_match",
            "requires", "requires_not_in_workshop", "unavailable_why", "lua_shared", "lua_client", "lua_server", "lua_error_count", "lua_warn_count", "first_warn_text",
            "solo_error_count", "solo_warn_count", "solo_first_error", "first_error_class", "first_error_file", "first_error_text", "shaders", "models", "java", "maps", "batch"]
    table = []
    for mid, rows in sorted(by_id.items()):
        for r in rows:
            res = results.get(mid, {})
            probe = res.get("probe") or {}
            vdir = (probe.get("vdir") or "").rsplit("/", 1)[-1]
            req = [x.strip() for x in r["require"].split("|") if x.strip()]
            missing = [x for x in req if x not in by_id]
            if res and res.get("row") and res["row"] != (r["item"], r["folder"]):
                outcome = "duplicate-id-hidden"
                res = {"batch": res["batch"]}
                probe, vdir = {}, ""
            elif not res:
                outcome = "not-run"
            elif res["outcome"] == "server-dies":
                outcome = "server-dies"
            elif not probe:
                outcome = "no-probe-row"
            elif res["loaded"]:
                outcome = "loads-with-lua-errors" if res["lua_errors"] else ("loads-with-lua-warnings" if res["lua_warns"] else "loads")
            elif probe.get("avail") == "false":
                outcome = "unavailable"
            else:
                outcome = "not-enabled"
            why = "" if outcome not in ("unavailable", "not-enabled") else unavailable_reason(mid, by_id)
            errs = res.get("lua_errors") or []
            first = errs[0] if errs else ("", "")
            if outcome == "server-dies":
                first = ("crash:" + res["cause"][0], res["cause"][1])
            table.append({
                "id": mid, "item": r["item"], "folder": r["folder"], "outcome": outcome, "loaded": int(bool(res.get("loaded"))),
                "available": probe.get("avail", ""), "survey_chosen": r["chosen"], "game_version_dir": vdir,
                "version_dir_match": int(vdir == r["chosen"]) if vdir else "", "requires": "|".join(req),
                "requires_not_in_workshop": "|".join(missing), "unavailable_why": why, "lua_shared": r["lua_shared"],
                "lua_client": r["lua_client"], "lua_server": r["lua_server"], "lua_error_count": len(errs) if outcome != "server-dies" else 0, "lua_warn_count": len(res.get("lua_warns") or []),
                "first_warn_text": ((res.get("lua_warns") or [""])[0])[:160].replace("\t", " "),
                "first_error_class": classify(first[1]) if (errs or outcome == "server-dies") else "", "first_error_file": first[0],
                "solo_error_count": solos.get(mid, {}).get("errors", ""), "solo_warn_count": solos.get(mid, {}).get("warns", ""),
                "solo_first_error": solos.get(mid, {}).get("first", "")[:140].replace("\t", " "),
                "first_error_text": first[1][:160].replace("\t", " "), "shaders": r["shaders"], "models": r["models"],
                "java": r["java"], "maps": r["maps"], "batch": res.get("batch", "")})
    with (args.dir / "mods.tsv").open("w") as f:
        f.write("\t".join(cols) + "\n")
        for t in table:
            f.write("\t".join(str(t[c]) for c in cols) + "\n")
    outcomes = collections.Counter(t["outcome"] for t in table)
    summary = {"mod_rows": len(table), "outcomes": outcomes, "batches": batch_stats,
               "version_dir_mismatch": [t["id"] for t in table if t["version_dir_match"] == 0],
               "not_run": outcomes.get("not-run", 0)}
    (args.dir / "summary.json").write_text(json.dumps(summary, indent=1, default=dict) + "\n")
    if args.golden:
        write_golden(args.dir, table, summary)
    print(json.dumps({"mod_rows": len(table), "outcomes": outcomes, "mismatch": summary["version_dir_mismatch"]}, default=dict))


if __name__ == "__main__":
    main()
