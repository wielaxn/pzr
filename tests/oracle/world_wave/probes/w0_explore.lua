-- w0: what the loaded world holds (objects by class), which global names and constructors exist, whether zombies/animals can be made.
-- run with: --sandbox Zombies=3
local ctx = ...
local cell = getCell()
local bot = ctx.player()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
ctx.emit({kind = "bot", x = px, y = py})
local names = {"IsoFireplace","IsoBarbecue","IsoStove","IsoTelevision","IsoRadio","IsoWaveSignal","IsoCombinationWasherDryer","IsoClothingDryer","IsoClothingWasher",
  "IsoGenerator","IsoLightSwitch","IsoCampfire","IsoFire","IsoFireManager","IsoMolotovCocktail","IsoTrap","IsoWorldInventoryObject","IsoThumpable","IsoDoor","IsoWindow",
  "SCampfireSystem","CCampfireSystem","SFarmingSystem","CFarmingSystem","SPlantGlobalObject","SRainBarrelSystem","ISCampfire","ISFireplace","SGlobalObjectSystem",
  "CGlobalObjectSystem","SGlobalObject","CampfireStuff","Campfire","SCampfireGlobalObject","ISBuildMenu","ISWorldObjectContextMenu","FireplaceUtils","ISBBQInfoWindow",
  "ISFireplaceInfoWindow","SRainBarrelGlobalObject","SPlantGlobalObject","SFarmingSystem","ISFarmingMenu","RainCollectorBarrel","IsoAnimal","AnimalDefinitions","addAnimal",
  "addZombiesInOutfit","createRandomVehicle","getWorld","getCore","isServer","isClient","getSpecificPlayer","getPlayer","triggerEvent","sendServerCommand","sendClientCommand","Events",
  "IsoBarricade","IsoCurtain","IsoWheelieBin","IsoCompost","IsoWaterBarrel","IsoMannequin","IsoJukebox","IsoRadio","IsoWoodStove","IsoFireplaceBase","ISCampingMenu","ISUpgradeFireplace"}
local present = {}
for _, n in ipairs(names) do
  local v = _G[n]
  present[#present + 1] = n .. "=" .. type(v)
end
ctx.emit({kind = "globals", v = table.concat(present, " ")})
-- scan the loaded world: objects by class name and by the property flags of their sprites
local counts, samples = {}, {}
local R = 56
local nsq = 0
for dx = -R, R do for dy = -R, R do
  local sq = cell:getGridSquare(px + dx, py + dy, 0)
  if sq then
    nsq = nsq + 1
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      local cn = "?"
      local ok, v = pcall(function() return o:getObjectName() end)
      if ok then cn = tostring(v) end
      local tn = "?"
      pcall(function() tn = tostring(o:getClass():getSimpleName()) end)
      local key = cn .. "/" .. tn
      counts[key] = (counts[key] or 0) + 1
      samples[key] = samples[key] or {}
      if #samples[key] < 4 then
        local sp = "?"
        pcall(function() sp = tostring(o:getSprite():getName()) end)
        table.insert(samples[key], (px + dx) .. "," .. (py + dy) .. ":" .. sp)
      end
    end
  end
end end
local keys = {}
for k in pairs(counts) do keys[#keys + 1] = k end
table.sort(keys)
ctx.emit({kind = "scan_summary", squares = nsq})
for _, k in ipairs(keys) do ctx.emit({kind = "cls", name = k, n = counts[k], samples = table.concat(samples[k], " ")}) end
-- zombies
local x0, y0 = px + 3, py + 3
for k, form in ipairs({{"", 50}, {"Generic01", 0}}) do
  local ok, zl = pcall(function() return addZombiesInOutfit(x0 + k, y0, 0, 2, form[1], form[2], false, false, false, false, false, false, 1.0) end)
  ctx.emit({kind = "zspawn", outfit = form[1], ok = ok, n = (ok and zl) and zl:size() or -1, err = ok and "" or tostring(zl)})
end

-- does a yield inside pcall work in the driver
do
  local t0 = ctx.ticks()
  local ok, err = pcall(function() ctx.tick(3) end)
  YIELD_OK = ok and (ctx.ticks() - t0 >= 3)
  ctx.emit({kind = "yield_in_pcall", ok = ok, err = ok and "" or tostring(err), ticks = ctx.ticks() - t0})
end

-- all global names of interest
do
  local keys = {}
  for k, v in pairs(_G) do
    if type(k) == "string" and (string.find(k, "^Iso") or string.find(k, "Animal") or string.find(k, "Trough") or string.find(k, "Hutch") or string.find(k, "Fire") or string.find(k, "Radio")
        or string.find(k, "Stove") or string.find(k, "Camp") or string.find(k, "Barbecue") or string.find(k, "Generator") or string.find(k, "Corpse") or string.find(k, "Dead")
        or string.find(k, "Body") or string.find(k, "Climate") or string.find(k, "Zombie") or string.find(k, "Population") or string.find(k, "Heli") or string.find(k, "Meta")
        or string.find(k, "Washer") or string.find(k, "Dryer") or string.find(k, "Television") or string.find(k, "Barrel") or string.find(k, "Rain") or string.find(k, "Plant")
        or string.find(k, "Farm") or string.find(k, "Crop") or string.find(k, "Vehicle") or string.find(k, "Door") or string.find(k, "Window")) then
      keys[#keys + 1] = k .. ":" .. type(v)
    end
  end
  table.sort(keys)
  for i = 1, #keys, 60 do
    local part = {}
    for j = i, math.min(#keys, i + 59) do part[#part + 1] = keys[j] end
    ctx.emit({kind = "globals_all", v = table.concat(part, " ")})
  end
end
-- methods of some live objects
do
  ctx.emit({kind = "m_sandbox", v = methods(getSandboxOptions())})
  ctx.emit({kind = "m_cell", v = methods(cell)})
  ctx.emit({kind = "m_climate", v = methods(getClimateManager())})
  ctx.emit({kind = "m_world", v = methods(getWorld())})
  ctx.emit({kind = "m_gametime", v = methods(getGameTime())})
end

-- animals: methods of the animal, its data, genome, genes, alleles, definition, breed; wild animals around; does the world hold any
do
  local function addan(kind, x, y)
    local d = AnimalDefinitions.getDef(kind)
    local br = d:getBreeds():get(0)
    return addAnimal(cell, x, y, 0, kind, br), d, br
  end
  local ok, err = pcall(function()
    local a, d, br = addan("ewe", px + 6, py + 6)
    ctx.tick(3)
    ctx.emit({kind = "m_animal", v = methods(a)})
    ctx.emit({kind = "m_adata", v = methods(a:getData())})
    ctx.emit({kind = "m_def", v = methods(d)})
    ctx.emit({kind = "m_breed", v = methods(br)})
    local gl = a:getFullGenomeList()
    local g = gl:get(0)
    ctx.emit({kind = "m_gene", v = methods(g)})
    ctx.emit({kind = "m_allele", v = methods(g:getAllele1())})
    local an = cell:getAnimals()
    ctx.emit({kind = "animals_in_cell", n = an:size()})
    local c = {}
    for i = 0, an:size() - 1 do local t = an:get(i):getAnimalType(); c[t] = (c[t] or 0) + 1 end
    local parts = {}
    for k, v in pairs(c) do parts[#parts + 1] = k .. "=" .. v end
    ctx.emit({kind = "animal_census", v = table.concat(parts, " ")})
    pcall(function() a:setHealth(0) end)
    ctx.tick(2)
    local dead = nil
    pcall(function() dead = IsoDeadBody.new(a, false) end)
    ctx.emit({kind = "deadbody_new_animal", made = dead ~= nil, v = dead and methods(dead) or ""})
    if dead then
      pcall(function() dead:getSquare() end)
      local sq
      pcall(function() sq = dead:getCurrentSquare() or dead:getSquare() end)
      ctx.emit({kind = "deadbody_info", sq = sq and (sq:getX() .. "," .. sq:getY()) or "nil", str = tostring(dead)})
    end
  end)
  ctx.emit({kind = "animal_explore", ok = ok, err = ok and "" or tostring(err)})
end
