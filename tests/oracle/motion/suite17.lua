-- (This suite ran in the void run `clean-mem-sight2`: its player was lying down after the memory section, so its sight and terrain readings are void.)
-- Seventeenth suite, in the order of value: the memory option with the player hidden (memory3.lua), sight (cone half angle between 60 and 120 degrees, a
-- sneaking and a walking player, the sight options 3 and 1: senses3.lua), then terrain: fence, window, stairs, what stops the player, a door, the west arm,
-- and last the leg injuries that falls in bushes leave (terrain2.lua). By day; no zombie is ever allowed to reach the player.
Pz.suite = true
Pz.mem3repeats = 2
Pz.dofile("memory3.lua")
Pz.log({ ev = "section_done", file = "memory3.lua" })
Pz.set("ZombieLore.Speed", 3)                      -- the sight trials use shamblers and the stock memory
Pz.set("ZombieLore.Memory", 2)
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
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua" })
Pz.done()
