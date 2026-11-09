-- Aim input over the interface: which window pixels refuse the right mouse button as the aim input. The aiming grid found that with the pointer at the
-- left of the window and at its bottom the held button did not aim. This probe walks the pointer over a grid of pixels, with and without the button held, and
-- logs for each: UIManager.isMouseOverInventory(), the player's aiming flag, the screen rectangles of the inventory and loot pages (open or collapsed), and
-- whether the page is under the pointer. Bare hands, standing still in the open field.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)

local function field(page, name)
    local ok, v = pcall(function() return page[name] end)
    if ok and type(v) ~= "function" then return v end
    return nil
end
local function rect(page)
    if not page then return nil end
    return {
        x = Pz.call(page, "getAbsoluteX"), y = Pz.call(page, "getAbsoluteY"), w = Pz.call(page, "getWidth"), h = Pz.call(page, "getHeight"),
        collapsed = field(page, "isCollapsed"), maxDraw = Pz.call(page, "getMaxDrawHeight"), visible = Pz.call(page, "isVisible"), pin = field(page, "pin"),
    }
end
local inv, loot = getPlayerInventory(0), getPlayerLoot(0)
Pz.log({ ev = "pages", inventory = rect(inv), loot = rect(loot), screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight() })

-- every interface element the game holds: rectangle, visibility, and the Lua table's name where it has one (so the element under a refused pointer can be named)
do
    local list = UIManager.getUI()
    for i = 0, list:size() - 1 do
        local ui = list:get(i)
        local tbl = Pz.call(ui, "getTable")
        local kind = nil
        if tbl then
            local ok, v = pcall(function() return tbl.Type or tbl.type or tbl.title or tbl.name end)
            if ok then kind = tostring(v) end
        end
        Pz.log({ ev = "ui", i = i, x = Pz.call(ui, "getAbsoluteX"), y = Pz.call(ui, "getAbsoluteY"), w = Pz.call(ui, "getWidth"), h = Pz.call(ui, "getHeight"),
                 visible = Pz.call(ui, "isVisible"), maxDraw = Pz.call(ui, "getMaxDrawHeight"), kind = kind, capture = Pz.call(ui, "isCapture") })
    end
end

local STEP = 80
for y = 20, 700, STEP do
    for x = 20, 1260, STEP do
        Pz.mouse(x, y)
        Pz.wait(4)
        local over0 = UIManager.isMouseOverInventory()
        Pz.mouseButton(3, true)
        Pz.wait(16)
        Pz.log({ ev = "probe", x = x, y = y, over_before = over0, over = UIManager.isMouseOverInventory(), aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY() })
        Pz.mouseButton(3, false)
        Pz.wait(4)
    end
end
local EXTRA = { { 310, 360 }, { 640, 690 }, { 345, 212 }, { 354, 195 }, { 475, 646 }, { 640, 640 }, { 640, 700 }, { 290, 360 }, { 330, 360 }, { 310, 340 }, { 310, 380 }, { 345, 250 }, { 345, 300 } }
for _, pt in ipairs(EXTRA) do
    Pz.mouse(pt[1], pt[2])
    Pz.wait(4)
    local over0 = UIManager.isMouseOverInventory()
    Pz.mouseButton(3, true)
    Pz.wait(16)
    Pz.log({ ev = "probe", x = pt[1], y = pt[2], over_before = over0, over = UIManager.isMouseOverInventory(), aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY(), extra = true })
    Pz.mouseButton(3, false)
    Pz.wait(4)
end
-- the facing against the pointer's distance: the same screen direction at 20 to 330 pixels from the player's row (pixel row 322 of the window pointer is the aim origin (321.4 in the pair the game reads))
for _, deg in ipairs({ 300, 30, 200 }) do
    for _, dist in ipairs({ 20, 40, 80, 150, 250, 330 }) do
        local a = math.rad(deg)
        local x, y = math.floor(640 + math.cos(a) * dist + 0.5), math.floor(322 + math.sin(a) * dist + 0.5)
        Pz.mouse(x, y)
        Pz.wait(4)
        Pz.mouseButton(3, true)
        Pz.wait(30)
        local fd = Pz.call(p, "getForwardDirection")
        Pz.log({ ev = "dist", deg = deg, dist = dist, x = x, y = y, aiming = Pz.call(p, "isAiming"), fx = fd and fd:getX(), fy = fd and fd:getY(), mx = getMouseX(), my = getMouseY() })
        Pz.mouseButton(3, false)
        Pz.wait(4)
    end
end
Pz.log({ ev = "probe_done" })
Pz.done()
