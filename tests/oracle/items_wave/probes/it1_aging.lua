-- it1: when does a food in a world container catch up with the clock? (sim.items.decay.catchup.001)
-- Clean jumps of the world age (setWorldAge), items watched one update at a time; only changes are written.
local found = findContainers({counter=true, fridge=true, freezer=true, bin=true, dresser=true})
local names = {}
for t in pairs(found) do names[#names + 1] = t end
table.sort(names)
ctx.emit({kind="found", types=names, age=gt:getWorldAgeHours()})
local foods = {"Base.Apple", "Base.Bread", "Base.Cheese", "Base.Steak"}
local tracked = {}   -- {label, item}
for _, t in ipairs(names) do
  for _, fn in ipairs(foods) do
    local it = instanceItem(fn)
    found[t].cont:AddItem(it)
    tracked[#tracked + 1] = {label=t .. ":" .. fn, item=it, last=it:getAge()}
  end
end
local fsq = freeSquare(true) or cell:getGridSquare(px, py, 0)
for _, fn in ipairs(foods) do
  local it = instanceItem(fn)
  fsq:AddWorldInventoryItem(it, 0.5, 0.5, 0)
  tracked[#tracked + 1] = {label="floor:" .. fn, item=it, last=it:getAge()}
end
local function watch(phase, n)
  for k = 1, n do
    ctx.tick(1)
    for _, tr in ipairs(tracked) do
      local a = tr.item:getAge()
      if a ~= tr.last then
        ctx.emit({kind="chg", phase=phase, label=tr.label, k=k, from=tr.last, to=a, wa=gt:getWorldAgeHours()})
        tr.last = a
      end
    end
  end
  local row = {}
  for _, tr in ipairs(tracked) do row[tr.label] = tr.item:getAge() end
  ctx.emit({kind="ages", phase=phase, ages=row, wa=gt:getWorldAgeHours()})
end
ctx.emit({kind="clock", wa=gt:getWorldAgeHours()})
watch("t0", 100)
for i, h in ipairs({6, 6, 24, 24, 1, 1, 1}) do
  local wa = jumpHours(h)
  ctx.emit({kind="jump", i=i, hours=h, wa=wa})
  watch("j" .. i .. "_" .. h .. "h", 300)
end
-- natural passing of time, no jump
watch("natural", 1000)
