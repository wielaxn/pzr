-- Shared by attract.lua (open field) and attract_rooms.lua (buildings): where a square is, and one batch of zombies read against one sound.
-- Every result is an "att" event: option, radius, volume, sound position, zombie position (as read at the moment), the sound manager's value, the hearing
-- multiplier, and where each stands. The caller has set up the player and the quiet world.
local wsm = getWorldSoundManager()
local cell = getCell()
local M = Pz.lib("lib.lua")
local A = {}

function A.where(sq)
    if not sq then return { room = false } end
    local room = Pz.call(sq, "getRoom")
    local w = { room = room ~= nil, out = Pz.call(sq, "isOutside") }
    if room then
        w.rn = Pz.call(room, "getName")
        local def = Pz.call(room, "getRoomDef")
        if def then w.rid = Pz.call(def, "getID") w.rx, w.ry = Pz.call(def, "getX"), Pz.call(def, "getY") end
        local b = Pz.call(room, "getBuilding")
        local bd = b and Pz.call(b, "getDef")
        if bd then w.bx, w.by = Pz.call(bd, "getX"), Pz.call(bd, "getY") end
    end
    return w
end

-- one batch: make a zombie at every spot, make the sound, read the value for each, remove them
function A.batch(tag, opt, sx, sy, sz, R, V, spots)
    Pz.set("ZombieLore.Hearing", opt)
    local zs = {}
    for _, s in ipairs(spots) do
        local z = Pz.addZombie(s[1], s[2], s[3] or 0, "Generic01", false)
        if z then zs[#zs + 1] = { z = z, spot = s } end
    end
    local list = {}
    for _, e in ipairs(zs) do list[#list + 1] = e.z end
    Pz.track(list)
    Pz.wait(2)
    local snd = Pz.call(wsm, "addSound", nil, sx, sy, sz, R, V)
    local sw = A.where(cell:getGridSquare(sx, sy, sz))
    for _, e in ipairs(zs) do
        local z = e.z
        Pz.log({ ev = "att", tag = tag, opt = opt, R = R, V = V, sx = sx, sy = sy, sz = sz,
                 zx = z:getX(), zy = z:getY(), zz = z:getZ(), att = Pz.call(wsm, "getSoundAttract", snd, z), mult = Pz.call(wsm, "getHearingMultiplier", z),
                 zw = A.where(z:getCurrentSquare()), sw = sw })
    end
    for _, e in ipairs(zs) do M.removeZombie(e.z) end
    Pz.track({})
    Pz.wait(3)
end

return A
