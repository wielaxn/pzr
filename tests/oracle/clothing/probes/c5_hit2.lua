-- c5: the hit calls: arities of the zombie-damage call, repeated testDefense with side effects on the jacket
local p = newp(3)
local jk = wear(p, "Base.Jacket_Padded")
local bd = p:getBodyDamage()
local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
local function inj()
  local t = {}
  for i = 0, 16 do
    local bp = bd:getBodyPart(BodyPartType.FromIndex(i))
    local s = (bp:bitten() and "B" or "") .. (bp:scratched() and "S" or "") .. (bp:isCut() and "C" or "") .. (bp:isDeepWounded() and "D" or "")
    if s ~= "" then t[#t + 1] = i .. ":" .. s end
  end
  return table.concat(t, " ")
end
for _, a in ipairs({{"s"}, {"s", true}, {"s", 1}, {"s", false}, {z, "s"}, {z, "s", true}, {z, "", true}, {z, "", 1}, {z, 1, 1}, {z, false, false}}) do
  local lab = ""
  for _, x in ipairs(a) do lab = lab .. tostring(x) .. "," end
  try("ARDFZ(" .. lab .. ")", function()
    bd:RestoreToFullHealth()
    local args = {}
    for i, x in ipairs(a) do args[i] = (x == "s") and z or x end
    local r = bd:AddRandomDamageFromZombie(unpack(args))
    return tostring(r) .. " inj=" .. inj() .. " cond=" .. jk:getCondition() .. " holes=" .. jk:getHolesNumber()
  end)
end
-- testDefense frequency
local trues, N = 0, 400
for i = 1, N do
  local ok, v = pcall(function() return p:testDefense(z) end)
  if ok and v == true then trues = trues + 1 end
end
ctx.emit({kind = "td", N = N, trues = trues, cond = jk:getCondition(), holes = jk:getHolesNumber(), inj = inj()})
