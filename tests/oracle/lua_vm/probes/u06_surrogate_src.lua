local C = string.char
local function lit(...) local f = loadstring('return "' .. C(...) .. '"'); if not f then return "COMPILE" end return f() end
T("lone high", lit, 55357)
T("lone low", lit, 56832)
T("pair high low", lit, 55357, 56832)
T("pair low high", lit, 56832, 55357)
T("high high low", lit, 55357, 55357, 56832)
T("high low low", lit, 55357, 56832, 56832)
T("a high b", lit, 97, 55357, 98)
T("a low b", lit, 97, 56832, 98)
T("high a low", lit, 55357, 97, 56832)
T("low high pair", lit, 56832, 55357, 56832)
T("U+10000 pair d800 dc00", lit, 55296, 56320)
T("U+10FFFF pair dbff dfff", lit, 56319, 57343)
T("d7ff", lit, 55295)
T("e000", lit, 57344)
T("high then 233", lit, 55357, 233)
T("233 then low", lit, 233, 56832)
-- the same chars outside a literal: error texts
local function err(...) local f, e = loadstring("return 1" .. C(...)); return f and "ok" or e end
T("src lone high after number", err, 55357)
T("src pair after number", err, 55357, 56832)
T("src 256 after number", err, 256)
for c = 256, 300 do T("src char " .. c .. " after number", err, c) end
T("src 1000", err, 1000)
T("src 20000", err, 20000)
T("src 65535", err, 65535)
-- long strings and comments with a lone surrogate
T("long string lone high", function() return loadstring("return [[" .. C(55357) .. "]]")() end)
T("long string pair", function() return loadstring("return [[" .. C(55357, 56832) .. "]]")() end)
T("single-quote lone high", function() return loadstring("return '" .. C(55357) .. "'")() end)
-- gsub/concat of strings with lone surrogates survive intact
T("lone high concat", function() return C(55357) .. "x" end)
T("lone high len", function() return #C(55357) end)
-- chunk names
T("chunkname with pair", function() local f, e = loadstring("return +", "=" .. C(55357, 56832) .. "n"); return e end)
T("chunkname with lone", function() local f, e = loadstring("return +", "=" .. C(55357) .. "n"); return e end)
T("chunkname 8364", function() local f, e = loadstring("return +", "=" .. C(8364) .. "n"); return e end)
