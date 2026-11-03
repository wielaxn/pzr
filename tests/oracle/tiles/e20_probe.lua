-- Experiment E20 probe (spec writer, tile definitions): the sprites of the T40/T41 scratch mods and Lua-side
-- property changes. Prints one sprite line (PzrTilesDump format) per sprite, then "L" lines.
local emit = ...
local map = getSpriteManager(""):getNamedMap()
local all = transformIntoKahluaTable(map)
local names = {}
for k, _ in pairs(all) do
    if string.find(k, "zzpzr") or string.find(k, "^advertising_01_[0-3]$") then names[#names + 1] = k end
end
table.sort(names)
for i, n in ipairs(names) do emit(PzrTilesDump.spriteLine("explore", i, n, all[n])) end
local function show(tag, name)
    local spr = map:get(name)
    if spr == nil then emit("L " .. tag .. " " .. name .. " absent"); return end
    local p = spr:getProperties()
    local pn = p:getPropertyNames()
    local out = {}
    for i = 0, pn:size() - 1 do out[#out + 1] = pn:get(i) .. "=" .. tostring(p:get(pn:get(i))) end
    local fl = p:getFlagsList()
    local f = {}
    for i = 0, fl:size() - 1 do f[#f + 1] = tostring(fl:get(i)) end
    emit("L " .. tag .. " " .. name .. " id=" .. tostring(spr:getID()) .. " props=" .. table.concat(out, ";")
        .. " flags=" .. table.concat(f, ","))
end
-- Lua sets on a stock sprite: an unregistered value, an unregistered key, a flag name, a set without flag check
local s = map:get("advertising_01_1")
local p = s:getProperties()
p:set("BedType", "pzrNotAValue")
p:set("PzrUnregisteredKey", "x")
p:set("solid", "anything")
p:set("container", "crate", false)
p:set("CustomName", "Chair")
show("after-sets", "advertising_01_1")
p:unset("CustomName")
p:unset(IsoFlagType.solid)
show("after-unsets", "advertising_01_1")
emit("L has-missing-before " .. tostring(map:containsKey("zzpzr_missing_0")))
local m = getSprite("zzpzr_missing_0")
emit("L get-missing " .. tostring(m ~= nil) .. " id=" .. tostring(m and m:getID()) .. " name=" .. tostring(m and m:getName()))
emit("L has-missing-after " .. tostring(map:containsKey("zzpzr_missing_0")))
emit("L map-size " .. tostring(map:size()))
