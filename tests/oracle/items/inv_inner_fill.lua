-- Probe (KEYRING-3): what the picker's fill does to the inner container of a bag item (held, floor-less, fresh) against a plain container of an unlisted type:
-- the number of fills that spawned anything and the tally of what they spawned. Server script (tools/oracle/sim.py --script ... --bot).
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local bot = ctx.player()
local FILLS = 300
local function tally(make)
	local spawned, counts = 0, {}
	for _ = 1, FILLS do
		local box = make()
		ItemPicker.fillContainer(box, bot)
		local n = box:getItems():size()
		if n > 0 then spawned = spawned + 1 end
		for i = 0, n - 1 do
			local t = box:getItems():get(i):getFullType()
			counts[t] = (counts[t] or 0) + 1
		end
		box:removeAllItems()
	end
	local parts = {}
	for t, n in pairs(counts) do parts[#parts + 1] = t .. "=" .. n end
	table.sort(parts)
	return spawned, table.concat(parts, ",")
end
local ok, err = pcall(function()
	local inv = bot:getInventory()
	for _, full in ipairs({"Base.KeyRing", "Base.Bag_Schoolbag", "Base.Wallet", "Base.Bag_DuffelBag"}) do
		local item = inv:AddItem(full)
		local box = item:getInventory()
		local spawned, parts = tally(function() return box end)
		E("held", {t = full, fills = FILLS, spawned = spawned, tally = parts})
		local loose = instanceItem(full)
		local spawned2, parts2 = tally(function() return loose:getInventory() end)
		E("loose", {t = full, fills = FILLS, spawned = spawned2, tally = parts2})
	end
	local plain = tally(function() local c = ItemContainer.new() c:setType("crate") return c end)
	E("plain.crate", {spawned = plain})
	local typed = tally(function() local c = ItemContainer.new() c:setType("Bag_Schoolbag") return c end)
	E("plain.bagtype", {spawned = typed})
	local sq = bot:getCurrentSquare()
	local withgrid = tally(function() local c = ItemContainer.new("crate", sq, nil) c:setSourceGrid(sq) return c end)
	E("crate.square.grid", {spawned = withgrid})
	local nogrid = tally(function() local c = ItemContainer.new("crate", sq, nil) return c end)
	E("crate.square.nogrid", {spawned = nogrid})
	local ringgrid, parts = tally(function() local c = instanceItem("Base.KeyRing"):getInventory() c:setSourceGrid(sq) return c end)
	E("ring.grid", {spawned = ringgrid, tally = parts})
	for _, kind in ipairs({"zzz", "KeyRing", "Bag_Schoolbag", "other", "all", "counter", "shelves"}) do
		local n, parts2 = tally(function() local c = ItemContainer.new(kind, sq, nil) c:setSourceGrid(sq) return c end)
		E("kind.grid", {kind = kind, spawned = n, tally = parts2})
	end
end)
if not ok then E("error", {err = tostring(err):sub(1, 200)}) end
