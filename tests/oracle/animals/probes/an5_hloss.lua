-- an5: one hour of health loss at thirst 0.9, for the 15 domestic kinds, with each animal's derived numbers and genome; repeated for 4 animals of a kind.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local kinds = {"hen", "cockerel", "chick", "cow", "bull", "cowcalf", "ewe", "ram", "lamb", "sow", "boar", "piglet", "turkeyhen", "gobblers", "turkeypoult"}
local list = {}
local n = 0
for rep = 1, 4 do
  for _, k in ipairs(kinds) do
    n = n + 1
    local a = A.add(cell, k, bx + 1 + (n % 10) * 3, by + 3 + math.floor(n / 10) * 3)
    list[#list + 1] = {k = k, a = a}
  end
end
ctx.tick(5)
for i, e in ipairs(list) do local t = A.derived(e.a) t.tag = "derived" t.kind2 = e.k t.idx = i ctx.emit(t) end
local function S(a, stat, v) a:getStats():set(stat, v) end
for _, mode in ipairs({"thirst", "hunger"}) do
  for _, e in ipairs(list) do
    S(e.a, CharacterStat.HUNGER, mode == "hunger" and 0.9 or 0)
    S(e.a, CharacterStat.THIRST, mode == "thirst" and 0.9 or 0)
    e.a:setHealth(1.0)
    e.before = A.read(e.a)
  end
  A.hours(ctx, 1, 1)
  local t = {tag = "hl", mode = mode, rows = {}}
  for i, e in ipairs(list) do local r = A.read(e.a) r.before = e.before r.kind = e.k t.rows[i] = r end
  ctx.emit(t)
end
ctx.emit({tag = "done"})
