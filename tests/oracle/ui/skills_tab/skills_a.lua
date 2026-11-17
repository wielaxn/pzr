-- context: menu
-- Stock side of the Skills and Info tab oracle (task SKILLS-TAB), description carpenter: runs skills_body.lua (copied beside this file into the cache's Lua folder by the
-- runner) on the stock client. Run: python3 tools/oracle/ui_oracle.py --accept-tos --label skills --script tests/oracle/ui/skills_tab/skills_a.lua
local reader = getFileReader("skills_body.lua", false)
local lines = {}
while true do local line = reader:readLine() if line == nil then break end lines[#lines + 1] = line end
reader:close()
P.in_game = P.world
local run = loadstring(table.concat(lines, "\n"), "skills_body")()
run(P, { name = "carpenter", profession = "Carpenter", later = { { "Woodwork", 700 }, { "Cooking", 100 }, { "Aiming", 80 } } })
