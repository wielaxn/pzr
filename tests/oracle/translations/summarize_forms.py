#!/usr/bin/env python3
"""Summarise the T5 malformed-form runs: usage summarize_forms.py runs.txt (lines: <form> run <id> ...)"""
import sys, re, json, glob
for l in open(sys.argv[1]):
    m = re.match(r'(\w+) run (\S+)', l)
    if not m: continue
    form, rid = m.groups()
    d = glob.glob(f'.local/golden/explore/{rid}')[0]
    log = open(d + '/server.log', errors='replace').read()
    err = re.search(r'JSON Error in: \S+/(TrF\w+)/[^\n]*\n(?:[^\n]*\n)?\s*Caused by: ([^\n]*)', log)
    if not err:
        err2 = re.search(r'JSON Error in:[^\n]*', log)
        cause = 'ERR?' if err2 else 'no error'
    else:
        cause = 'ERROR ' + err.group(2)[:110]
    vals = {}
    for line in open(d + '/snapshots.jsonl'):
        o = json.loads(line)
        if o.get('kind') == 'out' and o['text'].startswith('T '):
            k, v = o['text'][2:].split(' => ', 1)
            if k.startswith('UI_Zz') or k in ('UI_mainscreen_exit', 'Moodles_Endurance_lvl1'):
                vals[k] = v
    shown = {k: v for k, v in vals.items() if v != '<nil>'}
    print(f'{form:9} {cause}\n          loaded: {json.dumps(shown, ensure_ascii=False)[:230]}')
