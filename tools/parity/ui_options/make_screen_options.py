#!/usr/bin/env python3
"""Makes the data the options-screen gates read from a stock run of the probes `C_options_controls.lua` and `C_options_effects.lua` (`tools/oracle/ui_oracle.py`).

    python3 tools/parity/ui_options/make_screen_options.py --controls .local/ui/RUN/mod_output.jsonl --effects .local/ui/RUN2/mod_output.jsonl

Writes `tools/parity/ui_options/screen_options.tsv` (committed: for each option object of the screens, the file keys its control changes, its tab and kind, and the label of its
control) and `.local/golden/options-screens/choices.json` (not committed: the list of choices of every choice box, by label, as the stock shows them).
The stock run may have been reset by the stock (the probe mod then runs the scripts again): the first rows of each tag are the ones read.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TABS = ["DISPLAY & PERFORMANCE", "USER INTERFACE (UI)", "AUDIO", "KEY BINDINGS", "ACCESSIBILITY", "CONTROLLER", "MULTIPLAYER"]


def rows_of(path, tag):
    for line in open(path):
        row = json.loads(line)
        if row.get("kind") == "probe" and row.get("tag") == tag:
            yield row["d"]


def controls(path):
    """Every element of the screens by tab: path -> element (the first dump of each tab wins)."""
    seen = {}
    for tab in range(1, 8):
        for chunk in rows_of(path, f"opt_tab{tab}"):
            for element in chunk:
                seen.setdefault(element["path"], element)
    return seen


def view_of(element):
    """The parent of an element: a label belongs to the control of its own parent."""
    return element["path"].rsplit("/", 1)[0]


def label_of(element, labels):
    """The text of the label to the left of a control on the same row of the same view."""
    best = None
    for other in labels:
        if view_of(other) != view_of(element):
            continue
        fields, mine = other["fields"], element["fields"]
        if abs(fields.get("y", -99) - mine.get("y", 99)) < 6 and fields.get("x", 0) < mine.get("x", 0):
            if best is None or fields["x"] > best["fields"]["x"]:
                best = other
    return best["fields"]["name"] if best else ""


def choice_lists(elements):
    labels = [e for e in elements.values() if "name" in e["fields"] and not any(k in e["fields"] for k in ("isCombobox", "isTickBox", "isButton", "isSlider"))]
    lists = {}
    for element in elements.values():
        fields = element["fields"]
        if not fields.get("isCombobox"):
            continue
        options = (element.get("lists") or {}).get("options") if isinstance(element.get("lists"), dict) else None
        if not isinstance(options, dict):
            continue
        texts = []
        for _, value in sorted(options.items(), key=lambda item: int(item[0])):
            texts.append(value["text"] if isinstance(value, dict) else value)
        label = label_of(element, labels)
        if label:
            lists.setdefault(label, texts)
    return lists


def controls_by_name(elements, option_rows):
    """The facts of every value control of the screens by the screens' name of its option: tab, kind, label, tooltip, the texts of its choices and the choice it starts on."""
    by_id = {e["fields"].get("ID"): e for e in elements.values()}
    labels = [e for e in elements.values() if "name" in e["fields"] and not any(k in e["fields"] for k in ("isCombobox", "isTickBox", "isButton", "isSlider"))]
    out = {}
    for name, row in option_rows.items():
        element = by_id.get(row.get("id"))
        if not element:
            continue
        fields = element["fields"]
        options = (element.get("lists") or {}).get("options") if isinstance(element.get("lists"), dict) else None
        choices = []
        if isinstance(options, dict):
            for _, value in sorted(options.items(), key=lambda item: int(item[0])):
                choices.append(value["text"] if isinstance(value, dict) else value)
        out[name] = {
            "tab": row.get("tab"),
            "kind": row.get("kind"),
            "label": label_of(element, labels),
            "tooltip": fields.get("tooltip") or fields.get("toolTipText") or "",
            "choices": choices,
            "selected": fields.get("selected"),
            "min": fields.get("minValue"),
            "max": fields.get("maxValue"),
            "step": fields.get("stepValue"),
        }
    return out


def effect_rows(path):
    first = {}
    for row in rows_of(path, "opt"):
        if row.get("reset") or row.get("skipped"):
            first.setdefault(row["name"], row)
        elif "changed" in row:
            first[row["name"]] = row if first.get(row["name"], {}).get("changed") is None else first[row["name"]]
    return first


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--controls", type=Path, required=True)
    parser.add_argument("--effects", type=Path, required=True)
    args = parser.parse_args()
    elements = controls(args.controls)
    lists = choice_lists(elements)
    golden = ROOT / ".local" / "golden" / "options-screens"
    golden.mkdir(parents=True, exist_ok=True)
    (golden / "choices.json").write_text(json.dumps(lists, ensure_ascii=False, indent=1) + "\n")
    by_id = {e["fields"].get("ID"): e for e in elements.values()}
    labels = [e for e in elements.values() if "name" in e["fields"] and not any(k in e["fields"] for k in ("isCombobox", "isTickBox", "isButton", "isSlider"))]
    rows = effect_rows(args.effects)
    (golden / "controls.json").write_text(json.dumps(controls_by_name(elements, rows), ensure_ascii=False, indent=1) + "\n")
    lines = ["# name\tkeys\ttab\tkind\tlabel\tchoices"]
    for name, row in rows.items():
        keys = sorted({c.split(":")[0] for c in row.get("changed") or [] if not c.startswith("#")})
        element = by_id.get(row.get("id"))
        label = label_of(element, labels) if element else ""
        lines.append("\t".join([name, ",".join(keys), str(row.get("tab") or ""), str(row.get("kind") or row.get("skipped") or ""), label, str(len(row.get("choices") or []))]))
    (ROOT / "tools" / "parity" / "ui_options" / "screen_options.tsv").write_text("\n".join(lines) + "\n")
    print(f"{len(lists)} choice lists, {len(lines) - 1} option objects")


if __name__ == "__main__":
    main()
