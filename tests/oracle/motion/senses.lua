-- Zombie sight: many zombies at random places around a player who stands, walks, runs or sneaks, by day and by night; the zombies' own
-- target and vision flags are recorded every sixth update. A notice is the first update at which a zombie has a target.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local ZOMBIES, DMIN, DMAX, SECONDS = 28, 2, 34, 20
Pz.zcompact, Pz.zevery = true, 6

local function rnd() return ZombRand(100000) / 100000 end

local function randomZombies(n)
    local out = {}
    for i = 1, n do
        local d = DMIN + (DMAX - DMIN) * rnd()
        local a = 2 * math.pi * rnd()
        local f = 2 * math.pi * rnd()
        local x, y = C.x + d * math.cos(a), C.y + d * math.sin(a)
        local z = Pz.addZombie(x, y, 0, "Generic01", false)
        if z then
            Pz.call(z, "setForwardDirection", Vector2.new(math.cos(f), math.sin(f)))
            out[#out + 1] = z
        end
    end
    return out
end

local function trial(tag, hour, gait)
    M.holdHour(hour)
    Pz.wait(60)
    Pz.tpHold(C.x, C.y, 0, 60)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = randomZombies(ZOMBIES)
    Pz.track(zs)
    M.climateNote(tag)
    Pz.log({ ev = "trial", tag = tag, hour = hour, gait = gait, zombies = #zs, sight = getSandboxOptions():getOptionByName("ZombieLore.Sight"):getValue() })
    Pz.rec(tag)
    if gait == "stand" then Pz.wait(SECONDS * 60)
    elseif gait == "walk" then M.shuttle({}, SECONDS)
    elseif gait == "run" then M.shuttle({ "shift" }, SECONDS) end
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(20)
end

Pz.set("ZombieLore.Sight", 2)       -- normal
Pz.set("ZombieLore.Hearing", 2)
for rep = 1, 3 do trial("sight_day_stand_" .. rep, 12, "stand") end
for rep = 1, 3 do trial("sight_night_stand_" .. rep, 0, "stand") end
for rep = 1, 2 do trial("sight_day_walk_" .. rep, 12, "walk") end
for rep = 1, 2 do trial("sight_night_walk_" .. rep, 0, "walk") end
for rep = 1, 2 do trial("sight_day_run_" .. rep, 12, "run") end
if not Pz.suite then Pz.done() end
