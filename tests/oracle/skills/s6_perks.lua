-- s6: what each perk level changes on a script-made player (library: s3_lib.lua, joined first): the level is set directly (3, 6, 10)
local ctx = ...
local newp, full_snapshot, UPDATES = BAT.newp, BAT.full_snapshot, BAT.UPDATES
for i = 0, PerkFactory.PerkList:size() - 1 do
  local perk = PerkFactory.PerkList:get(i):getType()
  for _, level in ipairs({ 3, 6, 10 }) do
    local p = newp()
    p:setPerkLevelDebug(perk, level)
    local snap = full_snapshot(p, UPDATES)
    ctx.emit({kind = "perk", perk = tostring(perk), level = level, diffs = BAT.diff(snap)})
  end
end
ctx.emit({kind = "end"})
