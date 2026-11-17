-- Client run: the climb through a window that is shut and smashed, a window with the glass out, and the walk action across windows in other states. Second part of
-- window_climb.lua (the same helpers, window_lib.lua): the first run measured open and open-and-smashed windows; here the sash is shut and the glass broken, which is
-- what the game leaves after a window is hit (the sash stays shut), and the walk action is asked to cross a smashed, a shut-and-smashed and a barricaded window.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label winclimb2 --script tests/oracle/traversal/window_climb2.lua
local W = Pz.lib("window_lib.lua")
local M, p = W.M, W.p
local ROOM, OUTSIDE, ROOM_FAR, OUTSIDE_FAR = W.ROOM, W.OUTSIDE, W.ROOM_FAR, W.OUTSIDE_FAR
local reset, trial, walkTo, with = W.reset, W.trial, W.walkTo, W.with
local EAST, WEST = W.EAST, W.WEST

Pz.tpHold(ROOM[1], ROOM[2], 0, 90, 6)
Pz.wait(60)
M.quiet(false)

-- shut sash, glass broken and left
for _, n in ipairs({ 3, 45 }) do
    reset(false, true, false)
    trial("win_shutsmashed_in_e" .. n, ROOM, IsoDirections.E, { "e" }, n)
end
reset(false, true, false)
trial("win_shutsmashed_out_e45", OUTSIDE, IsoDirections.W, { "e" }, 45)
reset(false, true, false)
trial("win_shutsmashed_out_e3", OUTSIDE, IsoDirections.W, { "e" }, 3)
-- shut sash, glass out
reset(false, true, true)
trial("win_shutglassout_in_e3", ROOM, IsoDirections.E, { "e" }, 3)
reset(false, true, true)
trial("win_shutglassout_out_e3", OUTSIDE, IsoDirections.W, { "e" }, 3)
-- open sash, glass left, a tap (the open-smashed tap was no climb and no shut) and a second hold of the same
reset(true, true, false)
trial("win_opensmashed_in_e3_b", ROOM, IsoDirections.E, { "e" }, 3)
-- the menu entry at a shut and smashed window
local function menuClimb(w) pcall(function() ISWorldObjectContextMenu.onClimbThroughWindow({ w }, w, 0) end) end
reset(false, true, false)
trial("win_menu_shutsmashed_in_sill", ROOM, IsoDirections.E, {}, 0, menuClimb)
reset(false, true, true)
trial("win_menu_shutglassout_out_far", OUTSIDE_FAR, IsoDirections.W, {}, 0, menuClimb)
-- the walk action across windows in other states
reset(true, true, false)
walkTo("win_walkto_opensmashed_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
reset(false, true, false)
walkTo("win_walkto_shutsmashed_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
reset(false, true, true)
walkTo("win_walkto_shutglassout_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
reset(true)
do
    local w = W.window()
    pcall(function() IsoBarricade.AddBarricadeToObject(w, false) end)
    walkTo("win_walkto_barricade_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
    pcall(function()
        local b = w:getBarricadeForCharacter(p)
        if b then b:removeFromWorld() b:removeFromSquare() end
    end)
    pcall(function()
        local b = w:getBarricadeOppositeCharacter(p)
        if b then b:removeFromWorld() b:removeFromSquare() end
    end)
end
-- the walk action from a spot 3 squares from the window, with the window open: the route's first corner
reset(true)
walkTo("win_walkto_open_in_far", { 10721.5, 10266.5 }, IsoDirections.E, 10729, 10266)
-- the same across a window whose far side holds a wall of the building next to it: (10727, 10269) outdoors, a longer way round
reset(true)
walkTo("win_walkto_open_diag", ROOM_FAR, IsoDirections.E, 10727, 10264)
reset(true)
Pz.done()
