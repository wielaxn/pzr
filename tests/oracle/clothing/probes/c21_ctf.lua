-- c21: the chance-to-fall value of a head item against how well it protects: the hockey helmet with the value set by hand, and with other defenses
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
local function kinds(bp)
  local k = ""
  if bp:bitten() then k = k .. "B" end
  if bp:scratched() then k = k .. "S" end
  if bp:isCut() then k = k .. "C" end
  return k
end
local function run(tag, full, ctf, bite, scr, part, N)
  local h = {}
  for n = 1, N do
    bd:RestoreToFullHealth(); p:clearWornItems()
    local it = wear(p, full)
    if ctf then it:setChanceToFall(ctf) end
    if bite then it:setBiteDefense(bite); it:setScratchDefense(scr) end
    local c0 = it:getCondition()
    bd:AddRandomDamageFromZombie(z, "", part)
    local k = kinds(bd:getBodyPart(BodyPartType.FromIndex(part)))
    if k == "" then k = "none" end
    local e = h[k] or {n = 0, c = 0}
    e.n = e.n + 1
    if it:getCondition() < c0 then e.c = e.c + 1 end
    h[k] = e
  end
  local out = {}
  for k, e in pairs(h) do out[#out + 1] = k .. ":" .. e.n .. "/" .. e.c end
  ctx.emit({kind = "ctf", tag = tag, full = full, ctf = ctf or -1, bite = bite or -1, scr = scr or -1, part = part, res = table.concat(out, " ")})
end
local H = "Base.Hat_HockeyHelmet"
for _, c in ipairs({0, 1, 2, 3, 5, 7, 10, 15, 20, 30, 40, 50, 60, 80, 100}) do run("helmet", H, c, nil, nil, 8, 4000) end
for _, c in ipairs({0, 5, 20, 50}) do
  run("helmet 100/100", H, c, 100, 100, 8, 3000)
  run("helmet 40/60", H, c, 40, 60, 8, 3000)
end
-- other items with the value set: a jacket on the torso, boots on the foot
for _, c in ipairs({0, 5, 20}) do
  run("padded jacket torso", "Base.Jacket_Leather", c, nil, nil, 6, 3000)
  run("hide boots foot", "Base.Shoes_HideBoots", c, nil, nil, 15, 3000)
end
-- items whose own value is set in the data: how many clothing items have a non-zero value and their parts (listing)
local all = getScriptManager():getAllItems()
local n, t = 0, {}
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" then
    local ok, it = pcall(function() return instanceItem(sc:getFullName()) end)
    if ok and it and it:getChanceToFall() > 0 then n = n + 1; t[#t + 1] = sc:getFullName():sub(6) .. "=" .. it:getChanceToFall() .. "/" .. list_names(it:getCoveredParts()):sub(1, 30) end
  end
end
ctx.emit({kind = "ctflist", n = n, items = table.concat(t, " ")})
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c21", err = tostring(_err)}) end
