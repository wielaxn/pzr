#!/usr/bin/env python3
"""How stock clothing item files link to textures, models, mask folders and decals (data only, no oracle run).
A texture name resolves to media/textures/<name>.png (loose file, or a sub-texture of a texture pack of that name).
Reports how many names resolve; exit status 1 only for an integrity failure we claim in the spec.
"""
import os, sys, glob
import xml.etree.ElementTree as ET
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'tools', 'oracle'))
from common import MEDIA, REPO
import pzpack

names = set()
for p in glob.glob(os.path.join(MEDIA, 'texturepacks', '*.pack')):
    try:
        _, pages = pzpack.read_pack(p)
    except Exception:
        continue
    for page in pages:
        for sub in page['subs']:
            names.add(sub[0].lower())
loose = set()
for root, _, files in os.walk(os.path.join(MEDIA, 'textures')):
    for f in files:
        if f.lower().endswith('.png'):
            loose.add(os.path.relpath(os.path.join(root, f), os.path.join(MEDIA, 'textures')).replace(os.sep, '/')[:-4].lower())
print('pack sub-textures', len(names), 'loose png', len(loose))


def resolves(n):
    n = n.replace('\\', '/').lower()
    return n in loose or n in names or ('media/textures/' + n + '.png') in names or n.split('/')[-1] in names


tot = {'base': [0, 0], 'choice': [0, 0], 'decal': [0, 0]}
missing = []
for f in glob.glob(os.path.join(MEDIA, 'clothing', 'clothingItems', '*.xml')):
    r = ET.parse(f).getroot()
    for tag, key in (('m_BaseTextures', 'base'), ('textureChoices', 'choice')):
        for e in r.findall(tag):
            tot[key][0] += 1
            ok = resolves(e.text or '')
            tot[key][1] += ok
            if not ok and len(missing) < 5:
                missing.append(e.text)
for f in glob.glob(os.path.join(MEDIA, 'clothing', 'clothingDecals', '*.xml')):
    r = ET.parse(f).getroot()
    tot['decal'][0] += 1
    tot['decal'][1] += resolves(r.find('texture').text)
print('textures resolved (of total):', tot, 'examples unresolved', missing)
masks = set()
for f in glob.glob(os.path.join(MEDIA, 'clothing', 'clothingItems', '*.xml')):
    r = ET.parse(f).getroot()
    e = r.find('m_MasksFolder')
    if e is not None and e.text and e.text.lower() != 'none':
        masks.add(e.text)
print('mask folders named', len(masks), 'existing on disk', sum(os.path.isdir(os.path.join(MEDIA, '..', m)) for m in masks))
