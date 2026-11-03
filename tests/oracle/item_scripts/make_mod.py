#!/usr/bin/env python3
"""usage: mkmod.py NAME file1=path ... -> creates $S/mods/NAME with mod.info and scripts"""
import sys,os,shutil
S=os.environ.get('PZR_MODS', '.local/scratch/item_script_mods')
name=sys.argv[1]
d=f'{S}/{name}'
shutil.rmtree(d,ignore_errors=True)
for sub in ('common/media','42/media/scripts'):
    os.makedirs(f'{d}/{sub}')
for dd in ('AnimSets','actiongroups'):
    os.makedirs(f'{d}/common/media/{dd}'); os.makedirs(f'{d}/42/media/{dd}')
open(f'{d}/42/mod.info','w').write(f'name={name}\nid={name}\ndescription=scratch\n')
for a in sys.argv[2:]:
    rel,src=a.split('=',1)
    dst=f'{d}/42/media/scripts/{rel}'
    os.makedirs(os.path.dirname(dst),exist_ok=True)
    shutil.copy(src,dst)
