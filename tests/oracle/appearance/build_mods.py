#!/usr/bin/env python3
"""Build the invented scratch mods for the appearance experiments (nothing here is game material).

usage: build_mods.py [OUT_DIR]       (default .local/scratch/appearance_mods, or $PZR_MODS)

Creates three mods, ids ZzApp, ZzAppB, ZzAppC (load them in this order with --extra-mod):
  ZzApp   own clothing items, items scripts, outfits, decals, hair, beard, voices
  ZzAppB  overrides and the quirks of merging (same names, nameless entries, files only in common/)
  ZzAppC  broken files in the version folder with valid files in common/

Every guid is invented: 'aaaaaaaa-0000-4000-8000-<12 digits>'. A mod's own guids are written without the mod
prefix in the mod's fileGuidTable.xml and in its clothing.xml; the game prefixes both with '<mod id>-'.
"""
import os, shutil, sys

OUT = sys.argv[1] if len(sys.argv) > 1 else os.environ.get('PZR_MODS', '.local/scratch/appearance_mods')
BOM = '﻿'
_n = [0]


def guid():
    _n[0] += 1
    return 'aaaaaaaa-0000-4000-8000-%012d' % _n[0]


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf-8', newline='') as f:
        f.write(text)


def el(tag, val):
    return f'\t<{tag}>{val}</{tag}>\n'


def clothing_item_xml(g, extra='', **kw):
    """kw: tag -> value or list of values; extra: raw text appended inside the root"""
    s = '<?xml version="1.0" encoding="utf-8"?>\n<clothingItem>\n'
    if g:
        s += el('m_GUID', g)
    for k, v in kw.items():
        vals = v if isinstance(v, list) else [v]
        for x in vals:
            s += el(k, x)
    s += extra
    s += '</clothingItem>\n'
    return s


class Mod:
    def __init__(self, mid):
        self.mid = mid
        self.root = os.path.join(OUT, mid)
        shutil.rmtree(self.root, ignore_errors=True)
        self.table = []          # (path, guid) written to 42/media/fileGuidTable.xml
        self.table_common = []   # written to common/media/fileGuidTable.xml
        self.items = []          # script items: (name, location, clothing item name)
        write(f'{self.root}/42/mod.info', f'name={mid}\nid={mid}\ndescription=scratch\n')
        os.makedirs(f'{self.root}/common/media', exist_ok=True)

    def item_file(self, name, text, register=True, g=None, location=None, script=True, common=False):
        sub = 'common' if common else '42'
        write(f'{self.root}/{sub}/media/clothing/clothingItems/{name}.xml', text)
        if register:
            (self.table_common if common else self.table).append((f'media/clothing/clothingItems/{name}.xml', g))
        if script:
            self.items.append((name, location or 'base:shirt', name))

    def finish(self):
        for sub, table in (('42', self.table), ('common', self.table_common)):
            if table:
                s = '<?xml version="1.0" encoding="utf-8"?>\n<fileGuidTable>\n'
                for p, g in table:
                    s += f'\t<files>\n\t\t<path>{p}</path>\n\t\t<guid>{g}</guid>\n\t</files>\n'
                s += '</fileGuidTable>\n'
                write(f'{self.root}/{sub}/media/fileGuidTable.xml', s)
        if self.items:
            s = 'module %s\n{\n    imports { Base }\n' % self.mid
            for name, loc, cname in self.items:
                s += ('    item %s\n    {\n        DisplayCategory = Clothing,\n        ItemType = base:clothing,\n'
                      '        BodyLocation = %s,\n        ClothingItem = %s,\n    }\n' % (name, loc, cname))
            s += '}\n'
            write(f'{self.root}/42/media/scripts/{self.mid.lower()}_items.txt', s)


# ----------------------------------------------------------------------------------------------------------
# ZzApp
# ----------------------------------------------------------------------------------------------------------
A = Mod('ZzApp')
G = {}   # clothing item name -> guid


def simple(name, location, **kw):
    G[name] = guid()
    A.item_file(name, clothing_item_xml(G[name], **kw), g=G[name], location=location)
    return G[name]


# dress items: one location each, a plain base texture
LOCS = {'A': 'base:hat', 'B': 'base:shirt', 'C': 'base:jacket', 'D': 'base:shoes', 'E': 'base:socks', 'F': 'base:hands',
        'G': 'base:belt', 'H': 'base:scarf', 'I': 'base:necklace', 'J': 'base:tanktop', 'K': 'base:tshirt', 'L': 'base:pants'}
for k, loc in LOCS.items():
    simple(f'ZzIt{k}', loc, m_BaseTextures=f'zz\\tex_{k}')
# variants at the same location as ZzItC (jacket) and ZzItD (shoes)
for i in range(1, 4):
    simple(f'ZzSub{i}', 'base:jacket', m_BaseTextures=f'zz\\sub{i}')
for i in range(1, 3):
    simple(f'ZzSubT{i}', 'base:shoes', m_BaseTextures=f'zz\\subt{i}')
# a nested variant list: sub of sub (second level)
simple('ZzNest1', 'base:jacket', m_BaseTextures='zz\\nest1')
simple('ZzNest2', 'base:jacket', m_BaseTextures='zz\\nest2')
# property items
simple('ZzHueI', 'base:hat', m_AllowRandomHue='true', m_AllowRandomTint='false', m_BaseTextures='zz\\hue')
simple('ZzTintI', 'base:shirt', m_AllowRandomHue='false', m_AllowRandomTint='true', m_BaseTextures='zz\\tint')
simple('ZzBothI', 'base:jacket', m_AllowRandomHue='true', m_AllowRandomTint='true', m_BaseTextures='zz\\both')
simple('ZzTexI', 'base:shoes', m_BaseTextures=['zz\\base0', 'zz\\base1', 'zz\\base2'],
       textureChoices=['zz\\choice0', 'zz\\choice1', 'zz\\choice2', 'zz\\choice3'])
simple('ZzDecalI', 'base:tshirt', m_DecalGroup='ZzGrpAll', m_BaseTextures='zz\\decal')
simple('ZzDecalMiss', 'base:socks', m_DecalGroup='ZzNoSuchGroup', m_BaseTextures='zz\\decalmiss')
simple('ZzDecalGame', 'base:belt', m_DecalGroup='tshirtSPIFFO', m_BaseTextures='zz\\decalgame')
simple('ZzDecalBlank', 'base:scarf', m_DecalGroup='   ', m_BaseTextures='zz\\decalblank')
# spawn-with: one game guid (placeholder replaced below once the game guid is known) and one own guid
G['ZzSpawnTarget'] = guid()
A.item_file('ZzSpawnTarget', clothing_item_xml(G['ZzSpawnTarget'], m_BaseTextures='zz\\spawned'), g=G['ZzSpawnTarget'],
            location='base:necklace_long')
SPAWN_GAME_GUID = 'ec6e8d76-9aee-47bc-a8ab-3dd7f9a2e0fd'  # replaced by build step: the game's own guid of an elbow pad file
# Slots: two hats, a full hat, a mask
simple('ZzHat2', 'base:hat', m_BaseTextures='zz\\hat2')
simple('ZzFullHat', 'base:fullhat', m_BaseTextures='zz\\fullhat')
simple('ZzMaskI', 'base:mask', m_BaseTextures='zz\\mask')
simple('ZzJacket2', 'base:jacket', m_BaseTextures='zz\\jacket2')
simple('ZzSkirtI', 'base:skirt', m_BaseTextures='zz\\skirt')
simple('ZzPantsI', 'base:pants', m_BaseTextures='zz\\pants')
# masks: torso hidden / not
simple('ZzTorsoMask', 'base:jacket', m_Masks=['12', '13'], m_BaseTextures='zz\\tmask')
simple('ZzChestMask', 'base:jacket', m_Masks=['12'], m_BaseTextures='zz\\cmask')
simple('ZzTorsoWhole', 'base:jacket', m_Masks=['1'], m_BaseTextures='zz\\twhole')
# case: script spells the clothing item differently from the file
G['ZzCaseFile'] = guid()
A.item_file('ZzCaseFile', clothing_item_xml(G['ZzCaseFile'], m_BaseTextures='zz\\casefile'), g=G['ZzCaseFile'], script=False)
A.items.append(('ZzCaseItem', 'base:necklace', 'zzcasefile'))
# malformed asset (a real file in the table, script item points at it)
G['ZzMalformed'] = guid()
A.item_file('ZzMalformed', '<?xml version="1.0"?>\n<clothingItem>\n<m_MaleModel>x</m_FemaleModel>\n', g=G['ZzMalformed'],
            location='base:necklace')
# in the table, file missing on disk
G['ZzNoFile'] = guid()
A.table.append(('media/clothing/clothingItems/ZzNoFile.xml', G['ZzNoFile']))
A.items.append(('ZzNoFileItem', 'base:necklace', 'ZzNoFile'))
# file on disk, not in the table
write(f'{A.root}/42/media/clothing/clothingItems/ZzNotInTable.xml', clothing_item_xml(guid(), m_BaseTextures='zz\\nit'))
A.items.append(('ZzNotInTableItem', 'base:necklace', 'ZzNotInTable'))

# file whose own m_GUID differs from the table guid; two files sharing one table guid
G['ZzMismatch'] = guid()
A.item_file('ZzMismatch', clothing_item_xml('some-other-guid', m_BaseTextures='zz\\mismatch'), g=G['ZzMismatch'], location='base:necklace')
G['ZzDupGuidX'] = guid()
A.item_file('ZzDupGuidX', clothing_item_xml(G['ZzDupGuidX'], m_BaseTextures='zz\\dupx'), g=G['ZzDupGuidX'], location='base:scarf')
A.table.append(('media/clothing/clothingItems/ZzDupGuidY.xml', G['ZzDupGuidX']))
write(f'{A.root}/42/media/clothing/clothingItems/ZzDupGuidY.xml', clothing_item_xml(G['ZzDupGuidX'], m_BaseTextures='zz\\dupy'))
A.items.append(('ZzDupGuidY', 'base:belt', 'ZzDupGuidY'))
G['ZzDupGuidY'] = G['ZzDupGuidX']
# --- parse experiments (Lua views only) ---
G['ZzP_Full'] = guid()
A.item_file('ZzP_Full', clothing_item_xml(
    G['ZzP_Full'], m_MaleModel='Zz\\Dir\\m_full', m_FemaleModel='zz/dir/f_full', m_AltMaleModel='alt\\m', m_AltFemaleModel='alt/f',
    m_Static='true', m_BaseTextures=['t\\one', 't/two'], m_AttachBone='Bip01_Head', m_Masks=['12', '13', '5'],
    m_MasksFolder='media\\x', m_UnderlayMasksFolder='media\\y', textureChoices=['c\\1', 'c\\2', 'c\\3'],
    m_AllowRandomHue='true', m_AllowRandomTint='true', m_DecalGroup='ZzGrpA', m_Shader='fancy', m_HatCategory='Group01',
    m_SpawnWith=['x\\y', 'z']), g=G['ZzP_Full'])
G['ZzP_Min'] = guid()
A.item_file('ZzP_Min', '<?xml version="1.0" encoding="utf-8"?>\n<clothingItem/>\n', g=G['ZzP_Min'])
G['ZzP_Empty'] = guid()
A.item_file('ZzP_Empty', clothing_item_xml(G['ZzP_Empty'], m_MaleModel='', m_FemaleModel='', m_AltMaleModel='', m_BaseTextures='',
                                           textureChoices='', m_HatCategory='', m_DecalGroup=''), g=G['ZzP_Empty'])
for tag, hue, tint in (('B1', '1', 'true'), ('B2', ' true ', 'TRUE'), ('B3', 'yes', 'on'), ('B4', '', '0'),
                       ('B5', 'True', 'false'), ('B6', 'false', 'true')):
    G['ZzP_' + tag] = guid()
    A.item_file('ZzP_' + tag, clothing_item_xml(G['ZzP_' + tag], m_AllowRandomHue=hue, m_AllowRandomTint=tint), g=G['ZzP_' + tag])
G['ZzP_Dups'] = guid()
A.item_file('ZzP_Dups', clothing_item_xml(
    G['ZzP_Dups'], m_MaleModel=['first', 'second'], m_BaseTextures=['b1', 'b2'], m_AllowRandomHue=['true', 'false'],
    m_AllowRandomTint=['false', 'true'], textureChoices=['c1'], extra='\t<textureChoices>c2</textureChoices>\n'), g=G['ZzP_Dups'])
G['ZzP_Case'] = guid()
A.item_file('ZzP_Case', clothing_item_xml(G['ZzP_Case'], m_malemodel='lower', M_FemaleModel='upper', m_MaleModel='right',
                                          m_allowrandomhue='true', textureChoices='tc'), g=G['ZzP_Case'])
G['ZzP_Order'] = guid()
A.item_file('ZzP_Order', '<?xml version="1.0" encoding="utf-8"?>\n<clothingItem>\n\t<textureChoices>  padded\\one  </textureChoices>\n'
            '\t<!-- a comment -->\n\t<m_Unknown>zz</m_Unknown>\n\t<m_FemaleModel><![CDATA[cdata\\f]]></m_FemaleModel>\n'
            '\t<m_MaleModel>a&amp;b\\c</m_MaleModel>\n\t<m_BaseTextures>\n\t\ttextwithnewline\n\t</m_BaseTextures>\n'
            '\t<m_AllowRandomHue>true</m_AllowRandomHue>\n\t<m_GUID>%s</m_GUID>\n</clothingItem>\n' % G['ZzP_Order'], g=G['ZzP_Order'])
G['ZzP_Bom'] = guid()
A.item_file('ZzP_Bom', BOM + clothing_item_xml(G['ZzP_Bom'], m_MaleModel='bom'), g=G['ZzP_Bom'])
G['ZzP_BadRoot'] = guid()
A.item_file('ZzP_BadRoot', '<?xml version="1.0"?>\n<clothingitem>\n\t<m_MaleModel>x</m_MaleModel>\n</clothingitem>\n', g=G['ZzP_BadRoot'])
G['ZzP_WrongRoot'] = guid()
A.item_file('ZzP_WrongRoot', '<?xml version="1.0"?>\n<other>\n\t<m_MaleModel>x</m_MaleModel>\n</other>\n', g=G['ZzP_WrongRoot'])
G['ZzP_Empty0'] = guid()
A.item_file('ZzP_Empty0', '', g=G['ZzP_Empty0'])
G['ZzP_BadInt'] = guid()
A.item_file('ZzP_BadInt', clothing_item_xml(G['ZzP_BadInt'], m_MaleModel='after_bad', m_Masks=['abc', '5']), g=G['ZzP_BadInt'])
G['ZzP_Ext'] = guid()
A.item_file('ZzP_Ext', '<?xml version="1.0" encoding="utf-8"?>\n<clothingItem x_extends="ZzP_Full.xml">\n'
            '\t<m_FemaleModel>child_f</m_FemaleModel>\n\t<m_BaseTextures>child_base</m_BaseTextures>\n</clothingItem>\n', g=G['ZzP_Ext'])
G['ZzP_ExtGuid'] = guid()
A.item_file('ZzP_ExtGuid', '<?xml version="1.0" encoding="utf-8"?>\n<clothingItem x_extends="ZzApp-%s">\n'
            '\t<m_MaleModel>child_m</m_MaleModel>\n</clothingItem>\n' % G['ZzP_Full'], g=G['ZzP_ExtGuid'])
for i, cat in enumerate(['', '  ', 'nobeard', 'NoBeard', 'nohair', 'NOHAIR', 'nohairnobeard', 'NoHairNoBeard', 'Group01', 'hairy',
                         'xhairx', 'xnobeardx', 'Hair', 'default', 'nohair,nobeard']):
    n = f'ZzP_Hat{i:02d}'
    G[n] = guid()
    A.item_file(n, clothing_item_xml(G[n], m_HatCategory=cat), g=G[n])
HATCATS = ['', '  ', 'nobeard', 'NoBeard', 'nohair', 'NOHAIR', 'nohairnobeard', 'NoHairNoBeard', 'Group01', 'hairy', 'xhairx',
           'xnobeardx', 'Hair', 'default', 'nohair,nobeard']
for n, g in (('ZzP_Dec1', 'ZzGrpA'), ('ZzP_Dec2', 'ZzGrpB'), ('ZzP_Dec3', 'ZzGrpAll'), ('ZzP_Dec4', 'ZzGrpEmpty'),
             ('ZzP_Dec5', 'zzgrpa'), ('ZzP_Dec6', 'ZzGrpSelfDup'), ('ZzP_Dec7', 'ZzGrpMissingSub')):
    G[n] = guid()
    A.item_file(n, clothing_item_xml(G[n], m_DecalGroup=g), g=G[n])

# --- decals ---
def decal_file(name, texture='zz/tex', x=10, y=20, w=30, h=40, root='clothingDecal'):
    write(f'{A.root}/42/media/clothing/clothingDecals/{name}.xml',
          f'<?xml version="1.0" encoding="utf-8"?>\n<{root}>\n\t<texture>{texture}</texture>\n\t<x>{x}</x>\n\t<y>{y}</y>\n'
          f'\t<width>{w}</width>\n\t<height>{h}</height>\n</{root}>\n')
for n in ('ZzD1', 'ZzD2', 'ZzD3', 'ZzD0', 'ZzDSpiffo'):
    decal_file(n)
write(f'{A.root}/42/media/clothing/clothingDecals.xml', '''<?xml version="1.0" encoding="utf-8"?>
<clothingDecals>
	<group>
		<name>ZzGrpA</name>
		<decal>ZzD1</decal>
		<decal>ZzD2</decal>
	</group>
	<group>
		<name>ZzGrpB</name>
		<decal>ZzD3</decal>
		<group>ZzGrpA</group>
	</group>
	<group>
		<name>ZzGrpAll</name>
		<decal>ZzD0</decal>
		<group>ZzGrpB</group>
		<group>ZzGrpA</group>
		<group>zzgrpb</group>
		<group>NoSuchSub</group>
		<decal>ZzD0</decal>
	</group>
	<group>
		<name>ZzGrpEmpty</name>
	</group>
	<group>
		<name>ZzGrpSelfDup</name>
		<decal>ZzD1</decal>
		<decal>ZzD1</decal>
		<decal></decal>
	</group>
	<group>
		<name>ZzGrpMissingSub</name>
		<group>NoSuchSub</group>
	</group>
	<group>
		<name>TShirtSpiffo</name>
		<decal>ZzDSpiffo</decal>
	</group>
	<group>
		<name>ZzGrpDupName</name>
		<decal>ZzD1</decal>
	</group>
	<group>
		<name>zzgrpdupname</name>
		<decal>ZzD2</decal>
	</group>
</clothingDecals>
''')
A.items.append(('ZzP_DecDupName', 'base:shirt', 'ZzP_DecDupName'))
G['ZzP_DecDupName'] = guid()
A.item_file('ZzP_DecDupName', clothing_item_xml(G['ZzP_DecDupName'], m_DecalGroup='ZzGrpDupName'), g=G['ZzP_DecDupName'], script=False)

# --- hair, beard, voice (ZzApp) ---
write(f'{A.root}/42/media/hairStyles/hairStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<hairStyles>
	<male>
		<name>ZzHairM1</name>
		<model>skinned\\hair\\zz_m1</model>
		<texture>ZzTex</texture>
		<alternate category="default" style="Hat" />
		<alternate category="GROUP01" style="ZzHairM1" />
		<alternate category="Group01" style="Other" />
		<alternate category="nocat" />
		<alternate style="NoCategory" />
		<level>2</level>
		<trimChoices>CrewCut</trimChoices>
		<trimChoices>CrewCut</trimChoices>
		<trimChoices>Nonexistent</trimChoices>
		<growReference>true</growReference>
		<attachedHair>true</attachedHair>
		<noChoose>true</noChoose>
	</male>
	<male>
		<name>picard</name>
		<model>skinned/hair/zz_picard</model>
		<level>9</level>
	</male>
	<male>
		<name>ZzHairNoModel</name>
		<texture>F_Hair_White</texture>
	</male>
	<male>
		<name>ZzHairBlankTex</name>
		<model>skinned/hair/zz_blanktex</model>
		<texture></texture>
	</male>
	<male>
		<name>ZzHairNoTex</name>
		<model>skinned/hair/zz_notex</model>
	</male>
	<male>
		<name>ZzHairBadLevel</name>
		<model>skinned/hair/zz_badlevel</model>
		<level>abc</level>
	</male>
	<male>
		<name>ZzHairBoolForms</name>
		<model>skinned/hair/zz_bools</model>
		<growReference>1</growReference>
		<attachedHair> true </attachedHair>
		<noChoose>yes</noChoose>
	</male>
	<male>
		<name>ZzHairDup</name>
		<model>skinned/hair/zz_dup1</model>
		<level>1</level>
	</male>
	<male>
		<name>zzhairdup</name>
		<model>skinned/hair/zz_dup2</model>
		<level>2</level>
	</male>
	<male>
		<name>ZzHairFirstOnly</name>
		<name>ZzHairSecondName</name>
		<model>skinned/hair/zz_twonames</model>
		<level>1</level>
		<level>7</level>
	</male>
	<male>
		<name>ZzHairExtra</name>
		<model>skinned/hair/zz_extra</model>
		<bogus>1</bogus>
		<Level>5</Level>
	</male>
	<male>
		<name>ZzHairLvlA</name>
		<model>skinned/hair/zz_lvl</model>
		<level> 3 </level>
	</male>
	<male>
		<name>ZzHairLvlB</name>
		<model>skinned/hair/zz_lvl</model>
		<level>+4</level>
	</male>
	<male>
		<name>ZzHairLvlC</name>
		<model>skinned/hair/zz_lvl</model>
		<level>3.0</level>
	</male>
	<male>
		<name>ZzHairLvlD</name>
		<model>skinned/hair/zz_lvl</model>
		<level>2147483648</level>
	</male>
	<male>
		<name>ZzHairLvlE</name>
		<model>skinned/hair/zz_lvl</model>
		<level>-5</level>
	</male>
	<male>
		<name>ZzHairLvlF</name>
		<model>skinned/hair/zz_lvl</model>
		<level></level>
	</male>
	<male>
		<name>ZzHairLvlG</name>
		<model>skinned/hair/zz_lvl</model>
		<level>007</level>
	</male>
	<male>
		<name>ZzHairLvlH</name>
		<model>skinned/hair/zz_lvl</model>
		<level>0x10</level>
	</male>
	<male>
		<name>ZzHairLvlI</name>
		<model>skinned/hair/zz_lvl</model>
		<level>1e2</level>
	</male>
	<male>
		<name>ZzHairLvlJ</name>
		<model>skinned/hair/zz_lvl</model>
		<level>2147483647</level>
	</male>
	<male>
		<name>ZzHairLvlK</name>
		<model>skinned/hair/zz_lvl</model>
		<level>٣</level>
	</male>
	<female>
		<name>ZzHairF1</name>
		<model>skinned/hair/zz_f1</model>
		<alternate category="default" style="ZzHairF1" />
		<level>3</level>
	</female>
	<female>
		<name>BOB</name>
		<model>skinned/hair/zz_bob</model>
		<level>8</level>
	</female>
</hairStyles>
''')
write(f'{A.root}/42/media/hairStyles/beardStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<beardStyles>
	<style>
		<name>ZzBeard1</name>
		<model>skinned/beards/zz1</model>
		<level>4</level>
		<trimChoices>Chops</trimChoices>
		<growReference>true</growReference>
	</style>
	<style>
		<name>chops</name>
		<model>skinned/beards/zz_chops</model>
		<texture>ZzBeardTex</texture>
		<level>6</level>
	</style>
	<style>
		<name>ZzBeardNoModel</name>
	</style>
	<style>
		<name>ZzBeardDup</name>
		<model>skinned/beards/zz_dup1</model>
	</style>
	<style>
		<name>ZZBEARDDUP</name>
		<model>skinned/beards/zz_dup2</model>
		<level>2</level>
	</style>
</beardStyles>
''')
write(f'{A.root}/42/media/voiceStyles/voiceStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<voiceStyles>
	<style>
		<name>ZzV1</name>
		<prefix>ZzVoice</prefix>
		<voiceType>5</voiceType>
		<bodyTypeDefault>3</bodyTypeDefault>
	</style>
	<style>
		<name>ZzV2</name>
		<prefix>zzvoice</prefix>
		<voiceType>6</voiceType>
	</style>
	<style>
		<name>ZzV3</name>
		<prefix>voicemale</prefix>
		<voiceType>9</voiceType>
		<bodyTypeDefault>abc</bodyTypeDefault>
	</style>
	<style>
		<name>ZzV4</name>
		<prefix>ZzVoiceOther</prefix>
		<voiceType>-3</voiceType>
		<bodyTypeDefault>0</bodyTypeDefault>
	</style>
</voiceStyles>
''')
write(f'{A.root}/common/media/voiceStyles/voiceStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<voiceStyles>
	<style>
		<name>ZzVCommon</name>
		<prefix>ZzVoiceCommon</prefix>
	</style>
</voiceStyles>
''')

# --- outfits (ZzApp) ---
def ref(name, prob=None, subs=(), raw_prob=None):
    s = '\t\t<m_items>\n'
    if prob is not None:
        s += f'\t\t\t<probability>{prob}</probability>\n'
    if raw_prob is not None:
        s += f'\t\t\t<probability>{raw_prob}</probability>\n'
    s += f'\t\t\t<itemGUID>{G[name]}</itemGUID>\n'
    for sname in subs:
        s += f'\t\t\t<subItems>\n\t\t\t\t<itemGUID>{G[sname]}</itemGUID>\n\t\t\t</subItems>\n'
    s += '\t\t</m_items>\n'
    return s


def ref_nested(top, mid, leaves):
    s = '\t\t<m_items>\n\t\t\t<itemGUID>%s</itemGUID>\n\t\t\t<subItems>\n\t\t\t\t<itemGUID>%s</itemGUID>\n' % (G[top], G[mid])
    for l in leaves:
        s += '\t\t\t\t<subItems>\n\t\t\t\t\t<itemGUID>%s</itemGUID>\n\t\t\t\t</subItems>\n' % G[l]
    return s + '\t\t\t</subItems>\n\t\t</m_items>\n'


def outfit(female, name, items='', top=None, pants=None, hue=None, ptint=None, ttint=None, decal=None, extra=''):
    tag = 'm_FemaleOutfits' if female else 'm_MaleOutfits'
    s = f'\t<{tag}>\n'
    if name is not None:
        s += f'\t\t<m_Name>{name}</m_Name>\n'
    s += f'\t\t<m_Guid>{guid()}</m_Guid>\n'
    for k, v in (('m_Top', top), ('m_Pants', pants), ('m_AllowPantsHue', hue), ('m_AllowPantsTint', ptint),
                 ('m_AllowTopTint', ttint), ('m_AllowTShirtDecal', decal)):
        if v is not None:
            s += f'\t\t<{k}>{v}</{k}>\n'
    s += extra
    s += items
    s += f'\t</{tag}>\n'
    return s


NOD = dict(top='false', pants='false')   # no default pants and no default top
out = '<?xml version="1.0" encoding="utf-8"?>\n<outfitManager>\n'
for fem in (False, True):
    out += outfit(fem, 'ZzO_Probs', ref('ZzItA') + ref('ZzItB', '0.3') + ref('ZzItC', '0') + ref('ZzItD', '3') +
                  ref('ZzItE', '0.5') + ref('ZzItF', '-1') + ref('ZzItG', '0.05') + ref('ZzItH', '0.95') + ref('ZzItI', '1'), **NOD)
out += outfit(False, 'ZzO_BadProb', ref('ZzItA', 'abc') + ref('ZzItB', ' 0.5 ') + ref('ZzItC', '1e-1') + ref('ZzItD', '') +
              ref('ZzItE', '0.5') + ref('ZzItF', '0.5', raw_prob='0.9') + ref('ZzItG', '50%'), **NOD)
out += outfit(False, 'ZzO_Sub', ref('ZzItC', None, ['ZzSub1', 'ZzSub2', 'ZzSub3']) +
              ref('ZzItD', '0.5', ['ZzSubT1', 'ZzSubT2']) + ref('ZzItA', '0.2', ['ZzItB']), **NOD)
out += outfit(False, 'ZzO_Props', ref('ZzHueI') + ref('ZzTintI') + ref('ZzBothI') + ref('ZzTexI') + ref('ZzDecalI') +
              ref('ZzDecalMiss') + ref('ZzDecalGame') + ref('ZzDecalBlank'), **NOD)
out += outfit(False, 'ZzO_Default')
out += outfit(False, 'ZzO_Empty', **NOD)
out += outfit(False, 'ZzO_TopOnly', top='true', pants='false')
out += outfit(False, 'ZzO_PantsOnly', top='false', pants='true')
out += outfit(False, 'ZzO_PantsTint', top='false', pants='true', hue='false', ptint='true')
out += outfit(False, 'ZzO_PantsTexture', top='false', pants='true', hue='false', ptint='false')
out += outfit(False, 'ZzO_TopTexture', top='true', pants='false', ttint='false')
out += outfit(False, 'ZzO_TopNoDecal', top='true', pants='false', decal='false')
out += outfit(False, 'ZzO_TopTorsoHidden', ref('ZzTorsoMask'), top='true', pants='false')
out += outfit(False, 'ZzO_TopChestHidden', ref('ZzChestMask'), top='true', pants='false')
out += outfit(False, 'ZzO_TopWholeHidden', ref('ZzTorsoWhole'), top='true', pants='false')
out += outfit(False, 'ZzO_TopMaskInactive', ref('ZzTorsoMask', '0'), top='true', pants='false')
out += outfit(False, 'ZzO_Slots', ref('ZzItA') + ref('ZzHat2') + ref('ZzItB') + ref('ZzItL') + ref('ZzItD'), **NOD)
out += outfit(False, 'ZzO_FullHat', ref('ZzItA') + ref('ZzMaskI') + ref('ZzFullHat') + ref('ZzItB'), **NOD)
out += outfit(False, 'ZzO_Exclusive', ref('ZzPantsI') + ref('ZzSkirtI') + ref('ZzItB'), **NOD)
out += outfit(False, 'ZzO_Exclusive2', ref('ZzSkirtI') + ref('ZzPantsI') + ref('ZzItB'), **NOD)
out += outfit(False, 'ZzO_Order', ref('ZzItL') + ref('ZzItD') + ref('ZzItA') + ref('ZzItB') + ref('ZzItG') + ref('ZzItC'), **NOD)
out += outfit(False, 'ZzO_Broken', ref('ZzMalformed') + ref('ZzItA') + ref('ZzNoFile') +
              '\t\t<m_items>\n\t\t\t<itemGUID>no-such-guid</itemGUID>\n\t\t</m_items>\n', **NOD)
out += outfit(False, 'ZzO_Names', ref('ZzCaseFile') + ref('ZzItA'), **NOD)
out += outfit(False, None, ref('ZzItA'), **NOD)
out += outfit(False, 'ZzO_Dup', ref('ZzItA'), **NOD) + outfit(False, 'ZzO_Dup', ref('ZzItB'), **NOD)
out += outfit(False, 'ZzO_CaseDup', ref('ZzItA'), **NOD) + outfit(False, 'zzo_casedup', ref('ZzItB'), **NOD)
out += outfit(False, 'ZzO_Over', ref('ZzItA'), **NOD)
out += outfit(False, 'ZzO_MaleOnly', ref('ZzItA'), **NOD)
out += outfit(True, 'ZzO_FemaleOnly', ref('ZzItA'), **NOD)
out += outfit(False, 'ZzO_Hair', **NOD) + outfit(True, 'ZzO_Hair', **NOD)
out += outfit(False, 'ZzO_Nest', ref_nested('ZzItC', 'ZzSub1', ['ZzNest1', 'ZzNest2']), **NOD)
out += outfit(False, 'ZzO_GuidCase', ref('ZzItA').replace(G['ZzItA'], G['ZzItA'].upper()), **NOD)
out += outfit(False, 'ZzO_GuidPad', ref('ZzItA').replace(G['ZzItA'], '  ' + G['ZzItA'] + '  '), **NOD)
out += outfit(False, 'ZzO_GuidMod', ref('ZzItA').replace(G['ZzItA'], 'ZzApp-' + G['ZzItA']), **NOD)
out += outfit(False, 'ZzO_Mismatch', ref('ZzMismatch') + ref('ZzDupGuidX') + ref('ZzDupGuidY'), **NOD)
out += outfit(False, 'ZzO_Float', ref('ZzItA', '.5') + ref('ZzItB', '5.') + ref('ZzItC', 'NaN') + ref('ZzItD', 'INF') +
              ref('ZzItE', 'Infinity') + ref('ZzItF', '1f') + ref('ZzItG', '0x1p-1') + ref('ZzItH', ' +0.25 ') + ref('ZzItI', '-INF') +
              ref('ZzItJ', '1E-1') + ref('ZzItK', '0,5') + ref('ZzItL', '1_0'), **NOD)
out += outfit(False, 'ZzO_Bools2', top='true', pants='true', hue='1', ptint='abc', ttint='yes', decal='')
out += outfit(False, 'ZzO_Bools3', top='true', pants='true', hue='0', ptint='1', ttint='1', decal='true')
out += outfit(False, 'ZzO_Unknown', ref('ZzItA'), extra='\t\t<m_Bogus>1</m_Bogus>\n\t\t<m_TopTextures>a</m_TopTextures>\n'
                                                       '\t\t<m_PantsTextures>b</m_PantsTextures>\n', **NOD)
out += outfit(False, 'ZzO_Bools', ref('ZzItA'), top='0', pants='1', hue='FALSE', ptint=' true ', ttint='yes', decal='')
out += '</outfitManager>\n'
write(f'{A.root}/42/media/clothing/clothing.xml', out)

# item that spawns another with it
G['ZzSpawnI'] = guid()
A.item_file('ZzSpawnI', clothing_item_xml(G['ZzSpawnI'], m_BaseTextures='zz\\spawner',
                                          m_SpawnWith=[G['ZzSpawnTarget'], 'GAMEGUID']), g=G['ZzSpawnI'], location='base:belt')
# the outfit that uses it is appended by rewriting the clothing.xml tail
txt = open(f'{A.root}/42/media/clothing/clothing.xml', encoding='utf-8').read()
txt = txt.replace('</outfitManager>\n', outfit(False, 'ZzO_Spawn', ref('ZzSpawnI'), **NOD) + '</outfitManager>\n')
write(f'{A.root}/42/media/clothing/clothing.xml', txt)

# scripts for spawn replaced after the game guid is known (read from the install table at build time)
def game_guid(path):
    import xml.etree.ElementTree as ET
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '.local', 'oracle-install', 'media')
    for f in ET.parse(os.path.join(root, 'fileGuidTable.xml')).getroot().findall('files'):
        if f.find('path').text.lower() == path.lower():
            return f.find('guid').text
    raise SystemExit('game file not in table: ' + path)

GAME_ELBOW = game_guid('media/clothing/clothingItems/ElbowPad_Right_Tactical.xml')
p = f'{A.root}/42/media/clothing/clothingItems/ZzSpawnI.xml'
write(p, open(p, encoding='utf-8').read().replace('GAMEGUID', GAME_ELBOW))
A.finish()
with open(os.path.join(A.root, 'guids.txt'), 'w') as f:
    for k, v in sorted(G.items()):
        f.write(f'{k}\t{v}\n')

# ----------------------------------------------------------------------------------------------------------
# ZzAppB: overrides, merge quirks, game files redeclared
# ----------------------------------------------------------------------------------------------------------
B = Mod('ZzAppB')
GB = {}
GB['ZzBItem'] = guid()
B.item_file('ZzBItem', clothing_item_xml(GB['ZzBItem'], m_BaseTextures='zzb\\item'), g=GB['ZzBItem'], location='base:hat')
# redeclare a game clothing file under a new guid of this mod (the way a mod points an outfit at a game item)
GB['Denim'] = guid()
B.table.append(('media/clothing/clothingItems/Shirt_Denim.xml', GB['Denim']))
GB['Army'] = guid()
B.table.append(('media/clothing/clothingItems/Hat_Army.xml', GB['Army']))
# replace the content of a game clothing item file by path
B.item_file('Hat_GasMask', clothing_item_xml('ignored-guid', m_MaleModel='zzb\\gasmask_m', m_FemaleModel='zzb\\gasmask_f',
                                              m_BaseTextures='zzb\\gm', textureChoices='zzb\\gmc', m_HatCategory='nohair'),
            register=False, script=False)
# a clothing item file with a new guid declared for an existing script item name (case spelled differently)
def refb(g_, prob=None):
    s = '\t\t<m_items>\n'
    if prob:
        s += f'\t\t\t<probability>{prob}</probability>\n'
    return s + f'\t\t\t<itemGUID>{g_}</itemGUID>\n\t\t</m_items>\n'
outb = '<?xml version="1.0" encoding="utf-8"?>\n<outfitManager>\n'
def outfit_b(female, name, items='', **kw):
    return outfit(female, name, items, **kw)
outb += outfit_b(False, 'ZzO_Over', refb(GB['ZzBItem']), top='false', pants='false')
outb += outfit_b(False, 'police', refb(GB['Denim']) + refb(GB['Army'], '1'), top='false', pants='false')
outb += outfit_b(False, 'ZzO_BOnly', refb(GB['ZzBItem']), top='false', pants='false')
outb += outfit_b(True, 'ZzO_MaleOnly', refb(GB['ZzBItem']), top='false', pants='false')   # same name, other sex
outb += outfit_b(False, 'ZzO_Dup', refb(GB['ZzBItem']), top='false', pants='false') * 2
outb += outfit_b(False, 'ZzO_CaseDup', refb(GB['ZzBItem']), top='false', pants='false')
outb += '</outfitManager>\n'
write(f'{B.root}/42/media/clothing/clothing.xml', outb)
write(f'{B.root}/42/media/hairStyles/hairStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<hairStyles>
	<male>
		<model>skinned/hair/zzb_nameless</model>
		<level>4</level>
	</male>
	<male>
		<name>ZZHAIRM1</name>
		<model>skinned/hair/zzb_m1</model>
		<level>3</level>
	</male>
</hairStyles>
''')
write(f'{B.root}/common/media/hairStyles/beardStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<beardStyles>
	<style>
		<model>skinned/beards/zzb_nameless</model>
		<level>5</level>
	</style>
	<style>
		<name>ZzBeardCommon</name>
		<model>skinned/beards/zzb_common</model>
	</style>
</beardStyles>
''')
write(f'{B.root}/42/media/voiceStyles/voiceStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<voiceStyles>
	<style>
		<name>ZzVB1</name>
		<voiceType>2</voiceType>
	</style>
	<style>
		<name>ZzVB2</name>
		<prefix>ZZVOICE</prefix>
		<voiceType>8</voiceType>
	</style>
</voiceStyles>
''')
write(f'{B.root}/42/media/clothing/clothingDecals.xml', '''<?xml version="1.0" encoding="utf-8"?>
<clothingDecals>
	<group>
		<name>ZZGRPA</name>
		<decal>ZzDB1</decal>
	</group>
</clothingDecals>
''')
B.finish()
with open(os.path.join(B.root, 'guids.txt'), 'w') as f:
    for k, v in sorted(GB.items()):
        f.write(f'{k}\t{v}\n')

# ----------------------------------------------------------------------------------------------------------
# ZzAppC: broken files in the version folder, valid files in common/
# ----------------------------------------------------------------------------------------------------------
C = Mod('ZzAppC')
write(f'{C.root}/42/media/hairStyles/hairStyles.xml', '<?xml version="1.0"?>\n<hairStyles>\n<male><name>ZzBroken</name>\n')
write(f'{C.root}/common/media/hairStyles/hairStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<hairStyles>
	<male>
		<name>ZzHairC</name>
		<model>skinned/hair/zzc</model>
	</male>
</hairStyles>
''')
write(f'{C.root}/42/media/voiceStyles/voiceStyles.xml', '<?xml version="1.0"?>\n<otherRoot>\n<style><name>ZzVBadRoot</name><prefix>ZzVBR</prefix></style>\n</otherRoot>\n')
write(f'{C.root}/common/media/voiceStyles/voiceStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<voiceStyles>
	<style>
		<name>ZzVC</name>
		<prefix>ZzVoiceC</prefix>
	</style>
</voiceStyles>
''')
write(f'{C.root}/42/media/clothing/clothing.xml', '<?xml version="1.0"?>\n<outfitManager>\n<m_MaleOutfits><m_Name>ZzO_BrokenFile</m_Name>\n')
GC = guid()
C.item_file('ZzCItem', clothing_item_xml(GC, m_BaseTextures='zzc\\item'), g=GC, location='base:hat', common=True)
write(f'{C.root}/common/media/clothing/clothing.xml', f'''<?xml version="1.0" encoding="utf-8"?>
<outfitManager>
	<m_MaleOutfits>
		<m_Name>ZzO_FromCommon</m_Name>
		<m_Top>false</m_Top>
		<m_Pants>false</m_Pants>
		<m_items>
			<itemGUID>{GC}</itemGUID>
		</m_items>
	</m_MaleOutfits>
</outfitManager>
''')
write(f'{C.root}/42/media/hairStyles/beardStyles.xml', '')
write(f'{C.root}/common/media/hairStyles/beardStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<beardStyles>
	<style>
		<name>ZzBeardC</name>
		<model>skinned/beards/zzc</model>
	</style>
</beardStyles>
''')
C.finish()
print('built', A.root, B.root, C.root)

# ----------------------------------------------------------------------------------------------------------
# ZzAppD: x_include in clothing.xml, hair and voice files with an x_include attribute (ignored by plain readers)
# ----------------------------------------------------------------------------------------------------------
D = Mod('ZzAppD')
GD = {'a': guid(), 'b': guid(), 'c': guid()}
for k in 'abc':
    D.item_file(f'ZzDItem{k}', clothing_item_xml(GD[k], m_BaseTextures=f'zzd\\{k}'), g=GD[k], location={'a': 'base:hat', 'b': 'base:shirt', 'c': 'base:shoes'}[k])
write(f'{D.root}/42/media/clothing/clothing.xml', f'''<?xml version="1.0" encoding="utf-8"?>
<outfitManager x_include="ZzDInclude.xml">
	<m_MaleOutfits>
		<m_Name>ZzO_DMain</m_Name>
		<m_Top>false</m_Top>
		<m_Pants>false</m_Pants>
		<m_items>
			<itemGUID>{GD['a']}</itemGUID>
		</m_items>
	</m_MaleOutfits>
</outfitManager>
''')
write(f'{D.root}/42/media/clothing/ZzDInclude.xml', f'''<?xml version="1.0" encoding="utf-8"?>
<outfitManager>
	<m_MaleOutfits>
		<m_Name>ZzO_DIncluded</m_Name>
		<m_Top>false</m_Top>
		<m_Pants>false</m_Pants>
		<m_items>
			<itemGUID>{GD['b']}</itemGUID>
		</m_items>
	</m_MaleOutfits>
</outfitManager>
''')
write(f'{D.root}/42/media/hairStyles/hairStyles.xml', '''<?xml version="1.0" encoding="utf-8"?>
<hairStyles x_include="ZzDInclude.xml">
	<male>
		<name>ZzHairD</name>
		<model>skinned/hair/zzd</model>
	</male>
</hairStyles>
''')
write(f'{D.root}/42/media/hairStyles/ZzDInclude.xml', '''<?xml version="1.0" encoding="utf-8"?>
<hairStyles>
	<male>
		<name>ZzHairDIncluded</name>
		<model>skinned/hair/zzdi</model>
	</male>
</hairStyles>
''')
D.finish()
