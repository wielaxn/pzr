-- What changes the footstep sound: a room (indoors), skills (Lightfoot, Nimble) and going barefoot. Same protocol as steps.lua (walking east along a free line, ten
-- repetitions where the ground is the open line; indoors the player shuttles along the longest free run of room squares found near the spawn).
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local cell = getCell()
Pz.call(p, "setGodMod", true)
local worn = Pz.call(p, "getWornItems")
if worn then
    for i = 0, worn:size() - 1 do
        local w = worn:get(i)
        Pz.log({ ev = "worn", i = i, loc = tostring(Pz.call(w, "getLocation")), item = Pz.call(Pz.call(w, "getItem"), "getFullType") })
    end
end
Pz.log({ ev = "perks", lightfoot = Pz.call(p, "getPerkLevel", Perks.Lightfoot), nimble = Pz.call(p, "getPerkLevel", Perks.Nimble) })

local function outdoor(tag, reps)
    for rep = 1, reps do
        local x0, y0 = M.place(M.EAST)
        M.run(tag .. "_" .. rep, { "s", "d" }, 60, 6 * 60, x0, y0)
    end
end

outdoor("steps_x_shod_walk", 4)
Pz.call(p, "setPerkLevelDebug", Perks.Lightfoot, 5)
Pz.wait(10)
Pz.log({ ev = "perks", lightfoot = Pz.call(p, "getPerkLevel", Perks.Lightfoot), nimble = Pz.call(p, "getPerkLevel", Perks.Nimble) })
outdoor("steps_x_lightfoot5_walk", 4)
Pz.call(p, "setPerkLevelDebug", Perks.Lightfoot, 0)
Pz.call(p, "setPerkLevelDebug", Perks.Nimble, 5)
Pz.wait(10)
outdoor("steps_x_nimble5_walk", 4)
Pz.call(p, "setPerkLevelDebug", Perks.Nimble, 0)

-- indoors: the longest run of free room squares along x near the spawn
Pz.tpHold(10695.5, 9383.5, 0, 90)
Pz.wait(90)
local best = { n = 0 }
for y = 9343, 9423 do
    local run, start = 0, nil
    for x = 10655, 10735 do
        local sq = cell:getGridSquare(x, y, 0)
        if sq and sq:getRoom() and sq:isFree(false) then
            run = run + 1
            start = start or x
            if run > best.n then best = { n = run, x = start, y = y } end
        else
            run, start = 0, nil
        end
    end
end
Pz.log({ ev = "indoor_run", n = best.n, x = best.x, y = best.y })
if best.n >= 4 then
    local leg = math.floor((best.n - 1) / 2.168 * 60 * 0.8)
    for rep = 1, 3 do
        Pz.tpHold(best.x + 0.5, best.y + 0.5, 0, 30)
        Pz.wait(60)
        Pz.rec("steps_x_indoor_walk_" .. rep)
        for k = 1, 8 do
            M.hold({ "s", "d" }, true) Pz.wait(leg) M.release({ "s", "d" })
            M.hold({ "w", "a" }, true) Pz.wait(leg) M.release({ "w", "a" })
        end
        Pz.rec(nil)
    end
end

-- barefoot (last: the shoes are not put back)
Pz.call(p, "clearWornItems")
Pz.wait(10)
local worn2 = Pz.call(p, "getWornItems")
Pz.log({ ev = "worn_after", n = worn2 and worn2:size() })
outdoor("steps_x_barefoot_walk", 4)
if not Pz.suite then Pz.done() end
