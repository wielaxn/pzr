local emit = ...
local act = getActivatedMods()
local a = {}
for i = 0, act:size() - 1 do a[#a + 1] = act:get(i) end
emit("ACTIVE " .. table.concat(a, ","))
emit("done")
