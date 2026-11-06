#!/usr/bin/env python3
"""Writes probes/lt2_gen.lua: the loot probe of the items wave (synthetic lists for hash order, capacity, conditions and bags; real pairs in
several buildings; rural squares; chunk-load survey of real containers). Hash-order sets are chosen here with the model's map-order function."""
import random, string, sys, json
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "oracle" / "sim"))
import model_loot as M

random.seed(11)
ITEMS = ["Base.Pen", "Base.Pencil", "Base.Eraser", "Base.Bandage", "Base.Lighter", "Base.Matches", "Base.Battery", "Base.Thread"]
SETS = {3: [2, 5, 3], 4: [3, 1, 4, 2], 5: [3, 1, 4, 2, 5], 6: [2, 5, 3, 1, 4, 2], 8: [1, 2, 3, 4, 5, 6, 7, 8]}


def pick_names(k):
    while True:
        n = ["".join(random.choice(string.ascii_letters) for _ in range(random.randint(4, 7))) for _ in range(k)]
        o = M.java_map_order(n)
        if all(o[i] != n[i] for i in range(k)) and len(set(n)) == k:
            return n


def lua_list(xs):
    return "{" + ",".join(json.dumps(x) for x in xs) + "}"


hash_sets = []
for k, w in SETS.items():
    names = pick_names(k)
    hash_sets.append({"k": k, "names": names, "weights": w})
hs = "{" + ",".join("{k=%d,names=%s,weights=%s}" % (h["k"], lua_list(h["names"]), lua_list(h["weights"])) for h in hash_sets) + "}"

# bag types that have a top-level list of their own
tab = M.Tables()
bag_tops = [n for n in tab.tops if n.startswith("Bag_") or n in ("Handbag", "Purse", "Wallet", "Briefcase", "Briefcase_Money", "Satchel")]
bags = "{" + ",".join(json.dumps(n) for n in sorted(bag_tops)) + "}"

LUA = (HERE / "lt2_template.lua").read_text().replace("__HASH_SETS__", hs).replace("__ITEMS__", lua_list(ITEMS)).replace("__BAGS__", bags)
(HERE / "probes" / "lt2_gen.lua").write_text(LUA)
print("wrote probes/lt2_gen.lua", len(LUA), "bytes;", len(bag_tops), "bag tops")
json.dump(hash_sets, open(HERE / "lt2_hash_sets.json", "w"))
