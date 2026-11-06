-- Tenth suite: what lies on the field's arms, the frame caps on the north arm (they change the client's frame rate, so memory follows them at the
-- last cap, 60), and memory options 1 to 4 (shamblers sent 42 tiles from the player so that none reaches it).
Pz.suite = true
for _, name in ipairs({ "field.lua", "caps.lua", "memory2.lua" }) do
    Pz.dofile(name)
    Pz.log({ ev = "section_done", file = name })
end
Pz.done()
