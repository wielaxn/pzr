"""Generic block reader for the entity and UI skin scripts (rules of spec/data/craft-recipes.md P1 and
script-kinds.md S10), written from the spec; used by the checkers in this directory. Python 3.11+, stdlib only."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzscript  # noqa: E402


class Block:
    def __init__(self, header):
        self.header = header.strip()
        parts = self.header.split(None, 1)
        self.type = parts[0] if parts else ""
        self.id = parts[1].strip() if len(parts) > 1 else ""
        self.elements = []   # ("value", text) or ("block", Block) in order

    @property
    def values(self):
        return [e[1] for e in self.elements if e[0] == "value"]

    @property
    def children(self):
        return [e[1] for e in self.elements if e[0] == "block"]

    def kv(self):
        """(key, value) of each entry, split at the first '=' ; both trimmed ; entries without '=' give (text, '')."""
        out = []
        for v in self.values:
            if "=" in v:
                k, val = v.split("=", 1)
                out.append((k.strip(), val.strip()))
            else:
                out.append((v.strip(), ""))
        return out


def parse_block(text, pos, block):
    buf = []
    n = len(text)
    while pos < n:
        c = text[pos]
        if c == "{":
            child = Block("".join(buf))
            pos = parse_block(text, pos + 1, child)
            block.elements.append(("block", child))
            buf = []
            pos += 1  # the character after a nested block's closing brace is skipped
            continue
        if c == "}":
            return pos + 1
        if c == ",":
            entry = "".join(buf)
            if entry.strip():
                block.elements.append(("value", entry))
            buf = []
        else:
            buf.append(c)
        pos += 1
    return pos


def parse_text(text):
    text = pzscript.strip_comments(text.replace("\r", ""))
    root = Block("")
    parse_block(text, 0, root)
    return root


def top_blocks(path_text, kind=None):
    """Blocks inside `module X { }` wrappers of one file: [(module, Block)]."""
    root = parse_text(path_text)
    out = []
    for b in root.children:
        if b.type == "module":
            for c in b.children:
                if kind is None or c.type.lower() == kind.lower():
                    out.append((b.id, c))
    return out
