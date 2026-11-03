#!/usr/bin/env python3
"""Generate the radio dump probe: python3 gen_dump_probe.py OUT.lua [XML ...] (default: the stock RadioData.xml, whose script names
are read as data so the probe can ask the channels for their scripts by name)."""
import sys, xml.etree.ElementTree as ET
out = sys.argv[1]
xmls = sys.argv[2:] or ['.local/oracle-install/media/radio/RadioData.xml']
names = {}
for x in xmls:
    try:
        root = ET.parse(x).getroot()
    except Exception:
        continue
    chs = root.find('.//Channels')
    for ch in (chs if chs is not None else []):
        names.setdefault(int(ch.get('freq')), [])
        for s in ch.findall('ScriptEntry'):
            if s.get('name') not in names[int(ch.get('freq'))]:
                names[int(ch.get('freq'))].append(s.get('name'))
lines = ['SCRIPTS = {']
for f, ns in names.items():
    lines.append('  [%d] = {%s},' % (f, ', '.join('"%s"' % n.replace('"', '\\"') for n in ns)))
lines.append('}')
lines.append(open(__file__.replace('gen_dump_probe.py', 'probes/r1_dump_body.lua')).read())
open(out, 'w').write('\n'.join(lines))
