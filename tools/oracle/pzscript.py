#!/usr/bin/env python3
"""Reference reader for the item script text format, written from spec/data/item-scripts.md (observations only).

It exists so oracle tools (the key/property map generator) can read the install's scripts without a second copy of
the format rules in each tool. It is NOT the engine's parser and does not replace the spec; it implements only the
rules the spec states for item blocks (comments, block structure, entries, merging of repeated definitions).
Python 3.11+, standard library only.
"""
import os
import re

# Item keys whose repeated definitions accumulate instead of replacing (spec rule data.items.override.001).
UNION_KEYS = {"tags", "categories"}
APPEND_KEYS = {"evolvedrecipe"}


class Block:
    """A block: kind, name (rest of the header), entries as (key, value) in order, and child blocks."""

    def __init__(self, kind, name):
        self.kind, self.name = kind, name
        self.entries = []
        self.children = []


def strip_comments(text):
    """Remove /* */ comments innermost first; an opener without a closer stays in the text as plain characters."""
    out, pos = [], 0
    while True:
        end = text.find("*/", pos)
        if end < 0:
            out.append(text[pos:])
            return "".join(out)
        start = text.rfind("/*", pos, end)
        if start < 0:                       # a closer with no opener is plain text
            out.append(text[pos:end + 2])
            pos = end + 2
            continue
        text = text[:start] + text[end + 2:]
        pos = min(pos, start)


def split_header(header):
    """(kind, name) of a block header: the kind runs to the first space or tab, the name is the trimmed rest."""
    m = re.match(r"([^ \t]*)[ \t]*(.*)$", header.strip(), re.S)
    return m.group(1), m.group(2).strip()


def parse_entry(text):
    """(key, value) of one comma-delimited entry; None when blank. A piece list without '=' gives (text, None)."""
    if not text.strip():
        return None
    parts = text.split("=")
    while len(parts) > 1 and parts[-1] == "":
        parts.pop()
    if len(parts) < 2:
        return text.strip(), None
    return parts[0].strip(), parts[1].strip()


def parse_body(text, pos, block):
    """Parse the inside of a block starting at pos; returns the position after its closing brace."""
    buf, n = "", len(text)
    while pos < n:
        c = text[pos]
        if c == "{":
            kind, name = split_header(buf)
            child = Block(kind, name)
            pos = parse_body(text, pos + 1, child)
            block.children.append(child)
            buf = ""
            continue
        if c == "}":
            add_entry(block, buf)
            return pos + 1
        if c == "," and block.kind != "module":
            add_entry(block, buf)
            buf = ""
        else:
            buf += c
        pos += 1
    raise EOFError("unterminated block " + block.kind + " " + block.name)


def add_entry(block, text):
    if block.kind == "module":
        return
    entry = parse_entry(text)
    if entry:
        block.entries.append(entry)


def parse_file(text):
    """Top-level module blocks of one script file. EOFError: the engine abandons the rest of the file."""
    text = strip_comments(text.replace("\r", ""))
    modules, buf, pos, n = [], "", 0, len(text)
    while pos < n:
        c = text[pos]
        if c == "{":
            kind, name = split_header(buf)
            block = Block(kind, name)
            pos = parse_body(text, pos + 1, block)
            if kind == "module":
                modules.append(block)
            buf = ""
            continue
        buf = "" if c == "}" else buf + c
        pos += 1
    return modules


def script_files(root):
    """Relative paths (lowercased, for ordering) and full paths of every .txt under root, in load order."""
    files = []
    for dp, _, fs in os.walk(root):
        for f in fs:
            if f.endswith(".txt"):
                full = os.path.join(dp, f)
                files.append((os.path.relpath(full, root).lower(), full))
    return sorted(files)


def item_definitions(root):
    """{full type: [Block, ...]} for every item definition under root, definitions in load order."""
    found = {}
    for _, full in script_files(root):
        with open(full, encoding="latin-1") as fh:
            text = fh.read()
        try:
            modules = parse_file(text)
        except EOFError:
            continue
        for module in modules:
            for block in module.children:
                if block.kind == "item":
                    found.setdefault(module.name + "." + block.name, []).append(block)
    return found


def merged_entries(definitions):
    """{lowercase key: value} after applying the merge rules over the definitions in order."""
    merged = {}
    for block in definitions:
        for key, value in block.entries:
            k = key.lower()
            if value is None:
                continue
            if k in UNION_KEYS and k in merged:
                merged[k] = merged[k] + ";" + value
            elif k in APPEND_KEYS and k in merged:
                merged[k] = merged[k] + ";" + value
            else:
                merged[k] = value
    return merged
