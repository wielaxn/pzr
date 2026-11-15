-- context: menu
-- The character creation screen of the stock client (task WEAR-LIVE, step 7): what its customization controls hold and do, and its pictures. The flow is the
-- one of tests/oracle/ui/live_game_driver.lua: the solo screen, then NEXT on each creation screen up to the main one.
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err:" .. S(v):sub(1, 80) end
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
local function press(screen)
  if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
for _ = 1, 40 do
  P.wait(20)
  local main = MainScreen.instance
  if main.charCreationMain and main.charCreationMain:getIsVisible() then break end
  if not press(WorldSelect and WorldSelect.instance) then
    if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" })
    elseif not press(MapSpawnSelect and MapSpawnSelect.instance) then
      if not press(main.charCreationProfession) then press(main.charCreationMain) end
    end
  end
end
P.wait(60)
local s = MainScreen.instance.charCreationMain
local d = MainScreen.instance.desc
P.emit("screen", {visible = S(s:getIsVisible()), female = S(d:isFemale()), forename = S(d:getForename()), surname = S(d:getSurname()), hair = try(function() return d:getHumanVisual():getHairModel() end),
  beard = try(function() return d:getHumanVisual():getBeardModel() end), voice = try(function() return d:getVoicePrefix() .. "/" .. d:getVoiceType() .. "/" .. d:getVoicePitch() end)})
P.shot("create_main")

-- the style lists
local function listNames(l)
  local out = {}
  if l == nil then return "nil" end
  for i = 0, l:size() - 1 do out[#out + 1] = S(l:get(i)) end
  return l:size() .. ":" .. table.concat(out, ",", 1, math.min(#out, 8))
end
P.emit("styles", {male = try(function() return listNames(getAllHairStyles(false)) end), female = try(function() return listNames(getAllHairStyles(true)) end),
  beard = try(function() return listNames(getAllBeardStyles()) end), firstClass = try(function() local l = getAllHairStyles(false) return l:get(0):getName() end)})

-- the combos
local function combo(name, c)
  if not c then P.emit("combo", {name = name, present = "no"}) return end
  local opts = {}
  for i, o in ipairs(c.options or {}) do opts[#opts + 1] = S(o.text) end
  P.emit("combo", {name = name, count = #opts, selected = S(c.selected), options = table.concat(opts, "|", 1, math.min(#opts, 10))})
end
combo("gender", s.genderCombo) combo("hair", s.hairTypeCombo) combo("beard", s.beardTypeCombo) combo("voice", s.voiceTypeCombo)

-- change gender and hair, take pictures
local function choose(c, index)
  c.selected = index
  if c.onChange then c.onChange(c.target, c) end
end
choose(s.genderCombo, 2)
P.wait(30)
P.emit("after_gender", {female = S(d:isFemale()), hair = try(function() return d:getHumanVisual():getHairModel() end)})
P.shot("create_female")
choose(s.hairTypeCombo, 3)
P.wait(30)
P.emit("after_hair", {hair = try(function() return d:getHumanVisual():getHairModel() end)})
P.shot("create_hair3")
choose(s.genderCombo, 1)
P.wait(30)
P.emit("after_male", {female = S(d:isFemale()), hair = try(function() return d:getHumanVisual():getHairModel() end)})
P.shot("create_male")
local av = s.avatarPanel
P.emit("avatar", {direction = try(function() return av.avatarPanel:getDirection() end), anim = try(function() return av.animCombo.selected end)})
P.done()
