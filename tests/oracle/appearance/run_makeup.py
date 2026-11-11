#!/usr/bin/env python3
"""Runs probes/makeup_data.lua on the stock server (explore scenario) and prints the run id.

usage: run_makeup.py [--count N] [--port P]
The outfits are those of media/clothing/clothing.xml that name a make-up item (found through the guid table): 18 entries.
"""
import argparse, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
OUTFITS = [("ArmorTest_Bone", False), ("CostumeScarecrow", False), ("CostumeScarecrow", True), ("CostumeWildWestClown", False),
           ("CostumeWildWestClown", True), ("Football_Black", False), ("Football_Gold", False), ("Football_White", False),
           ("Goth", False), ("Goth", True), ("Punk", False), ("Punk", True), ("CostumeWildWestFancy", True), ("Gaudy", True),
           ("Jackie_Jaye", True), ("Joan", True), ("Kirsty_Kormick", True), ("TutorialMom", True), ("Generic01", False), ("Generic01", True)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--count', type=int, default=4000)
    ap.add_argument('--port', type=int, default=16481)
    a = ap.parse_args()
    head = 'OUTFITS = {\n' + ''.join('  {%s, %s, %d},\n' % (json.dumps(n), 'true' if f else 'false', a.count) for n, f in OUTFITS) + '}\n'
    scratch = os.path.join(REPO, '.local', 'scratch', 'makeup_probe')
    os.makedirs(scratch, exist_ok=True)
    path = os.path.join(scratch, 'makeup_data.lua')
    open(path, 'w', encoding='utf-8').write(head + open(os.path.join(HERE, 'probes', 'makeup_data.lua'), encoding='utf-8').read())
    cmd = [sys.executable, os.path.join(REPO, 'tools', 'oracle', 'run.py'), '--scenario', 'explore', '--probe-lua', path,
           '--port', str(a.port), '--timeout', '280']
    out = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True, timeout=330).stdout
    m = re.search(r'run (\S+) attempt \d+: VALID', out)
    if not m:
        sys.exit('no valid run\n' + out[-1500:])
    print(m.group(1))


main()
