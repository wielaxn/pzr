-- c2: items lying on a square: how many can be added, weights, offsets, removal, items on a table-like object, the square's floor container
do
  local s = at(5, 5)
  local function floorinfo(tag, extra)
    local wo = s:getWorldObjects()
    local r = {kind = "floor", tag = tag, n = wo:size(), weight = g(s, "getTotalWeightOfItemsOnFloor")}
    if extra then for k, v in pairs(extra) do r[k] = v end end
    emit(r)
  end
  floorinfo("empty")
  local added = {}
  for i = 1, 300 do
    local it = instanceItem("Base.Plank")
    local ok, wo = pcall(function() return s:AddWorldInventoryItem(it, 0.5, 0.5, 0.0) end)
    added[#added + 1] = wo
    if i == 1 or i == 10 or i == 50 or i == 100 or i == 200 or i == 300 then floorinfo("planks_" .. i, {ok = ok, z = (ok and wo) and g(wo, "getZ") or -1, off = (ok and wo) and g(wo, "getWorldPosZ") or -1}) end
  end
  -- heavy item and the 50-weight floor limit (hasRoomFor on the floor container of the character)
  local fl
  pcall(function() fl = s:getFloor() and s:getFloor():getContainer() end)
  emit({kind = "floor_container", have = fl ~= nil})
  for _, k in ipairs({"Base.Plank"}) do
    for _, idx in ipairs({1, 2, 5, 20, 100, 300}) do
      local wo = added[idx]
      if wo then emit({kind = "floor_item", idx = idx, id = g(wo, "getItem") and tostring(g(wo, "getItem")) or "", z = g(wo, "getZ"), wx = g(wo, "getWorldPosX"), wy = g(wo, "getWorldPosY"), wz = g(wo, "getWorldPosZ")}) end
    end
  end
  -- removing them
  local wos = s:getWorldObjects()
  for i = wos:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(wos:get(i)) end) end
  floorinfo("after_remove")
  for i = 1, 5 do pcall(function() s:AddWorldInventoryItem(instanceItem("Base.Axe"), 0.5, 0.5, 0.0) end) end
  floorinfo("five_axes")
  wos = s:getWorldObjects()
  for i = wos:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(wos:get(i)) end) end
  -- one item of weight 200: the engine does not refuse
  local big = instanceItem("Base.Plank")
  pcall(function() big:setActualWeight(200) end)
  local ok = pcall(function() s:AddWorldInventoryItem(big, 0.5, 0.5, 0.0) end)
  floorinfo("big_item", {ok = ok})
  wos = s:getWorldObjects()
  for i = wos:size() - 1, 0, -1 do pcall(function() s:removeWorldObject(wos:get(i)) end) end
  -- world items on a surface: a table with surface height; the item's height offset
  local tbl = make and nil
  clearall()
end
