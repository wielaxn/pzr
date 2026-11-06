-- c14: insulation and wind resistance on the thermal nodes after one update: holes, patches, dirt, blood, condition, wetness, layers
local _ok, _err = pcall(function()
local p = newp(3, 0, INN[3])
local tr = p:getBodyDamage():getThermoregulator()
local function nodes()
  set_m(4.5); p:update()
  local ins, win, wet = {}, {}, {}
  for i = 0, tr:getNodeSize() - 1 do
    local n = tr:getNode(i)
    ins[#ins + 1] = string.format("%.5g", n:getInsulation()); win[#win + 1] = string.format("%.5g", n:getWindresist()); wet[#wet + 1] = string.format("%.4g", n:getClothingWetness())
  end
  return table.concat(ins, ","), table.concat(win, ","), table.concat(wet, ",")
end
local function emit(tag, full)
  local a, b, c = nodes()
  ctx.emit({kind = "thermal", tag = tag, full = full, ins = a, wind = b, wet = c})
end
local function fresh(f) p:clearWornItems() return wear(p, f) end
emit("naked", "")
for _, f in ipairs({"Base.Jacket_Padded", "Base.Tshirt_Sport", "Base.Trousers_Denim", "Base.Hat_WinterHat", "Base.Gloves_LeatherGlovesBrown", "Base.Shoes_Black"}) do
  local it = fresh(f)
  emit("plain", f)
  p:addHole(BloodBodyPartType.Torso_Upper); emit("hole Torso_Upper", f)
  it = fresh(f); p:addBlood(BloodBodyPartType.Torso_Upper, false, true, true); p:addDirt(BloodBodyPartType.Torso_Upper, nil, true); emit("blood and dirt", f)
  it = fresh(f); it:setDirtiness(100); emit("dirtiness 100", f)
  it = fresh(f); it:getVisual():setBlood(BloodBodyPartType.Torso_Upper, 1.0); it:getVisual():setDirt(BloodBodyPartType.Torso_Upper, 1.0); emit("visual blood 1 dirt 1", f)
  it = fresh(f); it:setCondition(math.floor(it:getConditionMax() / 2)); emit("half condition", f)
  it = fresh(f); it:setWetness(50); emit("wet 50", f)
end
-- layers: tshirt under jacket
p:clearWornItems(); wear(p, "Base.Tshirt_Sport"); wear(p, "Base.Jacket_Padded"); emit("layers", "tshirt+padded")
p:clearWornItems(); wear(p, "Base.Tshirt_Sport"); wear(p, "Base.Jacket_Padded"); wear(p, "Base.Trousers_Denim"); wear(p, "Base.Shoes_Black"); wear(p, "Base.Hat_WinterHat"); emit("outfit", "five")
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c14", err = tostring(_err)}) end
