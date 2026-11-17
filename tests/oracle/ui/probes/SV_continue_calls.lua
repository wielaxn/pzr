-- context: menu
-- The engine calls the main menu's Continue button makes in the stock client over a seeded save (ui_oracle.py --seed-save --census): the census phase brackets the click and the first
-- seconds after it; rows: census (P.phase), sv_continue. Public Lua API only.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(120)
local o = MainScreen.instance.latestSaveOption
P.phase("before_click")
P.mouse(o:getAbsoluteX() + o:getWidth() / 2, o:getAbsoluteY() + o:getHeight() / 2)
P.wait(10)
P.click(1)
P.wait(30)
P.phase("click_window")
P.emit("sv_continue", { world = S(getWorld():getWorld()), mode = S(getWorld():getGameMode()), map = S(getWorld():getMap()), up = S(MainScreen.instance:getIsVisible()), loading = S(getCore():isChallenge()) })
P.wait(240)
P.phase("later")
local p = getPlayer()
local inv = {}
if p then
	local items = p:getInventory():getItems()
	for i = 0, items:size() - 1 do inv[#inv + 1] = items:get(i):getFullType() end
	table.sort(inv)
end
local gt = getGameTime()
P.emit("sv_continue", { world = S(getWorld():getWorld()), ingame = S(isIngameState and isIngameState()), name = p and (p:getDescriptor():getForename() .. " " .. p:getDescriptor():getSurname()) or "nil",
	x = p and p:getX() or -1, y = p and p:getY() or -1, z = p and p:getZ() or -1, inv = table.concat(inv, ","), tod = gt:getTimeOfDay(), month = gt:getMonth(), day = gt:getDay(),
	daylength = S(getSandboxOptions():getOptionByName("DayLength"):getValue()) })
P.done()
