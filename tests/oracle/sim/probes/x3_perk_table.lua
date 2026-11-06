local ctx = ...
local list = PerkFactory.PerkList
for i = 0, list:size() - 1 do
  local pk = list:get(i)
  local t = {}
  for l = 0, 10 do t[#t + 1] = string.format("%d", pk:getTotalXpForLevel(l)) end
  local parent = pk:getParent()
  ctx.emit({id = tostring(pk:getType()), parent = tostring(parent), totals = table.concat(t, ","), passive = tostring(pk:isPassiv()), index = i})
end
