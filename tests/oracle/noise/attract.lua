-- What a sound made at a point is worth to a zombie standing at another point, as the world sound manager itself reports it (deterministic, no random draws):
-- (1) open field: distance sweeps for each hearing option and several radius/volume pairs; (2) around a building: same room, other room, outside, other level.
-- Every row is an "att" event: option, radius, volume, sound position, zombie position (as read at the moment), the value, the hearing multiplier, and where each stands.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local A = Pz.lib("attract_lib.lua")
local batch = A.batch
-- open field: the sound at the centre, zombies on rays at distances from 0.5 to 3.6 times R (only the loaded squares make a zombie)
local PAIRS = { { 30, 30 }, { 30, 10 }, { 10, 30 }, { 60, 20 }, { 7, 7 }, { 100, 100 }, { 20, 100 }, { 100, 20 } }
local ANGLES = { 0.2, 1.1, 2.0, 2.9, 3.8, 4.7, 5.6 }
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(60)
for opt = 1, 3 do
    for _, rv in ipairs(PAIRS) do
        local reach = math.min(rv[1] * (opt == 1 and 3 or opt == 2 and 1 or 0.45) * 1.15, 44)
        local spots, i = {}, 0
        for k = 1, 14 do
            local d = 0.5 + (reach - 0.5) * (k - 1) / 13
            i = i + 1
            local a = ANGLES[(i - 1) % #ANGLES + 1]
            spots[#spots + 1] = { C.x + d * math.cos(a), C.y + d * math.sin(a), 0 }
        end
        batch("field", opt, math.floor(C.x), math.floor(C.y), 0, rv[1], rv[2], spots)
    end
end
Pz.log({ ev = "field_done" })

if not Pz.suite then Pz.done() end
