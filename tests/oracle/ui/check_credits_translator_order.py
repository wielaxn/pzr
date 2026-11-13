#!/usr/bin/env python3
"""GL2 checker: the order in which the credits screen lists the translator languages (spec/ui/credits.md CR5).

The rule under test (CR5a to CR5e): the screen walks a table that keeps insertion order, and the table is filled by
visiting the sub-folders of the install's `media/lua/shared/Translate` in the order the operating system's directory
listing returns them (no sorting). A folder is skipped when it is not a language, is the default language (EN) or has
an empty translator text; the key is the language's display name; a second folder with the same display name keeps
the first one's position and takes the later list.

What it does:
  1. rule self-tests on synthetic folders (skips, duplicate display name, listing order followed);
  2. applies the rule to the install's Translate folder and compares with the stock order read from one or more
     oracle runs of the `credits_glyphs` probe (`.local/ui/credits_glyphs-*/mod_output.jsonl`, the `headings` list);
  3. informational: shows that the order follows the file system, by listing a copy of the folder names made in a
     system temp directory (another file system), which is not the stock's order.

Usage: check_credits_translator_order.py [--install DIR] [RUN_DIR ...]
Default install: .local/oracle-install. Default runs: every `.local/ui/credits_glyphs-*`. Exit 0 when the rule
reproduces every run's order exactly (28 of 28 positions), 1 otherwise.
"""
import json
import os
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
TRANSLATE = os.path.join("media", "lua", "shared", "Translate")
DEFAULT_LANGUAGE = "EN"
SUPPORTED_VERSION = "1"


def read_language(folder):
    """The (code, display name) of a language folder, or None when the folder is not a language."""
    try:
        with open(os.path.join(folder, "language.json"), encoding="utf-8") as f:
            data = json.load(f)
    except (OSError, ValueError):
        return None
    name = data.get("language_name")
    version = str(data.get("version", SUPPORTED_VERSION))
    if not isinstance(name, str) or not name.strip() or version != SUPPORTED_VERSION:
        return None
    return os.path.basename(folder), name


def read_translators(folder):
    try:
        with open(os.path.join(folder, "Credits_Translator.json"), encoding="utf-8") as f:
            text = json.load(f).get("Translator", "")
    except (OSError, ValueError):
        return []
    return text.split("\n") if text else []


def translator_table_keys(translate_dir, listing=None):
    """CR5a to CR5e. `listing` replaces the directory listing (self-tests); the default is the listing the OS returns."""
    if listing is None:
        listing = [e.name for e in os.scandir(translate_dir) if e.is_dir()]
    languages = {}
    for entry in listing:
        language = read_language(os.path.join(translate_dir, entry))
        if language:
            languages[language[0].lower()] = language
    table = {}  # a dict keeps insertion order; re-assigning a key keeps its place
    for entry in listing:
        found = languages.get(entry.lower())
        if found is None or found[0].upper() == DEFAULT_LANGUAGE:
            continue
        translators = read_translators(os.path.join(translate_dir, entry))
        if translators:
            table[found[1]] = translators
    return list(table)


def self_tests():
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        def make(code, name=None, translators="x", version="1"):
            d = os.path.join(tmp, code)
            os.makedirs(d)
            if name is not None:
                json.dump({"version": version, "language_name": name}, open(os.path.join(d, "language.json"), "w"))
            if translators is not None:
                json.dump({"Translator": translators}, open(os.path.join(d, "Credits_Translator.json"), "w"))
        make("EN", "English")
        make("B1", "Bee")
        make("A1", "Aye")
        make("NOJSON", None)
        make("EMPTY", "Empty", translators="")
        make("BADVER", "Bad", version="2")
        make("TWIN1", "Same")
        make("TWIN2", "Same")
        order = ["B1", "TWIN1", "A1", "EN", "NOJSON", "EMPTY", "BADVER", "TWIN2"]
        got = translator_table_keys(tmp, order)
        if got != ["Bee", "Same", "Aye"]:
            failures.append(f"synthetic order {got}")
        if translator_table_keys(tmp, list(reversed(order))) != ["Same", "Aye", "Bee"]:
            failures.append("reversed listing is not followed")
    return failures


def stock_order(run_dir):
    with open(os.path.join(run_dir, "mod_output.jsonl"), encoding="utf-8") as f:
        for line in f:
            row = json.loads(line)
            if "d" in row and "headings" in row["d"]:
                return [h["name"] for h in row["d"]["headings"]]
    return None


def main(argv):
    install = os.path.join(ROOT, ".local", "oracle-install")
    runs = []
    args = list(argv)
    while args:
        a = args.pop(0)
        if a == "--install":
            install = args.pop(0)
        else:
            runs.append(a)
    if not runs:
        base = os.path.join(ROOT, ".local", "ui")
        runs = sorted(os.path.join(base, d) for d in os.listdir(base) if d.startswith("credits_glyphs-")) if os.path.isdir(base) else []
    ok = True
    for failure in self_tests():
        print("SELFTEST FAIL", failure)
        ok = False
    print("self-tests:", "ok" if ok else "FAILED")
    translate = os.path.join(install, TRANSLATE)
    mine = translator_table_keys(translate)
    print(f"rule order from the OS listing of {translate}: {len(mine)} languages")
    for run in runs:
        theirs = stock_order(run)
        if theirs is None:
            print(f"{os.path.basename(run)}: no headings row")
            ok = False
            continue
        same = sum(1 for a, b in zip(mine, theirs) if a == b)
        exact = mine == theirs
        print(f"{os.path.basename(run)}: positions equal {same} of {len(theirs)}; exact order {'YES' if exact else 'NO'}")
        ok = ok and exact
    sorted_by_code = sorted(mine)
    with tempfile.TemporaryDirectory() as tmp:  # another file system (tmpfs here): the order is that file system's
        for name in os.listdir(translate):
            os.makedirs(os.path.join(tmp, name))
        other = [n for n in os.listdir(tmp)]
        here = [n for n in os.listdir(translate)]
        print(f"info: listing of a copy of the folder names in the system temp dir equals the install's listing: {other == here}"
              f" (an implementer sorting the folders would give {sorted_by_code[:3]} ... instead of {mine[:3]} ...)")
    print("RESULT", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
