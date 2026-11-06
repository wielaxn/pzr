-- Seventh suite: endurance and sneaking, with no zombie in the world (the player stays standing).
Pz.suite = true
for _, name in ipairs({ "endur.lua", "sneak.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
