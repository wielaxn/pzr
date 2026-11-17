#!/usr/bin/env python3
"""Compares the stock's element trees and pictures of the sweep windows with ours (task WINDOW-SWEEP).

    python3 tools/parity/client_window/windows_compare.py STOCK_DIR OURS_DIR [--report DIR] [--only a,b] [--json OUT]

STOCK_DIR is a result folder of tools/oracle/ui_oracle.py (mod_output.jsonl, shots/), OURS_DIR one of tools/parity/client_window/windows_sweep.py. For each window of the
catalog (tests/oracle/ui/windows/windows_body.lua) it compares, element by element in tree order, the geometry rows (position, size, absolute position, visibility, anchors,
text and colours) and names the first element that differs; then it compares the two pictures with tools/imgdiff.py (heatmap in the report folder). A window is `equal` when
the tree geometry agrees and the picture differs in at most PICTURE_CHANGED_PERCENT of its pixels, `differs` otherwise, `does not open` when ours has no root or an error row.
Exit status 0: every window equal; 1: a difference.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
NUMBER_TOLERANCE = 0.01
GEOMETRY_FIELDS = ("class", "x", "y", "w", "h", "ax", "ay", "visible", "anchors")
CONTENT_FIELDS = ("title", "name", "text", "tooltip", "description", "backgroundColor", "borderColor", "textColor", "color", "font", "items", "textures")
PICTURE_CHANGED_PERCENT = 2.0
BOX_PADDING = 6
SCREEN = (1280, 720)
RANDOM_TAGS = ("start", "end", "size", "classes", "choose_profession", "body_parts", "fitness_values")


def rows_of(folder):
    rows = []
    for line in (Path(folder) / "mod_output.jsonl").read_text().splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("kind") == "probe":
            rows.append((row["tag"], row["d"]))
    return rows


def split_windows(rows):
    """{window name: {"open": row, "elements": [rows in order], "missing": row}} from the `<name>_open`, `<name>_element` and `<name>_missing` rows."""
    windows, others = {}, {}
    for tag, row in rows:
        for suffix in ("_open", "_element", "_missing", "_close", "_root"):
            if tag.endswith(suffix):
                name = tag[: -len(suffix)]
                slot = windows.setdefault(name, {"elements": []})
                if suffix == "_element":
                    slot["elements"].append(row)
                elif suffix == "_root":
                    slot.setdefault("roots", []).append(row)
                else:
                    slot[suffix[1:]] = row
                break
        else:
            others[tag] = row
    return windows, others


def same(a, b):
    if a == b:
        return True
    try:
        return abs(float(a) - float(b)) <= NUMBER_TOLERANCE * max(1.0, abs(float(a)))
    except (TypeError, ValueError):
        return False


def element_differences(stock, ours, fields):
    return [f"{f}: stock {stock.get(f)!r} ours {ours.get(f)!r}" for f in fields if not same(stock.get(f), ours.get(f))]


def first_tree_difference(stock_elements, ours_elements):
    """The first element in tree order whose geometry differs, as (path, class, differences), or None; and the count of differing elements."""
    by_path = {row["path"]: row for row in ours_elements}
    first, count = None, 0
    for row in stock_elements:
        other = by_path.get(row["path"])
        found = ["missing in ours"] if other is None else element_differences(row, other, GEOMETRY_FIELDS)
        if found:
            count += 1
            first = first or (row["path"], row.get("class"), found)
    stock_paths = {row["path"] for row in stock_elements}
    for row in ours_elements:
        if row["path"] not in stock_paths:
            count += 1
            first = first or (row["path"], row.get("class"), ["only in ours"])
    return first, count


def content_differences(stock_elements, ours_elements):
    by_path = {row["path"]: row for row in ours_elements}
    return [(row["path"], found) for row in stock_elements if row["path"] in by_path and (found := element_differences(row, by_path[row["path"]], CONTENT_FIELDS))]


def window_box(elements_a, elements_b):
    """The box (left, top, right, bottom) round the root element of both trees, padded, kept on the screen."""
    boxes = []
    for elements in (elements_a, elements_b):
        if elements:
            root = elements[0]
            boxes.append((float(root["ax"]), float(root["ay"]), float(root["ax"]) + float(root["w"]), float(root["ay"]) + float(root["h"])))
    if not boxes:
        return None
    left, top = min(b[0] for b in boxes) - BOX_PADDING, min(b[1] for b in boxes) - BOX_PADDING
    right, bottom = max(b[2] for b in boxes) + BOX_PADDING, max(b[3] for b in boxes) + BOX_PADDING
    return (max(0, int(left)), max(0, int(top)), min(SCREEN[0], int(right)), min(SCREEN[1], int(bottom)))


def cropped(png, box, report, name, side):
    from PIL import Image
    path = report / f"crop_{name}_{side}.png"
    Image.open(png).convert("RGB").crop(box).save(path)
    return path


def picture_verdict(stock_png, ours_png, report, name, box=None):
    if not stock_png.exists() or not ours_png.exists():
        return None
    if box:
        stock_png, ours_png = cropped(stock_png, box, report, name, "stock"), cropped(ours_png, box, report, name, "ours")
    command = [sys.executable, str(ROOT / "tools" / "imgdiff.py"), str(stock_png), str(ours_png), "--id", f"windows_{name}", "--no-sidecar", "--out-root", str(report)]
    subprocess.run(command, capture_output=True, text=True)
    verdict = report / f"windows_{name}" / "verdict.json"
    return json.loads(verdict.read_text()) if verdict.exists() else None


def button_box(root_rows):
    """The box round the windows a HUD button brought, from the root rows `Class@x,y WxH v=true`."""
    import re
    boxes = []
    for row in root_rows:
        found = re.search(r"@(-?\d+),(-?\d+) (\d+)x(\d+)", row.get("row", ""))
        if found:
            x, y, w, h = (int(n) for n in found.groups())
            boxes.append((x, y, x + w, y + h))
    if not boxes:
        return None
    left, top = min(b[0] for b in boxes) - BOX_PADDING, min(b[1] for b in boxes) - BOX_PADDING
    right, bottom = max(b[2] for b in boxes) + BOX_PADDING, max(b[3] for b in boxes) + BOX_PADDING
    return (max(0, left), max(0, top), min(SCREEN[0], right), min(SCREEN[1], bottom))


def judge_button(name, stock, ours, stock_dir, ours_dir, report):
    """A HUD button pressed with the mouse: the windows it brought are the same in number, and the picture over the plain pattern agrees."""
    result = {"name": name, "stock_windows": stock["open"].get("count"), "ours_windows": ours.get("open", {}).get("count")}
    if result["stock_windows"] != result["ours_windows"]:
        result["status"] = "differs" if result["stock_windows"] else "stock opens nothing"
        result["why"] = f"windows brought: stock {result['stock_windows']}, ours {result['ours_windows']}"
        return result
    box = button_box(stock.get("roots", []))
    verdict = picture_verdict(Path(stock_dir) / "shots" / f"{name}.png", Path(ours_dir) / "shots" / f"{name}.png", report, name, box)
    result["changed_percent"] = (verdict.get("metrics", verdict) if verdict else {}).get("changed_percent")
    result["status"] = "equal" if result["changed_percent"] is not None and result["changed_percent"] <= PICTURE_CHANGED_PERCENT else "differs"
    return result


def judge(name, stock, ours, stock_dir, ours_dir, report):
    if "count" in stock.get("open", {}):
        return judge_button(name, stock, ours, stock_dir, ours_dir, report)
    result = {"name": name}
    if "missing" in ours or "error" in (ours.get("open") or {}) or not ours.get("open", {}).get("ok", True):
        result["status"] = "does not open"
        result["why"] = ours.get("missing") or ours.get("open")
        return result
    if "missing" in stock or not stock.get("open", {}).get("ok", False):
        result["status"] = "stock does not open it"
        result["why"] = stock.get("missing") or stock.get("open")
        return result
    first, count = first_tree_difference(stock["elements"], ours["elements"])
    result["tree_elements"] = len(stock["elements"])
    result["tree_differing"] = count
    result["first_difference"] = first
    result["content"] = content_differences(stock["elements"], ours["elements"])[:6]
    box = window_box(stock["elements"], ours["elements"])
    verdict = picture_verdict(Path(stock_dir) / "shots" / f"{name}.png", Path(ours_dir) / "shots" / f"{name}.png", report, name, box)
    if verdict:
        metrics = verdict.get("metrics", verdict)
        result["rmse_percent"] = metrics.get("rmse_percent")
        result["changed_percent"] = metrics.get("changed_percent")
    changed = result.get("changed_percent")
    picture_ok = changed is not None and changed <= PICTURE_CHANGED_PERCENT
    result["status"] = "equal" if count == 0 and not result["content"] and picture_ok else "differs"
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--report", default=str(ROOT / ".local" / "reports" / "windows"))
    parser.add_argument("--only", default="")
    parser.add_argument("--json", default="")
    args = parser.parse_args()
    report = Path(args.report)
    report.mkdir(parents=True, exist_ok=True)
    stock_windows, stock_other = split_windows(rows_of(args.stock))
    ours_windows, ours_other = split_windows(rows_of(args.ours))
    wanted = [n for n in args.only.split(",") if n]
    results = []
    for name in stock_windows:
        if wanted and name not in wanted:
            continue
        results.append(judge(name, stock_windows[name], ours_windows.get(name, {"elements": [], "missing": {"root": "no rows"}}), args.stock, args.ours, report))
    for tag in ("text_measures", "text_args", "body_parts", "fitness_values"):
        a, b = stock_other.get(tag), ours_other.get(tag)
        print(f"[{tag}] {'same' if a == b else 'DIFFERENT'}")
        if a != b:
            print(f"   stock {a}\n   ours  {b}")
    for r in results:
        first = r.get("first_difference")
        line = f"{r['status']:14} {r['name']:20} tree {r.get('tree_differing', '-')}/{r.get('tree_elements', '-')} changed% {r.get('changed_percent')}"
        print(line + (f"  first: {first}" if first else ""))
        for path, found in r.get("content", []):
            print(f"      content {path}: {found}")
        if "why" in r:
            print(f"      why: {r['why']}")
    if args.json:
        Path(args.json).write_text(json.dumps(results, indent=1))
    return 0 if all(r["status"] == "equal" for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
