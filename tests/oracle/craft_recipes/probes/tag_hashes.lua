-- Hash value of every item tag that some item carries (the tag objects' own hashCode), one line per tag:
-- "T <tag> <hash>". Used to measure the order in which an input with several tags lists their items.
local emit = ...
local seen, list = {}, {}
local all = getScriptManager():getAllItems()
for i = 0, all:size() - 1 do
    local arr = all:get(i):getTags():toArray()
    for j = 1, #arr do
        local t = arr[j]
        local name = tostring(t)
        if not seen[name] then
            seen[name] = true
            local ok, h = pcall(function() return t:hashCode() end)
            list[#list + 1] = name .. " " .. tostring(ok and h or ("error " .. tostring(h)))
        end
    end
end
table.sort(list)
for _, l in ipairs(list) do emit("T " .. l) end
emit("tags " .. #list)
-- Perks: "P <id> <name>" for every perk in the perk list (id as Lua shows it, name as getName gives it).
local ok, list2 = pcall(function() return PerkFactory.PerkList end)
if ok and list2 ~= nil then
    for i = 0, list2:size() - 1 do
        local p = list2:get(i)
        emit("P " .. tostring(p) .. " " .. tostring(p:getName()))
    end
else
    emit("P none " .. tostring(list2))
end
emit("done")
