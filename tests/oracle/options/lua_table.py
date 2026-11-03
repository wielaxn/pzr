"""Tiny reader for the Lua table files of the options (SandboxVars presets, spawn points).

Handles: optional `return` or `Name =` prefix, nested { } tables, `key = value` and `[ "key" ] = value` entries,
numbers, quoted strings, true/false, `--` comments (line and block) and trailing commas. Not a Lua interpreter."""
import re

TOKEN = re.compile(r'''\s*(?:(--\[\[.*?\]\])|(--[^\n]*)|("(?:[^"\\]|\\.)*")|('(?:[^'\\]|\\.)*')|(-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)|([A-Za-z_][A-Za-z_0-9]*)|(.))''', re.S)


def tokens(text):
    pos = 0
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m or m.end() == pos:
            break
        pos = m.end()
        block, line, dq, sq, num, name, sym = m.groups()
        if block or line:
            continue
        if dq is not None or sq is not None:
            raw = (dq or sq)[1:-1]
            yield ("str", re.sub(r'\\(.)', r'\1', raw))
        elif num is not None:
            yield ("num", float(num) if re.search(r'[.eE]', num) else int(num))
        elif name is not None:
            yield ("name", name)
        elif sym is not None and sym.strip():
            yield ("sym", sym)


def parse_table(text):
    toks = list(tokens(text))
    i = 0
    while i < len(toks) and toks[i] != ("sym", "{"):
        i += 1

    def table(i):
        assert toks[i] == ("sym", "{")
        i += 1
        result, auto = {}, 1
        while toks[i] != ("sym", "}"):
            key = None
            if toks[i][0] == "name" and toks[i + 1] == ("sym", "="):
                key = toks[i][1]
                i += 2
            elif toks[i] == ("sym", "["):
                key = toks[i + 1][1]
                assert toks[i + 2] == ("sym", "]") and toks[i + 3] == ("sym", "=")
                i += 4
            value, i = val(i)
            if key is None:
                key, auto = auto, auto + 1
            result[key] = value
            if toks[i] == ("sym", ",") or toks[i] == ("sym", ";"):
                i += 1
        return result, i + 1

    def val(i):
        kind, v = toks[i]
        if (kind, v) == ("sym", "{"):
            return table(i)
        if kind == "name" and v in ("true", "false"):
            return v == "true", i + 1
        if kind == "name" and v == "nil":
            return None, i + 1
        if kind == "name" and toks[i + 1] == ("sym", "("):   # a call: skipped, kept as its name
            depth, j = 0, i + 1
            while True:
                if toks[j] == ("sym", "("):
                    depth += 1
                elif toks[j] == ("sym", ")"):
                    depth -= 1
                    if depth == 0:
                        return v + "()", j + 1
                j += 1
        if kind == "sym" and v == "-" and toks[i + 1][0] == "num":
            return -toks[i + 1][1], i + 2
        return v, i + 1

    return table(i)[0]
