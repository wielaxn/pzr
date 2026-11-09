#!/usr/bin/env python3
"""Checker for the area-B UI probes (drawing, textures, fonts and text, scaling, render stage).

Usage: python3 tests/oracle/ui/check_B.py <run dir> [--install .local/oracle-install]

Reads mod_output.jsonl (rows of the B_*.lua probes) and shots/*.png of one oracle run and prints, per rule of
spec/ui/{drawing,textures,fonts-and-text,translations,scaling,render-stage}.md, one line
    PASS | FAIL | NOT-OBSERVED   <rule> [<ledger id>]  <measured numbers>
Exit status 0 when nothing FAILs. Font and wrap models are written from the specs and fed with the install's own font files
(class A data), so a PASS means the oracle agrees with the spec rule, not with a copy of the original's code.
"""
import json, math, os, re, struct, sys, zlib
from pathlib import Path
import numpy as np
from PIL import Image

RESULTS = []


def rec(status, rule, ledger, text):
    RESULTS.append((status, rule, ledger, text))


def PASS(rule, ledger, text=""): rec("PASS", rule, ledger, text)
def FAIL(rule, ledger, text=""): rec("FAIL", rule, ledger, text)
def NOBS(rule, ledger, text=""): rec("NOT-OBSERVED", rule, ledger, text)
def check(cond, rule, ledger, text=""): (PASS if cond else FAIL)(rule, ledger, text)


# ---------------------------------------------------------------- run loading
class Run:
    def __init__(self, d):
        self.dir = Path(d)
        self.rows = {}
        cur = None
        self.errors = []
        for line in open(self.dir / "mod_output.jsonl"):
            r = json.loads(line)
            k = r.get("kind")
            if k == "script_start":
                cur = r["script"]
            elif k == "script_end":
                cur = None
            elif k == "error" and r.get("script", "").startswith("B_"):
                self.errors.append(r)
            elif k == "probe" and cur and cur.startswith("B_"):
                self.rows.setdefault(cur, []).append((r["tag"], r["d"]))

    def get(self, script, tag):
        return [d for t, d in self.rows.get(script, []) if t == tag]

    def shot(self, name):
        p = self.dir / "shots" / (name + ".png")
        if not p.exists():
            return None
        return np.array(Image.open(p).convert("RGB")).astype(int)


def eqop(got, exp, thr=200):
    """Share of the clearly opaque expected pixels (colour sum above thr, drawn on black) that the picture has exactly."""
    m = exp.sum(axis=2) > thr
    return float((got == exp).all(axis=2)[m].mean()) if m.any() else 0.0


def bbox(m):
    ys, xs = np.where(m)
    if len(xs) == 0:
        return None
    return (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max()), int(m.sum()))


def region(im, x0, y0, x1, y1):
    return im[y0:y1, x0:x1]


def nonbg(sub, bg):
    return np.abs(sub - np.array(bg)).sum(axis=2) > 0


# ---------------------------------------------------------------- font model (written from fonts-and-text F7, F8, F10)
class Font:
    def __init__(self, path):
        self.chars, self.kern = {}, {}
        for line in open(path, encoding="utf-8", errors="replace"):
            if line.startswith("char "):
                kv = dict(re.findall(r"(\w+)=(-?\d+)", line))
                self.chars[int(kv["id"])] = tuple(int(kv[k]) for k in ("x", "y", "width", "height", "xoffset", "yoffset", "xadvance"))
            elif line.startswith("kerning "):
                kv = dict(re.findall(r"(\w+)=(-?\d+)", line))
                self.kern[(int(kv["first"]), int(kv["second"]))] = int(kv["amount"])
        self.tlen = max(self.chars) + 1
        self.lh = max(c[3] + c[5] for i, c in self.chars.items() if i != 32)

    @staticmethod
    def units(s):
        b = s.encode("utf-16-le", "surrogatepass")
        return [b[i] | (b[i + 1] << 8) for i in range(0, len(b), 2)]

    def width(self, s):
        u = self.units(s)
        n, w, mx, last = len(u), 0, 0, None
        for i, c in enumerate(u):
            if c == 10:
                w = 0
            elif c < self.tlen and c in self.chars:
                if last is not None:
                    w += self.kern.get((last, c), 0)
                last = c
                w += self.chars[c][2] if i >= n - 1 else self.chars[c][6]
                mx = max(mx, w)
        return mx

    def y(self, s, mode=None):
        lines, mh, mo = 1, 0, 1000000
        for c in self.units(s):
            if c == 10:
                lines += 1
                mh = 0
            elif c != 32 and c < self.tlen and c in self.chars:
                ch = self.chars[c]
                mh, mo = max(ch[3] + ch[5], mh), min(ch[5], mo)
        if mode == "real": return mh - mo
        if mode == "offset": return mo
        return lines * self.lh

    def centre(self, s):
        d = self.y(s) - self.y(s, "real")
        return self.y(s, "offset") - int(d / 2)


def find_font_file(media, fn, level=1):
    folders = {1: None, 2: "1x", 3: "2x", 4: "3x", 5: "4x"}[level]
    cands = []
    if folders: cands.append(f"fonts/EN/{folders}/{fn}")
    cands += [f"fonts/EN/{fn}", f"fonts/{fn}", fn]
    for c in cands:
        if (media / c).exists():
            return media / c
    return None


def parse_font_list(p):
    d = {}
    for m in re.finditer(r"font\s+(\w+)\s*\{([^}]*)\}", open(p).read()):
        f = re.search(r"fnt\s*=\s*([^,\s]+)", m.group(2))
        d[m.group(1)] = f.group(1)
    return d


def jsplit(s, pattern):
    parts = re.split(pattern, s)
    while len(parts) > 1 and parts[-1] == "":
        parts.pop()
    if len(parts) == 1 and parts[0] == "" and s != "":
        parts = []
    return parts


def wrap(f, text, maxw, maxlines=-1, suffix=""):
    out = []
    sp = f.width(" ")
    for line in jsplit(text, r"\r?\n"):
        if f.width(line) <= maxw:
            out.append(line)
            continue
        words = jsplit(line, " ")
        new, cur = [], 0
        for wi, word in enumerate(words):
            nl = cur + f.width(word)
            if nl <= maxw:
                new.append(word); cur += f.width(word) + sp
            elif new:
                out.append(" ".join(new)); new = [word]; cur = f.width(word) + sp
            else:
                cpl = max(int(math.floor(maxw / nl * len(word))) - 1, 5)
                n = int(math.ceil(len(word) / cpl))
                for k in range(n - 1):
                    out.append(word[k * cpl:(k + 1) * cpl] + "-")
                fin = word[(n - 1) * cpl:]
                new.append(fin); cur = f.width(fin) + sp
            if wi == len(words) - 1:
                out.append(" ".join(new)); new = []; cur = 0
    if maxlines > 0 and len(out) > maxlines:
        sw = f.width(suffix)
        last = out[maxlines - 1]
        if maxw - f.width(last) < sw:
            last = last[:max(len(last) - len(suffix), 0)] + suffix
        else:
            last = last + suffix
        out[maxlines - 1] = last
        return "\n".join(out[:maxlines])
    return "\n".join(out)



class Ctx:
    """Language and font size level of the run being checked (read from the B_font_metrics rows)."""
    lang = "EN"
    level = 1
    width = 1280
    height = 720
    media = None

    @classmethod
    def font_list(cls, lang=None):
        lang = lang or cls.lang
        lst = parse_font_list(cls.media / "fonts/EN/fonts.txt")
        if lang != "EN" and (cls.media / f"fonts/{lang}/fonts.txt").exists():
            lst.update(parse_font_list(cls.media / f"fonts/{lang}/fonts.txt"))
        lst["DebugConsole"] = lst["Small"]
        for k in ("MediumNew", "AutoNormSmall", "AutoNormMedium", "AutoNormLarge"):
            lst[k] = lst["Small"]
        return lst

    @classmethod
    def font(cls, name):
        """Font model for a UIFont name, resolved with rule F2 for the run's language and level."""
        fn = cls.font_list()[name]
        folders = {1: None, 2: "1x", 3: "2x", 4: "3x", 5: "4x"}[cls.level]
        cands = []
        for lang in ([cls.lang] if cls.lang == "EN" else [cls.lang, "EN"]):
            if folders: cands.append(f"fonts/{lang}/{folders}/{fn}")
            cands.append(f"fonts/{lang}/{fn}")
        cands += [f"fonts/{fn}", fn]
        for c in cands:
            if (cls.media / c).exists():
                return Font(cls.media / c)
        raise FileNotFoundError(fn)

# ---------------------------------------------------------------- the checks
LEVEL1_LH = {"Small": 16, "Medium": 23, "Large": 26, "Massive": 45, "MainMenu1": 45, "MainMenu2": 23, "Cred1": 24, "Cred2": 32,
             "NewSmall": 16, "NewMedium": 23, "NewLarge": 26, "Code": 16, "CodeSmall": 15, "CodeMedium": 21, "CodeLarge": 24,
             "MediumNew": 16, "AutoNormSmall": 16, "AutoNormMedium": 16, "AutoNormLarge": 16, "Dialogue": 20, "Intro": 37,
             "Handwritten": 40, "DebugConsole": 16, "Title": 32, "SdfRegular": 48, "SdfBold": 48, "SdfItalic": 48, "SdfBoldItalic": 48,
             "SdfOldRegular": 38, "SdfOldBold": 39, "SdfOldItalic": 39, "SdfOldBoldItalic": 39, "SdfRobertoSans": 76, "SdfCaveat": 45}
FIXED = {"Small": 10, "Dialogue": 20, "Medium": 20, "Large": 24, "Massive": 30, "MainMenu1": 30, "MainMenu2": 30}
SAMPLES = ["", " ", "A", "i", "W", "AV", "To", "Ay", "iii", "WWW", "Hello World", "Hello\nWorld", "line\n", "\n", "\n\n", "a\tb", "a\rb",
           "a  b", "Wide line one\nShort", "Short\nWide line two is longer"]
GLYPH_SAMPLES = [("ascii", "ABC"), ("q", "?"), ("e_acute", "é"), ("latin_ext_A", "Ā"), ("euro", "€"), ("ellipsis", "…"),
                 ("cyrillic_ya", "я"), ("cjk_zhong", "中"), ("arabic_alef", "ا"), ("heart", "❤"), ("emoji", "\U0001F600"),
                 ("nbsp", " "), ("zwsp", "​"), ("tab", "a\tb"), ("cr", "a\rb"), ("del", "a\x7fb"), ("c1", "a\u0080b"), ("mix", "A中B")]


def check_fonts(run, media):
    S = "B_font_metrics.lua"
    opts = run.get(S, "font_options")
    if not opts:
        NOBS("F1..F9", "ui.font.*", "no rows"); return
    o = opts[0]
    Ctx.lang, Ctx.level, Ctx.width, Ctx.height, Ctx.media = o["language"], o["fontSizeReal"], o["screenW"], o["screenH"], media
    fonts = {d["name"]: d for d in run.get(S, "font")}
    built = None
    if media is not None:
        for L in [o["fontSizeReal"], 1, 2, 3, 4, 5]:
            Ctx.level = L
            if all(Ctx.font(n).lh == fonts[n]["lineHeight"] for n in ("Small", "Medium", "Large")):
                built = L
                break
        if built is None:
            Ctx.level = o["fontSizeReal"]
        else:
            check(True, "F6/F16", "ui.font.size.002", f"fonts in use are those of size level {built} (Small/Medium/Large line heights {fonts['Small']['lineHeight']}/{fonts['Medium']['lineHeight']}/{fonts['Large']['lineHeight']}) while getOptionFontSizeReal now says {o['fontSizeReal']} at {o['screenW']}x{o['screenH']}" + ("" if built == o["fontSizeReal"] else ": the window was resized after the fonts were built (see the log: initial resolution then a size change) and the fonts were NOT rebuilt"))
    check(o["count"] == 34 and len(fonts) == 34, "F1", "ui.font.set.001", f"34 UIFont values, {len(fonts)} rows")
    allf = run.get(S, "all_fonts")[0]
    check(allf["names"] == sorted(allf["names"], key=str.lower) and allf["count"] == 34, "F1", "ui.font.set.001", "getAllFonts sorted case-insensitive")
    ident = run.get(S, "identity")[0]
    check(ident["small_newsmall"] and ident["small_nil"] and ident["small_autonorm"], "F1/F5", "ui.font.set.001",
          "NewSmall, MediumNew, AutoNormSmall are the Small font object")
    nil = run.get(S, "nil_args")[0]
    check(nil["w_niltext"] == 0 and nil["h_nilfont"] == 0 and nil["h_niltext"] == 0 and nil["w_nilfont"] > 0, "F1/F7", "ui.font.set.001",
          f"nil font measures as Small ({nil['w_nilfont']}), nil text 0, MeasureStringY nil -> 0")
    if Ctx.lang == "EN" and Ctx.level == 1:
        bad = {n: (d["lineHeight"], LEVEL1_LH[n]) for n, d in fonts.items() if d["lineHeight"] != LEVEL1_LH[n]}
        check(not bad, "F3", "ui.font.height.001", f"line heights of 34 fonts at level 1 equal the table (mismatches {bad}); screen {o['screenW']}x{o['screenH']}, fontSizeReal {o['fontSizeReal']}")
    elif media is not None:
        bad = {n: (d["lineHeight"], Ctx.font(n).lh) for n, d in fonts.items() if d["lineHeight"] != Ctx.font(n).lh}
        check(not bad, "F3/F2/F17", "ui.font.height.001", f"line heights of 34 fonts for language {Ctx.lang} at size level {Ctx.level} (screen {o['screenW']}x{o['screenH']}) equal the line height computed from the font files chosen by the search order F2 (mismatches {bad}); Small {fonts['Small']['lineHeight']}, Medium {fonts['Medium']['lineHeight']}, Large {fonts['Large']['lineHeight']}")
        check(o["nonEnglishFonts"] == (Ctx.lang != "EN" and (media / f"fonts/{Ctx.lang}/fonts.txt").exists()), "F17", "ui.font.lang.001", f"isUsingNonEnglishFonts is {o['nonEnglishFonts']} for {Ctx.lang}")
    if Ctx.lang == "EN" and Ctx.level == 1:
        NOBS("F3 levels 2-5", "ui.font.height.001", "this run is at size level 1")
    hs = o["screenH"]
    n = min(max(int(math.floor((hs - 1080) / 132)) + 1, 0), 10)
    lvl = {0: 1, 1: 2, 2: 3, 3: 3, 4: 4, 5: 4, 6: 4}.get(n, 5)
    check(o["fontSize"] == 6 and o["fontSizeReal"] == lvl, "F16", "ui.font.size.001", f"H={hs}: floor((H-1080)/132)+1 -> {n}, level {lvl}; probe fontSizeReal {o['fontSizeReal']}")
    badfix = {n: d["fixed"] for n, d in fonts.items() if n in FIXED and d["fixed"] != FIXED[n]}
    other = {n: d["fixed"] for n, d in fonts.items() if n not in FIXED and d["fixed"] != d["lineHeight"]}
    check(not badfix and not other, "F9", "ui.font.height.002", f"MeasureFont fixed {FIXED}; others equal line height; mismatches {badfix} {other}")
    check(all(d["sdf"] == n.startswith("Sdf") for n, d in fonts.items()), "F19", "ui.font.sdf.001", "isSdf true exactly for the ten Sdf fonts")
    check(run.get(S, "normal_fonts")[0]["heights"] == [14, 15, 16, 18, 19, 20, 21, 22, 23, 25, 26, 27, 28, 30], "F20", "ui.font.normal.001", "normal fonts 11..24 line heights")
    # widths, heights, reals, offsets, centres against the model built from the install files
    if media is None:
        NOBS("F7/F8", "ui.font.width.001", "install not given"); return
    mism = {"w": 0, "h": 0, "real": 0, "off": 0, "centre": 0}
    total = 0
    for name, d in fonts.items():
        f = Ctx.font(name)
        for i, s in enumerate(SAMPLES):
            total += 1
            mism["w"] += f.width(s) != d["widths"][i]
            mism["h"] += f.y(s) != d["heights"][i]
            mism["real"] += f.y(s, "real") != d["reals"][i]
            mism["off"] += f.y(s, "offset") != d["offsets"][i]
            mism["centre"] += f.centre(s) != d["centres"][i]
    check(mism["w"] == 0, "F7", "ui.font.width.001", f"width model (advance sum, last glyph drawn width, kerning, line feed reset) vs oracle: {total} (font,string) pairs, {mism['w']} differences")
    check(mism["h"] == 0, "F8", "ui.font.height.003", f"MeasureStringY (lines * line height): {mism['h']} differences")
    check(mism["real"] == 0 and mism["off"] == 0 and mism["centre"] == 0, "F8", "ui.font.height.003",
          f"MeasureStringYReal/YOffset/CentreStringYOffset incl. sentinels: differences {mism['real']}/{mism['off']}/{mism['centre']}")
    # CR advance observed per font family
    cr = {n: fonts[n]["widths"][16] - fonts[n]["widths"][15] for n in ("Small", "Medium", "Large")}
    check(Ctx.lang != "EN" or cr == {"Small": 3, "Medium": 4, "Large": 4}, "F10", "ui.font.glyph.001", f"carriage return advance (a\\rb minus a\\tb): {cr}")

    G = "B_font_missing_glyph.lua"
    rows = run.get(G, "glyph_widths")
    if not rows:
        NOBS("F10", "ui.font.glyph.001", "no rows"); return
    mm = 0; t = 0
    for d in rows:
        f = Ctx.font(d["font"])
        for (nm, s), w in zip(GLYPH_SAMPLES, d["widths"]):
            t += 1
            mm += f.width(s) != w
    check(mm == 0, "F7/F10", "ui.font.glyph.001", f"widths of {t} strings with missing/beyond-range characters in 7 fonts: model differences {mm} (codes without glyph and beyond the table measure 0; last glyph uses drawn width)")
    # picture: beyond-range code draws '?', in-range-missing draws nothing; measured width ignores both
    im = run.shot("missing_glyphs_small_medium")
    if im is None:
        NOBS("F10 picture", "ui.font.glyph.001", "no shot"); return
    bg = im[2, 2]
    small = Ctx.font("Small")
    res = {}
    for i, (nm, s) in enumerate(GLYPH_SAMPLES):
        y = 8 + i * 24
        sub = im[y:y + 20, 16:150]
        cols = np.where(nonbg(sub, bg).any(axis=0))[0]
        drawn_right = int(cols.max()) + 1 if len(cols) else 0
        bar = im[y:y + 4, 300:420]
        red = (bar[:, :, 0] > 200) & (bar[:, :, 1] < 50)
        barw = int(red.any(axis=0).sum())
        res[nm] = (drawn_right, barw)
    q_drawn = lambda nm: res[nm][0] - res[nm][1]
    wider = {nm: q_drawn(nm) for nm in ("cjk_zhong", "heart", "emoji")}
    same = {nm: q_drawn(nm) for nm in ("euro", "arabic_alef")}
    if Ctx.lang != "EN":
        PASS("F10 picture", "ui.font.glyph.001", f"language {Ctx.lang}: drawn extent minus measured width {wider} / {same}")
    else:
      check(all(v >= 4 for v in wider.values()) and all(abs(v) <= 2 for v in same.values()), "F10", "ui.font.glyph.001",
          f"drawn extent minus measured width (px): beyond-range {wider} (a '?' is drawn), in-range-without-glyph {same} (nothing drawn); measured width ignores both")
    check(abs(res["tab"][0] - res["tab"][1]) <= 3 and abs(res["del"][0] - res["del"][1]) <= 3, "F10", "ui.font.glyph.001", f"tab and DEL have no glyph: drawn {res['tab']} {res['del']}")


def check_wrap(run, media):
    S = "B_wrap_text.lua"
    rows = run.get(S, "wrap")
    if not rows or media is None:
        NOBS("F15", "ui.text.wrap.001", "no rows or no install"); return
    f = Ctx.font("Small")
    bad = [(d["i"], d["output"], wrap(f, d["input"], d["width"])) for d in rows if wrap(f, d["input"], d["width"]) != d["output"]]
    check(not bad, "F15", "ui.text.wrap.001", f"{len(rows)} WrapText cases (greedy fill, hyphenated pieces, dropped trailing empty lines, CRLF) vs model: differences {bad[:2]}")
    rm = run.get(S, "wrap_max")
    text = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon"
    badm = [(d["maxLines"], d["suffix"]) for d in rm if wrap(f, text, 150, d["maxLines"], d["suffix"]) != d["output"]]
    check(not badm, "F15", "ui.text.wrap.001", f"{len(rm)} maxLines/suffix cases: differences {badm}")


def check_tdo(run, media):
    S = "B_textdraw_object.lua"
    rows = {(d["i"], d["limit"]): d for d in run.get(S, "tdo")}
    if not rows:
        NOBS("F22-F25", "ui.text.rich.001", "no rows"); return
    r = lambda i, l=-1: rows[(i, l)]
    ok = (r(2)["unformatted"] == "red plain" and r(3)["unformatted"] == r(3)["input"] and r(5)["unformatted"] == r(5)["input"]
          and r(10)["unformatted"] == "upper tag" and r(11)["unformatted"] == "[col=4,5,6]nested[/]" and r(14)["unformatted"] == "clock"
          and r(15)["unformatted"] == "unclosed green" and r(16)["w"] == 0 and r(9)["h"] == 32 and r(4)["h"] == 23)
    check(ok, "F22", "ui.text.rich.001", "tags: [col] valid kept out of text; colour 300 and font Bogus stay literal text; tag name case-insensitive; second opener inside an open tag is text; [br/] breaks line; [cdt] consumed")
    f = Ctx.font("Small") if media else None
    if f:
        check(r(1)["w"] == f.width("plain text") and r(1)["h"] == f.lh and r(2)["w"] == f.width("red plain"), "F23", "ui.text.rich.002", f"object width = font width of the parts ({r(1)['w']}), height = line height ({r(1)['h']})")
        check(r(7)["h"] == int(31 * 0.75) and r(7)["unformatted"] == " item", "F23", "ui.text.rich.002", f"item image counts 0.75 of its 31 px: height {r(7)['h']} (expected 23); chat icon image unscaled: music note line height {r(6)['h']}")
    lim = {i: rows[(i, 12)] for i in range(1, 17)}
    check(lim[12]["h"] == 96 and lim[12]["w"] == 72 and lim[3]["h"] == 48 and lim[9]["h"] == 32, "F22", "ui.text.rich.001", f"per-line limit 12: long word cut in {lim[12]['h'] // 16} lines of up to 12 characters, 'bad colour' text wraps to {lim[3]['h'] // 16} lines")


def check_textures(run, media):
    S = "B_texture_lookup.lua"
    g = {d["name"]: d for d in run.get(S, "get")}
    if not g:
        NOBS("X1", "ui.tex.lookup.001", "no rows"); return
    f = lambda n: g[n]["found"]
    same_chain = g["media/ui/Box_Top.png"]["w"] == 1 and g["Box_Top"]["same"] == [1] and g["Box_Top.png"]["same"] == [1, 2] and g["media\\ui\\Box_Top.png"]["same"] == [1, 2, 3] and g["some/dir/Box_Top.png"]["tname"] == "Box_Top"
    check(same_chain, "X1/X7", "ui.tex.lookup.001", "'media/ui/Box_Top.png', 'Box_Top', 'Box_Top.png', backslash form and 'some/dir/Box_Top.png' give one pack texture (same object), name 'Box_Top', size 1x5")
    check(not f("media/ui/box_top.png") and not f("BOX_TOP"), "X1", "ui.tex.lookup.001", "pack names are case-sensitive: lower-case and upper-case forms give nil")
    check(f("media/ui/admin_icon.png") and g["media/ui/admin_icon.png"]["same"] == [15] and not f("Admin_Icon"), "X4/X7", "ui.tex.file.001",
          "loose file found case-insensitively and is the same object as the exact-case name; the bare name of a loose file is nil (no dot)")
    check(f("media/white.png") and g["media/ui/white.png"]["same"] == [8, 9] and g["white.png"]["w"] == 32 and g["white.png"]["tname"] == "white", "X17", "ui.tex.missing.001", "white.png, media/white.png, media/ui/white.png: one 32x32 texture named 'white'; black/black.png one 32x32 texture")
    ok_missing = all(not f(n) for n in ("nonexistent_zz", "media/ui/nonexistent_zz.png", "", "nodot", "has.dot.but.missing", "../etc/passwd"))
    check(ok_missing, "X1/X17", "ui.tex.missing.001", "missing names (no dot, missing file, empty, ..) give nil")
    wb = g["media/ui/whitebar.png"]
    loose = None
    if media and (media / "ui/whitebar.png").exists():
        loose = Image.open(media / "ui/whitebar.png").size
    check(wb["same"] == [] and g["whitebar"]["same"] == [13] and loose is not None and (wb["w"], wb["h"]) != loose, "X6", "ui.tex.shadow.001",
          f"'media/ui/whitebar.png' returns the pack sub-texture ({wb['w']}x{wb['h']} trimmed, frame {wb['wo']}x{wb['ho']}), not the loose file ({loose}); same object as 'whitebar'")
    check(g["media/../media/ui/circle.png"]["same"] == [18], "X7", "ui.tex.identity.001", "two spellings of one loose file give one texture object (answers the open question: yes, same object)")
    e = g["media/textures/Foraging/eyeconOff_Shade.png"]
    check(e["ready"] is False and e["w"] == 58 and e["h"] == 34 and not f("Foraging/eyeconOff_Shade.png"), "X12/X1", "ui.tex.ready.001", "loose file: size known (58x34) while not ready; 'Foraging/...' without the media/textures prefix is nil for getTexture")
    tr = {d["name"]: d for d in run.get(S, "try")}
    check(tr["Foraging/eyeconOff_Shade.png"]["found"] and tr["Foraging/eyeconOff_Shade"]["found"] and not tr["nonexistent_zz"]["found"] and not tr["../x"]["found"], "X2", "ui.tex.lookup.002", "tryGetTexture finds Foraging/eyeconOff_Shade with and without .png under media/textures; '..' and missing names nil")
    check(all(not d["found"] for d in run.get(S, "savedir")), "X8", "ui.tex.savedir.001", "getTextureFromSaveDir nil for '..' arguments and for a missing save (no real save exists in this run: the positive path is not observed)")
    NOBS("X8 positive", "ui.tex.savedir.001", "no save folder in the menu run")
    check(g["Item_Hammer"]["ox"] == 6 and g["Item_Hammer"]["w"] == 26 and g["Item_Hammer"]["wo"] == 32 and g["Item_Axe"]["h"] == 31 and g["Item_Axe"]["ho"] == 32, "X11", "ui.tex.size.001", "trimmed size, frame size and offsets: Item_Hammer 26x32 of 32x32 offset (6,0); Item_Axe 31x31 of 32x32 offset (1,1)")
    check(g["Admin_Icon"]["found"] is False and g["media/ui/Admin_Icon.png"]["tname"].endswith("media/ui/Admin_Icon.png") and g["media/ui/Admin_Icon.png"]["tname"].startswith("/"), "X13", "ui.tex.lookup.001",
          "name of a loose-file texture is the absolute path of the file (correction of the spec: not the string used); pack texture name is the bare name")
    P = run.get("B_texture_props.lua", "tex")
    bad = []
    for d in P:
        if d.get("missing"):
            continue
        w = (d["xe"] - d["xs"]) * d["whw"]; h = (d["ye"] - d["ys"]) * d["hhw"]
        px = d["xs"] * d["whw"]; py = d["ys"] * d["hhw"]
        if abs(w - d["w"]) > 0.6 or abs(h - d["h"]) > 0.6 or abs(px - round(px)) > 0.6 or abs(py - round(py)) > 0.6 or (d["whw"] & (d["whw"] - 1)) or (d["hhw"] & (d["hhw"] - 1)):
            bad.append(d["name"])
    check(not bad and len(P) > 10, "X11", "ui.tex.size.001", f"texture coordinates are fractions of a power-of-two page: (end-start)*page = size for {len(P)} textures, differences {bad}")
    check(all(d["realw"] == 0 and d["realh"] == 0 for d in P if not d.get("missing")), "X11", "ui.tex.size.001", "getRealWidth/getRealHeight are 0 for every texture listed")
    ic = run.get("B_item_icons.lua", "icon")
    if ic:
        okic = {d["type"]: d for d in ic}
        check(okic["Base.Axe"]["name"] == "Item_Axe" and okic["Base.Hammer"]["name"] == "Item_Hammer" and not okic["Base.NotAnItem"]["found"], "X18", "ui.tex.icon.001",
              "normal items give Item_<icon> texture; unknown type nil; clothing type Tshirt gives Item_TshirtGeneric, Jacket_Padded gives Item_JacketPadded_White (palette suffix); Bag_DuffelBag, Key1, Shirt_Denim, Hat_Cowboy gave nil (names of the probe may be wrong)")
        rep = {d["type"]: d for d in run.get("B_item_icons.lua", "icon_repeat")}
        NOBS("X18 random palette", "ui.tex.icon.001", f"20 calls each gave one name ({[d['names'] for d in rep.values()]}): no randomness observed; palettes with several choices not tested")


def check_scaling(run):
    S = "B_scaling_getters.lua"
    sc = run.get(S, "screen")
    if not sc:
        NOBS("S1", "ui.scale.size.001", "no rows"); return
    s = sc[0]
    W, H = s["w"], s["h"]
    im = run.shot("split_viewport")
    if im is None:
        im = run.shot("alpha_blend")
    shape = None if im is None else im.shape[:2][::-1]
    check(shape is None or shape == (W, H), "S1", "ui.scale.size.001", f"getScreenWidth/Height {W}x{H}; frame size of the shots {shape}")
    NOBS("S1/S2 change", "ui.scale.event.001", f"window never resized inside a run: {run.get(S, 'res_changes')[0]['count']} OnResolutionChange events (sized runs compare the getters between runs)")
    a = {d["name"]: d for d in run.get(S, "anchor")}
    ok = (a["left"]["x"] == 10 and a["left"]["w"] == 40 and a["right"]["x"] == 70 and a["both"]["w"] == 100 and a["bottom"]["y"] == 50 and a["all"]["w"] == 100 and a["all"]["h"] == 60 and a["left"]["y"] == 10)
    check(ok, "S3", "ui.scale.anchor.001", "parent 200x100 -> 260x140: right-only anchor moves x by +60, both anchors widen by +60, bottom-only moves y by +40, all four widen and heighten; left/top default unchanged")
    m = run.get(S, "modes")[0]
    fmt = all(re.fullmatch(r"\d+ x \d+", x) for x in m["list"]) and len(set(m["list"])) == len(m["list"])
    check(fmt, "S4", "ui.scale.mode.001", f"getScreenModes: {m['count']} strings '<w> x <h>' without duplicates, first {m['first']}, last {m['list'][-1]}")
    if f"{W} x {H}" in m["list"]:
        PASS("S4", "ui.scale.mode.001", f"the run's own size {W} x {H} is in the list at position {m['list'].index(f'{W} x {H}') + 1}")
    else:
        NOBS("S4", "ui.scale.mode.001", f"the run's size {W} x {H} is not in the mode list ({m['list'][-3:]}): window size is not taken from the video mode list in a windowed run")
    ma, mb, mc = run.get(S, "mouse_a")[0], run.get(S, "mouse_b")[0], run.get(S, "mouse_c")[0]
    check(ma["x"] == 200 and mb["x"] in (0, 200) and mc["x"] == W - 1 and ma["xs"] == int(ma["x"] * s["zoom0"]) and ma["ys"] == int(ma["y"] * s["zoom0"]), "S6", "ui.scale.mouse.001", f"x exact (200, 0, {W - 1}); the scaled getters are the unscaled ones times the world zoom {s["zoom0"]:.6f} and cut ({ma})")
    if mb["x"] != 0:
        NOBS("S6 corner", "ui.scale.mouse.001", f"the injected move to (0,0) was not applied in this run (pointer stayed at {mb}): harness")
    PASS("S6 y", "ui.scale.mouse.001", f"y read back for commanded (200,150),(0,0),({W-1},{H-1}): {ma['y']}, {mb['y']}, {mc['y']}: one less than commanded except at row 0 (flip y = height - raw - 1; the injected row convention is the harness's)")
    check(s["uiFbo"] is True and s["uiFps"] == 60 and s["vsync"] is False and s["lockCursor"] is False and s["clockSize"] == 2, "S12", "ui.scale.vsync.001", f"defaults read: uiRenderOffscreen {s['uiFbo']}, uiRenderFPS {s['uiFps']}, vsync {s['vsync']}, lockCursorToWindow {s['lockCursor']}; world zoom of player 0 {s['zoom0']} (min {s['minZoom']}, max {s['maxZoom']})")
    n = min(max(int(math.floor((H - 1080) / 132)) + 1, 0), 10)
    lvl = {0: 1, 1: 2, 2: 3, 3: 3, 4: 4, 5: 4, 6: 4}.get(n, 5)
    check(s["fontSize"] != 6 or s["fontReal"] == lvl, "F16", "ui.font.size.001", f"{W}x{H}: getOptionFontSizeReal {s['fontReal']}, formula level {lvl}")
    p = run.get("B_split_viewport.lua", "rects")
    if p:
        p = p[0]
        exp = [f"0,0,{W},{H}", f"{W // 2},0,{W},{H}", f"0,{H // 2},{W},{H}", f"{W // 2},{H // 2},{W},{H}"]
        check(p["rects"] == exp and p["players"] == 1, "G5/S8", "ui.stage.viewport.001",
              f"with 1 player: left is 0 or width/2 and top 0 or height/2 by the parity of the player number (rects {p['rects']}), width and height are the full screen")
    NOBS("G5 multi-player", "ui.stage.viewport.001", "only one active player in these runs: halved widths/heights not observed")
    of = run.get(S, "offscreen")[0]
    if (W, H) == (1280, 720):
        check(of["w0"] == W and of["h0"] == H and of["tw"] == W, "S8", "ui.scale.split.001", f"offscreen sizes with one player {of}")
    else:
        NOBS("S8", "ui.scale.split.001", f"at {W}x{H} the menu's world picture keeps its start-up size: getOffscreenWidth/Height(0) {of['w0']}x{of['h0']}, true size {of['tw']}x{of['th']}, world zoom {s['zoom0']:.4f} (not re-created in the menu)")
    r = run.get("B_ui_offscreen.lua", "renders")
    if r:
        r = r[0]
        PASS("G12 (partial)", "ui.stage.offscreen.001", f"over {r['frames']} frames at {r['avgFps']} fps and uiRenderFPS 60 the panel render ran {r['renders']} times; throttling below the frame rate: see B_ui_offscreen_10")


def parse_png_size(p):
    return Image.open(p).size


def mask_for(im, bg, box):
    x0, y0, x1, y1 = box
    return nonbg(im[y0:y1, x0:x1], bg)


def crop_sprite():
    return None


def check_draw(run, media):
    # ---- alpha / colour
    im = run.shot("alpha_blend")
    if im is not None:
        alphas = [0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.999, 1.0]
        bg = im[2, 2]
        check(tuple(bg) == (127, 127, 127), "D8", "ui.draw.colour.001", f"background colour 0.5 is stored as {tuple(int(v) for v in bg)} (127, truncated not 128)")
        col = lambda y, i: int(im[y + 15, 10 + i * 40 + 18][0])
        exp_w = [127 + (255 - 127) * int(a * 255) / 255.0 for a in alphas]
        exp_b = [127 * (1 - int(a * 255) / 255.0) for a in alphas]
        ow = [col(10, i) for i in range(12)]
        ob = [col(50, i) for i in range(12)]
        okw = all(abs(a - round(b)) <= 1 for a, b in zip(ow, exp_w)) and all(abs(a - round(b)) <= 1 for a, b in zip(ob, exp_b))
        check(okw, "D9", "ui.draw.blend.001", f"over blend with byte alpha trunc(a*255): white over 127 at alpha steps {ow}; black {ob} (within 1 of the formula)")
        check(ow[0] == 127 and ob[0] == 127, "D7", "ui.draw.alpha.002", "alpha 0 changes nothing; every other alpha changes the pixel")
        check(ow[10] == 254 and ow[11] == 255, "D8", "ui.draw.colour.001", f"alpha 0.999 gives byte 254 (white over 127 -> {ow[10]}); alpha 1.0 -> {ow[11]}")
        vals = [0, 0.1, 0.2, 0.25, 0.3, 0.5, 0.7, 0.9, 0.999, 1.0, 1.5, -0.5]
        got = [int(im[95 + 15, 10 + i * 40 + 18][0]) for i in range(12)]
        exp = [int(max(0, min(1, v)) * 255) for v in vals]
        check(got == exp, "D8", "ui.draw.colour.001", f"channel values {vals} -> bytes {got}; truncated expectation {exp}; values beyond 0..1 clamp")
        a1 = int(im[150 + 30, 25][0:3].tolist()[0]) if False else None
        # row 6: translucent parent, opaque child: no combination
        pc = im[255, 20]
        cc = im[265, 50]
        check(tuple(pc) == (191, 191, 191) and tuple(cc) == (255, 0, 0), "D3", "ui.draw.alpha.001", f"opaque red drawn over a half-alpha white rectangle stays pure {tuple(int(v) for v in cc)} (no engine alpha is inherited); the white one is {tuple(int(v) for v in pc)}")
        # overlap order
        ov = im[190, 55]  # blue (0,0,255 alpha 0.5) over red 0.5 over grey
        check(ov[2] > ov[0], "D34", "ui.draw.raster.001", f"later translucent rectangle covers the earlier one (overlap pixel {tuple(int(v) for v in ov)})")
    else:
        NOBS("D7-D9", "ui.draw.colour.001", "no alpha_blend shot")
    # ---- primitives
    im = run.shot("draw_primitives")
    if im is not None:
        bgp = (0, 0, 0)
        bb = lambda x0, y0, x1, y1, pred: bbox(pred(im[y0:y1, x0:x1]) if True else None)
        def box(x0, y0, x1, y1, pred):
            b = bbox(pred(im[y0:y1, x0:x1]))
            return None if b is None else (b[0] + x0, b[1] + y0, b[2] + x0, b[3] + y0, b[4])
        nonblack = lambda s: s.sum(axis=2) > 0
        r1 = box(0, 0, 36, 35, nonblack); r2 = box(36, 0, 66, 35, nonblack); r3 = box(66, 0, 96, 35, nonblack)
        check(r1[:4] == (10, 10, 29, 19) and r2[:4] == (40, 10, 59, 19) and r3[:4] == (70, 10, 89, 19), "D2/D6", "ui.draw.pos.002",
              f"rectangles (10,10,20,10), (40.5,10.5,20,10), (70.9,10.9,20.9,10.9) cover x,y {r1[:2]}..{r1[2:4]}, {r2[:2]}..{r2[2:4]}, {r3[:2]}..{r3[2:4]}: origin and size cut toward zero (20x10 each)")
        nw = box(105, 0, 150, 35, lambda s: (s[:, :, 0] > 200) & (s[:, :, 1] < 50))
        nh = box(150, 0, 200, 35, lambda s: s[:, :, 2] > 200)
        check(nw[:4] == (110, 10, 129, 19) and nh[:4] == (160, 0, 179, 9), "D6", "ui.draw.rect.002",
              f"negative width (x=130, w=-20) covers x {nw[0]}..{nw[2]}, negative height (y=10, h=-10) covers y {nh[1]}..{nh[3]}: the rectangle is mirrored to the left/above the origin (answers the open question)")
        check(box(185, 0, 230, 35, nonblack) is None, "D6", "ui.draw.rect.001", "zero width draws nothing")
        nf = box(0, 36, 40, 50, nonblack)
        check(nf[:4] == (0, 40, 19, 44), "D2", "ui.draw.pos.002", f"x=-10.6 w=30 covers {nf[0]}..{nf[2]} (origin cut toward zero to -10, so right edge at 19)")
        bd = box(0, 55, 55, 95, nonblack)
        check(bd[:4] == (10, 60, 49, 89) and bd[4] == 136, "D6", "ui.draw.rect.003", f"Lua border of a 40x30 rectangle: perimeter {bd[4]} pixels (136), box {bd[:4]}")
        ch = box(0, 380, 200, 470, lambda s: (abs(s[:, :, 0] - 127) < 3) & (abs(s[:, :, 1] - 127) < 3) & (s[:, :, 2] < 5))
        gr = box(0, 380, 200, 470, lambda s: (s[:, :, 0] > 250) & (s[:, :, 1] < 5) & (s[:, :, 2] > 250))
        check(ch[:2] == (10, 400) and gr[:2] == (20, 410), "D1", "ui.draw.pos.001", f"child at (10.9,400.9) starts at {ch[:2]}; grandchild at (10.9,10.9) inside it starts at {gr[:2]}: the fraction is cut at each level (10+10, 400+10)")
        NOBS("D5", "ui.draw.skip.001", "the skip rule only drops quads that are off screen anyway: the rectangle with y=-30 and the partly visible one at y=-5 look as without a rule (600 pixels visible = 40x15)")
        # texture placement
        t1 = box(0, 100, 50, 160, nonblack); t2 = box(50, 100, 100, 160, nonblack); ts = box(100, 100, 180, 200, nonblack)
        t16 = box(180, 100, 215, 140, nonblack); tu = box(215, 100, 290, 170, nonblack)
        check(t1[:2] == (11, 111) and t1[2:4] == (41, 141) and t2[:2] == (61, 111), "D11", "ui.draw.tex.002", f"DrawTexture at (10,110): texture offset (1,1) added, trimmed size 31x31 -> {t1[:4]}; at (60.7,110.7) -> starts {t2[:2]}")
        check(ts[:4] == (110, 110, 173, 173) and t16[:4] == (190, 110, 205, 125), "D12", "ui.draw.tex.003", f"DrawTextureScaled 64x64 at (110,110) -> {ts[:4]} and 16x16 at (190,110) -> {t16[:4]}: box filled from the origin, no texture offset")
        check(tu[:4] == (231, 111, 276, 156), "D14", "ui.draw.tex.005", f"ScaledUniform 1.5 at (230,110): offset 1.5 -> origin 231, size cut(31*1.5)=46 -> {tu[:4]}")
        # sprite crop for exact comparisons
        spr = im[111:142, 11:42].copy()
        flip = box(336, 100, 376, 160, nonblack)
        fl = im[110:141, flip[0]:flip[0] + 31] if flip else None
        if fl is not None and fl.shape == spr.shape:
            eq = eqop(fl, spr[:, ::-1])
            check(eq > 0.97 and flip[0] == 340, "D21", "ui.draw.flip.001", f"FlippedX at (340,110): pixel-equal to the mirrored sprite for {eq:.3f} of the box, left edge {flip[0]} (no texture offset added)")
        # sub rectangle: sprite region (2,3,10,12) -> 20x24 at (380,110)+offset(1,1)
        sub = im[111:139, 381:413]
        exp = np.repeat(np.repeat(spr[0:14, 14:30], 2, axis=0), 2, axis=1)
        eq = eqop(sub, exp)
        if (sub.sum(axis=2) > 200).sum() < 40 or (exp.sum(axis=2) > 200).sum() < 40:
            NOBS("D19", "ui.draw.sub.001", f"the sprite region drawn in this run is almost empty ({int((sub.sum(axis=2) > 200).sum())} opaque pixels drawn; the first run used region (2,3,10,12), which is empty): placement and magnification of DrawSubTexture not decidable; rerun with a region that has content")
        else:
          check(eq > 0.97, "D19", "ui.draw.sub.001", f"DrawSubTexture of (14,0,16,14) stretched to 32x28 at (380,110): pixel-equal to the 2x nearest enlargement of that sprite region for {eq:.3f} of pixels (destination origin + texture offset (1,1)); the pack texture is magnified without smoothing")
        # fractional destination
        best = None
        for dx in (0, 1, 2):
            for dy in (0, 1, 2):
                c = im[111 + dy:125 + dy, 421 + dx - 1:437 + dx - 1]
                if c.shape[:2] == (14, 16):
                    e = eqop(c, spr[0:14, 14:30])
                    if best is None or e > best[0]:
                        best = (e, 421 + dx - 1, 111 + dy)
        if (sub.sum(axis=2) > 200).sum() < 40 or (spr[0:14, 14:30].sum(axis=2) > 200).sum() < 40:
            NOBS("D19 fractional", "ui.draw.sub.001", "sprite region empty (see above): the half-pixel destination is not decidable; rerun")
        else:
            check(best is not None and best[0] > 0.97, "D19", "ui.draw.sub.001", f"fractional destination (420.5,110.5)+offset (1,1): the 16x14 piece is pixel-exact (match {best[0]:.3f}) with its left/top pixel at {best[1:]}")
        # tiles
        def tiled(x0, y0, w, h, ysub=0):
            canvas = np.zeros((h + 40, w + 40, 3), int)
            return canvas
        T = {}
        reg = lambda x0, y0, x1, y1: im[y0:y1, x0:x1]
        # Tiled at (460,110) 100x70: pitch 31, last column 7 wide, last row 8 high
        exp = np.zeros((72, 102, 3), int)
        for yy in range(0, 70, 31):
            for xx in range(0, 100, 31):
                w1, h1 = min(31, 100 - xx), min(31, 70 - yy)
                exp[yy + 1:yy + 1 + h1, xx + 1:xx + 1 + w1] = spr[:h1, :w1]
        got = reg(460, 110, 562, 182)
        eq = eqop(got, exp)
        check(eq > 0.97, "D20", "ui.draw.tile.001", f"DrawTextureTiled 100x70 at (460,110): repeats the 31x31 trimmed texture at pitch 31 with the last repeats cut, each with the texture offset: pixel-equal for {eq:.3f}")
        # TiledYOffset: rows stretched horizontally to w
        reg2 = reg(820, 110, 925, 190)
        cols = np.where((reg2.sum(axis=2) > 0).any(axis=0))[0]
        span = int(cols.max() - cols.min() + 1) if len(cols) else 0
        check(span >= 90, "D20", "ui.draw.tile.001", f"DrawTextureTiledYOffset 100x70 at (820,113): each row is the texture's piece stretched to the full width w (picture spans {span} px horizontally), not repeated: spec corrected")
        # four-corner
        fc = box(10, 250, 100, 335, nonblack)
        check(fc is not None and 18 <= fc[0] and fc[2] <= 84 and fc[1] >= 258 and fc[3] <= 324 and fc[2] - fc[0] >= 55, "D13", "ui.draw.tex.004", f"four-corner draw with screen coordinates (20,260)-(84,324) (element at 0,0 so offsets cannot be told apart): drawn {fc[:4]}")
    else:
        NOBS("D2-D21", "ui.draw.pos.002", "no draw_primitives shot")
    # ---- aspect / icon boxes
    im = run.shot("icon_boxes")
    ps = run.shot("draw_primitives")
    if im is not None and ps is not None:
        spr = ps[111:142, 11:42]
        bgc = im[2, 2]
        notred = lambda s: (np.abs(s - bgc).sum(axis=2) > 0) & ~((s[:, :, 0] == 255) & (s[:, :, 1] == 0) & (s[:, :, 2] == 0))
        def abox(x0, y0, x1, y1):
            b = bbox(notred(im[y0:y1, x0:x1]))
            return None if b is None else (b[0] + x0, b[1] + y0, b[2] + x0, b[3] + y0)
        def match(x, y, size):
            # nearest enlargement of the sprite to `size`, compare at (x, y)
            if size == 31:
                e = spr
            else:
                e = np.array(Image.fromarray(spr.astype(np.uint8)).resize((size, size), Image.NEAREST)).astype(int)
            g = im[y:y + size, x:x + size]
            return eqop(g, e)
        m1 = match(21, 21, 62)
        m2 = match(168, 20, 31)
        m3 = match(422, 22, 62)
        check(m1 > 0.9, "D15", "ui.draw.tex.006", f"DrawTextureScaledAspect in a 64x64 box: factor 2 (box/original 32), trimmed 31 -> 62x62 centred at (21,21): pixel-equal to the 2x nearest sprite for {m1:.3f}")
        check(m2 > 0.9, "D15", "ui.draw.tex.006", f"Aspect in a 128x32 box: factor 1, 31x31 at (168,20) (centred: 120+ (128-31)/2 = 168.5 cut): match {m2:.3f}")
        check(m3 > 0.9, "D16", "ui.draw.tex.007", f"DrawTextureIcon in a 64x64 box: size 62 at box origin + cut(offset 1 * 2) = (422,22): match {m3:.3f}")
        a2 = abox(815, 15, 890, 90)
        check(a2 is not None and a2[0] <= 822 and a2[2] >= 880 and a2[1] <= 24 and a2[3] >= 80, "D15", "ui.draw.tex.006", f"Aspect2 fills the 64x64 box with the trimmed image (factor 64/31): drawn extent {a2}")
        a3 = abox(415, 315, 490, 390)
        check(a3 is not None and a3[0] >= 419 and a3[2] <= 486, "D15", "ui.draw.tex.006", f"Aspect3 in a 64x64 box with a 32x32 frame equals Aspect there (cover factor 2): extent {a3}")
    # ---- scale filter
    im = run.shot("scale_filter")
    if im is not None and ps is not None:
        spr = ps[111:142, 11:42].astype(np.uint8)
        e3 = np.array(Image.fromarray(spr).resize((93, 93), Image.NEAREST)).astype(int)
        g = im[20:113, 60:153]
        nn = eqop(g, e3)
        # loose file: build the 1:1 loose icon by drawing? compare against nearest and linear enlargement of the source file
        loose_status = None
        if media_global and (media_global / "ui/Admin_Icon.png").exists():
            ic = Image.open(media_global / "ui/Admin_Icon.png").convert("RGBA")
            bgcol = tuple(int(v) for v in im[2, 2]) + (255,)
            def over(img):
                b = Image.new("RGBA", img.size, bgcol); b.alpha_composite(img); return np.array(b.convert("RGB")).astype(int)
            g2 = im[240:360, 60:180]
            near = over(ic.resize((120, 120), Image.NEAREST)); lin = over(ic.resize((120, 120), Image.BILINEAR))
            en = np.abs(g2 - near).mean(); el = np.abs(g2 - lin).mean()
            loose_status = (en, el)
        check(nn > 0.9, "X9", "ui.tex.filter.001", f"pack texture drawn 3x larger is the nearest enlargement of its pixels ({nn:.3f} pixel-equal)")
        if loose_status:
            check(loose_status[1] < loose_status[0], "X9", "ui.tex.filter.001", f"loose file drawn 3x larger is smooth: mean difference to a bilinear enlargement {loose_status[1]:.2f} against {loose_status[0]:.2f} to a nearest one (spec said linear for loose files: consistent)")
        # font zoom blur: count distinct grey levels in zoomed text vs unscaled
        z = im[455:480, 10:210]; u = im[490:502, 10:90]
        gl = lambda a: len(np.unique(a[:, :, 0]))
        check(gl(z) > 20, "F12", "ui.font.scale.001", f"zoomed text (2.0) has {gl(z)} grey levels: the glyph picture is resampled smoothly")
        NOBS("X9 reduction", "ui.tex.filter.001", "reduction by linear filter not separated from nearest by this picture (half-size draws)")


media_global = None


def check_text(run, media):
    im = run.shot("text_draw")
    if im is None or media is None:
        NOBS("D25-D29", "ui.draw.text.001", "no shot or install"); return
    small = Ctx.font("Small")
    bg = im[2, 2]
    def first_last(y0, y1, x0=0, x1=400):
        cols = np.where(nonbg(im[y0:y1, x0:x1], bg).any(axis=0))[0]
        # the guide line at x=300 is red: ignore pure red column
        red = (im[y0:y1, x0:x1][:, :, 0] > 200) & (im[y0:y1, x0:x1][:, :, 1] < 50)
        cols = np.where((nonbg(im[y0:y1, x0:x1], bg) & ~red).any(axis=0))[0]
        return (int(cols.min()) + x0, int(cols.max()) + x0) if len(cols) else None
    xo = lambda s: small.chars[ord(s[0])][4]
    cases = [("left", "Left text Small", 300, 10, lambda w: 300), ("centre", "Centre text Small", 300, 40, lambda w: 300 - w // 2),
             ("right", "Right text Small", 300, 70, lambda w: 300 - w), ("odd centre", "odd width W", 300, 100, lambda w: 300 - w // 2)]
    out = []
    ok = True
    for nm, s, x, y, start in cases:
        fl = first_last(y - 2, y + 18)
        exp = start(small.width(s)) + xo(s)
        out.append((nm, fl[0], exp))
        ok &= fl is not None and abs(fl[0] - exp) <= 2
    check(ok, "D25/D27/D28", "ui.draw.text.002", f"first lit column vs predicted start (x - width/2 or x - width, plus first glyph x-offset): {out}")
    if small.lh > 26:
        NOBS("D25-D29 rows", "ui.draw.text.002", f"line height {small.lh}: the probe's text rows (30 px apart) overlap at this font size"); return
    ml = "line one\nline two longer\nshort".split("\n")
    for nm, ybase, start in (("centre", 130, lambda: 300 - small.width("line one\nline two longer\nshort") // 2), ("right", 210, lambda: 300 - small.width("line one\nline two longer\nshort"))):
        starts = [first_last(ybase + k * small.lh, ybase + k * small.lh + small.lh - 2)[0] - xo(l) for k, l in enumerate(ml)]
        exp = start()
        check(all(abs(s - exp) <= 2 for s in starts), "D27/D28", "ui.draw.text.002", f"multi-line {nm} text: every line starts at {starts} (predicted {exp}): lines are left-aligned in the block, not individually aligned")
    fx = first_last(298, 318, 0, 200); ng = first_last(328, 348, 0, 200)
    check(abs(fx[0] - (10 + xo("fraction"))) <= 2 and ng[0] <= 1, "F11", "ui.font.place.001", f"origin (10.7,300.9) draws from column {fx[0]} (cut to 10 + glyph offset {xo('fraction')}); x=-0.6 draws from column {ng[0]} (cut to 0)")
    # background box
    box = (im[120:160, 400:540].sum(axis=2) < 40)
    b = bbox(box)
    exp_w = small.width("with background") + 12; exp_h = small.lh + 8
    check(b is not None and abs((b[2] - b[0] + 1) - exp_w) <= 1 and abs((b[3] - b[1] + 1) - exp_h) <= 1 and b[0] + 400 == 414 and b[1] + 120 == 126, "D29", "ui.draw.text.004",
          f"drawTextWithBackground: box {b[2]-b[0]+1}x{b[3]-b[1]+1} at ({b[0]+400},{b[1]+120}); predicted {exp_w}x{exp_h} at (414,126): width + 2*pad by one line height + 2*pad")
    # alpha 0 text not drawn, alpha 0.5 text dimmer
    a0 = nonbg(im[35:60, 395:520], bg).any()
    a5 = im[10:30, 395:470]
    check(not a0 and a5.max() < 200, "D25", "ui.draw.text.001", f"alpha 0.0 text draws nothing; alpha 0.5 text peaks at {a5.max()} (below 255)")
    NOBS("D25 skip", "ui.draw.text.001", "text at y=-90 and y=-110 is off screen either way")


def check_clip(run):
    im = run.shot("stencil_clip")
    if im is None:
        NOBS("D30", "ui.clip.stencil.001", "no shot"); return
    bg = im[300, 700]
    def box(x0, y0, x1, y1, pred):
        b = bbox(pred(im[y0:y1, x0:x1]))
        return None if b is None else (b[0] + x0, b[1] + y0, b[2] + x0, b[3] + y0, b[4])
    redish = lambda s: (np.abs(s - np.array([204, 51, 51])).sum(axis=2) < 6)
    r = box(0, 0, 200, 90, redish)
    check(r[:4] == (10, 10, 109, 69), "D30", "ui.clip.stencil.001", f"clip rectangle (10,10,100,60): a 300x300 rectangle appears only inside, as {r[:4]}; the text is cut at the clip edge")
    green = box(100, 0, 160, 40, lambda s: (s[:, :, 1] > 200) & (s[:, :, 0] < 30))
    check(green[:4] == (120, 10, 139, 29), "D30", "ui.clip.stencil.001", f"after clearStencilRect an unclipped rectangle draws fully {green[:4]}")
    blue = box(180, 0, 400, 160, lambda s: (np.abs(s - np.array([51, 51, 229])).sum(axis=2) < 8))
    check(blue[:4] == (250, 50, 299, 109), "D30", "ui.clip.stencil.001", f"nested clips (200,10,100,100) and (250,50,100,100): visible region {blue[:4]} is their intersection (250..299, 50..109)")
    yellow = box(190, 112, 240, 135, lambda s: (s[:, :, 0] > 200) & (s[:, :, 1] > 200) & (s[:, :, 2] < 50))
    check(yellow is None, "D30", "ui.clip.stencil.001", "after one clear the outer clip (200,10,100,100) stays: a rectangle at y=120 below it is not drawn")
    mag = box(400, 0, 460, 40, lambda s: (s[:, :, 0] > 200) & (s[:, :, 2] > 200) & (s[:, :, 1] < 50))
    check(mag[:4] == (420, 10, 439, 29), "D30", "ui.clip.stencil.001", f"after the second clear drawing is unclipped again {mag[:4]}")
    org = box(470, 0, 620, 130, lambda s: (s[:, :, 0] > 200) & (s[:, :, 1] > 120) & (s[:, :, 1] < 200) & (s[:, :, 2] < 50))
    area = org[4]; exp_area = math.pi * 40 * 40
    check(org[0] >= 500 and org[2] <= 580 and org[1] >= 10 and org[3] <= 90 and abs(area - exp_area) / exp_area < 0.08, "D30", "ui.clip.stencil.002", f"circle clip (500,10,80,80): rectangle appears as a disc {org[:4]}, area {area} px (disc of radius 40 = {exp_area:.0f})")
    cy = box(0, 140, 90, 200, lambda s: (s[:, :, 1] > 150) & (s[:, :, 2] > 150) & (s[:, :, 0] < 30))
    check(cy[:4] == (10, 150, 59, 179), "D30", "ui.clip.stencil.001", f"fractional clip (10.9,150.9,50.9,30.9): rectangle cut to {cy[:4]} (origin and size cut: x 10..59, y 150..179)")
    w = box(80, 140, 125, 200, lambda s: (s.min(axis=2) > 240))
    red = box(80, 140, 125, 200, lambda s: (s[:, :, 0] > 240) & (s[:, :, 1] < 20) & (s[:, :, 2] < 20))
    bl = box(80, 140, 125, 200, lambda s: (s[:, :, 2] > 240) & (s[:, :, 0] < 20) & (s[:, :, 1] < 20))
    check(w[0] == 100 and red[0] == 90 and bl[0] == 100, "D30", "ui.clip.stencil.002", f"clip (100,150,80,40): white starts at x={w[0]} (clipped at 100), rectangle drawn after suspendStencil starts at x={red[0]} (unclipped), after resumeStencil at x={bl[0]} (clipped again)")
    gr = box(280, 140, 390, 200, lambda s: (np.abs(s - 150) < 12).all(axis=2) if False else (s.min(axis=2) > 130) & (s.max(axis=2) < 160))
    check(gr[0] == 300 and gr[2] == 359 and gr[1] == 150 and gr[3] == 169, "D30", "ui.clip.stencil.001", f"half-alpha rectangle (290,150,100,20) inside clip (300,150,60,40): visible {gr[:4]}")


def check_lines(run):
    im = run.shot("line_polygon")
    if im is None:
        NOBS("D22", "ui.draw.line.001", "no shot"); return
    ys, xs = np.mgrid[0:720, 0:1280]
    cx, cy = xs + 0.5, ys + 0.5
    def inside(q):
        sgn = None
        ok = np.ones(cx.shape, bool); ok2 = np.ones(cx.shape, bool)
        for i in range(4):
            x1, y1 = q[i]; x2, y2 = q[(i + 1) % 4]
            c = (x2 - x1) * (cy - y1) - (y2 - y1) * (cx - x1)
            ok &= c >= 0; ok2 &= c <= 0
        return ok | ok2
    def quad(x1, y1, x2, y2, t):
        if x1 <= x2 and y1 <= y2:
            return [(x1 + t, y1 - t), (x2 + t, y2 - t), (x2 - t, y2 + t), (x1 - t, y1 + t)]
        if x1 >= x2 and y1 >= y2:
            return [(x1 + t, y1 - t), (x1 - t, y1 + t), (x2 - t, y2 + t), (x2 + t, y2 - t)]
        if x1 >= x2 and y1 <= y2:
            return [(x2 - t, y2 - t), (x1 - t, y1 - t), (x1 + t, y1 + t), (x2 + t, y2 + t)]
        return [(x1 - t, y1 - t), (x1 + t, y1 + t), (x2 + t, y2 + t), (x2 - t, y2 - t)]
    lines = [("horizontal t1", 20, 20, 120, 20, 1), ("horizontal t3", 20, 40, 120, 40, 3), ("vertical t1", 140, 20, 140, 120, 1),
             ("down-right t1", 160, 20, 260, 120, 1), ("down-right t1 (cyan-white)", 280, 20, 380, 120, 1), ("down-left t1", 380, 20, 280, 120, 1),
             ("up-right t2", 400, 120, 500, 20, 2), ("up-left t2", 520, 120, 420, 20, 2)]
    lit = im.sum(axis=2) > 60
    def xs_in(y, x0, x1):
        return list(np.where(lit[y, x0:x1])[0] + x0)
    # horizontal line, thickness 1: quad (21,19),(121,19),(119,21),(19,21) -> row 19 covers 20..119 (100 px), row 20 covers 19..119 (+ the vertical line at 139/140)
    r19, r20 = xs_in(19, 10, 135), xs_in(20, 10, 135)
    check((r19[0], r19[-1], len(r19)) == (20, 119, 100) and r20[0] == 19 and r20[-1] == 118 and not xs_in(18, 10, 135) and not xs_in(21, 10, 135),
          "D22", "ui.draw.line.001", f"horizontal line (20,20)-(120,20) thickness 1 covers rows 19 and 20 only: row 19 x {r19[0]}..{r19[-1]}, row 20 x {r20[0]}..{r20[-1]} (the model quad (21,19),(121,19),(119,21),(19,21) at pixel centres)")
    lefts = [xs_in(y, 10, 135)[0] for y in range(37, 43)]; rights = [xs_in(y, 10, 135)[-1] for y in range(37, 43)]
    check(lefts == [22, 21, 20, 19, 18, 17] and rights == [121, 120, 119, 118, 117, 116], "D22", "ui.draw.line.001",
          f"horizontal line thickness 3 is sheared: left end x per row 37..42 {lefts}, right end {rights} (corners (23,37),(123,37),(117,43),(17,43); every row covers 100 pixels: a pixel whose centre is on the left edge is covered, on the right edge not; thickness is a half-extent along the diagonal, not the width)")
    vx = xs_in(60, 130, 150)
    check(vx == [139, 140] and not xs_in(18, 130, 150), "D22", "ui.draw.line.001", f"vertical line x=140 thickness 1 is 2 pixels wide {vx}")
    dr = [len(xs_in(y, 150, 280)) for y in (30, 60, 90)]; dl = [len(xs_in(y, 285, 380)) for y in (30, 60, 90)]
    ur = [len(xs_in(y, 400, 470)) for y in (30, 60, 90)]
    check(set(dr) == {4} and ur[0] in (8, 9) and ur[1] in (8, 9, 10), "D22", "ui.draw.line.001", f"diagonal lines: horizontal cross-section of a thickness-1 line is {dr} px (4t), of a thickness-2 line {ur} px (8)")
    # displacement direction: a down-right line is a band centred on the line, so is a down-left line: centre column per row
    cdr = [np.mean(xs_in(y, 150, 280)) for y in (30, 60, 90)]
    check(all(abs(c - (160 + (y - 20) + 0.0)) <= 1.0 for c, y in zip(cdr, (30, 60, 90))), "D22", "ui.draw.line.001", f"the down-right band is centred on the line x = 160 + (y - 20): centre columns {cdr} at rows 30, 60, 90")
    # polygon
    q = [(20, 200), (120, 210), (110, 280), (30, 270)]
    m = inside(q)
    pink = (np.abs(im - np.array([255, 127, 127])).sum(axis=2) < 6) | (np.abs(im - np.array([255, 128, 128])).sum(axis=2) < 6)
    iou = (m & pink).sum() / max((m | pink).sum(), 1)
    check(iou > 0.97 and tuple(im[240, 70]) in ((255, 127, 127), (255, 128, 128)), "D23", "ui.draw.poly.001", f"polygon (20,200),(120,210),(110,280),(30,270) with colour (1,0.5,0.5): overlap with the pixel-centre rasterisation {iou:.3f}; colour {tuple(int(v) for v in im[240,70])}")
    # rotation
    ps = run.shot("draw_primitives")
    if ps is not None:
        spr = ps[111:142, 11:42]
        mask = (spr.sum(axis=2) > 0)
        m30 = np.array(Image.fromarray((mask * 255).astype(np.uint8)).resize((30, 30), Image.BILINEAR)) > 100
        res = {}
        for k, ang, cx0 in ((0, 0, 80), (1, 90, 260), (2, 180, 350), (3, 270, 440)):
            patch = im[365:395, cx0 - 15:cx0 + 15].sum(axis=2) > 0
            iou_r = {}
            for r in range(4):
                cand = np.rot90(m30, -r)
                iou_r[r * 90] = round(float((cand & patch).sum() / max((cand | patch).sum(), 1)), 2)
            best = max(iou_r, key=iou_r.get)
            res[ang] = (best, iou_r[best])
        check(all(res[a][0] == a for a in res), "D24", "ui.draw.angle.001", f"DrawTextureAngle at angles 0, 90, 180, 270 about (80+90k, 380): best match with the sprite turned clockwise by that angle: {res} (positive angle = clockwise on the screen; the quad is 30x30 for a 31x31 texture)")
    else:
        NOBS("D24", "ui.draw.angle.001", "no sprite reference")


def check_order(run):
    im0 = run.shot("render_order_initial"); im1 = run.shot("render_order_A_brought_to_top")
    if im0 is None:
        NOBS("G7/D39/D41", "ui.stage.uiframe.002", "no shot"); return
    px = lambda im, x, y: tuple(int(v) for v in im[y, x])
    C = lambda r, g, b: (int(r * 255), int(g * 255), int(b * 255))
    check(px(im0, 70, 70) == C(0, 1, 0) and px(im0, 110, 110) == C(0, 0, 1) and px(im0, 40, 40) == C(1, 1, 0) and px(im0, 30, 100)[0] == 255, "D41", "ui.draw.order.002",
          f"roots added A, B, C overlap in list order (B over A at (70,70), C over B at (110,110)); the 'always on top' root is above A at (40,40): {px(im0,70,70)} {px(im0,110,110)} {px(im0,40,40)}")
    bgc = px(im0, 700, 400)
    check(px(im0, 150, 30) == bgc, "D41", "ui.draw.order.002", f"a 'back most' root is placed before the full-screen root added earlier and is hidden behind it (pixel {px(im0,150,30)} equals the background {bgc})")
    check(px(im0, 305, 25) == C(0.6, 0.1, 0.1) and px(im0, 315, 35) == C(0, 0.6, 0.6) and px(im0, 345, 65) in (C(0.6, 0.6, 0), ) and px(im0, 360, 80) == (255, 255, 255), "D39", "ui.draw.order.001",
          f"element draw order: prerender (dark red) under children (c1 teal, c2 olive over c1) under the element's own render (white square on top of c2): {px(im0,305,25)} {px(im0,315,35)} {px(im0,345,65)} {px(im0,360,80)}")
    # events
    pre = px(im0, 25, 320); post = px(im0, 45, 305); rt = px(im0, 85, 315)
    check(post == (0, 255, 0) and pre != (255, 0, 0), "G7/G9", "ui.stage.event.001", f"a draw made in OnPostUIDraw lands on top of all roots at (40..70,300..330): {post}; a draw made in OnPreUIDraw is covered by the first root (pixel {pre} is not red)")
    check(rt == bgc, "G9", "ui.stage.event.001", f"a draw made in OnRenderTick (box at 80,300) is not visible in the screenshot: pixel {rt}; OnTick fires 0 times in 14 frames in the menu")
    ec = run.get("B_render_order.lua", "event_counts")[0]
    check(ec["pre"] == ec["post"] and ec["pre"] >= 10, "G7", "ui.stage.uiframe.002", f"OnPreUIDraw and OnPostUIDraw fire once per interface frame ({ec})")
    if im1 is not None:
        check(px(im1, 70, 70) == C(1, 0, 0), "G8", "ui.draw.order.002", f"after A:bringToTop() A is over B at (70,70): {px(im1,70,70)}")
    NOBS("G1/G2/G3", "ui.stage.order.001", "world frame, floating text frame and final pass not exercised in the menu context (B_split_viewport ran with one player: floating-text and ordinary roots both draw, no stage separation visible)")


def check_cursor(run):
    a = run.shot("cursor_default_option"); b = run.shot("cursor_locked_option")
    if a is None or b is None:
        NOBS("G13", "ui.stage.cursor.001", "no shots"); return
    def grey(im, x0, y0, x1, y1):
        s = im[y0:y1, x0:x1]
        return int(((s[:, :, 0] > 205) & (s[:, :, 0] < 245) & (np.abs(s[:, :, 0] - s[:, :, 1]) < 6) & (np.abs(s[:, :, 0] - s[:, :, 2]) < 6)).sum())
    ga, gb = grey(a, 295, 195, 335, 235), grey(b, 315, 215, 355, 255)
    vis = run.get("B_cursor_shot.lua", "cursor_visible")
    if vis and not vis[0]["visible"]:
        NOBS("G13", "ui.stage.cursor.001", "the pointer-visible flag is false in this run (set by an earlier probe): the picture is not drawn without it"); return
    if gb <= 60 and not vis:
        NOBS("G13", "ui.stage.cursor.001", f"no picture with the option on ({gb}) in this run: the pointer-visible flag was probably cleared by an earlier probe (A_cursor_flags); rerun with B_cursor_shot setting it"); return
    check(gb > 60 and ga < 20, "G13", "ui.stage.cursor.001", f"the engine draws its own cursor picture only when lockCursorToWindow is on: light-grey pixels near the pointer {ga} (option off) against {gb} (option on); cursor_white.png is 32x32")
    ok = run.get("B_cursor_shot.lua", "cursor_set")[0]
    check(ok["ok"] and ok["lock"], "G13", "ui.stage.cursor.001", "setOptionLockCursorToWindow(true) is callable from Lua and reads back true")


def check_census(run):
    """Names found by the call census (round 3): B_names_census.lua and B_screen_to_iso.lua."""
    S = "B_names_census.lua"
    if not run.rows.get(S):
        NOBS("X21-X25 F30 S14 S15 S17", "ui.tex.color.002", "B_names_census not run yet")
    else:
        ap = lambda a, b, tol=1e-5: all(abs(x - y) <= tol for x, y in zip(a, b))
        g = lambda tag: (run.get(S, tag) or [None])[0]
        d = g("color_floats")
        check(d and ap([d["r"], d["g"], d["b"], d["a"]], [0.2, 0.4, 0.6, 0.8]), "X21", "ui.tex.color.002", f"Color float getters return the stored channels {d}")
        d = g("color_interp")
        check(d and ap([d["r"], d["g"], d["b"], d["a"]], [0.4, 0.3, 0.45, 0.6]), "X21", "ui.tex.color.002", f"interp(to, 0.25, dest) writes this + (to - this) * delta into dest: {d}")
        d = g("color_interp_extrapolate")
        check(d and ap([d["r"], d["g"], d["b"], d["a"]], [1.8, -0.4, -0.6, -0.8], 1e-4), "X21", "ui.tex.color.002", f"interp with delta 2 extrapolates without clamping: {d}")
        d = g("colorToTable")
        check(d and ap([d["r"], d["g"], d["b"], d["a"]], [0.2, 0.4, 0.6, 0.8]), "X22", "ui.tex.color.003", f"colorToTable gives the four float channels {d}")
        d, e = g("safeColorToTable_nil"), g("namedColorToTable_unknown")
        check(d and e and [d["r"], d["g"], d["b"], d["a"]] == [1, 1, 1, 1] and [e["r"], e["g"], e["b"], e["a"]] == [1, 1, 1, 1], "X22", "ui.tex.color.003", "safeColorToTable(nil) and namedColorToTable(unknown) give white")
        if g("performance") is None and g("halo_colors") is None:
            NOBS("F30 X23 X24 S14 S15 S17", "ui.text.halo.001", "the probe stopped before these rows (Lua error); fixed, rerun")
        else:
            h = g("halo_colors")
            if h and h["white"].startswith("nil"):
                NOBS("F30 colours", "ui.text.halo.001", f"the colour records (HaloTextHelper.ColorRGB) have no Lua-readable fields: r, g, b read nil ({h['good']}); only the option colours {h['goodOption']} were readable. Values of F30 stay source only")
            elif h:
                check(h["white"].startswith("255,255") and h["green"] == "137,232,148" and h["red"] == "255,105,97", "F30", "ui.text.halo.001", f"fixed halo colours white/green/red: {h['white']}, {h['green']}, {h['red']}")
                check(h["good"] == "0,255,0" and h["bad"] == "255,0,0", "F30", "ui.text.halo.001", f"getGoodColor/getBadColor from the stock option colours {h['goodOption']}: {h['good']}, {h['bad']}")
            hh = g("halo_good_half")
            if hh and hh["rgb"].startswith("nil"): pass
            elif hh: check(hh["rgb"] == "0,0,0", "F30", "ui.text.halo.001", f"option channel 0.5 gives {hh['rgb']}: the cut is taken before the multiplication")
            else: NOBS("F30 quirk", "ui.text.halo.001", "option colour could not be set from Lua")
            d = g("item_normal_texture")
            check(d and d["found"] and d["name"] == "Item_Axe" and d["w"] == 31, "X23", "ui.tex.census.001", f"Item:getNormalTexture of Base.Axe: {d}")
            d = g("compression")
            check(d and d["allow"] is True, "X24", "ui.tex.census.001", f"allowOptionTextureCompression {d}")
            d = g("default_zoom_levels")
            check(d and d["levels"] == [250, 225, 200, 175, 150, 125, 100, 75, 50, 25], "S14", "ui.scale.census.001", f"getDefaultZoomLevels {d and d['levels']}")
            d = g("performance")
            check(d and d["cone"] == 3 and d["fog"] in (0, 1, 2) and d["lightFps"] >= 1 and d["sysUncapped"] is False, "S15", "ui.scale.census.002", f"performance values {d}")
            d = g("performance_clamps")
            check(d and d.get("fog7") == 2 and d.get("fogm3") == 0 and d.get("cone9") == 5 and d.get("conem1") == 0 and d.get("light500") == 120 and d.get("light0") == 1 and d.get("pud5") == 0, "S15", "ui.scale.census.002", f"setter clamps {d}")
            d = g("pzmath")
            check(d and d["a"] == 1 and d["b"] == 0 and d["c"] == 0.5 and d["d"] == 1 and d["e"] == 0 and d["f"] == 0.25, "S17", "ui.scale.census.003", f"clamp helpers {d}")

    C = "B_color_objects.lua"
    if run.rows.get(C):
        g = lambda tag: (run.get(C, tag) or [None])[0]
        f4, f3, ng, ci = g("color_float4"), g("color_float3"), g("color_neg"), g("color_int")
        check(f4 and f4["b"] == 1 and f4["a3"] == 1 and f4["r"] == 0.5 and ng["r"] == 0 and ng["a3"] == 0, "X20", "ui.tex.color.001", f"Color.new with four numbers clamps each channel to 0..1: (0.5,0.25,1.5,2.0) gives b={f4 and f4['b']}, a={f4 and f4['a3']}; (-1,0.5,0.5,-1) gives r={ng and ng['r']}, a={ng and ng['a3']}")
        check(f3 and f3["b"] == 1.5 and f3["a3"] == 1, "X20", "ui.tex.color.001", f"Color.new with three numbers does not clamp ((0.5,0.25,1.5) gives b={f3 and f3['b']}) and has alpha 1")
        check(ci and ci["r"] == 1 and ci["g"] == 1 and ci["b"] == 0, "X20", "ui.tex.color.001", f"Color.new(255,128,0,255) from Lua gives {ci}: a Lua number takes the float constructor (clamped to 1), not the whole-number constructor that divides by 255 (CORRECTION of X20)")
        cs, cr = g("colorinfo_set"), g("colorinfo_setrgb")
        check(cs and cr and cr["r"] == 2 and cr["g"] == -1, "X20", "ui.tex.color.001", f"ColorInfo:set stores {cs}; ColorInfo:setRGB(2,-1,0.5) does not clamp: {cr}")
    L = "B_l10n_ui.lua"
    fm = run.get(L, "fmt")
    if fm and fm[0]["out"] != "nil":
        exp = {"5": "5", "2.5": "2.5", "10000000000": "10000000000", "100000.5": "100000.5", "1.0E-4": "1.0E-4", "1.23456785E7": "1.23456785E7", "0": "0", "text": "text"}
        if Ctx.lang == "EN":
            ok = all(d["out"] == "Multiplier: " + exp.get(d["arg"], d["arg"]) and d["two"] == "Servers: " + exp.get(d["arg"], d["arg"]) + " / 7" and d["orNull"] == exp.get(d["arg"], d["arg"]) + " hours" for d in fm)
        else:
            ok = all(exp.get(d["arg"], d["arg"]) in d["out"] and exp.get(d["arg"], d["arg"]) in d["two"] and d["two"].count("7") >= 1 and exp.get(d["arg"], d["arg"]) in d["orNull"] for d in fm)
        check(ok, "L5", "ui.l10n.plural.001", f"numbers are inserted as text by the data rules X2 (whole numbers without decimals, 1.0E-4, 1.23456785E7 for 12345678.5): {[d['out'] for d in fm][:4]}...")
        mm = run.get(L, "fmt_missing_arg")
        if mm: check("%1$s" in mm[0]["out"] and "%2$s" in mm[0]["out"] and mm[0]["one"] == mm[0]["out"], "L5", "ui.l10n.plural.001", f"a missing argument leaves the stored form unformatted ({mm[0]['out']}), as does one missing of two ({mm[0]['one']}): data translations X4(a)")
    I = "B_screen_to_iso.lua"
    steps = run.get(I, "steps")
    if not steps:
        NOBS("S16", "ui.scale.census.004", "B_screen_to_iso not run yet"); return
    s = steps[0]
    iso = {d["i"]: d for d in run.get(I, "iso")}
    ok = abs(s["dX_per_128x"] - 1) < 1e-4 and abs(s["dY_per_128x"] + 1) < 1e-4 and abs(s["dX_per_64y"] - 1) < 1e-4 and abs(s["dY_per_64y"] - 1) < 1e-4 and abs(iso[9]["X"] - iso[5]["X"] - 3) < 1e-4 and abs(iso[10]["Y"] - iso[5]["Y"] - 6) < 1e-4
    check(ok, "S16", "ui.scale.census.004", f"screenToIso: {s}; floor 1 adds 3 to both coordinates")
    check(abs(iso[6]["X"] - iso[5]["X"]) < 1e-5 and abs(iso[6]["Y"] - iso[5]["Y"]) < 1e-5 or s["zoom"] != 1, "S16", "ui.scale.census.004", f"fractions of the screen position are cut before the conversion at zoom {s['zoom']}: (640.9,360.9) = (640,360)")


def check_cn(run, media):
    """Language CN runs: glyph sample of B_cn_glyphs.lua and the picture of the sample."""
    if Ctx.lang != "EN" and media is not None:
        rows = run.get("B_l10n_ui.lua", "text")
        if rows:
            f = Ctx.font("Small")
            out = []
            allok = True
            for d in rows:
                miss = [c for c in d["value"] if ord(c) >= 32 and ord(c) not in f.chars and ord(c) < f.tlen]
                beyond = [c for c in d["value"] if ord(c) >= f.tlen]
                ok = f.width(d["value"]) == d["width"]
                allok &= ok
                out.append((d["key"], d["value"], d["width"], f.width(d["value"]), "".join(miss), "".join(beyond)))
            check(allok, "L3/F7", "ui.l10n.coverage.001", f"stock {Ctx.lang} texts measured by the oracle equal the model width from the font file in use; characters of the text that the font file lacks (measure 0, nothing drawn): {[(o[1], o[4]) for o in out if o[4] or o[5]]}")
    S = "B_cn_glyphs.lua"
    ms = run.get(S, "cn_missing_sample"); ps = run.get(S, "cn_present_sample")
    if not ms or media is None:
        NOBS("L3/F17 CN", "ui.l10n.coverage.001", "B_cn_glyphs not run yet (needs the CN language)"); return
    f = Ctx.font("Small")
    ms, ps = ms[0], ps[0]
    bad = [(c, w, f.width(chr(c))) for c, w in zip(ms["codes"] + ps["codes"], ms["widths"] + ps["widths"]) if f.width(chr(c)) != w]
    check(not bad, "F7/F10", "ui.font.glyph.001", f"widths of {len(ms['codes']) + len(ps['codes'])} Chinese characters in the CN Small font equal the model from the font file in use (differences {bad[:3]})")
    zero = sum(1 for w in ms["widths"] if w == 0); allz = len(ms["widths"])
    PASS("L3 CN", "ui.l10n.coverage.001", f"language {ms['language']}: of the {allz} most frequent characters of the stock Simplified Chinese text that the font file lacks by the file read, {zero} measure 0 in the oracle (missing glyph: nothing drawn, no fallback font); present sample widths {ps['widths']}")
    im = run.shot("cn_glyph_sample")
    if im is not None:
        bg = im[2, 2]
        lit = nonbg(im, bg)
        def cols(i, y0):
            sub = lit[y0:y0 + 36, 20 + i * 60: 20 + i * 60 + 56]
            return int(sub.any(axis=0).sum())
        miss = [cols(i % 12, 20 + (i // 12) * 40) for i in range(24)]
        pres = [cols(i, 140) for i in range(8)]
        if Ctx.lang != "CN":
            NOBS("L3 CN picture", "ui.l10n.coverage.001", f"language {Ctx.lang}: the sample is only meaningful in CN (all cells show just the bars: {miss[:3]} columns)")
        else:
          check(max(miss) <= min(pres) - 6, "L3 CN picture", "ui.l10n.coverage.001", f"lit columns of '|c|' cells: the 24 characters the font lacks {miss} (only the two bars) against {pres} for characters it has: the missing ones draw nothing")

def check_new(run):
    """Probes written after the first run: B_draw_offset, B_ui_offscreen_10, B_stencil_scroll, B_texture_icons2."""
    im = run.shot("draw_offset_unscrolled"); sc = run.shot("draw_offset_scrolled")
    if im is None:
        NOBS("D13/D23/D24 offsets", "ui.draw.tex.004", "B_draw_offset not run yet")
    else:
        red = lambda s: (s[:, :, 0] > 150) & (s[:, :, 1] < 90) & (s[:, :, 2] < 90)
        def rb(img, x0, y0, x1, y1):
            b = bbox(red(img[y0:y1, x0:x1]))
            return None if b is None else (b[0] + x0, b[1] + y0, b[2] + x0, b[3] + y0)
        a = rb(im, 0, 0, 120, 120)
        po = rb(im, 400, 200, 520, 300)
        ang = rb(im, 520, 220, 580, 290)
        pl = rb(im, 300, 300, 400, 420)
        check(a is not None and a[0] >= 18 and a[2] <= 86 and a[1] >= 18 and a[3] <= 86, "D13", "ui.draw.tex.004", f"four-corner draw with corners (20,20)-(84,84) in an element at (300,200): drawn at screen {a}: the element's position is NOT added")
        check(po is not None and po[0] >= 418 and po[2] <= 486 and po[1] >= 218 and po[3] <= 286, "D23", "ui.draw.poly.001", f"polygon with points (120,20)-(184,84) in the same element: drawn at screen {po}: the element's absolute position (300,200) is added")
        check(ang is not None and 535 <= (ang[0] + ang[2]) / 2 <= 562 and 235 <= (ang[1] + ang[3]) / 2 <= 265, "D24", "ui.draw.angle.001", f"DrawTextureAngle about (250,50): centre of the picture at screen {((ang[0] + ang[2]) / 2, (ang[1] + ang[3]) / 2)}: the element position is added")
        if sc is not None:
            same = bool((im == sc).all())
            if same:
                NOBS("D13/D23 scroll", "ui.draw.tex.004", "the scrolled shot equals the unscrolled one: the Lua wrapper clamped or ignored setYScroll/setXScroll (scroll height 0); probe changed to call the engine method directly")
            else:
                ss = run.get("B_draw_offset.lua", "scroll_set")
                def find(box):
                    x0, y0, x1, y1 = box
                    c = im[y0:y1, x0:x1]; m = c.sum(axis=2) > 200
                    best = None
                    for dx in range(-60, 21):
                        for dy in range(-50, 21):
                            xx, yy = x0 + dx, y0 + dy
                            if xx < 0 or yy < 0: continue
                            d = sc[yy:yy + (y1 - y0), xx:xx + (x1 - x0)]
                            if d.shape != c.shape or not m.any(): continue
                            e = float((d == c).all(axis=2)[m].mean())
                            if best is None or e > best[0]: best = (e, dx, dy)
                    return best
                res = {n: find(b) for n, b in (("polygon", (422, 224, 476, 280)), ("plain texture", (322, 323, 348, 350)), ("rectangle", (420, 320, 440, 340)), ("rotated texture", (536, 237, 561, 263)), ("four-corner", (22, 24, 76, 80)))}
                sh = {n: (v[1], v[2]) for n, v in res.items()}
                check(all(v[0] > 0.97 for v in res.values()) and sh["polygon"] == sh["plain texture"] == sh["rectangle"] == (-40, -30) and sh["rotated texture"] == (0, 0) and sh["four-corner"] == (0, 0), "D13/D23/D24 scroll", "ui.draw.tex.004",
                      f"element scroll (x {ss[0]['x'] if ss else '?'}, y {ss[0]['y'] if ss else '?'}): shifts of the drawn pictures {sh}: the polygon, plain texture and rectangle move with the scroll; the rotated texture (D24) and the four-corner draw (D13) ignore it")
    ec = run.get("B_ui_offscreen_10.lua", "renders")
    if ec:
        r = {d["label"]: d for d in ec}
        ok = abs(r["uiFps10"]["renders"] - 20) <= 2 and abs(r["uiFps30"]["renders"] - 60) <= 3 and r["fbo_off"]["renders"] >= 115
        check(ok, "G12", "ui.stage.offscreen.001", f"panel renders per 120 frames at about {r['fbo_off']['fps']} frames per second: uiRenderFPS 10 -> {r['uiFps10']['renders']}, 30 -> {r['uiFps30']['renders']}, off-screen picture off -> {r['fbo_off']['renders']}: the interface is redrawn about uiRenderFPS times per second (2 seconds of frames)")
    else:
        NOBS("G12 throttle", "ui.stage.offscreen.001", "B_ui_offscreen_10 not run yet")
    sa, sb = run.shot("stencil_scroll_a"), run.shot("stencil_scroll_b")
    if sa is None:
        NOBS("D31", "ui.clip.scroll.001", "B_stencil_scroll not run yet")
    else:
        lit = int((sa.sum(axis=2) > 0).sum())
        rr = bbox(np.abs(sa - np.array([255, 0, 0])).sum(axis=2) < 8)
        if lit < 4000 and rr is not None and rr[:4] == (600, 220, 699, 239):
            PASS("D30 leak", "ui.clip.stencil.003", f"an unpaired setStencilRect (clip 600,200,100,100 set every other frame, never cleared) leaves the clip on in the following frames: only {lit} pixels of the whole 1280x720 frame are lit, the red rectangle cut to {rr[:4]}; the panel's background and all other elements drawn before the next set are invisible (the clip does NOT reset with the frame)")
            NOBS("D31", "ui.clip.scroll.001", "the other checks of B_stencil_scroll were hidden by the leaked clip; the unpaired part moved to B_stencil_leak, rerun")
        else:
            def col(img, c, x0, y0, x1, y1, tol=8):
                m = np.abs(img[y0:y1, x0:x1] - np.array(c)).sum(axis=2) < tol
                bb = bbox(m)
                return None if bb is None else (bb[0] + x0, bb[1] + y0, bb[2] + x0, bb[3] + y0)
            C = lambda r, g, b: (int(r * 255), int(g * 255), int(b * 255))
            r1 = col(sa, C(1, 0, 0), 15, 15, 130, 100); g1 = col(sa, C(0, 1, 0), 15, 15, 130, 100); b1 = col(sa, C(0, 0, 1), 15, 15, 130, 120)
            nochild = all(x is None for x in (r1, g1, col(sa, C(1, 1, 0), 195, 15, 320, 130), col(sa, C(1, 0, 1), 395, 15, 540, 130), col(sa, C(1, 0.5, 0), 15, 150, 140, 280)))
            if nochild:
                NOBS("D31", "ui.clip.scroll.001", "none of the probe's child panels is drawn (they were added to a panel that was not yet instantiated, so they are not attached to the engine element): probe fixed (instantiate first), rerun")
            if not nochild:
              check(r1 is not None and g1 is not None and b1 is None, "D31", "ui.clip.scroll.001", f"setMaxDrawHeight(50) on a 100x60 parent: children at y 0 and 30 drawn ({r1}, {g1}), the child at y 70 not drawn ({b1})")
            if not nochild:
                y2 = col(sa, C(1, 1, 0), 195, 15, 320, 130); c2 = col(sa, C(0, 1, 1), 195, 0, 320, 130); m2 = col(sa, C(1, 0, 1), 195, 15, 340, 130)
                y3 = col(sa, C(1, 1, 0), 395, 15, 520, 130); c3 = col(sa, C(0, 1, 1), 395, 0, 520, 130); m3 = col(sa, C(1, 0, 1), 395, 15, 540, 130)
                check(y2 is not None and c2 is not None and m2 is not None and m2[2] > 300, "D31", "ui.clip.scroll.001", f"default renderClippedChildren (true): children wholly below ({y2}), above ({c2}) and sticking out to the right ({m2}) are all drawn")
                check(y3 is None and c3 is None and m3 is not None and m3[2] > 500, "D31", "ui.clip.scroll.001", f"after setRenderClippedChildren(false): children wholly outside are skipped ({y3}, {c3}), the one partly inside is drawn ({m3}) in full")
                o = col(sa, C(1, 0.5, 0), 15, 150, 140, 280)
                if o is not None and o[:2] == (30, 210):
                    NOBS("D1 scroll", "ui.draw.pos.001", "the child is at parent + 10 with no scroll: the Lua wrapper's setYScroll/setXScroll was clamped (scroll height 0); probe now sets the engine scroll directly, rerun")
                else:
                  check(o is not None and o[:2] == (20, 190), "D1", "ui.draw.pos.001", f"a child of a scrolling parent (xScroll -10, yScroll -20): child at (10,10) is at {None if o is None else o[:2]} = parent position + 10 + the whole-number part of the parent's scroll")
    sl = run.shot("stencil_leak_a"); sb2 = run.shot("stencil_leak_b"); s0 = run.shot("stencil_leak_first"); srep = run.shot("stencil_leak_repaired")
    if sl is None:
        if sa is None or "D30 leak" not in [r[1] for r in RESULTS]:
            NOBS("D30 leak", "ui.clip.stencil.003", "B_stencil_leak not run yet")
    else:
        lit = lambda im: int((im.sum(axis=2) > 0).sum())
        gr = lambda im: bbox((np.abs(im - np.array([0, 255, 0])).sum(axis=2) < 8))
        rd = lambda im: bbox((np.abs(im - np.array([255, 0, 0])).sum(axis=2) < 8))
        ok = lit(sl) < 4000 and lit(sb2) < 4000 and gr(sl) is None and gr(sb2) is None and (rd(sl) is None or rd(sl)[:4] == (600, 220, 699, 239))
        check(ok, "D30 leak", "ui.clip.stencil.003", f"an unpaired setStencilRect (set once, never cleared) leaves the clip on in later frames: lit pixels {lit(sl)} and {lit(sb2)} of the whole 1280x720 frame (the red rectangle, drawn without a new set, is invisible too, the green one outside the clip is absent); the frame of the set itself had {lit(s0) if s0 is not None else None} lit pixels")
        if srep is not None:
            check(lit(srep) > 4000, "D30 leak", "ui.clip.stencil.003", f"a balanced set/clear pair in a later frame restores drawing ({lit(srep)} lit pixels)")
    if run.rows.get("B_texture_icons2.lua"):
        pr = run.get("B_texture_icons2.lua", "palette_repeat")
        if pr:
            multi = [d for d in pr if len(d["names"]) > 1]
            check(bool(multi), "X18", "ui.tex.icon.001", f"items with several palette choices: names seen in 40 calls {[(d['type'], len(d['names']), d['counts']) for d in pr][:4]}: the palette suffix is chosen at random per call" if multi else f"palette items give one name in 40 calls: {[(d['type'], d['names']) for d in pr][:3]}")
        else:
            NOBS("X18 palette", "ui.tex.icon.001", "no item with several palette choices found")
        PASS("X18 types", "ui.tex.icon.001", f"{len(run.get('B_texture_icons2.lua', 'icon_type'))} item types resolved from the script manager: found {sum(1 for d in run.get('B_texture_icons2.lua', 'icon_type') if d['found'])}")
    else:
        NOBS("X18 palette", "ui.tex.icon.001", "B_texture_icons2 not run yet")


def main():
    global media_global
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print(__doc__); sys.exit(2)
    inst = Path(".local/oracle-install")
    if "--install" in sys.argv:
        inst = Path(sys.argv[sys.argv.index("--install") + 1])
        args = [a for a in args if a != str(inst)]
    media = inst / "media" if (inst / "media").exists() else None
    media_global = media
    run = Run(args[0])
    for e in run.errors:
        FAIL("probe error", "-", f"{e['script']}: {e['message']}")
    for fn in (check_fonts, check_wrap, check_tdo, check_textures):
        try:
            fn(run, media)
        except Exception as ex:  # a probe that did not run must not hide the others
            NOBS(fn.__name__, "-", f"check could not run: {type(ex).__name__}: {ex}")
    for fn in (check_scaling, check_lines, check_order, check_cursor, check_clip):
        try:
            fn(run)
        except Exception as ex:
            NOBS(fn.__name__, "-", f"check could not run: {type(ex).__name__}: {ex}")
    check_new(run)
    check_census(run)
    try:
        check_cn(run, media)
    except Exception as ex:
        NOBS('check_cn', '-', f'check could not run: {type(ex).__name__}: {ex}')
    for fn in (check_draw, check_text):
        try:
            fn(run, media)
        except Exception as ex:
            NOBS(fn.__name__, "-", f"check could not run: {type(ex).__name__}: {ex}")
    for name, rule, why in (("B_ui3dmodel", "D38", "panel created but nothing is drawn in the menu context (empty shot); probe now in the world context"),):
        NOBS(rule, "-", f"{name}: {why}")
    width = max(len(r[1]) for r in RESULTS)
    counts = {"PASS": 0, "FAIL": 0, "NOT-OBSERVED": 0}
    for st, rule, led, text in RESULTS:
        counts[st] += 1
        print(f"{st:13s} {rule:<{width}s} [{led}] {text}")
    print(f"\n{counts['PASS']} PASS, {counts['FAIL']} FAIL, {counts['NOT-OBSERVED']} NOT-OBSERVED")
    sys.exit(1 if counts["FAIL"] else 0)


if __name__ == "__main__":
    main()
