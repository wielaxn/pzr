-- Third suite (the shortened second): zombie random speeds and crawlers, sight, memory, endurance, sneaking, the speed variables.
-- (No pcall around the sections: a coroutine cannot yield through it in this Lua.)
Pz.suite = true
for _, name in ipairs({ "zmove3.lua", "senses.lua", "memory.lua", "sneak.lua", "endur.lua", "vars.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
