#!/usr/bin/env python3
"""Lua errors of our own oracle mods in a game log, and the red ERROR box in a screenshot.

The game logs every Lua error, also one that a script catches with pcall, and counts it in the red "ERROR <count>" box that
the client draws in the bottom-right corner of the window (about 100 by 36 pixels, border colour 204, 0, 0). So a mod of ours
that calls a method that does not exist, or indexes a missing value, inside pcall still puts the box in every golden
screenshot taken afterwards (found 2026-11-04 in the cut-away goldens). The screenshot oracle (screens.py) discards a run
when its logs show an error from one of our mods or a screenshot shows the box.

    python3 tools/oracle/lua_errors.py LOG...          # count the errors of our mods in the logs
    python3 tools/oracle/lua_errors.py --box PNG...    # tell whether the screenshots show the ERROR box
    python3 tools/oracle/lua_errors.py --self-test

Python 3.11+, standard library; the box check reads the corner of the PNG through ImageMagick (`convert`).
"""
import collections
import re
import subprocess
import sys
from pathlib import Path

OUR_MOD_FRAME = re.compile(r"Lua\(\(MOD:PZR[^)]*\)\)")      # a frame of a mod whose name starts with PZR (PZR Screens, PZR Auto Join, PZR Rates, ...)
EXCEPTION_HEADER = "Exception thrown"                        # one ERROR line per Lua error, the frame names the mod
LUA_FAIL_HEADER = "Lua fail."                                # present for errors raised by a call of a missing function
STACK_DUMP_HEADER = "dumping Lua stack trace"                # two per error
SAMPLE_LIMIT = 3

BOX_WIDTH, BOX_HEIGHT = 100, 36                              # the error box, anchored at the bottom-right corner of the window
BOX_RGB = (204, 0, 0)                                        # its border and its lower half
BOX_COLOUR_TOLERANCE = 3
BOX_MIN_SHARE = 0.25                                         # share of the corner region in the box colour (the real box measured 0.61)


def _block(lines, start):
    """The lines that belong to the log entry starting at `start`: the indented lines and the ruler lines after it."""
    end = start + 1
    while end < len(lines) and (lines[end].startswith(("\t", " ", "---")) or lines[end] == "STACK TRACE"):
        end += 1
    return lines[start:end]


def _has_our_frame(lines, start):
    return any(OUR_MOD_FRAME.search(line) for line in _block(lines, start))


def _stack_dump_has_our_frame(lines, start):
    """The stack dump prints its frames after a ruler, up to the next log entry."""
    end = start
    while end < len(lines) and end < start + 40 and not lines[end].startswith(("ERROR", "LOG", "WARN", "Lua fail.")):
        end += 1
    return any(OUR_MOD_FRAME.search(line) for line in lines[start:end])


def count_errors(text):
    """Counts the errors of our mods in a log: {"errors": n, "exceptions": n, "lua_fail": n, "stack_dumps": n, "sites": Counter, "samples": [...]}.

    `errors` is the number of Lua errors (the largest of the three markers, which each appear for most errors); `sites` counts
    the innermost frame of our mod by message."""
    lines = text.split("\n")
    exceptions = lua_fail = stack_dumps = 0
    sites, samples = collections.Counter(), []
    for i, line in enumerate(lines):
        if line.startswith("ERROR") and EXCEPTION_HEADER in line and OUR_MOD_FRAME.search(line):
            exceptions += 1
            message = lines[i + 1].strip() if i + 1 < len(lines) else ""
            sites[(re.sub(r"\s+at \S+\(.*$", "", message), _innermost_site(lines, i))] += 1
            if len(samples) < SAMPLE_LIMIT:
                samples.append(line[:160] + " | " + message[:160])
        elif line.startswith(LUA_FAIL_HEADER) and _has_our_frame(lines, i):
            lua_fail += 1
        elif line.startswith("ERROR") and STACK_DUMP_HEADER in line and _stack_dump_has_our_frame(lines, i + 1):
            stack_dumps += 1
    errors = max(exceptions, lua_fail, stack_dumps // 2 if stack_dumps else 0)
    return {"errors": errors, "exceptions": exceptions, "lua_fail": lua_fail, "stack_dumps": stack_dumps, "sites": sites, "samples": samples}


def _innermost_site(lines, start):
    """`function(file.lua:line)` of the first frame of our mod below an Exception thrown header that is not the pcall wrapper."""
    for line in _block(lines, start)[1:]:
        m = re.search(r"Lua\(\(MOD:PZR[^)]*\)\)\.(\w+)\(([^)]*)\)", line)
        if m and m.group(1) != "pcall":
            return f"{m.group(1)}({m.group(2)})"
    return ""


def count_game_errors(text):
    """Lua errors in a log whose frames do not belong to one of our mods: the game's own Lua (or a Java call from it) failed. A run in which the
    shipped Lua broke a call (found 2026-11-11: a logging wrapper of ours that changed an argument list made the game's own sound calls fail) is
    not a valid oracle run even though the mod's own frames are clean. Returns {"errors": n, "samples": [...]}."""
    lines = text.split("\n")
    errors, samples = 0, []
    for i, line in enumerate(lines):
        if line.startswith("ERROR") and EXCEPTION_HEADER in line and not _has_our_frame(lines, i) and not OUR_MOD_FRAME.search(line):
            errors += 1
            if len(samples) < SAMPLE_LIMIT:
                samples.append(line[:120] + " | " + (lines[i + 1].strip()[:160] if i + 1 < len(lines) else ""))
    return {"errors": errors, "samples": samples}


def count_in_logs(texts):
    """`texts` maps a name (client, server) to the log text. Returns the per log counts and the total."""
    per = {name: count_errors(text) for name, text in texts.items()}
    return per, sum(c["errors"] for c in per.values())


def describe(per):
    """One line for a check detail: the counts per log and the most frequent kinds."""
    parts = []
    for name, c in per.items():
        top = "; ".join(f"{n}x {msg} at {site}" for (msg, site), n in c["sites"].most_common(3))
        parts.append(f"{name} {c['errors']}" + (f" ({top})" if top else ""))
    return ", ".join(parts)


# ---------------------------------------------------------------- the ERROR box in a screenshot
def box_in_pixels(rgb, width, height):
    """`rgb` holds the bottom-right BOX_WIDTH x BOX_HEIGHT pixels of a shot, 3 bytes each, row by row. True when the share of
    pixels in the error box colour reaches BOX_MIN_SHARE and the box's left edge column is complete."""
    if len(rgb) != width * height * 3:
        raise ValueError(f"expected {width * height * 3} bytes, got {len(rgb)}")

    def is_box_colour(offset):
        return all(abs(rgb[offset + c] - BOX_RGB[c]) <= BOX_COLOUR_TOLERANCE for c in range(3))

    hits = sum(1 for i in range(width * height) if is_box_colour(i * 3))
    left_edge = all(is_box_colour(y * width * 3) for y in range(height))
    return hits / (width * height) >= BOX_MIN_SHARE and left_edge


def error_box_in_png(path, size=None):
    """True when the screenshot shows the red ERROR box in its bottom-right corner. `size` is (w, h) when known."""
    if size is None:
        r = subprocess.run(["identify", "-format", "%w %h", str(path)], capture_output=True, text=True, check=True)
        size = tuple(int(v) for v in r.stdout.split())
    w, h = size
    geometry = f"{BOX_WIDTH}x{BOX_HEIGHT}+{w - BOX_WIDTH}+{h - BOX_HEIGHT}"
    r = subprocess.run(["convert", str(path), "-crop", geometry, "+repage", "-depth", "8", "rgb:-"], capture_output=True, check=True)
    return box_in_pixels(r.stdout, BOX_WIDTH, BOX_HEIGHT)


# ---------------------------------------------------------------- self test
_STACK = """ERROR: General      f:239 st:1,2,3 at KahluaThread.flushErrorMessage      > dumping Lua stack trace
-----------------------------------------
STACK TRACE
-----------------------------------------
\tLua((MOD:PZR Screens)).pcall(PzrScreens.lua:249)
\tLua((MOD:PZR Screens)).teleport(PzrScreens.lua:249)
Lua fail. Message: Object tried to call nil in pcall
\tse.krka.kahlua.vm.KahluaUtil.fail(KahluaUtil.java:96)
\tLua((MOD:PZR Screens)).pcall(PzrScreens.lua:249)
\tLua((MOD:PZR Screens)).teleport(PzrScreens.lua:249)
ERROR: General      f:239 st:1,2,3 at KahluaThread.flushErrorMessage      > dumping Lua stack trace
-----------------------------------------
STACK TRACE
-----------------------------------------
\tLua((MOD:PZR Screens)).pcall(PzrScreens.lua:249)
ERROR: General      f:239 st:1,2,3> Lua((MOD:PZR Screens)).pcall> Exception thrown
\tjava.lang.RuntimeException: Object tried to call nil in pcall at KahluaUtil.fail(KahluaUtil.java:100).
\tStack trace:
\t\tse.krka.kahlua.vm.KahluaUtil.fail(KahluaUtil.java:100)
\t\tLua((MOD:PZR Screens)).pcall(PzrScreens.lua:249)
\t\tLua((MOD:PZR Screens)).teleport(PzrScreens.lua:249)
LOG  : General      f:240 st:1,2,3> next line
"""

_STOCK = """ERROR: General      f:1 st:1,2,3 at KahluaThread.flushErrorMessage      > dumping Lua stack trace
-----------------------------------------
STACK TRACE
-----------------------------------------
\tLua(Vanilla).ISFoo.render(ISFoo.lua:10)
ERROR: General      f:1 st:1,2,3> Lua(Vanilla).render> Exception thrown
\tjava.lang.RuntimeException: attempted index: x of non-table: null at KahluaThread.tableget(KahluaThread.java:1)
ERROR: General      f:0 at AngelCodeFont.parseFnt              > AngelCodeFont failed to load page 0 texture x.png
"""


def _box_pixels(box_share, left_edge=True):
    """A synthetic corner: the box colour in the lower part, a green background elsewhere."""
    w, h = BOX_WIDTH, BOX_HEIGHT
    out = bytearray()
    boxed_rows = int(h * box_share)
    for y in range(h):
        for x in range(w):
            inside = y >= h - boxed_rows or (left_edge and x == 0 and boxed_rows > 0)
            out += bytes(BOX_RGB) if inside else bytes((60, 80, 20))
    return bytes(out)


def self_test():
    ours = count_errors(_STACK)
    assert ours["errors"] == 1 and ours["exceptions"] == 1 and ours["lua_fail"] == 1 and ours["stack_dumps"] == 2, ours
    assert list(ours["sites"].items())[0][0][1] == "teleport(PzrScreens.lua:249)", ours["sites"]
    assert count_errors(_STACK * 5)["errors"] == 5
    stock = count_errors(_STOCK)
    assert stock["errors"] == 0 and not stock["sites"], stock
    assert count_errors("")["errors"] == 0
    both = count_errors(_STOCK + _STACK)
    assert both["errors"] == 1, both
    server_only = "ERROR: General f:1> Lua((MOD:PZR Screens)).pcall> Exception thrown\n\tjava.lang.RuntimeException: x\n\t\tLua((MOD:PZR Screens)).freezeZombie(PzrScreensServer.lua:45)\n"
    per, total = count_in_logs({"client": "", "server": server_only})
    assert total == 1 and per["server"]["errors"] == 1, per
    game = count_game_errors("ERROR: General      f:0> Lua(Vanilla).k> Exception thrown\n\tjava.lang.RuntimeException: expected 1 argument, got 4\n\tStack trace:\n")
    assert game["errors"] == 1 and count_game_errors(_STACK)["errors"] == 0 and count_game_errors(_STOCK)["errors"] == 1, game
    other_mod = _STACK.replace("PZR Screens", "PZR Rates")
    assert count_errors(other_mod)["errors"] == 1
    assert count_errors(_STACK.replace("MOD:PZR Screens", "MOD:SomeoneElse"))["errors"] == 0
    assert box_in_pixels(_box_pixels(0.6), BOX_WIDTH, BOX_HEIGHT)
    assert not box_in_pixels(_box_pixels(0.0), BOX_WIDTH, BOX_HEIGHT)
    assert not box_in_pixels(_box_pixels(0.1), BOX_WIDTH, BOX_HEIGHT)
    assert not box_in_pixels(_box_pixels(0.6, left_edge=False), BOX_WIDTH, BOX_HEIGHT)
    assert not box_in_pixels(_box_pixels(0.1), BOX_WIDTH, BOX_HEIGHT)
    try:
        box_in_pixels(b"\0\0\0", BOX_WIDTH, BOX_HEIGHT)
    except ValueError:
        pass
    else:
        raise AssertionError("short buffer accepted")
    print("lua_errors self-test ok")


def main(argv):
    if argv and argv[0] == "--self-test":
        self_test()
        return 0
    if argv and argv[0] == "--box":
        shown = {p: error_box_in_png(p) for p in argv[1:]}
        for p, has in shown.items():
            print(f"{'BOX ' if has else 'ok  '} {p}")
        return 1 if any(shown.values()) else 0
    status = 0
    for p in argv:
        c = count_errors(Path(p).read_text(errors="replace"))
        print(f"{p}: {c['errors']} errors of our mods (exceptions {c['exceptions']}, lua_fail {c['lua_fail']}, stack dumps {c['stack_dumps']})")
        for (message, site), n in c["sites"].most_common(10):
            print(f"  {n:7d}  {message}  at {site}")
        status |= 1 if c["errors"] else 0
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
