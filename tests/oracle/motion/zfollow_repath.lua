-- Re-path trials (spec/sim/navigation.md rule N22; t14: the jump of the player) and a door trial with the cognition option read back after it was set (rule N17): a zombie walks round the end of a wall to a player who walks up and down behind it; the zombie's path target and
-- path object are logged at every update. Helpers: zfollow_lib.lua; navlib.lua is copied next to the scripts by `client_motion.py --extra-lua`.
local F = Pz.lib("zfollow_lib.lua")
if not F then Pz.done() return end
local trial, line, pfTarget, pathId, doorWall, doorWatch = F.trial, F.line, F.pfTarget, F.pathId, F.doorWall, F.doorWatch
local p = Pz.player()
-- T13 re-path: a wall line from the north edge to row 9 (open below), the zombie west of it, the player east of it walking up and down at 1.2 tiles per second
trial({ tag = "t13_repath", barrier = true, noarrive = true, things = line("mapwall", 6, 0, 9), player = { 9, 4 }, zombie = { 3, 4 }, seconds = 45, every = 1, stop = function(z) return F.dist(z, p) < 2.5 end,
    mover = function(k, pl, ox0, oy0)
        if k > 120 then local phase = (k - 120) % 600 pl:setY(oy0 + (phase < 300 and 4.5 + phase * 0.02 or 4.5 + (600 - phase) * 0.02)) end
    end,
    watch = function(z) local r = pfTarget(z) if r then r.pid = pathId(z) r.st = Pz.call(z, "getCurrentStateName") end return r end })
trial({ tag = "t13_repath_still", barrier = true, noarrive = true, things = line("mapwall", 6, 0, 9), player = { 9, 4 }, zombie = { 3, 4 }, seconds = 30, every = 1, stop = function(z) return F.dist(z, p) < 2.5 end,
    watch = function(z) local r = pfTarget(z) if r then r.pid = pathId(z) r.st = Pz.call(z, "getCurrentStateName") end return r end })
trial({ tag = "t11b_door_closed_cog1", cognition = 1, barrier = true, things = doorWall(false, false), player = { 9, 5 }, zombie = { 3, 5 }, seconds = 60, every = 30, watch = doorWatch })
-- T14 how soon a zombie changes its route when the player jumps to the other side: wall from row 1 to row 12 (open at both ends), the zombie west of it goes round the north end;
-- after 300 + 7 j updates the player is put on the west side far south of the zombie. The turn of the zombie is read from its positions (rule N22).
for j = 0, 7 do
    trial({ tag = "t14_jump_" .. j, barrier = true, noarrive = true, things = line("mapwall", 6, 1, 12), player = { 9, 3 }, zombie = { 3, 3 }, seconds = 25, every = 1,
        stop = function(z) return F.dist(z, p) < 2.5 end,
        mover = function(k, pl, ox0, oy0)
            if k == 300 + 7 * j then pl:setX(ox0 + 3.5) pl:setY(oy0 + 10.5) Pz.log({ ev = "jump", tag = "t14_jump_" .. j, k = k, n = Pz.n() }) end
        end,
        watch = function(z) return { zx = z:getX(), zy = z:getY(), st = Pz.call(z, "getCurrentStateName") } end })
end
Pz.done()
