-- Ninth suite: sight by distance and facing angle with the sight option fixed to normal (standing player by day), the god-mode control, night.
Pz.suite = true
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "stand" },
    { sight = 2, hour = 12, god = true, stance = "stand", offsets = { 0 }, distances = { 3, 6, 10, 15 } },
    { sight = 2, hour = 0, god = false, stance = "stand", offsets = { 0, 180 }, distances = { 3, 6, 10, 15, 22 } },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua" })
Pz.done()
