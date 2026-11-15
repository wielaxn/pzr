-- lt9: does the item a spawn brings along (an item whose script names a companion) count against the container's capacity?
-- A list of one certain item whose companion weighs as much as it does, in a stand-in container of capacity 2 (the item itself fits exactly) and of 200 (control).
-- Our own harness code; joined after items_wave/probes/lib.lua.
local D = Distributions[1]
D.all = D.all or {}
setWorldAge(3)
local sq = freeSquare(true)
local cases = {
  {name = "Base.ShinKneeGuard_L_Baseball", weight = 2.0},
  {name = "Base.Kneepad_Right_Leather", weight = 0.5},
}
for i, case in ipairs(cases) do
  D.all["pzrc_" .. i] = {rolls = 1, items = {case.name, 100000}, junk = {rolls = 1, items = {}}}
end
ItemPicker.Parse()
for i, case in ipairs(cases) do
  for _, cap in ipairs({200, 2, 1, 0}) do
    local c = ItemContainer.new("pzrc_" .. i, sq, nil)
    c:setSourceGrid(sq)
    c:setCapacity(cap)
    local tally = {}
    for k = 1, 50 do
      c:removeAllItems()
      ItemPicker.fillContainer(c, bot)
      local items = c:getItems()
      for j = 0, items:size() - 1 do
        local t = items:get(j):getFullType()
        tally[t] = (tally[t] or 0) + 1
      end
    end
    ctx.emit({kind="lt9", case=case.name, weight=case.weight, cap=cap, fills=50, tally=tally, capread=c:getCapacity()})
  end
end
ctx.emit({kind="lt9_done"})
