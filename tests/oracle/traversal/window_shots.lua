-- Client run: pictures of the climb through an open window (the character at the sill, E held), from the room and from outdoors: a screenshot every 8 updates
-- from the update the climb state begins, until it ends. Companion of window_climb.lua (positions and variables); the window is the same.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label winshots --script tests/oracle/traversal/window_shots.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()
local ROOM, OUTSIDE = { 10724.6, 10266.5 }, { 10725.4, 10266.5 }
local SHOT_EVERY, SHOT_UNTIL = 8, 96

local function window() return cell:getGridSquare(10725, 10266, 0):getWindow() end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function stand(spot, dir)
    Pz.tpHold(spot[1], spot[2], 0, 45, 6)
    Pz.wait(60)
    M.quiet(false)
    Pz.tpHold(spot[1], spot[2], 0, 10, 6)
    pcall(function() p:faceDirection(dir) end)
    Pz.wait(30)
    p:getBodyDamage():RestoreToFullHealth()
end
local function trial(tag, spot, dir)
    stand(spot, dir)
    Pz.rec(tag)
    Pz.key("e", true)
    local began
    local n0 = Pz.n()
    while Pz.n() - n0 < 300 do
        Pz.wait(1)
        if stateName() == "ClimbThroughWindowState" then began = began or Pz.n() end
        if began then
            local since = Pz.n() - began
            if since % SHOT_EVERY == 0 and since <= SHOT_UNTIL then Pz.shot(string.format("%s_%03d", tag, since)) end
            if since > SHOT_UNTIL then break end
        end
    end
    Pz.key("e", false)
    Pz.log({ ev = "trial_end", tag = tag, began = began, x = p:getX(), y = p:getY() })
    Pz.rec(nil)
    Pz.wait(120)
end

Pz.tpHold(ROOM[1], ROOM[2], 0, 90, 6)
Pz.wait(60)
M.holdHour(12)
-- the windows of the interface that the game opens at the start cover the character: hidden
local hidden = {}
pcall(function()
    local ui = UIManager.getUI()
    for i = 0, ui:size() - 1 do
        local t = ui:get(i):getTable()
        local kind = t and t.Type
        if kind and (string.find(kind, "Window") or kind == "ISCharacterInfoWindow" or kind == "ISInventoryPage") then
            ui:get(i):setVisible(false)
            hidden[#hidden + 1] = kind
        end
    end
end)
Pz.log({ ev = "hidden_windows", kinds = table.concat(hidden, ",") })
Pz.wait(20)
local w = window()
if not Pz.call(w, "IsOpen") then Pz.call(w, "ToggleWindow", p) Pz.wait(60) end
trial("climb_in", ROOM, IsoDirections.E)
trial("climb_out", OUTSIDE, IsoDirections.W)
Pz.done()
