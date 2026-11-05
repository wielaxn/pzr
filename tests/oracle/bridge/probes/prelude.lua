-- shared helper text, prepended to every bridge probe by make_probe.sh (written for this project)
local emit = ...
local function show(v)
    local t = type(v)
    if t == "string" then return "string:" .. string.format("%q", v) end
    if t == "number" then return "number:" .. tostring(v) end
    if t == "nil" then return "nil" end
    if t == "boolean" then return "boolean:" .. tostring(v) end
    return t .. ":" .. tostring(v)
end
local function pack(...) return { n = select("#", ...), ... } end
local function T(label, fn)
    local r = pack(pcall(fn))
    local parts = {}
    for i = 2, r.n do parts[#parts + 1] = show(r[i]) end
    local head = r[1] and ("ok n=" .. (r.n - 1)) or ("ERR n=" .. (r.n - 1))
    local line = label .. " => " .. head .. " " .. table.concat(parts, " | ")
    local ok, e = pcall(emit, line)
    if not ok then
        local ok2, e2 = pcall(emit, "EMIT-FAILED " .. tostring(e))
        pcall(emit, line)
    end
end
