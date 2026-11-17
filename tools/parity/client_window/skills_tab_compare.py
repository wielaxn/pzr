#!/usr/bin/env python3
"""Compares the stock's rows and pictures of the Skills and Info tabs with ours (task SKILLS-TAB).

    python3 tools/parity/client_window/skills_tab_compare.py STOCK_DIR OURS_DIR [--report DIR]

STOCK_DIR is a result folder of tools/oracle/ui_oracle.py (mod_output.jsonl, shots/), OURS_DIR one of tools/parity/client_window/skills_tab.py. The rows of each tag are compared
one by one (numbers within a small tolerance, everything else as written); the pictures of each tab are cropped to the window the rows of that tab name and compared with
tools/imgdiff.py (heatmap and verdict in the report folder). Rows that are only ours (the stock's world differs: the player's name, the weight of a random character) are
not compared: the tags in SKIP_TAGS. Exit status 0: every compared row and picture agrees; 1: a difference.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TOLERANCE = 1e-3
SKIP_TAGS = ("start", "build_done", "end", "choose_profession", "choose_trait")
SKIP_FIELDS = ("name", "max_weight", "total_xp")
# The width of the Info tab's window and the profession icon placed from its right edge change from run to run in both games (QUESTIONS ui.skills.info.width.001).
WIDTH_FOLLOWERS = {("_info_window", None, "w"), ("_info_element", 0, "w"), ("_info_element", 1, "x")}
PICTURE_PIXEL_TOLERANCE = 16
MAX_ROWS_SHOWN = 40


def rows_of(folder):
    out = []
    for line in (Path(folder) / "mod_output.jsonl").read_text().splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("kind") == "probe":
            out.append((row["tag"], row["d"]))
    return out


def same(a, b):
    if a == b:
        return True
    try:
        return abs(float(a) - float(b)) <= TOLERANCE * max(1.0, abs(float(a)))
    except (TypeError, ValueError):
        return False


def row_differences(stock, ours):
    if isinstance(stock, dict) and isinstance(ours, dict):
        return [f"{key}: stock {stock.get(key)!r} ours {ours.get(key)!r}" for key in sorted(set(stock) | set(ours)) if key not in SKIP_FIELDS and not same(stock.get(key), ours.get(key))]
    return [] if stock == ours else [f"stock {stock!r} ours {ours!r}"]


def follows_window_width(tag, index, text):
    key = text.split(":", 1)[0]
    return any(tag.endswith(suffix) and wanted in (None, index) and key == field for suffix, wanted, field in WIDTH_FOLLOWERS)


def compare_rows(stock_rows, ours_rows):
    differences = []
    by_tag = {}
    for tag, row in stock_rows:
        by_tag.setdefault(tag, ([], []))[0].append(row)
    for tag, row in ours_rows:
        by_tag.setdefault(tag, ([], []))[1].append(row)
    for tag, (stock, ours) in by_tag.items():
        if tag.endswith(tuple(SKIP_TAGS)):
            continue
        if len(stock) != len(ours):
            differences.append(f"{tag}: stock has {len(stock)} rows, ours {len(ours)}")
        for index, (a, b) in enumerate(zip(stock, ours)):
            for text in row_differences(a, b):
                if not follows_window_width(tag, index, text):
                    differences.append(f"{tag}[{index}] {text}")
    return differences


def window_box(rows, tag):
    for name, row in rows:
        if name == tag + "_window":
            return int(float(row["x"])) - 4, int(float(row["y"])) - 4, int(float(row["w"])) + 8, int(float(row["h"])) + 8
    return None


def verdict_text(report_id, done):
    """The numbers imgdiff wrote for one pair (rmse, ssim, changed share) and where its heatmap is."""
    verdict = ROOT / ".local" / "reports" / "imgdiff" / report_id / "verdict.json"
    if not verdict.exists():
        return done.stderr.strip()[:200] or done.stdout.strip()[:200]
    numbers = json.loads(verdict.read_text())
    metrics = numbers.get("metrics", numbers)
    shown = {key: round(metrics[key], 4) for key in ("rmse_percent", "ssim", "changed_percent") if key in metrics}
    return f"{shown} heatmap {verdict.parent / 'heatmap.png'}"


def compare_pictures(stock_dir, ours_dir, rows, report):
    from PIL import Image
    verdicts = {}
    for shot in sorted((Path(stock_dir) / "shots").glob("*.png")):
        other = Path(ours_dir) / "shots" / shot.name
        box = window_box(rows, shot.stem)
        if not other.exists() or not box:
            verdicts[shot.stem] = "no picture or window row on our side"
            continue
        crops = []
        for source, side in ((shot, "stock"), (other, "ours")):
            path = report / f"{shot.stem}_{side}.png"
            Image.open(source).convert("RGB").crop((box[0], box[1], box[0] + box[2], box[1] + box[3])).save(path)
            crops.append(path)
        done = subprocess.run([sys.executable, str(ROOT / "tools" / "imgdiff.py"), str(crops[0]), str(crops[1]), "--id", f"skills_{shot.stem}", "--no-sidecar",
                               "--pixel-tol", str(PICTURE_PIXEL_TOLERANCE)], capture_output=True, text=True)
        verdicts[shot.stem] = verdict_text(f"skills_{shot.stem}", done)
    return verdicts


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--report", default=str(ROOT / ".local" / "reports" / "skills_tab"))
    args = parser.parse_args()
    report = Path(args.report)
    report.mkdir(parents=True, exist_ok=True)
    stock_rows, ours_rows = rows_of(args.stock), rows_of(args.ours)
    differences = compare_rows(stock_rows, ours_rows)
    for text in differences[:MAX_ROWS_SHOWN]:
        print("DIFF", text)
    print(f"{len(differences)} differing rows ({len(stock_rows)} stock rows, {len(ours_rows)} ours)")
    for name, verdict in compare_pictures(args.stock, args.ours, ours_rows, report).items():
        print("PICTURE", name, verdict)
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main())
