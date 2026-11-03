-- translations probe 6: credits translators, moveable name normalisation, language objects (needs mod TrB for the moveable keys)
local emit = ...
local function enc(v)
  if v == nil then return "<nil>" end
  v = tostring(v)
  v = v:gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")
  return v
end
local function try(label, f)
  local ok, r = pcall(f)
  emit(label .. " => " .. (ok and ("[" .. enc(r) .. "]") or ("ERR " .. enc(r))))
end
Translator.loadFiles()
local langs = Translator.getAvailableLanguage()
local byName = {}
for i = 0, langs:size() - 1 do byName[langs:get(i):name()] = langs:get(i) end
for _, n in ipairs({"EN", "FR", "DE", "RU", "STREW", "TH", "CN"}) do
  try("credits " .. n, function()
    local l = CreditsRole.getTranslatorCreditsList(byName[n])
    local t = {}
    for i = 0, l:size() - 1 do t[#t+1] = l:get(i) end
    return l:size() .. ":" .. table.concat(t, "|")
  end)
end
try("credits table keys", function()
  local t = CreditsRole.getTranslatorCredits()
  local n = 0
  for k, v in pairs(t) do n = n + 1 end
  return n .. " languages; FR=" .. tostring(t["Français"] and t["Français"]:size()) .. "; EN=" .. tostring(t["English"])
end)
for _, nm in ipairs({"Zz Quotes-Name", "Zz Quotes Name", "Zz_Quotes_Name", "Zz Quote's Name", "Zz Dot.Name", "Zz  Thing--Big", "Zz Thing-Big", "50s Barstool", "50s-Barstool", "50s_Barstool"}) do
  try("moveable '" .. nm .. "'", function() return tostring(Translator.getMoveableDisplayNameOrNull(nm)) end)
end
for _, nm in ipairs({"Base.Axe", "base.axe", "Base.Axe "}) do
  try("item '" .. nm .. "'", function() return getItemNameFromFullType(nm) end)
end
for _, n in ipairs({"EN", "FR", "STREW"}) do
  try("language " .. n, function() local l = byName[n]; return l:name() .. "|" .. l:text() .. "|" .. tostring(l:base()) .. "|" .. tostring(l:isAzerty()) .. "|" .. tostring(l) end)
end
try("perk name", function() return PerkFactory.getPerkName(Perks.Axe) end)
try("perk name FR", function() getCore():setOptionLanguageName("FR"); Translator.loadFiles(); return PerkFactory.getPerkName(Perks.Axe) end)
emit("done")
