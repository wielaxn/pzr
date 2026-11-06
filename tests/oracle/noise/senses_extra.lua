-- Two more conditions of hearing: (1) the player's own shout, heard by zombies facing away from the player at night (sight cannot explain a reaction), against
-- silent controls; (2) zombies that already have the player as their target while a loud sound is made on the other side of them.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
Pz.zevery = 3
Pz.call(p, "setGodMod", true)
Pz.call(p, "setZombiesDontAttack", true)
Pz.set("ZombieLore.Hearing", 2)
Pz.set("ZombieLore.Speed", 3)            -- shamblers only: none can reach the player (10+ tiles) inside the window; a dead player voids the run
local WINDOW = 10 * 60
local DISTS = { 10, 14, 18, 22, 26, 30, 34, 38 }

local function shout_trial(tag, rep, shout)
    if Pz.call(p, "isDead") then Pz.log({ ev = "player_dead", tag = tag }) Pz.done() return end
    M.holdHour(0)
    Pz.tpHold(C.x, C.y, 0, 30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for k, d in ipairs(DISTS) do
        local a = 2 * math.pi * (k - 1) / #DISTS + 0.15 * rep
        local x, y = C.x + d * math.cos(a), C.y + d * math.sin(a)
        local z = Pz.addZombie(x, y, 0, "Generic01", false)
        if z then
            Pz.call(z, "setForwardDirection", Vector2.new(math.cos(a), math.sin(a)))     -- facing away from the player
            zs[#zs + 1] = z
        end
    end
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(30)
    Pz.log({ ev = "sound", tag = tag, opt = 2, rep = rep, sx = math.floor(C.x), sy = math.floor(C.y), what = shout and "shout" or "none", zombies = #zs })
    if shout then Pz.call(p, "Callout", true) end
    Pz.wait(WINDOW)
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(20)
end

for rep = 1, 10 do
    shout_trial("shout_r" .. rep, rep, true)
    if rep <= 5 then shout_trial("quiet_r" .. rep, rep, false) end
end

-- (2) chasing zombies: three zombies 8 tiles east of the player are made to notice it; a loud sound (40/40) is made 12 tiles west of them... on the far side of the player
M.holdHour(12)
for rep = 1, 10 do
    Pz.tpHold(C.x, C.y, 0, 30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for k = 1, 3 do
        local z = M.zombie(C.x + 8 + (k - 2) * 1.5, C.y + (k - 2) * 2, C.x, C.y, false)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    Pz.set("ZombieLore.Speed", 3)
    Pz.rec("busy_r" .. rep)
    Pz.wait(20)
    for _, z in ipairs(zs) do Pz.call(z, "spotted", p, true) end
    Pz.wait(30)
    Pz.log({ ev = "sound", tag = "busy_r" .. rep, opt = 2, rep = rep, sx = math.floor(C.x), sy = math.floor(C.y + 25), what = "add_40_40", zombies = #zs })
    addSound(nil, math.floor(C.x), math.floor(C.y + 25), 0, 40, 40)
    Pz.wait(5 * 60)
    for i, z in ipairs(zs) do Pz.log({ ev = "busy_end", rep = rep, i = i, tgt = Pz.call(z, "getTarget") ~= nil, st = Pz.call(z, "getCurrentStateName"), y = z:getY() - C.y }) end
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(20)
end
if not Pz.suite then Pz.done() end
