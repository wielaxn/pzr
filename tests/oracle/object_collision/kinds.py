"""The kinds of street and yard object the object-collision study walks into, as tile names of the install's tile definitions.

Each kind lists the tile names of one object and its other facings and sprites; the finder picks map squares that hold one of them
(`find_squares.py`), the scenarios walk into it (`tools/parity/player_motion/scripts.py`, group `objcol`) and the checker
(`check_object_collision.py`) reads the stock and our paths. A kind's `edge` is "N" or "W" for a piece that sits on the north or west edge of its
square (a fence piece); it is None for a piece that fills or occupies the square.

`expect_data` is what the tile data alone says (spec/sim/object-collision.md OB1 to OB4): "block" when a sprite of the kind carries `solid` or
`solidtrans` (or the edge flag), "free" when none does. It is a prediction written before the stock run, to be compared with the stock's
measured verdict, never a rule by itself.
"""

# kind -> (what it is in plain words, [tile names], edge or None)
KINDS = {
    # poles and street furniture with no collision tile flag
    "pole_street": ("street light pole base", ["lighting_outdoor_01_16", "lighting_outdoor_01_17", "lighting_outdoor_01_0"], None),
    "pole_pylon": ("electricity pylon foot", ["electricity_pylon_1", "electricity_pylon_3", "electricity_pylon_6", "electricity_pylon_11"], None),
    "pole_pylon_metal": ("pylon part, metal, no vehicle flag", ["electricity_pylon_181", "electricity_pylon_176"], None),
    "sign_stop": ("stop sign", ["street_decoration_01_0", "street_decoration_01_1", "street_decoration_01_2", "street_decoration_01_3"], None),
    "sign_streetname": ("street name sign", ["street_decoration_01_22"], None),
    "parking_meter": ("parking meter", ["street_decoration_01_4", "street_decoration_01_5", "street_decoration_01_6", "street_decoration_01_7"], None),
    "mailbox_small": ("small mailbox on a post (container, no collision flag)", ["street_decoration_01_18", "street_decoration_01_19", "street_decoration_01_20", "street_decoration_01_21"], None),
    "mailbox_large": ("large public mailbox (solidtrans)", ["street_decoration_01_8", "street_decoration_01_9", "street_decoration_01_10"], None),
    "standpipe": ("standpipe", ["street_decoration_01_12"], None),
    "flagpole": ("flag pole", ["street_decoration_01_24", "street_decoration_01_16"], None),
    "road_cone": ("road cone", ["street_decoration_01_26", "street_decoration_01_27"], None),
    "gas_pump": ("fuel pump", ["location_shop_fossoil_01_15", "location_shop_fossoil_01_13"], None),
    "newspaper_box": ("newspaper box (solidtrans)", ["street_decoration_01_80", "street_decoration_01_84", "street_decoration_01_88", "street_decoration_01_92"], None),
    "barrier_post": ("barrier post (solidtrans)", ["street_decoration_01_56", "street_decoration_01_63"], None),
    "road_block_n": ("concrete road block, north edge, low", ["street_decoration_01_28"], "N"),
    "road_block_w": ("concrete road block, west edge, low", ["street_decoration_01_29"], "W"),
    # bins
    "bin_wheelie": ("wheelie bin (container, HitByCar, no solid)", ["trashcontainers_01_0", "trashcontainers_01_1", "trashcontainers_01_2", "trashcontainers_01_3"], None),
    "bin_round": ("round or recycle bin (container, no solid)", ["trashcontainers_01_16", "trashcontainers_01_20"], None),
    "bin_garbage": ("garbage bin (solidtrans)", ["trashcontainers_01_17", "trashcontainers_01_18", "trashcontainers_01_19", "trashcontainers_01_21"], None),
    "dumpster": ("dumpster (solid)", ["trashcontainers_01_8", "trashcontainers_01_9", "trashcontainers_01_10", "trashcontainers_01_11",
                                      "trashcontainers_01_12", "trashcontainers_01_13", "trashcontainers_01_14", "trashcontainers_01_15"], None),
    "bin_box": ("cardboard box (container, no solid)", ["trashcontainers_01_24", "trashcontainers_01_25", "trashcontainers_01_26", "trashcontainers_01_27"], None),
    # seating
    "bench_park": ("park bench (solidtrans)", ["furniture_seating_outdoor_01_0", "furniture_seating_outdoor_01_1", "furniture_seating_outdoor_01_2",
                                               "furniture_seating_outdoor_01_3", "furniture_seating_outdoor_01_8", "furniture_seating_outdoor_01_9"], None),
    "bench_oak": ("oakwood bench (bed flag only)", ["furniture_seating_outdoor_01_20", "furniture_seating_outdoor_01_21", "furniture_seating_outdoor_01_22",
                                                    "furniture_seating_outdoor_01_23"], None),
    "chair_plastic": ("plastic chair (bed flag only)", ["furniture_seating_outdoor_01_16", "furniture_seating_outdoor_01_17", "furniture_seating_outdoor_01_18",
                                                        "furniture_seating_outdoor_01_19"], None),
    # containers and heavy things
    "barrel": ("barrel (solidtrans)", ["industry_01_22", "industry_01_23", "location_military_generic_01_14", "location_military_generic_01_6"], None),
    "crate": ("wooden crate (solidtrans)", ["carpentry_01_16", "carpentry_01_17", "carpentry_01_18"], None),
    "boulder": ("boulder (solidtrans)", ["boulders_0", "boulders_1", "boulders_2", "boulders_3"], None),
    "stump": ("tree stump", ["crafted_02_86", "crafted_02_87", "crafted_02_88"], None),
    "log_stack": ("stack of logs (solid or solidtrans)", ["camping_01_24", "camping_01_28", "camping_01_48"], None),
    "propane_tank": ("propane tank", ["industry_03_105", "industry_03_106"], None),
    "generator": ("placed generator sprite", ["appliances_misc_01_0", "appliances_misc_01_5", "appliances_misc_01_9", "appliances_misc_01_11"], None),
    # vegetation
    "hedge_low": ("low hedge", ["f_bushes_1_8", "f_bushes_1_9", "f_bushes_1_10", "f_bushes_1_11", "f_bushes_1_96", "f_bushes_1_97"], None),
    "hedge_tall": ("tall hedge", ["f_bushes_2_0", "f_bushes_2_1", "f_bushes_2_2"], None),
    "shrub_ornamental": ("ornamental bush", ["f_bushes_2_18", "f_bushes_2_19", "f_bushes_2_20"], None),
    "bush_berry": ("berry or generic bush", ["vegetation_foliage_01_8", "vegetation_foliage_01_9", "vegetation_foliage_01_10", "vegetation_foliage_01_1",
                                              "vegetation_foliage_01_3"], None),
    "tree_solid": ("tree with solid (trunk)", ["vegetation_trees_01_8", "vegetation_trees_01_9", "vegetation_trees_01_10", "vegetation_trees_01_11",
                                                "vegetation_trees_01_13", "vegetation_trees_01_14"], None),
    "tree_nosolid": ("tree without solid", ["vegetation_trees_01_12", "vegetation_trees_01_24", "vegetation_trees_01_25"], None),
    # fences
    "fence_low_wood_n": ("low wooden fence, north edge", ["fencing_01_5", "fencing_01_32", "fencing_01_33", "fencing_01_120"], "N"),
    "fence_low_wood_w": ("low wooden fence, west edge", ["fencing_01_4", "fencing_01_34", "fencing_01_35", "fencing_01_121"], "W"),
    "fence_low_metal_n": ("low metal fence, north edge", ["fencing_01_24", "fencing_01_25"], "N"),
    "fence_low_metal_w": ("low metal fence, west edge", ["fencing_01_26", "fencing_01_27"], "W"),
    "fence_low_barb_n": ("low barbed-wire fence, north edge", ["fencing_01_17", "fencing_01_21"], "N"),
    "fence_tall_wood_n": ("tall wooden fence, north edge", ["fencing_01_8", "fencing_01_9", "fencing_01_73"], "N"),
    "fence_tall_wood_w": ("tall wooden fence, west edge", ["fencing_01_10", "fencing_01_11", "fencing_01_72"], "W"),
    "fence_tall_metal_n": ("tall metal fence (chain link), north edge", ["fencing_01_56", "fencing_01_57"], "N"),
    "fence_tall_metal_w": ("tall metal fence (chain link), west edge", ["fencing_01_58", "fencing_01_59"], "W"),
    "fence_nocross_n": ("tall metal fence that cannot be climbed, north edge", ["fencing_01_48", "fencing_01_49"], "N"),
    "fence_post": ("fence post alone", ["fencing_01_19", "fencing_01_29", "fencing_01_123", "fencing_01_37"], None),
    "gate_n": ("fence gate, north edge", ["fixtures_doors_fences_01_5", "fixtures_doors_fences_01_17", "fixtures_doors_fences_01_1"], "N"),
    # controls that are known to block (indoor furniture and appliances)
    "control_fridge": ("furniture, control (solid or solidtrans)", ["appliances_refrigeration_01_0", "appliances_refrigeration_01_1", "furniture_storage_01_56"], None),
}


# The second batch (find_squares.py --batch b): trees that really carry `solid` in the stock's world (the lot's ordinary tree tiles are replaced by the erosion's
# trees there, so batch a's tree kinds did not test a solid tree), and the exception of a see-through solid square (flag `solidtrans`) that has a hoppable
# fence piece or a window on it or beside it (south or east neighbour): spec/sim/object-collision.md OB2. The names of the `st_*` and `solid_*` kinds are every tile
# with the flag that the map uses; `case` says which neighbour of the square holds the hoppable piece or the window ("plain": none, the control).
KINDS_B = {
    "tree_xxl_trunk": ("extra-large jumbo tree trunk tile (solid)", ["e_americanlindenJUMBOXXL_1_3", "e_carolinasilverbellJUMBOXXL_1_3", "e_cockspurhawthornJUMBOXXL_1_3",
                                                                    "e_dogwoodJUMBOXXL_1_3", "e_redmapleJUMBOXXL_1_2", "e_redmapleJUMBOXXL_1_3"], None, None),
    "tree_xl_trunk": ("large jumbo tree trunk tile (solid)", ["e_americanlindenJUMBOXL_1_3", "e_carolinasilverbellJUMBOXL_1_3", "e_cockspurhawthornJUMBOXL_1_3",
                                                              "e_dogwoodJUMBOXL_1_3", "e_redmapleJUMBOXL_1_2", "e_redmapleJUMBOXL_1_3"], None, None),
    "tree_jumbo_trunk": ("jumbo tree tile without solid (size 5 and 6)", ["e_redmapleJUMBO_1_0", "e_redmapleJUMBO_1_1", "e_dogwoodJUMBO_1_0", "e_dogwoodJUMBO_1_1",
                                                                          "e_americanlindenJUMBO_1_0", "e_americanlindenJUMBO_1_1"], None, None),
    "st_plain": ("see-through solid square, nothing hoppable or windowed near", "SOLIDTRANS", None, "plain"),
    "st_south_hop": ("see-through solid square, hoppable fence piece on the square to its south", "SOLIDTRANS", None, "south_hop"),
    "st_east_hop": ("see-through solid square, hoppable fence piece on the square to its east", "SOLIDTRANS", None, "east_hop"),
    "st_own_hop": ("see-through solid square with a hoppable fence piece on it", "SOLIDTRANS", None, "own_hop"),
    "st_own_window": ("see-through solid square with a window on it", "SOLIDTRANS", None, "own_window"),
    "st_south_window": ("see-through solid square, window on the north edge of the square to its south", "SOLIDTRANS", None, "south_window"),
    "st_east_window": ("see-through solid square, window on the west edge of the square to its east", "SOLIDTRANS", None, "east_window"),
    "solid_south_hop": ("fully solid square, hoppable fence piece on the square to its south (control: still blocks)", "SOLID", None, "south_hop"),
}
