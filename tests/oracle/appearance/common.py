"""Shared helpers for the appearance checkers (python 3 stdlib only)."""
import json, os, re, math
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
MEDIA = os.path.join(REPO, '.local', 'oracle-install', 'media')
GOLD = os.path.join(REPO, '.local', 'golden', 'explore')
MODS = os.environ.get('PZR_MODS', os.path.join(REPO, '.local', 'scratch', 'appearance_mods'))


class Report:
    def __init__(self, title):
        self.title, self.n, self.fails = title, 0, []

    def expect(self, cond, what):
        self.n += 1
        if not cond:
            self.fails.append(what)

    def eq(self, got, want, what):
        self.expect(got == want, f'{what}: got {got!r} want {want!r}')

    def near(self, got, want, tol, what):
        self.expect(abs(got - want) <= tol, f'{what}: got {got} want {want} +-{tol}')

    def rate(self, count, n, p, what, sigmas=5.0):
        """count successes of n trials with probability p, within `sigmas` standard deviations"""
        sd = math.sqrt(max(n * p * (1 - p), 1e-9))
        self.expect(abs(count - n * p) <= max(sigmas * sd, 1.5), f'{what}: {count}/{n} vs p={p} (expected {n*p:.1f} +-{sigmas*sd:.1f})')

    def done(self):
        print(f'{self.title}: {self.n} expectations, {len(self.fails)} failures')
        for f in self.fails[:60]:
            print('  FAIL', f)
        return not self.fails


def run_lines(run):
    out = []
    for l in open(os.path.join(GOLD, run, 'snapshots.jsonl'), encoding='utf-8'):
        d = json.loads(l)
        if d.get('kind') == 'out':
            out.append(d.get('text') or '')
    return out


def keyed(lines):
    """'key :: value' lines as a dict (the last one wins)"""
    by = {}
    for l in lines:
        if ' :: ' in l:
            k, v = l.split(' :: ', 1)
            by[k] = v
    return by


def split_list(s):
    return s.split('|') if s != '' else []


def parse_cloth(v):
    m = re.match(r'script=(\S+) item=(\S+) asset=ClothingItem\{ Name:(\S+), GUID:(\S+)\} male=(.*?) female=(.*?) altmale=(.*?) altfemale=(.*?) '
                 r'hasModel=(\w+) base=(.*?) choices=(.*?) spawn=(.*?) hue=(\w+) tint=(\w+) decal=(.*?) hat=(\w+) mask=(\w+) empty=(\w+) ready=(\w+)$', v, re.S)
    if not m:
        return None
    keys = 'script item name guid male female altmale altfemale hasModel base choices spawn hue tint decal hat mask empty ready'.split()
    return dict(zip(keys, m.groups()))


def text(e, tag, default=None):
    c = e.find(tag)
    if c is None:
        return default
    return c.text if c.text is not None else ''


# --- reading rules of the original's XML binding, as measured -------------------------------------------------
def xml_bool(s):
    """true for 'true' and '1' after trimming; everything else (including invalid text) is false"""
    return s is not None and s.strip() in ('true', '1')


def xml_int(s):
    """trimmed optional sign and decimal digits, wrapping at 32 bits; anything else is 0"""
    if s is None:
        return 0
    t = s.strip()
    if not re.fullmatch(r'[+-]?[0-9]+', t):
        return 0
    v = int(t) & 0xFFFFFFFF
    return v - (1 << 32) if v >= (1 << 31) else v


def xml_float(s):
    if s is None:
        return 0.0
    t = s.strip()
    if t == 'NaN':
        return float('nan')
    if t == 'INF':
        return float('inf')
    if t == '-INF':
        return float('-inf')
    if not t or t[-1] in 'fFdD' or t[0] not in '0123456789.+-' or t[-1] not in '0123456789.+-':
        return 0.0
    try:
        return float.fromhex(t) if 'x' in t.lower() else float(t)
    except ValueError:
        return 0.0


def java_sorted(names):
    """Java String order: UTF-16 code units"""
    return sorted(names, key=lambda s: s.encode('utf-16-be'))
