-- WPN-PROBE-ARMOUR-1 (2026-11-22): what a stock zombie wears and what that is worth, read through the public Lua surface only (the worn items and their getters,
-- the item's visual for the holes, the character's per-part defense call). Loaded by the blocks armdress, armdressed, armnaked and armplayer of melee_runs.lua
-- with Pz.lib("armour_read.lua"); no game code, one text record per zombie.
local R = {}

R.BODY = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck",
	"Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back" }
local PIDX = {}
for i, n in ipairs(R.BODY) do PIDX[n] = i - 1 end

local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 60) end
local function num(v) if type(v) == "number" then return v end return nil end
local function g6(v) if type(v) == "number" then return string.format("%.6g", v) end return S(v) end

-- a body part value (an enum object) as the index of the 18 parts of R.BODY; the raw text when it is none of them
local function partIndex(v)
	local s = S(v)
	if PIDX[s] ~= nil then return PIDX[s] end
	local ix = try(function() return v:index() end)
	if type(ix) == "number" then return ix end
	return "?" .. s:sub(1, 24)
end

local function coveredOf(item)
	local l = try(function() return item:getCoveredParts() end)
	local t = {}
	local n = try(function() return l:size() end)
	if type(n) == "number" then for i = 0, n - 1 do t[#t + 1] = S(partIndex(l:get(i))) end end
	return table.concat(t, "+")
end

-- the parts the item's visual has a hole at (the visual keeps one value per part)
local function holedOfVisual(vis)
	local t = {}
	for i, name in ipairs(R.BODY) do
		local h = try(function() return vis:getHole(BloodBodyPartType[name]) end)
		if h == true or (type(h) == "number" and h > 0) then t[#t + 1] = S(i - 1) end
	end
	return table.concat(t, "+")
end

local function holedOf(item) return holedOfVisual(try(function() return item:getVisual() end)) end

-- one worn item as text: location|type|condition|canHaveHoles|scratch|bite|bullet|holesNumber|holedParts|coveredParts|neckModifier
function R.itemRecord(it)
	local function get(name) return try(function() return it[name](it) end) end
	return table.concat({ S(get("getBodyLocation")), S(get("getFullType")), S(get("getCondition")), S(get("getCanHaveHoles")), g6(get("getScratchDefense")),
		g6(get("getBiteDefense")), g6(get("getBulletDefense")), S(get("getHolesNumber")), holedOf(it), coveredOf(it), g6(get("getNeckProtectionModifier")) }, "|")
end

local function wornList(chr)
	local wi = try(function() return chr:getWornItems() end)
	local out = {}
	local n = try(function() return wi:size() end)
	if type(n) ~= "number" then return out, S(n) end
	for i = 0, n - 1 do
		local it = try(function() return wi:getItemByIndex(i) end)
		if it ~= nil and type(it) ~= "string" then out[#out + 1] = it end
	end
	return out, nil
end

-- the character's own per-part defense call, bite and scratch, for the 18 parts: "b0,b1,...;s0,s1,..."
function R.defenseString(chr)
	local b, s = {}, {}
	for i = 0, 17 do
		b[#b + 1] = g6(try(function() return chr:getBodyPartClothingDefense(i, true, false) end))
		s[#s + 1] = g6(try(function() return chr:getBodyPartClothingDefense(i, false, false) end))
	end
	return table.concat(b, ",") .. ";" .. table.concat(s, ",")
end

-- a zombie's drawn clothes are its item visuals (its worn-item list is filled later, when its inventory is made); one visual as text in the format of itemRecord:
-- the script's values come from a new item of the visual's type, the holes from the visual
function R.visualRecord(v)
	local typ = S(try(function() return v:getItemType() end))
	local inst = try(function() return instanceItem(typ) end)
	local function get(name) return try(function() return inst[name](inst) end) end
	local vholes = try(function() return v:getHolesNumber() end)
	return table.concat({ S(get("getBodyLocation")), typ, "-", S(get("getCanHaveHoles")), g6(get("getScratchDefense")), g6(get("getBiteDefense")), g6(get("getBulletDefense")),
		S(vholes), holedOfVisual(v), coveredOf(inst), g6(get("getNeckProtectionModifier")) }, "|")
end

local function visualRecords(z)
	local list = ItemVisuals.new()
	pcall(function() z:getItemVisuals(list) end)
	local recs, holes = {}, 0
	local n = try(function() return list:size() end)
	if type(n) ~= "number" then return recs, 0 end
	for i = 0, n - 1 do
		local v = list:get(i)
		recs[#recs + 1] = R.visualRecord(v)
		holes = holes + (num(try(function() return v:getHolesNumber() end)) or 0)
	end
	return recs, holes
end

-- the record of one zombie: its drawn garments (visuals) with their holes, per-part defense of the character call, sex and outfit
function R.zombieRecord(z)
	local recs, holes = visualRecords(z)
	return { worn = table.concat(recs, ";"), wornN = #recs, holes = holes, def = R.defenseString(z),
		female = S(try(function() return z:isFemale() end)), outfit = S(try(function() return z:getOutfitName() end)) }
end

-- the zombie's inventory as it is made for a corpse (the call that fills the worn-item list): the worn items with their condition and the other things it carries
function R.inventoryRecord(z)
	pcall(function() z:DoZombieInventory() end)
	local items = wornList(z)
	local recs = {}
	for _, it in ipairs(items) do recs[#recs + 1] = R.itemRecord(it) end
	local inv = try(function() return z:getInventory():getItems() end)
	local types, n = {}, try(function() return inv:size() end)
	if type(n) == "number" then for i = 0, n - 1 do types[#types + 1] = S(try(function() return inv:get(i):getFullType() end)) end end
	return { wornLate = table.concat(recs, ";"), wornLateN = #items, invN = n, inv = table.concat(types, ",") }
end

-- take every garment off a zombie: the drawn visuals, the worn list and the inventory
function R.strip(z)
	pcall(function() z:getItemVisuals():clear() end)
	pcall(function() z:clearWornItems() end)
	pcall(function() z:getInventory():clear() end)
	pcall(function() z:resetModelNextFrame() end)
end

-- the sandbox values and the clock the creation holes depend on
function R.environment()
	local function opt(name) return S(try(function() return getSandboxOptions():getOptionByName(name):getValue() end)) end
	local gt = getGameTime()
	return { clothingDegradation = opt("ClothingDegradation"), armorFactor = opt("ZombieLore.ZombiesArmorFactor"), maxDefense = opt("ZombieLore.ZombiesMaxDefense"),
		worldAgeHours = S(try(function() return gt:getWorldAgeHours() end)), month = S(try(function() return gt:getMonth() end)),
		nightsSurvived = S(try(function() return gt:getNightsSurvived() end)) }
end

-- the solo character's worn items with the clothing script's stomping power, its other getters that mention a stomp
function R.playerRecord(p)
	local items = wornList(p)
	local recs = {}
	for _, it in ipairs(items) do
		recs[#recs + 1] = R.itemRecord(it) .. "|stomp=" .. S(try(function() return it:getStompPower() end))
	end
	return table.concat(recs, ";")
end

return R
