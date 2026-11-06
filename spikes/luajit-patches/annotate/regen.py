#!/usr/bin/env python3
"""Rebuilds the LuaJIT patch series with the project's marking convention (crates/lua/luajit-patches/README.md).

Every patch gets a header block in its preface and every logical change in the patched source gets a `pzr:` comment.
The behaviour of the series does not change: only comment lines and the preface are added. Nothing is edited by hand
at hunk level: the annotations live in `stages/NNNN.toml` (one file per patch), and this script derives every patch
again from them.

How it works (the same `patch -p1` that crates/lua/build.rs and spikes/luajit-patches/build.sh use):

  1. input tree: the pinned LuaJIT source with the patches found in --patches applied in order. Annotated or not.
  2. plain tree: after each patch, the files it touches with every `pzr:` comment and file header removed. The diff of
     the plain tree before and after one stage is the plain patch of that stage (so the script starts from either an
     unannotated series or an annotated one, and gives the same result).
  3. annotated tree: each file a stage touches is its new plain text plus the marks of the previous stage, moved to where their
     line went (a line diff of the plain text before and after), plus the stage's own marks; no `patch` runs on marked text,
     so a comment can never make a later patch fail. The new patch is the header block followed by `git diff` of that stage.
     Later stages therefore apply to the annotated state, and no hunk offset is edited by hand.

Usage (from anywhere):
  regen.py [--patches DIR] [--work DIR] [--out DIR] [--only NNNN ...] [--install] [--readme] [--require-all]
           [--strict-coverage] [--reference-tree DIR]

  --patches DIR      the series to start from (default: crates/lua/luajit-patches). 0047 and later are not touched
                     unless --last is given a higher number.
  --last NNNN        the last patch to process (default 0046)
  --work DIR         scratch directory (default .local/spikes/luajit-patches/annotate-work)
  --out DIR          where the new patches are written (default WORK/out)
  --install          copy them over crates/lua/luajit-patches and spikes/luajit-patches/patches
  --readme           regenerate the patch index table of crates/lua/luajit-patches/README.md
  --require-all      fail when a stage has no stages/NNNN.toml or its header is incomplete
  --strict-coverage  fail when a change group has no `pzr:` comment within 25 lines above it
  --build            also compile the annotated tree (make, static)
  --reference-tree D a tree that must equal the final annotated tree once every `pzr:` comment is stripped
                     (the pinned source with the old, unannotated series applied)

stages/NNNN.toml:

  [header]
  title    = "one line"
  summary  = "the WHY in one line (for the README table)"
  ids      = ["spec/lua-vm/table-keys.md K3", "ledger lua.vm.table.keys.001", "probe k01"]
  origin   = "clean"                      # or "ported", as in the ledger
  why      = \"\"\"...\"\"\"                   # the game-VM behaviour it reproduces, measured by the oracle
  what     = \"\"\"...\"\"\"                   # files and functions touched, one sentence each
  effects  = \"\"\"...\"\"\"                   # what changes for scripts and for the JIT
  risks    = \"\"\"...\"\"\"                   # x86-64 only, interpreter versus compiled, anything not reproduced
  tests    = ["patch_keys.lua.in", "probe battery"]

  [[comment]]
  file   = "luajit2/src/lj_tab.c"
  anchor = "a substring of one line of the file after this patch"   # the comment goes directly above that line
  text   = "what and why in a few words"      # the script writes `pzr: <text>; patch NNNN`
  after  = "optional substring: search for the anchor only below the first line that has it"
  nth    = 1                                  # optional: which matching line (1-based) when several match
  style  = "auto"                             # auto | c | dasc | hash | trail (end of the anchor line)

  [[newfile]]
  file = "luajit2/src/lj_fdlibm.c"
  text = "what this file is, where it comes from, its licence"    # a block comment on top of the file
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PINNED = "luajit-src-210.7.4+c6ffc14"
PATCH_DIRS = [ROOT / "crates/lua/luajit-patches", ROOT / "spikes/luajit-patches/patches"]
README = ROOT / "crates/lua/luajit-patches/README.md"
GIT = ["git", "-c", "core.autocrlf=false", "-c", "user.name=regen", "-c", "user.email=regen@localhost", "-c", "commit.gpgsign=false"]
COMMENT_WIDTH = 104
HEADER_FIELDS = ["title", "summary", "ids", "origin", "why", "what", "effects", "risks", "tests"]
COVERAGE_LINES = 25

# --- removing the marks -------------------------------------------------------------------------------------------

BLOCK_COMMENT = re.compile(r"^[ \t]*/\* pzr:.*?\*/[ \t]*\n", re.S | re.M)
LINE_COMMENT = re.compile(r"^[ \t]*(?:\|// pzr:|# pzr:|-- pzr:|// pzr:)[^\n]*\n", re.M)
TRAILING_COMMENT = re.compile(r"[ \t]*/\* pzr:(?:(?!\*/)[^\n])*\*/")


def strip_marks(text):
    """The text without any `pzr:` comment: the state the series had before it was annotated."""
    text = BLOCK_COMMENT.sub("", text)
    text = LINE_COMMENT.sub("", text)
    return TRAILING_COMMENT.sub("", text)


# --- small helpers ------------------------------------------------------------------------------------------------


def rd(path):
    """Text of a file with every byte kept (no newline translation, no decoding failure)."""
    return Path(path).read_bytes().decode("utf-8", "surrogateescape")


def wr(path, text):
    Path(path).write_bytes(text.encode("utf-8", "surrogateescape"))


def run(cmd, cwd, check=True, **kw):
    done = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True, **kw)
    if check and done.returncode != 0:
        sys.exit(f"command failed in {cwd}: {' '.join(map(str, cmd))}\n{done.stdout}{done.stderr}")
    return done


def pinned_source():
    override = os.environ.get("PZ_LUAJIT_SRC")
    if override:
        return Path(override)
    found = sorted(Path.home().glob(f".cargo/registry/src/*/{PINNED}"))
    if not found:
        sys.exit(f"{PINNED} not found in the cargo registry: run `cargo fetch` or set PZ_LUAJIT_SRC")
    return found[0]


def fresh_tree(dest, source):
    """The tree build.rs makes: luajit2/ plus luajit2/.relver."""
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(source / "luajit2", dest / "luajit2")
    shutil.copy(source / "luajit_relver.txt", dest / "luajit2/.relver")
    run(["chmod", "-R", "u+w", str(dest)], ROOT)


def apply_patch(tree, patch_file, fuzz, label):
    """`patch -p1`, as the build applies it. Fuzz above the allowed level or a reject stops the run."""
    done = run(["patch", "-p1", f"-F{fuzz}", "--no-backup-if-mismatch", "-i", str(patch_file)], tree, check=False)
    rejects = [p for p in tree.rglob("*.rej")]
    if done.returncode != 0 or rejects:
        sys.exit(f"{label} did not apply cleanly:\n{done.stdout}{done.stderr}\nrejects: {rejects}")
    return done.stdout


def touched_files(patch_text):
    return re.findall(r"^diff --git a/(\S+) b/\S+$", patch_text, re.M)


def git_commit_all(tree, message):
    run(GIT + ["add", "-A"], tree)
    run(GIT + ["commit", "-q", "--allow-empty", "-m", message], tree)


def stage_number(name):
    return int(name[:4])


# --- the header block of a patch ----------------------------------------------------------------------------------


def wrap_field(label, text, width=100):
    lead = f"{label:<9}"
    body = " ".join(str(text).split())
    return textwrap.fill(body, width=width, initial_indent=lead, subsequent_indent=" " * 9)


def header_block(number, header):
    missing = [f for f in HEADER_FIELDS if not header.get(f)]
    if missing:
        sys.exit(f"stage {number:04d}: header lacks {missing}")
    if header["origin"] not in ("clean", "ported"):
        sys.exit(f"stage {number:04d}: origin must be clean or ported")
    ids = "; ".join(header["ids"])
    tests = "; ".join(header["tests"])
    title = f"pzr LuaJIT patch {number:04d}: {header['title']}"
    lines = [title, "=" * len(title), ""]
    lines += [
        wrap_field("WHY", header["why"]),
        "",
        wrap_field("WHAT", header["what"]),
        "",
        wrap_field("EFFECTS", header["effects"]),
        "",
        wrap_field("RISKS", header["risks"]),
        "",
        wrap_field("ORIGIN", header["origin"]),
        "",
        wrap_field("IDS", ids),
        "",
        wrap_field("TESTS", tests),
        "",
        "(Everything above this line is the patch's own text: patch(1) and git apply skip it. Added or changed source",
        "lines carry a `pzr:` comment naming this patch; the convention is in crates/lua/luajit-patches/README.md.)",
        "",
    ]
    text = "\n".join(lines) + "\n"
    for line in text.splitlines():
        if re.match(r"^(diff |--- |\+\+\+ |@@|Index:|\*\*\*|\d+(,\d+)?[acd]\d)", line):
            sys.exit(f"stage {number:04d}: header line would look like diff text to patch: {line!r}")
    return text


# --- inserting comments -------------------------------------------------------------------------------------------


def width_of(text):
    return len(text.expandtabs(8))


def wrap_keep_patch(text, room):
    """textwrap.wrap that never splits `patch NNNN` over two lines."""
    glued = re.sub(r"patch (\d{4})", "patch\u00a0\\1", text)
    return [p.replace("\u00a0", " ") for p in textwrap.wrap(glued, width=room)]


def c_comment(indent, text, number):
    body = f"pzr: {text.rstrip('.')}; patch {number:04d}"
    one = f"{indent}/* {body} */"
    if width_of(one) <= COMMENT_WIDTH:
        return [one]
    room = COMMENT_WIDTH - width_of(indent) - 3
    parts = wrap_keep_patch(body, room)
    out = [f"{indent}/* {parts[0]}"]
    out += [f"{indent}** {p}" for p in parts[1:]]
    out.append(f"{indent}*/")
    return out


def prefixed_comment(prefix, indent, text, number):
    """Line comments repeat `pzr:` on every line, so that removing the marks is a line-wise rule."""
    body = f"{text.rstrip('.')}; patch {number:04d}"
    room = COMMENT_WIDTH - width_of(indent) - len(prefix) - len(" pzr: ")
    return [f"{indent}{prefix} pzr: {p}" for p in wrap_keep_patch(body, room)]


def choose_style(file, line, style):
    if style != "auto":
        return style
    if file.endswith(".dasc") and line.lstrip().startswith("|"):
        return "dasc"
    if Path(file).name.startswith("Makefile"):
        return "hash"
    return "c"


def indent_of(line):
    return line[: len(line) - len(line.lstrip(" \t"))]


def find_line(lines, spec, file, number):
    """Index of the line a [[comment]] anchors to. Lines that are marks are never matched."""
    anchor = spec["anchor"]
    start = 0
    if "after" in spec:
        hits = [i for i, l in enumerate(lines) if spec["after"] in l]
        if not hits:
            sys.exit(f"stage {number:04d}: {file}: `after` text not found: {spec['after']!r}")
        start = hits[0] + 1
    hits = [i for i in range(start, len(lines)) if anchor in lines[i]]
    nth = spec.get("nth")
    if nth:
        if len(hits) < nth:
            sys.exit(f"stage {number:04d}: {file}: anchor {anchor!r} has only {len(hits)} matching lines, nth={nth}")
        return hits[nth - 1]
    if len(hits) != 1:
        shown = [f"{i + 1}: {lines[i].strip()[:70]}" for i in hits[:6]]
        sys.exit(f"stage {number:04d}: {file}: anchor {anchor!r} matches {len(hits)} lines (need exactly 1; "
                 f"add `after` or `nth`):\n  " + "\n  ".join(shown))
    return hits[0]


def comment_lines(file, line, spec, number):
    text = spec["text"].strip()
    if "pzr:" in text or "*/" in text or "\n" in text:
        sys.exit(f"stage {number:04d}: bad comment text {text!r}")
    style = choose_style(file, line, spec.get("style", "auto"))
    indent = indent_of(line)
    if style == "c":
        return c_comment(indent, text, number)
    if style == "dasc":
        return prefixed_comment("|//", line[: line.index("|")], text, number)
    if style == "hash":
        return prefixed_comment("#", indent, text, number)
    sys.exit(f"stage {number:04d}: unknown style {style}")


# --- marks as data: split a file into its plain lines and its marks, and join them again -------------------------


def split_marks(text):
    """(plain lines, marks). A mark is {"idx": plain line index, "kind": "above" | "trail", "lines"/"text"/"pos"}.

    "above" marks are whole comment lines that sit directly above plain line idx; "trail" marks end a line.
    join_marks(*split_marks(t)) == t, and the plain lines are the file without any mark."""
    plain, marks = [], []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        head = line.lstrip()
        if head.startswith("/* pzr:"):
            block = [line]
            while "*/" not in block[-1]:
                i += 1
                block.append(lines[i])
            marks.append({"idx": len(plain), "kind": "above", "lines": block})
        elif head.startswith(("|// pzr:", "# pzr:", "-- pzr:", "// pzr:")):
            marks.append({"idx": len(plain), "kind": "above", "lines": [line]})
        else:
            m = TRAILING_COMMENT.search(line)
            if m:
                marks.append({"idx": len(plain), "kind": "trail", "text": m.group(0), "pos": m.start()})
                line = line[: m.start()] + line[m.end():]
            plain.append(line)
        i += 1
    return plain, marks


def join_marks(plain, marks):
    above, trail = {}, {}
    for m in marks:
        (above if m["kind"] == "above" else trail).setdefault(m["idx"], []).append(m)
    out = []
    for i, line in enumerate(plain):
        for m in above.get(i, []):
            out.extend(m["lines"])
        for m in sorted(trail.get(i, []), key=lambda t: -t["pos"]):
            line = line[: m["pos"]] + m["text"] + line[m["pos"]:]
        out.append(line)
    return "\n".join(out)


def mark_text(m):
    return "\n".join(m["lines"]) if m["kind"] == "above" else m["text"]


def diff_hunks(old_lines, new_lines, scratch):
    """Hunks (old start, old count, new start, new count), 0-based, of the line diff between two versions."""
    a, b = scratch / "old.txt", scratch / "new.txt"
    wr(a, "\n".join(old_lines))
    wr(b, "\n".join(new_lines))
    out = run(["git", "diff", "--no-index", "--no-renames", "-U0", str(a), str(b)], scratch, check=False).stdout
    hunks = []
    for line in out.splitlines():
        m = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line)
        if m:
            oa, ob = int(m.group(1)), int(m.group(2) if m.group(2) is not None else 1)
            na, nb = int(m.group(3)), int(m.group(4) if m.group(4) is not None else 1)
            hunks.append((oa if ob == 0 else oa - 1, ob, na if nb == 0 else na - 1, nb))
    return hunks


def remap_marks(marks, hunks):
    """Move marks to where their plain line went. Returns (marks, notes). A mark above a line the stage changed
    stays above the first new line of the change (and is reported); one above a deleted line is dropped (reported)."""
    moved, notes = [], []
    for m in marks:
        delta, target, status = 0, None, "same"
        for os_, ob, ns, nb in hunks:
            if m["idx"] < os_:
                break
            if m["idx"] < os_ + ob:
                target, status = (ns if nb else None), "changed"
                break
            delta += nb - ob
        if status == "same":
            target = m["idx"] + delta
        if target is None:
            notes.append(("deleted line", m))
            continue
        if status == "changed":
            notes.append(("changed line", m))
        moved.append(dict(m, idx=target))
    return moved, notes


def drop_marks(marks, spec, number):
    """A [[drop]] entry: remove the one earlier mark that contains the given text."""
    hits = [m for m in marks if spec["contains"] in mark_text(m)]
    if len(hits) != 1:
        sys.exit(f"stage {number:04d}: {spec['file']}: drop {spec['contains']!r} matches {len(hits)} marks (need 1)")
    marks.remove(hits[0])


def new_marks(plain, specs, number, file):
    """The marks a stage's [[comment]] entries ask for, anchored on the plain lines."""
    marks = []
    for spec in specs:
        index = find_line(plain, spec, file, number)
        if spec.get("style") == "trail":
            text = spec["text"].strip()
            if "pzr:" in text or "*/" in text:
                sys.exit(f"stage {number:04d}: bad comment text {text!r}")
            line = plain[index]
            if line.rstrip().endswith("\\"):
                pos = len(line.rstrip()[:-1].rstrip())
                marks.append({"idx": index, "kind": "trail", "pos": pos, "text": f" /* pzr: {text}; patch {number:04d} */"})
            else:
                marks.append({"idx": index, "kind": "trail", "pos": len(line),
                              "text": f"  /* pzr: {text.rstrip('.')}; patch {number:04d} */"})
        else:
            marks.append({"idx": index, "kind": "above", "lines": comment_lines(file, plain[index], spec, number)})
    return marks


def file_header_mark(spec, number):
    text = spec["text"].strip()
    if "pzr:" in text or "*/" in text:
        sys.exit(f"stage {number:04d}: bad file header text")
    room = COMMENT_WIDTH - 3
    if Path(spec["file"]).name.startswith("Makefile"):
        lines = [f"# pzr: {p}" for p in wrap_keep_patch(f"{text.rstrip('.')}; patch {number:04d}", room - 5)]
    else:
        parts = wrap_keep_patch(f"pzr: {text.rstrip('.')}; patch {number:04d}", room)
        lines = [f"/* {parts[0]}"] + [f"** {p}" for p in parts[1:]] + ["*/"]
    return {"idx": 0, "kind": "above", "lines": lines}


def annotate_file(ann, plain, file, stage, number, scratch):
    """Bring one file of the annotated tree to this stage. Returns the number of marks added."""
    target = ann / file
    new_path = plain / file
    if not new_path.exists():
        if target.exists():
            target.unlink()
        return 0
    p_new = rd(new_path)
    old = run(GIT + ["show", f"HEAD~1:{file}"], plain, check=False)
    if target.exists() and old.returncode == 0:
        plain_old, marks = split_marks(rd(target))
        if "\n".join(plain_old) != old.stdout:
            sys.exit(f"stage {number:04d}: {file}: annotated file is not the plain file plus marks")
        for spec in stage.get("drop", []):
            if spec["file"] == file:
                drop_marks(marks, spec, number)
        marks, notes = remap_marks(marks, diff_hunks(old.stdout.split("\n"), p_new.split("\n"), scratch))
        for why, m in notes:
            print(f"  note {number:04d}: {file}: earlier mark above a {why} ({mark_text(m).splitlines()[0].strip()[:70]})")
    else:
        marks = []
    plain_new = p_new.split("\n")
    added = new_marks(plain_new, [s for s in stage.get("comment", []) if s["file"] == file], number, file)
    headers = [file_header_mark(s, number) for s in stage.get("newfile", []) if s["file"] == file]
    marks = headers + marks + added
    added = headers + added
    target.parent.mkdir(parents=True, exist_ok=True)
    wr(target, join_marks(plain_new, marks))
    return len(added)


# --- checks -------------------------------------------------------------------------------------------------------


def coverage_gaps(ann, number):
    """Change groups of the stage (git diff -U0 of the last commit) with no `pzr:` line within COVERAGE_LINES above."""
    diff = run(GIT + ["diff", "--no-renames", "-U0", "HEAD~1", "HEAD"], ann).stdout
    gaps = []
    file = None
    for line in diff.splitlines():
        if line.startswith("+++ b/"):
            file = line[6:]
            lines = rd(ann / file).split("\n")
        elif line.startswith("@@") and file:
            m = re.match(r"@@ -\S+ \+(\d+)(?:,(\d+))? @@", line)
            start, count = int(m.group(1)), int(m.group(2) if m.group(2) is not None else 1)
            if count == 0:
                start += 1
            lo = max(0, start - 1 - COVERAGE_LINES)
            hi = start - 1 + max(count, 1)
            if not any("pzr:" in l for l in lines[lo:hi]):
                gaps.append(f"{file}:{start} ({count} lines)")
    return gaps


def check_plain(ann, plain, files, number):
    for file in files:
        a, p = ann / file, plain / file
        if p.exists() != a.exists():
            sys.exit(f"stage {number:04d}: {file} exists on one side only")
        if p.exists() and strip_marks(rd(a)) != rd(p):
            sys.exit(f"stage {number:04d}: {file}: annotated file differs from the plain file once marks are stripped")


# --- the README table ---------------------------------------------------------------------------------------------

INDEX_START = "<!-- patch-index:start (generated by spikes/luajit-patches/annotate/regen.py --readme; edit stages/*.toml) -->"
INDEX_END = "<!-- patch-index:end -->"


def index_table(stages):
    rows = ["| Patch | Title | Why, in one line | Spec, probe and ledger ids | Origin | Guarded by |", "|---|---|---|---|---|---|"]
    for number, stage in sorted(stages.items()):
        h = stage["header"]
        rows.append(
            f"| `{number:04d}` | {h['title']} | {' '.join(h['summary'].split())} | {'; '.join(h['ids'])} | {h['origin']} | "
            f"{'; '.join(h['tests'])} |"
        )
    return "\n".join(rows)


def write_readme(stages):
    text = README.read_text()
    block = f"{INDEX_START}\n{index_table(stages)}\n{INDEX_END}"
    if INDEX_START in text and INDEX_END in text:
        head, rest = text.split(INDEX_START, 1)
        _, tail = rest.split(INDEX_END, 1)
        text = head + block + tail
    else:
        marker = "## The reason in one paragraph"
        section = f"## Patch index\n\nOne row per patch (generated from the headers; the long table under \"The patches\" below has the detail).\n\n{block}\n\n"
        text = text.replace(marker, section + marker, 1)
    README.write_text(text)


# --- main ---------------------------------------------------------------------------------------------------------


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--patches", type=Path, default=PATCH_DIRS[0])
    ap.add_argument("--work", type=Path, default=ROOT / ".local/spikes/luajit-patches/annotate-work")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--last", type=int, default=46)
    ap.add_argument("--only", nargs="*", type=int, help="process only these stages' annotations (others pass through plain)")
    ap.add_argument("--install", action="store_true")
    ap.add_argument("--readme", action="store_true")
    ap.add_argument("--require-all", action="store_true")
    ap.add_argument("--strict-coverage", action="store_true")
    ap.add_argument("--reference-tree", type=Path)
    ap.add_argument("--build", action="store_true", help="also compile the annotated tree (make, static, no JIT disabled)")
    args = ap.parse_args()

    args.work = args.work.resolve()
    args.patches = args.patches.resolve()
    out = (args.out or args.work / "out").resolve()
    patches = sorted(p for p in args.patches.glob("[0-9][0-9][0-9][0-9]-*.patch") if stage_number(p.name) <= args.last)
    names = [p.name for p in patches]
    if not patches:
        sys.exit("no patches found")
    source = pinned_source()
    inp, plain, ann = args.work / "input", args.work / "plain", args.work / "ann"
    for tree in (inp, plain, ann):
        fresh_tree(tree, source)
    for tree in (plain, ann):
        run(GIT + ["init", "-q"], tree)
        git_commit_all(tree, "pristine")
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    stages = {}
    total_comments = total_newfiles = 0
    gap_report = []
    for patch in patches:
        number = stage_number(patch.name)
        text = rd(patch)
        files = touched_files(text)
        # 1. the input tree, 2. the plain tree with the marks removed
        apply_patch(inp, patch, 2, f"input {patch.name}")
        for file in files:
            src, dst = inp / file, plain / file
            dst.parent.mkdir(parents=True, exist_ok=True)
            if src.exists():
                wr(dst, strip_marks(rd(src)))
            elif dst.exists():
                dst.unlink()
        git_commit_all(plain, patch.name)
        base = run(GIT + ["diff", "--no-renames", "HEAD~1", "HEAD"], plain).stdout
        base_file = args.work / "base" / patch.name
        base_file.parent.mkdir(exist_ok=True)
        wr(base_file, base)
        # 3. the annotated tree: each touched file is its new plain text plus the marks of the previous stage, moved to
        #    where their lines went (no `patch` run on marked text), plus this stage's own marks
        stage_file = HERE / "stages" / f"{number:04d}.toml"
        stage = {}
        if stage_file.is_file() and (args.only is None or number in args.only):
            stage = tomllib.loads(stage_file.read_text())
            stages[number] = stage
        elif args.require_all:
            sys.exit(f"missing {stage_file}")
        spec_files = {s["file"] for key in ("comment", "newfile", "drop") for s in stage.get(key, [])}
        written = 0
        for file in sorted(set(files) | spec_files):
            written += annotate_file(ann, plain, file, stage, number, args.work)
        total_comments += len(stage.get("comment", []))
        total_newfiles += len(stage.get("newfile", []))
        git_commit_all(ann, patch.name)
        check_plain(ann, plain, files, number)
        body = run(GIT + ["diff", "--no-renames", "HEAD~1", "HEAD"], ann).stdout
        header = header_block(number, stage["header"]) if "header" in stage else ""
        wr(out / patch.name, header + body)
        gaps = coverage_gaps(ann, number)
        if gaps:
            gap_report.append((number, gaps))
        print(f"{patch.name}: {written} marks, {len(gaps)} change groups without a mark")

    for number, gaps in gap_report:
        print(f"  coverage gaps in {number:04d}: " + "; ".join(gaps))
    print(f"{len(patches)} patches, {total_comments} comments, {total_newfiles} new-file headers, "
          f"{sum(len(g) for _, g in gap_report)} uncovered change groups")
    if args.strict_coverage and gap_report:
        sys.exit("uncovered change groups")

    verify_series(out, names, source, ann, plain, args)
    if args.install:
        for directory in PATCH_DIRS:
            for name in names:
                shutil.copy(out / name, directory / name)
        print("installed into", ", ".join(str(d.relative_to(ROOT)) for d in PATCH_DIRS))
    if args.readme:
        write_readme(stages)
        print("README table written")


def tree_differences(a, b):
    done = run(["diff", "-r", "-q", str(a), str(b), "-x", ".git"], ROOT, check=False)
    return done.stdout.strip()


def verify_series(out, names, source, ann, plain, args):
    """The new series, applied with exactly the build's tool and no fuzz, must give the annotated tree; with the
    marks stripped it must give the tree of the series we started from (plus, if given, the reference tree)."""
    check = args.work / "check"
    fresh_tree(check, source)
    for name in names:
        apply_patch(check, out / name, 0, f"new {name}")
    diffs = tree_differences(check, ann)
    if diffs:
        sys.exit("the new series does not give the annotated tree:\n" + diffs)
    stripped = args.work / "stripped"
    if stripped.exists():
        shutil.rmtree(stripped)
    shutil.copytree(check, stripped)
    for path in stripped.rglob("*"):
        if path.is_file() and ".git" not in path.parts:
            original = rd(path)
            marked = strip_marks(original)
            if marked != original:
                wr(path, marked)
    diffs = tree_differences(stripped, plain)
    if diffs:
        sys.exit("with the marks stripped the new series differs from the plain tree:\n" + diffs)
    print("proof: the new series applied with patch -F0 equals the annotated tree; with the marks stripped it equals the plain tree")
    if args.build:
        built = args.work / "built"
        if built.exists():
            shutil.rmtree(built)
        shutil.copytree(check / "luajit2", built)
        done = run(["make", "-e", "-j3", "BUILDMODE=static", "XCFLAGS=-fPIC", "TARGET_SYS=Linux"], built / "src", check=False)
        if done.returncode != 0:
            sys.exit("the annotated tree does not compile:\n" + "\n".join(
                l for l in (done.stdout + done.stderr).splitlines() if "error" in l or "***" in l)[:4000])
        print("proof: the annotated tree compiles")
    if args.reference_tree is not None:
        diffs = tree_differences(stripped, args.reference_tree)
        if diffs:
            sys.exit("with the marks stripped the new series differs from the reference tree:\n" + diffs)
        print("proof: ... and the reference tree", args.reference_tree)


if __name__ == "__main__":
    main()
