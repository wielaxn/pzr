-- S1 probe 10: the enum `BloodBodyPartType` (the parts of the body clothes cover and blood and dirt lie on): its members, their numbers and names, the static
-- functions, and that the list `Clothing:getCoveredParts()` holds the very members of the class table.
-- Server script (tools/oracle/sim.py --script tests/oracle/items/s1_blood_part_type.lua --id s1_blood_part_type --bot); receives ctx.
-- The same file must run on our host with the same lines (tests/oracle/items/check_s1.py --probe s1_blood_part_type compares them).
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err" end

local NAMES = {"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L",
  "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back", "MAX"}
for _, n in ipairs(NAMES) do
  local m = BloodBodyPartType[n]
  E("bbpt.member", {name = n, has = S(m ~= nil), str = try(function() return tostring(m) end), index = try(function() return m:index() end),
    ordinal = try(function() return m:ordinal() end), nm = try(function() return m:name() end), toindex = try(function() return BloodBodyPartType.ToIndex(m) end),
    display = try(function() return m:getDisplayName() end),
    fromindex = try(function() return BloodBodyPartType.FromIndex(m:index()) == m end), fromstring = try(function() return BloodBodyPartType.FromString(n) == m end),
    valueof = try(function() return BloodBodyPartType.valueOf(n) == m end)})
end
E("bbpt.statics", {fromindex_out = try(function() return BloodBodyPartType.FromIndex(99) end), fromindex_neg = try(function() return BloodBodyPartType.FromIndex(-1) end),
  fromindex_max = try(function() return BloodBodyPartType.FromIndex(18) end), fromstring_bad = try(function() return BloodBodyPartType.FromString("Nope") end),
  valueof_bad = try(function() return BloodBodyPartType.valueOf("Nope") end), toindex_nil = try(function() return BloodBodyPartType.ToIndex(nil) end),
  values = try(function() local v = BloodBodyPartType.values() local out = {} for i = 0, v:size() - 1 do out[#out + 1] = tostring(v:get(i)) end return v:size() .. ":" .. table.concat(out, ",") end)})
local jacket = instanceItem("Base.Jacket_Black")
local covered = jacket:getCoveredParts()
local out = {}
for i = 0, covered:size() - 1 do
  local p = covered:get(i)
  out[#out + 1] = tostring(p) .. "/" .. S(p == BloodBodyPartType[tostring(p)]) .. "/" .. S(p:index())
end
E("bbpt.covered", {item = "Base.Jacket_Black", parts = table.concat(out, ",")})
local mt = instanceItem("Base.Hammer")
E("bbpt.noclothing", {covered = try(function() return mt:getCoveredParts() end), nbr = try(function() return instanceItem("Base.Jacket_Black"):getNbrOfCoveredParts() end)})
