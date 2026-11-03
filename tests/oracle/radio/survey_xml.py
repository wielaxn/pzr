#!/usr/bin/env python3
"""Inventory of media/radio/RadioData.xml (class A read as data): element paths, attributes, value forms, counts."""
import xml.etree.ElementTree as ET, collections, re, sys
P = sys.argv[1] if len(sys.argv) > 1 else '.local/oracle-install/media/radio/RadioData.xml'
root = ET.parse(P).getroot()
paths = collections.Counter(); attrs = collections.defaultdict(collections.Counter); samples = {}
def walk(e, path):
    p = path + '/' + e.tag
    paths[p] += 1
    for a, v in e.attrib.items():
        attrs[p][a] += 1
        samples.setdefault((p, a), set())
        if len(samples[(p, a)]) < 4: samples[(p, a)].add(v[:40])
    if e.text and e.text.strip():
        attrs[p]['#text'] += 1
    for c in e: walk(c, p)
walk(root, '')
for p, c in paths.items():
    print(p, c, dict(attrs[p]))
for k, v in sorted(samples.items()):
    if k[1] not in ('ID',): print(k, sorted(v))
