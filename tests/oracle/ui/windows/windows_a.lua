-- context: menu
-- Stock side of the window sweep oracle (task WINDOW-SWEEP): runs windows_body.lua (copied beside this file into the cache's Lua folder by the runner) on the stock client.
-- Run: python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label windows --script tests/oracle/ui/windows/windows_a.lua
local reader = getFileReader("windows_body.lua", false)
local lines = {}
while true do local line = reader:readLine() if line == nil then break end lines[#lines + 1] = line end
reader:close()
P.in_game = P.world
local run = loadstring(table.concat(lines, "\n"), "windows_body")()
run(P, { name = "carpenter", profession = "Carpenter" })
