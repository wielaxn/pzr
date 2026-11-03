#!/usr/bin/env python3
"""Print the 'out' lines of an explore run: show.py RUN_ID_OR_LATEST"""
import json, sys, glob, os
root = '.local/golden/explore'
run = sys.argv[1] if len(sys.argv) > 1 and sys.argv[1] != 'latest' else sorted(d for d in os.listdir(root) if os.path.isdir(f'{root}/{d}') and d[:2] == '20')[-1]
if run == 'discarded': sys.exit('no')
for l in open(f'{root}/{run}/snapshots.jsonl'):
    d = json.loads(l)
    if d.get('kind') == 'out':
        print(d.get('text') or d)
