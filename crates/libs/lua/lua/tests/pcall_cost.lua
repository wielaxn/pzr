-- pzr engine script (written for this project; not game material)
local state = { 0 }
local function f(a) state[1] = state[1] + a return state[1] end
local handler = function(e) return e end
local clock = os.clock
local best = math.huge
for round = 1, 7 do
  local start = clock()
  local sum = 0
  for i = 1, 1000000 do
    local ok, v = CALL
    sum = sum + v
  end
  local elapsed = clock() - start
  if elapsed < best then best = elapsed end
end
return best * 1000
