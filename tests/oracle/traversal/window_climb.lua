-- Client run: climbing through a window in the stock client (solo world, quiet): from outdoors and from the room, standing at the sill with E held, walking and
-- running at it with E held, through an open, a smashed and a glass-removed window, the refusals (barricaded, curtain closed), and the menu entry's action
-- (`ISWorldObjectContextMenu.onClimbThroughWindow`) from the sill and from 1.5 tiles away. Every update of a trial is recorded under its tag (the recorder's rows:
-- position, height, state and animation names) plus a `tv` line per update with the climb variables and, where the game lets a script read it, the animation node.
-- The window is the one of tests/oracle/world_interaction/interact_client.lua: on the west edge of (10725, 10266); its west side is a room, its east side is outdoors.
-- Spec: spec/sim/player-traversal.md TV10 to TV14, spec/sim/world-interaction.md WI2, WI16. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label winclimb --script tests/oracle/traversal/window_climb.lua
-- (holds .local/client.lock, silenced, scratch profile; never use another start). Checker: tests/oracle/traversal/check_window.py RUN/mod_output.jsonl
local W = Pz.lib("window_lib.lua")
local M, p, cell = W.M, W.p, W.cell
local ROOM, OUTSIDE, ROOM_FAR, OUTSIDE_FAR = W.ROOM, W.OUTSIDE, W.ROOM_FAR, W.OUTSIDE_FAR
local EAST, WEST = W.EAST, W.WEST
local reset, trial, walkTo, with = W.reset, W.trial, W.walkTo, W.with

-- the squares exist only once the player stands near them
Pz.tpHold(ROOM[1], ROOM[2], 0, 90, 6)
Pz.wait(60)
M.quiet(false)

-- the sill with E held 45 updates (the stock's interact trial), open window
reset(true)
trial("win_sill_open_in", ROOM, IsoDirections.E, { "e" }, 45)
reset(true)
trial("win_sill_open_out", OUTSIDE, IsoDirections.W, { "e" }, 45)
reset(true)
trial("win_sill_open_in_e3", ROOM, IsoDirections.E, { "e" }, 3)
-- walking and running at the open window with E held (1.5 tiles away)
reset(true)
trial("win_walk_open_in", ROOM_FAR, IsoDirections.E, with({ "e" }, EAST), 140)
reset(true)
trial("win_walk_open_out", OUTSIDE_FAR, IsoDirections.W, with({ "e" }, WEST), 140)
reset(true)
trial("win_run_open_in", ROOM_FAR, IsoDirections.E, with({ "shift", "e" }, EAST), 140)
reset(true)
trial("win_run_open_out", OUTSIDE_FAR, IsoDirections.W, with({ "shift", "e" }, WEST), 140)
-- the same without E: the open window is a wall to a walker
reset(true)
trial("win_walk_noe_in", ROOM_FAR, IsoDirections.E, with({}, EAST), 100)
-- smashed with the glass left
reset(true, true, false)
trial("win_smashed_in_e45", ROOM, IsoDirections.E, { "e" }, 45)
reset(true, true, false)
trial("win_smashed_out_e45", OUTSIDE, IsoDirections.W, { "e" }, 45)
reset(true, true, false)
trial("win_smashed_in_e3", ROOM, IsoDirections.E, { "e" }, 3)
reset(true, true, false)
trial("win_smashed_walk_in", ROOM_FAR, IsoDirections.E, with({ "e" }, EAST), 140)
reset(true, true, false)
trial("win_smashed_in_e45_b", ROOM, IsoDirections.E, { "e" }, 45)
reset(true, true, false)
trial("win_smashed_out_e45_b", OUTSIDE, IsoDirections.W, { "e" }, 45)
-- smashed, glass removed
reset(true, true, true)
trial("win_glassout_in_e3", ROOM, IsoDirections.E, { "e" }, 3)
reset(true, true, true)
trial("win_glassout_in_e45", ROOM, IsoDirections.E, { "e" }, 45)
reset(true, true, true)
trial("win_glassout_out_e45", OUTSIDE, IsoDirections.W, { "e" }, 45)
-- closed window with E at the sill (the stock's trial opens it)
reset(false)
trial("win_closed_in_e45", ROOM, IsoDirections.E, { "e" }, 45)
-- curtain closed on an open window
reset(true, false, false, false)
trial("win_curtain_in_e45", ROOM, IsoDirections.E, { "e" }, 45)
reset(true, false, false, false)
trial("win_curtain_out_e45", OUTSIDE, IsoDirections.W, { "e" }, 45)
reset(true, false, false, true)
-- barricaded (a plank on the outdoor side), open window
reset(true)
do
    local w = window()
    local ok, err = pcall(function() IsoBarricade.AddBarricadeToObject(w, false) end)
    Pz.log({ ev = "barricade_added", ok = ok, err = tostring(err), barricaded = Pz.call(w, "isBarricaded"), window = winState(w) })
    trial("win_barricade_in_e45", ROOM, IsoDirections.E, { "e" }, 45)
    trial("win_barricade_out_e45", OUTSIDE, IsoDirections.W, { "e" }, 45)
    pcall(function()
        local b = w:getBarricadeForCharacter(p)
        if b then b:removeFromWorld() b:removeFromSquare() end
    end)
    pcall(function()
        local b = w:getBarricadeOppositeCharacter(p)
        if b then b:removeFromWorld() b:removeFromSquare() end
    end)
    Pz.log({ ev = "barricade_removed", barricaded = Pz.call(w, "isBarricaded") })
end
-- the menu entry's action (the shipped context menu handler): from the sill and from 1.5 tiles away, open and smashed window
local function menuClimb(w) pcall(function() ISWorldObjectContextMenu.onClimbThroughWindow({ w }, w, 0) end) end
reset(true)
trial("win_menu_open_in_sill", ROOM, IsoDirections.E, {}, 0, menuClimb)
reset(true)
trial("win_menu_open_out_sill", OUTSIDE, IsoDirections.W, {}, 0, menuClimb)
reset(true)
trial("win_menu_open_in_far", ROOM_FAR, IsoDirections.E, {}, 0, menuClimb)
reset(true)
trial("win_menu_open_out_far", OUTSIDE_FAR, IsoDirections.W, {}, 0, menuClimb)
reset(true, true, false)
trial("win_menu_smashed_in_sill", ROOM, IsoDirections.E, {}, 0, menuClimb)
reset(true, true, true)
trial("win_menu_glassout_out_sill", OUTSIDE, IsoDirections.W, {}, 0, menuClimb)
reset(false)
trial("win_menu_closed_in_sill", ROOM, IsoDirections.E, {}, 0, menuClimb)
reset(true)
reset(true)
walkTo("win_walkto_open_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
reset(true)
walkTo("win_walkto_open_out", OUTSIDE_FAR, IsoDirections.W, 10722, 10266)
reset(false)
walkTo("win_walkto_closed_in", ROOM_FAR, IsoDirections.E, 10727, 10266)
reset(true)
Pz.done()
