-- j0: declared signatures (reflection helpers, need the server started with -Ddebug=true) of the injury-related calls of a character, its body and a part
local function sigs(label, obj, words)
  if getNumClassFunctions == nil then ctx.emit({kind = "sigs", label = label, n = -1}) return end
  local n = getNumClassFunctions(obj)
  local out = {}
  for i = 0, (n or 0) - 1 do
    local f = getClassFunction(obj, i)
    local s = tostring(f)
    local name = string.match(s, "([%w_]+)%(") or s
    for _, w in ipairs(words) do
      if string.find(string.lower(name), string.lower(w), 1, true) then out[#out + 1] = (string.gsub(s, "zombie%.[%w%.]*%.", "")) break end
    end
  end
  ctx.emit({kind = "sigs", label = label, n = n, sigs = table.concat(out, "\n")})
end
local p = newp()
sigs("player", p, {"fall", "vehicle", "hit", "damage", "infection", "landing", "bump", "stomp"})
sigs("body", p:getBodyDamage(), {"addrandom", "damagefrom", "adddamage", "reduce", "pill", "infect", "stiff", "wound"})
sigs("part", p:getBodyDamage():getBodyPart(BodyPartType.Hand_L), {"infect", "wound", "damage", "bandage", "alcohol", "factor", "bleed", "fracture"})
