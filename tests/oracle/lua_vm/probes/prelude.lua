-- shared header for the Lua VM spec probes (written for this project); run.sh prepends it to every probe
-- MARKER pzr-lua-vm-spec-writer
local rawemit = ...
local function out(line)
    for _ = 1, 8 do
        if pcall(rawemit, line) then return end
    end
end
local function esc(s) return (tostring(s):gsub("\\", "\\\\"):gsub("\n", "\\n"):gsub("\r", "\\r"):gsub("\t", "\\t")) end
-- codes: the length and every character code of a string, so output is plain ASCII
local function codes(s)
    local t = {}
    for i = 1, #s do t[#t + 1] = string.byte(s, i) end
    return "len=" .. #s .. " [" .. table.concat(t, ",") .. "]"
end
local function show(v)
    local ty = type(v)
    if ty == "string" then return "string(" .. #v .. "):" .. esc(v) end
    if ty == "number" or ty == "boolean" or ty == "nil" then return ty .. ":" .. tostring(v) end
    return ty
end
local function showcodes(v)
    if type(v) == "string" then return "string " .. codes(v) end
    return show(v)
end
local function pack(...) return { n = select("#", ...), ... } end
-- T: run fn under pcall and print "#n label => ok|ERR n=count values". Strings are shown as character codes for ok results
-- and as text for errors. "BEGIN n label" is printed first, so a probe that takes the host down is found by run.py --auto,
-- which restarts after it (PZR_START is set by run.py).
local callNo = 0
local function T(label, fn, ...)
    callNo = callNo + 1
    if callNo < (PZR_START or 1) then return end
    if PZR_ONLY and callNo ~= PZR_ONLY then return end
    out("BEGIN " .. callNo .. " " .. label)
    local r = pack(pcall(fn, ...))
    local parts = {}
    for i = 2, r.n do parts[#parts + 1] = r[1] and showcodes(r[i]) or show(r[i]) end
    out("#" .. callNo .. " " .. label .. " => " .. (r[1] and "ok" or "ERR") .. " n=" .. (r.n - 1) .. " " .. table.concat(parts, " | "))
end
