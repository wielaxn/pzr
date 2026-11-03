#!/usr/bin/env python3
"""The sorted style lists (getAllHairStyles, getAllBeardStyles, getAllVoiceStyles) against the English translation file.
usage: check_sorted.py            uses the runs in runs.json (stock, zzapp, zzall)
"""
import functools, json, os, re, sys
from common import *

R = json.load(open(os.path.join(HERE, 'runs.json')))
rep = Report('check_sorted')
tr = open(os.path.join(MEDIA, 'lua', 'shared', 'Translate', 'EN', 'IG_UI.json'), encoding='utf-8').read()
TEXT = dict(re.findall(r'"(IGUI_(?:Hair|Beard|Voice)_[^"]+)"\s*:\s*"([^"]*)"', tr))


def jcmp(a, b):
    ua, ub = a.encode('utf-16-be'), b.encode('utf-16-be')
    return (ua > ub) - (ua < ub)


def sort_names(names, prefix):
    def cmp(o1, o2):
        if o1 == '':
            return -1
        if o2 == '':
            return 1
        return jcmp(TEXT.get(prefix + o1, prefix + o1), TEXT.get(prefix + o2, prefix + o2))
    return sorted(names, key=functools.cmp_to_key(cmp))


def listed(by, kind, g):
    out = []
    for k in by:
        mm = re.match(rf'{kind} {g} (\d+) (.*)$', k) if g else re.match(rf'{kind} (\d+) (.*)$', k)
        if mm:
            out.append((int(mm.group(1)), mm.group(2)))
    return [n for _, n in sorted(out)]


for label in ('stock', 'zzapp', 'zzall'):
    by = keyed(run_lines(R[label]))
    for g in ('male', 'female'):
        rep.eq(split_list(by['hairsorted ' + g]), sort_names(listed(by, 'hair', g), 'IGUI_Hair_'), f'{label}: getAllHairStyles({g == "female"}) order')
    rep.eq(split_list(by['beardsorted all']), sort_names(listed(by, 'beard', None), 'IGUI_Beard_'), f'{label}: getAllBeardStyles order')
    named = [n for n in listed(by, 'voice', None) if n != '']
    rep.eq(split_list(by['voicesorted all']), sort_names(named, 'IGUI_Voice_'), f'{label}: getAllVoiceStyles order, named styles only')
    rep.expect(len(TEXT) > 70, 'translation keys read')
sys.exit(0 if rep.done() else 1)
