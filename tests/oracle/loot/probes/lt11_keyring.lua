-- lt11: what a container item that names an accept function holds when a fill spawns it (key rings, wallets, photo albums, ammo straps, the shoulder holster; a
-- schoolbag as the control). One synthetic certain-item list per container item in the generic table, a stand-in container on a free outdoor square; the contents of
-- the spawned item are tallied over 400 fills. Our own harness code.
local D = Distributions[1]
D.all = D.all or {}
local N = 400
local HOLDERS = {"Base.KeyRing", "Base.KeyRing_Large", "Base.Wallet", "Base.PhotoAlbum", "Base.AmmoStrap_Bullets", "Base.AmmoStrap_Shells", "Base.HolsterShoulder", "Base.Bag_Schoolbag"}
local sq = freeSquare(true)
for i, full in ipairs(HOLDERS) do D.all["pzrk_" .. i] = {rolls=1, items={full, 100000}, junk={rolls=1, items={}}} end
ItemPicker.Parse()
for i, full in ipairs(HOLDERS) do
  local c = ItemContainer.new("pzrk_" .. i, sq, nil)
  c:setSourceGrid(sq)
  c:setCapacity(200)
  local tally, sizes, made, cap = {}, {}, 0, nil
  for k = 1, N do
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local bag = c:getItems():size() > 0 and c:getItems():get(0) or nil
    if bag and bag:IsInventoryContainer() then
      made = made + 1
      local inner = bag:getInventory()
      cap = inner:getCapacity()
      sizes[#sizes + 1] = inner:getItems():size()
      for j = 0, inner:getItems():size() - 1 do local ft = inner:getItems():get(j):getFullType() tally[ft] = (tally[ft] or 0) + 1 end
    end
  end
  ctx.emit({kind="lt11", t=full, bags=made, tally=tally, sizes=sizes, cap=cap})
end
ctx.emit({kind="lt11_done"})
