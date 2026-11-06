-- Fifth suite (what suite3 did not reach): the speed variables, sneaking, close-range zombie states, sight, memory, endurance.
-- (No pcall around the sections: a coroutine cannot yield through it in this Lua.)
Pz.suite = true
for _, name in ipairs({ "vars.lua", "sneak.lua", "zclose.lua", "senses.lua", "memory.lua", "endur.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
