-- Sixth suite: sight in front and behind (god mode off, zombies told not to attack), endurance, sneaking at the stock variables, memory.
Pz.suite = true
for _, name in ipairs({ "senses2.lua", "endur.lua", "sneak.lua", "memory.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
