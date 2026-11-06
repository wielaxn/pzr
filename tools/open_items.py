#!/usr/bin/env python3
"""Index of every open item: unanswered questions plus backlog rows nobody has specified or measured.

Reads spec/QUESTIONS.md (entries `- [id] (who, date, context; needs X) text`, continued on indented lines)
and spec/ledger/backlog.tsv. Never edits either. Standard library only.

Each open item gets
  * area: the id up to its second dot (`render.objects.door.001` -> `render.objects`);
  * need, by plain keyword rules on its text (first match in NEED_ORDER is the primary need; all matches
    are kept in `needs`): owner, multiplayer, client, server, engine, source-only, unknown;
  * class: `gameplay` when the owner wants to be awake before it is built (the `sim.` areas: zombies,
    combat, vehicles, animals, crafting, body, skills and the rest; see docs/plans/agent-queue.md,
    "Waiting for the owner: major gameplay"), otherwise `other` (spec, render, Lua, tooling).

An entry counts as answered when its text, after the leading parenthesis, starts with ANSWERED (or the
section is an Answered one), or contains ANSWERED without PARTLY or BY SOURCE ONLY. Entries that are only
"ANSWERED BY SOURCE ONLY" or "PARTLY ANSWERED" stay open.

Run: python3 tools/open_items.py [--area PREFIX] [--need KIND] [--json]
A full run (no filter, no --json) also writes .local/reports/open-items.md (gitignored).
"""
import argparse
import csv
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
QUESTIONS = ROOT / "spec" / "QUESTIONS.md"
BACKLOG = ROOT / "spec" / "ledger" / "backlog.tsv"
REPORT = ROOT / ".local" / "reports" / "open-items.md"

SUMMARY_LIMIT = 160
BACKLOG_DONE = {"verified", "implemented"}

# First rule that matches is the primary need; the order is the order of the columns.
NEED_RULES = [
    ("owner", "needs the owner's decision", r"needs the owner|owner'?s? (decision|decides|to decide|answer|call)|owner decision"
        r"|ask(ed|ing)? the owner|for the owner|\bTIS\b|permission from|\blegal\b"),
    ("multiplayer", "needs a second client or multiplayer", r"second client|two clients|second player|two players|multiplayer"
        r"|another client|remote client|second machine"),
    ("client", "needs the stock client", r"stock client|client mod|client run|client lock|hidden-player|screen run|golden scene"
        r"|per-frame run|needs (a|the) scene|\bscenes? with\b|client context|client boot"),
    ("server", "needs the stock server or an oracle run", r"stock server|dedicated server|debug server|server run|server mod"
        r"|oracle|\bprobe|needs (a )?(run|measurement|measuring)|measure"),
    ("engine", "blocked on engine work", r"our (engine|renderer|runtime)|engine work|once the engine|shipped Lua runs on our"
        r"|not implemented|\bblocked\b|\bphase \d|\bstep \d"),
    ("source-only", "source only or unconfirmed", r"source only|source says|unconfirmed|not confirmed|unmeasured|not measured"
        r"|from source|BY SOURCE ONLY"),
]
NEED_ORDER = [kind for kind, _, _ in NEED_RULES] + ["unknown"]
NEED_LABELS = {kind: label for kind, label, _ in NEED_RULES}
NEED_LABELS["unknown"] = "unknown"
NEED_PATTERNS = [(kind, re.compile(pattern, re.IGNORECASE)) for kind, _, pattern in NEED_RULES]

# Areas that are never major gameplay, whatever the words in the text.
OTHER_PREFIXES = {"render", "lua", "protocol", "save", "data", "audio", "ui", "world", "tools", "harness", "net"}
GAMEPLAY_PREFIXES = {"sim"}
GAMEPLAY_WORDS = re.compile(r"zombie|pathfind|combat|melee|firearm|vehicle|animal|craft|loot|skill|trait|hunger|fluid"
                            r"|fire\b|electric|hearing", re.IGNORECASE)

ENTRY_START = re.compile(r"^- ")
ENTRY_WITH_ID = re.compile(r"^- \[(?P<ids>[^\]]+)\]\s*(?P<rest>.*)$", re.DOTALL)
LEAD_PAREN = re.compile(r"^\((?P<inner>[^)]*)\)\s*")
TRAIL_PAREN = re.compile(r"\((?:asked|noted|added) by:?(?P<inner>[^)]*)\)\s*$")
DATE = re.compile(r"\d{4}-\d{2}-\d{2}")
NEEDS_CLAUSE = re.compile(r"needs ([^;)]*)")
ID_TOKEN = re.compile(r"[A-Za-z0-9_.\-]+")
SENTENCE_END = re.compile(r"(?<=[.?!])\s+(?=[A-Z`(\[])")


def area_of(item_id):
    return ".".join(item_id.split(".")[:2])


def split_entries(text):
    """Return ([(section, raw_lines)], stray prose lines in the Open section)."""
    entries, stray = [], []
    section, current, in_fence = "", None, False
    for line in text.splitlines():
        if line.startswith("```"):
            in_fence, current = not in_fence, None
        elif in_fence:
            continue
        elif line.startswith("#"):
            section, current = line.lstrip("# ").strip(), None
        elif ENTRY_START.match(line):
            current = [line]
            entries.append((section, current))
        elif line.strip() and line[0] in " \t" and current is not None:
            current.append(line.strip())
        else:
            current = None
            if line.strip() and section.startswith("Open"):
                stray.append(line)
    return entries, stray


def is_answered(text, section):
    """Answered pointer sections, a leading ANSWERED, or a plain ANSWERED anywhere; PARTLY and BY SOURCE ONLY stay open."""
    if section.startswith("Answered"):
        return True
    if re.match(r"ANSWERED BY SOURCE ONLY|PARTLY ANSWERED", text):
        return False
    if text.startswith("ANSWERED"):
        return True
    masked = re.sub(r"PARTLY ANSWERED|ANSWERED BY SOURCE ONLY", "", text)
    return "ANSWERED" in masked


def parse_lead(rest):
    """Return (who, date, needs_clause, body) from the optional leading and trailing parentheses."""
    who = date = needs = ""
    inner_texts = []
    lead = LEAD_PAREN.match(rest)
    if lead:
        inner_texts.append(lead.group("inner"))
        rest = rest[lead.end():]
    trail = TRAIL_PAREN.search(rest)
    if trail:
        inner_texts.append(trail.group("inner"))
        rest = rest[:trail.start()].rstrip()
    for inner in inner_texts:
        found = DATE.search(inner)
        if found and not date:
            date = found.group(0)
        if not who:
            who = DATE.sub("", inner).split(";")[0].replace("noted by", "").replace("asked by", "")
            who = who.strip(" ,:")
        clause = NEEDS_CLAUSE.search(inner)
        if clause and not needs:
            needs = clause.group(1).strip()
    return who, date, needs, rest.strip()


def summary_of(text):
    first = SENTENCE_END.split(" ".join(text.split()), maxsplit=1)[0]
    return first if len(first) <= SUMMARY_LIMIT else first[:SUMMARY_LIMIT - 3].rstrip() + "..."


def default_need(item_id, source, text):
    """Weak rules when no keyword matched: backlog rows and questions about stock behaviour need a run."""
    if source == "backlog":
        return "server"
    if item_id.split(".")[0] == "render":
        return "client"
    return "server" if "?" in text else "unknown"


def classify_needs(text, item_id="", source="QUESTIONS"):
    needs = [kind for kind, pattern in NEED_PATTERNS if pattern.search(text)]
    return needs or [default_need(item_id, source, text)]


def classify_class(item_id, text):
    prefix = item_id.split(".")[0]
    if prefix in GAMEPLAY_PREFIXES:
        return "gameplay"
    if prefix in OTHER_PREFIXES:
        return "other"
    return "gameplay" if GAMEPLAY_WORDS.search(text) else "other"


def make_item(item_id, source, who, date, text):
    needs = classify_needs(text, item_id, source)
    return {
        "id": item_id, "area": area_of(item_id), "source": source, "who": who, "date": date,
        "summary": summary_of(text), "text": text, "need": needs[0], "needs": needs,
        "class": classify_class(item_id, text),
    }


def parse_questions(text):
    """Return a dict: items (open), answered ids, unreadable lines, counts of entries without an id."""
    entries, stray = split_entries(text)
    items, answered = [], []
    unreadable = [{"line": line[:120], "why": "prose outside an entry"} for line in stray]
    decisions = unlabelled_answered = unlabelled_open = 0
    for section, raw in entries:
        flat = " ".join(raw)
        match = ENTRY_WITH_ID.match(flat)
        if not match:
            body = flat[2:].strip()
            if is_answered(body, section):
                unlabelled_answered += 1
            elif re.match(r"(PARTLY )?ANSWERED", body):
                unlabelled_open += 1
                items.append(make_item(f"unlabelled.{unlabelled_open}", "QUESTIONS", "", "", body))
                unreadable.append({"line": raw[0][:120], "why": "no [id]; kept as unlabelled." + str(unlabelled_open)})
            elif section.startswith("Owner decisions"):
                decisions += 1
            else:
                unreadable.append({"line": raw[0][:120], "why": "no [id]"})
            continue
        token = ID_TOKEN.match(match.group("ids").strip())
        if not token:
            unreadable.append({"line": raw[0][:120], "why": "empty id"})
            continue
        item_id = token.group(0).rstrip(".")
        who, date, needs_clause, body = parse_lead(match.group("rest"))
        if is_answered(body, section):
            answered.append(item_id)
        else:
            item = make_item(item_id, "QUESTIONS", who, date, body)
            if needs_clause:
                item["needs_clause"] = needs_clause
            items.append(item)
    open_ids = Counter(item["id"] for item in items)
    return {
        "items": items, "answered": answered, "unlabelled_answered": unlabelled_answered,
        "decision_records": decisions, "unreadable": unreadable,
        "duplicate_ids": sorted(i for i, n in open_ids.items() if n > 1),
    }


def load_backlog(path):
    """Backlog rows whose status is not verified or implemented, as items."""
    if not Path(path).exists():
        return []
    items = []
    with open(path, newline="", encoding="utf-8") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            if not row.get("id") or row.get("status", "") in BACKLOG_DONE:
                continue
            text = f'{row.get("behaviour", "")}. {row.get("notes", "")}'.strip()
            item = make_item(row["id"], "backlog", "", "", text)
            item["summary"] = summary_of(row.get("behaviour", "") or text)
            item["status"] = row.get("status", "")
            items.append(item)
    return items


def build_index(questions_text, backlog_path):
    parsed = parse_questions(questions_text)
    parsed["items"] = parsed["items"] + load_backlog(backlog_path)
    return parsed


def apply_filters(items, area=None, need=None):
    if area:
        items = [i for i in items if i["id"].startswith(area) or i["area"].startswith(area)]
    if need:
        items = [i for i in items if need in i["needs"]]
    return items


def escape_cell(text):
    return text.replace("|", "\\|")


def by_area(items):
    grouped = defaultdict(list)
    for item in items:
        grouped[item["area"]].append(item)
    return dict(sorted(grouped.items()))


def render_markdown(index, items):
    lines = ["# Open items", ""]
    lines += totals_section(index, items)
    lines += need_table(items)
    for area, group in by_area(items).items():
        lines += [f"## {area} ({len(group)})", "", "| id | need | class | summary |", "|---|---|---|---|"]
        for item in group:
            lines.append(f'| `{item["id"]}` | {item["need"]} | {item["class"]} | {escape_cell(item["summary"])} |')
        lines.append("")
    lines += owner_section(items)
    lines += notes_section(index)
    return "\n".join(lines) + "\n"


def totals_section(index, items):
    by_need = Counter(i["need"] for i in items)
    by_class = Counter(i["class"] for i in items)
    from_backlog = sum(1 for i in items if i["source"] == "backlog")
    return [
        "## Totals", "",
        f"- Open items: {len(items)} ({len(items) - from_backlog} questions, {from_backlog} backlog rows)",
        f"- Answered questions (not listed): {len(index['answered'])} with an id, "
        f"{index['unlabelled_answered']} without; decision records without an id: {index['decision_records']}",
        "- By need: " + ", ".join(f"{kind} {by_need.get(kind, 0)}" for kind in NEED_ORDER),
        "- By class: " + ", ".join(f"{name} {by_class.get(name, 0)}" for name in ("gameplay", "other")),
        "", "Needs: " + "; ".join(f"`{kind}` = {NEED_LABELS[kind]}" for kind in NEED_ORDER) + ".", "",
    ]


def need_table(items):
    lines = ["## Area by need (primary need)", "", "| area | " + " | ".join(NEED_ORDER) + " | total |",
             "|---|" + "---|" * (len(NEED_ORDER) + 1)]
    for area, group in by_area(items).items():
        counts = Counter(i["need"] for i in group)
        lines.append(f"| {area} | " + " | ".join(str(counts.get(k, 0) or "") for k in NEED_ORDER) + f" | {len(group)} |")
    return lines + [""]


def owner_section(items):
    lines = ["## Owner decisions", ""]
    wanted = [i for i in items if "owner" in i["needs"]]
    if not wanted:
        return lines + ["None.", ""]
    for item in wanted:
        lines.append(f'- `{item["id"]}` ({item["class"]}): {item["summary"]}')
    return lines + [""]


def notes_section(index):
    lines = ["## Parser notes", ""]
    if not index["unreadable"] and not index["duplicate_ids"]:
        return lines + ["Every entry was read.", ""]
    for entry in index["unreadable"]:
        lines.append(f'- could not read ({entry["why"]}): `{entry["line"]}`')
    if index["duplicate_ids"]:
        lines.append("- ids with more than one open entry: " + ", ".join(f"`{i}`" for i in index["duplicate_ids"]))
    return lines + [""]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--area", help="keep items whose id or area starts with this prefix, e.g. sim.vehicles")
    parser.add_argument("--need", choices=NEED_ORDER, help="keep items that have this need (any, not only the primary)")
    parser.add_argument("--json", action="store_true", help="print JSON instead of markdown")
    parser.add_argument("--questions", default=str(QUESTIONS), help=argparse.SUPPRESS)
    parser.add_argument("--backlog", default=str(BACKLOG), help=argparse.SUPPRESS)
    args = parser.parse_args(argv)

    index = build_index(Path(args.questions).read_text(encoding="utf-8"), args.backlog)
    items = apply_filters(index["items"], args.area, args.need)
    if args.json:
        slim = [{k: v for k, v in i.items() if k != "text"} for i in items]
        json.dump({"items": slim, "answered": len(index["answered"]), "unreadable": index["unreadable"],
                   "duplicate_ids": index["duplicate_ids"]}, sys.stdout, indent=1)
        print()
        return 0
    report = render_markdown(index, items)
    sys.stdout.write(report)
    if not (args.area or args.need) and Path(args.questions) == QUESTIONS:
        REPORT.parent.mkdir(parents=True, exist_ok=True)
        REPORT.write_text(report, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
