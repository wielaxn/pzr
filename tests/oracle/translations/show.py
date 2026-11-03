#!/usr/bin/env python3
"""print the 'out' lines of an explore run: show.py RUN_ID_OR_PATH"""
import sys, json, glob, os
r = sys.argv[1]
p = r if os.path.isdir(r) else glob.glob(f'.local/golden/explore/{r}*')[0]
for l in open(p + '/snapshots.jsonl'):
    d = json.loads(l)
    if d.get('kind') == 'out':
        print(d.get('text') if 'text' in d else d)
