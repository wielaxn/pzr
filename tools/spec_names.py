#!/usr/bin/env python3
"""Finds names of the original's own code in our docs, specs and code comments.

Specs state behaviour, not structure (docs/clean-room.md): class, method and field names from the decompiled
source do not belong in them. Names the shipped Lua itself calls (the Lua-visible API) are allowed, best inside
a "Lua-visible API" section. This tool finds game-code-style names in prose and says what each one is.

    python3 tools/spec_names.py                      write .local/reports/spec-names.md and print the totals
    python3 tools/spec_names.py --check              exit 1 when a class B name is left in docs/ or spec/
    python3 tools/spec_names.py --show B [--path G]  print every occurrence of a class (B, C, A) as file:line
    python3 tools/spec_names.py --stale              list allow-file entries that matched nothing

Tests: python3 -m unittest tests/test_spec_names.py

Scanned: docs/**/*.md (not docs/references/, which is other projects), spec/**/*.md, tools/**/README*, and the
comments (not the code) of crates/**/*.rs.

Classes
  A  Lua-visible API name: a class, member, global function or event in the generated Lua surface list
     (.local/lua-api/surface.txt). Allowed anywhere; "check placement" when it is outside the Lua-visible API
     sections, spec/lua-api, spec/lua-bridge, spec/lua-vm, docs/design/lua.md, the Lua crates and the probes.
  B  Java-internal name: a code-shaped name that nothing public defines (package-qualified names, `.java` file
     names, camelCase calls, Class.member pairs, accessor-style names, Iso* classes, m_ fields).
  C  unknown: a code-shaped name that fits no rule. Listed for a manual decision.
Not reported: names that the data defines (spec/data tables, the generated dumps under .local/golden, the
install's file names), the identifiers of our own crates and tools, and names in tools/spec_names_allow.txt.

Allow file: tools/spec_names_allow.txt, one `name reason` per line (`#` starts a comment; a name may hold `*`).

Standard library only. Reads the surface list and the dumps as data; nothing is copied from the game.
"""
import argparse
import fnmatch
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPORT = Path(".local") / "reports" / "spec-names.md"
SURFACE = Path(".local") / "lua-api" / "surface.txt"
VOCAB_CACHE = Path(".local") / "cache" / "spec_names_vocab.json"
ALLOW_FILE = Path("tools") / "spec_names_allow.txt"

DOC_ROOTS = ("docs", "spec")
SKIPPED_DOC_DIRS = ("docs/references/",)
SKIPPED_FENCE_LANGUAGES = {"rust", "rs", "sh", "bash", "zsh", "shell", "console", "toml", "python", "py", "json",
                           "yaml", "yml", "diff", "make", "dockerfile"}
GENERATED_FILE_EXTENSIONS = ("txt", "xml", "json", "lua", "tsv", "csv", "md", "rs", "py", "png", "ini", "log",
                             "jsonl", "toml", "sh", "so", "dll", "jar", "ogg", "wav", "bank", "pack", "bin",
                             "html", "yml", "yaml", "lock", "zip", "dds", "glb", "fbx", "dat", "cfg")
DUMP_KINDS = ("lua_globals", "items_dump", "recipes_dump", "scripts_dump", "fluids_dump")
PACKAGE_ROOTS = ("zombie", "java", "javax", "se", "fmod", "org", "com", "io", "sun", "jdk", "kahlua", "gnu",
                 "astar", "fmodstudio")
JAVA_CLASS_PREFIXES = ("Iso", "FBORender")
JAVA_CLASS_SUFFIXES = ("Packet", "JNI")
ACCESSOR_PREFIXES = ("get", "set", "is", "has")
EXTRA_VOCAB = "tools/spec_names_extra_vocab.txt"
LUA_API_PLACES = ("spec/lua-api/", "spec/lua-bridge/", "spec/lua-vm/", "docs/design/lua.md", "crates/libs/lua/",
                  "crates/plugins/runtime/lua/", "crates/plugins/runtime/lua_ports/", "tests/")
LUA_API_HEADING = re.compile(r"lua[- ]visible|lua api|lua surface|api surface|lua-side|lua side", re.I)
MAX_LINES_PER_CLASS_AND_FILE = {"B": 12, "C": 8, "A": 3}
CLASS_ORDER = ("B", "C", "A")

IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
TOKEN = re.compile(rf"(?<![A-Za-z0-9_]){IDENT}(?:(?:\.|::){IDENT})*")
HUMP = re.compile(r"[a-z][A-Z]|[0-9][A-Z][a-z]")
URL = re.compile(r"https?://\S+|www\.\S+")
LINK_TARGET = re.compile(r"\]\([^)]*\)")
PATHLIKE = re.compile(r"[\w.\-~]*/[\w./\-~*]*")
FILE_NAME = re.compile(rf"\b{IDENT}(?:[.\-]{IDENT})*\.(?:{'|'.join(GENERATED_FILE_EXTENSIONS)})\b")
RUN_ID = re.compile(r"\b\d{8}T\d{6}Z\b|\bT\d{6}Z\b")
PLURAL_SUFFIX = re.compile(r"\((?:s|es)\)")
JAVA_FILE = re.compile(rf"\b{IDENT}\.java\b|\*\.java\b")
PACKAGE_PATH = re.compile(r"\b(?:zombie|se/krka)/[\w/{},*.\-]*[\w/}*]")


# ---------------------------------------------------------------------------------------------------------
# Vocabularies

class Surface:
    """The Lua-visible names from the generated surface list."""

    def __init__(self):
        self.names = set()          # every class, global, function, event, member and callback word
        self.long_names = set()     # dotted class names
        self.members = defaultdict(set)   # simple class name -> member names

    def add_class(self, long_name, simple, members):
        self.long_names.add(long_name)
        self.names.add(simple)
        self.members[simple].update(members)
        self.names.update(members)

    @classmethod
    def load(cls, path):
        surface = cls()
        if not path.is_file():
            return surface
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            fields = line.split("\t")
            kind = fields[0]
            if kind == "class" and len(fields) >= 6:
                simple = fields[1].rsplit(".", 1)[-1]
                surface.add_class(fields[1], simple, [m for m in fields[5].split(",") if m])
            elif kind == "table" and len(fields) >= 4:
                members = [m.split(":")[0] for m in fields[3].split(",") if m]
                surface.add_class(fields[2], fields[1], members)
                surface.names.add(fields[1])
            elif kind == "signature" and len(fields) >= 5:
                simple = fields[1].rsplit(".", 1)[-1]
                surface.members[simple].add(fields[4])
                surface.names.add(fields[4])
            elif kind in ("function", "event") and len(fields) >= 2:
                surface.names.add(fields[1])
            elif kind == "callback" and len(fields) >= 2:
                surface.names.update(fields[1].split("."))
        return surface

    def knows_member(self, name):
        return name in self.names


def words_with_capitals(text):
    """Identifier words of a text that hold a capital letter; only these can be code-shaped names."""
    return {w for w in re.findall(IDENT, text) if any(c.isupper() for c in w) or w.startswith("m_")}


def newest_largest(paths):
    paths = [p for p in paths if p.is_file()]
    return max(paths, key=lambda p: (p.stat().st_size, p.name), default=None)


def data_sources(root):
    """The files whose words count as data vocabulary: committed tables, dumps, file names of the install."""
    tables = sorted((root / "spec" / "data").glob("*.tsv"))
    dumps = []
    for kind in DUMP_KINDS:
        picked = newest_largest((root / ".local" / "golden" / kind).glob("*/snapshots.jsonl"))
        if picked:
            dumps.append(picked)
    return tables + dumps


INSTALL_DATA_EXTENSIONS = (".txt", ".xml")
INSTALL_SKIPPED_DIRS = ("lua", "luaexamples")


def install_data_files(root):
    """Text and XML data files of the install (scripts, animation sets, clothing, radio, tile tables)."""
    media = root / ".local" / "oracle-install" / "media"
    if not media.is_dir():
        return []
    files = []
    for entry in sorted(media.iterdir()):
        if entry.name in INSTALL_SKIPPED_DIRS:
            continue
        candidates = entry.rglob("*") if entry.is_dir() else [entry]
        files += [p for p in candidates if p.suffix.lower() in INSTALL_DATA_EXTENSIONS and p.is_file()]
    return files


def install_file_stems(root):
    media = root / ".local" / "oracle-install" / "media"
    if not media.is_dir():
        return set()
    stems = {path.name.split(".")[0] for path in media.rglob("*")}
    return {s for s in stems if any(c.isupper() for c in s)}


def load_data_vocab(root):
    sources = data_sources(root) + install_data_files(root)
    signature = [[str(p), p.stat().st_mtime_ns, p.stat().st_size] for p in sources]
    cache = root / VOCAB_CACHE
    try:
        cached = json.loads(cache.read_text())
        if cached["signature"] == signature:
            return set(cached["words"])
    except (OSError, ValueError, KeyError):
        pass
    words = set()
    for path in sources:
        words |= words_with_capitals(path.read_text(encoding="utf-8", errors="replace"))
    words |= install_file_stems(root)
    if (root / ".local").is_dir():
        cache.parent.mkdir(parents=True, exist_ok=True)
        cache.write_text(json.dumps({"signature": signature, "words": sorted(words)}))
    return words


def rust_comments_and_identifiers(text):
    """Split Rust source into comment text by line and the identifiers of the code (strings left out)."""
    comments, idents = [], set()
    i, n, line = 0, len(text), 1
    code_start = 0

    def flush_code(end):
        idents.update(re.findall(IDENT, text[code_start:end]))

    while i < n:
        ch = text[i]
        two = text[i:i + 2]
        if ch == "\n":
            line += 1
            i += 1
        elif two == "//":
            end = text.find("\n", i)
            end = n if end < 0 else end
            flush_code(i)
            comments.append((line, text[i + 2:end]))
            i = code_start = end
        elif two == "/*":
            flush_code(i)
            start_line, depth, j = line, 1, i + 2
            while j < n and depth:
                if text[j:j + 2] == "/*":
                    depth, j = depth + 1, j + 2
                elif text[j:j + 2] == "*/":
                    depth, j = depth - 1, j + 2
                else:
                    line += text[j] == "\n"
                    j += 1
            for k, part in enumerate(text[i + 2:j - 2].split("\n")):
                comments.append((start_line + k, part))
            i = code_start = j
        elif ch == '"' or (ch == "r" and re.match(r'r#*"', text[i:i + 8])):
            flush_code(i)
            i, line = skip_rust_string(text, i, line)
            code_start = i
        elif ch == "'":
            flush_code(i)
            i = skip_rust_char_or_lifetime(text, i)
            code_start = i
        else:
            i += 1
    flush_code(n)
    return comments, idents


def skip_rust_string(text, i, line):
    if text[i] == "r":
        hashes = len(re.match(r"r(#*)\"", text[i:i + 70]).group(1))
        closer = '"' + "#" * hashes
        end = text.find(closer, i + 2 + hashes)
        end = len(text) if end < 0 else end + len(closer)
        return end, line + text.count("\n", i, end)
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    end = min(j + 1, len(text))
    return end, line + text.count("\n", i, end)


def skip_rust_char_or_lifetime(text, i):
    if text[i + 1:i + 2] == "\\":
        end = text.find("'", i + 2)
        return len(text) if end < 0 else end + 1
    if text[i + 2:i + 3] == "'":
        return i + 3
    return i + 1


def load_extra_vocab(root):
    """Names of our own that no Rust file defines now: a committed list, so that the check stays stable when a name leaves the code."""
    try:
        lines = (root / EXTRA_VOCAB).read_text(encoding="utf-8").splitlines()
    except OSError:
        return set()
    return {line.strip() for line in lines if line.strip() and not line.startswith("#")}


def load_own_vocab(root):
    """Identifiers of our crates, xtask, tools and tests: our own names, never the original's."""
    words = set()
    for folder in ("crates", "xtask"):
        for path in (root / folder).rglob("*.rs"):
            if "/target/" in path.as_posix():
                continue
            _, idents = rust_comments_and_identifiers(path.read_text(encoding="utf-8", errors="replace"))
            words |= idents
    words |= load_extra_vocab(root)
    for path in [*(root / "tools").rglob("*.py"), *(root / "tests").rglob("*.py")]:
        words.update(re.findall(rf"(?:def|class)\s+({IDENT})", path.read_text(encoding="utf-8", errors="replace")))
    return {w for w in words if any(c.isupper() for c in w)}


class Allow:
    def __init__(self, entries):
        self.exact = {}
        self.globs = []
        self.used = set()
        for name, reason in entries:
            if "*" in name:
                self.globs.append((name, reason))
            else:
                self.exact[name] = reason

    @classmethod
    def load(cls, path):
        entries = []
        if path.is_file():
            for raw in path.read_text(encoding="utf-8").splitlines():
                line = raw.strip()
                if not line or line.startswith("#"):
                    continue
                name, _, reason = line.partition(" ")
                entries.append((name, reason.strip()))
        return cls(entries)

    def allows(self, name):
        if name in self.exact:
            self.used.add(name)
            return True
        for pattern, _ in self.globs:
            if fnmatch.fnmatchcase(name, pattern):
                self.used.add(pattern)
                return True
        return False

    def unused(self):
        """Entries that matched nothing in the scan: candidates to delete from the allow file."""
        names = list(self.exact) + [pattern for pattern, _ in self.globs]
        return sorted(set(names) - self.used)


def load_own_files(root):
    """Paths of our own Rust files, relative to the repository: a path in prose that ends like one of them names our file, not the original's."""
    return {path.relative_to(root).as_posix() for path in (root / "crates").rglob("*.rs") if "/target/" not in path.as_posix()}


class Vocabulary:
    def __init__(self, surface, data, own, allow, own_files=frozenset()):
        self.surface, self.data, self.own, self.allow = surface, data, own, allow
        self.own_files = own_files

    def names_our_file(self, path):
        tail = "/" + path.lstrip("./")
        return any(("/" + name).endswith(tail) for name in self.own_files)

    @classmethod
    def load(cls, root):
        return cls(Surface.load(root / SURFACE), load_data_vocab(root), load_own_vocab(root),
                   Allow.load(root / ALLOW_FILE), load_own_files(root))

    def is_ours_or_allowed(self, word):
        return self.allow.allows(word) or word in self.own

    def is_known_non_game(self, word):
        return self.is_ours_or_allowed(word) or word in self.data


# ---------------------------------------------------------------------------------------------------------
# Classifying one token

def is_code_shaped(part, head_of_dotted, before_paren):
    """Whether a word looks like a name from code rather than an English word."""
    if HUMP.search(part):
        return True
    if part.startswith("m_") and len(part) > 2:
        return True
    capitalised_word = part[0].isupper() and any(c.islower() for c in part[1:])
    return capitalised_word and (head_of_dotted or before_paren)


def classify_part(part, vocab, previous, before_paren, in_dotted):
    """Class of one word: None when it is not a game-code name, else 'A', 'B' or 'C'.

    `previous` is the dotted word before this one when that was itself a game-code name.
    """
    if vocab.is_ours_or_allowed(part):
        return None
    if previous is None and not is_code_shaped(part, in_dotted, before_paren):
        return None
    if part in vocab.surface.names:
        return "A"
    if part in vocab.data:
        return None
    if previous is not None:
        return "B"
    return guess_unknown(part, before_paren)


def has_java_class_shape(word):
    """Iso* and FBORender* class names, and compound names ending in Packet or JNI."""
    for prefix in JAVA_CLASS_PREFIXES:
        if word.startswith(prefix) and len(word) > len(prefix) and word[len(prefix)].isupper():
            return True
    for suffix in JAVA_CLASS_SUFFIXES:
        if word.endswith(suffix) and len(word) > len(suffix) and HUMP.search(word[:-len(suffix)] + "x"):
            return True
    return False


def guess_unknown(word, before_paren):
    if has_java_class_shape(word) or before_paren:
        return "B"
    for prefix in ACCESSOR_PREFIXES:
        if word.startswith(prefix) and len(word) > len(prefix) and word[len(prefix)].isupper():
            return "B"
    return "C"


def worst(classes):
    classes = [c for c in classes if c]
    for wanted in CLASS_ORDER:
        if wanted in classes:
            return wanted
    return None


def classify_token(token, vocab, before_paren):
    """Class of a dotted or plain token: package names, class.member pairs and single words."""
    if vocab.is_ours_or_allowed(token) or ("." in token and token in vocab.data):
        return None
    if "." in token and token.split(".")[0] in PACKAGE_ROOTS and token.count(".") >= 2:
        return "A" if token in vocab.surface.long_names else "B"
    parts = re.split(r"\.|::", token)
    classes = []
    previous = None
    for index, part in enumerate(parts):
        last = index == len(parts) - 1
        kind = classify_part(part, vocab, previous, before_paren and last, len(parts) > 1 and index == 0)
        classes.append(kind)
        previous = part if kind else None
    return worst(classes)


# ---------------------------------------------------------------------------------------------------------
# Reading the files

class Unit:
    """One line of prose or comment with the heading chain it sits under."""

    def __init__(self, path, line, text, headings):
        self.path, self.line, self.text, self.headings = path, line, text, headings


def markdown_units(rel, text):
    fence_language = None
    headings = []
    for number, raw in enumerate(text.splitlines(), 1):
        fence = re.match(r"\s*(```+|~~~+)\s*([\w+-]*)", raw)
        if fence:
            fence_language = None if fence_language is not None else fence.group(2).lower()
            continue
        if fence_language is not None and fence_language in SKIPPED_FENCE_LANGUAGES:
            continue
        heading = re.match(r"(#{1,6})\s+(.*)", raw) if fence_language is None else None
        if heading:
            level = len(heading.group(1))
            headings = [h for h in headings if h[0] < level] + [(level, heading.group(2))]
        yield Unit(rel, number, raw, [h[1] for h in headings])


def rust_units(rel, text):
    comments, _ = rust_comments_and_identifiers(text)
    for number, comment in comments:
        yield Unit(rel, number, comment, [])


def candidate_files(root):
    for top in DOC_ROOTS:
        for path in sorted((root / top).rglob("*.md")):
            rel = path.relative_to(root).as_posix()
            if not rel.startswith(SKIPPED_DOC_DIRS):
                yield rel, path
    for path in sorted((root / "tools").rglob("README*")):
        yield path.relative_to(root).as_posix(), path
    for top in ("crates",):
        for path in sorted((root / top).rglob("*.rs")):
            if "/target/" not in path.as_posix():
                yield path.relative_to(root).as_posix(), path


def units_of(rel, path):
    text = path.read_text(encoding="utf-8", errors="replace")
    return rust_units(rel, text) if rel.endswith(".rs") else markdown_units(rel, text)


def clean_line(text):
    for pattern in (URL, LINK_TARGET, RUN_ID):
        text = pattern.sub(" ", text)
    paths = list(PACKAGE_PATH.finditer(text))
    inside = lambda m: any(p.start() <= m.start() and m.end() <= p.end() for p in paths)
    java_files = [m.group(0) for m in JAVA_FILE.finditer(text) if not inside(m)] + [m.group(0) for m in paths]
    text = FILE_NAME.sub(" ", PATHLIKE.sub(" ", text))
    return text, java_files


def occurrences(unit, vocab):
    """Yield (class, token) for each game-code-style name on a line."""
    text, java_files = clean_line(unit.text)
    for name in java_files:
        if not vocab.is_known_non_game(name) and not vocab.names_our_file(name):
            yield "B", name
    for match in TOKEN.finditer(text):
        token = match.group(0)
        if match.start() > 0 and text[match.start() - 1] in "-/$":
            continue
        before_paren = text[match.end():match.end() + 1] == "(" and not PLURAL_SUFFIX.match(text, match.end())
        kind = classify_token(token, vocab, before_paren)
        if kind:
            yield kind, token


def allowed_place(rel, headings):
    if rel.startswith(LUA_API_PLACES) or "/examples/" in rel or "/probe" in rel:
        return True
    return any(LUA_API_HEADING.search(h) for h in headings)


class Finding:
    def __init__(self, kind, token, path, line, text, outside):
        self.kind, self.token, self.path, self.line, self.text = kind, token, path, line, text.strip()
        self.outside = outside


def scan(root, vocab, only_path=None):
    findings = []
    for rel, path in candidate_files(root):
        if only_path and not fnmatch.fnmatch(rel, only_path):
            continue
        for unit in units_of(rel, path):
            for kind, token in occurrences(unit, vocab):
                outside = kind == "A" and not allowed_place(rel, unit.headings)
                findings.append(Finding(kind, token, rel, unit.line, unit.text, outside))
    return findings


# ---------------------------------------------------------------------------------------------------------
# Output

def counts_by_file(findings):
    table = defaultdict(Counter)
    for f in findings:
        table[f.path][f.kind] += 1
    return table


def totals_line(findings):
    counts = Counter(f.kind for f in findings)
    outside = sum(1 for f in findings if f.outside)
    return f"B {counts['B']}   C {counts['C']}   A {counts['A']} (A outside the allowed places: {outside})"


def render_report(findings):
    out = ["# Names of the original's code in docs, specs and comments", "",
           "Made by `tools/spec_names.py`. Not committed.", "", totals_line(findings), ""]
    table = counts_by_file(findings)
    out += ["## Counts per file", "", "| file | B | C | A | A outside |", "|---|---|---|---|---|"]
    outside_by_file = Counter(f.path for f in findings if f.outside)
    for path in sorted(table, key=lambda p: (-table[p]["B"], -table[p]["C"], p)):
        c = table[path]
        out.append(f"| {path} | {c['B']} | {c['C']} | {c['A']} | {outside_by_file[path]} |")
    out += ["", "## Lines", ""]
    by_file = defaultdict(list)
    for f in findings:
        by_file[f.path].append(f)
    for path in sorted(by_file, key=lambda p: (-table[p]["B"], -table[p]["C"], p)):
        out.append(f"### {path}")
        for kind in CLASS_ORDER:
            picked = [f for f in by_file[path] if f.kind == kind and (kind != "A" or f.outside)]
            cap = MAX_LINES_PER_CLASS_AND_FILE[kind]
            for f in picked[:cap]:
                out.append(f"- {kind} `{f.token}` line {f.line}: {f.text[:160]}")
            if len(picked) > cap:
                out.append(f"- {kind}: {len(picked) - cap} more")
        out.append("")
    return "\n".join(out)


def token_summary(findings, kind):
    counter = Counter(f.token for f in findings if f.kind == kind)
    return ", ".join(f"{t} x{n}" for t, n in counter.most_common(40))


def run_check(findings, excluded):
    bad = [f for f in findings if f.kind == "B" and f.path.startswith(DOC_ROOTS_PREFIX)
           and not f.path.startswith(tuple(excluded))]
    for f in bad:
        print(f"{f.path}:{f.line}: B {f.token}: {f.text[:120]}")
    print(f"{len(bad)} class B name(s) in docs/ and spec/")
    return 1 if bad else 0


DOC_ROOTS_PREFIX = tuple(f"{r}/" for r in DOC_ROOTS)


def main(argv=None, root=ROOT):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--check", action="store_true", help="exit 1 on any class B name in docs/ or spec/")
    parser.add_argument("--show", choices=CLASS_ORDER, help="print every occurrence of one class")
    parser.add_argument("--path", help="only files matching this glob (repository-relative)")
    parser.add_argument("--exclude", action="append", default=[], help="path prefix left out of --check")
    parser.add_argument("--summary", choices=CLASS_ORDER, help="print the most frequent tokens of one class")
    parser.add_argument("--stale", action="store_true", help="list allow-file entries that matched nothing")
    parser.add_argument("--no-report", action="store_true")
    args = parser.parse_args(argv)
    vocab = Vocabulary.load(root)
    findings = scan(root, vocab, args.path)
    if args.stale:
        print("\n".join(vocab.allow.unused()))
    if args.show:
        for f in findings:
            if f.kind == args.show:
                print(f"{f.path}:{f.line}: {f.token}: {f.text[:140]}")
    if args.summary:
        print(token_summary(findings, args.summary))
    if args.check:
        return run_check(findings, args.exclude)
    if not args.no_report and not args.path:
        report = root / REPORT
        report.parent.mkdir(parents=True, exist_ok=True)
        report.write_text(render_report(findings), encoding="utf-8")
    print(totals_line(findings))
    return 0


if __name__ == "__main__":
    sys.exit(main())
