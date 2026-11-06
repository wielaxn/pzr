-- string.reverse with surrogates, and a few remaining Unicode string cases; compared with the JRE's StringBuilder.reverse (Ref.java mode reverse)
local C = string.char
local H, L = 55357, 56832
local cases = {
    { H, L }, { L, H }, { H }, { L }, { 97, H, L, 98 }, { 97, L, H, 98 }, { H, H, L }, { H, L, L }, { H, 97, L }, { L, 97, H },
    { H, L, H, L }, { L, H, L, H }, { 55296, 56320 }, { 56319, 57343 }, { 1, 2, 3 }, { 0, 65535 }, { 233, 8364, H, L, 122 }, { H, L, 233 }, { 233, L, H, 8364 },
}
for i, c in ipairs(cases) do
    local s = C(unpack(c))
    local r = string.reverse(s)
    local t = {}
    for j = 1, #r do t[j] = string.byte(r, j) end
    out("REVERSE " .. table.concat(c, ",") .. " => " .. table.concat(t, ","))
end
-- upper/lower/len of strings containing NUL and surrogates
T("upper with NUL", function() return string.upper("a" .. C(0) .. "b") end)
T("len of NUL string", function() return #("a" .. C(0) .. "b") end)
T("find NUL plain", string.find, "a" .. C(0) .. "b", C(0), 1, true)
T("find NUL pattern", string.find, "a" .. C(0) .. "b", C(0))
T("find %z", string.find, "a" .. C(0) .. "b", "%z")
T("gsub NUL", string.gsub, "a" .. C(0) .. "b", C(0), "-")
T("format %s NUL width", string.format, "[%5s]", C(0))
T("tostring(-nan)", tostring, -(0 / 0))
T("string comparison with NUL prefix", function() return "a" .. C(0) < "a" .. C(0) .. "b", ("a" .. C(0)) == "a" end)
T("string.len(1234)", string.len, 12345)
T("#tostring(12345)", function() return #tostring(12345) end)
T("string concatenation of number", function() return 1 .. 2 end)
T("sub of number", function() return string.sub(12345, 2, 3) end)
T("rep result concat", function() return #(string.rep("é", 3) .. "x") end)
T("('é'):len via escapes", function() return #"\195\169" end)
T("string.format('%d', 233)", string.format, "%d", 233)
T("string.byte on long string 100000", function() return string.byte(string.rep("a", 100000), 100000) end)
T("table.concat units", function() return #table.concat({ C(233), C(8364) }, C(H, L)) end)
T("getText via Translator no key", function() return getText("NoSuchKey_ZZZ") end)
