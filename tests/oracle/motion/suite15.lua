-- Fifteenth suite (run `clean-mem3`, valid): (1) a control of the sight trials against the zombie speed option (the first combined run, with shamblers, showed no
-- immediate notice at all: its player was lying down), (2) a further sight condition at 6 tiles with offsets 70, 90, 110 degrees, (3) the memory option with the player
-- hidden (memory3.lua), 3 repeats.
Pz.suite = true
Pz.set("ZombieLore.Memory", 2)
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "stand", offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", speed = 4, offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", speed = 3, offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", speed = 2, offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", speed = 4, offsets = { 70, 90, 110 }, distances = { 6 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua control" })
Pz.mem3repeats = 3
Pz.dofile("memory3.lua")
Pz.log({ ev = "section_done", file = "memory3.lua" })
Pz.done()
