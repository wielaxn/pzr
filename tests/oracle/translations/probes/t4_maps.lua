-- translations probe 4: map and mod title/description translation (needs mod TrC). LANGSET is set by a header line.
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
if LANGSET then getCore():setOptionLanguageName(LANGSET); Translator.loadFiles() end
emit("lang " .. Translator.getLanguage():name())
for _, d in ipairs({"Muldraugh, KY", "Rosewood, KY", "ZzMap", "ZzMap2", "NoSuchMap"}) do
  try("map " .. d, function()
    local m = getMapInfo(d)
    if not m then return "<nil map>" end
    return "title=" .. enc(m.title) .. " | desc=" .. enc(string.sub(m.description or "<nil>", 1, 60))
  end)
end
try("modinfo by id TrC", function() local m = getModInfoByID("TrC"); return enc(m:getName()) .. " | " .. enc(m:getDescription()) .. " | " .. enc(m:getDir()) end)
try("modinfo fresh", function()
  local dir = getModInfoByID("TrC"):getDir()
  local m = getModInfo(dir)
  return enc(m:getName()) .. " | " .. enc(m:getDescription())
end)
emit("done")
