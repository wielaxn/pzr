-- radio probe 1 (body): dumps the server's radio channels, scripts, broadcasts and lines. A header gives SCRIPTS = { [freq] = {names} }.
local emit = ...
local function enc(v)
  if v == nil then return "<nil>" end
  v = tostring(v)
  v = v:gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")
  return v
end
local function listOf(a) local t = {} for i = 0, a:size() - 1 do t[#t+1] = a:get(i) end return t end
local rm = getZomboidRadio():getScriptManager()
local chans = listOf(rm:getChannelsList())
emit("COUNT\t" .. #chans)
local segStats = {}
for _, ch in ipairs(chans) do
  local cs = ch:getCurrentScript()
  emit(table.concat({"C", ch:GetFrequency(), enc(ch:GetName()), tostring(ch:GetCategory()), tostring(ch:IsTv()), ch:getGUID(),
    tostring(ch:isVanilla()), cs and cs:GetName() or "<nil>", ch:getCurrentScriptLoop(), ch:getCurrentScriptMaxLoops()}, "\t"))
  emit("N\t" .. ch:GetFrequency() .. "\t" .. enc(getZomboidRadio():getChannelName(ch:GetFrequency())))
  for _, sn in ipairs(SCRIPTS[ch:GetFrequency()] or {}) do
    local s = ch:getRadioScript(sn)
    if s == nil then emit("S\t" .. ch:GetFrequency() .. "\t" .. enc(sn) .. "\t<nil>") else
      local bl = listOf(s:getBroadcastList())
      local ex = listOf(s:getExitOptions())
      emit(table.concat({"S", ch:GetFrequency(), enc(s:GetName()), s:GetGUID(), s:getLoopMin(), s:getLoopMax(), #bl, #ex}, "\t"))
      for _, e in ipairs(ex) do emit(table.concat({"X", ch:GetFrequency(), enc(s:GetName()), enc(e:getScriptname()), e:getChance(), e:getStartDelay()}, "\t")) end
      for bi, b in ipairs(bl) do
        local ls = listOf(b:getLines())
        emit(table.concat({"B", ch:GetFrequency(), enc(s:GetName()), bi, b:getID(), b:getStartStamp(), b:getEndStamp(), #ls}, "\t"))
        for li, l in ipairs(ls) do
          emit(table.concat({"L", ch:GetFrequency(), enc(s:GetName()), bi, li, enc(l:getText()), string.format("%.9g", l:getR()),
            string.format("%.9g", l:getG()), string.format("%.9g", l:getB()), enc(l:getEffectsString()), tostring(l:isCustomAirTime()), string.format("%.9g", l:getAirTime())}, "\t"))
        end
      end
    end
  end
end
-- advert segments: play every broadcast through its line iterator and compare with its own lines
for _, ch in ipairs(chans) do
  for _, sn in ipairs(SCRIPTS[ch:GetFrequency()] or {}) do
    local s = ch:getRadioScript(sn)
    if s then
      for bi, b in ipairs(listOf(s:getBroadcastList())) do
        local own = listOf(b:getLines())
        b:resetLineCounter()
        local seq, guard = {}, 0
        while guard < 2000 do
          guard = guard + 1
          local l = b:getNextLine()
          if l == nil then break end
          seq[#seq+1] = l:getText()
        end
        local kind = "none"
        if #seq > #own then
          kind = (own[1] and seq[1] == own[1]:getText()) and "post" or "pre"
        end
        emit(table.concat({"G", ch:GetFrequency(), enc(s:GetName()), bi, #seq, #own, kind}, "\t"))
      end
    end
  end
end
emit("done")
