#!/usr/bin/env python3
"""Builds the scratch mods of experiment E32 from tests/oracle/entities/scripts: every invented tile name `zz_<a>_<b>` in
the scripts is replaced by a real sprite name that no entity script uses (the sprite config manager refuses unknown or
shared sprites, and a refusal stops the world from loading). usage: make_e32.py MODS_DIR  (writes T41 main, T42 invalid entities, T43 to T45 skin faults)"""
import re, shutil, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPTS = HERE / "scripts"
POOL = ["fixtures_bathroom_01_1", "fixtures_bathroom_01_2", "fixtures_bathroom_01_3", "fixtures_bathroom_01_5", "fixtures_bathroom_01_6", "fixtures_bathroom_01_7", "fixtures_bathroom_01_9", "fixtures_bathroom_01_10", "fixtures_bathroom_01_11", "fixtures_bathroom_01_12", "fixtures_bathroom_01_13", "fixtures_bathroom_01_14", "fixtures_bathroom_01_15", "fixtures_bathroom_01_17", "fixtures_bathroom_01_18", "fixtures_bathroom_01_19", "fixtures_bathroom_01_20", "fixtures_bathroom_01_21", "fixtures_bathroom_01_22", "fixtures_bathroom_01_23", "fixtures_bathroom_01_24", "fixtures_bathroom_01_25", "fixtures_bathroom_01_26", "fixtures_bathroom_01_27", "fixtures_bathroom_01_29", "fixtures_bathroom_01_31", "fixtures_bathroom_01_32", "fixtures_bathroom_01_33", "fixtures_bathroom_01_34", "fixtures_bathroom_01_35", "fixtures_bathroom_01_36", "fixtures_bathroom_01_37", "fixtures_bathroom_01_38", "fixtures_bathroom_01_39", "fixtures_bathroom_01_40", "fixtures_bathroom_01_41", "fixtures_bathroom_01_42", "fixtures_bathroom_01_43", "fixtures_bathroom_01_44", "fixtures_bathroom_01_45", "fixtures_bathroom_01_46", "fixtures_bathroom_01_47", "fixtures_bathroom_01_50", "fixtures_bathroom_01_52", "fixtures_bathroom_01_53", "fixtures_bathroom_01_54", "fixtures_bathroom_01_55", "fixtures_bathroom_01_56", "fixtures_bathroom_01_57", "fixtures_bathroom_01_58", "fixtures_bathroom_01_59", "fixtures_bathroom_01_60", "fixtures_bathroom_01_61", "fixtures_bathroom_01_62", "fixtures_bathroom_01_63", "fixtures_bathroom_01_64", "fixtures_bathroom_01_65", "fixtures_bathroom_01_66", "fixtures_bathroom_01_67", "fixtures_bathroom_01_68", "fixtures_bathroom_01_69", "fixtures_bathroom_01_70", "fixtures_bathroom_01_71", "fixtures_bathroom_01_72", "fixtures_bathroom_01_73", "fixtures_bathroom_01_74", "fixtures_bathroom_01_75", "fixtures_bathroom_01_76", "fixtures_bathroom_01_77", "fixtures_bathroom_01_78", "fixtures_bathroom_01_79"]


def mapped(text, table):
    def sub(m):
        return table.setdefault(m.group(0), POOL[len(table)])
    return re.sub(r"zz_\d+_\d+", sub, text)


def build(mods, name, files):
    d = Path(mods) / name
    shutil.rmtree(d, ignore_errors=True)
    for sub in ("common/media", "42/media/scripts", "42/media/AnimSets", "42/media/actiongroups", "common/media/AnimSets", "common/media/actiongroups"):
        (d / sub).mkdir(parents=True)
    (d / "42/mod.info").write_text(f"name={name}\nid={name}\ndescription=scratch\n")
    table = {}
    for rel, src in files.items():
        dst = d / "42/media/scripts" / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(mapped((SCRIPTS / src).read_text(), table))
    return table


def main():
    mods = sys.argv[1]
    build(mods, "T41", {"e32a_entities.txt": "e32a_entities.txt", "e32c_skins.txt": "e32c_skins.txt",
                        "zz_second/e32b_entities_second.txt": "e32b_entities_second.txt"})
    build(mods, "T42", {"e32x1_entities_invalid.txt": "e32x1_entities_invalid.txt"})
    build(mods, "T43", {"e32x2_skin_unregistered_var.txt": "e32x2_skin_unregistered_var.txt"})
    build(mods, "T44", {"e32x3_skin_unknown_import.txt": "e32x3_skin_unknown_import.txt"})
    build(mods, "T45", {"e32x4_skin_script_errors.txt": "e32x4_skin_script_errors.txt"})


if __name__ == "__main__":
    main()
