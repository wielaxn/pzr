-- shared helpers of the injury probes (first file of every session; the others are joined after it)
local ctx = ...
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local CUR_M = nil
local function setm(m) CUR_M = m; gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function opt(name, v) so:getOptionByName(name):setValue(v) end
local function optget(name) return so:getOptionByName(name):getValue() end
-- a fresh scenario player next to the bot (empty inventory, no traits)
local function newp(traits)
  local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
  if traits then for _, t in ipairs(traits) do p:getCharacterTraits():add(CharacterTrait[t]) end end
  return p
end
local PARTS = {"Hand_L","Hand_R","ForeArm_L","ForeArm_R","UpperArm_L","UpperArm_R","Torso_Upper","Torso_Lower","Head","Neck","Groin","UpperLeg_L","UpperLeg_R","LowerLeg_L","LowerLeg_R","Foot_L","Foot_R"}
local FIELDS = {"getHealth","getPain","getAdditionalPain","getScratchTime","getCutTime","getBleedingTime","getDeepWoundTime","getBiteTime","getBurnTime","getFractureTime","getStitchTime","getWoundInfectionLevel","getBandageLife","getSplintFactor","getAlcoholLevel","getStiffness","getWetness"}
local FLAGS = {"scratched","bitten","bleeding","deepWounded","bandaged","stitched","haveBullet","haveGlass","isCut","isBurnt","isInfectedWound","isSplint","IsInfected","isBandageDirty","IsBleedingStemmed","IsCauterized","IsFakeInfected"}
-- one part's numbers and flags as a table
local function snap(part)
  local t = {}
  for _, f in ipairs(FIELDS) do local ok, v = pcall(function() return part[f](part) end) if ok then t[f:gsub("^get","")] = v end end
  for _, f in ipairs(FLAGS) do local ok, v = pcall(function() return part[f](part) end) if ok then t[f:gsub("^is",""):gsub("^Is","")] = v end end
  return t
end
local function bodynums(bd)
  return {health = bd:getHealth(), overall = bd:getOverallBodyHealth(), infected = bd:IsInfected(), infTime = bd:getInfectionTime(), infMort = bd:getInfectionMortalityDuration(), nbleed = bd:getNumPartsBleeding(), nbitten = bd:getNumPartsBitten(), nscr = bd:getNumPartsScratched(), wound = bd:getGeneralWoundInfectionLevel()}
end
local function stat(p, name) return p:getStats():get(CharacterStat[name]) end
local function moodle(p, name) return p:getMoodles():getMoodleLevel(MoodleType[name]) end
-- let the server run one update when the script has held it for 250 ms (never call inside pcall)
local last_breath = ctx.ms()
local function breathe() if ctx.ms() - last_breath > 250 then ctx.tick(1); if CUR_M then setm(CUR_M) end; last_breath = ctx.ms() end end
ctx.emit({kind = "lib", bot = math.floor(bot:getX()) .. "," .. math.floor(bot:getY())})
