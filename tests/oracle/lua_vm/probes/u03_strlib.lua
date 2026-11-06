-- string library over UTF-16 units (all strings built from unit values; no raw non-ASCII in code)
local C = string.char
local EA, EU, EM1, EM2 = C(233), C(8364), C(55357), C(56832)   -- e-acute, euro, emoji high and low unit
local EMOJI = EM1 .. EM2
local MIX = "a" .. EA .. EU .. EMOJI .. "z"                    -- 6 units
T("len MIX", function() return #MIX, string.len(MIX), MIX:len() end)
T("len emoji", function() return #EMOJI end)
for i = -8, 8 do T("byte(MIX," .. i .. ")", string.byte, MIX, i) end
T("byte(MIX,1,-1)", string.byte, MIX, 1, -1)
T("byte(MIX,2,4)", string.byte, MIX, 2, 4)
T("byte(MIX,0)", string.byte, MIX, 0)
T("byte(MIX,7)", string.byte, MIX, 7)
T("byte empty", string.byte, "")
T("byte NUL", string.byte, C(0))
for _, ij in ipairs({ { 1, 1 }, { 2, 2 }, { 3, 3 }, { 4, 4 }, { 4, 5 }, { 5, 5 }, { 2, 5 }, { -2, -1 }, { -3, -2 }, { 0, 2 }, { 3, 100 }, { 5, 4 }, { -100, 2 }, { 6, 6 }, { 7, 8 } }) do
    T("sub(MIX," .. ij[1] .. "," .. ij[2] .. ")", string.sub, MIX, ij[1], ij[2])
end
T("sub(MIX,4)", string.sub, MIX, 4)
T("sub(MIX,-2)", string.sub, MIX, -2)
for _, n in ipairs({ 0, 1, 127, 128, 255, 256, 8364, 55357, 56832, 65534, 65535, 65536, 65537, 131072, 131073, 1048576, -1, -2, -65535, -65536, -65537, 2 ^ 31, 2 ^ 31 + 5, 2 ^ 32, 2 ^ 32 + 7, 2 ^ 40 + 9, 2 ^ 53, 2 ^ 63, 2 ^ 70, -2 ^ 31, -2 ^ 31 - 1, -2 ^ 32, -2 ^ 40, -2 ^ 63, -2 ^ 70, 1e10, -1e10, 65.9, 233.7, -0.5, 0.5, -1.5, 1e300, -1e300, 1 / 0, -1 / 0, 0 / 0 }) do
    T("char(" .. tostring(n) .. ")", string.char, n)
end
T("char('65')", string.char, "65")
T("char('x')", string.char, "x")
T("char(nil)", string.char, nil)
T("char()", string.char)
T("char(true)", string.char, true)
T("char(65,66,67)", string.char, 65, 66, 67)
T("char(8364,233)", string.char, 8364, 233)
-- reverse, rep
T("reverse MIX", string.reverse, MIX)
T("reverse emoji", string.reverse, EMOJI)
T("reverse empty", string.reverse, "")
T("rep(EU,3)", string.rep, EU, 3)
T("rep(EMOJI,2)", string.rep, EMOJI, 2)
T("rep(EU,0)", string.rep, EU, 0)
T("rep(EU,-1)", string.rep, EU, -1)
T("rep(EU,2,'-')", string.rep, EU, 2, "-")
T("rep(EU,2.7)", string.rep, EU, 2.7)
T("rep(EU,'2')", string.rep, EU, "2")
-- upper and lower on single units: print the units whose result differs from the input
local function caseMap(fn, label)
    local changed, multi = {}, {}
    for i = 0, 65535 do
        local s = C(i)
        local r = fn(s)
        if r ~= s then
            if #r ~= 1 then multi[#multi + 1] = i .. ">" .. codes(r)
            else changed[#changed + 1] = i .. ">" .. string.byte(r) end
        end
    end
    out(label .. " changed=" .. #changed .. " multi=" .. #multi)
    for k = 1, #changed, 150 do out(label .. " rows " .. table.concat(changed, " ", k, math.min(k + 149, #changed))) end
    for k = 1, #multi, 150 do out(label .. " multi " .. table.concat(multi, " ", k, math.min(k + 149, #multi))) end
end
caseMap(string.upper, "upper")
caseMap(string.lower, "lower")
local function Cp(cp) return C(55232 + math.floor(cp / 1024), 56320 + cp % 1024) end  -- cp >= 65536
T("upper deseret small (pair)", string.upper, C(55297, 56360))
T("lower deseret capital (pair)", string.lower, C(55297, 56320))
T("upper sharp s in word", string.upper, "stra" .. C(223) .. "e")
T("lower greek final sigma ctx", string.lower, C(913, 931))
T("lower greek sigma alone", string.lower, C(931))
T("lower I-dot in word", string.lower, "A" .. C(304))
T("upper dotless i", string.upper, C(305))
T("upper lig fi", string.upper, C(64257))
T("upper MIX", string.upper, MIX)
T("lower MIX", string.lower, MIX)
-- find, match, gmatch, gsub over units
T("find plain EU", string.find, MIX, EU, 1, true)
T("find plain EU pattern", string.find, MIX, EU)
T("find EMOJI plain", string.find, MIX, EMOJI, 1, true)
T("find EM2 plain", string.find, MIX, EM2, 1, true)
T("find init 4 'z'", string.find, MIX, "z", 4)
T("find init -1 'z'", string.find, MIX, "z", -1)
T("find '.' init 4", string.find, MIX, ".", 4)
T("find '..' init 4", string.find, MIX, "..", 4)
T("find '(.)(.)' MIX", string.find, MIX, "(.)(.)")
T("match '^(.)(.)(.)'", string.match, MIX, "^(.)(.)(.)")
T("match '()' pos after EU", string.match, MIX, EU .. "()")
T("match '.+' MIX", string.match, MIX, ".+")
T("match '[" .. "EA-EU]+' range 233-8364", string.match, MIX, "[" .. EA .. "-" .. EU .. "]+")
T("match '[^a]+' MIX", string.match, MIX, "[^a]+")
T("match range excluding", string.match, MIX, "[" .. C(200) .. "-" .. C(300) .. "]")
T("find '%w+' MIX", string.find, MIX, "%w+")
T("find '%a+' MIX", string.find, MIX, "%a+")
T("find '%l+' MIX", string.find, MIX, "%l+")
T("find '%u+' on A-grave", string.find, C(192), "%u")
T("find '%l' on a-grave", string.find, C(224), "%l")
T("find '%a' on a-grave", string.find, C(224), "%a")
T("find '%a' on alpha", string.find, C(945), "%a")
T("find '%w' on digit-arabic", string.find, C(1633), "%w")
T("find '%d' on digit-arabic", string.find, C(1633), "%d")
T("find '%s' on nbsp", string.find, C(160), "%s")
T("find '%s' on em-space", string.find, C(8195), "%s")
T("find '%p' on euro", string.find, EU, "%p")
T("find '%c' on 133", string.find, C(133), "%c")
T("find '%x' on fullwidth A", string.find, C(65313), "%x")
T("gmatch '.'", function() local t = {} for c in string.gmatch(MIX, ".") do t[#t + 1] = string.byte(c) end return table.concat(t, ",") end)
T("gmatch '(.)()'", function() local t = {} for c, p in string.gmatch(MIX, "(.)()") do t[#t + 1] = string.byte(c) .. "@" .. p end return table.concat(t, ",") end)
T("gsub '.' to id", string.gsub, MIX, ".", "%0%0")
T("gsub EU to 'X'", string.gsub, MIX, EU, "X")
T("gsub 'a' to EU", string.gsub, "banana", "a", EU)
T("gsub '%a' to '*' on MIX", string.gsub, MIX, "%a", "*")
T("gsub '%w' to '*' on MIX", string.gsub, MIX, "%w", "*")
T("gsub fn", function() return (string.gsub(MIX, ".", function(c) return "<" .. string.byte(c) .. ">" end)) end)
T("gsub emoji with pattern pair", string.gsub, MIX, EMOJI, "E")
T("gsub '' empty pattern", string.gsub, EU .. EA, "", "-")
T("gsub tbl", function() return (string.gsub(MIX, ".", { [EU] = "e", [EA] = "a" })) end)
-- format
T("format %s EU", string.format, "%s", EU)
T("format %5s EU", string.format, "[%5s]", EU)
T("format %-5s EU", string.format, "[%-5s]", EU)
T("format %.1s EMOJI", string.format, "%.1s", EMOJI)
T("format %.2s MIX", string.format, "%.2s", MIX)
T("format %5s EMOJI", string.format, "[%5s]", EMOJI)
for _, n in ipairs({ 65, 233, 256, 8364, 55357, 65535, 65536, 65537, 0, -1 }) do T("format %c " .. n, string.format, "%c", n) end
T("format %5c 233", string.format, "[%5c]", 233)
T("format %q EU", string.format, "%q", EU)
T("format %q NUL", string.format, "%q", C(0))
T("format %q CR LF", string.format, "%q", "a\r\nb")
T("format %s NUL", string.format, "%s", "a" .. C(0) .. "b")
T("format %s two", string.format, "%s%s", EU, EA)
T("format %d EU", string.format, "%d", EU)
-- compare, sort, keys, concat
T("EA < EU", function() return EA < EU end)
T("EU < EA", function() return EU < EA end)
T("EMOJI < C(65535)", function() return EMOJI < C(65535) end)
T("C(65535) < EMOJI", function() return C(65535) < EMOJI end)
T("EM1 < C(57344)", function() return EM1 < C(57344) end)
T("a < EA", function() return "a" < EA end)
T("Z < a", function() return "Z" < "a" end)
T("EA..a vs EA", function() return EA .. "a" > EA end)
T("NUL compare", function() return C(0) < "a", "a" < "a" .. C(0), "a" .. C(0) == "a" end)
T("sort units", function()
    local t = { EMOJI, C(65535), EU, EA, "z", "A", C(57344), C(55296), "", C(0) }
    table.sort(t)
    local p = {}
    for _, s in ipairs(t) do p[#p + 1] = (#s == 0) and "empty" or table.concat({ string.byte(s, 1, -1) }, "+") end
    return table.concat(p, " ")
end)
T("keys equal", function() local t = {}; t[EA] = 1; t[C(233)] = 2; return t[EA], t[C(233)] end)
T("keys distinct units", function() local t = {}; t[EA] = 1; t[EU] = 2; t[EMOJI] = 3; return t[EA], t[EU], t[EMOJI], t[EM1] end)
T("concat", function() return #(EA .. EU .. EMOJI) end)
T("tostring id", function() return tostring(EU) == EU end)
T("table.concat units", function() return #table.concat({ EA, EU, EMOJI }, EU) end)
T("select #", function() return select("#", string.byte(MIX, 1, -1)) end)
-- tonumber and whitespace
T("tonumber arabic digits", tonumber, C(1633, 1634))
T("tonumber fullwidth digits", tonumber, C(65297, 65298))
T("tonumber nbsp trim", tonumber, C(160) .. "12")
T("tonumber em-space trim", tonumber, C(8195) .. "12")
T("tonumber tab trim", tonumber, "\t12\n")
T("tonumber vt ff", tonumber, C(11) .. "12" .. C(12))
T("tonumber 12 EU", tonumber, "12" .. EU)
T("tonumber NUL", tonumber, "12" .. C(0))
-- writing and reading a file
local w = getFileWriter("pzr_uni_out.txt", true, false)
if w then
    w:write(MIX); w:write("\n"); w:write(C(55357)); w:write("\n"); w:write(C(233)); w:write("\n"); w:write(C(0)); w:write("\n"); w:close()
    local r = getFileReader("pzr_uni_out.txt", false)
    if r then
        local l = r:readLine()
        local n = 0
        while l do n = n + 1; out("ROUNDTRIP line " .. n .. " " .. codes(l)); l = r:readLine() end
        r:close()
    end
else
    out("no writer")
end
print("PRINT-MIX:" .. MIX .. ":END")
out("emit raw => " .. MIX)
