-- context: world
-- Save probe: the stock's own solo world after a short walk, an item added and the exit to the menu, so that the scratch folder (--keep-scratch) holds the
-- files the first save, the autosave and the exit write (names, bytes, the rows of players.db). Rows: sv_before (place, clock, inventory), sv_exit.
-- Public Lua API only.
local p = getPlayer()
local function invList(c)
	local t = {}
	local items = c:getItems()
	for i = 0, items:size() - 1 do t[#t + 1] = items:get(i):getFullType() end
	return table.concat(t, ",")
end
P.wait(300)
p:getInventory():AddItem("Base.Axe")
p:getInventory():AddItem("Base.Apple")
P.wait(900)
local gt = getGameTime()
P.emit("sv_before", { x = p:getX(), y = p:getY(), z = p:getZ(), inv = invList(p:getInventory()), tod = gt:getTimeOfDay(), age = gt:getWorldAgeHours(),
	day = gt:getDay(), month = gt:getMonth(), year = gt:getYear(), name = p:getDescriptor():getForename() .. " " .. p:getDescriptor():getSurname() })
getCore():exitToMenu()
P.wait(600)
P.emit("sv_exit", { frame = P.frame() })
