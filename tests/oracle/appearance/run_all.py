#!/usr/bin/env python3
"""Run every appearance probe on the stock server and record the explore run ids in runs.json (next to this file).

usage: run_all.py [--only LABEL ...] [--port 16471]
Needs the scratch mods: PZR_MODS=.local/scratch/appearance_mods python3 tests/oracle/appearance/build_mods.py
"""
import json, os, re, subprocess, sys, argparse

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
MODS = os.environ.get('PZR_MODS', os.path.join(REPO, '.local', 'scratch', 'appearance_mods'))
PROBES = os.path.join(HERE, 'probes')

APP_OUTFITS = [
    ("ZzO_Probs", False, 4000), ("ZzO_Probs", True, 2000), ("ZzO_BadProb", False, 4000), ("ZzO_Sub", False, 6000),
    ("ZzO_Props", False, 20000), ("ZzO_Default", False, 6000), ("ZzO_Default", True, 50), ("ZzO_Empty", False, 50),
    ("ZzO_TopOnly", False, 3000), ("ZzO_PantsOnly", False, 2000), ("ZzO_PantsTint", False, 1000), ("ZzO_PantsTexture", False, 1000),
    ("ZzO_TopTexture", False, 2000), ("ZzO_TopNoDecal", False, 2000), ("ZzO_TopTorsoHidden", False, 2000), ("ZzO_TopChestHidden", False, 2000),
    ("ZzO_TopWholeHidden", False, 2000), ("ZzO_TopMaskInactive", False, 2000), ("ZzO_Slots", False, 100), ("ZzO_FullHat", False, 100),
    ("ZzO_Exclusive", False, 100), ("ZzO_Exclusive2", False, 100), ("ZzO_Order", False, 100), ("ZzO_Spawn", False, 100),
    ("ZzO_Broken", False, 100), ("ZzO_Names", False, 100), ("Outfit", False, 100), ("ZzO_Dup", False, 100), ("ZzO_CaseDup", False, 100),
    ("ZzO_Over", False, 100), ("ZzO_FemaleOnly", False, 50), ("zzo_probs", False, 50), ("NoSuchOutfit", False, 50), ("", False, 50),
    ("   ", False, 50), ("ZzO_Bools", False, 3000), ("ZzO_Bools2", False, 3000), ("ZzO_Bools3", False, 3000), ("ZzO_Unknown", False, 100),
    ("ZzO_MaleOnly", False, 100), ("ZzO_MaleOnly", True, 50), ("ZzO_FemaleOnly", True, 100), ("ZzO_Nest", False, 12000),
    ("ZzO_GuidCase", False, 50), ("ZzO_GuidPad", False, 50), ("ZzO_GuidMod", False, 50), ("ZzO_Mismatch", False, 50),
    ("ZzO_Float", False, 6000),
]
ALL_OUTFITS = [
    ("ZzO_Over", False, 100), ("ZzO_Dup", False, 100), ("ZzO_CaseDup", False, 100), ("police", False, 100), ("Police", False, 100),
    ("ZzO_BOnly", False, 100), ("ZzO_FromCommon", False, 100), ("ZzO_BrokenFile", False, 20), ("ZzO_MaleOnly", True, 100),
    ("ZzO_MaleOnly", False, 100), ("ZzO_DMain", False, 50), ("ZzO_DIncluded", False, 50),
]


def lua_outfits(rows):
    return 'OUTFITS = {\n' + ''.join('  {%s, %s, %d},\n' % (json.dumps(n), 'true' if f else 'false', c) for n, f, c in rows) + '}\n'


def read(name):
    return open(os.path.join(PROBES, name), encoding='utf-8').read()


def run(label, lua_text, mods, port, scratch):
    path = os.path.join(scratch, f'{label}.lua')
    open(path, 'w', encoding='utf-8').write(lua_text)
    cmd = [sys.executable, os.path.join(REPO, 'tools', 'oracle', 'run.py'), '--scenario', 'explore', '--probe-lua', path,
           '--port', str(port), '--timeout', '280']
    for m in mods:
        cmd += ['--extra-mod', os.path.join(MODS, m)]
    out = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True, timeout=330).stdout
    m = re.search(r'run (\S+) attempt \d+: VALID', out)
    if not m:
        sys.exit(f'{label}: no valid run\n{out[-1500:]}')
    return m.group(1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only', nargs='*')
    ap.add_argument('--port', type=int, default=16471)
    a = ap.parse_args()
    scratch = os.path.join(REPO, '.local', 'scratch', 'appearance_probes')
    os.makedirs(scratch, exist_ok=True)
    jobs = {
        'stock': (read('full_dump.lua'), []),
        'zzapp': (read('full_dump.lua'), ['ZzApp']),
        'zzall': (read('full_dump.lua'), ['ZzApp', 'ZzAppB', 'ZzAppC', 'ZzAppD']),
        'dress_app': (lua_outfits(APP_OUTFITS) + read('dress.lua'), ['ZzApp']),
        'dress_all': (lua_outfits(ALL_OUTFITS) + read('dress.lua'), ['ZzApp', 'ZzAppB', 'ZzAppC', 'ZzAppD']),
        'hair': (read('hair.lua'), ['ZzApp']),
    }
    rp = os.path.join(HERE, 'runs.json')
    runs = json.load(open(rp)) if os.path.exists(rp) else {}
    for label, (text, mods) in jobs.items():
        if a.only and label not in a.only:
            continue
        runs[label] = run(label, text, mods, a.port, scratch)
        print(label, runs[label], flush=True)
        json.dump(runs, open(rp, 'w'), indent=1, sort_keys=True)


main()
