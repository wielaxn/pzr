-- m1: the item a moveable tile becomes: methods of the moveable item, the item made from every moveable sprite (name, weight, sprite), the container it carries
do
  local function names(o)
    local t = {}
    local function walk(tb, depth)
      if type(tb) ~= "table" or depth > 4 then return end
      for k, v in pairs(tb) do if type(k) == "string" and type(v) == "function" then t[#t + 1] = k end end
      local m2 = getmetatable(tb)
      if m2 and type(m2.__index) == "table" then walk(m2.__index, depth + 1) end
    end
    local mt = getmetatable(o)
    walk(mt and mt.__index, 0)
    table.sort(t)
    return table.concat(t, ",")
  end
  local it = instanceItem("Moveables.Moveable")
  emit({kind = "mv_api", ok = it ~= nil, full = it and it:getFullType() or "", names = it and names(it) or ""})
  local lines = ctx.read_lines("moveablesprites.txt")
  local n = 0
  for _, name in ipairs(lines or {}) do
    local item = instanceItem("Moveables.Moveable")
    local ok, e = pcall(function() item:ReadFromWorldSprite(name) end)
    n = n + 1
    local r = {kind = "mv_item", sprite = name, ok = ok, err = ok and "" or tostring(e):sub(1, 60)}
    r.name = g(item, "getName"); r.display = g(item, "getDisplayName"); r.weight = g(item, "getActualWeight"); r.weight2 = g(item, "getWeight")
    r.ws = g(item, "getWorldSprite"); r.cat = g(item, "getCategory"); r.type = g(item, "getType"); r.moveable = g(item, "isMoveable")
    r.cont = item:getContainer() ~= nil
    r.usedelta = g(item, "getUseDelta"); r.cap = (item.getInventory and item:getInventory()) and g(item:getInventory(), "getCapacity") or "-"
    emit(r)
    if n >= 700 then break end
  end
  emit({kind = "mv_end", n = n})
end
