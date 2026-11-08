-- pzr engine script (written for this project; not game material)
-- The loading half of the boot, in Lua so that module results live inside the VM. Called once with three host
-- functions: find(name) gives the index of the file a module name stands for (nil when there is none), run(index)
-- compiles and runs that file (errors are logged by the host, never raised) and gives back what the file returned,
-- missing(name) logs a failed require.
-- Returns require and load_index. A file runs once, however it is reached.
local find, run, missing = ...
local results, started = {}, {}
local function load_index(index)
  if not started[index] then
    started[index] = true
    results[index] = run(index)
  end
  return results[index]
end
local function require_module(name)
  local index = find(name)
  if index == nil then
    missing(name)
    return
  end
  local result = load_index(index)
  if result == nil then return true end
  return result
end
return require_module, load_index
