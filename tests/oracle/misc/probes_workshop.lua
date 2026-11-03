-- Experiment M5: the allowed workshop tags list and the workshop.txt reader (SteamWorkshopItem).
local emit = ...
local function try(f, ...)
  local ok, v = pcall(f, ...)
  if ok then return v end
  return "ERR:" .. tostring(v)
end
local tags = try(function() return SteamWorkshopItem.getAllowedTags() end)
if type(tags) == "string" then emit("TAGS " .. tags) else
  local t = {}
  for i = 0, tags:size() - 1 do t[#t + 1] = tags:get(i) end
  emit("TAGS " .. #t .. " " .. table.concat(t, "|"))
end
local dir = getModInfoByID("pzr_oracle"):getDir():gsub("/mods/pzr_oracle$", "") .. "/Lua"
local function case(name, text)
  local w = getFileWriter("workshop.txt", true, false)
  w:write(text)
  w:close()
  local it = try(function() return SteamWorkshopItem.new(dir) end)
  if type(it) == "string" then emit(name .. " NEW " .. it) return end
  local r = try(function() return it:readWorkshopTxt() end)
  local tg = it:getTags()
  local t = {}
  for i = 0, tg:size() - 1 do t[#t + 1] = "[" .. tg:get(i) .. "]" end
  emit(name .. " read=" .. tostring(r) .. " id=[" .. tostring(it:getID()) .. "] title=[" .. tostring(it:getTitle()) .. "] desc=[" ..
    tostring(it:getDescription()):gsub("\n", "\\n") .. "] vis=[" .. tostring(it:getVisibility()) .. "] tags=" .. table.concat(t, ","))
end
case("A", "version=1\nid=12345\ntitle=My = Title\ndescription=line one\ndescription=\ndescription=line three\ntags=Map;Misc;;Weapons\nvisibility=private\n")
case("B", "  id=99999999999999999999999\n# comment\n// other\nID=5\ntitle=First\ntitle=Second\ntags=a;b\ntags=c;;\nvisibility=bogus\nvisibility=\n")
case("C", "id=abc\ndescription=\ndescription=x\ntags=\nversion=7\nno equals line\nvisibility=friendsOnly\n")
case("D", "id=0\nid=-3\n")
case("E", "id=18446744073709551615\n")
case("F", "id=18446744073709551616\n")
emit("done")
