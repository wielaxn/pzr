-- World context menu capture (stock client, solo world, motion harness): what the right-click menu offers for a door, a window, a curtain, a container, floor items, a bed,
-- a light switch, a generator, a fence, a corpse and bare ground, under named conditions (inventory, side of the wall, state of the object).
-- The menu is asked for the way a right click asks: the object under the pointer goes through the context manager (which adds the other objects of its square and of the square
-- under the pointer) and the shipped menu builder; the rows are the options the player would see (label, greyed, tooltip, handler name, submenu).
-- Rows: ev = "menu" (tag, rows, player side), "found" (what the scan found), "pick" (pointer pick), "floor_radius" (floor items against the pointer distance).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wi-menus --script tests/oracle/world_interaction/menus_client.lua
-- Public Lua API only. Places: the house of terrain2.lua (door on the north edge of 10722, 10275; window on the west edge of 10725, 10266; railing at 10725, 10275).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()
local inv = p:getInventory()
local HOUSE_X, HOUSE_Y = 10722, 10272
local SETTLE = 60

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

local function step(tag) Pz.log({ ev = "step", tag = tag }) end
-- the containers the loot window lists for the player's place: one entry per button (title, container type, item count, explored flag)
local function lootList()
    local out = {}
    local ok = pcall(function()
        local page = getPlayerLoot(0)
        page:refreshBackpacks()
        for i, b in ipairs(page.backpacks) do
            local inv = b.inventory
            out[#out + 1] = { title = b.name, ctype = inv and inv:getType() or nil, items = inv and inv:getItems():size() or nil, explored = inv and inv:isExplored() or nil,
                parent = inv and inv:getParent() and tostring(inv:getParent():getSprite() and inv:getParent():getSprite():getName() or inv:getParent()) or nil }
        end
    end)
    if not ok then out.err = true end
    return out
end
pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
ISWorldObjectContextMenu.disableWorldMenu = false

-- ------------------------------------------------------------------ inventory of the trial
local given = {}
local function give(list)
    for _, it in ipairs(given) do pcall(function() inv:Remove(it) end) end
    given = {}
    for _, t in ipairs(list or {}) do
        local ok, it = pcall(function() return inv:AddItem(t) end)
        if ok and it then given[#given + 1] = it else Pz.log({ ev = "give_failed", type = t }) end
    end
end

-- ------------------------------------------------------------------ the handler names
local HANDLER_TABLES = { "ISWorldObjectContextMenu", "ISInventoryPaneContextMenu", "ISFarmingMenu", "ISCampingMenu", "ISBBQMenu", "ISTrapMenu", "ISRadioAndTvMenu",
    "ISInventoryBuildMenu", "ISBuildMenu", "AnimalContextMenu", "ISVehicleMenu", "ISHutchMenu", "ISSearchManager", "corpseStorageCheck", "ISMoveableSpriteProps", "ISMoveablesAction",
    "ISWorldMenuElements", "ISGeneratorInfoWindow", "ISFeedingTroughMenu", "ISSimpleBuildMenu", "ISContextEntity", "ISFishingUI", "ISLightActions" }
local handlerName = {}
for _, tn in ipairs(HANDLER_TABLES) do
    local t = _G[tn]
    if type(t) == "table" then
        for k, v in pairs(t) do if type(v) == "function" and not handlerName[v] then handlerName[v] = tn .. "." .. tostring(k) end end
    end
end
local function fnName(o)
    local f = o.onSelect
    if f and handlerName[f] then return handlerName[f] end
    -- a get-up option calls the handler through the context's own function: the handler is its first parameter
    local p1 = o.param1
    if type(p1) == "function" and handlerName[p1] then return handlerName[p1] end
    return f and "?" or nil
end

local function dumpMenu(ctx, depth)
    local rows = {}
    if not ctx or depth > 5 then return rows end
    for i = 1, (ctx.numOptions or 1) - 1 do
        local o = ctx.options[i]
        if o then
            local r = { name = o.name, na = o.notAvailable and true or false, fn = fnName(o) }
            local tip = o.toolTip
            if tip then r.tip = tostring(tip.name or "") .. "|" .. tostring(tip.description or "") end
            if o.subOption then
                local ok, sub = pcall(function() return ctx:getSubMenu(o.subOption) end)
                if ok and sub then r.sub = dumpMenu(sub, depth + 1) end
            end
            rows[#rows + 1] = r
        end
    end
    return rows
end

local function standingInfo()
    local sq = p:getCurrentSquare()
    return { x = p:getX(), y = p:getY(), z = p:getZ(), outside = g(p, "isOutside"), room = sq and sq:getRoom() and sq:getRoom():getName() or false,
        dir = tostring(g(p, "getDir")) }
end

-- one menu, the way a right click on `objs[1]` asks (screen point: the middle of its square unless given)
local function menu(tag, objs, opts)
    opts = opts or {}
    local o1 = objs[1]
    local sq = o1:getSquare()
    local wx, wy, wz = opts.wx or (sq:getX() + 0.5), opts.wy or (sq:getY() + 0.5), sq:getZ()
    local sx, sy = ISCoordConversion.ToScreen(wx, wy, wz)
    if opts.sx then sx, sy = opts.sx, opts.sy end
    step("menu_begin " .. tag)
    local ok, ctx = pcall(function() return ISContextManager.getInstance().createWorldMenu(0, o1, objs, sx, sy) end)
    step("menu_created " .. tostring(ok))
    local rows, err
    if ok and ctx then rows = dumpMenu(ctx, 0) elseif not ok then err = tostring(ctx) end
    Pz.log({ ev = "menu", tag = tag, ok = ok, err = err, sx = sx, sy = sy, player = standingInfo(), rows = rows, speed = g(UIManager.getSpeedControls(), "getCurrentGameSpeed"),
        inv = opts.inv, loot = opts.loot and lootList() or nil })
    if ok and ctx then pcall(function() ctx:hideAndChildren() end) end
    Pz.wait(2)
end

local function stand(x, y, z, dir)
    step("stand_begin")
    Pz.tpHold(x, y, z or 0, 45, (z or 0) > 0 and 1 or 6)
    Pz.wait(SETTLE)
    Pz.tpHold(x, y, z or 0, 10, (z or 0) > 0 and 1 or 6)
    if dir then g(p, "faceDirection", dir) end
    Pz.wait(15)
    step("stand_end")
end

-- ------------------------------------------------------------------ scan of the area for the kinds of objects
stand(HOUSE_X + 0.5, HOUSE_Y + 0.5, 0)
local found = {}
local function scan(pred, key, limit)
    found[key] = found[key] or {}
    for x = HOUSE_X - 40, HOUSE_X + 40 do
        for y = HOUSE_Y - 40, HOUSE_Y + 40 do
            local s = cell:getGridSquare(x, y, 0)
            if s then
                local objs = s:getObjects()
                for i = 0, objs:size() - 1 do
                    local o = objs:get(i)
                    local ok, r = pcall(pred, o, s)
                    if ok and r then
                        local cont = nil pcall(function() cont = o:getContainer() end)
                        found[key][#found[key] + 1] = { o = o, x = x, y = y, why = r, explored0 = cont and cont:isExplored() or nil, items0 = cont and cont:getItems():size() or nil }
                        if #found[key] >= (limit or 6) then return end
                    end
                end
            end
        end
    end
end
local function ctype(o)
    local ok, c = pcall(function() return o:getContainer() end)
    if ok and c then return c:getType() end
    return nil
end
scan(function(o) return ctype(o) == "fridge" and "fridge" end, "fridge", 3)
scan(function(o) return ctype(o) == "counter" and "counter" end, "counter", 3)
scan(function(o) return ctype(o) == "wardrobe" and "wardrobe" end, "wardrobe", 3)
scan(function(o) return (ctype(o) == "crate" or ctype(o) == "shelves") and ctype(o) end, "crate_shelves", 3)
scan(function(o) return instanceof(o, "IsoLightSwitch") and "lightswitch" end, "lightswitch", 4)
scan(function(o) local sp = o:getSprite() local n = sp and sp:getName() return n and string.find(n, "bedding") and sp:getProperties():has(IsoFlagType.bed) and "bed" end, "bed", 3)
scan(function(o) return instanceof(o, "IsoDoor") and o:getSquare():getRoom() ~= nil and "door_room" end, "door_room", 4)
scan(function(o) return instanceof(o, "IsoDoor") and o:IsOpen() and "door_open" end, "door_open", 2)
scan(function(o) return instanceof(o, "IsoWindow") and o:HasCurtains() and "window_curtain" end, "window_curtain", 3)
scan(function(o) return instanceof(o, "IsoWindowFrame") and "window_frame" end, "window_frame", 2)
scan(function(o) return o:getSprite() and (o:getSprite():getProperties():has(IsoFlagType.HoppableN) or o:getSprite():getProperties():has(IsoFlagType.HoppableW)) and "hoppable" end, "hoppable", 3)
scan(function(o) return instanceof(o, "IsoStove") and "stove" end, "stove", 2)
for k, list in pairs(found) do
    local out = {}
    for _, f in ipairs(list) do out[#out + 1] = { x = f.x, y = f.y, why = f.why, explored0 = f.explored0, items0 = f.items0, sprite = f.o:getSprite() and f.o:getSprite():getName() } end
    Pz.log({ ev = "found", key = k, list = out })
end

-- a free square next to (x, y) to stand on, preferring the sides in the order given: returns the square and the direction that faces the object
local function standNear(x, y, z)
    for _, d in ipairs({ { 0, 1, IsoDirections.N }, { 0, -1, IsoDirections.S }, { 1, 0, IsoDirections.W }, { -1, 0, IsoDirections.E } }) do
        local s = cell:getGridSquare(x + d[1], y + d[2], z or 0)
        local t = cell:getGridSquare(x, y, z or 0)
        if s and t and s:isFree(false) and not s:isBlockedTo(t) and s:canReachTo(t) then return x + d[1] + 0.5, y + d[2] + 0.5, d[3] end
    end
    return nil
end

-- ------------------------------------------------------------------ doors
local TOOLS = { "Base.Crowbar", "Base.Hammer", "Base.Plank", "Base.Plank", "Base.Nails", "Base.Nails", "Base.Sheet", "Base.Screwdriver" }
local function doors()
    local sq = cell:getGridSquare(10722, 10275, 0)
    local d = doorAt(sq, true)
    if not d then Pz.log({ ev = "door_missing" }) return end
    local function state() return { open = g(d, "IsOpen"), locked = g(d, "isLocked"), lbk = g(d, "isLockedByKey"), key = g(d, "getKeyId"), barr = g(d, "isBarricaded"),
        hoppable = g(d, "isHoppable"), curtain = g(d, "HasCurtains") and true or false } end
    local out_x, out_y = 10722.5, 10273.5   -- north of the door: outside
    local in_x, in_y = 10722.5, 10276.5     -- south of the door: inside
    local cases = {
        { "door_out_plain", out_x, out_y, IsoDirections.S, {} },
        { "door_in_plain", in_x, in_y, IsoDirections.N, {} },
        { "door_out_tools", out_x, out_y, IsoDirections.S, TOOLS },
        { "door_in_tools", in_x, in_y, IsoDirections.N, TOOLS },
    }
    g(d, "setLocked", false) g(d, "setLockedByKey", false)
    if g(d, "IsOpen") then g(d, "ToggleDoorSilent") end
    for _, c in ipairs(cases) do
        give(c[5]) stand(c[2], c[3], 0, c[4])
        menu(c[1], { d }, { inv = table.concat(c[5], ",") })
        Pz.log({ ev = "door_state", tag = c[1], state = state() })
    end
    -- locked (plain lock) and locked by key, with and without the key, outside and inside
    local KEYID = 4242
    g(d, "setKeyId", KEYID)
    for _, lock in ipairs({ "locked", "lockedbykey" }) do
        g(d, "setLockedByKey", lock == "lockedbykey") g(d, "setLocked", true)   -- setLockedByKey also sets the plain lock flag, so the plain lock comes last
        for _, c in ipairs({ { "out", out_x, out_y, IsoDirections.S }, { "in", in_x, in_y, IsoDirections.N } }) do
            give({}) stand(c[2], c[3], 0, c[4])
            menu("door_" .. lock .. "_" .. c[1] .. "_nokey", { d }, {})
            give({ "Base.Crowbar" }) stand(c[2], c[3], 0, c[4])
            menu("door_" .. lock .. "_" .. c[1] .. "_crowbar", { d }, { inv = "Crowbar" })
            give({}) local key = inv:AddItem("Base.Key1")
            if key then g(key, "setKeyId", KEYID) given[#given + 1] = key end
            stand(c[2], c[3], 0, c[4])
            menu("door_" .. lock .. "_" .. c[1] .. "_key", { d }, { inv = "Key1 " .. KEYID })
            Pz.log({ ev = "door_state", tag = "door_" .. lock .. "_" .. c[1], state = state() })
        end
    end
    g(d, "setLocked", false) g(d, "setLockedByKey", false)
    -- open door
    give({}) stand(out_x, out_y, 0, IsoDirections.S)
    g(d, "ToggleDoorSilent")
    menu("door_out_open", { d }, {})
    Pz.log({ ev = "door_state", tag = "door_out_open", state = state() })
    g(d, "ToggleDoorSilent")
    -- barricaded door with planks, with and without the tools
    local okb, bar = pcall(function() return IsoBarricade.AddBarricadeToObject(d, true) end)
    if okb and bar then
        pcall(function() bar:addPlank(p) end)
        give({}) stand(out_x, out_y, 0, IsoDirections.S)
        menu("door_out_barricaded_notools", { d }, {})
        give({ "Base.Crowbar", "Base.Hammer" }) stand(out_x, out_y, 0, IsoDirections.S)
        menu("door_out_barricaded_tools", { d }, { inv = "Crowbar,Hammer" })
        Pz.log({ ev = "door_state", tag = "door_barricaded", state = state(), planks = g(bar, "getNumPlanks") })
        pcall(function() bar:removeFromWorld() bar:removeFromSquare() end)
        pcall(function() d:getSquare():transmitRemoveItemFromSquare(bar) end)
    else
        Pz.log({ ev = "barricade_failed", err = tostring(bar) })
    end
    give({})
end

-- ------------------------------------------------------------------ windows
local function windows()
    local sq = cell:getGridSquare(10725, 10266, 0)
    local w = sq and sq:getWindow()
    if not w then Pz.log({ ev = "window_missing" }) return end
    local function state() return { open = g(w, "IsOpen"), locked = g(w, "isLocked"), perma = g(w, "isPermaLocked"), smashed = g(w, "isSmashed"), glassRemoved = g(w, "isGlassRemoved"),
        barr = g(w, "isBarricaded"), curtain = g(w, "HasCurtains") and true or false, canClimb = g(w, "canClimbThrough", p), health = g(w, "getHealth"), north = g(w, "getNorth") } end
    local out_x, out_y = 10723.5, 10266.5   -- west of the window: outside
    local in_x, in_y = 10726.5, 10266.5     -- east of the window: inside
    local function pair(tag, inventory)
        give(inventory or {})
        stand(out_x, out_y, 0, IsoDirections.E) menu(tag .. "_out", { w }, { inv = table.concat(inventory or {}, ",") })
        stand(in_x, in_y, 0, IsoDirections.W) menu(tag .. "_in", { w }, { inv = table.concat(inventory or {}, ",") })
        Pz.log({ ev = "window_state", tag = tag, state = state() })
    end
    g(w, "setIsLocked", false) g(w, "setPermaLocked", false)
    if g(w, "IsOpen") then g(w, "ToggleWindow", p) Pz.wait(30) end
    pair("win_closed_unlocked")
    g(w, "setIsLocked", true) pair("win_closed_locked")
    g(w, "setIsLocked", false) g(w, "setPermaLocked", true) pair("win_closed_permalocked")
    g(w, "setPermaLocked", false)
    pair("win_closed_tools", { "Base.Crowbar", "Base.Hammer", "Base.Plank", "Base.Plank", "Base.Nails", "Base.Nails", "Base.Sheet" })
    g(w, "setIsLocked", true) pair("win_locked_crowbar", { "Base.Crowbar" }) g(w, "setIsLocked", false)
    g(w, "ToggleWindow", p) Pz.wait(30) pair("win_open") pair("win_open_sheet", { "Base.Sheet" })
    g(w, "ToggleWindow", p) Pz.wait(30)
    g(w, "setSmashed", true) pair("win_smashed") pair("win_smashed_item", { "Base.Hammer" })
    g(w, "setGlassRemoved", true) pair("win_glass_removed")
    g(w, "setSmashed", false) g(w, "setGlassRemoved", false)
    local okb, bar = pcall(function() return IsoBarricade.AddBarricadeToObject(w, true) end)
    if okb and bar then
        pcall(function() bar:addPlank(p) end)
        pair("win_barricaded_notools")
        pair("win_barricaded_tools", { "Base.Crowbar", "Base.Hammer" })
        pcall(function() bar:removeFromWorld() bar:removeFromSquare() end)
        pcall(function() w:getSquare():transmitRemoveItemFromSquare(bar) end)
    end
    -- a curtain on the window
    local okc = pcall(function() return w:addSheet(p) end)
    Pz.log({ ev = "curtain_add", ok = okc, curtain = g(w, "HasCurtains") and true or false })
    if g(w, "HasCurtains") then
        pair("win_curtain_open")
        pcall(function() w:openCloseCurtain(p) end) pair("win_curtain_closed")
        pcall(function() w:removeSheet(p) end)
    end
    give({})
end

local function curtains()
    for _, f in ipairs(found.window_curtain or {}) do
        local w = f.o
        local sx, sy, dir = standNear(f.x, f.y, 0)
        if sx then
            give({ "Base.Sheet" }) stand(sx, sy, 0, dir)
            menu("curtain_window_" .. f.x .. "_" .. f.y, { w }, {})
            Pz.log({ ev = "window_state", tag = "curtain_window", state = { open = g(w, "IsOpen"), locked = g(w, "isLocked"), perma = g(w, "isPermaLocked") } })
            return
        end
    end
end

-- ------------------------------------------------------------------ containers, bed, light switch, stove, hoppable, bare ground
local function onObjects(key, label, inventory, n)
    for i, f in ipairs(found[key] or {}) do
        if i > (n or 2) then break end
        local sx, sy, dir = standNear(f.x, f.y, 0)
        if sx then
            give(inventory or {}) stand(sx, sy, 0, dir)
            menu(label .. "_" .. i, { f.o }, { inv = table.concat(inventory or {}, ","), loot = true })
            Pz.log({ ev = "object_state", tag = label .. "_" .. i, x = f.x, y = f.y, sprite = f.o:getSprite() and f.o:getSprite():getName(), ctype = ctype(f.o),
                explored = f.o:getContainer() and g(f.o:getContainer(), "isExplored"), items = f.o:getContainer() and g(f.o:getContainer(), "getItems") and f.o:getContainer():getItems():size() })
        else
            Pz.log({ ev = "no_stand", key = key, x = f.x, y = f.y })
        end
    end
end

local function lightswitches()
    for i, f in ipairs(found.lightswitch or {}) do
        if i > 3 then break end
        local ls = f.o
        local sx, sy, dir = standNear(f.x, f.y, 0)
        if sx then
            for _, inventory in ipairs({ {}, { "Base.Screwdriver", "Base.ElectronicsScrap", "Base.LightBulb", "Base.Battery" } }) do
                give(inventory) stand(sx, sy, 0, dir)
                menu("lightswitch_" .. i .. "_inv" .. #inventory, { ls }, { inv = table.concat(inventory, ",") })
                Pz.log({ ev = "light_state", tag = "lightswitch_" .. i, canSwitch = g(ls, "canSwitchLight"), active = g(ls, "isActivated"), bulb = g(ls, "hasLightBulb"),
                    battery = g(ls, "getUseBattery"), canModify = g(ls, "getCanBeModified"), power = g(ls, "getPower"), hydro = g(getWorld(), "isHydroPowerOn"),
                    room = ls:getSquare():getRoom() and ls:getSquare():getRoom():getName() or false })
            end
        end
    end
end

local function floorItems()
    -- a clear outdoor square next to the house wall
    local fx, fy = 10719, 10282
    local sq = cell:getGridSquare(fx, fy, 0)
    if not sq then Pz.log({ ev = "floor_missing" }) return end
    local function clearFloor() for i = sq:getWorldObjects():size() - 1, 0, -1 do pcall(function() sq:transmitRemoveItemFromSquare(sq:getWorldObjects():get(i)) end) end end
    clearFloor()
    local function addItem(t, x, y) local it = sq:AddWorldInventoryItem(t, x or 0.5, y or 0.5, 0) return it end
    local scenarios = {
        { "floor_one_nails", { "Base.Nails" } },
        { "floor_two_nails", { "Base.Nails", "Base.Nails" } },
        { "floor_three_nails", { "Base.Nails", "Base.Nails", "Base.Nails" } },
        { "floor_two_axes", { "Base.Axe", "Base.Axe" } },
        { "floor_mixed", { "Base.Nails", "Base.Hammer", "Base.Apple" } },
        { "floor_bag", { "Base.Bag_Schoolbag" } },
        { "floor_clothes", { "Base.Tshirt_DefaultTEXTURE" } },
    }
    for _, sc in ipairs(scenarios) do
        clearFloor()
        for i, t in ipairs(sc[2]) do addItem(t, 0.3 + 0.1 * i, 0.5) end
        give({}) stand(fx + 0.5, fy + 1.5, 0, IsoDirections.N)
        local wo = sq:getWorldObjects()
        local first = wo:size() > 0 and wo:get(0) or nil
        local sx, sy
        if first then sx, sy = first:getScreenPosX(0), first:getScreenPosY(0) end
        menu(sc[1], { first or sq:getObjects():get(0) }, { sx = sx, sy = sy, loot = true })
        Pz.log({ ev = "floor_state", tag = sc[1], count = wo:size(), sx = sx, sy = sy,
            items = (function() local t = {} for i = 0, wo:size() - 1 do local o = wo:get(i) t[#t + 1] = { type = g(o:getItem(), "getFullType"), x = g(o, "getWorldPosX"), y = g(o, "getWorldPosY"), z = g(o, "getWorldPosZ"), xo = g(o, "getXoff"), yo = g(o, "getYoff"), zo = g(o, "getZoff"), drop = o.dropTime } end return t end)() })
    end
    -- the pointer distance from one item: which entries remain
    clearFloor() addItem("Base.Nails", 0.5, 0.5)
    give({}) stand(fx + 0.5, fy + 1.5, 0, IsoDirections.N)
    local wo = sq:getWorldObjects():get(0)
    local bx, by = wo:getScreenPosX(0), wo:getScreenPosY(0)
    local zoom = g(getCore(), "getZoom", 0)
    for _, dx in ipairs({ 0, 20, 40, 47, 49, 60, 90 }) do
        local ok, ctx = pcall(function() return ISContextManager.getInstance().createWorldMenu(0, wo, { wo }, bx + dx, by) end)
        local names = {}
        if ok and ctx then for _, r in ipairs(dumpMenu(ctx, 0)) do names[#names + 1] = r.name end end
        Pz.log({ ev = "floor_radius", dx = dx, zoom = zoom, rows = names })
        if ok and ctx then pcall(function() ctx:hideAndChildren() end) end
        Pz.wait(2)
    end
    -- with a full inventory (no room)
    clearFloor()
    Pz.log({ ev = "floor_done" })
    for i = sq:getWorldObjects():size() - 1, 0, -1 do pcall(function() sq:transmitRemoveItemFromSquare(sq:getWorldObjects():get(i)) end) end
end

local function generator()
    local fx, fy = 10719, 10284
    local sq = cell:getGridSquare(fx, fy, 0)
    if not sq then return end
    local item = instanceItem("Base.Generator")
    sq:AddWorldInventoryItem(item, 0.5, 0.5, 0)
    local gen = sq:getGenerator()
    Pz.log({ ev = "generator_made", ok = gen ~= nil })
    if gen then
        for _, inventory in ipairs({ {}, { "Base.PetrolCan", "Base.Wrench" } }) do
            give(inventory) stand(fx + 0.5, fy + 1.5, 0, IsoDirections.N)
            menu("generator_inv" .. #inventory, { gen }, { inv = table.concat(inventory, ",") })
            Pz.log({ ev = "generator_state", running = g(gen, "isActivated"), fuel = g(gen, "getFuel"), condition = g(gen, "getCondition"), connected = g(gen, "isConnected") })
        end
        pcall(function() gen:remove() end)
        pcall(function() sq:transmitRemoveItemFromSquare(gen) end)
    end
    give({})
end

local function corpse()
    local fx, fy = 10719, 10286
    local sq = cell:getGridSquare(fx, fy, 0)
    if not sq then return end
    local ok, body = pcall(function() return createRandomDeadBody(sq, 0) end)
    Pz.log({ ev = "corpse_made", ok = ok, body = tostring(body) })
    if ok and body then
        give({}) stand(fx + 0.5, fy + 1.5, 0, IsoDirections.N)
        menu("corpse_plain", { body }, { loot = true })
        pcall(function() body:removeFromWorld() body:removeFromSquare() end)
    end
end

local function hoppable()
    for i, f in ipairs(found.hoppable or {}) do
        if i > 2 then break end
        local sx, sy, dir = standNear(f.x, f.y, 0)
        if sx then
            give({}) stand(sx, sy, 0, dir)
            menu("hoppable_" .. i, { f.o }, {})
        end
    end
end

local function ground()
    local sq = cell:getGridSquare(10719, 10290, 0)
    if sq and sq:getObjects():size() > 0 then
        give({}) stand(10719.5, 10291.5, 0, IsoDirections.N)
        menu("ground_plain", { sq:getObjects():get(0) }, {})
    end
end

-- ------------------------------------------------------------------ pointer picking
local function picks()
    -- what the picker answers at points on a few objects (the frame has been drawn: the picker holds the objects of the last frame)
    local sq = cell:getGridSquare(10722, 10275, 0)
    local d = doorAt(sq, true)
    stand(10722.5, 10274.5, 0, IsoDirections.S)
    Pz.wait(30)
    local function point(x, y, z) local sx, sy = ISCoordConversion.ToScreen(x, y, z) return sx, sy end
    local function rec(tag, sx, sy, fn)
        local ok, res = pcall(fn, sx, sy)
        Pz.log({ ev = "pick", tag = tag, sx = sx, sy = sy, ok = ok, res = tostring(res), sprite = ok and res and g(res, "getSprite") and g(g(res, "getSprite"), "getName") or nil })
    end
    local sx, sy = point(10722.5, 10275.0, 0.5)
    rec("PickDoor_opaque_at_door", sx, sy, function(a, b) return IsoObjectPicker.Instance:PickDoor(a, b, false) end)
    rec("PickDoor_transparent_at_door", sx, sy, function(a, b) return IsoObjectPicker.Instance:PickDoor(a, b, true) end)
    rec("ContextPick_at_door", sx, sy, function(a, b) return IsoObjectPicker.Instance:ContextPick(a, b) end)
    rec("PickWindow_at_door", sx, sy, function(a, b) return IsoObjectPicker.Instance:PickWindow(a, b) end)
    local wx, wy = point(10725.0, 10266.5, 0.5)
    rec("PickWindow_at_window", wx, wy, function(a, b) return IsoObjectPicker.Instance:PickWindow(a, b) end)
    rec("ContextPick_at_window", wx, wy, function(a, b) return IsoObjectPicker.Instance:ContextPick(a, b) end)
    local gx, gy = point(10722.5, 10272.5, 0)
    rec("ContextPick_at_floor", gx, gy, function(a, b) return IsoObjectPicker.Instance:ContextPick(a, b) end)
    local f = (found.fridge or {})[1]
    if f then
        local fx, fy = point(f.x + 0.5, f.y + 0.5, 0.5)
        rec("ContextPick_at_fridge", fx, fy, function(a, b) return IsoObjectPicker.Instance:ContextPick(a, b) end)
    end
    -- the object the pointer event hands to the click handlers: the picked object's own tile through the manager's picked tile
    local ok, res = pcall(function() return UIManager.getPickedTile() end)
    Pz.log({ ev = "pick", tag = "UIManager_getPickedTile", ok = ok, res = tostring(res) })
end

local function plainWindow()
    -- a window made on a clear outdoor square (no curtain): the sheet option, with and without a sheet
    local sq = cell:getGridSquare(10719, 10288, 0)
    if not sq then return end
    local w = IsoWindow.new(cell, sq, getSprite("fixtures_windows_01_1"), true)
    sq:AddSpecialObject(w)
    sq:RecalcAllWithNeighbours(true)
    g(w, "setIsLocked", false)
    for _, inventory in ipairs({ {}, { "Base.Sheet" } }) do
        give(inventory) stand(10719.5, 10289.5, 0, IsoDirections.N)
        menu("plainwindow_inv" .. #inventory, { w }, { inv = table.concat(inventory, ",") })
    end
    pcall(function() sq:transmitRemoveItemFromSquare(w) end)
    give({})
end

local ONLY = Pz.wiOnly
local function want(name) return not ONLY or ONLY[name] end
if want("doors") then doors() end
if want("windows") then windows() end
if want("curtains") then curtains() end
if want("containers") then
    onObjects("fridge", "fridge", {}, 1)
    onObjects("counter", "counter", {}, 1)
    onObjects("wardrobe", "wardrobe", {}, 1)
    onObjects("crate_shelves", "crate_shelves", {}, 1)
    onObjects("stove", "stove", {}, 1)
end
if want("bed") then onObjects("bed", "bed", {}, 2) end
if want("lights") then lightswitches() end
if want("hoppable") then hoppable() end
if want("floor") then floorItems() end
if want("generator") then generator() end
if want("corpse") then corpse() end
if want("ground") then ground() end
if want("picks") then picks() end
if want("plainwindow") then plainWindow() end
Pz.done()
