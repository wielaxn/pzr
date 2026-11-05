#!/usr/bin/env python3
"""Writes the invented XML files of harness xml_inherit (our own files, nothing from the game) under
.local/engine/xml_inherit_cases: `e55` (the four street files of experiment E55) and `gen` (600 random inheritance cases and a
few broken ones, from a fixed seed, so every run writes the same files). Python 3.11+, standard library only.

    python3 tools/parity/xml_inherit/make_cases.py [OUT_DIR]
"""
import random
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local" / "engine" / "xml_inherit_cases"
SEED = 55
CASES = 600

# The street files of experiment E55 (tests/oracle/maps/make_xml_inherit_mod.py), word for word.
E55 = {
    "streets_base.xml": """<streets version="1">
  <street name="S1" width="5"><points><point x="1100" y="7200"/><point x="1160" y="7200"/></points></street>
  <street name="S2" width="5" x_name="two"><points><point x="1100" y="7220"/><point x="1160" y="7220"/></points></street>
  <street name="S3" width="5"><points><point x="1100" y="7240"/><point x="1160" y="7240"/></points></street>
</streets>
""",
    "streets_inc.xml": """<streets version="1" x_extends="streets_inc_base.xml">
  <street width="9"/>
  <street name="I1" width="5"><points><point x="1200" y="7300"/><point x="1250" y="7300"/></points></street>
</streets>
""",
    "streets_inc_base.xml": """<streets version="1">
  <street name="I0" width="5"><points><point x="1200" y="7280"/><point x="1250" y="7280"/></points></street>
</streets>
""",
    "streets.xml": """<streets version="1" x_include="streets_inc.xml" x_extends="streets_base.xml">
  <street width="7"/>
  <street x_name="two" width="11"><points><point x="1110"/></points></street>
  <street name="S4" width="5"><points><point x="1100" y="7260"/><point x="1160" y="7260"/></points></street>
  <street name="S5" width="5"><points><point x="1100" y="7270"/><point x="1160" y="7270"/></points></street>
</streets>
""",
}

TAGS = ["a", "b", "c"]
ATTRIBUTES = ["p", "q", "r"]
NAMES = ["n1", "n2", "n3", "node_0", "node_1", "", "  "]
TEXTS = ["t1", "t2", "  "]


def element(rng, depth, tag=None, indent=""):
    tag = tag or rng.choice(TAGS)
    attrs = [f'{k}="{rng.randint(0, 9)}"' for k in ATTRIBUTES if rng.random() < 0.35]
    if rng.random() < 0.4:
        attrs.append(f'x_name="{rng.choice(NAMES)}"')
    open_tag = " ".join([tag] + attrs)
    roll = rng.random()
    if depth == 0 or roll < 0.3:
        if roll < 0.12:
            return f"{indent}<{open_tag}>{rng.choice(TEXTS)}</{tag}>"
        return f"{indent}<{open_tag}/>"
    children = [element(rng, depth - 1, indent=indent + " ") for _ in range(rng.randint(1, 4))]
    return f"{indent}<{open_tag}>\n" + "\n".join(children) + f"\n{indent}</{tag}>"


def root_file(rng, tag, extends, include):
    attrs = [f'{k}="{rng.randint(0, 9)}"' for k in ATTRIBUTES if rng.random() < 0.3]
    if include:
        attrs.append(f'x_include="{include}"')
    if extends:
        attrs.append(f'x_extends="{extends}"')
    if rng.random() < 0.05 and not (include or extends):
        return f'<{" ".join([tag] + attrs)}>some text</{tag}>\n'
    rng.shuffle(attrs)
    children = [element(rng, 2, indent="  ") for _ in range(rng.randint(0, 5))]
    return f'<{" ".join([tag] + attrs)}>\n' + "\n".join(children) + f"\n</{tag}>\n"


def reference(rng, name):
    return rng.choice([name, name, f" {name} ", f"./{name}"])


def random_case(rng, folder, number):
    count = rng.randint(1, 4)
    names = [f"c{number:03d}_f{j}.xml" for j in range(count)]
    tags = ["r" if j == 0 or rng.random() < 0.8 else "s" for j in range(count)]
    for j in range(count):
        later = names[j + 1:]
        extends = reference(rng, rng.choice(later)) if later and rng.random() < 0.6 else None
        include = reference(rng, rng.choice(later)) if later and rng.random() < 0.4 else None
        (folder / names[j]).write_text(root_file(rng, tags[j], extends, include))


def broken_cases(folder):
    files = {
        "ring_a.xml": '<r x_extends="ring_b.xml"><a/></r>',
        "ring_b.xml": '<r x_include="ring_a.xml"><a/></r>',
        "self_extends.xml": '<r x_extends="self_extends.xml"><a/></r>',
        "self_include.xml": '<r x_include="self_include.xml"><a/></r>',
        "missing_extends.xml": '<r x_extends="not_there.xml"><a/></r>',
        "missing_include.xml": '<r x_include="not_there.xml"><a/></r>',
        "malformed.xml": "<r><a>",
        "empty.xml": "",
        "extends_malformed.xml": '<r x_extends="malformed.xml"/>',
        "include_malformed.xml": '<r x_include="malformed.xml"/>',
        "extends_empty.xml": '<r x_extends="empty.xml"/>',
        "chain_to_ring.xml": '<r x_extends="ring_a.xml"/>',
        "blank_refs.xml": '<r x_include="  " x_extends=""><a x_name="k"/></r>',
        "text_root_extends.xml": '<r x_extends="plain.xml">just text</r>',
        "plain.xml": '<r p="1"><a/><b/></r>',
        "other_tag_include.xml": '<r x_include="other_root.xml"><a/></r>',
        "other_root.xml": '<s><b/><b/></s>',
    }
    for name, text in files.items():
        (folder / name).write_text(text)


def main():
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "e55").mkdir(parents=True)
    (OUT / "gen").mkdir()
    for name, text in E55.items():
        (OUT / "e55" / name).write_text(text)
    rng = random.Random(SEED)
    for number in range(CASES):
        random_case(rng, OUT / "gen", number)
    broken_cases(OUT / "gen")
    print(f"wrote {len(list(OUT.rglob('*.xml')))} files under {OUT}")


if __name__ == "__main__":
    main()
