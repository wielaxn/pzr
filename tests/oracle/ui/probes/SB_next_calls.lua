-- context: menu
-- The engine calls the new-game screens make at the map screen: the census phase marks bracket the choice of the Custom Sandbox panel, the click on NEXT and the press of NEXT on the map screen.
-- Rows: census (P.phase). Run with --census. Public Lua API only.
P.wait(60)
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
P.wait(30)
P.phase("before_panel")
local panel = solo.panels[5]
P.mouse(panel:getAbsoluteX() + 100, panel:getAbsoluteY() + 100)
P.wait(10)
P.click(1)
P.wait(20)
P.phase("panel_chosen")
solo:clickPlay()
P.wait(40)
P.phase("on_map_screen")
MapSpawnSelect.instance:onOptionMouseDown({ internal = "NEXT" })
P.wait(40)
P.phase("after_map_next")
