#!/usr/bin/env python3
"""usage: make_radio_mod.py NAME SRC_DIR -> like translations/make_tr_mod.py, plus the fixtures whose extension the repository
refuses to hold (a radio file with a .dat extension, generated here from ZzMain.xml's structure)."""
import os, subprocess, sys
here = os.path.dirname(__file__)
name, src = sys.argv[1], sys.argv[2]
subprocess.check_call([sys.executable, os.path.join(here, '..', 'translations', 'make_tr_mod.py'), name, src])
d = os.path.join(os.environ.get('PZR_MODS', '.local/scratch/tr_mods'), name, '42', 'media', 'radio')
xml = open(os.path.join(d, 'ZzSecond.xml')).read()
xml = xml.replace('11111111-aaaa-bbbb-cccc-000000000002', '11111111-aaaa-bbbb-cccc-000000000012').replace('ZzSecondFile150000', 'ZzDatFile').replace('150000', '150110').replace('ZzSecondFileNew', 'ZzDatFileNew').replace('150030', '150111')
open(os.path.join(d, 'ZzNotXml.dat'), 'w').write(xml)
