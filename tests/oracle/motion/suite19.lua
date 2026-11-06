-- Nineteenth suite (never run as one piece; its parts ran in suites 15, 16 and 18): in the order of risk: (A) terrain without the bushes, (B) a sight control, (C) memory, (D) bushes.
-- sight trials against the zombie speed option (the first combined run, with shamblers, showed no immediate notice at all), (C) the memory option with the
-- player hidden (memory3.lua), (D) last, the falls in bushes and the leg injuries they leave (terrain2.lua, no zombie).
Pz.suite = true
Pz.terrainSkip = { bush = true }
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua A" })
Pz.set("ZombieLore.Memory", 2)
Pz.sightCfg = {
    { sight = 2, hour = 12, god = false, stance = "stand", offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", speed = 3, offsets = { 0, 120 }, distances = { 3, 6, 10 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua control" })
Pz.mem3repeats = 2
Pz.dofile("memory3.lua")
Pz.log({ ev = "section_done", file = "memory3.lua" })
Pz.noGod = false
Pz.terrainSkip = { fence = true, windows = true, stairs = true, collisions = true }
Pz.dofile("terrain2.lua")
Pz.log({ ev = "section_done", file = "terrain2.lua D" })
Pz.done()
