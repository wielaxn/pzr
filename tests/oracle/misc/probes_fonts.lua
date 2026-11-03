-- Experiment M6: is any font metric visible to Lua on the dedicated server?
local emit = ...
local function try(f, ...)
  local ok, v = pcall(f, ...)
  return tostring(ok) .. ":" .. tostring(v)
end
local tm = getTextManager()
emit("tm=" .. tostring(tm))
emit("MeasureStringX Small Hello = " .. try(function() return tm:MeasureStringX(UIFont.Small, "Hello") end))
emit("MeasureStringY Small Hello = " .. try(function() return tm:MeasureStringY(UIFont.Small, "Hello") end))
emit("getFontHeight Small = " .. try(function() return tm:getFontHeight(UIFont.Small) end))
emit("isUsingNonEnglishFonts = " .. try(function() return tm:isUsingNonEnglishFonts() end))
emit("UIFont.Small = " .. tostring(UIFont.Small) .. " FromString(SdfBold) = " .. tostring(UIFont.FromString("SdfBold")))
emit("done")
