-- text in a string literal is decoded as UTF-8 after each source character is cut to its low 8 bits.
-- Exhaustive and sampled byte sequences, each written as decimal escapes; one output line per group.
local function dec(...)
    local b = { ... }
    local parts = {}
    for i = 1, #b do parts[i] = string.format("\\%03d", b[i]) end
    local f = loadstring('return "' .. table.concat(parts) .. '"')
    if not f then return "COMPILE-ERROR" end
    local s = f()
    if #s == 0 then return "-" end
    local c = {}
    for i = 1, #s do c[i] = string.byte(s, i) end
    return table.concat(c, ",")
end
local function line(tag, list) out(tag .. " " .. table.concat(list, ";")) end
local r = {}
for b1 = 0, 255 do r[#r + 1] = dec(b1) end
line("L1", r)
for b1 = 0, 255 do
    r = {}
    for b2 = 0, 255 do r[#r + 1] = dec(b1, b2) end
    line("L2 " .. b1, r)
end
local thirds = { 0, 65, 127, 128, 143, 144, 159, 160, 191, 192, 255 }
for b1 = 224, 239 do
    for b2 = 0, 255 do
        r = {}
        for _, b3 in ipairs(thirds) do r[#r + 1] = dec(b1, b2, b3) end
        line("L3 " .. b1 .. " " .. b2, r)
    end
end
local tail = { 65, 128, 191, 192 }
for b1 = 240, 248 do
    for b2 = 0, 255 do
        r = {}
        for _, b3 in ipairs(tail) do for _, b4 in ipairs(tail) do r[#r + 1] = dec(b1, b2, b3, b4) end end
        line("L4 " .. b1 .. " " .. b2, r)
    end
end
-- longer runs and mixes
local mixes = { { 65, 195, 169, 66 }, { 195, 169, 195, 169 }, { 226, 130, 172, 226, 130 }, { 240, 159, 152, 128, 240, 159, 152 }, { 195, 195, 195, 169 },
    { 226, 226, 130, 172 }, { 240, 226, 130, 172 }, { 240, 159, 240, 159, 152, 128 }, { 237, 160, 128, 237, 176, 128 }, { 237, 160, 128, 65 },
    { 237, 191, 191 }, { 238, 128, 128 }, { 239, 191, 190 }, { 239, 191, 191 }, { 239, 191, 189 }, { 239, 187, 191, 65 }, { 244, 143, 191, 191 },
    { 244, 144, 128, 128 }, { 245, 128, 128, 128 }, { 247, 191, 191, 191 }, { 248, 128, 128, 128, 128 }, { 252, 128, 128, 128, 128, 128 },
    { 253, 191, 191, 191, 191, 191 }, { 254 }, { 255 }, { 0, 65 }, { 65, 0 } }
r = {}
for _, m in ipairs(mixes) do r[#r + 1] = dec(unpack(m)) end
line("MIX", r)
-- raw characters (not escapes) in the source: single characters 1..255 except quote, backslash, line breaks; and 2-char pairs
r = {}
for c = 1, 255 do
    if c ~= 34 and c ~= 92 and c ~= 10 and c ~= 13 then
        local f = loadstring('return "' .. string.char(c) .. '"')
        local s = f and f() or "COMPILE-ERROR"
        local t = {}
        for i = 1, #s do t[i] = string.byte(s, i) end
        r[#r + 1] = c .. ">" .. ((#s == 0) and "-" or table.concat(t, ","))
    end
end
line("RAW1", r)
r = {}
for c = 256, 65535, 37 do
    if c ~= 8232 and c ~= 8233 then
        local f = loadstring('return "' .. string.char(c) .. '"')
        local s = f and f() or "COMPILE-ERROR"
        local t = {}
        for i = 1, #s do t[i] = string.byte(s, i) end
        r[#r + 1] = c .. ">" .. ((#s == 0) and "-" or table.concat(t, ","))
    end
end
line("RAWWIDE", r)
-- line break characters inside literals and comments
T("literal with U+2028", function() return loadstring('return "a' .. string.char(8232) .. 'b"')() end)
T("literal with 133", function() return loadstring('return "a' .. string.char(133) .. 'b"')() end)
T("literal with newline", function() return loadstring('return "a\nb"') end)
T("literal with CR", function() return loadstring('return "a\rb"') end)
T("long string with CRLF", function() return loadstring('return [[a\r\nb]]')() end)
T("long string with LF CR", function() return loadstring('return [[a\n\rb]]')() end)
T("long string with CR", function() return loadstring('return [[a\rb]]')() end)
T("long string leading LF", function() return loadstring('return [[\nab]]')() end)
T("long string leading CRLF", function() return loadstring('return [[\r\nab]]')() end)
T("literal backslash newline", function() return loadstring('return "a\\\nb"')() end)
T("literal backslash CR", function() return loadstring('return "a\\\rb"')() end)
T("escape \\n \\r \\t \\a \\b \\f \\v", function() return loadstring('return "\\n\\r\\t\\a\\b\\f\\v"')() end)
T("escape \\x41", function() return loadstring('return "\\x41"')() end)
T("escape \\u0041", function() return loadstring('return "\\u0041"')() end)
T("escape \\q", function() return loadstring('return "\\q"')() end)
T("escape \\0651", function() return loadstring('return "\\0651"')() end)
T("escape \\65 then digit", function() return loadstring('return "\\651"')() end)
T("escape \\z", function() return loadstring('return "a\\z  b"')() end)
T("BOM at start of chunk", function() local f, e = loadstring(string.char(65279) .. "return 1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("BOM bytes at start of chunk", function() local f, e = loadstring(string.char(239, 187, 191) .. "return 1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("NBSP between tokens", function() local f, e = loadstring("return" .. string.char(160) .. "1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("U+3000 between tokens", function() local f, e = loadstring("return" .. string.char(12288) .. "1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("vt ff between tokens", function() local f, e = loadstring("return" .. string.char(11) .. string.char(12) .. "1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("NUL between tokens", function() local f, e = loadstring("return" .. string.char(0) .. "1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("non-ASCII after number", function() local f, e = loadstring("return 1" .. string.char(233)); return f and f() or ("COMPILE " .. tostring(e)) end)
T("identifier non-ASCII", function() local f, e = loadstring("local " .. string.char(233) .. "=5 return 1"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("operator non-ASCII", function() local f, e = loadstring("return 1" .. string.char(8364) .. "2"); return f and f() or ("COMPILE " .. tostring(e)) end)
T("chunk name", function() local f, e = loadstring("return +", "=" .. string.char(233) .. "name"); return f and "ok" or e end)
T("comment long", function() local f, e = loadstring("--[[" .. string.char(8364, 233) .. "]] return 3"); return f and f() or ("COMPILE " .. tostring(e)) end)
