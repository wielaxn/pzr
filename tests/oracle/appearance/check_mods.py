#!/usr/bin/env python3
"""Check the rules of spec/data/clothing-outfits.md and spec/data/hair-voice.md against the explore runs listed in
runs.json (made by run_all.py) and the invented mods built by build_mods.py.

usage: check_mods.py            exit status 0 when every expectation holds
"""
import json, os, re, sys
import xml.etree.ElementTree as ET
from common import *

R = json.load(open(os.path.join(HERE, 'runs.json')))
rep = Report('check_mods')
E, EQ = rep.expect, rep.eq


def mod_xml(mod, rel):
    p = os.path.join(MODS, mod, '42', 'media', rel)
    return ET.parse(p).getroot()


# ------------------------------------------------------------------------------------------------------------
# lists and merging
# ------------------------------------------------------------------------------------------------------------
def outfit_names(root, tag):
    return [text(o, 'm_Name', 'Outfit') for o in root.findall(tag)]


def find_ci(lst, name, alias=False):
    for i, n in enumerate(lst):
        if n.lower() == name.lower():
            return i
        if alias and name == '' and n.lower() == 'bald':
            return i
    return None


def merge(base, mod, alias=False):
    out = list(base)
    for n in mod:
        i = find_ci(out, n, alias)
        if i is None:
            out.append(n)
        else:
            out[i] = n
    return out


stock_root = ET.parse(os.path.join(MEDIA, 'clothing', 'clothing.xml')).getroot()
stock_f, stock_m = outfit_names(stock_root, 'm_FemaleOutfits'), outfit_names(stock_root, 'm_MaleOutfits')
app = mod_xml('ZzApp', 'clothing/clothing.xml')
appb = mod_xml('ZzAppB', 'clothing/clothing.xml')
appd = mod_xml('ZzAppD', 'clothing/clothing.xml')
appd_inc = mod_xml('ZzAppD', 'clothing/ZzDInclude.xml')
appc = ET.parse(os.path.join(MODS, 'ZzAppC', 'common', 'media', 'clothing', 'clothing.xml')).getroot()

# --- ZzApp alone
by = keyed(run_lines(R['zzapp']))
exp_m = merge(stock_m, outfit_names(app, 'm_MaleOutfits'))
exp_f = merge(stock_f, outfit_names(app, 'm_FemaleOutfits'))
EQ(split_list(by['outfits male']), java_sorted(exp_m), 'ZzApp: male outfit list')
EQ(split_list(by['outfits female']), java_sorted(exp_f), 'ZzApp: female outfit list')
# --- all four mods (load order ZzApp, ZzAppB, ZzAppC, ZzAppD)
al = keyed(run_lines(R['zzall']))
m = merge(exp_m, outfit_names(appb, 'm_MaleOutfits'))
m = merge(m, outfit_names(appc, 'm_MaleOutfits'))
# an x_include file contributes its outfits too; the including file's own come after the included ones
m = merge(m, outfit_names(appd_inc, 'm_MaleOutfits') + outfit_names(appd, 'm_MaleOutfits'))
f = merge(merge(exp_f, outfit_names(appb, 'm_FemaleOutfits')), [])
EQ(split_list(al['outfits male']), java_sorted(m), 'all mods: male outfit list')
EQ(split_list(al['outfits female']), java_sorted(f), 'all mods: female outfit list')
E('police' in split_list(al['outfits male']) and 'Police' not in split_list(al['outfits male']), 'mod outfit "police" replaces "Police" and keeps its own spelling')

# --- hair, beard, voice lists
def hair_names(root, tag):
    out = []
    for e in root.findall(tag):
        ns = e.findall('name')
        out.append((ns[-1].text or '') if ns else '')
    return out


stock_h = ET.parse(os.path.join(MEDIA, 'hairStyles', 'hairStyles.xml')).getroot()
happ = mod_xml('ZzApp', 'hairStyles/hairStyles.xml')
hb = mod_xml('ZzAppB', 'hairStyles/hairStyles.xml')
hc = ET.parse(os.path.join(MODS, 'ZzAppC', 'common', 'media', 'hairStyles', 'hairStyles.xml')).getroot()
hd = mod_xml('ZzAppD', 'hairStyles/hairStyles.xml')


def listed(by_, kind, g):
    out = []
    for k, v in by_.items():
        mm = re.match(rf'{kind} {g} (\d+) (.*)$', k) if g else re.match(rf'{kind} (\d+) (.*)$', k)
        if mm:
            out.append((int(mm.group(1)), mm.group(2)))
    return [n for _, n in sorted(out)]


for g in ('male', 'female'):
    base = hair_names(stock_h, g)
    EQ(listed(by, 'hair', g), merge(base, hair_names(happ, g), alias=True), f'ZzApp: {g} hair list in order')
mh = merge(hair_names(stock_h, 'male'), hair_names(happ, 'male'), alias=True)
mh = merge(mh, hair_names(hb, 'male'), alias=True)
mh = merge(mh, hair_names(hc, 'male'), alias=True)     # ZzAppC: broken version file, common file used
mh = merge(mh, hair_names(hd, 'male'), alias=True)     # ZzAppD: x_include ignored
EQ(listed(al, 'hair', 'male'), mh, 'all mods: male hair list (nameless style replaces Bald, case-insensitive replace, common/ fallback)')
E('Bald' not in listed(al, 'hair', 'male'), 'all mods: the nameless style took the place of Bald')
E('ZzHairDIncluded' not in listed(al, 'hair', 'male'), 'x_include is ignored by the hair reader')

stock_b = [text(e, 'name', '') for e in ET.parse(os.path.join(MEDIA, 'hairStyles', 'beardStyles.xml')).getroot().findall('style')]
bapp = [text(e, 'name', '') for e in mod_xml('ZzApp', 'hairStyles/beardStyles.xml').findall('style')]
bb = [text(e, 'name', '') for e in ET.parse(os.path.join(MODS, 'ZzAppB', 'common', 'media', 'hairStyles', 'beardStyles.xml')).getroot().findall('style')]
bc = [text(e, 'name', '') for e in ET.parse(os.path.join(MODS, 'ZzAppC', 'common', 'media', 'hairStyles', 'beardStyles.xml')).getroot().findall('style')]
EQ(listed(by, 'beard', None), merge([''] + stock_b, bapp), 'ZzApp: beard list')
EQ(listed(al, 'beard', None), merge(merge(merge([''] + stock_b, bapp), bb), bc), 'all mods: beard list (blank style replaced, common/ file, empty version file falls back)')

stock_v = ET.parse(os.path.join(MEDIA, 'voiceStyles', 'voiceStyles.xml')).getroot().findall('style')
def voice_pairs(root):
    return [(text(e, 'prefix', ''), text(e, 'name', '')) for e in root.findall('style')]


def merge_voice(base, mod):
    out = list(base)
    for p, n in mod:
        i = next((i for i, (bp, _) in enumerate(out) if bp.lower() == p.lower()), None)
        if i is None:
            out.append((p, n))
        else:
            out[i] = (p, n)
    return out


vb = [('', '')] + voice_pairs(ET.parse(os.path.join(MEDIA, 'voiceStyles', 'voiceStyles.xml')).getroot())
va = merge_voice(vb, voice_pairs(mod_xml('ZzApp', 'voiceStyles/voiceStyles.xml')))
EQ(listed(by, 'voice', None), [n for _, n in va], 'ZzApp: voice list (merge key is the prefix)')
vall = merge_voice(va, voice_pairs(mod_xml('ZzAppB', 'voiceStyles/voiceStyles.xml')))
vall = merge_voice(vall, voice_pairs(ET.parse(os.path.join(MODS, 'ZzAppC', 'common', 'media', 'voiceStyles', 'voiceStyles.xml')).getroot()))
EQ(listed(al, 'voice', None), [n for _, n in vall], 'all mods: voice list (wrong root in version file falls back to common/)')
E('ZzVCommon' not in listed(by, 'voice', None), 'common/ voice file is ignored while the version folder has one')
E('ZzVBadRoot' not in listed(al, 'voice', None), 'a voice file with another root element is dropped')

# --- hair and voice details
def hair_line(e):
    name = text(e, 'name', '')
    # last element wins for single values
    names = e.findall('name')
    if names:
        name = names[-1].text or ''
    def last(tag, default=None):
        c = e.findall(tag)
        return (c[-1].text or '') if c else default
    level = xml_int(last('level'))
    trim = [t.text or '' for t in e.findall('trimChoices')]
    model, tex = last('model'), last('texture', 'F_Hair_White')
    valid = bool(model and model.strip()) and bool(tex and tex.strip())
    cats = ["default", "Group01", "Group02", "Group03", "Group04", "Group05", "Group06", "Group07", "nohair", "nohairnobeard", "nobeard", "zzNone"]
    alts = []
    for c in cats:
        a = name
        for al_ in e.findall('alternate'):
            if (al_.get('category') or '').lower() == c.lower() and al_.get('category') is not None:
                a = al_.get('style')
                break
        alts.append(f'{c}>{a}')
    return name, (f'level={level} trim={"|".join(trim)} attached={str(xml_bool(last("attachedHair"))).lower()} '
                  f'grow={str(xml_bool(last("growReference"))).lower()} nochoose={str(xml_bool(last("noChoose"))).lower()} '
                  f'valid={str(valid).lower()} alts={",".join(alts)}')


# the styles of the ZzApp file as they stand in the merged list (a later entry of the same name replaces an earlier one)
final = {}
for g in ('male', 'female'):
    for e in happ.findall(g):
        n, line = hair_line(e)
        final[(g, n.lower())] = (n, line)
for (g, _), (n, line) in final.items():
    k = [k for k in by if re.match(rf'hair {g} \d+ {re.escape(n)}$', k)]
    E(len(k) == 1, f'hair {g} {n}: one entry in the list')
    if k:
        EQ(by[k[0]], line, f'hair {g} {n}')

voices = {}
for e in mod_xml('ZzApp', 'voiceStyles/voiceStyles.xml').findall('style'):
    voices[text(e, 'name')] = (text(e, 'prefix', ''), xml_int(text(e, 'voiceType')), xml_int(text(e, 'bodyTypeDefault')) if e.find('bodyTypeDefault') is not None else 1)
for k, v in by.items():
    mm = re.match(r'voice (\d+) (ZzV\d)$', k)
    if mm and mm.group(2) in voices:
        p, t, b = voices[mm.group(2)]
        EQ(v, f'prefix={p} type={t} body={b} valid={str(bool(p.strip())).lower()}', f'voice {mm.group(2)}')
EQ(by['find voice prefix [VoiceMale]'], 'ZzV3/9', 'voice FindStyle by prefix finds the replacing style')
EQ(by['find voice prefix [zzvoice]'], 'ZzV2/6', 'voice prefix match ignores case; later same-prefix style replaced the first')
EQ(al['find voice prefix []'], 'ZzVB1/2', 'all mods: a style with no prefix replaces the blank style')
EQ(al['find voice prefix [ZzVoice]'], 'ZzVB2/8', 'all mods: later mod replaces by prefix ignoring case')
EQ(by['find male []'].split('  female')[0].strip(), 'Bald', 'FindMaleStyle("") finds the style named Bald')
EQ(al['find male []'].split('  female')[0].strip(), '', 'all mods: FindMaleStyle("") finds the nameless style that replaced Bald')
EQ(by['find male [PICARD]'].split('  female')[0].strip(), 'picard', 'hair lookup ignores case')
EQ(by['find male [ ]'].split('  female')[0].strip(), 'nil', 'a blank name is not the empty name')

# --- alternate for hat on unreplaced stock styles
for k, v in by.items():
    if k.startswith('altforhat male Recede'):
        cat = k[k.index('[') + 1:-1]
        want = {'default': 'Hat', 'Group01': 'Recede', 'group01': 'Recede', 'GROUP02': 'Hat', 'Group03': 'Recede', 'nohair': 'nil', 'NoHair': 'nil',
                'nohairnobeard': 'nil', 'NOHAIRNOBEARD': 'nil', 'nobeard': 'Recede', 'zz': 'Recede'}[cat]
        EQ(v, want, f'getAlternateForHat(Recede, {cat})')

# --- hair levels (integer reading)
for k, v in by.items():
    mm = re.match(r'hair male \d+ ZzHairLvl(\w)$', k)
    if mm:
        want = {'A': 3, 'B': 4, 'C': 0, 'D': -2147483648, 'E': -5, 'F': 0, 'G': 7, 'H': 0, 'I': 0, 'J': 2147483647, 'K': 0}[mm.group(1)]
        EQ(int(re.match(r'level=(-?\d+)', v).group(1)), want, f'level reading {mm.group(1)}')

# ------------------------------------------------------------------------------------------------------------
# clothing items
# ------------------------------------------------------------------------------------------------------------
def lst(*a):
    return '|'.join(a)


cloth = {}
for k, v in by.items():
    if k.startswith('cloth ZzApp.'):
        c = parse_cloth(v)
        E(c is not None, f'{k}: parsable')
        if c:
            cloth[k.split('.', 1)[1].split(' ')[0]] = c
want = {
    'ZzP_Full': dict(male='Zz/Dir/m_full', female='zz/dir/f_full', altmale='alt/m', altfemale='alt/f', hasModel='true', base=lst('t/one', 't/two'),
                     choices=lst('c/1', 'c/2', 'c/3'), spawn=lst('x/y', 'z'), hue='true', tint='true', decal='ZzGrpA', hat='true', mask='true', ready='true'),
    'ZzP_Min': dict(male='nil', female='nil', altmale='nil', altfemale='nil', hasModel='false', base='', choices='', spawn='', hue='false', tint='false', decal='nil', hat='false', mask='false', ready='true'),
    'ZzP_Empty': dict(male='', female='', altmale='', altfemale='nil', hasModel='false', decal='', hat='false', mask='false', ready='true'),
    'ZzP_B1': dict(hue='true', tint='true'), 'ZzP_B2': dict(hue='true', tint='false'), 'ZzP_B3': dict(hue='false', tint='false'),
    'ZzP_B4': dict(hue='false', tint='false'), 'ZzP_B5': dict(hue='false', tint='false'), 'ZzP_B6': dict(hue='false', tint='true'),
    'ZzP_Dups': dict(male='second', base=lst('b1', 'b2'), choices=lst('c1', 'c2'), hue='false', tint='true'),
    'ZzP_Case': dict(male='right', female='nil', hue='false', choices='tc'),
    'ZzP_Order': dict(male='a&b/c', female='cdata/f', base='\n\t\ttextwithnewline\n\t', choices='  padded/one  ', hue='true', hasModel='true'),
    'ZzP_Bom': dict(male='bom', ready='true'),
    'ZzP_BadRoot': dict(ready='false', male='nil'), 'ZzP_WrongRoot': dict(ready='false'), 'ZzP_Empty0': dict(ready='false'),
    'ZzMalformed': dict(ready='false', male='nil'), 'ZzNoFileItem': dict(ready='false'),
    'ZzP_BadInt': dict(male='after_bad', ready='true'),
    'ZzP_Ext': dict(male='Zz/Dir/m_full', female='child_f', base=lst('child_base', 't/two'), choices=lst('c/1', 'c/2', 'c/3'), hue='true', ready='true'),
    'ZzP_ExtGuid': dict(male='child_m', female='zz/dir/f_full', base=lst('t/one', 't/two'), ready='true'),
    'ZzCaseItem': dict(name='ZzCaseFile', item='zzcasefile', base='zz/casefile'),
    'ZzItA': dict(base='zz/tex_A', male='nil', ready='true'),
    'ZzSpawnI': dict(),
}
cats = ['', '  ', 'nobeard', 'NoBeard', 'nohair', 'NOHAIR', 'nohairnobeard', 'NoHairNoBeard', 'Group01', 'hairy', 'xhairx', 'xnobeardx', 'Hair', 'default', 'nohair,nobeard']
for i, cat in enumerate(cats):
    c = cat
    is_hat = bool(c.strip()) and c != 'nobeard'
    is_mask = bool(c.strip()) and (c == 'nohairnobeard' or 'hair' not in c)
    want[f'ZzP_Hat{i:02d}'] = dict(hat=str(is_hat).lower(), mask=str(is_mask).lower())
for name, w in want.items():
    c = cloth.get(name)
    E(c is not None, f'cloth {name}: present')
    if c:
        for key, val in w.items():
            EQ(c[key], val, f'cloth {name}.{key}')
E('ZzNotInTableItem' not in cloth, 'a file that is not in the guid table gives no asset')
E(cloth['ZzMalformed']['guid'].startswith('ZzApp-'), 'asset guid carries the mod id prefix')
EQ(cloth['ZzMismatch']['guid'], 'ZzApp-' + open(os.path.join(MODS, 'ZzApp', 'guids.txt')).read().split('ZzMismatch\t')[1].split('\n')[0], 'asset guid is the table guid, not the file m_GUID')
EQ(cloth['ZzDupGuidX']['name'], 'ZzDupGuidY', 'two files sharing a table guid: the later table entry decides the file for both items')
EQ(cloth['ZzDupGuidX']['base'], 'zz/dupy', 'two files sharing a table guid: content of the later file')
EQ(cloth['ZzSpawnI']['spawn'].count('|'), 1, 'spawn list kept as written')

# game file replaced by path in ZzAppB; table redeclared there
gb = {k.split('.', 1)[1].split(' ')[0]: parse_cloth(v) for k, v in al.items() if k in ('cloth Base.Hat_GasMask', 'cloth Base.Shirt_Denim')}
EQ(gb['Hat_GasMask']['male'], 'zzb/gasmask_m', 'a mod file at the path of a game clothing file replaces its content')
E(gb['Shirt_Denim']['guid'].startswith('ZzAppB-'), 'a mod table entry for a game path makes the mod guid the asset guid (later entry wins)')
EQ(gb['Shirt_Denim']['male'], '', 'game content kept when the mod only redeclares the path')

# decal expansion
dec = {k.split(' ')[1]: v for k, v in by.items() if k.startswith('decals ZzApp.')}
ds = lambda s: s.split('list=')[1]
EQ(ds(dec['ZzApp.ZzP_Dec1']), 'ZzD1|ZzD2', 'decal group with decals')
EQ(ds(dec['ZzApp.ZzP_Dec2']), 'ZzD3|ZzD1|ZzD2', 'decal group: own decals first, then sub groups')
EQ(ds(dec['ZzApp.ZzP_Dec3']), 'ZzD0|ZzD0|ZzD3|ZzD1|ZzD2|ZzD1|ZzD2|ZzD3|ZzD1|ZzD2', 'decal group: all own decals first (even when written after a sub group), sub groups in order, repeats kept, case-insensitive sub group, missing sub group skipped')
EQ(ds(dec['ZzApp.ZzP_Dec4']), '', 'empty group')
EQ(ds(dec['ZzApp.ZzP_Dec5']), 'ZzD1|ZzD2', 'group name matches ignoring case')
EQ(ds(dec['ZzApp.ZzP_Dec6']), 'ZzD1|ZzD1|', 'blank decal entry is kept')
EQ(ds(dec['ZzApp.ZzP_Dec7']), '', 'only a missing sub group')
EQ(ds(dec['ZzApp.ZzDecalMiss']), '', 'unknown group')
EQ(ds(dec['ZzApp.ZzDecalBlank']), '', 'blank group name')
EQ(ds(dec['ZzApp.ZzDecalGame']), 'ZzDSpiffo', 'mod group of a game group name replaces the whole group (ignoring case)')
EQ(ds(dec['ZzApp.ZzP_DecDupName']), 'ZzD2', 'two groups of one name in one mod file: the later replaces the earlier')

# ------------------------------------------------------------------------------------------------------------
# dressing
# ------------------------------------------------------------------------------------------------------------
def dress_runs(run):
    lines = run_lines(run)
    out = {}
    for l in lines:
        mm = re.match(r'dress (.*) female=(true|false) n=(\d+) empty=(\d+) :: (.*)$', l)
        if mm:
            pres = {}
            for t in mm.group(5).split():
                a, b = t.rsplit('=', 1)
                pres[a] = int(b)
            out[(mm.group(1), mm.group(2) == 'true')] = dict(n=int(mm.group(3)), empty=int(mm.group(4)), pres=pres)
        mm = re.match(r'order (.*) female=(true|false) sequences=(\d+) top=(.*) x(\d+)$', l)
        if mm:
            out.setdefault((mm.group(1), mm.group(2) == 'true'), {})['order'] = mm.group(4)
    return out


dr = dress_runs(R['dress_app'])
Z = 'ZzApp.Zz'


def rates(outfit, female, probs, label=None, sigmas=5.0):
    d = dr[(outfit, female)]
    for item, p in probs.items():
        rep.rate(d['pres'].get(Z + item, 0), d['n'], p, f'{outfit}/{female} {item}', sigmas)


rates('ZzO_Probs', False, dict(ItA=1, ItB=.3, ItC=0, ItD=1, ItE=.5, ItF=0, ItG=.05, ItH=.95, ItI=1))
rates('ZzO_Probs', True, dict(ItA=1, ItB=.3, ItC=0, ItD=1, ItE=.5, ItF=0, ItG=.05, ItH=.95, ItI=1))
rates('ZzO_BadProb', False, dict(ItA=0, ItB=.5, ItC=.1, ItD=0, ItE=.5, ItF=.9, ItG=0))
rates('ZzO_Float', False, dict(ItA=.5, ItB=1, ItC=0, ItD=1, ItE=0, ItF=0, ItG=.5, ItH=.25, ItI=0, ItJ=.1, ItK=0, ItL=0))
rates('ZzO_Sub', False, dict(ItC=.25, Sub1=.25, Sub2=.25, Sub3=.25, ItD=.5 / 3, SubT1=.5 / 3, SubT2=.5 / 3, ItA=.1, ItB=.1))
rates('ZzO_Nest', False, dict(ItC=.5, Sub1=1 / 6, Nest1=1 / 6, Nest2=1 / 6))
# empty outfit, unknown names, wrong sex
for key in (('ZzO_Empty', False), ('ZzO_FemaleOnly', False), ('NoSuchOutfit', False), ('', False), ('   ', False), ('ZzO_MaleOnly', True), ('ZzO_GuidPad', False), ('ZzO_GuidMod', False)):
    EQ(dr[key]['empty'], dr[key]['n'], f'dress {key}: nothing worn')
E(dr[('zzo_probs', False)]['pres'].get(Z + 'ItB', 0) is not None and dr[('zzo_probs', False)]['empty'] == 0, 'outfit name lookup ignores case')
# default clothing
d = dr[('ZzO_Default', False)]
n = d['n']
vest = d['pres'].get('Base.Vest_DefaultTEXTURE_TINT', 0)
tsh = d['pres'].get('Base.Tshirt_DefaultTEXTURE_TINT', 0)
dec_ = d['pres'].get('Base.Tshirt_DefaultDECAL_TINT', 0)
EQ(d['pres'].get('Base.Trousers_DefaultTEXTURE_HUE', 0), n, 'default outfit always has default pants (hue form)')
EQ(vest + tsh + dec_, n, 'default outfit always has exactly one default top')
rep.rate(vest, n, .5, 'top is a vest half of the time')
rep.rate(dec_, n, .125, 'tshirt with decal: 1/2 * 1/4')
rep.rate(tsh, n, .375, 'plain tshirt: 1/2 * 3/4')
for name, key, want_names in (('ZzO_PantsTint', 'Base.Trousers_DefaultTEXTURE_TINT', 1), ('ZzO_PantsTexture', 'Base.Trousers_DefaultTEXTURE', 1), ('ZzO_PantsOnly', 'Base.Trousers_DefaultTEXTURE_HUE', 1)):
    EQ(dr[(name, False)]['pres'], {key: dr[(name, False)]['n']}, f'{name}: only the pants of its kind')
tt = dr[('ZzO_TopOnly', False)]
rep.rate(tt['pres'].get('Base.Tshirt_DefaultDECAL_TINT', 0), tt['n'], .125, 'top only: decal tshirt rate')
E(not any('Trousers' in k for k in tt['pres']), 'top only: no pants')
ttex = dr[('ZzO_TopTexture', False)]
E(set(ttex['pres']) <= {'Base.Vest_DefaultTEXTURE', 'Base.Tshirt_DefaultTEXTURE', 'Base.Tshirt_DefaultDECAL'}, 'texture tops when tint is not allowed')
E('Base.Tshirt_DefaultDECAL_TINT' not in dr[('ZzO_TopNoDecal', False)]['pres'], 'no decal tshirt when m_AllowTShirtDecal is false')
for name in ('ZzO_TopTorsoHidden', 'ZzO_TopChestHidden', 'ZzO_TopWholeHidden'):
    E('Base.Tshirt_DefaultDECAL_TINT' not in dr[(name, False)]['pres'], f'{name}: no decal tshirt while the torso is hidden')
rep.rate(dr[('ZzO_TopMaskInactive', False)]['pres'].get('Base.Tshirt_DefaultDECAL_TINT', 0), 2000, .125, 'inactive hiding item does not hide the torso')
# booleans
E(set(dr[('ZzO_Bools', False)]['pres']) == {Z + 'ItA', 'Base.Trousers_DefaultTEXTURE_TINT'}, 'bool forms 0/1/FALSE/" true "/yes/blank: no top, pants, tint pants')
E(set(dr[('ZzO_Bools2', False)]['pres']) == {'Base.Trousers_DefaultTEXTURE_HUE', 'Base.Tshirt_DefaultTEXTURE', 'Base.Vest_DefaultTEXTURE'}, 'invalid boolean text is false even where the default is true')
E('Base.Tshirt_DefaultDECAL_TINT' in dr[('ZzO_Bools3', False)]['pres'], 'bool forms 0/1/true')
# slots and order
EQ(dr[('ZzO_Slots', False)]['pres'], {Z + 'Hat2': 100, Z + 'ItB': 100, Z + 'ItD': 100, Z + 'ItL': 100}, 'two items of one location: the later wins')
EQ(dr[('ZzO_FullHat', False)]['pres'], {Z + 'FullHat': 100, Z + 'ItB': 100}, 'a full hat removes the hat and the mask')
EQ(dr[('ZzO_Exclusive', False)]['pres'], {Z + 'SkirtI': 100, Z + 'ItB': 100}, 'exclusive: skirt after pants')
EQ(dr[('ZzO_Exclusive2', False)]['pres'], {Z + 'PantsI': 100, Z + 'ItB': 100}, 'exclusive both ways: pants after skirt')
EQ(dr[('ZzO_Order', False)]['order'], '>'.join(Z + x for x in ('ItG', 'ItA', 'ItB', 'ItD', 'ItL', 'ItC')), 'worn order follows the order of the locations')
EQ(dr[('ZzO_Spawn', False)]['order'], f'{Z}SpawnI>Base.ElbowPad_Right_Tactical', 'spawnWith: game guid found with game- prefix, own guid not')
EQ(dr[('ZzO_Broken', False)]['pres'], {Z + 'ItA': 100}, 'broken items are skipped')
EQ(dr[('ZzO_Names', False)]['pres'], {Z + 'ItA': 100}, 'an item whose script spells the clothing item name differently is not found')
EQ(dr[('Outfit', False)]['pres'], {Z + 'ItA': 100}, 'unnamed outfit is called Outfit')
EQ(dr[('ZzO_Dup', False)]['pres'], {Z + 'ItB': 100}, 'two outfits of one name in one mod file: the later')
EQ(dr[('ZzO_CaseDup', False)]['pres'], {Z + 'ItB': 100}, 'names that differ in case: the later')
EQ(dr[('ZzO_Over', False)]['pres'], {Z + 'ItA': 100}, 'ZzApp alone keeps its own ZzO_Over')
EQ(dr[('ZzO_Unknown', False)]['pres'], {Z + 'ItA': 100}, 'unknown elements and texture lists are harmless')
EQ(dr[('ZzO_GuidCase', False)]['pres'], {Z + 'ItA': 50}, 'guid compares ignoring case')
EQ(dr[('ZzO_MaleOnly', False)]['pres'], {Z + 'ItA': 100}, 'male outfit')
EQ(dr[('ZzO_FemaleOnly', True)]['pres'], {Z + 'ItA': 100}, 'female outfit')
EQ(dr[('ZzO_Mismatch', False)]['pres'], {'ZzApp.ZzDupGuidY': 50, 'ZzApp.ZzMismatch': 50}, 'shared guid: both refs give the later file')
ar = run_lines(R['dress_app'])
# per item property statistics
stats = {}
for l in ar:
    mm = re.match(r'stat (\S+) f=(true|false) (\S+) :: (.*)$', l)
    if mm:
        stats[(mm.group(1), mm.group(3))] = mm.group(4)


def stat(outfit, item):
    return stats[(outfit, Z + item if '.' not in item else item)]


s = stat('ZzO_Props', 'HueI')
mm = re.search(r'hue n=(\d+) min=(-?[\d.]+) max=(-?[\d.]+) mean=(-?[\d.]+) distinct=(\d+)', s)
EQ((mm.group(2), mm.group(3), mm.group(5)), ('-1.00', '0.99', '200'), 'random hue: 200 values from -1.00 to 0.99')
rep.near(float(mm.group(4)), -0.005, 0.03, 'random hue mean')
E('tintwhite=20000/20000' in s, 'hue item without tint stays white')
for item in ('TintI', 'BothI'):
    s = stat('ZzO_Props', item)
    mm = re.search(r'tintwhite=(\d+)/(\d+) bri\[([\d.]+)\.\.([\d.]+) mean ([\d.]+)\] sat\[([\d.]+)\.\.([\d.]+) mean ([\d.]+)\]', s)
    EQ(mm.group(1), '0', f'{item}: tint never white')
    E(float(mm.group(3)) >= 0.2 - 1e-6 and float(mm.group(4)) <= 0.9, f'{item}: brightness within [0.2, 0.9) (NoBlackClothes default)')
    rep.near(float(mm.group(5)), 0.55, 0.01, f'{item}: brightness mean')
    E(float(mm.group(7)) <= 0.62, f'{item}: saturation at most 0.6 (channels are rounded to 1/255)')
    rep.near(float(mm.group(8)), 0.30, 0.01, f'{item}: saturation mean')
s = stat('ZzO_Props', 'TexI')
base = {int(a): int(b) for a, b in re.findall(r'base\{([^}]*)\}', s)[0:1] and [t.split('=') for t in re.findall(r'base\{([^}]*)\}', s)[0].split()]}
choice = {int(a): int(b) for a, b in [t.split('=') for t in re.findall(r'choice\{([^}]*)\}', s)[0].split()]}
for i in range(3):
    rep.rate(base[i], 20000, 1 / 3, f'base texture {i}')
for i in range(4):
    rep.rate(choice[i], 20000, 1 / 4, f'texture choice {i}')
E('base{0=20000}' in stat('ZzO_Props', 'HueI') and 'choice{-1=20000}' in stat('ZzO_Props', 'HueI'), 'one base texture gives index 0, no choices gives -1')
s = stat('ZzO_Props', 'DecalI')
dd = {a: int(b) for a, b in [t.split('=') for t in re.findall(r'decal\{([^}]*)\}', s)[0].split()]}
for name, cnt in (('ZzD0', 2), ('ZzD1', 3), ('ZzD2', 3), ('ZzD3', 2)):
    rep.rate(dd.get(name, 0), 20000, cnt / 10, f'decal {name} picked in proportion to its repeats')
for item in ('DecalMiss', 'DecalBlank'):
    E('decal{nil=20000}' in stat('ZzO_Props', item), f'{item}: no decal')
EQ(re.findall(r'decal\{([^}]*)\}', stat('ZzO_Props', 'DecalGame'))[0], 'ZzDSpiffo=20000', 'decal of the replacing group')

# ---- all mods dressing
da = dress_runs(R['dress_all'])
EQ(da[('ZzO_Over', False)]['pres'], {'ZzAppB.ZzBItem': 100}, 'later mod replaces an outfit of an earlier mod')
EQ(da[('ZzO_Dup', False)]['pres'], {'ZzAppB.ZzBItem': 100}, 'later mod, two same-name outfits in its file: the later')
EQ(da[('ZzO_CaseDup', False)]['pres'], {'ZzAppB.ZzBItem': 100}, 'later mod, case-different name')
EQ(da[('police', False)]['pres'], {'Base.Hat_Army': 100, 'Base.Shirt_Denim': 100}, 'mod outfit replaces the game outfit (name case ignored)')
EQ(da[('Police', False)]['pres'], {'Base.Hat_Army': 100, 'Base.Shirt_Denim': 100}, 'lookup by the game spelling finds the replacement')
EQ(da[('ZzO_BOnly', False)]['pres'], {'ZzAppB.ZzBItem': 100}, 'mod outfit')
EQ(da[('ZzO_FromCommon', False)]['pres'], {'ZzAppC.ZzCItem': 100}, 'broken version file: the common/ file is used')
EQ(da[('ZzO_BrokenFile', False)]['empty'], 20, 'outfit of the broken file does not exist')
EQ(da[('ZzO_MaleOnly', True)]['pres'], {'ZzAppB.ZzBItem': 100}, 'same name in the female list is a different outfit')
EQ(da[('ZzO_MaleOnly', False)]['pres'], {Z + 'ItA': 100}, 'male list entry untouched')
EQ(da[('ZzO_DMain', False)]['pres'], {'ZzAppD.ZzDItema': 50}, 'outfit file with x_include: own outfit')
EQ(da[('ZzO_DIncluded', False)]['pres'], {'ZzAppD.ZzDItemb': 50}, 'outfit file with x_include: included outfit')

# ------------------------------------------------------------------------------------------------------------
# hair by outfit
# ------------------------------------------------------------------------------------------------------------
hl = keyed(run_lines(R['hair']))
N = 6000


def hist(s):
    out = {}
    for a, b in re.findall(r'(ImmutableColor \([^)]*\)|\S+?)=(\d+)(?: |$)', s):
        out[a] = int(b)
    return out


def valid(g, o):
    return hl[f'valid {g} {o}'].split(' ', 1)[1].split(',')


def check_uniform(h, names, share, what, exclude=()):
    """names are drawn uniformly with total probability `share`"""
    for nme in names:
        rep.rate(h.get(nme, 0) - (exclude_count.get(nme, 0) if False else 0), N, share / len(names), f'{what} {nme}', 6.0)


for o in ('ZzO_None', 'ZzO_HairH'):
    for g in ('male', 'female'):
        h = hist(hl[f'{g} {o} N={N}'])
        v = valid(g, o)
        E(set(h) == set(v), f'{g} {o}: support is the set of valid styles ({sorted(set(h) ^ set(v))})')
        for nme in v:
            rep.rate(h.get(nme, 0), N, 1 / len(v), f'{g} {o} {nme}', 6.0)
    h = hist(hl[f'beard {o} N={N}'])
    E(len(h) == 13, f'beard {o}: all 13 styles including the blank one')
    for nme, c in h.items():
        rep.rate(c, N, 1 / 13, f'beard {o} {nme}', 6.0)
# no style from noChoose or restricted ones
E(not any(x in hist(hl[f'male ZzO_None N={N}']) for x in ('Hat', 'HatLong', 'MohawkShort', 'Cornrows', 'Messy', 'Short')), 'restricted and noChoose styles never drawn')
E('Messy' in hist(hl[f'male ZzO_HairA N={N}']), 'a restricted style is valid for the outfit named in onlyFor when the world is old enough')
E('Short' not in hist(hl[f'male ZzO_HairA N={N}']), 'minWorldAge above the age of a new world excludes the style')
E('Cornrows' in hist(hl[f'male  N={N}']) and 'Hat' not in hist(hl[f'male  N={N}']), 'empty outfit name: restrictions do not apply, noChoose still does')
# outfit definitions
def share_check(h, name, p, what):
    rep.rate(h.get(name, 0), N, p, what, 6.0)

hA = hist(hl[f'male ZzO_HairA N={N}'])
vA = valid('male', 'ZzO_HairA')
share_check(hA, 'CrewCut', .2 + .7 / len(vA), 'HairA CrewCut')
share_check(hA, 'Picard', .1, 'HairA Picard (named, no such style exists in the list)')
hAf = hist(hl[f'female ZzO_HairA N={N}'])
share_check(hAf, 'CrewCut', .2 + .7 / len(valid('female', 'ZzO_HairA')), 'HairA female takes the shared haircut entry')
E('Picard' in hAf, 'named haircut is used as written even for a sex that has no such style')
hB = hist(hl[f'male ZzO_HairB N={N}'])
share_check(hB, 'Recede', .25 + .75 / len(valid('male', 'ZzO_HairB')), 'HairB male Recede (25 + random 15 + leftover 60)')
hBf = hist(hl[f'female ZzO_HairB N={N}'])
share_check(hBf, 'Long', .30 + .60 / len(valid('female', 'ZzO_HairB')), 'HairB female Long')
share_check(hBf, '<empty>', .10, 'HairB female "null" gives the empty name')
bB = hist(hl[f'beard ZzO_HairB N={N}'])
share_check(bB, 'Full', .30 + .50 / 13, 'HairB beard Full')
share_check(bB, '<empty>', .20 + .50 / 13, 'HairB beard null')
EQ(hist(hl[f'male ZzO_HairC N={N}']), {'MohawkFan': N}, 'definition may name a restricted style')
EQ(hist(hl[f'beard ZzO_HairC N={N}']), {'Goatee': N}, 'beard definition')
hE = hist(hl[f'male ZzO_HairE N={N}'])
share_check(hE, 'Recede', .70, 'entries are cut at the running total (70 then 50)')
share_check(hE, 'Short', .30, 'second entry gets only the rest up to 100')
EQ(hist(hl[f'male ZzO_HairF N={N}']), {'<empty>': N}, 'null haircut')
EQ(hist(hl[f'beard ZzO_HairF N={N}']), {'<empty>': N}, 'null beard')
hG = hist(hl[f'male ZzO_HairG N={N}'])
share_check(hG, 'Recede', .30 + .70 / len(valid('male', 'ZzO_HairG')), 'HairG male uses the shared entry when it has no male entry')
share_check(hist(hl[f'female ZzO_HairG N={N}']), 'Long', .50 + .50 / len(valid('female', 'ZzO_HairG')), 'HairG female uses its own entry')
EQ(hist(hl[f'male zzo_hairH N={N}']), {'Recede': N}, 'definition matches the outfit name exactly')
E(len(hist(hl[f'male ZzO_HairH N={N}'])) > 20, 'definition name case matters')
EQ(hist(hl[f'male ZzO_HairI N={N}']), {'Recede': N}, 'first definition of an outfit wins')
col = hist(hl[f'colour ZzO_Hair N={N}'])
rep.rate(col.get('ImmutableColor (0.1,0.2,0.3,1.0)', 0), N, .4, 'forced hair colour 40 percent')
E(len(col) == 21, 'rest are the 20 common colours')
colr = hist(hl[f'colour ZzO_Names N={N}'])
E(len(colr) == 20, 'no definition: only the common colours')
for c, k in colr.items():
    rep.rate(k, N, 1 / 20, f'common colour {c}', 6.0)

sys.exit(0 if rep.done() else 1)
