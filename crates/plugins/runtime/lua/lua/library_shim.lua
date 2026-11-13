-- pzr engine script (written for this project; not game material)
-- Library-surface shim (our own code). Makes the VM's standard library look like the game's: removes what the game's VM
-- lacks and adds the members its Java side provides. Runs after the game's stdlib file and before any other Lua.
-- Source of the lists: docs/plans/spikes/lua-vm-probe.md (shim list item 6) and spec/lua-api/boot-globals.md (B1, B2): the
-- global names after the boot are exactly the golden's, so every other global of the VM (the LuaJIT additions) goes.
-- Numbers have a metatable in the game: `getmetatable(1)` is a table and indexing a number finds nothing instead of
-- failing (VM probe, shim list item 6). It needs `debug`, so it goes first.
debug.setmetatable(0, { __index = {} })
-- Booleans index the same way (VM error probe, error-texts spec X3: `(true).x` is nil).
debug.setmetatable(true, { __index = {} })
for _, name in ipairs {
  "io", "debug", "package", "module", "bit", "jit", "ffi",
  "load", "loadfile", "dofile", "next", "xpcall", "gcinfo", "newproxy",
} do
  _G[name] = nil
end
for _, name in ipairs { "clock", "getenv", "exit", "remove", "rename", "execute", "tmpname", "setlocale" } do
  os[name] = nil
end
math.random, math.randomseed, math.mod = nil, nil, nil
-- (`move` and `isyieldable` are LuaJIT's 5.2 additions: the game's table and coroutine libraries lack them.)
for _, name in ipairs { "getn", "maxn", "foreach", "foreachi", "setn", "new", "clear", "move" } do table[name] = nil end
coroutine.isyieldable = nil
string.gfind, string.dump = nil, nil
-- The game's string and coroutine library tables carry an `__index` key (VM probe, "libs: string extras",
-- "libs: coroutine extras"). Its value was not recorded; the table itself is the usual one (QUESTIONS lua.vm.libkeys.001).
string.__index = string
coroutine.__index = coroutine
-- Members the game's Java side adds (names from the VM probe note; simple stand-ins so presence checks pass).
function string.contains(s, sub) return string.find(s, sub, 1, true) ~= nil end
function string.trim(s) return (string.gsub(s, "^%s*(.-)%s*$", "%1")) end
function string.split(s, sep)
  local out, from = {}, 1
  while true do
    local a, b = string.find(s, sep, from, true)
    if not a then out[#out + 1] = string.sub(s, from) return out end
    out[#out + 1] = string.sub(s, from, a - 1)
    from = b + 1
  end
end
function table.isempty(t) return rawequal(t, nil) or not pairs(t)(t) end
function table.newarray() return {} end
function table.wipe(t) for k in pairs(t) do t[k] = nil end return t end
function math.clamp(v, lo, hi) if v < lo then return lo elseif v > hi then return hi end return v end
function math.sign(v) if v > 0 then return 1 elseif v < 0 then return -1 end return 0 end
-- The math and string members below are listed by the VM probe ("libs: math extras", "libs: string extras") with their
-- names only; what they do was not recorded (QUESTIONS lua.vm.libkeys.001). They do what their names say.
function math.isBetweenInclusive(v, low, high) return v >= low and v <= high end
function math.length2sq(x, y) return x * x + y * y end
function math.length2(x, y) return math.sqrt(x * x + y * y) end
function math.rangesOverlap(low_a, high_a, low_b, high_b) return low_a <= high_b and low_b <= high_a end
function string.sort(a, b) return a > b end
-- `math.fmod` and `math.ldexp` are not the C functions (spec lua-vm/math-functions.md, M4 and M5, measured on all 180 pairs
-- each): `fmod(x, y)` is `x - y * trunc(x / y)` in doubles, and `ldexp(x, e)` is `x * (1 << e)` with `e` cut to an integer
-- and the shift done in 32-bit arithmetic (the count modulo 32, the result a signed 32-bit integer).
do
  local floor, ceil, huge = math.floor, math.ceil, math.huge
  local SIGNED_BIT = 2147483648
  function math.fmod(x, y)
    local quotient = x / y
    local whole = quotient >= 0 and floor(quotient) or ceil(quotient)
    return x - y * whole
  end
  local function cut_to_integer(e)
    if e ~= e then return 0 end
    if e >= SIGNED_BIT then return SIGNED_BIT - 1 end
    if e <= -SIGNED_BIT then return -SIGNED_BIT end
    return e >= 0 and floor(e) or ceil(e)
  end
  function math.ldexp(x, e)
    local count = cut_to_integer(e)
    count = count - 32 * floor(count / 32)
    local factor = count == 31 and -SIGNED_BIT or 2 ^ count
    return x * factor
  end
end
