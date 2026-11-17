#!/usr/bin/env python3
"""Writes `docs/parity/options-audit.md`: one row for each option of the stock's `options.ini`, with the control the stock's screens give it, its type, choices, default, what the stock
does with it and what ours does.

    python3 tools/parity/options_audit/build.py

Reads `spec/ui/options.md` (the 157 keys: kind, range, default, accessors), `tools/parity/options_audit/effects.tsv` (what ours does with each key, written by hand and checked by the gates
of `docs/parity/options-audit.md`) and the stock's capture of the screens (`.local/golden/options-screens/controls.json`, made by `tools/parity/ui_options/make_screen_options.py` from a
stock run; not committed). Without the capture the screen columns are left empty. The doc is rewritten whole.
"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SPEC = ROOT / "spec" / "ui" / "options.md"
EFFECTS = Path(__file__).with_name("effects.tsv")
SCREEN_TABLE = ROOT / "tools" / "parity" / "ui_options" / "screen_options.tsv"
CONTROLS = ROOT / ".local" / "golden" / "options-screens" / "controls.json"
OUT = ROOT / "docs" / "parity" / "options-audit.md"
TABS = {1: "Display & Performance", 2: "User Interface", 3: "Audio", 4: "Key Bindings", 5: "Accessibility", 6: "Controller", 7: "Multiplayer"}
EFFECT_WORDS = {
    "live": "implemented: takes effect at once",
    "next": "implemented: takes effect at the next start or game, as the stock's restart notice says",
    "lua": "implemented: the shipped Lua reads the stored value",
    "quirk": "stored, as the stock does (parity)",
    "stored": "stored only",
}


def spec_rows():
    text = SPEC.read_text()
    rows = []
    for match in re.finditer(r"^\| `([^`]+)` \| (\w+) \| ([^|]*)\| `?([^`|]*)`? \| `?([^`|]*)`? \| ([^|]*)\| ([^|]*)\|", text, re.M):
        key, kind, rng, default, stock, accessors, file_only = match.groups()
        rows.append(dict(key=key, kind=kind, range=rng.strip(), default=default.strip(), stock=stock.strip(), accessors=accessors.strip(), file_only=file_only.strip() == "yes"))
    return rows


def effects():
    out = {}
    for line in EFFECTS.read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        key, effect, reader, note, screen, stock = (line.split("\t") + ["", "", "", "", "", ""])[:6]
        out[key] = (effect, reader, note, screen, stock)
    return out


def screens():
    """Key -> list of screen option names that change it, with the capture's facts for each."""
    controls = json.loads(CONTROLS.read_text()) if CONTROLS.is_file() else {}
    by_key = {}
    if SCREEN_TABLE.is_file():
        for line in SCREEN_TABLE.read_text().splitlines():
            if line.startswith("#") or not line.strip():
                continue
            name, keys = line.split("\t")[:2]
            for key in filter(None, keys.split(",")):
                by_key.setdefault(key, []).append((name, controls.get(name, {})))
    return by_key


def choices_text(info):
    choices = info.get("choices") or []
    if info.get("kind") == "tick" and choices in ([""], []):
        return "tick box"
    if info.get("kind") == "tick":
        return "tick boxes: " + "; ".join(choices)
    if info.get("kind") == "combo":
        return " / ".join(choices)
    if info.get("kind") in ("slider", "sliderpanel"):
        return "slider"
    return ""


def control_text(entries, override):
    if override:
        return override
    if not entries:
        return "none on the screens"
    parts = []
    for _, info in entries:
        if not info:
            continue
        label = info.get("label") or (info.get("choices") or ["?"])[0]
        parts.append(f"{TABS.get(info.get('tab'), '?')} > {label}")
    return "; ".join(parts) or "on the screens"


def tooltip_text(entries):
    tips = {info.get("tooltip") for _, info in entries if info and info.get("tooltip")}
    return " ".join(sorted(tips)).replace("\n", " ").replace("|", "/")


def table_row(row, effect, entries):
    kind, reader, note, screen, stock_note = effect
    choices = "; ".join(filter(None, (choices_text(info) for _, info in entries if info)))
    control = control_text(entries, screen)
    stock = " ".join(filter(None, (stock_note, tooltip_text(entries))))
    if not stock:
        stock = "read by the shipped Lua" if kind == "lua" else ""
    ours = EFFECT_WORDS[kind]
    if reader and kind in ("live", "next", "lua"):
        ours += f" ({reader})"
    if note:
        ours += f"; {note}"
    kind_text = row["kind"] if not row["range"] else f"{row['kind']}: {row['range']}"
    return f"| `{row['key']}` | {control} | {kind_text} | {choices.replace('|', '/')} | `{row['default']}` | {stock} | {ours} |"


def summary(rows, eff):
    counts = {}
    for row in rows:
        counts[eff[row["key"]][0]] = counts.get(eff[row["key"]][0], 0) + 1
    return counts


def main():
    rows = spec_rows()
    eff = effects()
    missing = [row["key"] for row in rows if row["key"] not in eff]
    if missing:
        raise SystemExit(f"effects.tsv has no row for {missing}")
    by_key = screens()
    counts = summary(rows, eff)
    works = counts.get("live", 0) + counts.get("next", 0) + counts.get("lua", 0)
    lines = [
        "# Options audit: every option of the stock's screens, and what ours does with it",
        "",
        "Written by `python3 tools/parity/options_audit/build.py` from `spec/ui/options.md`, `tools/parity/options_audit/effects.tsv` and the stock's capture of the screens. Edit the sources, not this file.",
        "",
        "## The split first",
        "",
        f"The stock's `options.ini` holds {len(rows)} options; the screens' own option objects are 118 (seven tabs). The screens are the shipped Lua and run unchanged on our client, so every control the stock "
        "shows is there with the same choices in the same order (checked against the stock: 48 choice lists equal, `options_screens` test). What differs is what an option does once it is set.",
        "",
        f"- **Implemented ({works} options).** Live: {counts.get('live', 0)} (the window, its size and mode, the vertical sync and the frame rate lock, the pause on focus loss, the pointer lock, the sound volumes, "
        f"the camera's zoom and pans, the player's run, sprint and double-tap toggles, the aim marker and the pointer while aiming, the key bindings). Next start or game, as the stock's restart notice says: {counts.get('next', 0)} (the language, the font, the light's renewal, the vision cone). "
        f"Read by the shipped Lua: {counts.get('lua', 0)} (the Lua does what the option says wherever its screen or window exists). The stock's own quirk, stored and without effect in the stock too: {counts.get('quirk', 0)} (the ambient volume).",
        f"- **Stored only ({counts.get('stored', 0)} options).** The value is kept, written to the file and read back, and no system of ours reads it: the rendering of weather, the HUD, combat, vehicles, voice chat, textures "
        "and shadows. The missing system is in the last column of each row. Nothing is dropped.",
        "- **Missing control: none.** Every control of the stock's seven tabs exists on ours with the stock's choices. The record device list is empty on both when the machine has no device (the stock's list comes "
        "from the sound system's devices; ours has no voice chat), the resolution list comes from the display (below).",
        "",
        "**Before this pass (2026-11-15), measured the same way:** the shipped-Lua options, the sound volumes, `doVideoEffects` and the language and font at the next start already worked. These did not reach the engine: the window "
        "mode, size, full screen and frame (the call was kept for a program that never read it), the vertical sync, the frame rate lock, the pause on focus loss, the pointer confinement; the camera, aim marker, run, sprint and double-tap options and "
        "the key bindings were read once from the file when the program started, so a change on the screens, and a game started from the menu after it, used the file's values; and the resolution list was the headless list, not the display's modes. "
        "These are built now (the rows say `takes effect at once`).",
        "",
        "How each claim was found: the probe `tests/oracle/ui/probes/C_options_effects.lua` changes the control of every option object with the pointer, presses APPLY and lists the options that changed; the same "
        "probe ran on the stock (`tools/oracle/ui_oracle.py`) and on ours (`ui_input_probe`), and `C_options_controls.lua` dumps every control with its choices. The engine side is `crates/apps/client/tests/options_effects.rs` "
        "and `options_screens.rs`, the window side `tools/parity/ui_options/window_options.py` (a private hidden display).",
        "",
        "## What the stock does when the display options are applied (stock capture)",
        "",
        "- The frame rate lock lists 244, 240, 165, 144, 120, 95, 90, 75, 60, 55, 45, 30, 24; the default is 60; changing it needs no dialog.",
        "- Display Mode lists Fullscreen, Borderless Windowed, Windowed (Lua words; the file keys are `fullScreen` and `borderless`: Fullscreen sets `fullScreen=true`, Borderless Windowed sets `borderless=true`, Windowed clears both).",
        "- Resolution is the current size first (`1280 x 720 (CURRENT)`), then the display's modes not smaller than it, written `<w> x <h>` with single spaces. The modes come from the engine's `getScreenModes()`: the display's fullscreen modes, "
        "each size once, ordered by the pixels they cover (the stock's file `Lua/screenresolution.ini` of a 16-mode display runs 320 x 200, 320 x 240, 640 x 350 ... 1280 x 720), kept in that file after the first call. Ours lists the primary display's modes the same way "
        "(`pz_platform::primary_display_modes`) and makes the file again when it names a size the display does not list (D941).",
        "- APPLY after a changed vertical sync, Borderless Windowed or font size: the stock resets its Lua (the mods and the interface load again; seen in three stock runs on the oracle's display) and asks nothing for the vertical sync; ours asks \"Keep these screen settings?\" (Yes, No) for a changed vertical sync, "
        "pause on focus loss and map pause, and never resets (open question `ui.options.reset.001` in `spec/QUESTIONS.md`). Any option that needs a restart shows the stock's notice \"Restart Project Zomboid to apply changes.\" with an Ok button on both.",
        "",
        "## Every option",
        "",
        "| Option (file key) | Control on the screens | Type: range | Choices, in order | Default | What the stock does with it | Ours |",
        "|---|---|---|---|---|---|---|",
    ]
    for row in rows:
        lines.append(table_row(row, eff[row["key"]], by_key.get(row["key"], [])))
    lines += ["", "Not options: the stock's `options.ini` and screens have no autosave interval, no audio output device choice and no UI scale (the interface size follows `fontSize` and the window height); our autosave "
              "is the save plugin's own timer (the A6 line of `docs/plans/milestones.md`)."]
    lines += ["", f"Counts over the {len(rows)} keys: " + ", ".join(f"{EFFECT_WORDS[k].split(':')[0]} {v} ({k})" for k, v in sorted(counts.items())) + "."]
    OUT.write_text("\n".join(lines) + "\n")
    print(f"{len(rows)} options, {counts}")


if __name__ == "__main__":
    main()
