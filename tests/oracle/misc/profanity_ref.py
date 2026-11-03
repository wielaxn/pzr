#!/usr/bin/env python3
"""Reference reader of the profanity filter rules in spec/data/misc-formats.md section 3 (written from the spec).

usage: profanity_ref.py gen OUT.lua TESTS.json   -> probe + the test strings
       profanity_ref.py check TESTS.json SNAPSHOTS.jsonl [--media DIR]
The probe asks the game (profanityFilterCheck and checkServerName) about every test string; check recomputes
the answers with this reader from the install's list files and compares (0 differences expected).
Python 3 standard library only.
"""
import json, random, re, sys
from pathlib import Path

MEDIA = Path(__file__).resolve().parents[3] / ".local/oracle-install/media"
VOWELS = 3

LEET = {"$": "S", "4": "A", "@": "A", "3": "E", "7": "T", "0": "O", "1": "I"}
RE_LEET = re.compile(r"(?P<leet>[$@34701])(?P=leet)*|(?P<nonword>[^A-Z\s$@34701]+)")
RE_DOUBLE = re.compile(r"([A-Z])\1+")
RE_TOKEN = re.compile(r"(?P<spaced>(?:(?:\s|\W)[\w$@](?=\s|\W)){2,20})|(?P<word>[\w'$@_-]+)", re.ASCII)


def jupper(s):
    return s.upper()  # the lists and tests used here are ASCII, see the spec for the general rule


def pre_process(word):
    def leet(m):
        if m.group("leet") is not None:
            return LEET[m.group("leet")]
        return ""
    s = RE_LEET.sub(leet, word)
    s = RE_DOUBLE.sub(r"\1", s)
    out, done = [], 0
    for ch in s:
        if ch in "AOUIE":
            if done < VOWELS:
                out.append(ch)
                done += 1
        else:
            out.append(ch)
    return "".join(out)


def phonetic(s):
    # rules are applied by one left to right scan; at a position the first rule that matches wins, and no
    # two rules start with the same text, so the order of the rules does not matter
    out, i = [], 0
    n = len(s)
    while i < n:
        rest = s[i:]
        if i == 0 and rest[:2] in ("KN", "GN", "PN", "AE", "WR"):
            out.append(rest[1]); i += 2; continue
        if rest[0] == "B" and i == n - 1 and i > 0 and s[i - 1] == "M":
            i += 1; continue
        if rest[0] == "Z":
            out.append("S"); i += 1; continue
        if rest[:2] == "CK":
            out.append("K"); i += 2; continue
        if rest[0] == "Q":
            out.append("K"); i += 1; continue
        if rest[0] == "V":
            out.append("F"); i += 1; continue
        if rest[0] == "X" and i == 0:
            out.append("S"); i += 1; continue
        if rest[0] == "X" and i > 0 and re.match(r"\w", s[i - 1], re.ASCII):
            out.append("KS"); i += 1; continue
        if rest[:2] == "PH":
            out.append("F"); i += 2; continue
        if rest[0] == "C" and len(rest) > 1 and rest[1] in "AUOIE":
            out.append("K"); i += 1; continue
        out.append(rest[0]); i += 1
    return "".join(out)


class Filter:
    def __init__(self, media=MEDIA, blacklist=None, contains=None, whitelist=None):
        d = Path(media) / "profanity/locales"
        rd = lambda name: (d / name).read_text().splitlines() + [""]
        if rd(f"blacklist_EN.txt")[-1] == "":
            pass
        self.white = []
        for line in (whitelist if whitelist is not None else rd("whitelist_EN.txt")[:-1]):
            w = jupper(line).strip()
            if w not in self.white:
                self.white.append(w)
        self.raw = ["ASS"]
        self.words = set()
        for line in (blacklist if blacklist is not None else rd("blacklist_EN.txt")[:-1]):
            p = self.phonize(line)
            if len(p) > 2:
                self.words.add(p)
        self.contains = []
        for line in (contains if contains is not None else rd("blacklist_contains_EN.txt")[:-1]):
            if line.startswith("//") or line == "":
                continue
            u = jupper(line)
            if u not in self.contains:
                self.contains.append(u)

    def phonize(self, word):
        w = jupper(word).strip()
        if w in self.white:
            return w
        return phonetic(pre_process(w))

    def is_white(self, s):
        return jupper(s).strip() in self.white

    def validate_word(self, s, contains):
        if self.is_white(s):
            return None
        if self.phonize(s) in self.words:
            return s
        for r in self.raw:
            if s.lower() == r.lower():
                return s
        if contains:
            for c in self.contains:
                if c.lower() in s.lower():
                    return c.lower()
        return None

    def validate(self, text):
        if text is None:
            return "Failed to parse string :(."
        errs = []
        for m in RE_TOKEN.finditer(text):
            if m.group("word") is not None:
                e = self.validate_word(m.group("word"), True)
            else:
                e = self.validate_word(re.sub(r"\s+", "", m.group("spaced"), flags=re.ASCII), False)
            if e is not None:
                errs.append(e)
        return ", ".join(errs) if errs else None


def make_tests(f):
    rnd = random.Random(20261103)
    tests = []
    base = [w for w in (MEDIA / "profanity/locales/blacklist_EN.txt").read_text().split("\n") if w]
    tests += base
    tests += [w.upper() for w in base[:60]]
    tests += [w.capitalize() for w in base[60:120]]
    for w in base:  # spelling variants of every listed word
        v = list(w)
        r = rnd.random()
        if r < 0.25:
            tests.append("".join(c + c if c.isalpha() and rnd.random() < 0.3 else c for c in w))
        elif r < 0.5:
            tests.append(w.translate(str.maketrans("aeiost", "43105+")).replace("+", "7"))
        elif r < 0.75:
            tests.append("x" + w + "y")
        else:
            tests.append(w + "ing")
    tests += ["a$$", "@ss", "4ss", "sh1t", "5h1t", "fvck", "phuk", "fuk", "fuc k", "f u c k", "f u c k!", " f u c k ",
              "s h i t", "a s s", "f.u.c.k", "f-u-c-k", "fu_ck", "f u c k you", "hello f u c k! world", "x f u c k y",
              "k n i f e", "a b c d e f g h i j k l m n o p q r s t u v w x y z ", "ass", "ASS", "Ass", "bass", "glass", "assess",
              "classic", "Scunthorpe", "cockpit", "Cockburn", "Dickens", "Essex", "Sussex", "knight", "pneumonia", "gnome",
              "wrong", "xylophone", "Xerox", "tax", "axe", "zebra", "pizza", "quick", "queen", "very", "phone", "ccat", "cat", "city",
              "lamb", "lamb ", "limb", "dumb", "numb", "plumber", "crumb", "kn", "ph", "ck", "", " ", "   ", "!", "'", "-", "_", "a",
              "ab", "abc", "aaa", "ZZZ", "fuuuuuuck", "fuccck", "fuxk", "fuqk", "fukk", "phuck", "phuuck", "fvvck", "wh0re", "wh0r3",
              "n1gger", "n!gger", "fag", "faggot", "gay", "gays", "gayer", "straight", "good", "goods", "goodness", "but", "butt",
              "butter", "con", "cons", "cox", "coxswain", "heel", "heels", "pop", "pops", "tees", "teeshirt", "seeks", "seekss",
              "you are a bitch", "what a nice day", "Please, don't be a dick.", "the dickens", "rape", "grape", "drape", "raped",
              "therapist", "therapists", "analyst", "analysis", "banal", "canal", "anus", "Janus", "genus", "Venus", "penis", "peniss",
              "pennis", "Penistone", "vagina", "vaginal", "porn", "porno", "pornography", "pornographic", "nazi", "nazis", "negro",
              "negroni", "queer", "rectum", "rectums", "shemale", "shemales", "slut", "sluts", "slutty", "whore", "whores", "cunt",
              "cunts", "Dick", "DICK", "dIcK", "D1CK", "d i c k", "d.i.c.k.", "d i c k s", "hello,fuck", "hello fuck", "shit,shit",
              "shit shit", "a shit b", "xxshitxx", "crap", "damn", "hell", "bloody", "bugger", "hello world 123", "user_name-1",
              "O'Brien", "it's", "ça va", "straße", "ñandú", "日本語", "fück", "fucké", "shißt", "éfuck", "fuckéy"]
    words = [w for w in (MEDIA / "profanity/Dictionary.txt").read_text().split("\n") if w]
    tests += rnd.sample(words, 2500)
    for _ in range(300):  # random sentences from the dictionary, some with a listed word
        k = rnd.randint(1, 6)
        ws = rnd.sample(words, k)
        if rnd.random() < 0.4:
            ws.insert(rnd.randrange(len(ws) + 1), rnd.choice(base))
        tests.append(" ".join(ws) + rnd.choice(["", ".", "!", " ", ","]))
    out, seen = [], set()
    for t in tests:
        if t not in seen:
            seen.add(t); out.append(t)
    return out


def lua_string(s):
    out = []
    for ch in s:
        o = ord(ch)
        if ch == "\\": out.append("\\\\")
        elif ch == '"': out.append('\\"')
        elif 32 <= o < 127: out.append(ch)
        elif o < 128: out.append("\\%03d" % o)
        else:
            for b in ch.encode("utf-8"):
                out.append("\\%03d" % b)
    return '"' + "".join(out) + '"'


def gen(out_lua, out_json):
    f = Filter()
    tests = make_tests(f)
    Path(out_json).write_text(json.dumps(tests))
    lines = ["local emit = ...", "local T = {"]
    lines += ["  " + lua_string(t) + "," for t in tests]
    lines += ["}", "for i, t in ipairs(T) do",
              "  local ok, a = pcall(profanityFilterCheck, t)",
              "  local ok2, b = pcall(checkServerName, t)",
              "  emit(i .. '\\t' .. tostring(a) .. '\\t' .. tostring(b))",
              "end", "emit('done')"]
    Path(out_lua).write_text("\n".join(lines) + "\n")
    print(len(tests), "tests")


def check(tests_json, snaps, media=MEDIA):
    f = Filter(media)
    tests = json.loads(Path(tests_json).read_text())
    got = {}
    for line in Path(snaps).read_text().splitlines():
        r = json.loads(line)
        if r.get("kind") == "out" and "\t" in r["text"]:
            i, a, b = r["text"].split("\t", 2)
            got[int(i)] = (a, b)
    bad = n = 0
    msgs = set()
    for i, t in enumerate(tests, 1):
        if i not in got:
            print("missing", i, repr(t)); bad += 1; continue
        exp = f.validate(t)
        a, b = got[i]
        n += 1
        if (a == "true") != (exp is not None and exp != ""):
            bad += 1; print("DIFF bool", i, repr(t), "game", a, "ref", exp)
        elif exp is not None and exp != "":
            msgs.add(re.sub(re.escape(exp), "<E>", b))
            if exp not in b:
                bad += 1; print("DIFF msg", i, repr(t), "game", repr(b), "ref", repr(exp))
        elif b != "nil":
            bad += 1; print("DIFF msg-nil", i, repr(t), "game", repr(b))
    print(f"{n} cases, {bad} differences; flagged: {sum(1 for t in tests if f.validate(t))}; message forms: {sorted(msgs)}")
    return bad


if __name__ == "__main__":
    if sys.argv[1] == "gen":
        gen(sys.argv[2], sys.argv[3])
    else:
        media = sys.argv[sys.argv.index("--media") + 1] if "--media" in sys.argv else MEDIA
        sys.exit(1 if check(sys.argv[2], sys.argv[3], media) else 0)
