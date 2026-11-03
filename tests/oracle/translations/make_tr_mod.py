#!/usr/bin/env python3
"""usage: make_tr_mod.py NAME SRC_DIR -> builds $PZR_MODS/NAME (default .local/scratch/tr_mods/NAME) from the tree in SRC_DIR
(folders `common` and `42`, each holding media/...), adding mod.info (name=id=NAME) and the empty AnimSets/actiongroups
folders the game probes in every mod directory."""
import sys, os, shutil
S = os.environ.get('PZR_MODS', '.local/scratch/tr_mods')
name, src = sys.argv[1], sys.argv[2]
d = f'{S}/{name}'
shutil.rmtree(d, ignore_errors=True)
for sub in ('common', '42'):
    os.makedirs(f'{d}/{sub}/media', exist_ok=True)
    if os.path.isdir(f'{src}/{sub}'):
        shutil.copytree(f'{src}/{sub}', f'{d}/{sub}', dirs_exist_ok=True)
    for dd in ('AnimSets', 'actiongroups'):
        os.makedirs(f'{d}/{sub}/media/{dd}', exist_ok=True)
open(f'{d}/42/mod.info', 'w').write(f'name={name}\nid={name}\ndescription=scratch translation mod\n')
print(d)
