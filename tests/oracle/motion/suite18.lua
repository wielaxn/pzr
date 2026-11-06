-- Eighteenth suite: (A) sight: a sneaking and a walking player, the sight options 3 and 1 (senses3.lua, shamblers made at once and removed when they notice),
-- then (B) the west arm of the field and the falls in bushes with the leg injuries they leave and what they do to the speeds (terrain2.lua, no zombie).
Pz.suite = true
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "sneak", offsets = { 0, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "walk", offsets = { 0, 120 }, distances = { 6, 10, 15, 22 }, seconds = 5 },
    { sight = 3, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 1, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 10, 15, 22, 30 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua" })
Pz.noGod = false
Pz.terrainSkip = { fence = true, windows = true, stairs = true, collisions = true, door = true }
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua bush" })
Pz.done()
