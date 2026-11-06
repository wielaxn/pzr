-- Twelfth suite: sight with the other sight options (eagle, poor) by day, and a sneaking and a walking player with the normal option.
Pz.suite = true
Pz.sightCfg = {
    { sight = 1, hour = 12, god = false, stance = "stand" },
    { sight = 3, hour = 12, god = false, stance = "stand" },
    { sight = 2, hour = 12, god = false, stance = "sneak", offsets = { 0, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "walk", offsets = { 0, 120 }, distances = { 6, 10, 15, 22 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua" })
Pz.done()
