-- lc2: the looted chance and the diminished-loot percentage for squares of every zone signature, against the rural factor.
local opts = getSandboxOptions()
local function setopt(n, v) opts:getOptionByName(n):setValue(v) end
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
local function zoneSig(x, y)
  local sig = {}
  pcall(function()
    local zs = getZones(x, y, 0)
    for i = 0, zs:size() - 1 do
      local z = zs:get(i)
      local ty, nm = "?", "?"
      pcall(function() ty = tostring(z:getType()) end); pcall(function() nm = tostring(z:getName()) end)
      sig[#sig + 1] = ty .. ":" .. nm
    end
  end)
  table.sort(sig)
  return table.concat(sig, "|")
end
local sigs, picks = {}, {}
local function consider(sq, label)
  local sig = zoneSig(sq:getX(), sq:getY()) .. "|room=" .. (sq:getRoom() and "y" or "n") .. "|out=" .. tostring(sq:isOutside())
  local region = tostring(ItemPicker.getSquareRegion(sq))
  local key = sig .. "|" .. region
  if not sigs[key] then sigs[key] = true; picks[#picks + 1] = {sq=sq, sig=sig, region=region, label=label} end
end
for x = px - 45, px + 45, 3 do for y = py - 45, py + 45, 3 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq then consider(sq, "real") end
end end
for x = 3500, 14500, 250 do for y = 2500, 12900, 250 do
  if #picks < 140 then
    local ok, sq = pcall(function() return cell:getOrCreateGridSquare(x, y, 0) end)
    if ok and sq then consider(sq, "fake") end
  end
end end
local wa0 = gt:getWorldAgeHours()
setopt("MaximumLooted", 25); setopt("DaysUntilMaximumLooted", 90); setopt("MaximumDiminishedLoot", 20); setopt("DaysUntilMaximumDiminishedLoot", 3650)
setWorldAge(45 * 24 + 3)
local rows = {}
for _, pk in ipairs(picks) do
  local row = {sig=pk.sig, region=pk.region, label=pk.label, x=pk.sq:getX(), y=pk.sq:getY(), by={}}
  for _, rural in ipairs({0, 0.5, 1, 2}) do
    setopt("RuralLooted", rural)
    row.by[tostring(rural)] = {rd(function() return opts:getCurrentLootedChance(pk.sq) end), rd(function() return opts:getCurrentDiminishedLootPercentage(pk.sq) end)}
  end
  rows[#rows + 1] = row
end
setopt("RuralLooted", 0.5)
setWorldAge(wa0)
ctx.emit({kind="lc2", n=#rows, rows=rows})
ctx.emit({kind="lc2_done"})
