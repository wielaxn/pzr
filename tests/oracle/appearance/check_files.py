#!/usr/bin/env python3
"""Data-only facts about the stock appearance files (no oracle run needed): element sets, counts, value ranges,
reference integrity. Prints a report; exit 1 when an integrity expectation fails.
"""
import os, glob, collections
import xml.etree.ElementTree as ET
REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))
M = os.path.join(REPO, '.local', 'oracle-install', 'media')
bad = []
def need(c, w):
    if not c: bad.append(w)

table = {}
for f in ET.parse(M + '/fileGuidTable.xml').getroot().findall('files'):
    table[f.find('guid').text] = f.find('path').text
paths = [p for p in table.values()]
print('guid table entries', len(table), 'distinct paths', len(set(p.lower() for p in paths)))
kinds = collections.Counter(p.split('/')[1] + '/' + (p.split('/')[2] if len(p.split('/')) > 3 else '') for p in paths)
print('table path folders', dict(kinds))
need(len(set(p.lower() for p in paths)) == len(paths), 'paths unique ignoring case')
need(len(set(g.lower() for g in table)) == len(table), 'guids unique')

# clothing item files
items = {}
for fn in glob.glob(M + '/clothing/clothingItems/*.xml'):
    r = ET.parse(fn).getroot()
    items[os.path.basename(fn)] = r
in_table = {os.path.basename(p) for p in paths if p.startswith('media/clothing/clothingItems/')}
print('item files', len(items), 'in table', len(in_table))
need(set(items) == in_table, 'every item file is in the guid table and the reverse')
mism = 0
for p, r in items.items():
    g = r.find('m_GUID').text
    if table.get(g) != 'media/clothing/clothingItems/' + p:
        mism += 1
print('item files whose m_GUID differs from the table guid for their path:', mism)
need(mism == 0, 'm_GUID in the file equals the table guid')
masks = collections.Counter()
for r in items.values():
    for m in r.findall('m_Masks'):
        masks[int(m.text)] += 1
print('mask values', dict(sorted(masks.items())))
need(all(0 <= k <= 15 for k in masks), 'masks in 0..15')
fields = collections.Counter()
for r in items.values():
    for c in r:
        fields[c.tag] += 1
print('item child elements', dict(fields))
# every non-empty text element: backslash use
bs = sum(1 for r in items.values() for t in ('m_MaleModel','m_FemaleModel') if r.find(t) is not None and '\\' in (r.find(t).text or ''))
print('model paths with backslash', bs)

# outfits
root = ET.parse(M + '/clothing/clothing.xml').getroot()
probs = collections.Counter(); unresolved = []; nsub = collections.Counter(); depth = 0
guids_used = set()
for tag in ('m_FemaleOutfits', 'm_MaleOutfits'):
    for o in root.findall(tag):
        name = o.find('m_Name').text
        for it in o.findall('m_items'):
            g = it.find('itemGUID').text
            guids_used.add(g)
            if g not in table: unresolved.append((name, g))
            p = it.find('probability')
            probs[p.text if p is not None else '(absent)'] += 1
            subs = it.findall('subItems')
            nsub[len(subs)] += 1
            for s in subs:
                depth = max(depth, 2 if s.find('subItems') is not None else 1)
                g2 = s.find('itemGUID').text
                guids_used.add(g2)
                if g2 not in table: unresolved.append((name, g2))
                need(s.find('probability') is None, 'sub items carry no probability')
print('probability values', dict(probs))
print('subItems count per item', dict(sorted(nsub.items())))
print('max nesting', depth)
print('outfit item guids not in the table:', len(unresolved), unresolved[:5])
need(not unresolved, 'all outfit guids resolve')
print('distinct guids used by outfits', len(guids_used), 'item files unused by any outfit', len(set(table) - guids_used - set(g for g,p in table.items() if not p.startswith('media/clothing/clothingItems/'))))
flags = collections.Counter()
for tag in ('m_FemaleOutfits', 'm_MaleOutfits'):
    for o in root.findall(tag):
        for k in ('m_Top','m_Pants','m_AllowPantsHue','m_AllowPantsTint','m_AllowTopTint','m_AllowTShirtDecal'):
            e = o.find(k)
            flags[(k, e.text if e is not None else '(absent)')] += 1
        for k in ('m_TopTextures','m_PantsTextures'):
            need(o.find(k) is None, 'no texture lists in stock outfits')
print('outfit flags', dict(sorted(flags.items())))
# decals
dr = ET.parse(M + '/clothing/clothingDecals.xml').getroot()
groups = {g.find('name').text: g for g in dr.findall('group')}
decal_files = {os.path.basename(f)[:-4] for f in glob.glob(M + '/clothing/clothingDecals/*.xml')}
used = set()
for n, g in groups.items():
    for d in g.findall('decal'):
        used.add(d.text)
        need(d.text in decal_files, f'decal file for {d.text}')
    for s in g.findall('group'):
        need(s.text in groups, f'group {s.text} exists')
print('decal groups', len(groups), 'decals referenced', len(used), 'decal files', len(decal_files), 'unused files', sorted(decal_files - used)[:5])
dec_groups_used = {r.find('m_DecalGroup').text for r in items.values() if r.find('m_DecalGroup') is not None}
need(dec_groups_used <= set(groups), 'decal groups used by items exist')
print('decal groups used by items', len(dec_groups_used))
vals = collections.defaultdict(list)
for f in glob.glob(M + '/clothing/clothingDecals/*.xml'):
    r = ET.parse(f).getroot()
    for k in ('x','y','width','height'):
        vals[k].append(int(r.find(k).text))
print('decal ranges', {k: (min(v), max(v)) for k, v in vals.items()})
print('FAILED' if bad else 'OK', bad[:10])
raise SystemExit(1 if bad else 0)
