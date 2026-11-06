-- ms2: which stock items carry the tag that makes an attached item light
local all = getScriptManager():getAllItems()
local n, with = 0, {}
for i = 0, all:size() - 1 do
  local full = all:get(i):getFullName()
  local ok, it = pcall(instanceItem, full)
  if ok and it then
    n = n + 1
    local okt, has = pcall(function() return it:hasTag(ItemTag.LIGHT_WHEN_ATTACHED) end)
    if okt and has then with[#with + 1] = full end
  end
end
ctx.emit({kind="tagscan", items=n, with=with})
ctx.emit({kind="ms2_done"})
