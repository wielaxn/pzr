-- lt10: what the list key `fillRand` (0 or 1 in the stock's gun and tool cache lists) does to a fill: items per fill of one list with it absent, 0, 1, 2 and 5.
-- Our own harness code; joined after items_wave/probes/lib.lua.
local D = Distributions[1]
D.all = D.all or {}
setWorldAge(3)
local sq = freeSquare(true)
local values = {"absent", 0, 1, 2, 5}
for i, v in ipairs(values) do
  local dist = {rolls = 3, items = {"Base.Pen", 30, "Base.Pencil", 30, "Base.Eraser", 30, "Base.Ruler", 30, "Base.Crayons", 30}, junk = {rolls = 1, items = {}}}
  if v ~= "absent" then dist.fillRand = v end
  D.all["pzrf_" .. i] = dist
end
ItemPicker.Parse()
for i, v in ipairs(values) do
  local c = ItemContainer.new("pzrf_" .. i, sq, nil)
  c:setSourceGrid(sq)
  c:setCapacity(100)
  local counts, total = {}, 0
  for k = 1, 300 do
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local n = c:getItems():size()
    counts[tostring(n)] = (counts[tostring(n)] or 0) + 1
    total = total + n
  end
  ctx.emit({kind = "lt10", fillrand = tostring(v), fills = 300, total = total, counts = counts})
end
ctx.emit({kind = "lt10_done"})
