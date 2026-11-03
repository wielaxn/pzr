#!/usr/bin/env python3
"""Check the stock appearance data (outfit names, hair, beard, voice styles, clothing items) against a
`stock_dump.lua` explore run, using only the install's XML files read as data.

usage: check_stock.py [RUN_ID]    (default: newest explore run that holds an 'outfits female' line)
Exit status 0 when every expectation holds.
"""
import json, os, sys, glob, re, functools
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(ROOT, '..', '..', '..'))
MEDIA = os.path.join(REPO, '.local', 'oracle-install', 'media')
GOLD = os.path.join(REPO, '.local', 'golden', 'explore')

fails = []
checks = 0
def expect(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)

def load_run(run):
    lines = []
    for l in open(os.path.join(GOLD, run, 'snapshots.jsonl')):
        d = json.loads(l)
        if d.get('kind') == 'out':
            lines.append(d.get('text') or d.get('value') or '')
    return lines

def newest_run():
    runs = sorted(d for d in os.listdir(GOLD) if d[:2] == '20' and os.path.isdir(os.path.join(GOLD, d)))
    for r in reversed(runs):
        p = os.path.join(GOLD, r, 'snapshots.jsonl')
        if 'outfits female' in open(p).read():
            return r
    sys.exit('no stock_dump run found')

def text(e, tag, default=None):
    c = e.find(tag)
    if c is None:
        return default
    return c.text if c.text is not None else ''

def b(s, default=False):
    if s is None:
        return default
    return s.strip().lower() in ('true', '1')

def split_list(s):
    return [x for x in s.split('|')] if s != '' else []

def main():
    runs_json = os.path.join(ROOT, 'runs.json')
    run = sys.argv[1] if len(sys.argv) > 1 else (json.load(open(runs_json))['stock'] if os.path.exists(runs_json) else newest_run())
    lines = load_run(run)
    by = {}
    for l in lines:
        if ' :: ' in l:
            k, v = l.split(' :: ', 1)
            by[k] = v
    # outfits
    root = ET.parse(os.path.join(MEDIA, 'clothing', 'clothing.xml')).getroot()
    for tag, key in (('m_FemaleOutfits', 'outfits female'), ('m_MaleOutfits', 'outfits male')):
        names = [text(o, 'm_Name', 'Outfit') for o in root.findall(tag)]
        expect(len(set(names)) == len(names), f'{tag}: duplicate names in the stock file')
        expect(len({n.lower() for n in names}) == len(names), f'{tag}: names equal ignoring case')
        got = split_list(by[key])
        expect(got == sorted(names), f'{key}: list is the sorted names of the file ({len(got)} vs {len(names)})')
    # hair
    hroot = ET.parse(os.path.join(MEDIA, 'hairStyles', 'hairStyles.xml')).getroot()
    cats = ["default","Group01","Group02","Group03","Group04","Group05","Group06","Group07","nohair","nohairnobeard","nobeard","zzNone"]
    for tag, g in (('female', 'female'), ('male', 'male')):
        els = hroot.findall(tag)
        for i, e in enumerate(els):
            name = text(e, 'name', '')
            k = f'hair {g} {i} {name}'
            expect(k in by, f'{k}: present in dump in file order')
            if k not in by:
                continue
            level = int(text(e, 'level', '0'))
            trim = [t.text or '' for t in e.findall('trimChoices')]
            attached = b(text(e, 'attachedHair'))
            grow = b(text(e, 'growReference'))
            noch = b(text(e, 'noChoose'))
            model = text(e, 'model', None)
            tex = text(e, 'texture', 'F_Hair_White')
            valid = bool(model and model.strip()) and bool(tex and tex.strip())
            alts = []
            for c in cats:
                a = name
                for al in e.findall('alternate'):
                    if al.get('category', '').lower() == c.lower():
                        a = al.get('style')
                        break
                alts.append(f'{c}>{a}')
            want = (f'level={level} trim={"|".join(trim)} attached={str(attached).lower()} grow={str(grow).lower()} '
                    f'nochoose={str(noch).lower()} valid={str(valid).lower()} alts={",".join(alts)}')
            expect(by[k] == want, f'{k}: {by[k]!r} != {want!r}')
        expect(not any(k.startswith(f'hair {g} {len(els)} ') for k in by), f'hair {g}: no extra entries')
    # beard
    broot = ET.parse(os.path.join(MEDIA, 'hairStyles', 'beardStyles.xml')).getroot()
    els = [None] + broot.findall('style')
    for i, e in enumerate(els):
        if e is None:
            name, level, trim, valid = '', 0, [], False
        else:
            name = text(e, 'name', '')
            level = int(text(e, 'level', '0'))
            trim = [t.text or '' for t in e.findall('trimChoices')]
            valid = bool((text(e, 'model') or '').strip()) and bool((text(e, 'texture', 'F_Hair_White') or '').strip())
        k = f'beard {i} {name}'
        want = f'level={level} trim={"|".join(trim)} valid={str(valid).lower()}'
        expect(by.get(k) == want, f'{k}: {by.get(k)!r} != {want!r}')
    expect(sorted(split_list(by['beardsorted all'])) == sorted(['' ] + [text(e, 'name') for e in els[1:]]), 'beard sorted list holds the same names')
    expect(split_list(by['beardsorted all'])[0] == '', 'beard sorted list starts with the blank style')
    # voice
    vroot = ET.parse(os.path.join(MEDIA, 'voiceStyles', 'voiceStyles.xml')).getroot()
    els = [None] + vroot.findall('style')
    for i, e in enumerate(els):
        if e is None:
            name, prefix, vt, bt = '', '', 0, 1
        else:
            name = text(e, 'name', ''); prefix = text(e, 'prefix', ''); vt = int(text(e, 'voiceType', '0')); bt = int(text(e, 'bodyTypeDefault', '1'))
        k = f'voice {i} {name}'
        want = f'prefix={prefix} type={vt} body={bt} valid={str(bool(prefix.strip())).lower()}'
        expect(by.get(k) == want, f'{k}: {by.get(k)!r} != {want!r}')
    expect(sorted(split_list(by['voicesorted all'])) == sorted(text(e, 'name') for e in els[1:]), 'getAllVoiceStyles: the named styles only')
    # clothing items
    table = ET.parse(os.path.join(MEDIA, 'fileGuidTable.xml')).getroot()
    guid_by_path = {}
    for f in table.findall('files'):
        guid_by_path[text(f, 'path').lower()] = text(f, 'guid')
    items_dir = os.path.join(MEDIA, 'clothing', 'clothingItems')
    on_disk = {n.lower(): n for n in os.listdir(items_dir)}
    n = 0
    seen_assets = set()
    for k, v in by.items():
        if not k.startswith('cloth Base.'):
            continue
        n += 1
        m = re.match(r'script=(\S+) item=(\S+) asset=ClothingItem\{ Name:(\S+), GUID:(\S+)\} male=(.*?) female=(.*?) altmale=(.*?) altfemale=(.*?) hasModel=(\w+) base=(.*?) choices=(.*?) spawn=(.*?) hue=(\w+) tint=(\w+) decal=(\S*) hat=(\w+) mask=(\w+) empty=(\w+) ready=(\w+)$', v)
        if not m:
            expect(False, f'{k}: unparsable {v[:120]}')
            continue
        (script, item, aname, aguid, male, female, am, af, hasm, base, choices, spawn, hue, tint, decal, hat, mask, empty, ready) = m.groups()
        fn = on_disk.get((item + '.xml').lower())
        expect(fn is not None, f'{k}: file {item}.xml exists')
        if fn is None:
            continue
        expect(aname == fn[:-4], f'{k}: asset name is the file name spelled by the table ({aname} vs {fn[:-4]})')
        r = ET.parse(os.path.join(items_dir, fn)).getroot()
        path = 'media/clothing/clothingItems/' + fn
        expect(aguid == 'game-' + guid_by_path[path.lower()], f'{k}: guid is the table guid prefixed with game-')
        fix = lambda s: 'nil' if s is None else s.replace('\\', '/')
        exp = {
            'male': fix(text(r, 'm_MaleModel')), 'female': fix(text(r, 'm_FemaleModel')),
            'altmale': fix(text(r, 'm_AltMaleModel')), 'altfemale': fix(text(r, 'm_AltFemaleModel')),
            'base': '|'.join(fix(e.text or '') for e in r.findall('m_BaseTextures')),
            'choices': '|'.join(fix(e.text or '') for e in r.findall('textureChoices')),
            'spawn': '|'.join(fix(e.text or '') for e in r.findall('m_SpawnWith')),
            'hue': str(b(text(r, 'm_AllowRandomHue'))).lower(), 'tint': str(b(text(r, 'm_AllowRandomTint'))).lower(),
        }
        got = dict(male=male, female=female, altmale=am, altfemale=af, base=base, choices=choices, spawn=spawn, hue=hue, tint=tint)
        for key in exp:
            # the dump shows nil for a missing element, empty text for a blank one
            g = got[key]
            expect(g == exp[key], f'{k}: {key} {g!r} != {exp[key]!r}')
        dg = text(r, 'm_DecalGroup')
        expect((decal if decal != 'nil' else None) == dg, f'{k}: decal group {decal!r} vs {dg!r}')
        hc = text(r, 'm_HatCategory')
        is_hat = bool(hc and hc.strip()) and hc != 'nobeard'
        is_mask = bool(hc and hc.strip()) and (hc == 'nohairnobeard' or 'hair' not in hc)
        expect(hat == str(is_hat).lower(), f'{k}: isHat {hat} vs {is_hat} ({hc})')
        expect(mask == str(is_mask).lower(), f'{k}: isMask {mask} vs {is_mask} ({hc})')
        has_model = exp['male'] not in ('nil',) and bool(exp['male'].strip()) and exp['female'] != 'nil' and bool(exp['female'].strip())
        expect(hasm == str(has_model).lower(), f'{k}: hasModel {hasm} vs {has_model}')
        expect(empty == 'false' and ready == 'true', f'{k}: asset ready and not empty')
    expect(n == int(by['cloth count']), f'cloth count {n} vs {by["cloth count"]}')
    # decal groups: own decals first, then the sub groups in order (group names compare ignoring case)
    droot = ET.parse(os.path.join(MEDIA, 'clothing', 'clothingDecals.xml')).getroot()
    groups = {g.find('name').text.lower(): g for g in droot.findall('group')}
    def expand(name):
        g = groups.get(name.lower())
        if g is None:
            return []
        out = [d.text or '' for d in g.findall('decal')]
        for sub in g.findall('group'):
            out += expand(sub.text or '')
        return out
    seen_decals = 0
    for k, v in by.items():
        if k.startswith('decals Base.'):
            seen_decals += 1
            script = k.split(' ')[1]
            item = by['cloth ' + script]
            cname = re.search(r'item=(\S+)', item).group(1)
            fn = on_disk[(cname + '.xml').lower()]
            grp = text(ET.parse(os.path.join(items_dir, fn)).getroot(), 'm_DecalGroup')
            expect(v == f'group={grp} list=' + '|'.join(expand(grp)), f'{k}: decal expansion {v!r}')
    expect(seen_decals == 21, f'21 stock items name a decal group, got {seen_decals}')
    # alternates for hats on a style that no mod replaced
    want_alt = {('male', 'Recede'): {'default': 'Hat', 'Group01': 'Recede', 'group01': 'Recede', 'GROUP02': 'Hat', 'Group03': 'Recede', 'nohair': 'nil', 'NoHair': 'nil', 'nohairnobeard': 'nil', 'NOHAIRNOBEARD': 'nil', 'nobeard': 'Recede', 'zz': 'Recede'}}
    for kk, vv in by.items():
        mm = re.match(r'altforhat male Recede \[(.*)\]$', kk)
        if mm:
            expect(vv == want_alt[('male', 'Recede')][mm.group(1)], f'{kk}: {vv}')
    expect(by['find male []'].startswith('Bald') and by['find male [bald]'].startswith('Bald') and by['find male [BALD]'].startswith('Bald'), 'stock: FindMaleStyle("") and "bald" find Bald')
    expect('Picard' in by['find male [picard]'].split('  female')[0], 'stock: lookup ignores case')

    print(f'run {run}: {checks} expectations, {len(fails)} failures')
    for f in fails[:40]:
        print('  FAIL', f)
    sys.exit(1 if fails else 0)

main()
