-- lt8: what a fill of a firearm leaves in the container: the gun's own loaded rounds and everything that comes with it (spare magazines, loose rounds, boxes),
-- per fill, for every ranged weapon, by list flags (plain, gunstore, noammo). Our own harness code; joined after items_wave/probes/lib.lua.
local D = Distributions[1]
D.all = D.all or {}
local N = 100
local sm = getScriptManager()
local all = sm:getAllItems()
local guns = {}
for i = 0, all:size() - 1 do
  local nm = all:get(i):getFullName()
  local ok, it = pcall(instanceItem, nm)
  if ok and it and tostring(it:getClass()) == "class zombie.inventory.types.HandWeapon" and it:isRanged() then guns[#guns + 1] = nm end
end
local FLAGSETS = {
  {key="plain", flags={}},
  {key="gunstore", flags={gunStorage=true}},
  {key="noammo", flags={dontSpawnAmmo=true}},
}
setWorldAge(3)
local sq = freeSquare(true)
ctx.emit({kind="lt8_sq", ok=sq ~= nil, guns=#guns})
for _, fs in ipairs(FLAGSETS) do
  for i, nm in ipairs(guns) do
    local dist = {rolls=1, items={nm, 100000}, junk={rolls=1, items={}}}
    for k, v in pairs(fs.flags) do dist[k] = v end
    D.all["pzrg_" .. fs.key .. "_" .. i] = dist
  end
end
ItemPicker.Parse()
for _, fs in ipairs(FLAGSETS) do
  for i, nm in ipairs(guns) do
    local c = ItemContainer.new("pzrg_" .. fs.key .. "_" .. i, sq, nil)
    c:setSourceGrid(sq)
    c:setCapacity(200)
    local fills = {}
    for k = 1, N do
      c:removeAllItems()
      ItemPicker.fillContainer(c, bot)
      local items = c:getItems()
      local row = {}
      for j = 0, items:size() - 1 do
        local it = items:get(j)
        local t = it:getFullType()
        if t == nm then
          row.gun = {ammo=it:getCurrentAmmoCount(), max=it:getMaxAmmo(), chambered=it:isRoundChambered(), clip=it:isContainsClip(), cond=it:getCondition()}
        else
          local e = row[t] or {n=0, ammo={}}
          e.n = e.n + 1
          local ok, a = pcall(function() return it:getCurrentAmmoCount() end)
          if ok then e.ammo[#e.ammo + 1] = a end
          row[t] = e
        end
      end
      fills[#fills + 1] = row
    end
    ctx.emit({kind="lt8", fs=fs.key, gun=nm, mag=(function() local ok, m = pcall(function() return instanceItem(nm):getMagazineType() end) return ok and m or nil end)(),
      ammotype=(function() local ok, m = pcall(function() return instanceItem(nm):getAmmoType() end) return ok and m or nil end)(), fills=fills})
  end
end
ctx.emit({kind="lt8_done"})
