-- Sixteenth suite: (A) terrain without the bushes (fence, window, stairs, what stops the player, a door, the west arm; no zombie), (B) sight: the cone half angle
-- between 60 and 120 degrees (70 to 110 degrees), a sneaking and a walking player, the sight options 3 and 1 (senses3.lua, shamblers made at once and removed when
-- they notice), (C) last, the falls in bushes and the leg injuries they leave (terrain2.lua, no zombie).
Pz.suite = true
Pz.terrainSkip = { bush = true }
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua A" })
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "stand", offsets = { 70, 80, 90, 100, 110 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "sneak", offsets = { 0, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "walk", offsets = { 0, 120 }, distances = { 6, 10, 15, 22 }, seconds = 5 },
    { sight = 3, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 1, hour = 12, god = false, stance = "stand", offsets = { 0, 60, 120 }, distances = { 10, 15, 22, 30 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua" })
Pz.noGod = false
Pz.terrainSkip = { fence = true, windows = true, stairs = true, collisions = true }
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua C" })
Pz.done()
