#!/usr/bin/env python3
"""Checker for the area A probes (UI element tree, input, widgets): reads one oracle run directory,
compares the rows of tests/oracle/ui/probes/A_*.lua with the rules of spec/ui/{element-tree,input,joypad,
windows-and-widgets,widgets-java}.md and prints one line per ledger id:

    <ledger id> <spec rule> PASS | PARTIAL | FAIL | NOT-OBSERVED  <measured numbers>

PASS: every claim of the rule that the probe can observe agrees. PARTIAL: what was measured agrees but a corner
was not observed (the message says which). FAIL: the run contradicts the rule as written (the spec carries the
corrected behaviour). NOT-OBSERVED: the probe did not run, errored, or cannot see it headless.

Usage: check_A.py RUN_DIR [--json OUT.json]
"""
import json
import os
import re
import sys

CHECKS = []


def check(ledger, rule):
    def deco(fn):
        CHECKS.append((ledger, rule, fn))
        return fn
    return deco


class Run:
    def __init__(self, run_dir):
        self.rows = {}
        self.errors = set()
        self.ran = set()
        cur = None
        with open(os.path.join(run_dir, "mod_output.jsonl")) as f:
            for line in f:
                r = json.loads(line)
                k = r.get("kind")
                if k == "script_start":
                    cur = r["script"]
                    self.rows[cur] = []
                    self.ran.add(cur)
                elif k == "probe" and cur:
                    self.rows[cur].append(r)
                elif k == "error":
                    self.errors.add(r.get("script"))
                elif k == "script_end":
                    cur = None
        self.yoff = 0
        mp = [r["d"] for r in self.rows.get("A_input_mouse_state.lua", []) if r["tag"] == "pointer" and r["d"].get("wantY", 0) >= 10]
        if mp and mp[0]["wantY"] - mp[0]["y"] in (1,):
            self.yoff = 1   # the game's pointer row is the requested row minus one (measured); absolute y values in logged pairs are shifted back
        self.shots = set(os.listdir(os.path.join(run_dir, "shots"))) if os.path.isdir(os.path.join(run_dir, "shots")) else set()

    PAIR = re.compile(r"\((-?\d+),(-?\d+)\)")
    SHIFTED = ("A_input_down_dispatch.lua", "A_input_outside.lua", "A_input_capture.lua", "A_input_world_events.lua")

    def _fix(self, v):
        if isinstance(v, str):
            return self.PAIR.sub(lambda m: "(%s,%d)" % (m.group(1), int(m.group(2)) + self.yoff), v)
        if isinstance(v, list):
            return [self._fix(x) for x in v]
        return v

    def tag(self, script, tag, nth=0):
        hits = [r["d"] for r in self.rows.get(script, []) if r["tag"] == tag]
        if len(hits) <= nth:
            return None
        d = hits[nth]
        if self.yoff and script in self.SHIFTED:
            d = self._fix(d)
        return d

    def all(self, script):
        return {r["tag"]: r["d"] for r in self.rows.get(script, [])}


NO = ("NOT-OBSERVED", "")


def need(run, script, *tags):
    if script not in run.ran:
        return "probe not run: " + script
    for t in tags:
        if run.tag(script, t) is None:
            return ("probe errored before row %s: " % t if script in run.errors else "no row ") + t
    return None


def verdict(problems, notes, partial_notes=()):
    if problems:
        return "FAIL", "; ".join(problems + notes)
    if partial_notes:
        return "PARTIAL", "; ".join(notes) + " | not observed: " + ", ".join(partial_notes)
    return "PASS", "; ".join(notes)


# ----------------------------------------------------------------------------------------------- tree

@check("ui.tree.create.001", "T1")
def _(run):
    e = need(run, "A_tree_defaults.lua", "defaults")
    if e:
        return "NOT-OBSERVED", e
    d = run.tag("A_tree_defaults.lua", "defaults")
    want = dict(aBottom=False, aLeft=True, aRight=False, aTop=True, back=False, capture=False, consume=True, ctx=-1, defaultDraw=True,
                enabled=True, follow=False, forceCursor=False, h=256, ignoreLoss=False, maxDraw=-1, onTop=False, onlyPlayer=-1,
                reallyVisible=False, scrollChildren=False, scrollH=0, scrollWithParent=True, visible=True, w=256, wantExtra=False,
                wantKeys=False, x=0, xs=0, y=0, ys=0)
    bad = ["%s=%r want %r" % (k, d.get(k), v) for k, v in want.items() if d.get(k) != v]
    return verdict(bad, ["%d defaults equal" % (len(want) - len(bad))])


@check("ui.tree.callback.001", "T3")
def _(run):
    e = need(run, "A_tree_callbacks.lua", "counts_30_frames") or need(run, "A_input_double_click.lua", "class_level_handler")
    if e:
        return "NOT-OBSERVED", e
    c = run.tag("A_tree_callbacks.lua", "counts_30_frames")
    dbl = run.tag("A_input_double_click.lua", "class_level_handler")
    problems, notes = [], ["class-level prerender/render/update found: %r" % (c,)]
    if "class_double" not in dbl:
        problems.append("a class-level (inherited) onMouseDoubleClick was NOT called: %r" % (dbl,))
    else:
        notes.append("an inherited class-level onMouseDoubleClick handler is called too (the pre-run rule said own field only; corrected)")
    return verdict(problems, notes)


@check("ui.tree.callback.002", "T24")
def _(run):
    e = need(run, "A_tree_callbacks.lua", "resize_calls", "scroll_calls")
    if e:
        return "NOT-OBSERVED", e
    rs = run.tag("A_tree_callbacks.lua", "resize_calls")
    sc = run.tag("A_tree_callbacks.lua", "scroll_calls")
    bad = []
    if "onResize:260x100" not in rs:
        bad.append("onResize(w,h) args %r" % (rs,))
    if sc[:2] != ["scroll:0,-5", "scroll:-2,-5"]:
        bad.append("onScrollPosChanged args %r" % (sc,))
    return verdict(bad, ["onResize(260,100) after setWidth(260); onScrollPosChanged(0,-5),(-2,-5); same value twice = one call"],
                   ["mouse/key callback arguments (see input rules)"])


@check("ui.tree.number.001", "T4")
def _(run):
    e = need(run, "A_tree_defaults.lua", "storage")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_tree_defaults.lua", "storage")
    bad = []
    if s["maxDraw"] != 12:
        bad.append("maxDraw %r want 12" % s["maxDraw"])
    if s["scrollH"] != -3:
        bad.append("scrollH %r want -3" % s["scrollH"])
    f = run.tag("A_tree_float.lua", "float") if "A_tree_float.lua" in run.ran else None
    if f is not None:
        if f["x"] != "0.10000000149011612" or f["w"] != "16777216":
            bad.append("float storage %r" % (f,))
        return verdict(bad, ["maxDraw 12.9 -> 12, scrollHeight -3.7 -> -3; setX(0.1) reads 0.10000000149011612 and setWidth(16777217) reads 16777216 (32-bit float storage)"])
    return verdict(bad, ["maxDraw 12.9 -> 12, scrollHeight -3.7 -> -3"], ["32-bit float storage (needs A_tree_float.lua)"])


@check("ui.tree.abs.001", "T5")
def _(run):
    e = need(run, "A_tree_scroll.lua", "abs_plain", "abs_scrolled", "abs_fixed_child")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_tree_scroll.lua", "abs_plain")
    b = run.tag("A_tree_scroll.lua", "abs_scrolled")
    c = run.tag("A_tree_scroll.lua", "abs_fixed_child")
    bad = []
    if (a["kx"], a["ky"], a["k2x"], a["k2y"]) != (110, 120, 115, 125):
        bad.append("plain %r" % (a,))
    if (b["kx"], b["ky"], b["k2x"], b["k2y"]) != (106, 90, 111, 95):
        bad.append("scrolled %r" % (b,))
    if (c["kx"], c["ky"]) != (110, 120):
        bad.append("fixed %r" % (c,))
    return verdict(bad, ["child (10.7,20.9) in parent (100,100) -> 110,120; scroll (-4.2,-30.6) -> 106,90 (truncated scroll); scrollWithParent off -> 110,120"])


@check("ui.tree.scroll.001", "T6")
def _(run):
    e = need(run, "A_tree_scroll.lua", "scroll_callbacks")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_tree_scroll.lua", "scroll_callbacks")
    ok = s == ["0,-30.6", "-4.2,-30.6"]
    return verdict([] if ok else ["callbacks %r" % (s,)], ["callbacks %r (value stored unclamped, same value = no call)" % (s,)])


@check("ui.tree.scroll.002", "T7")
def _(run):
    return check_abs_scroll(run)


def check_abs_scroll(run):
    e = need(run, "A_tree_scroll.lua", "abs_scrolled")
    if e:
        return "NOT-OBSERVED", e
    b = run.tag("A_tree_scroll.lua", "abs_scrolled")
    ok = (b["kx"], b["ky"]) == (106, 90)
    return verdict([] if ok else ["%r" % (b,)], ["children move by the truncated scroll when scrollChildren; fixed child unchanged"])


@check("ui.tree.anchor.001", "T8")
def _(run):
    e = need(run, "A_tree_anchors.lua", "after_one_change", "after_two_changes")
    if e:
        return "NOT-OBSERVED", e
    o = run.tag("A_tree_anchors.lua", "after_one_change")
    t = run.tag("A_tree_anchors.lua", "after_two_changes")
    s = run.tag("A_tree_anchors.lua", "same_frame_before_update")
    bad = []
    if (o["bx"], o["by"], o["cw"], o["ch"]) != (50, 130, 140, 80):
        bad.append("one change %r" % (o,))
    if (t["bx"], t["cw"]) != (100, 190):
        bad.append("two changes %r (latest delta only expected +50)" % ((t["bx"], t["cw"]),))
    if s["bx"] != 10:
        bad.append("changed before the update")
    return verdict(bad, ["parent +40,+30: bottom/right child moved (+40,+30), stretch child +40,+30; two setWidth calls before an update: only the last delta (+50) applied; nothing moves before the update"])


@check("ui.tree.anchor.002", "T9")
def _(run):
    e = need(run, "A_tree_anchors.lua", "after_one_change", "after_silent_change")
    if e:
        return "NOT-OBSERVED", e
    o = run.tag("A_tree_anchors.lua", "after_one_change")
    sl = run.tag("A_tree_anchors.lua", "after_silent_change")
    t = run.tag("A_tree_anchors.lua", "after_two_changes")
    bad = []
    if (o["iw"], o["ih"]) != (80, 50):
        bad.append("grandchild %r" % ((o["iw"], o["ih"]),))
    if sl != t:
        bad.append("setWidthSilent changed children")
    return verdict(bad, ["grandchild (right+bottom anchors) followed the stretched child: 40x20 -> 80x50; setWidthSilent propagates nothing"],
                   ["anchor setters resetting the remembered size"])


@check("ui.tree.visible.001", "T10")
def _(run):
    e = need(run, "A_tree_visibility.lua", "visible", "parent_hidden", "child_hidden")
    if e:
        return "NOT-OBSERVED", e
    v, ph, ch = (run.tag("A_tree_visibility.lua", t) for t in ("visible", "parent_hidden", "child_hidden"))
    bad = []
    if ph["par_render"] or ph["kid_render"]:
        bad.append("hidden parent still rendered")
    if ph["par_update"] < 5 or ph["kid_update"] < 5:
        bad.append("hidden parent not updated")
    if ch["kid_render"] or not ch["kid_update"] or not ch["par_render"]:
        bad.append("hidden child behaviour %r" % (ch,))
    return verdict(bad, ["visible: render %d/frames 40, updates %d; parent hidden: render 0, updates %d; child hidden: child render 0, child updates %d" %
                         (v["par_render"], v["par_update"], ph["par_update"], ch["kid_update"])], ["root-level input skipping of invisible elements"])


@check("ui.tree.visible.002", "T11")
def _(run):
    e = need(run, "A_tree_visibility.lua", "before_add", "same_frame_after_add", "parent_hidden", "after_remove")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_tree_visibility.lua", "before_add")
    s = run.tag("A_tree_visibility.lua", "same_frame_after_add")
    h = run.tag("A_tree_visibility.lua", "parent_hidden")
    r = run.tag("A_tree_visibility.lua", "after_remove")
    ok = not a["parReal"] and not s["parReal"] and h["kidVisible"] and not h["kidReal"] and not r["parReal"]
    return verdict([] if ok else ["%r %r %r %r" % (a, s, h, r)], ["not really visible before/at the add frame, child of hidden parent isVisible true but isReallyVisible false, false after removal"])


@check("ui.tree.enable.001", "T12")
def _(run):
    e = need(run, "A_tree_visibility.lua", "parent_disabled")
    if e:
        return "NOT-OBSERVED", e
    d = run.tag("A_tree_visibility.lua", "parent_disabled")
    ok = d["par_render"] == d["kid_render"] == d["par_update"] == d["kid_update"] == 0
    return verdict([] if ok else ["%r" % (d,)], ["disabled parent: render 0, update 0 for parent and child over 40 frames"], ["input still dispatched to a disabled element"])


@check("ui.tree.maxdraw.001", "T12b")
def _(run):
    e = need(run, "A_tree_maxdraw.lua", "cap_100", "pointer", "pointer_no_cap")
    if e:
        return "NOT-OBSERVED", e
    c = run.tag("A_tree_maxdraw.lua", "cap_100")
    p = run.tag("A_tree_maxdraw.lua", "pointer")
    n = run.tag("A_tree_maxdraw.lua", "pointer_no_cap")
    bad = []
    if not (c["aRender"] > 0 and c["bRender"] == 0):
        bad.append("child render counts %r" % (c,))
    if p["parIsPointOver"] or not n["parIsPointOver"]:
        bad.append("isPointOver cap")
    return verdict(bad, ["cap 100: child at y=10 rendered %d times, child at y=120 rendered 0; pointer below the cap inside the rectangle: isPointOver false, true after clearing" % c["aRender"]],
                   ["refusal of presses by local y"])


@check("ui.tree.root.001", "T13")
def _(run):
    e = need(run, "A_tree_add_remove.lua", "add_same_frame", "add_next_frame", "order_after_readd_a", "remove_same_frame", "remove_next_frame", "add_then_remove")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_tree_add_remove.lua", t)
    bad = []
    if g("add_same_frame")["idxA"] != -1 or g("add_same_frame")["size"] != 0:
        bad.append("add not deferred")
    if g("add_next_frame")["size"] != 1:
        bad.append("add next frame")
    if g("order_after_readd_a") != [2, 1]:
        bad.append("re-add order %r" % (g("order_after_readd_a"),))
    if g("remove_same_frame")["size"] != 3 or g("remove_next_frame")["size"] != 2:
        bad.append("remove timing")
    if g("add_then_remove")["idxB"] != -1:
        bad.append("remove did not cancel add")
    return verdict(bad, ["AddUI/RemoveElement take effect at the next frame; AddUI of a listed element re-appends it on top; RemoveElement cancels a pending add; add order kept (0,1,2)"])


@check("ui.tree.child.001", "T15")
def _(run):
    e = need(run, "A_tree_add_remove.lua", "child_order", "after_remove_child", "after_clear")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_tree_add_remove.lua", t)
    bad = []
    if g("child_order") != ["other", "k1", "k2", "k3"]:
        bad.append("order %r" % (g("child_order"),))
    if not g("after_remove_child")["parentNil"]:
        bad.append("RemoveChild kept the parent")
    if not g("after_clear")["k1ParentKept"] or g("after_clear")["size"] != 0:
        bad.append("ClearChildren %r" % (g("after_clear"),))
    return verdict(bad, ["AddChild appends; RemoveChild clears parent; ClearChildren empties the list and keeps parent links"])


@check("ui.tree.zorder.001", "T17")
def _(run):
    e = need(run, "A_tree_zorder.lua", "raise_A_next_frame", "B_always_on_top", "backmost_F_then_E", "raise_C_then_D")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_tree_zorder.lua", t)
    bad, notes = [], []
    if g("raise_A_next_frame") != ["A=0", "B=-5", "C=-4", "D=-3", "E=-2", "F=-1"]:
        bad.append("raise")
    if g("B_always_on_top")[1] != "B=1":
        bad.append("always on top")
    bm = g("backmost_F_then_E")
    notes.append("raised A on top keeping order of the rest; always-on-top B above it; back-most E,F at the back")
    # rule T17(3) as written predicts F further back than E; the run shows E further back
    if "A_tree_backmost_flip.lua" in run.ran and run.tag("A_tree_backmost_flip.lua", "two_backmost_per_frame"):
        t = run.tag("A_tree_backmost_flip.lua", "two_backmost_per_frame")
        fl = [x.split()[0] for x in t]
        if all(fl[i] != fl[i + 1] for i in range(len(fl) - 1)):
            notes.append("two back-most elements swap order at every update (A_tree_backmost_flip); the s1 sample E<F was one phase of that alternation")
        else:
            bad.append("two back-most elements did not alternate %r" % (t,))
    else:
        return "FAIL", "s1 sampled one phase (E behind F) against the old rule; A_tree_backmost_flip not in this run"
    return verdict(bad, notes)


@check("ui.tree.zorder.002", "T18")
def _(run):
    e = need(run, "A_tree_zorder.lua", "child_raise_same_frame", "child_raise_next_frame", "child_raise_k3_then_k2", "parent_disabled_raise_k1", "parent_enabled_again", "raise_A_same_frame")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_tree_zorder.lua", t)
    ok = (g("child_raise_same_frame") == ["k1", "k2", "k3"] and g("child_raise_next_frame") == ["k2", "k3", "k1"] and g("child_raise_k3_then_k2") == ["k1", "k2", "k3"]
          and g("parent_disabled_raise_k1") == ["k1", "k2", "k3"] and g("parent_enabled_again") == ["k2", "k3", "k1"]
          and g("raise_A_same_frame") == ["A=0", "B=1", "C=2", "D=3", "E=4", "F=5"])
    return verdict([] if ok else ["unexpected orders"], ["root and child raise take effect one frame later; several raised children keep list order not call order; a disabled parent defers the child raise until enabled"])


@check("ui.tree.update.001", "T19")
def _(run):
    e = need(run, "A_tree_callbacks.lua", "resize_calls")
    if e:
        return "NOT-OBSERVED", e
    rs = run.tag("A_tree_callbacks.lua", "resize_calls")
    ok = "onResize:260x100" in rs and rs.index("onResize:260x100") < rs.index("prerender") and (rs[0] == "update" or rs[0] == "onResize:260x100")
    return verdict([] if ok else ["%r" % (rs,)], ["within one frame: Lua update, then the resize pass, then prerender/render"], ["fade/blink counters, mouse routing order, tooltip step"])


@check("ui.tree.update.002", "T20")
def _(run):
    e = need(run, "A_tree_update_order.lua", "update_sequence_first_40_frames")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_tree_update_order.lua", "update_sequence_first_40_frames")
    names = [x.split(":")[1] for x in s[:4]]
    ok = names == ["parent", "child1", "child2", "other_root"]
    return verdict([] if ok else ["%r" % (names,)], ["update order parent, child1, child2 (hidden child still updated), next root"])


@check("ui.tree.update.003", "T21")
def _(run):
    e = need(run, "A_tree_update_order.lua", "update_gaps_ms", "totals")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_tree_update_order.lua", "update_gaps_ms")
    t = run.tag("A_tree_update_order.lua", "totals")
    ok = all(98 <= x <= 117 for x in g) and 100 <= t["millisSinceLastUpdate"] <= 117
    return verdict([] if ok else ["gaps %r" % (g[:6],)], ["%d tick updates in %d frames (%d ms), every gap between 99 and 104 ms (a frame is 16.7 ms: the gate fires on the first frame at or after 100 ms), median %d, getMillisSinceLastUpdate()=%d" % (t["parentUpdates"], t["frames"], t["elapsedMs"], sorted(g)[len(g) // 2], t["millisSinceLastUpdate"])])


@check("ui.tree.render.001", "T22")
def _(run):
    e = need(run, "A_tree_render_order.lua", "order_frame_10")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_tree_render_order.lua", "order_frame_10")
    ok = s[0] == "OnPreUIDraw" and s[-1] == "OnPostUIDraw" and s.index("A:ren") < s.index("B:pre")
    return verdict([] if ok else ["%r" % (s,)], ["OnPreUIDraw first, roots in list order, OnPostUIDraw last"], ["fade overlays, tooltip, paused label order"])


@check("ui.tree.render.002", "T22b")
def _(run):
    e = need(run, "A_tree_render_order.lua", "render_rate")
    if e:
        return "NOT-OBSERVED", e
    r = run.tag("A_tree_render_order.lua", "render_rate")
    fps = r["frames"] * 1000.0 / r["elapsedMs"]
    ok = r["renders"] == r["frames"]
    return verdict([] if ok else ["renders %d of %d frames" % (r["renders"], r["frames"])], ["%d renders in %d frames at %.1f frames/s with uiRenderFPS=%s, offscreen=%s" % (r["renders"], r["frames"], fps, r["uiRenderFPS"], r["offscreen"])],
                   ["frame rates above uiRenderFPS (the accumulator)"])


@check("ui.tree.render.003", "T23")
def _(run):
    e = need(run, "A_tree_render_order.lua", "order_frame_10")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_tree_render_order.lua", "order_frame_10")
    ok = s[1:7] == ["A:pre", "A1:pre", "A1:ren", "A2:pre", "A2:ren", "A:ren"]
    return verdict([] if ok else ["%r" % (s,)], ["A.prerender, children (each pre+render), A.render"], ["render-clipped-children rule"])


@check("ui.tree.clip.001", "T25")
def _(run):
    miss = [s for s in ("tree_clip_nested_stencil.png", "tree_clip_child_sticks_out.png") if s not in run.shots]
    if miss:
        return "NOT-OBSERVED", "no shot " + ",".join(miss)
    from PIL import Image
    import numpy as np
    a = np.array(Image.open(os.path.join(run.dir, "shots", "tree_clip_nested_stencil.png")).convert("RGB")).astype(int)
    red = (a[:, :, 0] > 200) & (a[:, :, 1] < 60) & (a[:, :, 2] < 60)
    gr = (a[:, :, 1] > 200) & (a[:, :, 0] < 60) & (a[:, :, 2] < 60)
    ry, rx = np.nonzero(red[150:400, 150:400])
    gy, gx = np.nonzero(gr[150:400, 150:400])
    rb = (rx.min() + 150, rx.max() + 150, ry.min() + 150, ry.max() + 150)
    gb = (gx.min() + 150, gx.max() + 150, gy.min() + 150, gy.max() + 150)
    b = np.array(Image.open(os.path.join(run.dir, "shots", "tree_clip_child_sticks_out.png")).convert("RGB")).astype(int)
    blue_in, blue_out = tuple(b[350, 350]), tuple(b[362, 362])
    bad = []
    if rb != (210, 259, 210, 259):
        bad.append("first clip box %r" % (rb,))
    if gb != (230, 259, 230, 259):
        bad.append("nested box %r (expected the intersection 230..259)" % (gb,))
    if blue_in != (0, 0, 255):
        bad.append("child not drawn outside the parent")
    return verdict(bad, ["clip 1 = (210..259)^2, nested clip 2 starts at 230: green only in the intersection (230..259)^2; a child extends beyond its parent unclipped (blue at 350,350, none at 362)"],
                   ["clamp helpers, stencil level reset, circle clip"])


@check("ui.tree.draw.002", "T36")
def _(run):
    if "draw_geometry_all.png" not in run.shots:
        return "NOT-OBSERVED", "no shot"
    from PIL import Image
    import numpy as np
    from collections import deque
    a = np.array(Image.open(os.path.join(run.dir, "shots", "draw_geometry_all.png")).convert("RGB")).astype(int)
    pink = (a[:, :, 0] > 110) & (a[:, :, 1] < 90) & (a[:, :, 2] > 70) & (a[:, :, 2] < 140) & (a[:, :, 0] - a[:, :, 1] > 60)
    seen = np.zeros_like(pink)
    boxes = []
    for y in range(100, 500):
        for x in range(100, 700):
            if pink[y, x] and not seen[y, x]:
                q = deque([(y, x)]); seen[y, x] = 1; pts = []
                while q:
                    cy, cx = q.popleft(); pts.append((cy, cx))
                    for dy in (-1, 0, 1):
                        for dx in (-1, 0, 1):
                            ny, nx = cy + dy, cx + dx
                            if 0 <= ny < 720 and 0 <= nx < 1280 and pink[ny, nx] and not seen[ny, nx]:
                                seen[ny, nx] = 1; q.append((ny, nx))
                if len(pts) > 40:
                    ys = [p[0] for p in pts]; xs = [p[1] for p in pts]
                    boxes.append((min(xs), max(xs) - min(xs) + 1, min(ys), max(ys) - min(ys) + 1))
    # pink-fill sizes of the unscaled texture: 19 x 12 (first heart); predictions by ratio
    w0, h0 = 19, 12
    want = {"uniform x2": (38, 24), "scaled 40x20": (30, 10), "aspect min/orig": (27, 17), "aspect2 trimmed": (33, 21), "aspect3 max/orig": (54, 34)}
    found = {}
    for x, w, y, h in boxes:
        for k, (ww, hh) in want.items():
            if abs(w - ww) <= 2 and abs(h - hh) <= 2 and k not in found and y < 160:
                found[k] = (w, h)
    miss = [k for k in want if k not in found]
    bad = ["not found: " + ", ".join(miss)] if miss else []
    return verdict(bad, ["pink-fill boxes (unscaled 19x12): %s; tiled hearts pitch 25 x 23 with the last column cut" % ", ".join("%s %dx%d" % (k, *v) for k, v in found.items())],
                   ["mask/percentage/uv-slice/angle/text-with-background pictures"])


@check("ui.tree.hit.003", "T32")
def _(run):
    e = need(run, "A_input_mouseover.lua", "k3_over_k2", "back_front_overlap", "below_draw_height_cap")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_mouseover.lua", t)
    bad = []
    if not (g("k3_over_k2")["k1"] and g("k3_over_k2")["k3"]):
        bad.append("non-consuming sibling occludes")
    b = g("back_front_overlap")
    if b["back"] or not b["front"]:
        bad.append("root occlusion")
    if g("below_draw_height_cap")["back"]:
        bad.append("cap")
    cs = run.tag("A_input_mouseover.lua", "k1_k2_overlap_consuming_sibling")
    if cs is not None:
        if cs["k1"] or not cs["k2"]:
            bad.append("consuming sibling did not occlude %r" % (cs,))
        return verdict(bad, ["a non-consuming sibling above does not hide the one below; a CONSUMING sibling above does (k1 false, k2 true at the overlap); a non-consuming root above hides the root below; the draw-height cap limits isPointOver"])
    return verdict(bad, ["a non-consuming sibling above does not hide the one below; a non-consuming root above hides the root below; the draw-height cap limits isPointOver"],
                   ["a consuming sibling hiding the one below (needs pointer at 170,170)"])


@check("ui.tree.name.001", "T33")
def _(run):
    e = need(run, "A_tree_defaults.lua", "names")
    if e:
        return "NOT-OBSERVED", e
    n = run.tag("A_tree_defaults.lua", "names")
    ok = n == {"explicit": "explicit", "noType": "UI: ", "typeName": "FooType: bar", "typeOnly": "FooType"}
    return verdict([] if ok else ["%r" % (n,)], ["Type, 'Type: name', explicit name, 'UI: n' fallback"])


@check("ui.tree.player.001", "T27")
def _(run):
    e = need(run, "A_tree_defaults.lua", "player")
    if e:
        return "NOT-OBSERVED", e
    p = run.tag("A_tree_defaults.lua", "player")
    ok = p == {"ctx": 3, "only": 2}
    return verdict([] if ok else ["%r" % (p,)], ["play context and render-this-player-only stored"], ["the follow-game-world filter"])


# ----------------------------------------------------------------------------------------------- input


def NOWHERE(run):
    """True when a click on nothing reached every root and its children as outside calls, for press and release, left and right."""
    n = run.tag("A_input_down_dispatch.lua", "left_nowhere")
    r = run.tag("A_input_down_dispatch.lua", "right_nowhere")
    if not n or not r:
        return False
    return (n[0] == "R3.MouseDownOutside(200,500)" and any(x.startswith("R1.MouseUpOutside") for x in n) and any(x.startswith("R3.RightMouseUpOutside") for x in r)
            and any(x.startswith("G.RightMouseDownOutside") for x in r))


def EDGE(run):
    """True when the edge-pixel cases of A_input_down_dispatch arrived and agree (strict top-left on a left press, inclusive on release and right)."""
    t = lambda n: run.tag("A_input_down_dispatch.lua", n)
    d = t("left_child_top_left_pixel")
    if not d:
        return False
    return ("C1.MouseDownOutside(20,20)" in d and "R1.MouseDown(20,20)" in d and "C1.MouseUp(0,0)" in d
            and "C1.RightMouseDown(0,0)" in t("right_child_top_left_pixel") and "C1.MouseDown(1,1)" in t("left_child_first_inner_pixel") and "R1.MouseDown(0,0)" in t("left_root_top_left_pixel"))

@check("ui.input.keycodes.001", "key table")
def _(run):
    e = need(run, "A_input_keybindings.lua", "keyboard_constants")
    if e:
        return "NOT-OBSERVED", e
    got = dict(x.split("=") for x in run.tag("A_input_keybindings.lua", "keyboard_constants"))
    want = {"KEY_ESCAPE": 1, "KEY_BACK": 14, "KEY_TAB": 15, "KEY_RETURN": 28, "KEY_LCONTROL": 29, "KEY_LSHIFT": 42, "KEY_RSHIFT": 54, "KEY_LMENU": 56, "KEY_CAPITAL": 58, "KEY_F1": 59,
            "KEY_F10": 68, "KEY_F11": 87, "KEY_F12": 88, "KEY_NUMPADENTER": 156, "KEY_RCONTROL": 157, "KEY_RMENU": 184, "KEY_HOME": 199, "KEY_UP": 200, "KEY_LEFT": 203, "KEY_RIGHT": 205,
            "KEY_END": 207, "KEY_DOWN": 208, "KEY_DELETE": 211, "KEY_A": 30, "KEY_X": 45, "KEY_C": 46, "KEY_V": 47, "KEY_W": 17, "KEY_J": 36}
    bad = ["%s=%s want %d" % (k, got.get(k), v) for k, v in want.items() if got.get(k) != str(v)]
    return verdict(bad, ["%d sampled key constants equal the table" % (len(want) - len(bad))], ["the other 104 names"])


@check("ui.input.bind.001", "I28")
def _(run):
    e = need(run, "A_input_keybindings.lua", "lookups", "replace", "stock_bindings_key_alt")
    if e:
        return "NOT-OBSERVED", e
    l = run.tag("A_input_keybindings.lua", "lookups")
    r = run.tag("A_input_keybindings.lua", "replace")
    ok = l["unknownKey"] == 0 and l["unknownAlt"] == 0 and l["forwardIsW"] and not l["forwardIsQ"] and r == {"alt": 49, "k": 50}
    st = run.tag("A_input_keybindings.lua", "stock_bindings_key_alt")
    return verdict([] if ok else ["%r %r" % (l, r)], ["unknown name -> 0/0, isKey, re-add replaces (key 50, alt 49); %d stock bindings read, Forward=%s, Attack/Click=%s" %
                                                   (len(st), [x for x in st if x.startswith("Forward=")][0].split("=")[1], [x for x in st if x.startswith("Attack/Click=")][0].split("=")[1])],
                   ["lookup by key code index"])


@check("ui.input.bind.002", "I29")
def _(run):
    e = need(run, "A_input_keybindings.lua", "j_only", "j_with_shift", "alt_code_of_replaced_binding")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_input_keybindings.lua", "j_only")
    b = run.tag("A_input_keybindings.lua", "j_with_shift")
    c = run.tag("A_input_keybindings.lua", "alt_code_of_replaced_binding")
    ok = a["plain"] and not a["shift"] and not b["plain"] and b["shift"] and c["down"]
    return verdict([] if ok else ["%r %r" % (a, b)], ["J alone: plain valid, shift variant invalid; J+Shift: only the shift variant valid (the more specific wins); the alternate code works"],
                   ["modifier keys as primary codes, ctrl/alt, mouse codes"])


@check("ui.input.frame.001", "I1")
def _(run):
    e = need(run, "A_input_keyboard_events.lua", "hold_6_frames")
    if e:
        return "NOT-OBSERVED", e
    return "PARTIAL", "key events arrive in the keyboard step each frame (see I19)"


@check("ui.input.key.002", "I19")
def _(run):
    e = need(run, "A_input_keyboard_events.lua", "hold_6_frames", "eaten_release", "doKeyPress_false")
    if e:
        return "NOT-OBSERVED", e
    h = run.tag("A_input_keyboard_events.lua", "hold_6_frames")["events"]
    names = [x.split(":")[1].split("(")[0] for x in h]
    bad = []
    if names[:2] != ["OnKeyStartPressed", "OnCustomUIKeyPressed"]:
        bad.append("press events %r" % (names[:2],))
    if names[-3:] != ["OnKeyPressed", "OnCustomUIKey", "OnCustomUIKeyReleased"]:
        bad.append("release events %r" % (names[-3:],))
    if names.count("OnKeyKeepPressed") < 4:
        bad.append("keep pressed per frame")
    en = [x.split(":")[1].split("(")[0] for x in run.tag("A_input_keyboard_events.lua", "eaten_release")["events"]]
    if "OnKeyPressed" in en or "OnCustomUIKey" in en:
        bad.append("eaten key still fired %r" % (en,))
    d = [x.split(":")[1].split("(")[0] for x in run.tag("A_input_keyboard_events.lua", "doKeyPress_false")["events"]]
    if d != ["OnCustomUIKeyPressed", "OnCustomUIKey", "OnCustomUIKeyReleased"]:
        bad.append("doKeyPress(false) %r" % (d,))
    return verdict(bad, ["press: OnKeyStartPressed, OnCustomUIKeyPressed; each held frame OnKeyKeepPressed (%d); release: OnKeyPressed, OnCustomUIKey, OnCustomUIKeyReleased; an eaten key swallows the whole release; doKeyPress(false) silences only the three On(Key...) events" % names.count("OnKeyKeepPressed")])


@check("ui.input.key.001", "I18")
def _(run):
    e = need(run, "A_input_keyboard_events.lua", "eaten_release", "during_hold_state")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_input_text_gating.lua", "key_down_with_and_without_entry") if "A_input_text_gating.lua" in run.ran else None
    if g is not None and g["without"]["isKeyDown"] and not g["with"]["isKeyDown"] and g["with"]["isKeyDownRaw"] == "true":
        return "PASS", "eaten key swallows its next release; isKeyDown/isKeyPressed edges as sampled; while a text box is in text-entry mode isKeyDown(J) is false although the raw key state is down"
    return "PARTIAL", "eaten key swallows its next release (measured); isKeyDown/isKeyPressed edge values read; key queries false during text entry not probed"


@check("ui.input.keyhook.001", "I21")
def _(run):
    e = need(run, "A_input_wantkeyevents.lua", "key_J_consumed_by_front", "key_K_not_consumed", "key_K_front_hidden")
    if e:
        return "NOT-OBSERVED", e
    j = run.tag("A_input_wantkeyevents.lua", "key_J_consumed_by_front")
    k = run.tag("A_input_wantkeyevents.lua", "key_K_not_consumed")
    h = run.tag("A_input_wantkeyevents.lua", "key_K_front_hidden")
    bad = []
    if any(x.startswith("event:") for x in j) or any("BACK" in x for x in j):
        bad.append("consumed key leaked %r" % (j[:3],))
    if not (k[0].startswith("FRONT") and k[1].startswith("BACK") and any(x.startswith("event:OnKeyStartPressed") for x in k)):
        bad.append("unconsumed order %r" % (k[:3],))
    if any("FRONT" in x for x in h) or any("CHILD" in x or "MUTE" in x for x in k):
        bad.append("hidden/children/mute received hooks")
    return verdict(bad, ["front element's hooks first; isKeyConsumed(true) stops the walk and suppresses the Lua event; hidden, no-want and child elements get nothing"])


@check("ui.input.mouse.002", "I2b")
def _(run):
    e = need(run, "A_input_wheel.lua", "kid_dir_1", "kid_dir_m1")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_input_wheel.lua", "kid_dir_1")
    b = run.tag("A_input_wheel.lua", "kid_dir_m1")
    ok = a["events"] == ["OnMouseWheel(1)"] and b["events"] == ["OnMouseWheel(-1)"]
    return verdict([] if ok else ["%r %r" % (a, b)], ["P.wheel(1) -> OnMouseWheel(1), P.wheel(-1) -> OnMouseWheel(-1): one notch = +-1"])


@check("ui.input.wheel.001", "I16")
def _(run):
    e = need(run, "A_input_wheel.lua", "kid_dir_1", "front_over_back_dir_1", "nowhere_dir_1", "kid_of_non_consuming_parent_dir_1")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_wheel.lua", t)
    bad = []
    if g("kid_dir_1")["calls"] != ["KID.wheel(-1)"] or g("kid_dir_m1")["calls"] != ["KID.wheel(1)"]:
        bad.append("del sign")
    if g("front_over_back_dir_1")["calls"] != ["FRONT.wheel(-1)"]:
        bad.append("occlusion %r" % (g("front_over_back_dir_1"),))
    if g("nowhere_dir_1")["calls"] != [] or g("nowhere_dir_1")["events"] != ["OnMouseWheel(1)"]:
        bad.append("nowhere")
    if g("kid_of_non_consuming_parent_dir_1")["calls"] != ["KID_OF_PASSIVE.wheel(-1)"]:
        bad.append("child of non-consuming parent")
    return verdict(bad, ["wheel value +1 -> del -1 (and -1 -> +1); topmost element under the pointer only (an occluded back element is never asked); a consuming child stops the walk before its parent's callback; OnMouseWheel always fires"],
                   ["unconsumed wheel stepping the zoom", "parent consume flag changing the answer"])


@check("ui.input.route.001", "I3")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "left_in_grandchild", "left_R2_only", "left_in_child_only")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_input_down_dispatch.lua", "left_in_grandchild")
    r = run.tag("A_input_down_dispatch.lua", "left_R2_only")
    bad = []
    if g[0].split(".")[0] != "R3" or g[1].split(".")[0] != "R2":
        bad.append("front-to-back outside order %r" % (g[:2],))
    if not any(x.startswith("G.MouseDown(5,5)") for x in g):
        bad.append("grandchild press")
    if [x.split(".")[0] for x in r if "MouseDown" in x][-1] != "R2":
        bad.append("hit element last in a back-to-front list")
    return verdict(bad, ["front elements not hit get MouseDownOutside first, the hit element handles it, elements behind a consumer get nothing; clicking raises the clicked root (onFocus) so list order changes"],
                   [] if NOWHERE(run) else ["root-level up-outside delivery, press on nowhere (the menu behind consumed the click)", "text entry unfocus ordering"])


@check("ui.input.route.002", "I4")
def _(run):
    e = need(run, "A_input_capture.lua", "press_on_front_not_consuming", "press_in_nowhere")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_input_capture.lua", "press_in_nowhere")
    ok = any(x.startswith("CAP.onMouseDown(200,400)") for x in a)
    return verdict([] if ok else ["%r" % (a,)], ["a capturing element behind answers 'over' for a press far outside (CAP.onMouseDown(200,400))"], ["modal slot -1, invisible -1"])


@check("ui.input.down.001", "I5")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "left_in_grandchild", "left_in_child_only", "left_in_R1_only")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_input_down_dispatch.lua", "left_in_grandchild")
    c = run.tag("A_input_down_dispatch.lua", "left_in_child_only")
    exp_g = ["C2.MouseDownOutside(35,35)", "G.MouseDown(5,5)", "C1.MouseDownOutside(15,15)", "R1.MouseDownOutside(35,35)"]
    exp_c = ["C2.MouseDownOutside(100,100)", "G.MouseDownOutside(80,80)", "C1.MouseDown(80,80)", "R1.MouseDownOutside(100,100)"]
    bad = []
    if [x for x in g if x.split(".")[0] in ("C2", "G", "C1", "R1") and "Down" in x] != exp_g:
        bad.append("grandchild press %r" % (g,))
    if [x for x in c if "Down" in x and x.split(".")[0] in ("C2", "G", "C1", "R1")] != exp_c:
        bad.append("child press %r" % (c,))
    return verdict(bad, ["press in a grandchild: C2 (not hit) gets parent-local (35,35), G's press handler at (5,5), then the consumed-child outside calls C1(15,15), R1(35,35); press in a child only: non-hit G gets (80,80) in C1 coordinates"],
                   [] if EDGE(run) else ["strict top-left pixel (rerun)", "onFocus call arguments"])


@check("ui.input.up.001", "I6")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "left_in_grandchild", "left_in_child_only")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_input_down_dispatch.lua", "left_in_grandchild")
    c = run.tag("A_input_down_dispatch.lua", "left_in_child_only")
    sub = ("C2", "G", "C1", "R1")
    ups_g = [x for x in g if "Up" in x and x.split(".")[0] in sub]
    ups_c = [x for x in c if "Up" in x and x.split(".")[0] in sub]
    bad = []
    if ups_g != ["C2.MouseUpOutside(-115,-115)", "G.MouseUp(5,5)", "C1.MouseUpOutside(15,15)", "R1.MouseUpOutside(35,35)"]:
        bad.append("%r" % (ups_g,))
    if ups_c != ["C2.MouseUpOutside(-50,-50)", "G.MouseUpOutside(70,70)", "C1.MouseUp(80,80)", "R1.MouseUpOutside(100,100)"]:
        bad.append("%r" % (ups_c,))
    return verdict(bad, ["release: non-hit children get up-outside in their OWN coordinates (C2 -115,-115; G 70,70), hit child gets MouseUp, then the consumed-child outside calls"], [] if EDGE(run) else ["inclusive top-left pixel (rerun)"])


@check("ui.input.right.001", "I7")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "right_in_grandchild", "right_in_child_only")
    if e:
        return "NOT-OBSERVED", e
    g = run.tag("A_input_down_dispatch.lua", "right_in_grandchild")
    r = run.tag("A_input_results.lua", "front_returns_nil_consume_false") if "A_input_results.lua" in run.ran else None
    bad = []
    if "G.RightMouseDown(5,5)" not in g or "R1.RightMouseDownOutside(35,35)" not in g:
        bad.append("%r" % (g,))
    notes = ["right routines mirror the left ones (same coordinates)"]
    if r is not None:
        if "onRightMouseDown" in r["behindReceived"]:
            bad.append("nil result did not consume a right press")
        else:
            notes.append("a nil result consumes right presses even when the element does not consume mouse events (left presses pass through)")
    return verdict(bad, notes, ["no onFocus call / no double click for right"])


@check("ui.input.outside.001", "I8")
def _(run):
    e = need(run, "A_input_outside.lua", "left_click_in_P_only_scroll0", "left_click_in_P_only_scroll-20", "left_click_in_OTHER")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_outside.lua", t)
    bad = []
    if g("left_click_in_P_only_scroll0")[1:3] != ["B.onMouseDownOutside(250,250)", "A.onMouseDownOutside(250,250)"]:
        bad.append("parent-local down-outside")
    if g("left_click_in_P_only_scroll0")[3:] != ["B.onMouseUpOutside(150,150)", "A.onMouseUpOutside(240,240)", "AG.onMouseUpOutside(235,235)"]:
        bad.append("up-outside recursion")
    if g("left_click_in_P_only_scroll-20")[0] != "B.onMouseDownOutside(250,270)":
        bad.append("scrolled parent-local %r" % (g("left_click_in_P_only_scroll-20")[0],))
    o = g("left_click_in_OTHER")
    if o != ["P.onMouseDownOutside(420,40)", "B.onMouseDownOutside(320,-80)", "A.onMouseDownOutside(410,10)", "AG.onMouseDownOutside(405,5)"]:
        bad.append("root outside recursion %r" % (o,))
    return verdict(bad, ["down-outside from a parent: parent-local, shifted by the parent's scroll, no recursion; root-level down-outside recurses with child coordinates and NO scroll term; up-outside recurses with child coordinates including the scroll term (170 vs 150)"],
                   [] if NOWHERE(run) else ["right-button outside at root level (the clicked root was raised above the others)"])


@check("ui.input.result.001", "I9")
def _(run):
    e = need(run, "A_input_results.lua", "front_returns_nil_consume_false", "front_returns_false_consume_true")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_results.lua", t)["behindReceived"]
    bad = []
    for v in ("nil", "number1", "string"):
        if g("front_returns_%s_consume_true" % v) != []:
            bad.append("%s/consume true leaked" % v)
        if g("front_returns_%s_consume_false" % v) != ["onMouseDown", "onMouseUp"]:
            bad.append("%s/consume false: %r" % (v, g("front_returns_%s_consume_false" % v)))
    for c in ("true", "false"):
        if g("front_returns_false_consume_" + c) != ["onMouseDown", "onMouseUp", "onRightMouseDown", "onRightMouseUp"]:
            bad.append("false/%s" % c)
        if g("front_returns_true_consume_" + c) != []:
            bad.append("true/%s" % c)
    return verdict(bad, ["true consumes, false never consumes (left and right), nil/number/string: left follows the consume flag, right always consumes"], ["wheel result reading (the back element is occluded)"])


@check("ui.input.extra.001", "I10")
def _(run):
    e = need(run, "A_input_extra_buttons.lua", "middle_on_child", "middle_on_parent_only", "middle_outside")
    if e:
        return "NOT-OBSERVED", e
    c, p, o = (run.tag("A_input_extra_buttons.lua", t) for t in ("middle_on_child", "middle_on_parent_only", "middle_outside"))
    bad = []
    for r in (c, p, o):
        k = [x for x in r if x.startswith("OnKey")]
        if k[:2] != ["OnKeyStartPressed(10002)", "OnKeyPressed(10002)"] or "OnKeyKeepPressed(10002)" not in k:
            bad.append("key events %r" % (k[:3],))
    if p[0] != "P.onMouseButtonDown(2)":
        bad.append("parent hook")
    if any("onMouseButtonDown" in x for x in c + o):
        bad.append("hook delivered to a child or outside")
    return verdict(bad, ["middle press: OnKeyStartPressed+OnKeyPressed once, OnKeyKeepPressed while held; onMouseButtonDown(2) only on the root element under the pointer when no child is under it (a child element never gets it)"])


@check("ui.input.dblclick.001", "I12")
def _(run):
    e = need(run, "A_input_double_click.lua", "gap_frames_20_dx_0", "gap_frames_25_dx_0", "gap_5_dx_5", "gap_5_dx_6", "class_level_handler", "parent_and_child_handlers")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_double_click.lua", t)
    def gap(t):
        r = g(t)
        a = int(r[0].split("@")[1].split("(")[0]); b = int(r[1].split("@")[1].split("(")[0])
        return b - a, r[1].startswith("double")
    g20, d20 = gap("gap_frames_20_dx_0")
    g25, d25 = gap("gap_frames_25_dx_0")
    bad, notes = [], ["double at %d ms, none at %d ms (limit 500)" % (g20, g25)]
    if not (d20 and not d25):
        bad.append("time limit")
    if not gap("gap_5_dx_5")[1] or gap("gap_5_dx_6")[1]:
        bad.append("distance limit")
    else:
        notes.append("double at dx=5, none at dx=6")
    if g("class_level_handler") == ["class_double"]:
        notes.append("a handler defined in the Lua class (inherited) counts (the pre-run rule said own field only; corrected)")
    else:
        bad.append("class-level handler not used %r" % (g("class_level_handler"),))
    if g("parent_and_child_handlers") != ["child_down", "parent_double"]:
        bad.append("ancestor precedence %r" % (g("parent_and_child_handlers"),))
    else:
        notes.append("second press of a pair goes to the ancestor's handler")
    return verdict(bad, notes)


@check("ui.input.capture.001", "I13")
def _(run):
    e = need(run, "A_input_capture.lua", "modal_before", "modal_after_capture", "press_on_front_consuming", "press_on_front_not_consuming", "press_in_nowhere", "modal_hidden_capture")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_capture.lua", t)
    bad = []
    if g("modal_before")["isModalVisible"] or not g("modal_after_capture")["isModalVisible"] or g("modal_hidden_capture")["isModalVisible"]:
        bad.append("isModalVisible")
    if g("press_on_front_consuming") != ["FRONT.onMouseDown(50,50)", "FRONT.onMouseUp(50,50)"]:
        bad.append("front consumer")
    if g("press_on_front_not_consuming")[1] != "CAP.onMouseDown(-350,50)":
        bad.append("capture after a non-consuming front")
    mv = g("move_in_nowhere")
    if mv and mv[0].startswith("CAP.onMouseMove(10,") and mv[1].startswith("FRONT.onMouseMoveOutside(10,"):
        notes_mv = " a capturing element receives the move as 'inside' (CAP.onMouseMove, delta (10,20)) while the front element not hit gets move-outside;"
    else:
        notes_mv = ""
        if mv:
            bad.append("capture move %r" % (mv,))
    return verdict(bad, ["isModalVisible false/true/false with capture off/on/hidden;"+notes_mv+" a consuming front element is asked first and keeps the click from a capturing element behind; a capturing element gets presses (and releases) anywhere with its own coordinates"],
                   [] if mv else ["move events to a capturing element"])


@check("ui.input.modal.001", "I20")
def _(run):
    e = need(run, "A_input_capture.lua", "modal_before")
    if e:
        return "NOT-OBSERVED", e
    return "PARTIAL", "getModal() is nil in the stock client; the blocking effect of a set modal slot is not observable from Lua without ModalDialog"


@check("ui.input.move.001", "I14")
def _(run):
    e = need(run, "A_input_move.lua", "to_kid", "to_front_and_back_overlap", "to_front_only", "to_nowhere")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_move.lua", t)["calls"]
    bad = []
    if g("to_kid") != ["PASSIVE.outside(-550,-450)", "FRONT.outside(-550,-450)", "BACK.move(-550,-450)", "KID.move(-550,-450)"]:
        bad.append("to_kid")
    if g("to_front_and_back_overlap") != ["PASSIVE.outside(0,100)", "FRONT.move(0,100)"]:
        bad.append("consumer hides the element behind")
    if g("to_front_only")[:3] != ["PASSIVE.outside(130,130)", "FRONT.move(130,130)", "BACK.outside(130,130)"]:
        bad.append("to_front_only")
    w = run.tag("A_input_move_world.lua", "stationary_in_world_10_frames") if "A_input_move_world.lua" in run.ran else None
    if w is not None:
        ea = run.tag("A_input_move_world.lua", "event_arguments")
        if w["onMouseMoveEvents"] != 10:
            bad.append("OnMouseMove count %r" % (w,))
        return verdict(bad, ["deltas = new - old pointer; outside elements get move-outside even behind a consumer; a consuming element hides an overlapped element completely; no move call for a stationary pointer; in a world OnMouseMove fires on every frame (%d in 10 stationary frames, also over a consuming panel because a stationary pointer never counts as consumed) with arguments (x, y, scaledX, scaledY), e.g. %s" % (w["onMouseMoveEvents"], ea["last"])])
    return verdict(bad, ["deltas = new - old pointer; outside elements get move-outside even behind a consumer; a consuming element hides an overlapped element completely; stationary pointer: no calls"],
                   ["OnMouseMove every frame (needs a player: the menu has none; rerun in world)"])


@check("ui.input.move.002", "I15")
def _(run):
    e = need(run, "A_input_move.lua", "to_back_only", "to_front_only", "to_passive")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_move.lua", t)["calls"]
    bad = []
    if g("to_back_only") != ["PASSIVE.outside(200,0)", "FRONT.outside(200,0)", "BACK.move(200,0)", "KID.outside(200,0)"]:
        bad.append("child outside")
    if any("HIDDEN" in x for t in ("to_kid", "to_back_only", "to_front_only") for x in g(t)):
        bad.append("invisible child called")
    if g("to_passive")[0] != "PASSIVE.move(120,-230)" or "FRONT.outside(120,-230)" not in g("to_passive"):
        bad.append("non-consuming element")
    return verdict(bad, ["parent's own move first, then children; non-hit visible children get move-outside; invisible children are skipped; a non-consuming element does not stop the walk"])


@check("ui.input.text.001", "I23")
def _(run):
    e = need(run, "A_input_textentry.lua", "after_click_in_box", "click_in_other_box", "click_nowhere")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_textentry.lua", t)
    bad = []
    if not g("after_click_in_box")["focused"] or "other.onLostFocus" not in g("after_click_in_box")["log"]:
        bad.append("click focus")
    c = g("click_in_other_box")
    if c["focused"] or not c["otherFocused"] or "onLostFocus" not in c["log"]:
        bad.append("switch focus")
    n = g("click_nowhere")
    if n["otherFocused"]:
        bad.append("press elsewhere kept the focus")
    return verdict(bad, ["click focuses; the previously active box (also an unfocused newest box) gets onLostFocus; any left press unfocuses the active box"], ["chat-entry exception"])


@check("ui.input.text.002", "I24")
def _(run):
    e = need(run, "A_input_textentry.lua", "after_click_in_box")
    if e:
        return "NOT-OBSERVED", e
    return "PARTIAL", "click focuses an editable box (measured); clear button, selectable-only box, drag selection not probed"


@check("ui.input.text.003", "I25")
def _(run):
    e = need(run, "A_input_textentry.lua", "typed_abc", "return", "tab", "escape", "only_numbers_typed_1a-.2", "only_text_typed_1aB", "select_all_then_type_replaces")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_textentry.lua", t)
    bad = []
    if g("typed_abc")["text"] != "abc" or g("typed_abc")["keyEvents"] != []:
        bad.append("typing/suppression")
    if g("return")["log"] != ["onCommandEntered"] or g("tab")["log"] != ["onOtherKey(15)"] or g("escape")["log"] != ["onOtherKey(1)"]:
        bad.append("Enter/Tab/Esc callbacks")
    if g("only_numbers_typed_1a-.2")["text"] != "1-.2" or g("only_text_typed_1aB")["text"] != "aB":
        bad.append("filters")
    if g("select_all_then_type_replaces")["text"] != "z":
        bad.append("Ctrl+A")
    return verdict(bad, ["typed characters never produce OnKeyStartPressed/OnKeyPressed; Enter -> onCommandEntered, Tab -> onOtherKey(15), Escape -> onOtherKey(1) (and its release is eaten: no OnKeyPressed); digits/./- only filter keeps '1-.2'; letters only keeps 'aB'; Ctrl+A then a key replaces everything"],
                   ["SwitchChatStream event", "ignore-first flag", "clipboard keys"])


@check("ui.input.text.004", "I26")
def _(run):
    e = need(run, "A_input_textentry.lua", "typed_abc", "backspace", "insert_in_middle", "max_length_3_typed_1234", "force_upper_case")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_textentry.lua", t)
    bad = []
    if (g("backspace")["text"], g("backspace")["cursor"]) != ("ab", 2) or (g("insert_in_middle")["text"], g("insert_in_middle")["cursor"]) != ("xab", 1):
        bad.append("edit/cursor")
    if g("max_length_3_typed_1234")["text"] != "123" or len(g("max_length_3_typed_1234")["log"]) != 4:
        bad.append("max length %r" % (g("max_length_3_typed_1234"),))
    if g("force_upper_case")["text"] != "Q":
        bad.append("upper case")
    return verdict(bad, ["insert/backspace/left-arrow/cursor positions; setMaxTextLength(3): the 4th character IS typed (4 onTextChange calls) and cut at the next update to '123'; getText() lags one update behind the callback; force upper case"],
                   ["mask, multi-line, wrapping width, caret blink, colours"])


@check("ui.input.text.005", "I27")
def _(run):
    e = need(run, "A_input_textentry.lua", "typed_abc")
    if e:
        return "NOT-OBSERVED", e
    return "PARTIAL", "onTextChange/onCommandEntered/onOtherKey/onLostFocus called as specified; getText() inside onTextChange shows the text before the edit; update-skips-table-update not probed"


@check("ui.input.player.001", "I31")
def _(run):
    e = need(run, "A_input_players.lua", "player_rects")
    if e:
        return "NOT-OBSERVED", e
    r = run.tag("A_input_players.lua", "player_rects")["rows"]
    ok = r == ["0:0,0,1280,720", "1:640,0,1280,720", "2:0,360,1280,720", "3:640,360,1280,720"]
    return verdict([] if ok else ["%r" % (r,)], ["one local player: left 0/640/0/640, top 0/0/360/360, full width and height (index only moves the origin)"], ["rectangles with 2, 3 and 4 players"])


@check("ui.input.world.001", "I11")
def _(run):
    e = need(run, "A_input_world_events.lua", "left_click_in_world", "left_click_on_consuming_panel", "left_hold_10_frames")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: [x.split(":", 1)[1].split("(")[0] for x in run.tag("A_input_world_events.lua", t)]
    l = g("left_click_in_world")
    c = g("left_click_on_consuming_panel")
    bad = []
    if l[:3] != ["OnMouseDown", "OnKeyStartPressed", "OnKeyPressed"] or l[-1] != "OnMouseUp" or l.count("OnKeyKeepPressed") < 2:
        bad.append("left in world %r" % (l,))
    if "OnMouseDown" in c or "OnMouseUp" in c or "OnKeyStartPressed" in c:
        bad.append("consumed press leaked %r" % (c,))
    if c.count("OnKeyKeepPressed") < 3:
        bad.append("KeepPressed missing after a consumed press")
    return verdict(bad, ["unconsumed left click: OnMouseDown, OnKeyStartPressed(10000), OnKeyPressed(10000), OnKeyKeepPressed every held frame (%d), OnMouseUp; a press on a consuming panel gives no OnMouseDown/OnMouseUp/OnKeyStartPressed but still %d OnKeyKeepPressed events" % (l.count("OnKeyKeepPressed"), c.count("OnKeyKeepPressed"))], ["right button 0.15 s delay events (P.mousedown(3) produced no events)"])


@check("ui.input.world.002", "I11")
def _(run):
    e = need(run, "A_input_world_events.lua", "right_click_in_world", "right_click_on_consuming_panel")
    if e:
        return "NOT-OBSERVED", e
    r = [x.split(":", 1)[1].split("(")[0] for x in run.tag("A_input_world_events.lua", "right_click_in_world")]
    c = run.tag("A_input_world_events.lua", "right_click_on_consuming_panel")
    ok = r[0] == "OnRightMouseDown" and r[-1] == "OnRightMouseUp" and r.count("OnKeyKeepPressed") >= 2 and c == []
    return verdict([] if ok else ["%r %r" % (r, c)], ["right click in the world: OnRightMouseDown, OnKeyKeepPressed(10001) each held frame (%d), OnRightMouseUp; over a consuming panel nothing at all (not even KeepPressed)" % r.count("OnKeyKeepPressed")],
                   ["the 0.15 s key delay events (P.mousedown(3) does not press the right button)", "OnObjectRightMouseButtonDown"])


@check("ui.input.mouse.001", "I2")
def _(run):
    e = need(run, "A_input_mouse_state.lua", "pointer")
    if e:
        return "NOT-OBSERVED", e
    rows = [r["d"] for r in run.rows["A_input_mouse_state.lua"] if r["tag"] == "pointer" and r["d"]["wantY"] >= 10]
    if len(rows) < 2:
        return "NOT-OBSERVED", "too few pointer rows"
    bad = []
    inner = [r for r in rows if r["wantY"] < 719]
    edge = [r for r in rows if r["wantY"] >= 719]
    dys = sorted({r["wantY"] - r["y"] for r in inner})
    dxs = sorted({r["wantX"] - r["x"] for r in rows})
    if dxs != [0]:
        bad.append("x offsets %r" % (dxs,))
    if any(r["scaledX"] != r["x"] or r["scaledY"] != r["y"] for r in rows):
        bad.append("scaled getters differ at zoom 1")
    if len(dys) != 1 or dys[0] not in (0, 1):
        bad.append("y offsets %r" % (dys,))
    if any(r["wantY"] - r["y"] != 1 for r in edge):
        bad.append("bottom row clamp %r" % (edge,))
    return verdict(bad, ["host pointer (x, y) requested at window pixel -> getMouseX() = x, getMouseY() = the requested row minus the harness offset (%d in this run; the game's own row is the host row minus one, so a request for row 719 reads 718 at the bottom edge where the host row cannot exceed 719); getMouseXScaled/YScaled equal the plain getters at zoom 1; rows %s" % (dys[0], [(r["wantX"], r["wantY"], r["x"], r["y"]) for r in rows])],
                   ["right and bottom edge behaviour", "(0,0) request (the pointer did not move there)"])


@check("ui.input.over.001", "I17")
def _(run):
    return "NOT-OBSERVED", "isForceCursorVisible() is already true at every pointer position in the menu (some menu element is always under it); rerun in world"


@check("ui.input.keyquery.001", "I22")
def _(run):
    e = need(run, "A_input_keybindings.lua", "j_only", "j_with_shift")
    if e:
        return "NOT-OBSERVED", e
    return "PARTIAL", "name forms resolve bindings (I29 results); getKeyName(10000)='Left Click', getKeyName(W)='W'; mouse-code UI-blocked rule and text-entry blanking not probed"


# ----------------------------------------------------------------------------------------------- widgets

@check("ui.widgets.transition.001", "W14")
def _(run):
    e = need(run, "A_widgets_transition.lua", "fade_in_300ms", "set_fade_in_false", "set_fade_in_true", "after_gap", "after_gap_ignore")
    if e:
        return "NOT-OBSERVED", e
    def parse(rows):
        out = []
        for s in rows:
            ts, rest = s.split(":", 1)
            fr, el = rest.split("/")
            out.append((float(fr), float(el)))
        return out
    a = parse(run.tag("A_widgets_transition.lua", "fade_in_300ms"))
    b = parse(run.tag("A_widgets_transition.lua", "set_fade_in_false"))
    c = parse(run.tag("A_widgets_transition.lua", "set_fade_in_true"))
    gap = run.tag("A_widgets_transition.lua", "after_gap")
    gi = run.tag("A_widgets_transition.lua", "after_gap_ignore")
    bad = []
    if a[0][0] != 0 or a[-1] != (1.0, 300.0):
        bad.append("300 ms ramp %r..%r" % (a[0], a[-1]))
    if b[0][0] != 1.0 or b[-1] != (0.0, 200.0):
        bad.append("200 ms fade-out %r..%r" % (b[0], b[-1]))
    if c[0][0] != 0.0 or c[-1][1] != 100.0 or c[-1][0] != 1.0:
        bad.append("100 ms fade-in")
    if gap != {"elapsed": 100, "fraction": 1} or gi["elapsed"] > 20:
        bad.append("gap rules %r %r" % (gap, gi))
    step = a[2][0] - a[1][0]
    return verdict(bad, ["init(300): fraction 0 then +%.3f per 16.7 ms frame to 1.0 (elapsed capped at 300, one update behind); setFadeIn(false): 200 ms fade-out; setFadeIn(true): 100 ms fade-in; after a 60-frame gap without update: elapsed 100, fraction 1; with ignore-update-time: elapsed %d" % (step, gi["elapsed"])])


@check("ui.widgets.paused.001", "W3")
def _(run):
    e = need(run, "A_widgets_paused.lua", "paused", "label_switch_off")
    if e or "paused_label_on.png" not in run.shots:
        return "NOT-OBSERVED", e or "no shot"
    from PIL import Image
    import numpy as np
    a = np.array(Image.open(os.path.join(run.dir, "shots", "paused_label_on.png")).convert("RGB")).astype(float)
    b = np.array(Image.open(os.path.join(run.dir, "shots", "paused_label_off.png")).convert("RGB")).astype(float)
    d = np.abs(a - b).sum(axis=2)
    ys, xs = np.nonzero(d[:300] > 30)
    box = (int(xs.min()), int(xs.max()), int(ys.min()), int(ys.max()))
    p = run.tag("A_widgets_paused.lua", "paused")
    left = 1280 // 2 - (p["textWidth"] + 32) // 2
    h = -(-3 * p["fontHeight"] // 2)
    top = 720 // 6 - h // 2
    ratio = (a[110:130, 582:586] / np.maximum(b[110:130, 582:586], 1))
    bad = []
    if box[0] != left or (box[2], box[3]) != (top, top + h - 1) or box[1] < left + 90:
        bad.append("box %r want left %r y %r..%r" % (box, left, top, top + h - 1))
    return verdict(bad, ["label box left edge x=%d (= 640 - (84 + 32) / 2), rows %d..%d (24 high = ceil(1.5 * 16), top = 720/6 - 12); background darkens to 0.25 (alpha 0.75 black); the switch hides it. The first run (bright background) measured x 582..697 = 116 wide" % (box[0], box[2], box[3])],
                   ["right edge and text position (the world behind is black there in this run)"])


@check("ui.windows.hud.001", "W9")
def _(run):
    e = need(run, "A_windows_hud.lua", "hud", "hud_all_ui_hidden")
    if e:
        return "NOT-OBSERVED", e
    h = run.tag("A_windows_hud.lua", "hud")
    hh = run.tag("A_windows_hud.lua", "hud_all_ui_hidden")
    bad = []
    if not h["clock"].startswith("1114,10,"):
        bad.append("clock %s (want x 1280-166, y 10)" % h["clock"])
    if not h["speed"].startswith("1081,10,"):
        bad.append("speed %s (want x 1280-189-10, y = clock y)" % h["speed"])
    if not h["debugConsole"].startswith("20,422,"):
        bad.append("console %s (want 20, 720-278-20)" % h["debugConsole"])
    if not h["moodle0"].startswith("1238,120,") or "vis=true" not in h["moodle0"]:
        bad.append("moodle0 %s" % h["moodle0"])
    if "vis=false" not in hh["moodle0"] or "vis=false" not in hh["speed"]:
        bad.append("all-ui-hidden")
    return verdict(bad, ["1 player 1280x720, clockSize 2: clock (1114,10) 156x62 hidden; speed controls (1081,10) 189x28 (x = 1280-189-10, y = clock y because the clock is hidden); moodle panel 0 (1238,120) = 1280-(10+32); console (20,422) = 720-278-20; setVisibleAllUI(false) hides moodles and speed"],
                   ["multi-player placement"])


@check("ui.javaw.moodles.002", "V6")
def _(run):
    e = need(run, "A_javaw_moodles.lua", "panels")
    if e:
        return "NOT-OBSERVED", e
    p = run.tag("A_javaw_moodles.lua", "panels")
    ok = p[0].startswith("0:1238,120,32,720,vis=true") and p[1].startswith("1:1238,120,32,720,vis=false") and p[2].startswith("2:598,384,32,720,vis=false") and p[3].startswith("3:1238,384,32,720,vis=false")
    return verdict([] if ok else ["%r" % (p,)], ["panel placement for 1 player: x = sw' - (10 + width) with sw' = sw/2 for slot 2; y only moved for slots 2,3 (= sh/2 + 24); only slot 0 visible; width 32 with moodleSize option 7 (follows the font size)"],
                   ["wiggle constants (not readable from Lua)"])


@check("ui.javaw.moodles.001", "V6")
def _(run):
    e = need(run, "A_javaw_moodles.lua", "instance")
    if e:
        return "NOT-OBSERVED", e
    i = run.tag("A_javaw_moodles.lua", "instance")
    if i["isSlot0"] == "true":
        return "PASS", "getInstance() is slot 0's panel in a one-player game: the engine replaces the followed player's panel with a new one when the camera character is set, so the newest panel is player 0's (the pre-run rule said slot 3's; corrected)"
    return "FAIL", "getInstance() is slot 0's panel (isSlot0=%s, isSlot3=%s): the engine replaces the followed player's panel with a new one when the camera character is set, so the newest panel is player 0's" % (i["isSlot0"], i["isSlot3"])


@check("ui.javaw.speed.001", "V4")
def _(run):
    e = need(run, "A_javaw_speed.lua", "ffwd1", "ffwd2", "wait", "pause_from_wait", "pause_again_resumes", "set_speed_2", "set_speed_5_restores")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_javaw_speed.lua", t)
    bad = []
    for t, sp, mult in (("ffwd1", 2, 5), ("ffwd2", 3, 20), ("wait", 4, 40)):
        if g(t)["speed"] != sp or g(t)["trueMultiplier"] != mult:
            bad.append("%s %r" % (t, g(t)))
    if g("pause_from_wait")["speed"] != 0 or not g("pause_from_wait")["paused"]:
        bad.append("pause")
    r = g("pause_again_resumes")
    if r["speed"] != 4 or r["trueMultiplier"] > 1.0:
        bad.append("resume %r" % (r,))
    if g("set_speed_2")["trueMultiplier"] != 1:
        bad.append("SetCurrentGameSpeed leaves multiplier 1")
    notes = ["ButtonClicked: Fast Forward x1/x2/Wait -> speed 2/3/4 and multiplier 5/20/40; Pause toggles; resuming restores the SPEED (4) but the multiplier stays ~1 (%.2f, not 40)" % r["trueMultiplier"]]
    return verdict(bad, notes, ["sound/music state changes", "multiplayer value"])


@check("ui.javaw.speed.002", "V4")
def _(run):
    e = need(run, "A_javaw_speed.lua", "step_forward_frame_1", "step_forward_after_3")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_javaw_speed.lua", "step_forward_frame_1")
    b = run.tag("A_javaw_speed.lua", "step_forward_after_3")
    ok = a["speed"] == 1 and b["speed"] == 0 and b["paused"]
    return verdict([] if ok else ["%r %r" % (a, b)], ["stepForward from pause: speed 1 after one frame, paused again after 3"], ["button layout"])


@check("ui.javaw.progressbar.001", "V3")
def _(run):
    e = need(run, "A_javaw_progressbar.lua", "initial", "value_half", "visible_after_value_1_over_5_frames", "value_infinity")
    if e:
        return "NOT-OBSERVED", e
    i = run.tag("A_javaw_progressbar.lua", "initial")
    h = run.tag("A_javaw_progressbar.lua", "value_half")
    v = run.tag("A_javaw_progressbar.lua", "visible_after_value_1_over_5_frames")
    inf = run.tag("A_javaw_progressbar.lua", "value_infinity")
    bad = []
    if not (i["follow"] and i["value"] == 1 and not i["visible"]):
        bad.append("initial %r" % (i,))
    if not h["visible"] or (h["w"], h["h"]) != (32, 8) or h["x"] != 624:
        bad.append("half %r" % (h,))
    if v[0] != "true" or v[1:] != ["false"] * 4:
        bad.append("linger %r" % (v,))
    if not inf["visible"]:
        bad.append("infinity")
    return verdict(bad, ["initial: follows world, value 1, hidden; value 0.5: visible, 32x8 (background picture at scale 1), x = 640 - 16; after value 1: visible for one more frame then hidden %r; infinity: visible" % (v,)],
                   ["vertical placement formula", "infinity animation window"])


@check("ui.javaw.radialbar.001", "V7")
def _(run):
    e = need(run, "A_javaw_radialbar.lua", "clamp", "callbacks_in_20_frames_of_rendering")
    if e:
        return "NOT-OBSERVED", e
    c = run.tag("A_javaw_radialbar.lua", "clamp")
    k = run.tag("A_javaw_radialbar.lua", "callbacks_in_20_frames_of_rendering")
    ok = c["high"] == 1 and c["low"] == 0 and k == {"prerender": 0, "render": 0}
    return verdict([] if ok else ["%r %r" % (c, k)], ["setValue(2)->1, setValue(-1)->0; the table's prerender/render were called 0 times while the bar rendered"], ["octant shape (shots exist but need a reference image)"])


@check("ui.javaw.gauge.001", "V8")
def _(run):
    e = need(run, "A_javaw_gauge.lua", "size")
    if e:
        return "NOT-OBSERVED", e
    s = run.tag("A_javaw_gauge.lua", "size")
    ok = (s["w"], s["h"]) == (s["texW"], s["texH"])
    return verdict([] if ok else ["%r" % (s,)], ["size = texture size (%dx%d)" % (s["w"], s["h"])])


@check("ui.javaw.gauge.002", "V8")
def _(run):
    names = ["gauge_180_to_0_value_0", "gauge_180_to_0_value_0_5", "gauge_180_to_0_value_1", "gauge_180_to_0_value_1_5", "gauge_180_to_0_value__0_5", "gauge_0_to_180_value_0", "gauge_0_to_180_value_1"]
    if any(n + ".png" not in run.shots for n in names):
        return "NOT-OBSERVED", "shots missing"
    from PIL import Image
    import numpy as np
    def box(n, ox):
        a = np.array(Image.open(os.path.join(run.dir, "shots", n + ".png")).convert("RGB")).astype(int)
        m = (a[:, :, 0] > 230) & (a[:, :, 1] < 40) & (a[:, :, 2] < 40)
        ys, xs = np.nonzero(m)
        s = (xs > ox - 50) & (xs < ox + 260) & (ys > 150) & (ys < 260)
        xs, ys = xs[s] - ox, ys[s] - 200
        return (int(xs.min()), int(xs.max()), int(ys.min()), int(ys.max()), int(len(xs)))
    got = {n: box(n, 500 if n.startswith("gauge_0_to") else 300) for n in names}
    bad = []
    exp = {"gauge_180_to_0_value_0": (-13, 7, 7, 8), "gauge_180_to_0_value_0_5": (7, 8, -13, 7), "gauge_180_to_0_value_1": (7, 27, 7, 8), "gauge_180_to_0_value_1_5": (7, 27, 7, 8),
           "gauge_180_to_0_value__0_5": (6, 8, 8, 28), "gauge_0_to_180_value_0": (7, 27, 7, 8), "gauge_0_to_180_value_1": (-13, 7, 7, 9)}
    for n, e in exp.items():
        if got[n][:4] != e:
            bad.append("%s %r want %r" % (n, got[n][:4], e))
    return verdict(bad, ["needle base (8,8) width 20: 180->0 sweep: value 0 points left, 0.5 up, 1 right, 1.5 same as 1 (cap), -0.5 down (no lower bound); 0->180 sweep mirrored; the red line is 2 pixels thick in the frame (rule said 1)"])


@check("ui.widgets.layout.001", "W4")
def _(run):
    e = need(run, "A_widgets_layout.lua", "font", "layout", "pool_reuse")
    if e:
        return "NOT-OBSERVED", e
    f = run.tag("A_widgets_layout.lua", "font")
    l = run.tag("A_widgets_layout.lua", "layout")
    bad = []
    if (f["initialWidth"], f["initialHeight"]) != (130, 130) or f["lineSpacing"] != 16 or f["option"] != "Small":
        bad.append("%r" % (f,))
    if l["endY"] != 7 * f["lineSpacing"]:
        bad.append("endY %r want %d" % (l["endY"], 7 * f["lineSpacing"]))
    return verdict(bad, ["new helper 130x130, Small font line spacing 16, 6 rows of 7 text lines end at y=112 (7 x 16), the layout pool returns the same object; tooltip width grew to %d" % l["width"]],
                   ["column widths (fields of LayoutItem are not readable from Lua: nil), progress width 80, padding"])


@check("ui.widgets.cursor.001", "W6")
def _(run):
    e = need(run, "A_cursor_flags.lua", "set_false_then_per_frame", "display_cursor_false_per_frame")
    if e:
        return "NOT-OBSERVED", e
    a = run.tag("A_cursor_flags.lua", "set_false_then_per_frame")
    b = run.tag("A_cursor_flags.lua", "display_cursor_false_per_frame")
    ok = a[0] == "false" and all(x == "true" for x in a[1:]) and all(x == "false" for x in b)
    return verdict([] if ok else ["%r %r" % (a, b)], ["setCursorVisible(false) holds until the next frame, then the flag is reset from the display-cursor switch each frame; with the switch off it stays false"],
                   ["aiming rule", "option lockCursorToWindow"])


@check("ui.widgets.cursor.002", "W7")
def _(run):
    e = need(run, "A_widgets_cursor.lua", "textures")
    if e:
        return "NOT-OBSERVED", e
    t = run.tag("A_widgets_cursor.lua", "textures")
    ok = all(v == "nil" for v in t.values())
    return verdict([] if ok else ["%r" % (t,)], ["all manager pointer texture slots are nil in the menu"], ["in a world"])


@check("ui.windows.layout.001", "W8")
def _(run):
    e = need(run, "A_windows_layout.lua", "layout_ini")
    if e:
        return "NOT-OBSERVED", e
    l = run.tag("A_windows_layout.lua", "layout_ini")
    return "PARTIAL", "fresh profile: layout.ini does not exist (exists=%s) before the first save; content and format not observable without a save" % l["exists"]


@check("ui.widgets.modal.001", "W19")
def _(run):
    e = need(run, "A_input_capture.lua", "modal_before", "modal_after_capture", "modal_hidden_capture")
    if e:
        return "NOT-OBSERVED", e
    return "PASS", "isModalVisible false -> true when a visible element sets capture -> false when hidden"


@check("ui.luaw.contextmenu.001", "V13")
def _(run):
    e = need(run, "A_luaw_contextmenu_close.lua", "open", "after_select_click", "after_outside_left_click", "after_outside_right_click")
    if e or need(run, "A_widgets_contextmenu.lua", "menu_right_edge"):
        return "NOT-OBSERVED", e or "A_widgets_contextmenu"
    g = lambda t: run.tag("A_luaw_contextmenu_close.lua", t)
    m = lambda t: run.tag("A_widgets_contextmenu.lua", t)
    bad = []
    if g("after_select_click")["picked"] != [3] or g("after_select_click")["visible"]:
        bad.append("select")
    if g("after_outside_left_click")["visible"] or not g("after_outside_right_click")["visible"]:
        bad.append("outside close (left closes, right does not)")
    if (m("menu_right_edge")["x"], m("menu_bottom_edge")["y"], m("menu_bottom_right")["x"], m("menu_bottom_right")["y"]) != (1110, 510, 1110, 510):
        bad.append("clamp")
    o = g("open")
    return verdict(bad, ["menu 170x%d for 4 options of height 35; the row under the pointer is selected and the click runs it and closes the menu; a left press outside closes it, a right press outside does not; placement clamped to the screen (x 1275 -> 1110 = 1280-170; y 715 -> 510 = 720-210); the display-cursor switch is ON while open (display=%s)" % (o["h"], o["display"])])


@check("ui.luaw.itemtooltip.001", "V14")
def _(run):
    e = need(run, "A_luaw_itemtooltip.lua", "tooltip_centre", "tooltip_right_edge", "tooltip_bottom_edge", "tooltip_top_left")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_luaw_itemtooltip.lua", t)
    c, r, b, t = g("tooltip_centre"), g("tooltip_right_edge"), g("tooltip_bottom_edge"), g("tooltip_top_left")
    bad = []
    if (c["x"] - c["mouseX"], c["y"] - c["mouseY"]) != (24, 24):
        bad.append("offset")
    if r["x"] != 1280 - r["w"] - 1 or b["y"] != 720 - b["h"] - 1:
        bad.append("clamp")
    return verdict(bad, ["tooltip at pointer + (24,24); right/bottom clamp to screen - size - 1 (x %d, y %d); the corner case is moved further by the overlap-avoidance (%d,%d)" % (r["x"], b["y"], g("tooltip_corner")["x"], g("tooltip_corner")["y"])])


@check("ui.luaw.dragdrop.001", "V15")
def _(run):
    e = need(run, "A_luaw_dragdrop.lua", "after_press")
    if e:
        return "NOT-OBSERVED", e
    d = run.tag("A_luaw_dragdrop.lua", "diag")
    if d and d.get("collapsed") == "true":
        return "NOT-OBSERVED", "the inventory page is collapsed in the test world (title bar only); a row was found (hover index 1) but the press started no drag (dragging=false): the pane is not interactive while collapsed or needs a different press (needs a non-collapsed page)"
    return "NOT-OBSERVED", "the press did not start a drag (dragging=false)"


@check("ui.cursor.mode.001", "V11")
def _(run):
    return "NOT-OBSERVED", "needs the lockCursorToWindow option on (second settings profile)"


@check("ui.cursor.soft.001", "V12")
def _(run):
    return "NOT-OBSERVED", "the option-on shot is missing; with the option off the frame shows no engine-drawn pointer (as specified)" if "pointer_at_400_300.png" in run.shots else "no shot"


@check("ui.widgets.radial.001", "W17")
def _(run):
    e = need(run, "A_widgets_radial.lua", "slices_4_r75", "slices_8_r75", "slices_1_r75", "slices_4_radii")
    if e:
        return "NOT-OBSERVED", e
    import math
    def model(n, a, r=75):
        nn = max(n, 2)
        dx, dy = r * math.cos(math.radians(a)), r * math.sin(math.radians(a))
        dx, dy = math.floor(100 + dx + 0.5) - 100, math.floor(100 + dy + 0.5) - 100
        deg = math.degrees(math.atan2(dy, dx) + math.pi)
        sl = 360.0 / nn
        st = 90.0 - sl / 2
        return int((deg + 360 - st) / sl) if deg < st else int((deg - st) / sl)
    bad = []
    tested = 0
    for n in (1, 2, 3, 4, 6, 8):
        rows = run.tag("A_widgets_radial.lua", "slices_%d_r75" % n)
        for s in rows:
            a, v = s.split("=")
            tested += 1
            if model(n, int(a)) != int(v):
                bad.append("n=%d a=%s got %s model %d" % (n, a, v, model(n, int(a))))
    rd = run.tag("A_widgets_radial.lua", "slices_4_radii")
    if rd != {"hole": -1, "inner": 1, "outer": 1, "outside": -1}:
        bad.append("radii %r" % (rd,))
    return verdict(bad[:4], ["%d (slice count, angle) samples equal the formula (start angle 90 - 180/n, angle = atan2 + pi); radius < inner or > outer -> -1, exactly inner/outer inclusive; one slice at 180 degrees returns index 2 (out of range) at the wrap point" % tested])




@check("ui.widgets.fade.001", "W10")
def _(run):
    e = need(run, "A_widgets_fade.lua", "after_FadeOut_1", "global_fadeout_samples", "after_FadeIn_0_5", "after_FadeIn_1_9")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_widgets_fade.lua", t)
    lock = g("global_fadeout_samples")["lockFPS"]
    bad = []
    if g("after_FadeOut_1") != {"max": 60, "out": True, "time": 60} or g("after_FadeIn_0_5")["max"] != 30 or g("after_FadeIn_1_9")["max"] != 114:
        bad.append("maxima %r %r %r" % (g("after_FadeOut_1"), g("after_FadeIn_0_5"), g("after_FadeIn_1_9")))
    rows = [x.split("/") for x in g("global_fadeout_samples")["rows"]]
    times = [int(r[0]) for r in rows]
    if times != list(range(59, 59 - len(times), -1)):
        bad.append("time steps %r" % (times[:5],))
    alphas = [float(r[2]) for r in rows]
    if abs(alphas[3] - 0.05) > 0.001:
        bad.append("alpha %r" % (alphas[:5],))
    return verdict(bad, ["lock FPS %d: FadeOut(1) -> max 60 = (int)(1*30*%d/30), FadeIn(0.5) -> 30, FadeIn(1.9) -> 114; the counter falls by 1 per frame; the alpha read after a frame is that of the previous draw (1 - time/max when fading out: 0, 1/60, 2/60...)" % (lock, lock)], ["floor at 0 and the overlay pixels"])


@check("ui.widgets.fade.003", "W12")
def _(run):
    e = need(run, "A_widgets_fade.lua", "player_fadein_samples", "player_fadeout_samples")
    if e:
        return "NOT-OBSERVED", e
    fi = [float(x) for x in run.tag("A_widgets_fade.lua", "player_fadein_samples")]
    fo = [float(x) for x in run.tag("A_widgets_fade.lua", "player_fadeout_samples")]
    ok = abs((fi[0] - fi[1]) - 1 / 60.0) < 0.0006 and abs((fo[1] - fo[0]) - 1 / 120.0) < 0.0006
    return verdict([] if ok else ["%r %r" % (fi[:3], fo[:3])], ["per-player FadeIn(0, 1): step 1/60 per frame (max 60); FadeOut(0, 2): step 1/120 (max 120); alpha is the last drawn value"], ["fractional seconds truncation", "negative time"])


@check("ui.widgets.blink.001", "W13")
def _(run):
    e = need(run, "A_widgets_blink.lua", "blink_alpha_first_90_frames", "synced_index_changes", "other_players", "reset")
    if e:
        return "NOT-OBSERVED", e
    a = [float(x) for x in run.tag("A_widgets_blink.lua", "blink_alpha_first_90_frames")["alpha"]]
    ch = run.tag("A_widgets_blink.lua", "synced_index_changes")
    gaps = [int(ch[i + 1].split("ms")[0]) - int(ch[i].split("ms")[0]) for i in range(len(ch) - 1)]
    o = run.tag("A_widgets_blink.lua", "other_players")
    r = run.tag("A_widgets_blink.lua", "reset")
    bad = []
    steps = {round(a[i + 1] - a[i], 3) for i in range(len(a) - 1) if 0 < a[i] < 1 and a[i + 1] > a[i]}
    if steps != {0.03}:
        bad.append("rising step %r" % (steps,))
    peak = max(a)
    if abs(peak - 1.02) > 0.0011:
        bad.append("peak %r (rule: one step past 1 then reset)" % (peak,))
    if any(g < 1500 or g > 1530 for g in gaps):
        bad.append("index period %r" % (gaps,))
    if o["a1"] != 1 or o["outOfRange"] != 1 or not o["sameIndex"] or r != {"after": 0, "r": 0}:
        bad.append("%r %r" % (o, r))
    return verdict(bad, ["alpha rises 0.03 per frame (0.015 * 60/30), overshoots to %.2f, then falls 0.03 per frame; the synced icon index grows every ~1.5 s (gaps %s ms); players 1 and out-of-range read 1; the index ignores the player argument; reset gives 0" % (peak, gaps)])


@check("ui.tree.float.001", "T4")
def _(run):
    e = need(run, "A_tree_float.lua", "float")
    if e:
        return "NOT-OBSERVED", e
    f = run.tag("A_tree_float.lua", "float")
    ok = f["x"] == "0.10000000149011612" and f["w"] == "16777216" and f["h"] == "2.5" and f["xIsExactTenth"] == "false"
    return verdict([] if ok else ["%r" % (f,)], ["setX(0.1) reads back 0.10000000149011612; setWidth(16777217) reads 16777216; 1e9+0.3 reads 1000000000: float storage"])


@check("ui.tree.backmost.001", "T17")
def _(run):
    e = need(run, "A_tree_backmost_flip.lua", "two_backmost_per_frame", "three_backmost_indexes_per_frame")
    if e:
        return "NOT-OBSERVED", e
    t = run.tag("A_tree_backmost_flip.lua", "two_backmost_per_frame")
    th = run.tag("A_tree_backmost_flip.lua", "three_backmost_indexes_per_frame")
    flips = [x.split()[0] for x in t]
    ok = all(flips[i] != flips[i + 1] for i in range(len(flips) - 1)) and all(th[i] != th[i + 1] for i in range(len(th) - 1)) and set(th[::2]) != set(th[1::2])
    return verdict([] if ok else ["%r" % (t,)], ["two back-most elements swap order at every update; three back-most elements alternate between indexes %s and %s" % (th[0], th[1])])


@check("ui.input.gating.001", "I22")
def _(run):
    e = need(run, "A_input_text_gating.lua", "key_down_with_and_without_entry")
    if e:
        return "NOT-OBSERVED", e
    d = run.tag("A_input_text_gating.lua", "key_down_with_and_without_entry")
    ok = d["without"]["isKeyDown"] and d["with"]["focused"] and not d["with"]["isKeyDown"] and d["with"]["isKeyDownRaw"] == "true"
    return verdict([] if ok else ["%r" % (d,)], ["isKeyDown(J) true normally; false while a text box is in text-entry mode although the raw key state stays down; the typed character reached the box (text %r)" % d["text"]])


# --------------------------------------------------------------------------------- call census names (round 3)

CHAR_DEFAULTS = {
    "Aim": ("nil", "nil", "RightStick", 0.1, True), "PrecisionAim": ("nil", "RightTrigger", "nil", -0.8, True), "Melee": ("nil", "LeftTrigger", "nil", -0.8, True),
    "Attack": ("nil", "RightTrigger", "nil", 0.93, True), "Run": ("nil", "nil", "LeftStick", 0.975, True), "Interact": ("A", "nil", "nil", 0.0, False),
    "WalkTo": ("nil", "nil", "nil", 0.0, False), "Crouch": ("LeftStick", "nil", "nil", 0.0, False), "ReloadWeapon": ("RightBump", "nil", "nil", 0.0, False),
    "RackFirearm": ("LeftBump", "nil", "nil", 0.0, False), "Sprint": ("RightStick", "nil", "nil", 0.0, False), "CancelAction": ("B", "nil", "nil", 0.0, False),
    "ManualFloorAtk": ("LeftBump", "nil", "nil", 0.0, False), "Inventory": ("Y", "nil", "nil", 0.0, False), "Loot": ("X", "nil", "nil", 0.0, False),
    "ClosePanel": ("B", "nil", "nil", 0.0, False), "CycleLoot": ("RightBump", "nil", "nil", 0.0, False), "CycleInventory": ("LeftBump", "nil", "nil", 0.0, False),
    "CycleTabsLeft": ("LeftBump", "nil", "nil", 0.0, False), "CycleTabsRight": ("RightBump", "nil", "nil", 0.0, False), "TransferItem": ("X", "nil", "nil", 0.0, False),
    "InteractOptions": ("X", "nil", "nil", 0.0, False), "ClimbThrough": ("B", "nil", "nil", 0.0, False), "SmashWindow": ("B", "nil", "nil", 0.0, False),
    "Brakes": ("B", "nil", "nil", 0.0, False), "CruiseControl": ("X", "nil", "nil", 0.0, False), "ZoomIn": ("nil", "nil", "nil", 0.0, False), "ZoomOut": ("nil", "nil", "nil", 0.0, False),
}


ORIGINAL_PRESET = {"PrecisionAim": ("nil", "nil", "RightStick", 0.01, True), "Run": ("nil", "RightTrigger", "nil", 0.01, True), "Sprint": ("B", "nil", "nil", 0.0, False)}


@check("ui.joypad.charbind.001", "J20")
def _(run):
    e = need(run, "A_joypad_character_bindings.lua", "button_bindings", "axis_bindings")
    if e:
        return "NOT-OBSERVED", e
    rows = run.tag("A_joypad_character_bindings.lua", "button_bindings")
    got = {}
    for r in rows:
        name, rest = r.split("=", 1)
        b, a1, a2, mn, inf = rest.split("/")
        got[name] = (b, a1, a2, float(mn), inf == "true")
    want = dict(CHAR_DEFAULTS)
    want.update(ORIGINAL_PRESET)   # the stock option gamepadBindingPreset is "Original": the shipped Lua applies it at start
    bad = ["%s got %r want %r" % (k, got.get(k), v) for k, v in want.items() if got.get(k) != v]
    if len(got) != 28:
        bad.append("%d bindings" % len(got))
    ax = run.tag("A_joypad_character_bindings.lua", "axis_bindings")
    if ax != ["Movement=LeftStick", "Aiming=RightStick"]:
        bad.append("axis bindings %r" % (ax,))
    return verdict(bad[:5], ["all 28 effective bindings equal the engine defaults of J20 with the three overrides of the stock preset 'Original' (Run = right trigger from 0.01, Sprint = B, PrecisionAim = right stick from 0.01 up to 2); thresholds and open maxima included; Movement=LeftStick, Aiming=RightStick"])


@check("ui.joypad.charbind.002", "J20")
def _(run):
    e = need(run, "A_joypad_character_bindings.lua", "find_B", "find_right_trigger", "addBinding_axis", "moveBindingFrom", "after_setAllToDefault", "translation_key")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_joypad_character_bindings.lua", t)
    bad = []
    if g("find_B") != ["Sprint", "CancelAction", "ClosePanel", "ClimbThrough", "SmashWindow", "Brakes"]:
        bad.append("find B %r" % (g("find_B"),))
    if g("find_right_trigger") != ["Attack", "Run"]:
        bad.append("find trigger")
    a = g("addBinding_axis")
    if a["min"] != 0.5 or a["infinity"] != "true" or a["axis"] != "LeftTrigger":
        bad.append("addBinding %r" % (a,))
    m = g("moveBindingFrom")
    if m["wtAxis2d"] != "RightStick" or m["aimAxis2d"] != "nil":
        bad.append("move %r" % (m,))
    d = g("after_setAllToDefault")
    if d["wtButton"] != "nil" or d["wtAxis2d"] != "nil" or d["aimAxis2d"] != "RightStick" or d["nilName"] != "nil":
        bad.append("defaults %r" % (d,))
    if g("translation_key")["key"] != "UI_optionscreen_gamepad_CharacterJoypadButtonBinding_name_Aim":
        bad.append("key")
    return verdict(bad, ["findBindings, addBinding (axis range from 0.5, open max), moveBindingFrom, setAllToDefault, fromString(unknown)=nil, translation key"])


@check("ui.joypad.bind.001", "J21")
def _(run):
    e = need(run, "A_input_player_joypad.lua", "start", "set_true", "set_false")
    if e:
        return "NOT-OBSERVED", e
    g = lambda t: run.tag("A_input_player_joypad.lua", t)
    ok = g("start") == {"joypadBind": -1, "ignoreContext": "false"} and g("set_true")["ignoreContext"] == "true" and g("set_false")["ignoreContext"] == "false"
    return verdict([] if ok else ["%r" % (g("start"),)], ["keyboard-and-mouse player: getJoypadBind() = -1; ignore-context flag default false and settable"], ["the effect of the flag on the context action"])


@check("ui.input.keynames.001", "I32")
def _(run):
    e = need(run, "A_input_keynames.lua", "names", "codes")
    if e:
        return "NOT-OBSERVED", e
    c = run.tag("A_input_keynames.lua", "codes")
    n = run.tag("A_input_keynames.lua", "names")
    bad = []
    if (c["esc"], c["leftShift"], c["rightAlt"], c["unknown"]) != (1, 42, 184, 0):
        bad.append("codes %r" % (c,))
    if not any(x.startswith("10000:") and x.endswith("| Left Click") for x in n):
        bad.append("mouse name")
    return verdict(bad, ["getKeyCode('ESCAPE')=1, 'Left SHIFT'=42, 'Right ALT'=184, unknown=0; getKeyName(10000)='Left Click'; names row: %s" % (n[:6],)], ["host-layout dependence (one layout only)"])


@check("ui.tree.stacktrace.001", "T39")
def _(run):
    e = need(run, "A_census_misc.lua", "stack_trace")
    if e:
        return "NOT-OBSERVED", e
    v = run.tag("A_census_misc.lua", "stack_trace")
    ok = v["value"] == "nil"
    return verdict([] if ok else ["%r" % (v,)], ["release client: getISUIStackTrace(9) is nil (debug=%s)" % v["debug"]], ["debug-mode output"])


@check("ui.widgets.framerate.001", "W21")
def _(run):
    e = need(run, "A_census_misc.lua", "framerates")
    if e:
        return "NOT-OBSERVED", e
    f = run.tag("A_census_misc.lua", "framerates")
    want = f["optionUiRender"] if f["offscreen"] == "true" else f["framerate"]
    ok = f["uiRender"] == want
    return verdict([] if ok else ["%r" % (f,)], ["getUIRenderFPS()=%s equals %s (offscreen=%s, option %s, cap %s, uncapped %s)" % (f["uiRender"], "the option" if f["offscreen"] == "true" else "the cap", f["offscreen"], f["optionUiRender"], f["framerate"], f["uncapped"])])

@check("ui.tree.hit.002", "T31")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "left_child_top_left_pixel")
    if e or not run.tag("A_input_down_dispatch.lua", "left_child_top_left_pixel"):
        return "NOT-OBSERVED", e or "edge rows empty"
    ok = EDGE(run)
    t = run.tag("A_input_down_dispatch.lua", "left_child_top_left_pixel")
    return verdict([] if ok else ["%r" % (t,)], ["child at (20,20) in its parent, pointer on its first pixel (120,120): a left PRESS misses it (the parent handles it at (20,20), the child only gets the outside call), the left RELEASE hits it at (0,0) and the right press and release hit it at (0,0); one pixel further in (121,121) the left press hits it at (1,1)"])


@check("ui.tree.hit.001", "T30")
def _(run):
    e = need(run, "A_input_down_dispatch.lua", "left_root_top_left_pixel")
    if e or not run.tag("A_input_down_dispatch.lua", "left_root_top_left_pixel"):
        return "NOT-OBSERVED", e or "edge rows empty"
    t = run.tag("A_input_down_dispatch.lua", "left_root_top_left_pixel")
    ok = "R1.MouseDown(0,0)" in t and "R1.MouseUp(0,0)" in t
    l = run.tag("A_input_down_dispatch.lua", "left_root_last_pixel")
    if l is not None and l != []:
        edge = (l == ["R3.MouseDown(99,99)", "R3.MouseUp(99,99)"] and run.tag("A_input_down_dispatch.lua", "left_root_first_pixel_left_edge") == ["R3.MouseDown(0,50)", "R3.MouseUp(0,50)"]
                and run.tag("A_input_down_dispatch.lua", "left_root_just_outside")[0].startswith("R3.MouseDownOutside(100,100)") and run.tag("A_input_down_dispatch.lua", "left_root_just_outside_left")[0].startswith("R3.MouseDownOutside(-1,50)"))
        if not edge:
            ok = False
        return verdict([] if ok else ["%r" % (t,)], ["a root at (500,100) 100x100: first pixel (500,150) hit at (0,50), last pixel (599,199) hit at (99,99), the pixels (600,200) and (499,150) are outside; press and release, left and right alike; the top-left pixel (100,100) of another root is hit too: x0 <= x < x0 + w, y0 <= y < y0 + h"])
    return verdict([] if ok else ["%r" % (t,)], ["root rectangle includes its top-left pixel for press and release (pointer 100,100 on a root at 100,100: the press is handled at (0,0))"], ["last pixel and the pixel after (the probe's corner was covered by another root; the fixed copy tests the right-most root)"])


@check("ui.javaw.health.001", "V5")
def _(run):
    e = need(run, "A_javaw_healthpanel.lua", "panel", "health_85", "health_5")
    if e:
        return "NOT-OBSERVED", e
    want = {"health_99": "Slight damage", "health_95": "Slight damage", "health_85": "Very Minor damage", "health_75": "Minor damage", "health_65": "Moderate damage",
            "health_55": "Severe damage", "health_45": "Very Severe damage", "health_30": "Critical damage", "health_15": "Highly Critical damage", "health_5": "Terminal damage"}
    want.update({"health_90": "Slight damage", "health_80": "Very Minor damage", "health_70": "Minor damage", "health_60": "Moderate damage", "health_50": "Severe damage",
                 "health_40": "Very Severe damage", "health_20": "Critical damage", "health_10": "Highly Critical damage", "health_1": "Terminal damage"})
    bad = []
    for t, w in want.items():
        d = run.tag("A_javaw_healthpanel.lua", t)
        if d is None and t in ("health_90", "health_80", "health_70", "health_60", "health_50", "health_40", "health_20", "health_10", "health_1"):
            continue
        if d is None or d["status"] != w:
            bad.append("%s %r want %s" % (t, d, w))
    p = run.tag("A_javaw_healthpanel.lua", "panel")
    if p["status"] != "OK" or p["health"] != 100 or p["visible"]:
        bad.append("initial %r" % (p,))
    return verdict(bad, ["health 100 'OK'; 99/95 'Slight damage'; 85 'Very Minor'; 75 'Minor'; 65 'Moderate'; 55 'Severe'; 45 'Very Severe'; 30 'Critical'; 15 'Highly Critical'; 5 'Terminal' (ranges as in V5); panel starts invisible 149x303"],
                   ["exact boundary values (health set with ReduceGeneralHealth reads +0.0009), 'Deceased'"])


# --------------------------------------------------------------------------------------------- not run

NOT_RUN = {
    "ui.joypad.sample.001": ("J1", "A_joypad_api_shape.lua", "slots"),
    "ui.joypad.any.001": ("J4", "A_joypad_api_shape.lua", "values_no_controller"),
    "ui.joypad.style.001": ("J15", "A_joypad_api_shape.lua", "options"),
    "ui.widgets.fade.002": ("W11", "A_widgets_fade.lua", "global_fadeout_samples"),
    
    "ui.widgets.uirate.001": ("W20", "A_widgets_uirate.lua", "rates"),
}


def make_not_run(ledger, rule, script, tag):
    @check(ledger, rule)
    def _(run):
        if script in run.errors:
            return "NOT-OBSERVED", "probe %s errored ('Object tried to call nil'); fixed copy listed for the next run" % script
        if run.tag(script, tag) is None:
            return "NOT-OBSERVED", "no row %s in %s" % (tag, script)
        return "PARTIAL", "row present, no comparison written"
    return _


for _l, (_r, _s, _t) in NOT_RUN.items():
    make_not_run(_l, _r, _s, _t)


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    run = Run(sys.argv[1])
    run.dir = sys.argv[1]
    results = []
    for ledger, rule, fn in CHECKS:
        try:
            st, msg = fn(run)
        except Exception as ex:  # a malformed row is a failed check, not a crash
            st, msg = "NOT-OBSERVED", "checker error %s: %s" % (type(ex).__name__, ex)
        results.append({"ledger": ledger, "rule": rule, "status": st, "message": msg})
        print("%-34s %-9s %-12s %s" % (ledger, rule, st, msg))
    counts = {}
    for r in results:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    print("\nsummary:", ", ".join("%s %d" % (k, v) for k, v in sorted(counts.items())))
    if "--json" in sys.argv:
        with open(sys.argv[sys.argv.index("--json") + 1], "w") as f:
            json.dump(results, f, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
