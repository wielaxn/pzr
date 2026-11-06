-- Sounds announced by actions other than walking: shouting, a melee swing, a gunshot, doors and windows, a zombie thumping a door.
-- Every sound the world is told about is logged by the mod with the record tag; the script logs what it did and the state of the things it used.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
Pz.call(p, "setGodMod", true)
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(60)
local inv = p:getInventory()

local function act(tag, fn, settle)
    if Pz.call(p, "isDead") then Pz.log({ ev = "player_dead", tag = tag }) Pz.done() while true do coroutine.yield() end end
    Pz.rec(tag)
    Pz.wait(30)
    Pz.log({ ev = "act", tag = tag })
    fn()
    Pz.wait(settle or 90)
    Pz.rec(nil)
end

-- shouts: the shout key is Q in the default bindings (call out); the Lua calls also tried
for rep = 1, 3 do
    act("shout_callout_" .. rep, function() Pz.call(p, "Callout", true) end, 150)
    act("shout_key_" .. rep, function() Pz.key("q", true) Pz.wait(3) Pz.key("q", false) end, 150)
end

-- melee: swing a bat at nothing, with the aim key and the left mouse button
local bat = inv:AddItem("Base.BaseballBat")
Pz.call(p, "setPrimaryHandItem", bat)
Pz.call(p, "setSecondaryHandItem", bat)
Pz.wait(30)
Pz.log({ ev = "equipped", item = bat and bat:getFullType(), primary = Pz.call(p, "getPrimaryHandItem") ~= nil })
Pz.mouse(900, 360)
for rep = 1, 5 do
    act("melee_swing_" .. rep, function()
        Pz.key("ctrl", true) Pz.wait(15)
        Pz.button(true) Pz.wait(4) Pz.button(false)
        Pz.wait(60)
        Pz.key("ctrl", false)
    end, 90)
end

-- a firearm: pistol, loaded
local gun = inv:AddItem("Base.Pistol")
Pz.call(p, "setPrimaryHandItem", gun)
Pz.call(p, "setSecondaryHandItem", nil)
Pz.call(gun, "setContainsClip", true)
Pz.call(gun, "setCurrentAmmoCount", 15)
Pz.call(gun, "setRoundChambered", true)
Pz.wait(30)
Pz.log({ ev = "gun", ammo = Pz.call(gun, "getCurrentAmmoCount"), clip = Pz.call(gun, "isContainsClip"), chambered = Pz.call(gun, "isRoundChambered") })
for rep = 1, 5 do
    act("gun_shot_" .. rep, function()
        Pz.key("ctrl", true) Pz.wait(30)
        Pz.button(true) Pz.wait(4) Pz.button(false)
        Pz.wait(30)
        Pz.key("ctrl", false)
    end, 120)
    Pz.log({ ev = "gun_after", ammo = Pz.call(gun, "getCurrentAmmoCount") })
end
Pz.call(p, "setPrimaryHandItem", nil)

-- doors and windows of a building near the spawn
Pz.tpHold(10695.5, 9383.5, 0, 90)
Pz.wait(90)
local doors, windows = {}, {}
for x = 10655, 10735 do
    for y = 9343, 9423 do
        local sq = cell:getGridSquare(x, y, 0)
        if sq then
            local objs = sq:getObjects()
            for i = 0, objs:size() - 1 do
                local o = objs:get(i)
                if instanceof(o, "IsoDoor") and #doors < 6 then doors[#doors + 1] = o end
                if instanceof(o, "IsoWindow") and #windows < 6 then windows[#windows + 1] = o end
            end
        end
    end
end
Pz.log({ ev = "found", doors = #doors, windows = #windows })
for i, d in ipairs(doors) do
    if i <= 3 then
        local sq = d:getSquare()
        Pz.tpHold(sq:getX() + 0.5, sq:getY() + 2.5, 0, 20)
        Pz.log({ ev = "door", i = i, x = sq:getX(), y = sq:getY(), open = d:IsOpen(), locked = Pz.call(d, "isLocked"), barricaded = Pz.call(d, "isBarricaded"), health = Pz.call(d, "getHealth") })
        act("door_toggle_" .. i, function() Pz.call(d, "ToggleDoor", p) end, 60)
        act("door_toggle_back_" .. i, function() Pz.call(d, "ToggleDoor", p) end, 60)
    end
end
for i, w in ipairs(windows) do
    if i <= 3 then
        local sq = w:getSquare()
        Pz.tpHold(sq:getX() + 0.5, sq:getY() + 2.5, 0, 20)
        Pz.log({ ev = "window", i = i, x = sq:getX(), y = sq:getY(), health = Pz.call(w, "getHealth"), smashed = Pz.call(w, "isSmashed") })
        act("window_open_" .. i, function() Pz.call(w, "ToggleWindow", p) end, 60)
        act("window_smash_" .. i, function() Pz.call(w, "smashWindow", false) end, 90)
    end
end

-- a zombie thumping a closed door (door 4 or the first): the zombie is told its target
local d = doors[4] or doors[1]
if d then
    local sq = d:getSquare()
    Pz.tpHold(sq:getX() + 0.5, sq:getY() + 24.5, 0, 30)         -- the player stays far from the door and the zombies (a dead player voids the run)
    Pz.call(d, "setLocked", true)
    if d:IsOpen() then Pz.call(d, "ToggleDoor", p) end
    Pz.wait(30)
    local dx, dy = (d:getNorth() and 0 or 1), (d:getNorth() and 1 or 0)
    Pz.log({ ev = "thump_door", x = sq:getX(), y = sq:getY(), north = d:getNorth(), health = Pz.call(d, "getHealth"), open = d:IsOpen() })
    for rep = 1, 2 do
        local zs = {}
        for k = 1, rep + 1 do
            local z = Pz.addZombie(sq:getX() + 0.5 + dx * 0.7 + (k - 1) * 0.3 * (1 - dx), sq:getY() + 0.5 + dy * 0.7 + (k - 1) * 0.3 * (1 - dy), 0, "Generic01", false)
            if z then zs[#zs + 1] = z Pz.call(z, "setThumpTarget", d) end
        end
        Pz.track(zs)
        Pz.rec("thump_" .. #zs)
        for t = 1, 20 do
            Pz.wait(30)
            local row = { ev = "thump_state", n = #zs, t = t / 2, health = Pz.call(d, "getHealth"), open = d:IsOpen() }
            for i, z in ipairs(zs) do row["z" .. i] = Pz.call(z, "getCurrentStateName") row["tt" .. i] = Pz.call(z, "getThumpTarget") ~= nil end
            Pz.log(row)
        end
        Pz.rec(nil)
        Pz.track({})
        for _, z in ipairs(zs) do M.removeZombie(z) end
        Pz.wait(30)
    end
end
Pz.done()
