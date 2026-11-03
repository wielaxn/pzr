-- Explore probe: asset states of broken clothing files, GetATexture, hair applied to a visual.
local emit = ...
local function try(label, f)
  local ok, r = pcall(f)
  emit(label .. " :: " .. (ok and tostring(r) or ("ERR " .. tostring(r))))
end
for _, n in ipairs({ "ZzApp.ZzItA", "ZzApp.ZzMalformed", "ZzApp.ZzP_BadRoot", "ZzApp.ZzNoFileItem", "ZzApp.ZzP_Empty0", "ZzApp.ZzP_Min" }) do
  try("state " .. n, function()
    local c = getScriptManager():getItem(n):getClothingItemAsset()
    return "state=" .. tostring(c:getState()) .. " ready=" .. tostring(c:isReady()) .. " failure=" .. tostring(c:isFailure()) .. " empty=" .. tostring(c:isEmpty()) .. " path=" .. tostring(c:getPath())
  end)
end
local c = getScriptManager():getItem("ZzApp.ZzTexI"):getClothingItemAsset()
local h = {}
for i = 1, 4000 do local t = c:GetATexture(); h[tostring(t)] = (h[tostring(t)] or 0) + 1 end
local k = {}
for key, v in pairs(h) do k[#k+1] = key .. "=" .. v end
table.sort(k)
emit("GetATexture ZzTexI :: " .. table.concat(k, " "))
local c2 = getScriptManager():getItem("ZzApp.ZzItA"):getClothingItemAsset()
emit("GetATexture ZzItA (no choices) :: " .. tostring(c2:GetATexture()))
for _, female in ipairs({ true, false }) do
  local d = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, female)
  local hv = d:getHumanVisual()
  local before = tostring(hv:getHairModel()) .. "/" .. tostring(hv:getBeardModel())
  hv:dressInNamedOutfit("ZzO_Probs", ItemVisuals.new())
  local afterDress = tostring(hv:getHairModel()) .. "/" .. tostring(hv:getBeardModel())
  local o = hv:getOutfit()
  try("outfit object female=" .. tostring(female), function() return tostring(o) end)
  hv:synchWithOutfit(o)
  emit("synch female=" .. tostring(female) .. " before=" .. before .. " afterDress=" .. afterDress .. " hair=" .. tostring(hv:getHairModel()) .. " beard=" .. tostring(hv:getBeardModel())
    .. " hairColor=" .. tostring(hv:getHairColor()) .. " beardColor=" .. tostring(hv:getBeardColor()))
end
-- an outfit is picked per dressing: the same visual dressed twice gets a new random draw
local d = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, false)
local hv = d:getHumanVisual()
local seen = {}
for i = 1, 200 do hv:dressInNamedOutfit("ZzO_Probs", ItemVisuals.new()); hv:synchWithOutfit(hv:getOutfit()); seen[tostring(hv:getHairModel())] = true end
local n = 0
for _ in pairs(seen) do n = n + 1 end
emit("distinct hair over 200 dressings :: " .. n)
emit("done")
