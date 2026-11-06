-- Eighth suite: the gait, aim and turn-rate measurements and the frame caps as one clean run (fresh client, no zombie in the world).
Pz.suite = true
for _, name in ipairs({ "rose.lua", "aim.lua", "turn.lua", "caps.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
