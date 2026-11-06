"""Quick table of a corner-style result: python3 nav_table.py NAME  (ids look like prefix.kind.dDXDY.bN)"""
import sys, collections
sys.path.insert(0, 'tests/oracle/sim')
import nav_results as R
t = collections.defaultdict(dict)
for r in R.load(sys.argv[1]):
    p = r['id'].split('.')
    t[(p[1], p[3])][(p[2], r['actor'])] = r['len']
for k, v in sorted(t.items()):
    print(k, [(v.get((d, 'zombie')), v.get((d, 'player'))) for d in ['d+1+1', 'd-1+1', 'd+1-1', 'd-1-1']])
