-- Fourteenth suite: sight. The cone half angle between 60 and 120 degrees (70 to 110, close in, so the distance does not matter), a sneaking and a
-- walking player, and the sight options 3 (poor) and 1 (eagle) with a standing player, all by day.
Pz.suite = true
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "stand", offsets = { 70, 80, 90, 100, 110 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "sneak", offsets = { 0, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "walk", offsets = { 0, 120 }, distances = { 6, 10, 15, 22 }, seconds = 5 },
    { sight = 3, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 1, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 10, 15, 22, 30 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua" })
Pz.done()
