#!/usr/bin/env python3
"""Erosion dump of one chunk with map objects added to its squares before erosion runs (spec writer research).

    python3 tests/oracle/erosion/dump_inject.py NAME WX WY

Adds the sprite lists of INJECT (below), one list per square of the chunk in row order (y outer, x inner), then dumps like
dump_chunks.py (version 2 format). Used to test map objects the stock map does not place in the sampled chunks: finished trees,
ground cover 16 and 17, plain jumbo trees, overlays with a missing picture, objects of several categories on one square.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_probe  # noqa: E402

ROOT = HERE.parents[2]
INJECT = [
    ["e_dogwood_1_2"], ["e_americanholly_1_3"], ["vegetation_groundcover_01_16"], ["vegetation_groundcover_01_17"],
    ["vegetation_groundcover_01_18", "vegetation_groundcover_01_20"], ["f_bushes_1_65"], ["e_redmaple_1_1", "vegetation_foliage_01_9"],
    ["d_plants_1_40"], ["e_newgrass_1_30"], ["blends_grassoverlays_01_6", "blends_grassoverlays_01_5"],
    ["vegetation_foliage_01_8", "blends_grassoverlays_01_3"], ["e_riverbirchJUMBO_1_2"], ["e_yellowwoodJUMBOXL_1_3"],
    ["e_dogwoodJUMBOXXL_1_3"], ["vegetation_trees_01_9", "vegetation_groundcover_01_19"], ["d_plants_1_3", "d_plants_1_20"],
    ["vegetation_groundcover_01_21", "blends_grassoverlays_01_25"], ["e_easternredbud_1_0", "blends_grassoverlays_01_40"],
    ["f_bushes_1_100", "f_bushes_1_70"], ["vegetation_foliage_01_10", "vegetation_foliage_01_12"],
]


def lua_table(rows):
    return "{" + ",".join("{" + ",".join(f'"{s}"' for s in r) + "}" for r in rows) + "}"


def main(argv):
    name, wx, wy = argv[0], int(argv[1]), int(argv[2])
    text = (HERE / "probes" / "erosion_inject.lua.in").read_text()
    text = text.replace("{{INJECT}}", lua_table(INJECT)).replace("{{CHUNKS}}", f"{{{{{wx},{wy}}}}}")
    text = text.replace("{{DATE}}", "nil").replace("{{DEBUG_FIELDS}}", "true").replace("{{CLOCK_STEPS}}", "0")
    out_dir = ROOT / ".local" / "golden" / "erosion"
    probe = out_dir / f"{name}.probe.lua"
    probe.write_text(text)
    return run_probe.main([str(probe), "--out", str(out_dir / f"{name}.jsonl"), "--port", "17291", "--timeout", "600"])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
