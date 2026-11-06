-- Second suite: frame cap independence, turning, zombie speeds and states, sight, memory, endurance, the speed variables.
-- (No pcall around the sections: a coroutine cannot yield through it in this Lua.)
Pz.suite = true
for _, name in ipairs({ "caps.lua", "turn.lua", "zmove2.lua", "senses.lua", "memory.lua", "endur.lua", "sneak.lua", "vars.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
