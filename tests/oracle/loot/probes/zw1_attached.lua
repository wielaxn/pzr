-- zw1: weapons attached to zombies when they are made (rate, kinds, day gate), by script spawn. Needs --sandbox Zombies=3 (with Zombies=6 no zombie is made).
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
local sq = freeSquare(true)
local function batch(tag, nbatch, per)
  local total, with, rows = 0, 0, {}
  for b = 1, nbatch do
    local ok, zl = pcall(function() return addZombiesInOutfit(sq:getX() + 0.5, sq:getY() + 0.5, 0, per, "", 50, false, false, false, false, false, false, 1.0) end)
    if ok and zl then
      for i = 0, zl:size() - 1 do
        local z = zl:get(i)
        total = total + 1
        local ai = rd(function() return z:getAttachedItems() end)
        local n = ai and ai:size() or 0
        local items = {}
        for k = 0, n - 1 do
          local a = ai:get(k)
          items[#items + 1] = {t=rd(function() return a:getItem():getFullType() end), loc=rd(function() return a:getLocation() end)}
        end
        if n > 0 then with = with + 1 end
        rows[#rows + 1] = {outfit=rd(function() return z:getOutfitName() end), n=n, items=items}
      end
      for i = zl:size() - 1, 0, -1 do local z = zl:get(i); pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end
    else
      ctx.emit({kind="zw1_err", tag=tag, b=b, err=tostring(zl)})
      break
    end
  end
  ctx.emit({kind="zw1_batch", tag=tag, total=total, with=with, wa=gt:getWorldAgeHours(), days=gt:getWorldAgeHours() / 24, rows=rows})
end
ctx.emit({kind="zw1_sq", ok=sq ~= nil, chance=rd(function() return so:getOptionByName("ZombieLore.ChanceOfAttachedWeapon"):getValue() end)})
batch("day0", 20, 25)
setWorldAge(24 * 40 + 3); batch("day40", 12, 25)
setWorldAge(24 * 100 + 3); batch("day100", 12, 25)
so:getOptionByName("ZombieLore.ChanceOfAttachedWeapon"):setValue(50)
batch("chance50_day100", 6, 25)
ctx.emit({kind="zw1_done"})
