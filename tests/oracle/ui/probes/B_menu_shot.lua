-- context: menu
-- The main menu as it stands after the first frames, and the same frame with the menu screen hidden (the engine's own background alone), for the
-- picture comparison of the harness ui_draw (interface step U2): the interface layer is what the first picture has over the second.
P.wait(180)
P.shot("main_menu")
MainScreen.instance:setVisible(false)
P.wait(1)
P.shot("main_menu_background")
MainScreen.instance:setVisible(true)
P.wait(5)
