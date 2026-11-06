-- pzr engine script (written for this project; not game material)
local function count(...) return select('#', ...) end
local seen
-- A coroutine that died of a native function's error spoils the protected call nearest to the
-- resume (and the host's call): the values are carried out through `seen`.
pcall(function() pcall(function()
  local script = coroutine.create(function() error('x') end)
  local vm_error = coroutine.create(function() local t; return t.x end)
  local bridge = coroutine.create(function() local v = ArrayList.new():get('1') return v end)
  local a, b, c = coroutine.resume(script)
  local d, e, f = coroutine.resume(vm_error)
  local g, h, i = coroutine.resume(bridge)
  seen = { count(pcall(coroutine.create, error)), b, c, e, f, h, i }
end) end)
return unpack(seen)
