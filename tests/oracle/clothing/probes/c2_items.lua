-- c2: every clothing item worn alone on a scenario player: body location, covered parts, defence per part (bite, scratch, bullet) at
-- full, half and zero condition (one line per item); then the location table of the body location group.
local p = newp(3)
local function pack(bite, bullet)
  local t = {}
  for i = 0, 17 do
    local v = p:getBodyPartClothingDefense(i, bite, bullet)
    if v ~= 0 then t[#t + 1] = i .. ":" .. string.format("%.6g", v) end
  end
  return table.concat(t, ",")
end
local all = getScriptManager():getAllItems()
local n = 0
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  local full = sc:getFullName()
  if tostring(sc:getItemType()) == "base:clothing" then
    local ok, err = pcall(function()
      p:clearWornItems()
      local it = instanceItem(full)
      p:getInventory():AddItem(it)
      local loc = it:getBodyLocation()
      p:setWornItem(loc, it)
      local row = {kind = "item", full = full, loc = tostring(loc), cov = list_names(it:getCoveredParts()), cm = it:getConditionMax(), worn = p:getWornItems():size(),
        bite = pack(true, false), scr = pack(false, false), bul = pack(false, true)}
      local cm = it:getConditionMax()
      if cm > 0 then
        it:setCondition(math.floor(cm / 2))
        row.cond2 = it:getCondition(); row.bite2 = pack(true, false); row.scr2 = pack(false, false); row.bul2 = pack(false, true)
        it:setCondition(0)
        row.bite0 = pack(true, false); row.scr0 = pack(false, false); row.bul0 = pack(false, true)
      end
      ctx.emit(row)
      p:getInventory():Remove(it)
    end)
    if not ok then ctx.emit({kind = "itemerr", full = full, err = tostring(err)}) end
    n = n + 1
    if n % 200 == 0 then ctx.tick(1) end
  end
end
ctx.emit({kind = "items_done", n = n})
