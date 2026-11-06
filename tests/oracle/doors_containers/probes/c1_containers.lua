-- c1: containers of map objects: the container an object gets from its sprite (type, capacity, sounds, fridge and freezer), and what the loaded map holds
do
  local lines = ctx.read_lines("containersprites.txt")
  local n, made = 0, 0
  for _, name in ipairs(lines or {}) do
    n = n + 1
    local s = at(1, 1)
    local o
    pcall(function() o = IsoObject.getNew(s, name, nil, false) end)
    local how = "getNew"
    if not o then pcall(function() o = IsoObject.new(cell, s, name) end); how = "new" end
    if o then
      made = made + 1
      pcall(function() o:createContainersFromSpriteProperties() end)
      local c = g(o, "getContainer")
      local cont = o:getContainer()
      local r = {kind = "csprite", sprite = name, how = how, count = g(o, "getContainerCount")}
      if cont then
        r.type = g(cont, "getType"); r.cap = g(cont, "getCapacity"); r.effcap = g(cont, "getEffectiveCapacity", bot); r.fridge = g(cont, "isFridge"); r.freezer = g(cont, "isFreezer")
        r.put = g(cont, "getPutSound"); r.take = g(cont, "getTakeSound"); r.open = g(cont, "getOpenSound"); r.close = g(cont, "getCloseSound")
        r.explored = g(cont, "isExplored"); r.items = g(cont, "getNumItems"); r.reduction = g(cont, "getWeightReduction"); r.powered = g(cont, "isPowered")
        r.stove = g(cont, "isStove"); r.micro = g(cont, "isMicrowave"); r.shop = g(cont, "isShop"); r.pos = g(cont, "getContainerPosition"); r.fpos = g(cont, "getFreezerPosition")
        r.onlycat = g(cont, "getOnlyAcceptCategory"); r.agefactor = g(cont, "getAgeFactor"); r.cooking = g(cont, "getCookingFactor"); r.customname = g(cont, "getCustomName")
        r.temp = g(cont, "getTemperature")
      end
      if r.count and type(r.count) == "number" and r.count > 1 then
        local c2 = o:getContainerByIndex(1)
        if c2 then r.type2 = g(c2, "getType"); r.cap2 = g(c2, "getCapacity"); r.freezer2 = g(c2, "isFreezer"); r.fridge2 = g(c2, "isFridge"); r.fpos2 = g(c2, "getFreezerPosition") end
      end
      emit(r)
    else
      emit({kind = "csprite", sprite = name, how = "none"})
    end
  end
  emit({kind = "csprite_end", n = n, made = made})
end
-- the loaded map: every object with a container within 60 squares of the bot, with the sprite name
do
  local seen, cnt = {}, 0
  for dx = -60, 60 do for dy = -60, 60 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s then
      local objs = s:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local c = o:getContainer()
        if c then
          cnt = cnt + 1
          if cnt <= 700 then
            emit({kind = "mapcont", x = s:getX(), y = s:getY(), sprite = tostring(o:getSprite() and o:getSprite():getName()), type = g(c, "getType"), cap = g(c, "getCapacity"), n = g(c, "getNumItems"),
                  explored = g(c, "isExplored"), count = g(o, "getContainerCount"), cls = tostring(o:getObjectName())})
          end
        end
      end
    end
  end end
  emit({kind = "mapcont_end", total = cnt})
end
