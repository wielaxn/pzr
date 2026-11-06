#!/usr/bin/env python3
"""Builds the scratch mod .local/lua_vm/zzr_uni used by probes u02_modfile and u07_modfile2 (raw UTF-8 text, a byte order mark and CRLF line ends in mod Lua files).
usage: python3 tests/oracle/lua_vm/mkmod.py     then:  python3 tests/oracle/lua_vm/run.py u02_modfile --extra-mod .local/lua_vm/zzr_uni
Standard library only."""
import os, shutil
from pathlib import Path

root = Path(__file__).resolve().parents[3] / ".local/lua_vm/zzr_uni"
shutil.rmtree(root, ignore_errors=True)
lua = root / "42/media/lua/server"
lua.mkdir(parents=True)
for sub in ("AnimSets", "actiongroups"):
    (root / "42/media" / sub).mkdir(parents=True)
    (root / "common/media" / sub).mkdir(parents=True)
(root / "42/mod.info").write_text("name=zzr_uni\nid=zzr_uni\n")
(lua / "ZzrUni.lua").write_bytes(
    b'-- zzr_uni: Unicode text in a mod file (written for this project)\nZzrUni = {}\n'
    b'ZzrUni.eacute = "\xc3\xa9"\nZzrUni.euro = "\xe2\x82\xac"\nZzrUni.emoji = "\xf0\x9f\x98\x80"\n'
    b'ZzrUni.mixed = "a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80z"\nZzrUni.latin1 = "\xe9"\nZzrUni.single = \'\xc3\xa9\'\n'
    b'ZzrUni.long = [[\xc3\xa9\xe2\x82\xac]]\nZzrUni.escaped = "\\195\\169"\nZzrUni.comment_ok = true -- \xc3\xa9\xe2\x82\xac in a comment\n'
    b'ZzrUni[ "k\xc3\xa9" ] = 1\n')
(lua / "ZzrBom.lua").write_bytes(b"\xef\xbb\xbfZzrBom = 1\n")
(lua / "ZzrCrlf.lua").write_bytes(b'ZzrCrlf = {}\r\nZzrCrlf.long = [[a\r\nb]]\r\nZzrCrlf.str = "x" -- c\r\nZzrCrlf.n = 7\r\n')
(lua / "ZzrAfterBom.lua").write_bytes(b"ZzrAfterBom = 1\n")
print(root)
