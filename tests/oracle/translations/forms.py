#!/usr/bin/env python3
"""Malformed / unusual translation file forms for experiment T5. Each form is a mod `TrF<name>` with a single
Translate/EN/UI.json. usage: forms.py build  (writes tests/oracle/translations/mods/TrF*)"""
import os, sys
FORMS = {
 'num': b'{"UI_ZzOk": "fine", "UI_ZzNum": 5}',
 'null': b'{"UI_ZzOk": "fine", "UI_ZzNull": null}',
 'bool': b'{"UI_ZzOk": "fine", "UI_ZzBool": true}',
 'arr': b'{"UI_ZzOk": "fine", "UI_ZzArr": ["a"]}',
 'obj': b'{"UI_ZzOk": "fine", "UI_ZzObj": {"a": "b"}}',
 'comma': b'{"UI_ZzOk": "fine", "UI_ZzB": "b",}',
 'squote': b"{'UI_ZzOk': 'fine', 'UI_ZzS': 'single'}",
 'unquoted': b'{UI_ZzOk: "fine", UI_ZzU: "unq"}',
 'comment': b'{"UI_ZzOk": "fine", /* c */ "UI_ZzC": "cm" // tail\n}',
 'dup': b'{"UI_ZzOk": "fine", "UI_ZzD": "1", "UI_ZzD": "2"}',
 'empty': b'',
 'blank': b'  \n ',
 'bom': b'\xef\xbb\xbf{"UI_ZzOk": "fine"}',
 'toparr': b'["UI_ZzOk", "fine"]',
 'trunc': b'{"UI_ZzOk": "fine", "UI_ZzT": "cut',
 'esc': '{"UI_ZzOk": "fine", "UI_ZzE": "caf\\u00e9 \\/ \\"q\\" \\\\ tab\\t nl\\n end", "UI_ZzNum2": "5"}'.encode(),
 'rawnl': b'{"UI_ZzOk": "fine", "UI_ZzN": "line1\nline2"}',
 'semi': b'{"UI_ZzOk": "fine"; "UI_ZzSemi": "sm"}',
 'eq': b'{"UI_ZzOk": "fine", "UI_ZzEq" = "eq"}',
 'trailtext': b'{"UI_ZzOk": "fine"} garbage',
 'keysonly': b'{"UI_ZzOk": "fine", "UI_ZzK": ""}',
 'bigint': b'{"UI_ZzOk": "fine", "UI_ZzBig": 12345678901234567890}',
}
if __name__ == '__main__':
    base = os.path.join(os.path.dirname(__file__), 'mods')
    for n, c in FORMS.items():
        d = f'{base}/TrF{n}/42/media/lua/shared/Translate/EN'
        os.makedirs(d, exist_ok=True)
        open(f'{d}/UI.json', 'wb').write(c)
    print(len(FORMS), 'forms')
