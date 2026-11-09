-- Experiment: the body-location matrix the shipped Lua builds (spec/render/models-assembly.md MA3): size, hide, alternate and exclusive pair counts of the Human group,
-- the location ids in index order, and the attached-item group size.
local emit = ...
local ok, err = pcall(function()
    local g = BodyLocations.getGroup("Human")
    local n = g:size()
    local hide, alt, excl, multi = 0, 0, 0, 0
    local ids = {}
    for i = 0, n - 1 do
        local li = g:getLocationByIndex(i)
        ids[#ids + 1] = tostring(li:getId())
        if li:isMultiItem() then multi = multi + 1 end
        for j = 0, n - 1 do
            local idI, idJ = li:getId(), g:getLocationByIndex(j):getId()
            if g:isHideModel(idI, idJ) then hide = hide + 1 end
            if g:isAltModel(idI, idJ) then alt = alt + 1 end
            if g:isExclusive(idI, idJ) then excl = excl + 1 end
        end
    end
    emit(string.format("human locations=%d hide=%d alt=%d exclusive=%d multi=%d", n, hide, alt, excl, multi))
    emit("ids " .. table.concat(ids, ","))
end)
if not ok then emit("ERR " .. tostring(err)) end
local ok2, err2 = pcall(function()
    local a = AttachedLocations.getGroup("Human")
    local names = {}
    for i = 0, a:size() - 1 do
        local loc = a:getLocationByIndex(i)
        names[#names + 1] = tostring(loc:getId()) .. ":" .. tostring(loc:getAttachmentName())
    end
    emit(string.format("attached locations=%d", a:size()))
    emit("attached " .. table.concat(names, ","))
end)
if not ok2 then emit("ERR2 " .. tostring(err2)) end
