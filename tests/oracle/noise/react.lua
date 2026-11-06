-- Which zombies walk to a sound, and when: zombies far from the player (no sight) stand on rays around the point where a sound is made, at a sweep of distances;
-- the hearing option is fixed per trial; the record is every zombie's state each 3rd update. Ten repetitions per condition, with silent control trials.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.zevery = 3
Pz.call(p, "setGodMod", true)
Pz.call(p, "setZombiesDontAttack", true)
local WINDOW = 20 * 60
local RAYS = 10

-- hearing option -> the radius that puts the end of hearing at 13.5 tiles (the multipliers of options 1, 2, 3 are 3, 1, 0.45 in the field values of attract.lua)
local RADIUS = { [1] = 4.5, [2] = 13.5, [3] = 30 }

local function trial(tag, opt, rep, sound, facing_away_from)
    Pz.set("ZombieLore.Hearing", opt)
    Pz.tpHold(C.x, C.y - 32, 0, 30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for k = 1, RAYS do
        local d = 1.5 + 1.8 * (k - 1) + 0.18 * (rep - 1)
        local a = 2 * math.pi * (k - 1) / RAYS + 0.1 * rep
        local z = Pz.addZombie(C.x + d * math.cos(a), C.y + d * math.sin(a), 0, "Generic01", false)
        if z then
            zs[#zs + 1] = z
            if facing_away_from then
                local dx, dy = z:getX() - facing_away_from.x, z:getY() - facing_away_from.y
                local len = math.sqrt(dx * dx + dy * dy)
                Pz.call(z, "setForwardDirection", Vector2.new(dx / len, dy / len))
            end
        end
    end
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(30)
    Pz.log({ ev = "sound", tag = tag, opt = opt, rep = rep, sx = math.floor(C.x), sy = math.floor(C.y), what = sound and sound.what or "none", zombies = #zs })
    if sound then sound.make() end
    Pz.wait(WINDOW)
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(20)
end

local function plain(R, V)
    return { what = "add_" .. R .. "_" .. V, make = function() addSound(nil, math.floor(C.x), math.floor(C.y), 0, R, V) end }
end

for rep = 1, 10 do
    for opt = 1, 3 do trial("react_o" .. opt .. "_r" .. rep, opt, rep, plain(RADIUS[opt], RADIUS[opt])) end
end
for rep = 1, 5 do
    trial("control_o2_r" .. rep, 2, rep, nil)
    trial("lowvol_o2_r" .. rep, 2, rep, plain(13.5, 2))
end
Pz.done()
