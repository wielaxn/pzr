-- pzr engine script (written for this project; not game material)
local getinfo = debug.getinfo
local ENGINE_CHUNK = 'ENGINE_CHUNK_NAME'
local function is_script_function(func)
  local info = getinfo(func, 'S')
  return info.what == 'Lua' and info.source ~= ENGINE_CHUNK
end
return function()
  local out = {}
  for name, value in pairs(_G) do
    if type(name) == 'string' and type(value) == 'function' and is_script_function(value) then
      out[#out + 1] = name
    end
  end
  return out
end
