-- context: menu
-- Stock side of the stock-unit-tests oracle (task UNIT-TESTS): runs unit_tests_body.lua (copied beside this file into the cache's Lua folder by the runner) on the stock client.
-- Run: python3 tools/parity/unit_tests/run_stock.py        (the runner starts the client in debug mode, silenced, behind the resource guard and the client lock)
local reader = getFileReader("unit_tests_body.lua", false)
local lines = {}
while true do local line = reader:readLine() if line == nil then break end lines[#lines + 1] = line end
reader:close()
P.in_game = P.world
local run = loadstring(table.concat(lines, "\n"), "unit_tests_body")()
run(P, {})
