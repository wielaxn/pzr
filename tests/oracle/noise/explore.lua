-- Exploration of world noise: which sounds the player's actions make (the OnWorldSound event: position, radius, volume), what a made sound looks like to
-- zombies of each hearing option (the sound manager's own attraction value and hearing multiplier), and whether zombies out of sight walk to a sound.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.zevery = 3
Pz.call(p, "setGodMod", true)
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(60)

-- part 1: what the player's own actions announce to the world
local function phase(tag, keys, seconds)
    Pz.rec(tag)
    Pz.log({ ev = "phase", tag = tag })
    M.hold(keys, true)
    Pz.wait(seconds * 60)
    M.release(keys)
    Pz.wait(30)
    Pz.rec(nil)
end
Pz.rec("stand")
Pz.wait(240)
Pz.rec(nil)
phase("walk", { "s", "d" }, 6)
M.place(M.EAST)
phase("run", { "shift", "w", "a" }, 6)
M.place(M.EAST)
phase("sprint", { "alt", "s", "d" }, 5)
M.place(M.EAST)
Pz.key("c", true) Pz.key("c", false) Pz.wait(30)
phase("sneak", { "w", "a" }, 6)
Pz.key("c", true) Pz.key("c", false) Pz.wait(30)

-- shouting and calling out
Pz.rec("shout")
Pz.log({ ev = "can_shout", v = Pz.call(p, "isCanShout") })
Pz.call(p, "Callout", true)
Pz.wait(120)
Pz.call(p, "SayShout", "x")
Pz.wait(120)
Pz.rec(nil)

-- a sound added by a script
Pz.rec("script_add")
local wsm = getWorldSoundManager()
local ws = Pz.call(wsm, "addSound", nil, math.floor(C.x), math.floor(C.y), 0, 20, 20)
Pz.log({ ev = "addSound_return", t = type(ws), s = tostring(ws) })
addSound(nil, math.floor(C.x), math.floor(C.y), 0, 20, 20)
Pz.wait(60)
Pz.rec(nil)

-- part 2: attraction value by distance for each hearing option
local function zombies_at(dists, option)
    Pz.set("ZombieLore.Hearing", option)
    local zs = {}
    for _, d in ipairs(dists) do
        local z = M.zombie(C.x + d, C.y, C.x + d + 1, C.y, false)
        if z then zs[#zs + 1] = { z = z, d = d } end
    end
    return zs
end
local DISTS = { 1, 2, 4, 6, 8, 10, 12, 14, 16, 18 }
for opt = 1, 3 do
    Pz.tpHold(C.x, C.y - 30, 0, 30)
    local zs = zombies_at(DISTS, opt)
    local list = {}
    for _, e in ipairs(zs) do list[#list + 1] = e.z end
    Pz.track(list)
    Pz.wait(10)
    local snd = Pz.call(wsm, "addSound", nil, math.floor(C.x), math.floor(C.y), 0, 30, 30)
    for _, e in ipairs(zs) do
        Pz.log({ ev = "attract", opt = opt, d = e.d, attract = Pz.call(wsm, "getSoundAttract", snd, e.z), mult = Pz.call(wsm, "getHearingMultiplier", e.z),
                 hdm = Pz.call(e.z, "getHearDistanceModifier"), wh = Pz.call(e.z, "getWeatherHearingMultiplier"), wi = Pz.call(e.z, "getWornItemsHearingMultiplier") })
    end
    Pz.rec("react_opt" .. opt)
    Pz.wait(20 * 60)
    Pz.rec(nil)
    Pz.track({})
    for _, e in ipairs(zs) do M.removeZombie(e.z) end
    Pz.wait(30)
end
Pz.log({ ev = "player_mods", hdm = Pz.call(p, "getHearDistanceModifier"), wh = Pz.call(p, "getWeatherHearingMultiplier"), wi = Pz.call(p, "getWornItemsHearingMultiplier") })
Pz.done()
