-- Probe (KEYRING-3): whether the inner container of a bag item starts explored, for a fresh key ring, a school bag, a bag in a player's inventory and a worn bag,
-- and what the shipped fill does to such a container. Server script (tools/oracle/sim.py --script ... --bot).
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function B(b) return b and "t" or "f" end
local function names(c) local t = {} for i = 0, c:getItems():size() - 1 do t[#t + 1] = c:getItems():get(i):getFullType() end return table.concat(t, ",") end
local bot = ctx.player()
local ok, err = pcall(function()
	for _, full in ipairs({"Base.KeyRing", "Base.Bag_Schoolbag", "Base.Wallet", "Base.Bag_DuffelBag"}) do
		local item = instanceItem(full)
		local box = item:getInventory()
		E("fresh", {t = full, explored = B(box:isExplored()), n = box:getItems():size(), ctype = tostring(box:getType())})
	end
	local inv = bot:getInventory()
	for i = 0, inv:getItems():size() - 1 do
		local item = inv:getItems():get(i)
		if item.getInventory and item:IsInventoryContainer() then
			local box = item:getInventory()
			E("held", {t = item:getFullType(), explored = B(box:isExplored()), n = box:getItems():size(), name = item:getName()})
		end
	end
	local bag = inv:AddItem("Base.Bag_Schoolbag")
	E("added", {explored = B(bag:getInventory():isExplored())})
	bot:setWornItem(bag:getBodyLocation(), bag)
	E("worn", {explored = B(bag:getInventory():isExplored())})
	ItemPicker.fillContainer(bag:getInventory(), bot)
	E("filled", {explored = B(bag:getInventory():isExplored()), n = bag:getInventory():getItems():size(), items = names(bag:getInventory())})
	local ring = inv:AddItem("Base.KeyRing")
	ItemPicker.fillContainer(ring:getInventory(), bot)
	E("ringfilled", {explored = B(ring:getInventory():isExplored()), items = names(ring:getInventory())})
end)
if not ok then E("error", {err = tostring(err):sub(1, 200)}) end
