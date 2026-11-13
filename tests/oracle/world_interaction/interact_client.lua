-- The interact key (E) against world objects, stock client, solo world, motion harness: what each press does for a door (plain, locked, locked by key with and without the key,
-- from outside and inside), a window (closed, open, locked, with a curtain and shift), a fridge, a light switch and a bed, with the held time of the press.
-- The key is pressed for N updates (3 = a tap, 29 and 31 straddle the half second at 60 updates per second, 45 and 130 are holds). Each trial: stand on a spot, face the object, press,
-- record every update under its tag; rows ev = "trial" give the object state before and after, the timed actions queued and the OnContextKey count.
-- Places (terrain2.lua): door on the north edge of 10722, 10275 (outside to the north); window on the west edge of 10725, 10266 (outside to the west).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wi-interact --script tests/oracle/world_interaction/interact_client.lua
-- Public Lua API only.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()
local inv = p:getInventory()
local SETTLE = 60
local contextKeyEvents = 0
Events.OnContextKey.Add(function(pl, ms) contextKeyEvents = contextKeyEvents + 1 end)
pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)

local function doorAt(sq, north)
    if not sq then return nil end
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if instanceof(o, "IsoDoor") and o:getNorth() == north then return o end
    end
    return nil
end
local function g(o, name, ...)
    if o == nil then return "NIL" end
    local args = { ... }
    local ok, v = pcall(function() return o[name](o, unpack(args)) end)
    if ok then
        if type(v) == "number" or type(v) == "boolean" or type(v) == "string" or v == nil then return v end
        return tostring(v)
    end
    return "ERR:" .. tostring(v)
end

local given = {}
local function give(list)
    for _, it in ipairs(given) do pcall(function() inv:Remove(it) end) end
    given = {}
    for _, t in ipairs(list or {}) do
        local ok, it = pcall(function() return inv:AddItem(t) end)
        if ok and it then given[#given + 1] = it end
    end
    return given
end

local function queueNames()
    local names = {}
    local ok = pcall(function()
        local q = ISTimedActionQueue.getTimedActionQueue(p)
        for _, a in ipairs(q.queue) do names[#names + 1] = a.Type or "?" end
    end)
    return names
end

local function stand(x, y, dir)
    Pz.tpHold(x, y, 0, 45, 6)
    Pz.wait(SETTLE)
    M.quiet(false)
    Pz.tpHold(x, y, 0, 10, 6)
    pcall(function() g(p, "faceDirection", dir) end)
    Pz.wait(30)
end

local function ser(t)
    if type(t) ~= "table" then return tostring(t) end
    local keys = {}
    for k in pairs(t) do keys[#keys + 1] = k end
    table.sort(keys)
    local out = {}
    for _, k in ipairs(keys) do out[#out + 1] = k .. "=" .. tostring(t[k]) end
    return table.concat(out, ",")
end

-- a press of `updates` updates (shift held when asked), recorded; `probe` reads the object state; after the release the object state and the player's state name are
-- watched for WATCH updates and every change is logged with its update number counted from the key-down request
local WATCH = 200
local function press(tag, updates, probe, shift)
    Pz.rec(tag)
    local before = probe and probe() or nil
    contextKeyEvents = 0
    Pz.log({ ev = "trial_start", tag = tag, updates = updates, x = p:getX(), y = p:getY(), state = g(p, "getCurrentStateName"), dir = tostring(g(p, "getDir")), shift = shift and true or false,
        before = before, queue = queueNames() })
    local n0 = Pz.n()
    if shift then Pz.key("shift", true) Pz.wait(20) n0 = Pz.n() end
    Pz.key("e", true)
    Pz.wait(updates)
    Pz.key("e", false)
    local changes, lastObj, lastState = {}, ser(before), g(p, "getCurrentStateName")
    for i = 1, WATCH do
        Pz.wait(1)
        local o = probe and ser(probe()) or ""
        local st = g(p, "getCurrentStateName")
        if o ~= lastObj or st ~= lastState then
            changes[#changes + 1] = { at = Pz.n() - n0, obj = (o ~= lastObj) and o or nil, state = (st ~= lastState) and st or nil }
            lastObj, lastState = o, st
        end
        if i == 3 then
            Pz.log({ ev = "trial_after_release", tag = tag, queue = queueNames(), state = st, ctxEvents = contextKeyEvents, obj = probe and probe() or nil })
        end
    end
    if shift then Pz.key("shift", false) end
    Pz.log({ ev = "trial_end", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ(), state = g(p, "getCurrentStateName"), queue = queueNames(), ctxEvents = contextKeyEvents,
        after = probe and probe() or nil, changes = changes, released_at = updates })
    Pz.rec(nil)
end

local TAPS = { 3, 29, 31, 45 }

-- ------------------------------------------------------------------ doors
-- the door on the north edge of 10722, 10275: its north side (y 10274) is the room, its south side (y 10275) is outdoors (measured: the player's outside flag)
local ROOM, OUTDOOR = { 10722.5, 10274.5, IsoDirections.S }, { 10722.5, 10275.5, IsoDirections.N }
local function doors()
    local sq = cell:getGridSquare(10722, 10275, 0)
    local d = doorAt(sq, true)
    if not d then Pz.log({ ev = "door_missing" }) return end
    local function probe() return { open = g(d, "IsOpen"), locked = g(d, "isLocked"), lbk = g(d, "isLockedByKey"), key = g(d, "getKeyId") } end
    local KEYID = 4242
    g(d, "setKeyId", KEYID)
    -- setLockedByKey also sets the plain lock flag, so it comes first
    local function reset(open, locked, lbk)
        g(d, "setLockedByKey", lbk or false)
        g(d, "setLocked", locked or false)
        if g(d, "IsOpen") ~= (open or false) then g(d, "ToggleDoorSilent") end
    end
    local function keyed(id) local k = give({ "Base.Key1" })[1] if k then k:setKeyId(id) end end
    for _, n in ipairs({ 3, 31, 45 }) do
        reset(false) give({}) stand(ROOM[1], ROOM[2], ROOM[3])
        press("door_unlocked_room_e" .. n, n, probe)
    end
    reset(false) give({}) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_unlocked_outdoor_e3", 3, probe)
    reset(true) press("door_unlocked_open_outdoor_e3", 3, probe)
    -- plain lock (locked, not by key; the door has key number 4242)
    reset(false, true, false) give({}) stand(ROOM[1], ROOM[2], ROOM[3])
    press("door_plainlock_room_nokey_e3", 3, probe)
    reset(false, true, false) give({}) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_plainlock_outdoor_nokey_e3", 3, probe)
    reset(false, true, false) keyed(KEYID) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_plainlock_outdoor_key_e3", 3, probe)
    -- locked by key
    reset(false, true, true) give({}) stand(ROOM[1], ROOM[2], ROOM[3])
    press("door_lbk_room_nokey_e3", 3, probe)
    reset(false, true, true) give({}) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_lbk_outdoor_nokey_e3", 3, probe)
    press("door_lbk_outdoor_nokey_e45", 45, probe)
    reset(false, true, true) keyed(KEYID + 1) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_lbk_outdoor_wrongkey_e3", 3, probe)
    reset(false, true, true) keyed(KEYID) stand(OUTDOOR[1], OUTDOOR[2], OUTDOOR[3])
    press("door_lbk_outdoor_key_e3", 3, probe)
    press("door_lbk_outdoor_key_after_unlock_e3", 3, probe)
    reset(false) give({})
end

-- ------------------------------------------------------------------ windows
-- the window on the west edge of 10725, 10266: its west side (x 10724) is the room (a bedroom), its east side (x 10725) is outdoors; this window carries a curtain
local WROOM, WOUT = { 10724.6, 10266.5, IsoDirections.E }, { 10725.4, 10266.5, IsoDirections.W }
local function windows()
    local sq = cell:getGridSquare(10725, 10266, 0)
    local w = sq and sq:getWindow()
    if not w then Pz.log({ ev = "window_missing" }) return end
    local function probe() return { open = g(w, "IsOpen"), locked = g(w, "isLocked"), perma = g(w, "isPermaLocked"), smashed = g(w, "isSmashed"),
        curtainOpen = w:HasCurtains() and g(w:HasCurtains(), "IsOpen") or "none" } end
    -- toggling clears the lock flag, so the lock comes after the toggle
    local function reset(open, locked, perma)
        if g(w, "IsOpen") ~= (open or false) then g(w, "ToggleWindow", p) Pz.wait(60) end
        g(w, "setIsLocked", locked or false) g(w, "setPermaLocked", perma or false)
    end
    for _, n in ipairs({ 3, 31, 45 }) do
        reset(false) give({}) stand(WROOM[1], WROOM[2], WROOM[3])
        press("win_closed_room_e" .. n, n, probe)
    end
    reset(false) stand(WOUT[1], WOUT[2], WOUT[3])
    press("win_closed_outdoor_e3", 3, probe)
    reset(true) stand(WROOM[1], WROOM[2], WROOM[3])
    press("win_open_room_e3", 3, probe)
    reset(true) press("win_open_room_e45", 45, probe)
    reset(true) stand(WOUT[1], WOUT[2], WOUT[3])
    press("win_open_outdoor_e45", 45, probe)
    reset(false, true, false) stand(WROOM[1], WROOM[2], WROOM[3])
    press("win_locked_room_e3", 3, probe)
    for i = 1, 3 do
        reset(false, true, false) stand(WOUT[1], WOUT[2], WOUT[3])
        press("win_locked_outdoor_e3_try" .. i, 3, probe)
    end
    for i = 1, 3 do
        reset(false, true, false) stand(WOUT[1], WOUT[2], WOUT[3])
        press("win_locked_outdoor_e130_try" .. i, 130, probe)
    end
    reset(false, false, true) stand(WROOM[1], WROOM[2], WROOM[3])
    press("win_perma_room_e45", 45, probe)
    reset(false)
    -- shift: the curtain from the room side (open to closed, closed to open) and from outdoors
    stand(WROOM[1], WROOM[2], WROOM[3])
    press("win_curtain_room_shift_e3", 3, probe, true)
    press("win_curtain_room_shift_e3_again", 3, probe, true)
    stand(WOUT[1], WOUT[2], WOUT[3])
    press("win_curtain_outdoor_shift_e3", 3, probe, true)
end

-- ------------------------------------------------------------------ the things E does not do, and the bed
local function scanFirst(pred)
    for x = 10682, 10762 do for y = 10232, 10312 do
        local s = cell:getGridSquare(x, y, 0)
        if s then
            local objs = s:getObjects()
            for i = 0, objs:size() - 1 do
                local ok, r = pcall(pred, objs:get(i))
                if ok and r then return objs:get(i), x, y end
            end
        end
    end end
    return nil
end
local function standNear(x, y)
    for _, d in ipairs({ { 0, 1, IsoDirections.N }, { 0, -1, IsoDirections.S }, { 1, 0, IsoDirections.W }, { -1, 0, IsoDirections.E } }) do
        local s, t = cell:getGridSquare(x + d[1], y + d[2], 0), cell:getGridSquare(x, y, 0)
        if s and t and s:isFree(false) and not s:isBlockedTo(t) and s:canReachTo(t) then return x + d[1] + 0.5, y + d[2] + 0.5, d[3] end
    end
end
local function ctype(o) local ok, c = pcall(function() return o:getContainer() end) return ok and c and c:getType() or nil end
local function others()
    local tests = {
        { "fridge", function(o) return ctype(o) == "fridge" end },
        { "counter", function(o) return ctype(o) == "counter" end },
        { "lightswitch", function(o) return instanceof(o, "IsoLightSwitch") end },
        { "bed", function(o) return o:getSprite() and o:getSprite():getProperties():has(IsoFlagType.bed) end },
    }
    for _, t in ipairs(tests) do
        local o, x, y = scanFirst(t[2])
        if o then
            local sx, sy, dir = standNear(x, y)
            if sx then
                give({}) stand(sx, sy, dir)
                local container = o:getContainer()
                local function probe() return { active = instanceof(o, "IsoLightSwitch") and g(o, "isActivated") or nil, lootVisible = g(getPlayerLoot(0), "isVisible"),
                    sitting = g(p, "isSittingOnFurniture"), asleep = g(p, "isAsleep") } end
                Pz.log({ ev = "other_object", tag = t[1], x = x, y = y, ctype = ctype(o), sprite = o:getSprite() and o:getSprite():getName() })
                press(t[1] .. "_e3", 3, probe)
                press(t[1] .. "_e45", 45, probe)
            end
        else
            Pz.log({ ev = "other_missing", tag = t[1] })
        end
    end
end

stand(10722.5, 10272.5, IsoDirections.S)   -- the squares of the house must be loaded before anything is looked up
doors()
windows()
others()
Pz.done()
