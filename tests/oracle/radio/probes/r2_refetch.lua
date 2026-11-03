-- radio probe 2: reload translations (so mod files apply), re-read all radio files and dump channel 170000's first script
local emit = ...
local function enc(v)
  if v == nil then return "<nil>" end
  v = tostring(v)
  v = v:gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")
  return v
end
local function listOf(a) local t = {} for i = 0, a:size() - 1 do t[#t+1] = a:get(i) end return t end
Translator.loadFiles()
local datas = listOf(RadioData.fetchAllRadioData())
emit("files " .. #datas)
local n = 0
for _, rd in ipairs(datas) do
  for _, ch in ipairs(listOf(rd:getRadioChannels())) do
    n = n + 1
    if ch:GetFrequency() == 170000 then
      local s = ch:getRadioScript("main")
      for _, b in ipairs(listOf(s:getBroadcastList())) do
        for i, l in ipairs(listOf(b:getLines())) do
          emit(table.concat({"L", i, enc(l:getText()), tostring(l:isCustomAirTime()), string.format("%.9g", l:getAirTime())}, "\t"))
        end
      end
    end
  end
end
emit("channels " .. n)
emit("done")
