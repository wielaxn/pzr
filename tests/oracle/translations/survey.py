#!/usr/bin/env python3
"""Survey of the stock translation files (class A read as data): counts, value types, key prefixes, empty values,
placeholders. Output is counts only."""
import json, os, re, sys, collections
ROOT = '.local/oracle-install/media/lua/shared/Translate'
langs = sorted(d for d in os.listdir(ROOT) if os.path.isdir(f'{ROOT}/{d}'))
print('languages', len(langs))
files = collections.Counter()
for l in langs:
    for f in os.listdir(f'{ROOT}/{l}'):
        files[f] += 1
print('files per name (count of languages):')
for f, c in sorted(files.items()):
    print(f'  {f}: {c}')
nonstr = collections.Counter(); empty = collections.Counter(); dup = collections.Counter(); bad = []
for l in langs:
    for f in os.listdir(f'{ROOT}/{l}'):
        if not f.endswith('.json') or f == 'language.json':
            continue
        raw = open(f'{ROOT}/{l}/{f}', encoding='utf-8').read()
        if raw.startswith('﻿'):
            bad.append((l, f, 'bom'))
        pairs = []
        try:
            d = json.loads(raw, object_pairs_hook=lambda p: (pairs.append(p), dict(p))[1])
        except Exception as e:
            bad.append((l, f, str(e)[:60])); continue
        for k, v in d.items():
            if not isinstance(v, str):
                nonstr[(l, f, type(v).__name__)] += 1
            elif v == '':
                empty[(l, f)] += 1
        for p in pairs:
            ks = [k for k, _ in p]
            if len(ks) != len(set(ks)):
                dup[(l, f)] += len(ks) - len(set(ks))
print('parse failures', bad)
print('non-string values', dict(nonstr))
print('empty values total', sum(empty.values()), 'in files', len(empty))
print('duplicate keys', dict(dup))
