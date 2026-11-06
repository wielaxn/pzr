-- table keys: -0 and 0, NaN, nil, float and integer forms, big numbers, and the order pairs gives
local function keylist(t)
    local ks = {}
    for k, v in pairs(t) do ks[#ks + 1] = tostring(k) .. "=" .. tostring(v) end
    return table.concat(ks, ",")
end
local z = 0
-- ways to get a negative zero
local cands = {
    { "0 * -1", function() return 0 * -1 end },
    { "-z (z=0)", function() return -z end },
    { "-0 literal", function() return -0 end },
    { "0 / -1", function() return z / -1 end },
    { "math.floor(-0.5)", function() return math.floor(-0.5) end },
    { "math.ceil(-0.5)", function() return math.ceil(-0.5) end },
    { "-1 * z", function() return -1 * z end },
    { "math.sin(-z)", function() return math.sin(-z) end },
    { "math.fmod(-1, 1)", function() return math.fmod(-1, 1) end },
    { "-1 % 1", function() return -1 % 1 end },
    { "0 * -inf?? (nan)", function() return z * (-1 / z) end },
    { "tonumber('-0')", function() return tonumber("-0") end },
    { "-0.0 literal", function() return -0.0 end },
    { "math.abs(-0)", function() return math.abs(-z) end },
    { "math.min(0,-0)", function() return math.min(z, -z) end },
    { "0 - 0 * -1", function() return z - z * -1 end },
    { "math.atan(-z)", function() return math.atan(-z) end },
    { "math.sqrt(-0)", function() return math.sqrt(-z) end },
    { "z * -1.5", function() return z * -1.5 end },
    { "math.modf(-0.5)", function() return (math.modf(-0.5)) end },
    { "tostring->tonumber", function() return tonumber(tostring(z * -1)) end },
}
for _, c in ipairs(cands) do
    local ok, v = pcall(c[2])
    if ok then
        local ok2, inv = pcall(function() return 1 / v end)
        out("NEGZERO " .. c[1] .. " => value=" .. tostring(v) .. " 1/x=" .. (ok2 and tostring(inv) or "ERR") .. " concat=" .. tostring("" .. v)
            .. " %g=" .. string.format("%g", v) .. " %.1f=" .. string.format("%.1f", v) .. " %d=" .. string.format("%d", v))
    else
        out("NEGZERO " .. c[1] .. " => ERR " .. tostring(v))
    end
end
local nz = z * -1
T("0 == nz", function() return 0 == nz, rawequal(0, nz), nz < 0, nz > 0, nz <= 0 end)
T("t[0] then t[nz]", function() local t = {}; t[0] = "zero"; return t[nz], t[0] end)
T("t[nz] then t[0]", function() local t = {}; t[nz] = "negzero"; return t[0], t[nz] end)
T("both keys exist", function() local t = {}; t[0] = "a"; t[nz] = "b"; local n = 0; for _ in pairs(t) do n = n + 1 end return n, keylist(t) end)
T("both keys order nz first", function() local t = {}; t[nz] = "b"; t[0] = "a"; return keylist(t) end)
T("rawset/rawget nz", function() local t = {}; rawset(t, 0, "a"); rawset(t, nz, "b"); return rawget(t, 0), rawget(t, nz) end)
T("constructor {[0]=,[-0]=}", function() local t = { [0] = "a", [-0] = "b" }; local n = 0; for _ in pairs(t) do n = n + 1 end return n, t[0] end)
T("constructor with nz", function() local t = { [0] = "a", [nz] = "b" }; local n = 0; for _ in pairs(t) do n = n + 1 end return n end)
T("t[0] after t[nz]=nil", function() local t = {}; t[0] = "a"; t[nz] = "b"; t[nz] = nil; return t[0], t[nz] end)
T("#t with 0 key", function() local t = { 1, 2 }; t[0] = "x"; t[nz] = "y"; return #t end)
T("table.concat with zero keys", function() local t = { "a" }; t[nz] = "y"; return table.concat(t, ",") end)
T("unpack n keys", function() local t = { 5 }; t[nz] = 6; return select("#", unpack(t)) end)
T("math.huge keys", function() local t = {}; t[1 / z] = "pinf"; t[-1 / z] = "ninf"; return t[1 / z], t[-1 / z], t[math.huge], t[-math.huge] end)
-- NaN and nil keys
local nan = z / z
T("nan ~= nan", function() return nan ~= nan, nan == nan, tostring(nan) end)
T("t[nan] = 1", function() local t = {}; t[nan] = 1; return t[nan], keylist(t) end)
T("rawset nan", function() local t = {}; rawset(t, nan, 1); return rawget(t, nan), keylist(t) end)
T("constructor [nan]", function() local t = { [nan] = 1 }; return t[nan], keylist(t) end)
T("t[nil] = 1", function() local t = {}; t[nil] = 1; return t[nil], keylist(t) end)
T("rawset nil key", function() local t = {}; rawset(t, nil, 1); return rawget(t, nil), keylist(t) end)
T("constructor [nil]", function() local t = { [nil] = 1 }; return t[nil], keylist(t) end)
T("read t[nil]", function() local t = { 1 }; return t[nil] end)
T("read t[nan]", function() local t = { 1 }; return t[nan] end)
T("nan as value", function() local t = { nan }; return t[1] ~= t[1] end)
T("nan -nan keys", function() local t = {}; t[nan] = 1; t[-nan] = 2; return keylist(t) end)
-- int and float forms
T("t[1] vs t[1.0]", function() local t = {}; t[1] = "a"; t[1.0] = "b"; local n = 0; for _ in pairs(t) do n = n + 1 end return n, t[1], t[1.0], #t end)
T("t[2^53]", function() local t = {}; t[2 ^ 53] = "a"; return t[2 ^ 53], t[9007199254740992], t[2 ^ 53 + 1], keylist(t) end)
T("t[2^53+1]", function() local t = {}; t[2 ^ 53] = "a"; t[2 ^ 53 + 1] = "b"; local n = 0; for _ in pairs(t) do n = n + 1 end return n, t[2 ^ 53] end)
T("t[2^63] t[2^64]", function() local t = {}; t[2 ^ 63] = "a"; t[2 ^ 64] = "b"; local n = 0; for _ in pairs(t) do n = n + 1 end return n, t[2 ^ 63], t[2 ^ 64] end)
T("t[0.1+0.2] vs t[0.3]", function() local t = {}; t[0.1 + 0.2] = "a"; return t[0.3], t[0.1 + 0.2] end)
T("t[1e15] t[1e15+0.5]", function() local t = {}; t[1e15] = "a"; t[1e15 + 0.5] = "b"; return keylist(t) end)
T("t['1'] vs t[1]", function() local t = {}; t["1"] = "s"; t[1] = "n"; return t["1"], t[1], keylist(t) end)
T("t[true] t[false]", function() local t = {}; t[true] = "t"; t[false] = "f"; return t[true], t[false] end)
T("table and function keys", function() local k1, k2 = {}, function() end; local t = {}; t[k1] = 1; t[k2] = 2; return t[k1], t[k2], t[{}] end)
T("t[-1] t[-1.0]", function() local t = {}; t[-1] = "a"; t[-1.0] = "b"; local n = 0; for _ in pairs(t) do n = n + 1 end return n end)
T("t[1e300] t[1e-300]", function() local t = {}; t[1e300] = "a"; t[1e-300] = "b"; return t[1e300], t[1e-300] end)
T("t[1/3]", function() local t = {}; t[1 / 3] = "a"; return t[1 / 3], t[0.3333333333333333], t[0.33333333333333337] end)
T("tostring key text", function() local t = {}; t[0.5] = 1; t[1e20] = 2; t[2 ^ 53] = 3; return keylist(t) end)
T("string vs number key via concat", function() local t = {}; t[10] = "n"; t["10"] = "s"; return t[10], t["10"], t[5 + 5], t["1" .. "0"] end)
-- order of pairs
T("order: assigned 3,1,2", function() local t = {}; t[3] = "c"; t[1] = "a"; t[2] = "b"; return keylist(t) end)
T("order: 2,4,1,3 then #", function() local t = {}; t[2] = "b"; t[4] = "d"; t[1] = "a"; t[3] = "c"; return keylist(t), #t end)
T("order: 10..1", function() local t = {}; for i = 10, 1, -1 do t[i] = i end return keylist(t), #t end)
T("order: mixed keys", function() local t = {}; t.x = 1; t[1] = 2; t[0.5] = 3; t[-1] = 4; t.a = 5; t[1.5] = 6; t[2] = 7; return keylist(t) end)
T("order: 1.0 then 1", function() local t = {}; t[1.0] = "a"; t[2] = "b"; t[1] = "c"; return keylist(t) end)
T("order: overwrite keeps place", function() local t = {}; t.a = 1; t.b = 2; t.c = 3; t.a = 9; return keylist(t) end)
T("order: delete and re-add", function() local t = {}; t.a = 1; t.b = 2; t.c = 3; t.a = nil; t.a = 4; return keylist(t) end)
T("order: delete during pairs", function() local t = { 1, 2, 3, 4 }; local seen = {}; for k, v in pairs(t) do seen[#seen + 1] = k; t[k] = nil end return table.concat(seen, ","), keylist(t) end)
T("order: add during pairs", function() local t = { a = 1 }; local n = 0; local ok, e = pcall(function() for k, v in pairs(t) do n = n + 1; if n < 5 then t["k" .. n] = n end end end) return tostring(ok), tostring(e), n end)
T("order: constructor mixed", function() local t = { 10, 20, x = 1, 30, y = 2 }; return keylist(t) end)
T("order: ipairs stops at hole", function() local t = { 1, 2, nil, 4 }; local n = 0; for _ in ipairs(t) do n = n + 1 end return n end)
T("order: ipairs with 1.0 key", function() local t = {}; t[1.0] = "a"; t[2.0] = "b"; local n = 0; for _ in ipairs(t) do n = n + 1 end return n, #t end)
T("order: pairs with nz and 0", function() local t = {}; t[5] = 1; t[nz] = 2; t[0] = 3; t[-5] = 4; return keylist(t) end)
T("order: negative then positive ints", function() local t = {}; t[-1] = "a"; t[1] = "b"; t[-2] = "c"; t[2] = "d"; return keylist(t) end)
T("order: 100 int keys descending then ascending", function() local t = {}; for i = 100, 1, -1 do t[i] = true end local first = {}; local c = 0; for k in pairs(t) do c = c + 1; if c <= 5 then first[#first + 1] = k end end return table.concat(first, ","), c, #t end)
T("order: float keys sorted?", function() local t = {}; t[0.3] = 1; t[0.1] = 2; t[0.2] = 3; return keylist(t) end)
T("order: string keys many", function() local t = {}; local names = { "zeta", "alpha", "Beta", "gamma", "alpha2", "ALPHA", "" }; for _, n in ipairs(names) do t[n] = #n end return keylist(t) end)
T("next function", function() return type(next), type(rawequal), type(rawlen) end)
