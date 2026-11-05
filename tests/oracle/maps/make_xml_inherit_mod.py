#!/usr/bin/env python3
"""Experiment E55 (spec anim-sets X1 to X6): the XML inheritance of `x_include` and `x_extends` is one routine that
every XML file of the game goes through, among them animation sets, action groups and `streets.xml`. The street file is
the one a dedicated server shows: the resolved streets become Nav zones that Lua can list. This writes the scratch mod
zzpzrxml (a copy of the E21 test map with street files that use the inheritance) and the expected streets
(tests/oracle/maps/check_xml_inherit.py applies the spec's rules X1 to X6 and compares). Our own code.

  python3 tests/oracle/maps/make_xml_inherit_mod.py [OUT_DIR]    (needs the E21 mod: make_map_mod.py)
"""
import shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local" / "scratch" / "map_mods"
SRC = OUT / "zzpzrmap"
DST = OUT / "zzpzrxml"

FILES = {
    # the file that is extended
    "streets_base.xml": """<streets version="1">
  <street name="S1" width="5"><points><point x="1100" y="7200"/><point x="1160" y="7200"/></points></street>
  <street name="S2" width="5" x_name="two"><points><point x="1100" y="7220"/><point x="1160" y="7220"/></points></street>
  <street name="S3" width="5"><points><point x="1100" y="7240"/><point x="1160" y="7240"/></points></street>
</streets>
""",
    # the file that is included: itself extends another file
    "streets_inc.xml": """<streets version="1" x_extends="streets_inc_base.xml">
  <street width="9"/>
  <street name="I1" width="5"><points><point x="1200" y="7300"/><point x="1250" y="7300"/></points></street>
</streets>
""",
    "streets_inc_base.xml": """<streets version="1">
  <street name="I0" width="5"><points><point x="1200" y="7280"/><point x="1250" y="7280"/></points></street>
</streets>
""",
    # the folder's street file: include first, then extend
    "streets.xml": """<streets version="1" x_include="streets_inc.xml" x_extends="streets_base.xml">
  <street width="7"/>
  <street x_name="two" width="11"><points><point x="1110"/></points></street>
  <street name="S4" width="5"><points><point x="1100" y="7260"/><point x="1160" y="7260"/></points></street>
  <street name="S5" width="5"><points><point x="1100" y="7270"/><point x="1160" y="7270"/></points></street>
</streets>
""",
}


def main():
    if not SRC.exists():
        raise SystemExit(f"{SRC} is missing: run tests/oracle/maps/make_map_mod.py first")
    if DST.exists():
        shutil.rmtree(DST)
    shutil.copytree(SRC, DST)
    (DST / "42" / "mod.info").write_text("name=PZR E55 xml inheritance\nid=zzpzrxml\ndescription=pzr experiment E55\n")
    folder = DST / "42" / "media" / "maps" / "PzrTestMap"
    for name, text in FILES.items():
        (folder / name).write_text(text)
    print(f"wrote {DST}")


if __name__ == "__main__":
    main()
