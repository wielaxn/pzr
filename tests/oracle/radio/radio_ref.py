"""Reference reader for radio data files (written from spec/data/radio-data.md). Produces the channel table the game holds."""
import os, re, struct, xml.etree.ElementTree as ET
sys_path = os.path.join(os.path.dirname(__file__), '..', 'translations')
import sys; sys.path.insert(0, sys_path)
import translator_ref as T

class Invalid(Exception): pass          # a file that cannot be read (skipped)
class Abort(Exception): pass            # an error while building scripts (stops radio set-up)

def f32(x): return struct.unpack('f', struct.pack('f', x))[0]
def java_int(s):
    s = s.strip()
    if not re.fullmatch(r'[+-]?\d+', s): raise ValueError(s)
    v = int(s)
    if not -2**31 <= v < 2**31: raise ValueError(s)
    return v
def java_float(s):
    s = s.strip().rstrip('fFdD') if re.fullmatch(r'\s*[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?[fFdD]?\s*', s) else None
    if s is None: raise ValueError('float')
    return f32(float(s))

CATS = {'Undefined', 'Radio', 'Television', 'Military', 'Amateur', 'Bandit', 'Emergency', 'Other'}

def attr(e, name):
    v = e.get(name)
    if v is None: raise Abort('missing attribute ' + name)
    return v.strip()

def read_file(path):
    try:
        root = ET.parse(path).getroot()
    except Exception:
        raise Invalid('xml')
    rd = root if root.tag == 'RadioData' else root.find('.//RadioData')
    if rd is None: raise Invalid('no RadioData')
    guid, version = None, 0
    for ri in rd.findall('RootInfo'):
        for c in ri:
            if c.tag.strip() == 'Version':
                try: version = java_int(''.join(c.itertext()))
                except ValueError: raise Invalid('version')
            elif c.tag.strip() == 'FileGUID':
                guid = ''.join(c.itertext())
    if guid is None or version < 0: raise Invalid('root info')
    return rd, guid

def load_broadcast(b, script, adverts_by_guid, table, advert=False):
    bid = attr(b, 'ID'); st = java_int(attr(b, 'timestamp')); en = java_int(attr(b, 'endstamp'))
    seg = attr(b, 'isSegment').lower() == 'true'
    cat = attr(b, 'advertCat')
    lines = []
    for l in b.findall('LineEntry'):
        lid = attr(l, 'ID'); r = attr(l, 'r'); g = attr(l, 'g'); bb = attr(l, 'b')
        codes = attr(l, 'codes') if l.get('codes') is not None else None
        text = T.get_text_noargs(table, 'RD_' + lid)
        if text is None: text = 'RD_' + lid
        lines.append(dict(id=lid, text=text, r=f32(java_float(r) / 255.0), g=f32(java_float(g) / 255.0),
                          b=f32(java_float(bb) / 255.0), fx=codes if codes is not None else ''))
    bc = dict(id=bid, start=st, end=en, lines=lines, advert=cat if (not seg and cat.lower() != 'none' and cat in adverts_by_guid) else None)
    ok = False
    if bid is not None:
        if seg: ok = True
        elif st >= 0 and en > st:
            if not script['broadcasts'] or script['broadcasts'][-1]['end'] <= st: ok = True
    if ok: script['broadcasts'].append(bc)

def load_scripts(parent, adverts_by_guid, table, advert):
    out = []
    for s in parent.findall('ScriptEntry'):
        sc = dict(id=attr(s, 'ID'), name=attr(s, 'name'), lo=java_int(attr(s, 'loopmin')), hi=java_int(attr(s, 'loopmax')),
                  broadcasts=[], exits=[])
        for n in s:
            if n.tag == 'BroadcastEntry': load_broadcast(n, sc, adverts_by_guid, table, advert)
            elif not advert and n.tag == 'ExitOptions':
                for eo in n.findall('ExitOption'):
                    name = attr(eo, 'script'); ch = java_int(attr(eo, 'chance')); dl = java_int(attr(eo, 'delay'))
                    if sum(e['chance'] for e in sc['exits']) + ch <= 100:
                        sc['exits'].append(dict(script=name, chance=ch, delay=dl))
        out.append(sc)
    return out

def load_channels(rd, table):
    """returns list of channel dicts (in file order), raising Abort on attribute / number / category errors"""
    adverts = {}
    for a in rd.findall('Adverts'):
        for sc in load_scripts(a, adverts, table, True):
            if sc['name'] not in adverts: adverts[sc['id']] = sc
    chans, found = [], False
    for c in rd.findall('Channels'):
        found = True
        for ce in c.findall('ChannelEntry'):
            cid, name, cat, freq, start = attr(ce, 'ID'), attr(ce, 'name'), attr(ce, 'cat'), attr(ce, 'freq'), attr(ce, 'startscript')
            try: freq = java_int(freq)
            except ValueError: raise Abort('freq')
            if cat not in CATS: raise Abort('category')
            ch = dict(id=cid, name=name, cat=cat, freq=freq, start=start, scripts={})
            for sc in load_scripts(ce, adverts, table, False):
                if sc['name'] not in ch['scripts']: ch['scripts'][sc['name']] = sc
            chans.append(ch)
    if not found: raise Invalid('no channels')
    return chans, adverts
