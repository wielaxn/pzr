#!/usr/bin/env python3
"""Static scan of Lua source for the features where the game's VM differs from stock Lua 5.1.

Roadmap step 2.6. The input is read as data (the user's install and the installed Workshop mods); the output is
counts, file paths, line numbers and category names only. No source text is written to the output.

Usage:
    python3 -I scan_lua_usage.py <out_dir> shipped=<lua_dir> mods=<workshop_dir>

Writes <out_dir>/static_scan.json (all counters) and <out_dir>/static_scan_sites.tsv (one line per flagged site:
group, context, path, line, category). Heuristics are listed in the findings note; they are regex and token
based, with no type information, so every count is a candidate count.
"""
import hashlib
import json
import os
import re
import sys
from collections import Counter, defaultdict

# ---------------------------------------------------------------------------------------------- lexing

NAME_RE = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
NUM_RE = re.compile(r"0[xX][0-9a-fA-F]+|\d+\.?\d*(?:[eE][+-]?\d+)?[A-Za-z_]*|\.\d+(?:[eE][+-]?\d+)?[A-Za-z_]*")
LONG_OPEN = re.compile(r"\[(=*)\[")


def strip_source(text):
    """Returns (code, strings). Comments are removed, each string literal becomes "@<index>" and its
    text is kept in `strings`. Newlines are preserved so line numbers stay valid."""
    out = []
    strings = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == "-" and text.startswith("--", i):
            m = LONG_OPEN.match(text, i + 2)
            if m:
                close = "]" + m.group(1) + "]"
                j = text.find(close, m.end())
                j = n if j < 0 else j + len(close)
                out.append("\n" * text.count("\n", i, j))
                i = j
            else:
                j = text.find("\n", i)
                i = n if j < 0 else j
            continue
        if c == '"' or c == "'":
            j = i + 1
            buf = []
            while j < n and text[j] != c and text[j] != "\n":
                if text[j] == "\\" and j + 1 < n:
                    buf.append(text[j : j + 2])
                    j += 2
                else:
                    buf.append(text[j])
                    j += 1
            strings.append("".join(buf))
            out.append('"@%d"' % (len(strings) - 1))
            i = j + 1
            continue
        if c == "[":
            m = LONG_OPEN.match(text, i)
            if m:
                close = "]" + m.group(1) + "]"
                j = text.find(close, m.end())
                body = text[m.end() : (n if j < 0 else j)]
                j = n if j < 0 else j + len(close)
                strings.append(body)
                out.append('"@%d"' % (len(strings) - 1) + "\n" * body.count("\n"))
                i = j
                continue
        out.append(c)
        i += 1
    return "".join(out), strings


TOKEN_RE = re.compile(
    r'"@\d+"|[A-Za-z_][A-Za-z_0-9]*|0[xX][0-9a-fA-F]+|\d+\.?\d*(?:[eE][+-]?\d+)?[A-Za-z_]*|\.\d+(?:[eE][+-]?\d+)?[A-Za-z_]*'
    r"|\.\.\.|\.\.|==|~=|<=|>=|::|\n|[^\s]"
)


def tokenize(code):
    """Returns parallel lists: tokens and their 1-based line numbers (newline tokens removed)."""
    toks, lines = [], []
    line = 1
    for m in TOKEN_RE.finditer(code):
        t = m.group(0)
        if t == "\n":
            line += 1
        else:
            toks.append(t)
            lines.append(line)
    return toks, lines


# ---------------------------------------------------------------------------------------------- blocks

OPENERS = {"function", "if", "do"}  # `for`/`while` own a `do`


def match_end(toks, i):
    """toks[i] is the token after `do` of a loop (start of the body). Returns the index of the matching
    `end` (the body is toks[i:end])."""
    depth = 1
    n = len(toks)
    while i < n:
        t = toks[i]
        if t in OPENERS or t == "repeat":
            depth += 1
        elif t == "end" or t == "until":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n


def match_paren(toks, i):
    """toks[i] is `(`; returns the index of the matching `)`."""
    depth = 0
    n = len(toks)
    while i < n:
        if toks[i] == "(":
            depth += 1
        elif toks[i] == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n


# ---------------------------------------------------------------------------------------------- loop analysis

APPEND_CALLS = {"insert", "add", "addAll", "push", "append", "addToList"}
UI_CALLS = {
    "addOption", "addSubMenu", "addChild", "addItem", "addTab", "addSpecialOption", "addOptionOnTop",
    "addButtonSection", "setSubMenu", "addObject", "addElement", "addLine", "addEntry", "addRadio",
    "addTickBox", "addCombo", "addMenu", "createMenu", "addColumn", "addDefaultOption",
}
OUTPUT_CALLS = {"print", "writeLog", "log", "writeLine", "write", "debugPrint", "DebugLog", "addLineInChat"}
RANDOM_CALLS = {"ZombRand", "ZombRandFloat", "ZombRandBetween", "ABS_RAND", "random"}


def classify_body(toks, lo, hi, key_vars, val_vars):
    """Categories of effects in toks[lo:hi] whose result depends on the iteration order."""
    cats = set()
    body = toks[lo:hi]
    nb = len(body)
    for j, t in enumerate(body):
        nxt = body[j + 1] if j + 1 < nb else ""
        prev = body[j - 1] if j > 0 else ""
        if t in APPEND_CALLS and nxt == "(" and prev in (".", ":"):
            cats.add("append")
        elif t in UI_CALLS and nxt == "(":
            cats.add("ui")
        elif t in OUTPUT_CALLS and nxt == "(":
            cats.add("output")
        elif t in RANDOM_CALLS and nxt == "(":
            cats.add("random")
        elif t == "concat" and nxt == "(" and prev == ".":
            cats.add("concat")
        elif t == "[" and j + 3 < nb and body[j + 1] == "#" and "]" in body[j + 2 : j + 8]:
            # t[#x + 1] = ... appends
            k = j
            depth = 0
            while k < nb:
                if body[k] == "[":
                    depth += 1
                elif body[k] == "]":
                    depth -= 1
                    if depth == 0:
                        break
                k += 1
            if k + 1 < nb and body[k + 1] == "=":
                cats.add("append")
        elif t == "..":
            # accumulate: name = name .. ... (look back two tokens for `=` and the same name)
            if j >= 3 and body[j - 2] == "=" and body[j - 3] == body[j - 1] and NAME_RE.fullmatch(body[j - 1] or ""):
                cats.add("concat")
        elif t == "break" or t == "return":
            cats.add("early_exit")
        elif t == "=" and j >= 2 and nxt and NAME_RE.fullmatch(nxt):
            # counter-indexed fill: arr[n] = ... where n is incremented in the body is caught by append below
            pass
    # counter-indexed append: `i = i + 1` together with `[i] =`
    text = " ".join(body)
    if re.search(r"\b(\w+) = \1 \+ 1\b", text) and re.search(r"\[ \w+ \] =", text):
        cats.add("append")
    return cats


FOR_IN_RE = None


def scan_loops(toks, lines, string_keyed_names):
    """Finds `for ... in pairs(x)`, `ipairs(x)`, `next, x` loops. Returns a list of dicts."""
    loops = []
    n = len(toks)
    i = 0
    while i < n:
        if toks[i] != "for":
            i += 1
            continue
        # for <names> in <explist> do
        j = i + 1
        names = []
        while j < n and toks[j] != "in" and toks[j] != "=" and j - i < 12:
            if NAME_RE.fullmatch(toks[j]):
                names.append(toks[j])
            j += 1
        if j >= n or toks[j] != "in":
            i += 1
            continue
        k = j + 1
        iterator = toks[k] if k < n else ""
        is_call = k + 1 < n and toks[k + 1] == "("
        kind = None
        expr_tokens = []
        if iterator in ("pairs", "ipairs") and is_call and (k == 0 or toks[k - 1] not in (".", ":")):
            kind = iterator
            close = match_paren(toks, k + 1)
            expr_tokens = toks[k + 2 : close]
            do_idx = close + 1
        elif iterator in ("pairs", "ipairs") and k >= 1 and toks[k - 1] == "." and toks[k - 2:k] and not is_call:
            do_idx = k
        elif iterator == "next" and k + 1 < n and toks[k + 1] == ",":
            kind = "next"
            m = k + 2
            while m < n and toks[m] != "do":
                expr_tokens.append(toks[m])
                m += 1
            do_idx = m
        elif iterator in ("pairs", "ipairs") and is_call:
            # obj.pairs(x) / table.pairs(x): the game's own iterator exports
            kind = "table." + iterator if toks[k - 1] == "." else iterator
            close = match_paren(toks, k + 1)
            expr_tokens = toks[k + 2 : close]
            do_idx = close + 1
        else:
            # some other iterator (gmatch, custom): not counted here
            i = j
            continue
        if kind is None or do_idx >= n or toks[do_idx] != "do":
            i += 1
            continue
        end = match_end(toks, do_idx + 1)
        loop_line = lines[i]
        # last identifier of the iterated expression, for the string-keyed-constructor lookup
        ident = ""
        for t in reversed(expr_tokens):
            if NAME_RE.fullmatch(t):
                ident = t
                break
        # a call as the iterated expression (`pairs(getSomething())`) is not a plain table name
        is_call_expr = len(expr_tokens) > 0 and expr_tokens[-1] == ")"
        cats = classify_body(toks, do_idx + 1, end, names[:1], names[1:2])
        # sorted afterwards: a table.sort( within the next 60 tokens after the body
        sorted_after = False
        for q in range(end, min(n, end + 60)):
            if toks[q] == "sort" and q + 1 < n and toks[q + 1] == "(":
                sorted_after = True
                break
        loops.append(
            {
                "kind": kind,
                "line": loop_line,
                "cats": cats,
                "ident": ident,
                "call_expr": is_call_expr,
                "string_keyed": ident in string_keyed_names and not is_call_expr,
                "sorted_after": sorted_after,
                "nvars": len(names),
            }
        )
        i += 1  # nested loops are found by continuing inside the body
    return loops


def string_keyed_constructors(toks):
    """Names assigned a table constructor whose top level has `name = value` or `["s"] = value` entries."""
    names = set()
    n = len(toks)
    i = 0
    while i < n - 2:
        if toks[i] == "=" and toks[i + 1] == "{" and i > 0 and NAME_RE.fullmatch(toks[i - 1]):
            depth = 0
            j = i + 1
            keyed = False
            while j < n:
                t = toks[j]
                if t in ("{", "(", "["):
                    depth += 1
                elif t in ("}", ")", "]"):
                    depth -= 1
                    if depth == 0:
                        break
                elif depth == 1 and t == "=" and j >= 1:
                    if NAME_RE.fullmatch(toks[j - 1]) or toks[j - 1] == "]":
                        keyed = True
                j += 1
            if keyed:
                names.add(toks[i - 1])
        i += 1
    return names


# ---------------------------------------------------------------------------------------------- counters

FORMAT_SPEC_RE = re.compile(r"%[-+ #0]*\d*(?:\.\d+)?([a-zA-Z%])")
NEG_NAME_RE = re.compile(r"(?i)(angle|dir|delta|diff|offset|^d[xyz]$|rot|heading|turn)")
TEXT_SOURCE_RE = re.compile(r"(getText|getRawText|getName|getDisplayName|getDescription|getTitle|getForename|getSurname|getUsername|getTooltip|getTranslated|getUIName|getDisplayCategory|getLabel|getCategory|getTextManager)")


def scan_misc(toks, lines, strings, rel, sites, group, ctx):
    """Per-file counters for everything except the pairs loops. Appends flagged sites."""
    c = Counter()
    n = len(toks)
    # innermost open bracket at each token, to tell table constructors from call argument lists
    inner_open = [""] * n
    stack = []
    for q, tk in enumerate(toks):
        if tk in ("{", "(", "["):
            stack.append(tk)
        elif tk in ("}", ")", "]") and stack:
            stack.pop()
        inner_open[q] = stack[-1] if stack else ""

    def site(i, cat):
        sites.append((group, ctx, rel, lines[i], cat))

    for i, t in enumerate(toks):
        nxt = toks[i + 1] if i + 1 < n else ""
        prev = toks[i - 1] if i > 0 else ""
        prev2 = toks[i - 2] if i > 1 else ""
        if t in ("pairs", "ipairs") and nxt == "(" and prev not in (".", ":"):
            c["call_" + t] += 1
        elif t == "pairs" and prev == "." and nxt == "(":
            c["call_table.pairs"] += 1
        # --- tostring and formatting
        if t == "tostring" and nxt == "(" and prev not in (".", ":"):
            c["tostring"] += 1
            close = match_paren(toks, i + 1)
            arg = toks[i + 2 : close]
            if arg and any(re.fullmatch(r"\d+\.?\d*", a) or a in ("#",) for a in arg) or (
                len(arg) > 1 and any(a in ("+", "-", "*", "/") for a in arg)
            ):
                c["tostring_numeric_expr"] += 1
                site(i, "tostring_numeric_expr")
        elif t == "format" and nxt == "(" and prev in (".", ":"):
            close = match_paren(toks, i + 1)
            first = toks[i + 2] if i + 2 < n else ""
            spec_text = None
            if prev == "." and prev2 == "string" and first.startswith('"@'):
                spec_text = strings[int(first[2:-1])]
            elif prev == ":" and i >= 2 and toks[i - 2].startswith('"@'):
                spec_text = strings[int(toks[i - 2][2:-1])]
            c["format_calls"] += 1
            if spec_text is not None:
                specs = [m.group(1) for m in FORMAT_SPEC_RE.finditer(spec_text) if m.group(1) != "%"]
                has_float = False
                for s in specs:
                    c["format_spec_" + s] += 1
                    if s in "feEgG":
                        has_float = True
                if "s" in specs:
                    site(i, "format_s")
                if has_float:
                    site(i, "format_float")
            else:
                c["format_nonliteral"] += 1
        # --- concatenation
        elif t == "..":
            c["concat_ops"] += 1
            left, right = prev, nxt
            numeric = False
            if re.fullmatch(r"\d+\.?\d*", left or "") or re.fullmatch(r"\d+\.?\d*", right or ""):
                numeric = True
            if right == "#" or left == ")" and False:
                numeric = True
            if right == "(":
                close = match_paren(toks, i + 1)
                inner = toks[i + 2 : close]
                if any(a in ("+", "-", "*", "/", "%") for a in inner):
                    numeric = True
            if right in ("math", "tonumber") and i + 2 < n and toks[i + 2] in (".", "("):
                numeric = True
            if numeric:
                c["concat_numeric_likely"] += 1
                site(i, "concat_numeric_likely")
        # --- modulo
        elif t == "%":
            c["mod_ops"] += 1
            # right operand
            rhs = nxt
            lhs = prev
            after = toks[i + 2] if i + 2 < n else ""
            after2 = toks[i + 3] if i + 3 < n else ""
            sign_safe = False
            # `x % n == 0` / `~= 0` are sign safe; so is a plain even test `% 2 == 1` only when x >= 0.
            if rhs.isdigit() or NAME_RE.fullmatch(rhs or ""):
                if after in ("==", "~=") and after2 == "0":
                    sign_safe = True
            lhs_negative = False
            if lhs == ")":
                # find the opening paren
                depth = 0
                k = i - 1
                while k >= 0:
                    if toks[k] == ")":
                        depth += 1
                    elif toks[k] == "(":
                        depth -= 1
                        if depth == 0:
                            break
                    k -= 1
                inner = toks[k + 1 : i - 1] if k >= 0 else []
                if "-" in inner[1:] or (inner and inner[0] == "-"):
                    lhs_negative = True
                if any(NEG_NAME_RE.search(a) for a in inner if NAME_RE.fullmatch(a)):
                    lhs_negative = True
            elif lhs and NAME_RE.fullmatch(lhs) and NEG_NAME_RE.search(lhs):
                lhs_negative = True
            if rhs == "-" or (prev == "-" and prev2 in ("=", "(", ",")):
                lhs_negative = True
            if sign_safe:
                c["mod_sign_safe_zero_test"] += 1
            elif lhs_negative:
                c["mod_possibly_negative"] += 1
                site(i, "mod_possibly_negative")
            else:
                c["mod_other"] += 1
        # --- library use
        elif t in ("os", "io", "debug", "package", "coroutine", "bit", "bit32", "jit", "ffi", "utf8") and nxt == "." and prev != ".":
            member = toks[i + 2] if i + 2 < n else ""
            c["lib_%s.%s" % (t, member)] += 1
            c["lib_%s" % t] += 1
            if t in ("os", "io", "debug", "package"):
                site(i, "lib_%s.%s" % (t, member))
        elif t in ("loadstring", "load", "loadfile", "dofile", "setfenv", "getfenv", "xpcall", "collectgarbage", "rawget", "rawset", "rawequal", "newproxy", "gcinfo") and nxt == "(" and prev not in (".", ":"):
            c["fn_" + t] += 1
            if t in ("load", "loadfile", "dofile", "xpcall"):
                site(i, "fn_" + t)
        elif t == "next" and prev not in (".", ":") and (nxt == "(" or nxt == ","):
            c["fn_next"] += 1
            site(i, "fn_next")
        elif t in ("getn", "maxn", "foreach", "foreachi", "setn") and prev == "." and prev2 == "table":
            c["deprecated_table_" + t] += 1
            site(i, "deprecated_table_" + t)
        elif t == "mod" and prev == "." and prev2 == "math":
            c["deprecated_math_mod"] += 1
        elif t == "gfind" and prev == "." and prev2 == "string":
            c["deprecated_string_gfind"] += 1
        elif t == "random" and prev == "." and prev2 == "math":
            c["math_random"] += 1
            site(i, "math_random")
        elif t == "goto":
            c["goto"] += 1
        elif t in ("unpack",) and nxt == "(" and prev not in ("."):
            c["unpack"] += 1
        elif t == "select" and nxt == "(" and toks[i + 2] == '"@' + "" and False:
            pass
        # --- string functions on text
        elif t in ("len", "sub", "byte", "upper", "lower", "reverse", "char") and nxt == "(" and prev in (".", ":"):
            if prev == ":" or prev2 == "string":
                c["str_" + t] += 1
                # text source on the same line?
                line = lines[i]
                lo = i
                while lo > 0 and lines[lo - 1] == line:
                    lo -= 1
                hi = i
                while hi < n - 1 and lines[hi + 1] == line:
                    hi += 1
                if any(TEXT_SOURCE_RE.search(x) for x in toks[lo : hi + 1] if NAME_RE.fullmatch(x)):
                    c["str_%s_on_text_source" % t] += 1
                    site(i, "str_%s_on_text_source" % t)
        elif t == "#":
            # length of a likely string: `#getText(...)`, `#name` where name is text-ish is invisible without types
            if nxt and TEXT_SOURCE_RE.search(nxt):
                c["len_op_on_text_source"] += 1
                site(i, "len_op_on_text_source")
            c["len_ops"] += 1
        # --- nil holes
        elif t == "nil":
            # table constructor element nil: { ..., nil, ... }  (previous token is , or { and next is , or })
            if prev in (",", "{") and nxt in (",", "}") and inner_open[i] == "{":
                c["nil_in_constructor"] += 1
                site(i, "nil_in_constructor")
            elif prev == "=" and nxt in (";", "") or (prev == "=" and True):
                # `x[expr] = nil` where the index is numeric-looking: look back for ]
                if i >= 2 and toks[i - 2] == "]":
                    # find the matching [
                    depth = 0
                    k = i - 2
                    while k >= 0:
                        if toks[k] == "]":
                            depth += 1
                        elif toks[k] == "[":
                            depth -= 1
                            if depth == 0:
                                break
                        k -= 1
                    idx = toks[k + 1 : i - 2]
                    if idx and not (len(idx) == 1 and idx[0].startswith('"@')):
                        c["index_assign_nil_nonstring"] += 1
        # --- numeric literal suffix
        if NUM_RE.fullmatch(t or "") and re.fullmatch(r"(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?[fFdD]", t):
            c["numeric_suffix_literal"] += 1
            site(i, "numeric_suffix_literal")
    # non-ASCII in string literals
    if any(any(ord(ch) > 127 for ch in s) for s in strings):
        c["files_with_nonascii_string"] += 1
    return c


# ---------------------------------------------------------------------------------------------- driver

def context_of(path, root):
    rel = os.path.relpath(path, root).replace(os.sep, "/")
    parts = rel.split("/")
    if "media" in parts:
        k = parts.index("media")
        if k + 2 < len(parts) and parts[k + 1] == "lua" and parts[k + 2] in ("client", "server", "shared"):
            return parts[k + 2], rel
    if parts[0] in ("client", "server", "shared"):
        return parts[0], rel
    return "other", rel


def scan_file(path, group, root, agg, sites, seen_hashes, loops_out):
    with open(path, "rb") as f:
        raw = f.read()
    h = hashlib.sha1(raw).hexdigest()
    ctx, rel = context_of(path, root)
    dup = h in seen_hashes
    seen_hashes.add(h)
    text = raw.decode("utf-8", errors="replace")
    code, strings = strip_source(text)
    toks, lines = tokenize(code)
    key = (group, ctx)
    agg[key]["files"] += 1
    agg[key]["lines"] += text.count("\n") + 1
    if dup:
        agg[key]["files_duplicate_content"] += 1
        return
    agg[key]["files_unique"] += 1
    agg[key]["lines_unique"] += text.count("\n") + 1
    keyed = string_keyed_constructors(toks)
    loops = scan_loops(toks, lines, keyed)
    for lp in loops:
        c = agg[key]
        c["loop_" + lp["kind"]] += 1
        if lp["kind"] in ("pairs", "next", "table.pairs"):
            if lp["string_keyed"]:
                c["pairs_over_string_keyed_literal_name"] += 1
            if lp["call_expr"]:
                c["pairs_over_call_result"] += 1
            cats = lp["cats"] - {"early_exit"} if lp["sorted_after"] else lp["cats"]
            order_cats = {"append", "ui", "output", "concat", "random"}
            hit = cats & order_cats
            for cat in sorted(lp["cats"]):
                c["pairs_body_" + cat] += 1
            if lp["sorted_after"]:
                c["pairs_followed_by_sort"] += 1
            if hit:
                c["pairs_order_visible"] += 1
                sites.append((group, ctx, rel, lp["line"], "pairs_order_visible:" + "+".join(sorted(hit))))
                if lp["string_keyed"]:
                    c["pairs_order_visible_string_keyed"] += 1
            if "early_exit" in lp["cats"] and not hit:
                c["pairs_early_exit_only"] += 1
                sites.append((group, ctx, rel, lp["line"], "pairs_early_exit_only"))
            if not (lp["cats"] - {"early_exit"}) and not lp["cats"]:
                c["pairs_order_free_body"] += 1
    c = scan_misc(toks, lines, strings, rel, sites, group, ctx)
    agg[key].update(c)
    # per-file presence of `#` together with nil index assignment
    if c["index_assign_nil_nonstring"] and c["len_ops"]:
        agg[key]["files_with_len_and_nil_index_assign"] += 1
        sites.append((group, ctx, rel, 0, "file_len_and_nil_index_assign"))
    for lib in ("os", "io", "debug", "package", "coroutine"):
        if c["lib_" + lib]:
            agg[key]["files_using_" + lib] += 1


def main():
    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)
    roots = dict(a.split("=", 1) for a in sys.argv[2:])
    agg = defaultdict(Counter)
    sites = []
    mod_items = defaultdict(Counter)
    for group, root in roots.items():
        seen = set()
        paths = []
        for dp, dn, fn in os.walk(root):
            dn.sort()
            for f in sorted(fn):
                if f.endswith(".lua"):
                    paths.append(os.path.join(dp, f))
        for p in paths:
            before = len(sites)
            scan_file(p, group, root, agg, sites, seen, None)
            if group == "mods":
                item = os.path.relpath(p, root).split(os.sep)[0]
                for s in sites[before:]:
                    mod_items[item][s[4].split(":")[0]] += 1
                mod_items[item]["__files"] += 1
        print("scanned", group, len(paths), "files", file=sys.stderr)
    result = {"%s/%s" % k: dict(v) for k, v in sorted(agg.items())}
    # items (workshop ids) with at least one site of each category
    item_cats = Counter()
    for item, cs in mod_items.items():
        for cat in cs:
            if cat != "__files":
                item_cats[cat] += 1
    result["mods_items_with_category"] = dict(item_cats)
    result["mods_items_total"] = len(mod_items)
    with open(os.path.join(out_dir, "static_scan.json"), "w") as f:
        json.dump(result, f, indent=1, sort_keys=True)
    with open(os.path.join(out_dir, "static_scan_sites.tsv"), "w") as f:
        for s in sites:
            f.write("\t".join(str(x) for x in s) + "\n")


if __name__ == "__main__":
    main()
