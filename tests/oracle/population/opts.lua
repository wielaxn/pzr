-- list sandbox options whose name mentions population-related words, with value, default, min, max
local so = getSandboxOptions()
local n = so:getNumOptions()
for i = 0, n - 1 do
  local o = so:getOptionByIndex(i)
  local name = o:getName()
  if name:find("Zombie") or name:find("Population") or name:find("Respawn") or name:find("Redistribute") or name:find("Rally") or name:find("Helicopter") or name:find("MetaEvent") or name:find("FollowSound") or name:find("Migrat") or name:find("DayLength") or name:find("Peak") then
    local mn, mx, df = "", "", ""
    pcall(function() mn = tostring(o:getMin()) end) pcall(function() mx = tostring(o:getMax()) end) pcall(function() df = tostring(o:getDefaultValue()) end)
    emit(string.format('{"name":"%s","value":"%s","default":"%s","min":"%s","max":"%s"}', name, tostring(o:getValue()), df, mn, mx))
  end
end
