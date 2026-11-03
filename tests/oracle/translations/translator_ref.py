"""Reference reader of the translation rules (written from spec/data/translations.md). Used by the checkers."""
import json, os, re
ROOT = '.local/oracle-install/media/lua/shared/Translate'
FORMAT_TOKEN = re.compile(r'%%|%([1-9])')

def format_fix(v):
    return FORMAT_TOKEN.sub(lambda m: '%%' if m.group(1) is None else '%' + m.group(1) + '$s', v)

def load_file(root, lang, name):
    p = f'{root}/{lang}/{name}.json'
    if not os.path.exists(p):
        return None
    return json.load(open(p, encoding='utf-8'))

def merge(table, data):
    for k, v in data.items():
        if k not in table or v != '':
            table[k] = format_fix(v)

def stack(lang, base_of=lambda l: None, default='EN'):
    s, seen, cur = [], set(), lang
    while cur is not None and cur not in seen:
        seen.add(cur); s.append(cur); cur = base_of(cur)
    if default not in seen:
        s.append(default)
    return list(reversed(s))

def build_table(name, lang, mods=()):
    """mods: list of (commonRoot, versionRoot) translation roots in mod order (each is a path holding <LANG>/<name>.json)"""
    t = {}
    for l in stack(lang):
        d = load_file(ROOT, l, name)
        if d is not None:
            merge(t, d)
        for m in mods:
            d = load_file(m, l, name)
            if d is not None:
                merge(t, d)
    return t

SPEC = re.compile(r'%(\d+\$)?([-#+ 0,(<]*)(\d+)?(\.\d+)?([a-zA-Z%])')

def java_format_noargs(text):
    """String.format(text) with no arguments, for the specifiers that occur in the data: returns (result, ok).
    ok False = the format failed (missing argument or bad specifier)."""
    out, i = [], 0
    while i < len(text):
        c = text[i]
        if c != '%':
            out.append(c); i += 1; continue
        m = SPEC.match(text, i)
        if not m:
            return text, False
        if m.group(5) == '%':
            out.append('%')
        elif m.group(5) == 'n':
            out.append('\n')
        else:
            return text, False
        i = m.end()
    return ''.join(out), True

def get_text_noargs(table, key):
    v = table.get(key)
    if v is None:
        return None
    if '<br>' in v or '<BR>' in v:
        v = v.replace('<br>', '\n').replace('<BR>', '\n')
    r, ok = java_format_noargs(v)
    return r

# getText routes a key to a table by its leading text; a key with none of these starts is never found by getText
ROUTES = [('UI_', 'UI'), ('Moodles_', 'Moodles'), ('SurvivalGuide_', 'SurvivalGuide'), ('Farming_', 'Farming'),
          ('IGUI_', 'IG_UI'), ('ContextMenu_', 'ContextMenu'), ('GameSound_', 'GameSound'), ('Sandbox_', 'Sandbox'),
          ('Tooltip_', 'Tooltip'), ('Challenge_', 'Challenge'), ('MakeUp', 'MakeUp'), ('Stash_', 'Stash'),
          ('RM_', 'Recorded_Media'), ('SurvivorName_', 'SurvivorNames'), ('SurvivorSurname_', 'SurvivorNames'),
          ('Attributes_', 'Attributes'), ('Fluid_', 'Fluids'), ('Print_Media_', 'Print_Media'),
          ('Print_Text_', 'Print_Text'), ('EC_', 'Entity'), ('RD_', 'RadioData'), ('BODYPART_', 'BodyParts'),
          ('MapLabel_', 'MapLabel'), ('credits_', 'Credits'), ('AEBS_', 'DynamicRadio')]

def route(key):
    for p, f in ROUTES:
        if key.startswith(p):
            return f
    return None
