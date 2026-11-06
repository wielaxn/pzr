-- which UTF-16 units each pattern class matches: unit ranges for every class letter and the case-insensitive checks
local C = string.char
local function ranges(pat)
    local out_, lo, prev = {}, nil, nil
    for i = 0, 65535 do
        local hit = string.find(C(i), pat) ~= nil
        if hit then
            if lo == nil then lo = i end
            prev = i
        elseif lo ~= nil then
            out_[#out_ + 1] = (lo == prev) and tostring(lo) or (lo .. "-" .. prev)
            lo = nil
        end
    end
    if lo ~= nil then out_[#out_ + 1] = (lo == prev) and tostring(lo) or (lo .. "-" .. prev) end
    return out_
end
for _, cls in ipairs({ "a", "c", "d", "l", "p", "s", "u", "w", "x", "g" }) do
    local ok, r = pcall(ranges, "%" .. cls)
    if not ok then out("class %" .. cls .. " ERR " .. tostring(r))
    else
        out("class %" .. cls .. " count=" .. #r)
        for k = 1, #r, 120 do out("class %" .. cls .. " ranges " .. table.concat(r, " ", k, math.min(k + 119, #r))) end
    end
end
-- the complement classes, set forms and the dot, on a sample
for _, pat in ipairs({ "%A", "%D", "%S", "%W", "[%a]", "[%d]", "[^%a]", "[%w_]", ".", "[a-z]", "[A-Z]", "%z", "[%s]" }) do
    local ok, r = pcall(ranges, pat)
    if not ok then out("pat " .. pat .. " ERR " .. tostring(r))
    else out("pat " .. pat .. " count=" .. #r .. " first=" .. table.concat(r, " ", 1, math.min(8, #r))) end
end
