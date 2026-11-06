-- pzr engine script (written for this project; not game material)

local take_native_name, RUNTIME, SCRIPT = ...
local debug, xpcall, newproxy = debug, xpcall, newproxy
local getinfo = debug.getinfo
local type, tostring, getmetatable, setmetatable = type, tostring, getmetatable, setmetatable
local select, ipairs, pairs = select, ipairs, pairs
local real_error, real_assert, real_resume = error, assert, coroutine.resume
local sub, concat, find, match = string.sub, table.concat, string.find, string.match
local libraries = { _G, string, table, math, os, coroutine }

local SUFFIX = " " .. RUNTIME
-- Errors the VM raises end in the name of the Java exception class the original throws for them.
local VM_CLASSES = {
  RUNTIME,
  "java.lang.ClassCastException",
  "java.lang.NullPointerException",
  "java.lang.StringIndexOutOfBoundsException",
}
local MAX_FRAMES = 100
local COROUTINE_MESSAGE = "Internal Kahlua error - coroutine changed in pcall"
-- What the original raises in the protected call of a function whose last action was a failed resume.
local NULL_CLOSURE = 'Cannot read field "prototype" because "closure" is null java.lang.NullPointerException'
local NULL_POINTER_CLASS = "java.lang.NullPointerException"
local UNKNOWN_NAME = "?"
local NO_NAME = "null"  -- what the original prints for a function without a name

local known_names = { [real_error] = "error", [real_assert] = "assert", [real_resume] = "coroutine.resume" }

-- The name the original gives an engine function: the coroutine library's functions carry their library.
local function name_of_function(func)
  if known_names[func] then return known_names[func] end
  for _, library in ipairs(libraries) do
    for name, value in pairs(library) do
      if value == func and type(name) == "string" then
        return library == coroutine and "coroutine." .. name or name
      end
    end
  end
end

-- The text of an exception made from `value`: a whole number carries ".0", a table shows only its address.
local function exception_text(value)
  local text = tostring(value)
  if type(value) == "number" and find(text, "^-?%d+$") then return text .. ".0" end
  if type(value) == "table" then return match(text, "^table 0x%x+") or text end
  if type(value) == "function" then return name_of_function(value) or text end
  return text
end

local texts = setmetatable({}, { __mode = "k" })
local exception_prototype = newproxy(true)
getmetatable(exception_prototype).__tostring = function(exception) return texts[exception] end

local function new_exception(class, text)
  local exception = newproxy(exception_prototype)
  texts[exception] = class .. ": " .. text
  return exception
end

-- The exception class a VM error text ends in, or nil when it carries none.
local function suffix_class(text)
  if type(text) ~= "string" then return nil end
  for _, class in ipairs(VM_CLASSES) do
    local length = #class + 1
    if #text >= length and sub(text, -length) == " " .. class then return class end
  end
end

local function has_suffix(text)
  return suffix_class(text) ~= nil
end

local function without_suffix(text)
  local class = suffix_class(text)
  if class then return sub(text, 1, -#class - 2) end
  return text
end

-- The frames from `first` outwards, innermost first, up to the protected call that catches the error.
local function collect_frames(thread, first)
  local frames = {}
  for level = first, first + MAX_FRAMES do
    local info
    if thread then info = getinfo(thread, level, "fnSl") else info = getinfo(level, "fnSl") end
    if not info then break end
    if info.func == xpcall then
      -- The protected call that catches ends the list; a protected call that just returned (the error was raised
      -- by its return) is the first entry and is shown through its Lua wrapper.
      if #frames > 0 then break end
    else
      frames[#frames + 1] = info
    end
  end
  return frames
end

local function frame_line(info, engine_name)
  if info.what ~= "C" and known_names[info.func] then  -- an engine function written in Lua
    return "at " .. known_names[info.func] .. "\n"
  end
  if info.what == "C" then
    return "at " .. (known_names[info.func] or info.name or engine_name or name_of_function(info.func) or UNKNOWN_NAME) .. "\n"
  end
  local line = info.currentline >= 0 and info.currentline or info.linedefined
  return "at " .. (info.gamename or (info.what == "main" and info.short_src) or NO_NAME) .. ":" .. line .. "\n"
end

-- One line per frame, innermost first. `engine_name` names the innermost frame when it is an engine function.
local function traceback_text(frames, thrower, engine_name)
  local lines = {}
  if thrower == "assert" then lines[1] = "at error\n" end
  for position, info in ipairs(frames) do
    lines[#lines + 1] = frame_line(info, position == 1 and engine_name or nil)
  end
  return concat(lines)
end

local function thrower_of(top)
  if top and top.func == real_error then return "error" end
  if top and top.func == real_assert then return "assert" end
  return "other"
end

local pending_level = false
local current_target
local error_with_level  -- `error` as scripts see it, defined below

-- True when `func` is what the innermost protected call was aimed at (the wrapped `error` stands for the real one).
local function is_target(func)
  return func == current_target or (current_target == error_with_level and func == real_error)
end
local last_trace, last_thrower, last_direct_name = "", "other", nil

-- Runs at the point of the error, while the stack is still there. Leaves its findings for `failure`.
local function handler(err)
  local engine_name = take_native_name()
  local frames = collect_frames(nil, 3)
  local top = frames[1]
  local thrower = thrower_of(top)
  local direct = top ~= nil and #frames == 1 and top.what == "C" and is_target(top.func)
    and (engine_name ~= nil or name_of_function(top.func) ~= nil)
  -- `pcall(coroutine.resume, ...)`: the resume that failed was called by its Lua wrapper, which is the target.
  if not direct and top ~= nil and top.func == real_resume and #frames == 2 and is_target(frames[2].func) then
    direct = true
  end
  last_thrower = thrower
  last_direct_name = nil
  if direct then
    last_direct_name = engine_name or name_of_function(top.func) or UNKNOWN_NAME
    last_trace = "at " .. last_direct_name .. "\n"
  else
    last_trace = traceback_text(frames, thrower, engine_name)
  end
  if thrower == "error" and pending_level ~= false then
    last_trace = tostring(pending_level) .. last_trace
  end
  pending_level = false
  if thrower == "error" and err == NULL_CLOSURE then  -- raised for a failed resume called last: no frames
    last_thrower, last_trace = "null pointer", ""
  end
  return err
end

local function failure(err)
  local thrower, direct_name = last_thrower, last_direct_name
  if thrower == "null pointer" then
    return false, err, "", new_exception(NULL_POINTER_CLASS, without_suffix(err))
  end
  if err == COROUTINE_MESSAGE then  -- raised by the coroutine library: a script exception, no class suffix
    return false, err, last_trace, new_exception(SCRIPT, err)
  end
  if direct_name then
    local class, text = SCRIPT, exception_text(err)
    if thrower == "other" then class, text = RUNTIME, without_suffix(tostring(err)) end
    local message = class .. " " .. text .. " in " .. direct_name
    return false, message .. SUFFIX, last_trace, new_exception(RUNTIME, message)
  end
  if thrower ~= "other" then return false, err, last_trace, new_exception(SCRIPT, exception_text(err)) end
  if type(err) == "string" and not has_suffix(err) then err = err .. SUFFIX end
  return false, err, last_trace, new_exception(suffix_class(err) or RUNTIME, without_suffix(tostring(err)))
end

local function finish(outer_target, ok, ...)
  current_target = outer_target
  if ok then return ok, ... end
  return failure((...))
end

local function is_callable(value)
  local metatable = getmetatable(value)
  return type(metatable) == "table" and metatable.__call ~= nil
end

local function not_callable(value)
  local message = value == nil and "tried to call nil" or "tried to call a non-function"
  return false, message .. SUFFIX, "", new_exception(RUNTIME, message)
end

local function pcall_with_report(target, ...)
  if type(target) == "function" or is_callable(target) then
    local outer_target = current_target
    current_target = target
    return finish(outer_target, xpcall(target, handler, ...))
  end
  return not_callable(target)
end

pcall = pcall_with_report
known_names[pcall_with_report] = "pcall"

-- `error` is only wrapped to remember the level argument (the traceback text starts with it).
function error_with_level(...)
  local level = select(2, ...)
  pending_level = type(level) == "number" and level
  return real_error(...)
end
error = error_with_level

local function resume_result(thread, called_last, ok, ...)
  if ok then return ok, ... end
  local engine_name = take_native_name()
  local frames = collect_frames(thread, 0)
  local top = frames[1]
  local message = without_suffix((...))
  -- A resume that was the last action of a function a protected call called does not return a failure: it
  -- raises a null-pointer error in that call (the VM rule of patch 0040, seen through this wrapper).
  -- (A coroutine that died of an error a native function raised is left to the VM: the protected call it spoiled
  -- raises when it returns.)
  if called_last and message ~= COROUTINE_MESSAGE then real_error(NULL_CLOSURE, 0) end
  return false, message, traceback_text(frames, thrower_of(top), engine_name)
end

local function resume_with_report(...)
  -- The wrapper hides the function's name from the VM's message about a missing argument.
  if select("#", ...) == 0 then real_error("missing argument #1 to 'resume'" .. SUFFIX, 0) end
  local caller = getinfo(2, "f")
  return resume_result((...), caller ~= nil and caller.func == xpcall, real_resume(...))
end
coroutine.resume = resume_with_report
known_names[resume_with_report] = "coroutine.resume"

return texts
