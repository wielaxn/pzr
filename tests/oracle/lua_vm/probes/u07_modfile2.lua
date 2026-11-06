T("BOM file defined global", function() return ZzrBom end)
T("CRLF file global", function() return ZzrCrlf and ZzrCrlf.n, ZzrCrlf and ZzrCrlf.long end)
T("file after BOM file", function() return ZzrAfterBom end)
-- engine-produced strings: which Java string helpers can Lua reach?
for _, name in ipairs({ "Character", "String", "StringBuilder", "StrictMath", "Math", "Translator", "Locale", "TimeZone", "System", "Integer", "Long", "Double" }) do
    T("global " .. name, function() return type(_G[name]) end)
end
T("getText ASCII", function() return getText("UI_Welcome") end)
T("Translator keys", function() local t = {}; for k, v in pairs(Translator) do t[#t + 1] = k end table.sort(t) return table.concat(t, ",") end)
