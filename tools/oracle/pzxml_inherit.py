#!/usr/bin/env python3
"""Reference for the XML inheritance of spec/data/anim-sets.md X1 to X6 (`x_include`, `x_extends`, `x_name`), applied to
any XML file. Own code, stdlib only. Written from the spec's rules and checked by experiment E55
(tests/oracle/maps/check_xml_inherit.py)."""
import copy
import os
import xml.etree.ElementTree as ET
from pathlib import Path


def is_text_only(elem):
    """The element's content is non-blank text and nothing else (X5): no child element, and the text is not just blanks.
    ElementTree keeps the text before the first child in `text`; an element with children is never text only."""
    return len(elem) == 0 and elem.text is not None and elem.text.strip() != ""


def find_ignoring_case(path):
    """The file a name points at when the stock names it in other letter case (the shipped `x_extends` writes `loadHandgun.xml`
    for `LoadHandgun.xml`; the stock resolves it, so the engine matches names ignoring ASCII case, as a case-insensitive file
    system would). An exact name is used as it is; no match gives the path back unchanged (and the read fails)."""
    path = Path(os.path.normpath(path))
    if path.exists():
        return path
    found = Path(path.anchor) if path.is_absolute() else Path()
    for part in path.parts[1 if path.is_absolute() else 0:]:
        candidate = found / part
        if not candidate.exists():
            try:
                matches = [e.name for e in os.scandir(found if str(found) else ".") if e.name.lower() == part.lower()]
            except OSError:
                return path
            if not matches:
                return path
            candidate = found / sorted(matches)[0]
        found = candidate
    return found


def parse(path):
    path = find_ignoring_case(path)
    root = ET.parse(path).getroot()
    root = include(root, path)
    source = (root.get("x_extends") or "").strip()
    if source:
        parent = parse(path.parent / source)
        return resolve(root, parent)
    return root


def include(root, path):
    source = (root.get("x_include") or "").strip()
    if not source:
        return root
    included = parse(path.parent / source)
    if included.tag != root.tag:
        return root
    merged = copy.deepcopy(root)
    for i, child in enumerate(list(included)):
        merged.insert(i, copy.deepcopy(child))
    return merged


class Entry:
    def __init__(self, elem, index):
        self.elem, self.index, self.name = elem, index, (elem.get("x_name") or "").strip()

    @property
    def key(self):
        return self.name or f"node_{self.index}"


def table(elem):
    entries, by_tag = [], {}
    for child in elem:
        tag_entries = by_tag.setdefault(child.tag, {})
        entry = Entry(child, len(tag_entries))
        entries.append(entry)
        tag_entries[entry.key] = entry
    return entries, by_tag


def resolve(child, parent):
    if is_text_only(child):
        return copy.deepcopy(child)
    result = ET.Element(child.tag)
    attributes = dict(parent.attrib)
    attributes.update(child.attrib)
    for k, v in attributes.items():
        result.set(k, v)
    parent_entries, parent_tags = table(parent)
    child_entries, _ = table(child)
    for entry in child_entries:
        tag_entries = parent_tags.get(entry.elem.tag)
        match = None
        if tag_entries is not None:
            if entry.name:
                match = tag_entries.get(entry.name)
            else:
                match = next((e for e in tag_entries.values() if e.index == entry.index), None)
        if match is None:
            parent_entries.append(entry)
            parent_tags.setdefault(entry.elem.tag, {})[entry.key] = entry
        else:
            match.elem = resolve(entry.elem, match.elem)
    for entry in parent_entries:
        result.append(entry.elem)
    return result
