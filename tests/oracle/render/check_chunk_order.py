#!/usr/bin/env python3
"""Order of chunks in the late pass of furniture (spec/render/objects.md T2a; question R-translucent-chunks).

    python3 tests/oracle/render/check_chunk_order.py [RUN ...]       pairs of late sprites on squares of two different chunks
    (default runs: int-g1 int-g2 int-g3 fresh-doorway fresh-indoor fresh-house-out pairs-g2)

Takes every pair of late sprites (tileGeometry.txt Translucent, windows, doors, curtains) whose squares lie in different chunks and whose pictures overlap, finds the
overlap pixels where both are opaque, their colours differ clearly and the stock scene picture shows exactly one of them, and scores three orders of the chunks:
  M1  chunk column (x) as the outer order, chunk row (y) inside; the later chunk covers (the rule T2a)
  M2  chunk row as the outer order, chunk column inside
  M3  global square row, then column (the order inside one chunk, extended over all chunks)
Pairs are grouped by how their chunks differ (x only, y only, diagonal with the same sign, diagonal with opposite signs: the only group in which M1, M2 and M3 can disagree).
Prints the counts. The measured result at the time of writing: no pair with opposite signs exists in the goldens, so the three orders agree everywhere (see the spec).
Edit the `(x // 8, y // 8)` filter to `==` to score the pairs inside one chunk as a baseline (72 percent).
"""
import collections
import re
import sys

import numpy as np

from common import Run, Sprites
from check_edges import scene_picture
from check_translucent_order import Depth, curve
spr=Sprites(); dep=Depth()
def is_late(name):
    if name.startswith(("fixtures_windows_01","fixtures_doors","fixtures_windows_curtains")): return True
    m=re.match(r"(.*)_(\d+)$",name)
    return bool(m) and (m.group(1),int(m.group(2))%8,int(m.group(2))//8) in dep.translucent
tot=collections.Counter(); examples=[]
runs=sys.argv[1:] or ['int-g1','int-g2','int-g3','fresh-doorway','fresh-indoor','fresh-house-out','pairs-g2']
for rid in runs:
    run=Run(rid)
    for shot,side in run.sidecars.items():
        if not side.get('visibility') or 'squares' not in side['visibility']: continue
        cam=side['projection']['camera']
        img=None
        cands=[]
        for x,y,z,flags,_,_,_,objs in side['visibility']['squares']:
            if z!=0: continue
            cx,cy=64*(x-y)-cam['offX'],32*(x+y)-cam['offY']
            for li,o in enumerate(objs.split('|')):
                name=o.split(':')[0]
                if not is_late(name): continue
                tex=spr.get(name)
                if tex is None: continue
                rgba,ox,oy,_,_=tex
                cands.append((x,y,li,name,rgba,int(round(cx-64+ox)),int(round(cy-192+oy))))
        # index by pixel: for pairs from different chunks
        # bucket by squares neighbouring (|dx|<=2,|dy|<=2 tiles overlap possible)
        byc=collections.defaultdict(list)
        for c in cands: byc[(c[0],c[1])].append(c)
        pairs=set()
        for (x,y),cs in byc.items():
            for dx in range(-2,3):
                for dy in range(-2,3):
                    if (dx,dy)==(0,0): continue
                    for c2 in byc.get((x+dx,y+dy),[]):
                        if (x//8,y//8)!=((x+dx)//8,(y+dy)//8):
                            for c in cs: pairs.add((c[0:4],c2[0:4]))
        if not pairs: continue
        if img is None: img=scene_picture(run.image(shot))
        full={ (c[0],c[1],c[2],c[3]):c for c in cands}
        for a,b in pairs:
            if (a[0],a[1],a[2])>(b[0],b[1],b[2]): continue   # each unordered pair once
            ca,cb=full[a],full[b]
            ra,rb=ca[4],cb[4]
            ax,ay=ca[5],ca[6]; bx,by=cb[5],cb[6]
            x0,x1=max(ax,bx,0),min(ax+ra.shape[1],bx+rb.shape[1],img.shape[1]); y0,y1=max(ay,by,0),min(ay+ra.shape[0],by+rb.shape[0],img.shape[0])
            if x0>=x1 or y0>=y1: continue
            A=ra[y0-ay:y1-ay,x0-ax:x1-ax]; B=rb[y0-by:y1-by,x0-bx:x1-bx]
            m=(A[...,3]==255)&(B[...,3]==255)
            if not m.any(): continue
            colA=curve(A[...,:3].astype(float)); colB=curve(B[...,:3].astype(float))
            st=img[y0:y1,x0:x1]
            # compare in same space: img is scene picture (before final curve); use raw colours instead
            dA=np.abs(st-A[...,:3]).sum(2); dB=np.abs(st-B[...,:3]).sum(2)
            clear=m&(np.abs(A[...,:3].astype(int)-B[...,:3].astype(int)).sum(2)>=60)&(np.abs(dA-dB)>=40)
            nA=int((clear&(dA<dB)).sum()); nB=int((clear&(dB<dA)).sum())
            if nA+nB==0: continue
            # models: which is later in each
            ka=(a[0]//8,a[1]//8); kb=(b[0]//8,b[1]//8)
            m1_later_b = (kb[0],kb[1])>(ka[0],ka[1])        # chunk x outer, chunk y inner
            m2_later_b = (kb[1],kb[0])>(ka[1],ka[0])        # chunk y outer, chunk x inner
            m3_later_b = (b[1],b[0])>(a[1],a[0])            # global square row then column
            winner_b = nB>nA
            dxc=kb[0]-ka[0]; dyc=kb[1]-ka[1]
            tot['axis x only' if dyc==0 else ('axis y only' if dxc==0 else ('diag same sign' if dxc*dyc>0 else 'diag opposite'))]+=1
            axis='x' if dyc==0 else ('y' if dxc==0 else 'diag')
            tot['ok '+axis]+= (m3_later_b==winner_b)
            tot['n '+axis]+=1
            tot['pairs']+=1
            tot['M1 chunk x outer']+= (m1_later_b==winner_b)
            tot['M2 chunk y outer']+= (m2_later_b==winner_b)
            tot['M3 global row/col']+= (m3_later_b==winner_b)
            tot['px']+=nA+nB
            # which differ
            if len({m1_later_b,m2_later_b,m3_later_b})>1:
                tot['discriminating']+=1
                tot['d M1']+= (m1_later_b==winner_b); tot['d M2']+= (m2_later_b==winner_b); tot['d M3']+= (m3_later_b==winner_b)
                examples.append((rid,shot,a[:2],a[3],b[:2],b[3],nA,nB,m1_later_b,m2_later_b,m3_later_b))
print(dict(tot))

for e in examples[:40]: print(e)
