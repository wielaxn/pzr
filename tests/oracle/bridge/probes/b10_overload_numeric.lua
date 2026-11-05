-- Lua-Java bridge probe 10: which numeric overload runs (int, long, float or double) for Lua numbers. Written for this project.
-- Inputs chosen to tell the overloads apart: 2.5 (integer overloads cut it), 2^40+0.5 (int saturates; long cuts), 0.1 (float widens it), 2^31+5 (int saturates).
local ins = { 2.5, 1099511627776.5, 0.1, 2147483653, -2147483653, 1e19 }
local function try1(name, f)
    local o = {}
    for _, x in ipairs(ins) do
        local r = { pcall(f, x) }
        o[#o + 1] = r[1] and (r[2] == nil and "nil" or tostring(r[2])) or "ERR"
    end
    emit("unary " .. name .. " " .. table.concat(o, " | "))
end
local function try2(name, f)
    local o = {}
    for _, p in ipairs({ { 2.5, 1 }, { 1099511627776.5, 1 }, { 0.1, 0.2 }, { 2147483653, 1 }, { 1, 2147483653 }, { 1e19, 1 } }) do
        local r = { pcall(f, p[1], p[2]) }
        o[#o + 1] = r[1] and (r[2] == nil and "nil" or tostring(r[2])) or "ERR"
    end
    emit("binary " .. name .. " " .. table.concat(o, " | "))
end
emit("inputs: " .. table.concat(ins, " | "))
for _, n in ipairs({ "abs", "signum", "round", "ulp", "floor", "ceil", "rint", "negateExact", "incrementExact", "decrementExact", "absExact", "nextUp", "getExponent" }) do
    try1("Math." .. n, Math[n])
end
for _, n in ipairs({ "max", "min", "addExact", "subtractExact", "multiplyExact", "floorDiv", "floorMod", "ceilDiv", "ceilMod", "copySign", "scalb", "IEEEremainder", "nextAfter" }) do
    try2("Math." .. n, Math[n])
end
local o = {}
for _, p in ipairs({ { 5, 1, 3 }, { 5.5, 1, 3 }, { 0.1, 0, 1 }, { 1099511627776.5, 0, 2000000000000 } }) do
    local r = { pcall(Math.clamp, p[1], p[2], p[3]) }
    o[#o + 1] = r[1] and tostring(r[2]) or "ERR"
end
emit("ternary Math.clamp " .. table.concat(o, " | "))
for _, p in ipairs({ { Integer, "toString" }, { Integer, "valueOf" }, { Integer, "signum" }, { Integer, "bitCount" }, { Integer, "toHexString" }, { Integer, "reverse" }, { Long, "toString" }, { Long, "valueOf" }, { Long, "toHexString" }, { Float, "toString" }, { Float, "valueOf" }, { Double, "toString" }, { Double, "valueOf" } }) do
    try1(tostring(p[2]) .. " of " .. (p[1] == Integer and "Integer" or p[1] == Long and "Long" or p[1] == Float and "Float" or "Double"), p[1][p[2]])
end
