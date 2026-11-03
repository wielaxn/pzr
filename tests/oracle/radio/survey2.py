import xml.etree.ElementTree as ET, collections
root = ET.parse('.local/oracle-install/media/radio/RadioData.xml').getroot()
adv = {s.get('ID'): s for s in root.find('Adverts')}
print('adverts', [(s.get('name'), len(s.findall('BroadcastEntry'))) for s in adv.values()])
c = collections.Counter()
for ch in root.find('Channels'):
    print(ch.get('ID')[:8], ch.get('name'), ch.get('freq'), ch.get('cat'), 'start=' + ch.get('startscript'), [ (s.get('name'), len(s.findall('BroadcastEntry'))) for s in ch.findall('ScriptEntry')])
    for s in ch.findall('ScriptEntry'):
        for b in s.findall('BroadcastEntry'):
            c[b.get('advertCat') in adv] += 1
print('broadcasts with advert category', c)
# line id uniqueness, timestamps ordering
ids = collections.Counter(l.get('ID') for l in root.iter('LineEntry'))
print('lines', sum(ids.values()), 'unique ids', len(ids), 'dups', sum(1 for v in ids.values() if v > 1))
bad = 0
for s in root.find('Channels').iter('ScriptEntry'):
    prev = None
    for b in s.findall('BroadcastEntry'):
        st, en = int(b.get('timestamp')), int(b.get('endstamp'))
        if not (st >= 0 and en > st) or (prev is not None and prev > st): bad += 1
        prev = en
print('broadcasts with bad timestamps or overlap', bad)
codes = collections.Counter()
import re
for l in root.iter('LineEntry'):
    if l.get('codes'):
        for cc in l.get('codes').split(','): codes[re.sub(r'[+-]?\d+$', '', cc)] += 1
print(codes)
print('freq unique', len(set(ch.get('freq') for ch in root.find('Channels'))))
