# Call census of the interface Lua: the engine names it calls, per screen

Ledger ids: ui.census.*. Tier: exact for names, statistical for counts. Pinned build: 42.22. Provenance: spec/PROVENANCE.md, entry spec/ui/call-census.md.

## How it was taken

The stock client ran under the oracle (`tools/oracle/ui_oracle.py --census`, mod `tools/oracle_mod/client_mods/pzr_ui`, scripts `tests/oracle/ui/census_menu.lua` and `census_world.lua`, run s3-census-20261108T043843Z-ed5c15 s4-census-20261108T044208Z-104541 s5-census-20261108T050335Z-be7a90): at load the mod replaces every function in the instance-method tables of all exposed classes, in the class tables, among the global functions, in the string, table, math and os libraries, and the Lua callbacks the engine invokes on interface tables (a defined list of names on every global table with a type name), by a wrapper that counts the call and records the kinds of the first calls' arguments; every event gets a counting listener. A scripted visit (real mouse and keyboard events through the display) goes through the main menu, the options screen with each of its seven pages, the new-game screens, the loading of the world, the HUD, the inventory with a tooltip, a context menu, a drag, equipment, the crafting window, the health and character windows (five views), the world map, a dialog, the pause menu and walking. The visit was run three times (the world differs a little between runs: 1,601, 1,593 and 1,434 engine names in single runs); the table is the union of the three, and the counts per frame are the sums of calls over the sums of frames. The counts of each stretch are written when the next begins. The wrappers did not change the frame rate (60 frames per second in the HUD with them, 60 without: baseline probes fps_menu and fps_world), so counts per frame are the counts of an unwrapped game.

Limits. (1) Base functions of the Lua language (pairs, ipairs, type, tostring, pcall, select, setmetatable and the like) are not wrapped, because wrapping them changes behaviour; they are used by every file. (2) A name the shipped Lua copied into a local before the mod loaded is not seen; the mod loads after every shipped file, so only such copies made at load time are missed. (3) A method is counted under the class of the receiver, not the class that declares it. (4) The Lua callbacks are counted whenever they run, including calls from one Lua function to another (the engine's own calls and Lua calling Lua are not told apart). (5) The probe mod's own file output and polling calls are left out. (6) Only these screens were visited; screens not listed (multiplayer, mods, workshop, challenges, the many debug windows, radio and vehicle windows, controller menus) are not in the table; the static name list of the shipped Lua (`tests/oracle/ui/static_census.py`, 591 global function names and 4,442 method names that some class has, over 1,101 client and shared files) bounds what else could be called.

## Screens measured

| phase | frames | wall ms | engine names called | engine calls per frame |
|---|---|---|---|---|
| menu_idle | 1458 | 24439 | 48 | 379 |
| menu_hover | 749 | 12528 | 50 | 383 |
| options_open | 441 | 7362 | 218 | 1368 |
| options_page_1 | 546 | 9125 | 60 | 1471 |
| options_page_2 | 546 | 9117 | 68 | 1788 |
| options_page_3 | 545 | 9099 | 60 | 1174 |
| options_page_4 | 545 | 9131 | 56 | 2262 |
| options_page_5 | 546 | 9117 | 60 | 816 |
| options_page_6 | 545 | 9117 | 66 | 2553 |
| options_page_7 | 545 | 9108 | 55 | 490 |
| options_close | 442 | 7363 | 73 | 411 |
| menu_after_options | 369 | 6171 | 48 | 379 |
| newgame_start | 3 | 203 | 146 | 4690 |
| screen_spawn | 180 | 3035 | 89 | 2273 |
| screen_occupation | 180 | 3014 | 153 | 4094 |
| screen_appearance | 180 | 107779 | 896 | 6726 |
| world_boot | 1263 | 22113 | 308 | 1155 |
| hud_idle | 1092 | 18292 | 188 | 939 |
| hud_mouse_world | 381 | 6375 | 183 | 952 |
| inventory_open | 732 | 12279 | 188 | 936 |
| inventory_hover_tooltip | 463 | 7792 | 176 | 928 |
| inventory_context_menu | 708 | 11833 | 221 | 934 |
| world_context_menu | 757 | 12645 | 215 | 940 |
| inventory_drag | 569 | 9515 | 191 | 965 |
| equipment | 725 | 12110 | 204 | 947 |
| window_drag | 336 | 5642 | 324 | 1559 |
| crafting_open | 1234 | 20921 | 556 | 5883 |
| crafting_close | 424 | 7118 | 430 | 2745 |
| health_open | 872 | 14569 | 452 | 1715 |
| charinfo_view_1 | 636 | 10635 | 324 | 1750 |
| charinfo_view_2 | 634 | 10613 | 315 | 3013 |
| charinfo_view_3 | 636 | 10614 | 296 | 1680 |
| charinfo_view_4 | 635 | 10604 | 302 | 2070 |
| charinfo_view_5 | 636 | 10618 | 294 | 2030 |
| charinfo_close | 425 | 7095 | 331 | 1865 |
| map_open | 1221 | 20619 | 471 | 2109 |
| map_interact | 470 | 7879 | 309 | 2205 |
| map_close | 424 | 7098 | 320 | 2205 |
| dialog | 822 | 13718 | 323 | 2238 |
| text_entry | 682 | 11399 | 356 | 2249 |
| pause_menu | 1032 | 17216 | 367 | 882 |
| walk | 829 | 13828 | 99 | 349 |
| hud_idle_end | 546 | 9104 | 87 | 330 |

Distinct names called on at least one screen: 2438. Status: `impl` = a hand-written implementation exists in the Lua host today; `list` = the name is in the server-context list (a placeholder that logs and returns nothing); `new` = not in that list (client context only, or a class the dedicated server does not expose); `lua` = a Lua library function or a Lua callback (no engine class). Columns: group (M instance method of the receiver's class, S class-table function, G global function, L library, C Lua callback the engine invokes), class, name, screens (number of measured screens, of 43), highest calls per frame on any screen, status.

14 global functions that the shipped Lua itself defines were also called by the wrappers; they are not engine names and are left out of the tables.

| group | status | names |
|---|---|---|
| C | lua | 745 |
| G | list | 85 |
| L | lua | 29 |
| M | impl | 24 |
| M | list | 1419 |
| S | list | 136 |

Named in a specification: none 297, other 365, ui 1002 of the engine names (`ui` = in a file of spec/ui, `other` = only in another spec or design document, `none` = in no specification; the `none` names are mostly getters of the simulation that the HUD reads, whose behaviour the simulation specs describe by concept).

## Lua callbacks the engine invokes (745 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| C | ISUIElement | update | 43 | HLMN | 4770.39 | lua | ui |
| C | ISLabel | update | 43 | HLMN | 1718.81 | lua | ui |
| C | ISPanel | update | 43 | HLMN | 1289.53 | lua | ui |
| C | ISButton | update | 43 | HLMN | 1060.44 | lua | ui |
| C | ISComboBox | update | 43 | HLMN | 434.14 | lua | ui |
| C | ISPanelJoypad | update | 43 | HLMN | 370.03 | lua | ui |
| C | ISTickBox | update | 43 | HLMN | 326.78 | lua | ui |
| C | ISScrollBar | update | 43 | HLMN | 173.00 | lua | ui |
| C | ISUISprite | update | 43 | HLMN | 115.33 | lua | ui |
| C | ISRichTextPanel | update | 43 | HLMN | 115.33 | lua | ui |
| C | ISUIElement | render | 43 | HLMN | 104.00 | lua | ui |
| C | ISUIElement | onResize | 43 | HLMN | 98.81 | lua | ui |
| C | ISUISprite | onResize | 43 | HLMN | 86.50 | lua | ui |
| C | CharacterJoypadBindingUIRow | update | 43 | HLMN | 86.50 | lua | ui |
| C | ISScrollingListBox | update | 43 | HLMN | 86.50 | lua | ui |
| C | ISButton | prerender | 43 | HLMN | 86.00 | lua | ui |
| C | ISButton | render | 43 | HLMN | 86.00 | lua | ui |
| C | ISPanel | prerender | 43 | HLMN | 41.10 | lua | ui |
| C | ISSliderPanel | update | 43 | HLMN | 33.64 | lua | ui |
| C | ISVolumeControl | update | 43 | HLMN | 19.22 | lua | ui |
| C | JoypadControllerData | update | 43 | HLMN | 16.00 | lua | ui |
| C | ISMegaVolumeControl | update | 43 | HLMN | 9.61 | lua | ui |
| C | MainScreen | update | 43 | HLMN | 4.82 | lua | ui |
| C | ISTabPanel | update | 43 | HLMN | 4.81 | lua | ui |
| C | ISUI3DModel | update | 43 | HLMN | 4.81 | lua | ui |
| C | ISControllerTestPanel | update | 43 | HLMN | 4.81 | lua | ui |
| C | ISControllerBindingsEditorPanel | update | 43 | HLMN | 4.81 | lua | ui |
| C | ISVolumeIndicator | update | 43 | HLMN | 4.81 | lua | ui |
| C | MainOptions | update | 43 | HLMN | 4.81 | lua | ui |
| C | ISPanel | onResize | 43 | HLMN | 3.13 | lua | ui |
| C | ISPanel | render | 41 | HLMN | 33.00 | lua | ui |
| C | ISUIElement | prerender | 38 | HLMN | 19.00 | lua | ui |
| C | ISPanelJoypad | prerender | 38 | HLMN | 5.65 | lua | ui |
| C | ISLabel | onResize | 34 | HLMN | 10.51 | lua | ui |
| C | ISTabPanel | prerender | 34 | HLM | 1.66 | lua | ui |
| C | ISTabPanel | render | 34 | HLM | 1.66 | lua | ui |
| C | ISLabel | prerender | 33 | HMN | 94.00 | lua | ui |
| C | ISLabel | render | 33 | HMN | 94.00 | lua | ui |
| C | ISProgressBar | update | 31 | HMN | 4.81 | lua | ui |
| C | ISPanelJoypad | onResize | 30 | HLN | 4.92 | lua | ui |
| C | ISButton | onResize | 30 | HLMN | 0.81 | lua | ui |
| C | ISPanelJoypad | render | 29 | HMN | 6.00 | lua | ui |
| C | ISScrollBar | prerender | 28 | HMN | 5.00 | lua | ui |
| C | ISScrollBar | render | 28 | HMN | 5.00 | lua | ui |
| C | ISImage | update | 27 | HL | 2.80 | lua | ui |
| C | ISGradientBar | update | 27 | HL | 2.21 | lua | ui |
| C | ISResizeWidget | update | 27 | HL | 1.98 | lua | ui |
| C | ISResizableButton | update | 27 | HL | 0.68 | lua | ui |
| C | ISBodyPartPanel | update | 27 | HL | 0.51 | lua | ui |
| C | ISInventoryPane | update | 27 | HL | 0.34 | lua | ui |
| C | ISCollapsableWindowJoypad | update | 27 | HL | 0.34 | lua | ui |
| C | ISInventoryPage | update | 27 | HL | 0.34 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | update | 27 | HL | 0.34 | lua | ui |
| C | ISCollapsableWindow | update | 27 | HL | 0.32 | lua | ui |
| C | ISContextMenu | update | 27 | HL | 0.17 | lua | ui |
| C | ISHotbar | update | 27 | HL | 0.17 | lua | ui |
| C | ISInventoryWindowContainerControls | update | 27 | HL | 0.17 | lua | ui |
| C | ISButtonPrompt | update | 27 | HL | 0.17 | lua | ui |
| C | ISDesignationZonePanel | update | 27 | HL | 0.17 | lua | ui |
| C | ISEquippedItem | update | 27 | HL | 0.17 | lua | ui |
| C | ISMoveablesIconPopup | update | 27 | HL | 0.17 | lua | ui |
| C | ISLootWindowContainerControls | update | 27 | HL | 0.17 | lua | ui |
| C | WaterMarkUI | update | 27 | HL | 0.17 | lua | ui |
| C | ISMoveablesIconToolTip | update | 27 | HL | 0.17 | lua | ui |
| C | SurvivalGuide | update | 27 | HL | 0.17 | lua | ui |
| C | ISCharacterInfo | update | 27 | HL | 0.17 | lua | ui |
| C | ISCharacterInfoWindow | update | 27 | HL | 0.17 | lua | ui |
| C | ISCharacterProtection | update | 27 | HL | 0.17 | lua | ui |
| C | ISCharacterScreen | update | 27 | HL | 0.17 | lua | ui |
| C | ISCharacterScreenAvatar | update | 27 | HL | 0.17 | lua | ui |
| C | ISClothingInsPanel | update | 27 | HL | 0.17 | lua | ui |
| C | ISHealthPanel | update | 27 | HL | 0.17 | lua | ui |
| C | ISNewHealthPanel | update | 27 | HL | 0.17 | lua | ui |
| C | ISHealthBodyPartPanel | update | 27 | HL | 0.17 | lua | ui |
| C | ISHealthBodyPartListBox | update | 27 | HL | 0.17 | lua | ui |
| C | ISLootWindowContainerControls | onResize | 27 | HL | 0.12 | lua | ui |
| C | ISTickBox | prerender | 25 | HMN | 17.00 | lua | ui |
| C | ISTickBox | render | 25 | HMN | 17.00 | lua | ui |
| C | ISImage | prerender | 25 | HL | 12.02 | lua | ui |
| C | ISImage | render | 25 | HL | 12.02 | lua | ui |
| C | ISInventoryPage | prerender | 25 | HL | 2.00 | lua | ui |
| C | ISInventoryPage | render | 25 | HL | 2.00 | lua | ui |
| C | ISCollapsableWindow | prerender | 25 | HL | 1.91 | lua | ui |
| C | ISCollapsableWindow | render | 25 | HL | 1.91 | lua | ui |
| C | ISHotbar | prerender | 25 | HL | 1.00 | lua | ui |
| C | ISButtonPrompt | prerender | 25 | HL | 1.00 | lua | ui |
| C | ISEquippedItem | prerender | 25 | HL | 1.00 | lua | ui |
| C | WaterMarkUI | prerender | 25 | HL | 1.00 | lua | ui |
| C | ISCharacterInfoWindow | prerender | 25 | HL | 1.00 | lua | ui |
| C | ISHotbar | render | 25 | HL | 1.00 | lua | ui |
| C | ISButtonPrompt | render | 25 | HL | 1.00 | lua | ui |
| C | ISEquippedItem | render | 25 | HL | 1.00 | lua | ui |
| C | WaterMarkUI | render | 25 | HL | 1.00 | lua | ui |
| C | ISCharacterInfoWindow | render | 25 | HL | 1.00 | lua | ui |
| C | ISComboBox | prerender | 23 | HMN | 21.00 | lua | ui |
| C | ISComboBox | render | 23 | HMN | 21.00 | lua | ui |
| C | ISScrollBar | onResize | 20 | HLN | 4.92 | lua | ui |
| C | MainScreen | prerender | 19 | HMN | 1.15 | lua | ui |
| C | MainScreen | render | 19 | HMN | 1.15 | lua | ui |
| C | ISScrollingListBox | prerender | 18 | HN | 5.00 | lua | ui |
| C | ISScrollingListBox | render | 18 | HN | 5.00 | lua | ui |
| C | ISTextEntryBox | prerender | 18 | HN | 2.00 | lua | ui |
| C | ISTextEntryBox | render | 18 | HN | 2.00 | lua | ui |
| C | ISRect | update | 16 | MN | 24.03 | lua | ui |
| C | BaseServerSettingsPanel | update | 16 | MN | 14.42 | lua | ui |
| C | ISButton | onMouseMoveOutside | 16 | HMN | 6.55 | lua | ui |
| C | ISMPButton | update | 16 | MN | 4.81 | lua | ui |
| C | ISMPScreenShading | update | 16 | MN | 4.81 | lua | ui |
| C | ISMPTabPanel | update | 16 | MN | 4.81 | lua | ui |
| C | BootstrapConnectPopup | update | 16 | MN | 4.81 | lua | ui |
| C | CharacterCreationAvatar | update | 16 | MN | 4.81 | lua | ui |
| C | CharacterCreationMain | update | 16 | MN | 4.81 | lua | ui |
| C | CharacterCreationMainCharacterPanel | update | 16 | MN | 4.81 | lua | ui |
| C | CharacterCreationMainPresetPanel | update | 16 | MN | 4.81 | lua | ui |
| C | CharacterCreationProfession | update | 16 | MN | 4.81 | lua | ui |
| C | ConnectToServer | update | 16 | MN | 4.81 | lua | ui |
| C | MapSpawnSelect | update | 16 | MN | 4.81 | lua | ui |
| C | MapSpawnSelectImage | update | 16 | MN | 4.81 | lua | ui |
| C | MapSpawnSelectListBox | update | 16 | MN | 4.81 | lua | ui |
| C | MapSpawnSelectInfoPanel | update | 16 | MN | 4.81 | lua | ui |
| C | MapSpawnSelectSeedPanel | update | 16 | MN | 4.81 | lua | ui |
| C | CoopOptionsScreen | update | 16 | MN | 4.81 | lua | ui |
| C | CoopOptionsScreenPanel | update | 16 | MN | 4.81 | lua | ui |
| C | CreditsScreen | update | 16 | MN | 4.81 | lua | ui |
| C | LoadGameScreen | update | 16 | MN | 4.81 | lua | ui |
| C | ModSelector | update | 16 | MN | 4.81 | lua | ui |
| C | ModInfoPanel | update | 16 | MN | 4.81 | lua | ui |
| C | ModListPresets | update | 16 | MN | 4.81 | lua | ui |
| C | MultiplayerUI | update | 16 | MN | 4.81 | lua | ui |
| C | NewGameScreen | update | 16 | MN | 4.81 | lua | ui |
| C | SandboxOptionsScreen | update | 16 | MN | 4.81 | lua | ui |
| C | ServerConnectPopup | update | 16 | MN | 4.81 | lua | ui |
| C | ServerSettingsScreen | update | 16 | MN | 4.81 | lua | ui |
| C | WorldSelect | update | 16 | MN | 4.81 | lua | ui |
| C | ISImage | onResize | 16 | HL | 2.18 | lua | ui |
| C | ISResizeWidget | prerender | 16 | H | 1.97 | lua | ui |
| C | ISResizeWidget | render | 16 | H | 1.97 | lua | ui |
| C | ISTableLayout | prerender | 15 | H | 2.73 | lua | ui |
| C | ISTableLayout | render | 15 | H | 2.73 | lua | ui |
| C | ISWidgetInput | prerender | 15 | H | 1.82 | lua | ui |
| C | ISWidgetInput | render | 15 | H | 1.82 | lua | ui |
| C | ISWidgetOutput | prerender | 15 | H | 1.21 | lua | ui |
| C | ISWidgetOutput | render | 15 | H | 1.21 | lua | ui |
| C | ISUI3DModel | prerender | 15 | HLN | 1.00 | lua | ui |
| C | ISRichTextPanel | prerender | 15 | HMN | 1.00 | lua | ui |
| C | ISUI3DModel | render | 15 | HLN | 1.00 | lua | ui |
| C | ISRichTextPanel | render | 15 | HMN | 1.00 | lua | ui |
| C | ISHandcraftWindow | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetTitleHeader | prerender | 15 | H | 0.91 | lua | ui |
| C | ISCraftRecipePanel | prerender | 15 | H | 0.91 | lua | ui |
| C | ISHandCraftPanel | prerender | 15 | H | 0.91 | lua | ui |
| C | ISRecipeScrollingListBox | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetHandCraftControl | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetIngredientsInputs | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeCategories | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeFilterPanel | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeListPanel | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipesPanel | prerender | 15 | H | 0.91 | lua | ui |
| C | ISHandcraftWindowHeader | prerender | 15 | H | 0.91 | lua | ui |
| C | ISProgressBar | prerender | 15 | H | 0.91 | lua | ui |
| C | ISWidgetTitleHeader | render | 15 | H | 0.91 | lua | ui |
| C | ISCraftRecipePanel | render | 15 | H | 0.91 | lua | ui |
| C | ISHandCraftPanel | render | 15 | H | 0.91 | lua | ui |
| C | ISRecipeScrollingListBox | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetHandCraftControl | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetIngredientsInputs | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeCategories | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeFilterPanel | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipeListPanel | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetRecipesPanel | render | 15 | H | 0.91 | lua | ui |
| C | ISHandcraftWindow | render | 15 | H | 0.91 | lua | ui |
| C | ISHandcraftWindowHeader | render | 15 | H | 0.91 | lua | ui |
| C | ISProgressBar | render | 15 | H | 0.91 | lua | ui |
| C | ISWidgetIngredientsOutputs | prerender | 15 | H | 0.61 | lua | ui |
| C | ISWidgetIngredientsOutputs | render | 15 | H | 0.61 | lua | ui |
| C | ISTableLayout | update | 15 | H | 0.46 | lua | ui |
| C | ISWidgetInput | onResize | 15 | H | 0.31 | lua | ui |
| C | ISWidgetInput | update | 15 | H | 0.31 | lua | ui |
| C | ISWidgetOutput | onResize | 15 | H | 0.21 | lua | ui |
| C | ISWidgetOutput | update | 15 | H | 0.20 | lua | ui |
| C | ISWidgetTitleHeader | onResize | 15 | H | 0.16 | lua | ui |
| C | ISWidgetIngredientsInputs | onResize | 15 | H | 0.16 | lua | ui |
| C | ISWidgetTitleHeader | update | 15 | H | 0.15 | lua | ui |
| C | ISCraftInventoryPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISCraftRecipePanel | update | 15 | H | 0.15 | lua | ui |
| C | ISHandCraftPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISRecipeScrollingListBox | update | 15 | H | 0.15 | lua | ui |
| C | ISTiledIconListBox | update | 15 | H | 0.15 | lua | ui |
| C | ISTiledIconPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetHandCraftControl | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetIngredientsInputs | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetRecipeCategories | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetRecipeFilterPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetRecipeListPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetRecipesPanel | update | 15 | H | 0.15 | lua | ui |
| C | ISHandcraftWindow | update | 15 | H | 0.15 | lua | ui |
| C | ISHandcraftWindowHeader | update | 15 | H | 0.15 | lua | ui |
| C | ISWidgetIngredientsOutputs | onResize | 15 | H | 0.10 | lua | ui |
| C | ISWidgetIngredientsOutputs | update | 15 | H | 0.10 | lua | ui |
| C | ISButton | onMouseUpOutside | 14 | HLMN | 1.42 | lua | ui |
| C | ISPanel | onMouseUpOutside | 14 | HLMN | 1.10 | lua | ui |
| C | ISCharacterScreen | prerender | 14 | HL | 1.00 | lua | ui |
| C | ISCharacterScreenAvatar | prerender | 14 | HL | 1.00 | lua | ui |
| C | ISCharacterScreen | render | 14 | HL | 1.00 | lua | ui |
| C | ISCharacterScreenAvatar | render | 14 | HL | 1.00 | lua | ui |
| C | ISSkillProgressBar | update | 13 | H | 5.89 | lua | ui |
| C | ISScrollingListBox | onResize | 13 | HLN | 4.92 | lua | ui |
| C | ISUIElement | onMouseDownOutside | 13 | HMN | 1.35 | lua | ui |
| C | ISPanel | onMouseMoveOutside | 13 | HN | 0.76 | lua | ui |
| C | ISPanel | onMouseDownOutside | 13 | HMN | 0.75 | lua | ui |
| C | ISPanelJoypad | onMouseMoveOutside | 13 | HM | 0.54 | lua | ui |
| C | ISButton | onMouseDownOutside | 13 | HMN | 0.49 | lua | ui |
| C | ISScrollBar | onMouseMove | 13 | HM | 0.38 | lua | ui |
| C | ISScrollBar | onMouseMoveOutside | 13 | HM | 0.38 | lua | ui |
| C | ISToolTip | prerender | 12 | HN | 0.98 | lua | ui |
| C | ISToolTip | render | 12 | HN | 0.98 | lua | ui |
| C | ISResizeWidget | onMouseMoveOutside | 12 | H | 0.76 | lua | ui |
| C | ISResizableButton | onMouseMoveOutside | 12 | H | 0.76 | lua | ui |
| C | ISPanelJoypad | onMouseUpOutside | 12 | HLM | 0.60 | lua | ui |
| C | ISImage | onMouseMoveOutside | 12 | H | 0.38 | lua | ui |
| C | ISInventoryPane | onMouseMoveOutside | 12 | H | 0.38 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onMouseMoveOutside | 12 | H | 0.38 | lua | ui |
| C | ISInventoryPage | onMouseMoveOutside | 12 | H | 0.38 | lua | ui |
| C | ISUIElement | onMouseMoveOutside | 12 | H | 0.19 | lua | ui |
| C | ISHotbar | onMouseMoveOutside | 12 | H | 0.19 | lua | ui |
| C | ISButtonPrompt | onMouseMoveOutside | 12 | H | 0.19 | lua | ui |
| C | WaterMarkUI | onMouseMoveOutside | 12 | H | 0.19 | lua | ui |
| C | ISTabPanel | onMouseMoveOutside | 12 | HM | 0.10 | lua | ui |
| C | ISLootWindowContainerControls | onMouseMoveOutside | 12 | H | 0.06 | lua | ui |
| C | ISUIElement | onMouseUpOutside | 11 | HLMN | 2.56 | lua | ui |
| C | ISScrollBar | onMouseUpOutside | 11 | HLM | 0.25 | lua | ui |
| C | ISToolTip | update | 11 | HN | 0.17 | lua | ui |
| C | ISCollapsableWindow | onMouseMoveOutside | 11 | H | 0.10 | lua | ui |
| C | ISCharacterInfoWindow | onMouseMoveOutside | 11 | H | 0.10 | lua | ui |
| C | ISLabel | onMouseUpOutside | 10 | HMN | 2.35 | lua | ui |
| C | ISUIElement | onFocus | 10 | HMN | 0.15 | lua | ui |
| C | ISScrollingListBox | onMouseUpOutside | 10 | HLM | 0.12 | lua | ui |
| C | ISResizeWidget | onMouseDownOutside | 10 | H | 0.05 | lua | ui |
| C | ISImage | onMouseUpOutside | 10 | HL | 0.04 | lua | ui |
| C | ISResizeWidget | onResize | 10 | HL | 0.03 | lua | ui |
| C | ISResizeWidget | onMouseUpOutside | 10 | HL | 0.03 | lua | ui |
| C | ISCollapsableWindow | onResize | 10 | HL | 0.01 | lua | ui |
| C | MainOptions | prerender | 9 | M | 1.00 | lua | ui |
| C | MainOptions | render | 9 | M | 1.00 | lua | ui |
| C | ISHealthPanel | prerender | 9 | H | 1.00 | lua | ui |
| C | ISHealthBodyPartListBox | prerender | 9 | H | 1.00 | lua | ui |
| C | ISBodyPartPanel | prerender | 9 | H | 1.00 | lua | ui |
| C | ISHealthPanel | render | 9 | H | 1.00 | lua | ui |
| C | ISHealthBodyPartListBox | render | 9 | H | 1.00 | lua | ui |
| C | ISBodyPartPanel | render | 9 | H | 1.00 | lua | ui |
| C | ISComboBox | onResize | 9 | HLMN | 0.36 | lua | ui |
| C | ISInventoryWindowContainerControls | onMouseMoveOutside | 9 | H | 0.19 | lua | ui |
| C | ISPanelJoypad | onMouseDownOutside | 9 | HM | 0.12 | lua | ui |
| C | ISImage | onMouseDownOutside | 9 | H | 0.09 | lua | ui |
| C | ISPanel | onFocus | 9 | HM | 0.02 | lua | ui |
| C | ISEquippedItem | onMouseDownOutside | 9 | H | 0.01 | lua | ui |
| C | ISMoveablesIconToolTip | onMouseDownOutside | 9 | H | 0.01 | lua | ui |
| C | ISCollapsableWindow | onMouseDownOutside | 9 | H | 0.01 | lua | ui |
| C | ISTabPanel | onResize | 9 | HL | 0.01 | lua | ui |
| C | ISEquippedItem | onMouseUpOutside | 9 | HL | 0.01 | lua | ui |
| C | ISMoveablesIconToolTip | onMouseUpOutside | 9 | HL | 0.01 | lua | ui |
| C | ISCollapsableWindow | onMouseUpOutside | 9 | HL | 0.01 | lua | ui |
| C | ISGradientBar | prerender | 8 | H | 2.99 | lua | ui |
| C | ISGradientBar | render | 8 | H | 2.99 | lua | ui |
| C | ISClothingInsPanel | prerender | 8 | H | 0.99 | lua | ui |
| C | ISClothingInsPanel | render | 8 | H | 0.99 | lua | ui |
| C | ISUI3DModel | onMouseMoveOutside | 8 | H | 0.19 | lua | ui |
| C | ISEquippedItem | onMouseMoveOutside | 8 | H | 0.19 | lua | ui |
| C | ISCharacterScreenAvatar | onMouseMoveOutside | 8 | H | 0.19 | lua | ui |
| C | ISLabel | onMouseMoveOutside | 8 | HMN | 0.14 | lua | ui |
| C | ISCharacterScreen | onMouseMoveOutside | 8 | H | 0.10 | lua | ui |
| C | ISGradientBar | onResize | 8 | HL | 0.06 | lua | ui |
| C | ISScrollBar | onMouseDownOutside | 8 | H | 0.03 | lua | ui |
| C | ISBodyPartPanel | onResize | 8 | HL | 0.02 | lua | ui |
| C | ISHealthBodyPartListBox | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISHealthPanel | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISNewHealthPanel | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISHealthBodyPartPanel | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISUI3DModel | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISCharacterInfo | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISCharacterInfoWindow | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISCharacterProtection | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISCharacterScreen | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISCharacterScreenAvatar | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISClothingInsPanel | onResize | 8 | HL | 0.01 | lua | ui |
| C | ISComboBox | onMouseUpOutside | 7 | HM | 0.47 | lua | ui |
| C | ISTickBox | onMouseUpOutside | 7 | HM | 0.46 | lua | ui |
| C | ISTextEntryBox | onMouseUpOutside | 7 | HM | 0.18 | lua | ui |
| C | ISPanelJoypad | onFocus | 7 | HMN | 0.15 | lua | ui |
| C | ISPanelJoypad | onMouseMove | 7 | HMN | 0.09 | lua | ui |
| C | ISCollapsableWindow | onMouseMove | 7 | H | 0.09 | lua | ui |
| C | ISButton | onMouseUp | 7 | HLM | 0.01 | lua | ui |
| C | ISTabPanel | onMouseUpOutside | 7 | HLM | 0.01 | lua | ui |
| C | ISProgressBar | onMouseUpOutside | 7 | HM | 0.01 | lua | ui |
| C | ISWorldMapButtonPanel | prerender | 6 | H | 0.67 | lua | ui |
| C | ISWorldMap | prerender | 6 | H | 0.67 | lua | ui |
| C | ISWorldMapButtonPanel | render | 6 | H | 0.67 | lua | ui |
| C | ISWorldMap | render | 6 | H | 0.67 | lua | ui |
| C | ISWorldMapSymbols | prerender | 6 | H | 0.66 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | prerender | 6 | H | 0.66 | lua | ui |
| C | ISWorldMapKey | prerender | 6 | H | 0.66 | lua | ui |
| C | ISWorldMapSymbols | render | 6 | H | 0.66 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | render | 6 | H | 0.66 | lua | ui |
| C | ISWorldMapKey | render | 6 | H | 0.66 | lua | ui |
| C | ISLabel | onMouseDownOutside | 6 | HM | 0.45 | lua | ui |
| C | ISWorldMapSymbols | update | 6 | H | 0.11 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | update | 6 | H | 0.11 | lua | ui |
| C | ISWorldMapKey | update | 6 | H | 0.11 | lua | ui |
| C | ISWorldMapButtonPanel | update | 6 | H | 0.11 | lua | ui |
| C | ISWorldMap | update | 6 | H | 0.11 | lua | ui |
| C | ISPanel | onMouseMove | 6 | HM | 0.02 | lua | ui |
| C | ISButton | onFocus | 6 | HM | 0.01 | lua | ui |
| C | ISButton | onMouseDown | 6 | HM | 0.01 | lua | ui |
| C | ISUI3DModel | onMouseUpOutside | 6 | HLM | 0.01 | lua | ui |
| C | ISSkillProgressBar | onResize | 5 | H | 0.17 | lua | ui |
| C | ISTickBox | onResize | 5 | HL | 0.13 | lua | ui |
| C | ISResizableButton | onMouseDownOutside | 5 | H | 0.02 | lua | ui |
| C | ISInventoryPane | onMouseDownOutside | 5 | H | 0.02 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onMouseDownOutside | 5 | H | 0.02 | lua | ui |
| C | ISScrollingListBox | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISTickBox | onMouseMoveOutside | 5 | HM | 0.01 | lua | ui |
| C | ISInventoryPage | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISTabPanel | onMouseDownOutside | 5 | HM | 0.01 | lua | ui |
| C | ISHotbar | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISInventoryWindowContainerControls | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | WaterMarkUI | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISHandCraftPanel | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISHandcraftWindow | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISHandcraftWindowHeader | onMouseDownOutside | 5 | H | 0.01 | lua | ui |
| C | ISButton | onMouseMove | 5 | HM | 0.01 | lua | ui |
| C | ISTableLayout | onMouseUpOutside | 5 | H | 0.01 | lua | ui |
| C | ISTextEntryBox | onResize | 5 | H | 0.01 | lua | ui |
| C | ISTableLayout | onResize | 5 | H | 0.01 | lua | ui |
| C | ISProgressBar | onResize | 5 | H | 0.01 | lua | ui |
| C | ISEquippedItem | onFocus | 5 | H | 0.01 | lua | ui |
| C | ISWidgetInput | onMouseUpOutside | 5 | H | 0.01 | lua | ui |
| C | ISWidgetHandCraftControl | onResize | 5 | H | 0.01 | lua | ui |
| C | ISCollapsableWindow | onFocus | 5 | H | 0.00 | lua | ui |
| C | ISHandcraftWindow | onFocus | 5 | H | 0.00 | lua | ui |
| C | ISWidgetTitleHeader | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISCraftInventoryPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISCraftRecipePanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISRecipeScrollingListBox | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISTiledIconListBox | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISTiledIconPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetHandCraftControl | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsInputs | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsOutputs | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetOutput | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeCategories | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeFilterPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeListPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISWidgetRecipesPanel | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISHandcraftWindow | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISHandcraftWindowHeader | onMouseUpOutside | 5 | H | 0.00 | lua | ui |
| C | ISCraftRecipePanel | onResize | 5 | H | 0.00 | lua | ui |
| C | ISColorPicker | update | 4 | H | 0.17 | lua | ui |
| C | ISPanelJoypad | onMouseUp | 4 | HLMN | 0.13 | lua | ui |
| C | CharacterJoypadBindingUIRow | onResize | 4 | HLM | 0.12 | lua | ui |
| C | ISGradientBar | onMouseDownOutside | 4 | H | 0.12 | lua | ui |
| C | ISBodyPartPanel | onMouseDownOutside | 4 | H | 0.03 | lua | ui |
| C | MainScreen | onMouseMove | 4 | MN | 0.02 | lua | ui |
| C | ISUI3DModel | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISButtonPrompt | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISLootWindowContainerControls | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISCharacterInfo | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISCharacterInfoWindow | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISCharacterProtection | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISCharacterScreen | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISCharacterScreenAvatar | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISClothingInsPanel | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISHealthPanel | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISNewHealthPanel | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISHealthBodyPartPanel | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISHealthBodyPartListBox | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISScrollingListBox | onMouseMoveOutside | 4 | H | 0.01 | lua | ui |
| C | ISTableLayout | onMouseMoveOutside | 4 | H | 0.01 | lua | ui |
| C | ISControllerTestPanel | onResize | 4 | HLM | 0.01 | lua | ui |
| C | ISControllerBindingsEditorPanel | onResize | 4 | HLM | 0.01 | lua | ui |
| C | ISToolTip | onMouseDownOutside | 4 | H | 0.01 | lua | ui |
| C | ISWidgetInput | onMouseMoveOutside | 4 | H | 0.01 | lua | ui |
| C | ISTextEntryBox | onMouseMoveOutside | 4 | H | 0.01 | lua | ui |
| C | ISComboBox | onMouseMoveOutside | 4 | H | 0.01 | lua | ui |
| C | ISHotbar | onMouseUpOutside | 4 | HL | 0.01 | lua | ui |
| C | WaterMarkUI | onMouseUpOutside | 4 | HL | 0.01 | lua | ui |
| C | ISCharacterInfoWindow | onMouseUpOutside | 4 | HL | 0.01 | lua | ui |
| C | ISCharacterScreenAvatar | onMouseUpOutside | 4 | HL | 0.01 | lua | ui |
| C | ISToolTip | onMouseUpOutside | 4 | H | 0.01 | lua | ui |
| C | ISHandcraftWindow | onMouseMove | 4 | H | 0.00 | lua | ui |
| C | ISWidgetTitleHeader | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISRecipeScrollingListBox | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetHandCraftControl | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsInputs | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetOutput | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeFilterPanel | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeListPanel | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipesPanel | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISHandcraftWindowHeader | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISProgressBar | onMouseMoveOutside | 4 | H | 0.00 | lua | ui |
| C | ISCraftInventoryPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISRecipeScrollingListBox | onResize | 4 | H | 0.00 | lua | ui |
| C | ISTiledIconListBox | onResize | 4 | H | 0.00 | lua | ui |
| C | ISTiledIconPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeCategories | onResize | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeFilterPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeListPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISWidgetRecipesPanel | onResize | 4 | H | 0.00 | lua | ui |
| C | ISHandcraftWindowHeader | onResize | 4 | H | 0.00 | lua | ui |
| C | ISRichTextPanel | onResize | 3 | LMN | 7.00 | lua | ui |
| C | ISSliderPanel | prerender | 3 | MN | 2.00 | lua | ui |
| C | ISSliderPanel | render | 3 | MN | 2.00 | lua | ui |
| C | MainScreen | onFocus | 3 | MN | 0.15 | lua | ui |
| C | ISCharacterInfoWindow | onMouseMove | 3 | H | 0.09 | lua | ui |
| C | ISTabPanel | onMouseMove | 3 | H | 0.09 | lua | ui |
| C | ISCharacterScreen | onMouseMove | 3 | H | 0.09 | lua | ui |
| C | ISResizableButton | onMouseUpOutside | 3 | H | 0.02 | lua | ui |
| C | ISTableLayout | onMouseDownOutside | 3 | H | 0.02 | lua | ui |
| C | ISBodyPartPanel | onMouseUpOutside | 3 | HL | 0.01 | lua | ui |
| C | ISInventoryPane | onMouseUpOutside | 3 | H | 0.01 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onMouseUpOutside | 3 | H | 0.01 | lua | ui |
| C | ISInventoryWindowContainerControls | onMouseUpOutside | 3 | H | 0.01 | lua | ui |
| C | ISCraftInventoryPanel | onMouseDownOutside | 3 | H | 0.01 | lua | ui |
| C | ISCraftRecipePanel | onMouseDownOutside | 3 | H | 0.01 | lua | ui |
| C | ISWidgetRecipeCategories | onMouseDownOutside | 3 | H | 0.01 | lua | ui |
| C | ISWidgetRecipesPanel | onMouseDownOutside | 3 | H | 0.01 | lua | ui |
| C | ISHealthPanel | onMouseMoveOutside | 3 | H | 0.01 | lua | ui |
| C | ISNewHealthPanel | onMouseMoveOutside | 3 | H | 0.01 | lua | ui |
| C | ISHealthBodyPartListBox | onMouseMoveOutside | 3 | H | 0.01 | lua | ui |
| C | ISCharacterInfo | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISCharacterProtection | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISHealthPanel | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISNewHealthPanel | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISHealthBodyPartPanel | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISHealthBodyPartListBox | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISCharacterScreen | onMouseUpOutside | 3 | HL | 0.00 | lua | ui |
| C | ISScrollingListBox | onFocus | 3 | H | 0.00 | lua | ui |
| C | ISTableLayout | onFocus | 3 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onFocus | 3 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeCategories | onFocus | 3 | H | 0.00 | lua | ui |
| C | ISScrollingListBox | onMouseDown | 3 | H | 0.00 | lua | ui |
| C | ISEquippedItem | onMouseMove | 3 | H | 0.00 | lua | ui |
| C | ISCraftRecipePanel | onMouseMoveOutside | 3 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsOutputs | onMouseMoveOutside | 3 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeCategories | onMouseMoveOutside | 3 | H | 0.00 | lua | ui |
| C | ISScrollingListBox | onMouseUp | 3 | H | 0.00 | lua | ui |
| C | ISResizableButton | prerender | 2 | H | 1.92 | lua | ui |
| C | ISResizableButton | render | 2 | H | 1.92 | lua | ui |
| C | MapSpawnSelect | prerender | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectImage | prerender | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectListBox | prerender | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectInfoPanel | prerender | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectSeedPanel | prerender | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelect | render | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectImage | render | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectListBox | render | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectInfoPanel | render | 2 | N | 1.00 | lua | ui |
| C | MapSpawnSelectSeedPanel | render | 2 | N | 1.00 | lua | ui |
| C | ISInventoryPane | prerender | 2 | H | 0.96 | lua | ui |
| C | ISInventoryWindowContainerControls | prerender | 2 | H | 0.96 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | prerender | 2 | H | 0.96 | lua | ui |
| C | ISInventoryPane | render | 2 | H | 0.96 | lua | ui |
| C | ISInventoryWindowContainerControls | render | 2 | H | 0.96 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | render | 2 | H | 0.96 | lua | ui |
| C | ISUIElement | onRightMouseUpOutside | 2 | H | 0.72 | lua | ui |
| C | ISUIElement | onRightMouseDownOutside | 2 | H | 0.71 | lua | ui |
| C | ISPanel | onRightMouseUpOutside | 2 | H | 0.42 | lua | ui |
| C | ISPanel | onRightMouseDownOutside | 2 | H | 0.41 | lua | ui |
| C | ISButton | onRightMouseDownOutside | 2 | H | 0.28 | lua | ui |
| C | ISButton | onRightMouseUpOutside | 2 | H | 0.28 | lua | ui |
| C | ISRichTextPanel | onMouseUpOutside | 2 | M | 0.16 | lua | ui |
| C | ISGradientBar | onMouseUpOutside | 2 | H | 0.06 | lua | ui |
| C | ISPanelJoypad | onRightMouseDownOutside | 2 | H | 0.05 | lua | ui |
| C | ISPanelJoypad | onRightMouseUpOutside | 2 | H | 0.05 | lua | ui |
| C | ISSliderPanel | onMouseUpOutside | 2 | M | 0.05 | lua | ui |
| C | ISRect | onMouseUpOutside | 2 | M | 0.03 | lua | ui |
| C | ISToolTip | onResize | 2 | HN | 0.03 | lua | ui |
| C | ISResizeWidget | onRightMouseDownOutside | 2 | H | 0.03 | lua | ui |
| C | ISResizeWidget | onRightMouseUpOutside | 2 | H | 0.03 | lua | ui |
| C | ISLabel | onMouseMove | 2 | M | 0.02 | lua | ui |
| C | BaseServerSettingsPanel | onMouseUpOutside | 2 | M | 0.02 | lua | ui |
| C | ISScrollBar | onRightMouseUpOutside | 2 | H | 0.02 | lua | ui |
| C | ISImage | onRightMouseDownOutside | 2 | H | 0.01 | lua | ui |
| C | ISImage | onRightMouseUpOutside | 2 | H | 0.01 | lua | ui |
| C | ISBodyPartPanel | onRightMouseUpOutside | 2 | H | 0.01 | lua | ui |
| C | ISInventoryPage | onMouseUpOutside | 2 | H | 0.01 | lua | ui |
| C | CoopOptionsScreen | onMouseDownOutside | 2 | M | 0.01 | lua | ui |
| C | MainScreen | onMouseDownOutside | 2 | M | 0.01 | lua | ui |
| C | ISGradientBar | onMouseMoveOutside | 2 | H | 0.01 | lua | ui |
| C | ISMPButton | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ISMPTabPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | BootstrapConnectPopup | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CharacterCreationAvatar | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CharacterCreationMain | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CharacterCreationMainCharacterPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CharacterCreationMainPresetPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CharacterCreationProfession | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ConnectToServer | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MapSpawnSelect | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MapSpawnSelectImage | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MapSpawnSelectListBox | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MapSpawnSelectInfoPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MapSpawnSelectSeedPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CoopOptionsScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CoopOptionsScreenPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | CreditsScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | LoadGameScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MainOptions | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MainScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ModSelector | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ModInfoPanel | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ModListPresets | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | MultiplayerUI | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | NewGameScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | SandboxOptionsScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ServerConnectPopup | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ServerSettingsScreen | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | WorldSelect | onMouseUpOutside | 2 | M | 0.01 | lua | ui |
| C | ISWorldMap | onMouseMove | 2 | H | 0.01 | lua | ui |
| C | ISWorldMapSymbols | onMouseMoveOutside | 2 | H | 0.01 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | onMouseMoveOutside | 2 | H | 0.01 | lua | ui |
| C | ISWorldMapKey | onMouseMoveOutside | 2 | H | 0.01 | lua | ui |
| C | ISWorldMapButtonPanel | onMouseMoveOutside | 2 | H | 0.01 | lua | ui |
| C | ISCharacterScreen | onMouseUp | 2 | HL | 0.01 | lua | ui |
| C | ISTableLayout | onMouseMove | 2 | H | 0.00 | lua | ui |
| C | ISButtonPrompt | onMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISLootWindowContainerControls | onMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISClothingInsPanel | onMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISCollapsableWindow | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISTabPanel | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISHotbar | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISUI3DModel | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISEquippedItem | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | WaterMarkUI | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISMoveablesIconToolTip | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterInfo | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterInfoWindow | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterProtection | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterScreenAvatar | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISHealthPanel | onRightMouseDownOutside | 2 | H | 0.00 | lua | ui |
| C | ISCollapsableWindow | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISTabPanel | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISScrollingListBox | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISHotbar | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISUI3DModel | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISEquippedItem | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | WaterMarkUI | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISMoveablesIconToolTip | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterInfo | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterInfoWindow | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterProtection | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISCharacterScreenAvatar | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISHealthPanel | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISNewHealthPanel | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISHealthBodyPartPanel | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISHealthBodyPartListBox | onRightMouseUpOutside | 2 | H | 0.00 | lua | ui |
| C | ISResizeWidget | onFocus | 2 | H | 0.00 | lua | ui |
| C | ISResizeWidget | onMouseDown | 2 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onMouseMove | 2 | H | 0.00 | lua | ui |
| C | ISResizeWidget | onMouseMove | 2 | H | 0.00 | lua | ui |
| C | ISToolTip | onMouseMoveOutside | 2 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onMouseMoveOutside | 2 | H | 0.00 | lua | ui |
| C | ISBodyPartPanel | onMouseMoveOutside | 2 | H | 0.00 | lua | ui |
| C | ISClothingInsPanel | onMouseMoveOutside | 2 | H | 0.00 | lua | ui |
| C | ISResizeWidget | onMouseUp | 2 | H | 0.00 | lua | ui |
| C | ISHandcraftWindow | onResize | 2 | H | 0.00 | lua | ui |
| C | ISSkillProgressBar | prerender | 1 | H | 34.78 | lua | ui |
| C | ISSkillProgressBar | render | 1 | H | 34.78 | lua | ui |
| C | ISUISprite | prerender | 1 | M | 19.00 | lua | ui |
| C | ISUISprite | render | 1 | M | 19.00 | lua | ui |
| C | CharacterJoypadBindingUIRow | prerender | 1 | M | 18.00 | lua | ui |
| C | CharacterJoypadBindingUIRow | render | 1 | M | 18.00 | lua | ui |
| C | ISRect | prerender | 1 | N | 4.67 | lua | ui |
| C | ISRect | render | 1 | N | 4.67 | lua | ui |
| C | ISVolumeControl | prerender | 1 | M | 4.00 | lua | ui |
| C | ISVolumeControl | render | 1 | M | 4.00 | lua | ui |
| C | ISMegaVolumeControl | prerender | 1 | M | 2.00 | lua | ui |
| C | ISMegaVolumeControl | render | 1 | M | 2.00 | lua | ui |
| C | MapSpawnSelectImage | onResize | 1 | N | 1.00 | lua | ui |
| C | MapSpawnSelectListBox | onResize | 1 | N | 1.00 | lua | ui |
| C | MapSpawnSelectInfoPanel | onResize | 1 | N | 1.00 | lua | ui |
| C | ISVolumeIndicator | prerender | 1 | M | 1.00 | lua | ui |
| C | ISControllerTestPanel | prerender | 1 | M | 1.00 | lua | ui |
| C | ISControllerBindingsEditorPanel | prerender | 1 | M | 1.00 | lua | ui |
| C | CharacterCreationProfession | prerender | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationAvatar | prerender | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMain | prerender | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMainCharacterPanel | prerender | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMainPresetPanel | prerender | 1 | N | 1.00 | lua | ui |
| C | ISVolumeIndicator | render | 1 | M | 1.00 | lua | ui |
| C | ISControllerTestPanel | render | 1 | M | 1.00 | lua | ui |
| C | ISControllerBindingsEditorPanel | render | 1 | M | 1.00 | lua | ui |
| C | CharacterCreationProfession | render | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationAvatar | render | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMain | render | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMainCharacterPanel | render | 1 | N | 1.00 | lua | ui |
| C | CharacterCreationMainPresetPanel | render | 1 | N | 1.00 | lua | ui |
| C | ISCharacterInfo | prerender | 1 | H | 1.00 | lua | ui |
| C | ISCharacterInfo | render | 1 | H | 1.00 | lua | ui |
| C | ISCharacterProtection | prerender | 1 | H | 1.00 | lua | ui |
| C | ISCharacterProtection | render | 1 | H | 1.00 | lua | ui |
| C | ISModalDialog | prerender | 1 | H | 0.89 | lua | ui |
| C | ISModalDialog | render | 1 | H | 0.89 | lua | ui |
| C | ISTextBox | prerender | 1 | H | 0.86 | lua | ui |
| C | ISTextBox | render | 1 | H | 0.86 | lua | ui |
| C | ISLabel | onRightMouseDownOutside | 1 | H | 0.21 | lua | ui |
| C | ISLabel | onRightMouseUpOutside | 1 | H | 0.21 | lua | ui |
| C | ISUISprite | onMouseUpOutside | 1 | M | 0.16 | lua | ui |
| C | ISPanelJoypad | onMouseDown | 1 | N | 0.15 | lua | ui |
| C | MainScreen | onMouseDown | 1 | N | 0.15 | lua | ui |
| C | ISModalDialog | update | 1 | H | 0.15 | lua | ui |
| C | ISTextBox | update | 1 | H | 0.14 | lua | ui |
| C | MainScreen | onMouseUp | 1 | N | 0.13 | lua | ui |
| C | CharacterJoypadBindingUIRow | onMouseUpOutside | 1 | M | 0.12 | lua | ui |
| C | ISReadWorldMap | update | 1 | H | 0.10 | lua | ui |
| C | ISInventoryPage | onMouseMove | 1 | H | 0.08 | lua | ui |
| C | ISGradientBar | onRightMouseDownOutside | 1 | H | 0.06 | lua | ui |
| C | ISGradientBar | onRightMouseUpOutside | 1 | H | 0.06 | lua | ui |
| C | MainOptions | onResize | 1 | N | 0.03 | lua | ui |
| C | ISSearchManager | update | 1 | N | 0.03 | lua | ui |
| C | ISVolumeControl | onMouseUpOutside | 1 | M | 0.03 | lua | ui |
| C | ISUIElement | onMouseWheel | 1 | H | 0.03 | lua | ui |
| C | ISPanel | onMouseWheel | 1 | H | 0.03 | lua | ui |
| C | MainScreen | onResize | 1 | N | 0.02 | lua | ui |
| C | ISResizableButton | onRightMouseDownOutside | 1 | H | 0.02 | lua | ui |
| C | ISScrollBar | onRightMouseDownOutside | 1 | H | 0.02 | lua | ui |
| C | ISResizableButton | onRightMouseUpOutside | 1 | H | 0.02 | lua | ui |
| C | ISSearchWindow | update | 1 | N | 0.02 | lua | ui |
| C | ISMegaVolumeControl | onMouseUpOutside | 1 | M | 0.01 | lua | ui |
| C | ISBodyPartPanel | onRightMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISVolumeControl | onResize | 1 | L | 0.01 | lua | ui |
| C | ISResizableButton | onResize | 1 | L | 0.01 | lua | ui |
| C | ISInventoryPage | onFocus | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPage | onMouseDown | 1 | H | 0.01 | lua | ui |
| C | ISWidgetInput | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetOutput | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISTextEntryBox | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISComboBox | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPage | onMouseUp | 1 | H | 0.01 | lua | ui |
| C | ISWorldMap | onMouseWheel | 1 | H | 0.01 | lua | ui |
| C | ISTableLayout | onMouseWheel | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPane | onRightMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPage | onRightMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onRightMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPane | onRightMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPage | onRightMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onRightMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISLabel | onFocus | 1 | M | 0.01 | lua | ui |
| C | MainOptions | onFocus | 1 | M | 0.01 | lua | ui |
| C | BootstrapConnectPopup | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | CharacterCreationMain | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | CharacterCreationProfession | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | ConnectToServer | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | MapSpawnSelect | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | CreditsScreen | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | LoadGameScreen | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | MainOptions | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | ModSelector | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | MultiplayerUI | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | NewGameScreen | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | SandboxOptionsScreen | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | ServerConnectPopup | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | ServerSettingsScreen | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | WorldSelect | onMouseDownOutside | 1 | M | 0.01 | lua | ui |
| C | MainOptions | onMouseMove | 1 | M | 0.01 | lua | ui |
| C | ISControllerTestPanel | onMouseUpOutside | 1 | M | 0.01 | lua | ui |
| C | ISControllerBindingsEditorPanel | onMouseUpOutside | 1 | M | 0.01 | lua | ui |
| C | ISVolumeIndicator | onMouseUpOutside | 1 | M | 0.01 | lua | ui |
| C | ISWorldMap | onFocus | 1 | H | 0.01 | lua | ui |
| C | ISWorldMap | onMouseDown | 1 | H | 0.01 | lua | ui |
| C | ISTickBox | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetTitleHeader | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISRecipeScrollingListBox | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISTiledIconListBox | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISTiledIconPanel | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetHandCraftControl | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetIngredientsInputs | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetIngredientsOutputs | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetRecipeFilterPanel | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWidgetRecipeListPanel | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISProgressBar | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapSymbols | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapKey | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapButtonPanel | onMouseDownOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMap | onMouseUp | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapSymbols | onMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | onMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapKey | onMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISWorldMapButtonPanel | onMouseUpOutside | 1 | H | 0.01 | lua | ui |
| C | ISSliderPanel | onResize | 1 | L | 0.01 | lua | ui |
| C | ISMegaVolumeControl | onResize | 1 | L | 0.01 | lua | ui |
| C | ISInventoryPane | onResize | 1 | L | 0.01 | lua | ui |
| C | ISCollapsableWindowJoypad | onResize | 1 | L | 0.01 | lua | ui |
| C | ISInventoryPage | onResize | 1 | L | 0.01 | lua | ui |
| C | ISInventoryPageContainerButtonPanel | onResize | 1 | L | 0.01 | lua | ui |
| C | WaterMarkUI | onResize | 1 | L | 0.01 | lua | ui |
| C | ISModalDialog | onMouseMove | 1 | H | 0.00 | lua | ui |
| C | ISCollapsableWindow | onMouseWheel | 1 | H | 0.00 | lua | ui |
| C | ISCraftRecipePanel | onMouseWheel | 1 | H | 0.00 | lua | ui |
| C | ISHandCraftPanel | onMouseWheel | 1 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsOutputs | onMouseWheel | 1 | H | 0.00 | lua | ui |
| C | ISHandcraftWindow | onMouseWheel | 1 | H | 0.00 | lua | ui |
| C | ISModalDialog | onResize | 1 | H | 0.00 | lua | ui |
| C | ISColorPicker | onResize | 1 | H | 0.00 | lua | ui |
| C | ISTextBox | onResize | 1 | H | 0.00 | lua | ui |
| C | ISUIElement | onRightMouseDown | 1 | H | 0.00 | lua | ui |
| C | ISPanelJoypad | onRightMouseDown | 1 | H | 0.00 | lua | ui |
| C | ISCharacterScreen | onRightMouseDown | 1 | H | 0.00 | lua | ui |
| C | ISScrollingListBox | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISInventoryWindowContainerControls | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISButtonPrompt | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISLootWindowContainerControls | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISCharacterScreen | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISClothingInsPanel | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISNewHealthPanel | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISHealthBodyPartPanel | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISHealthBodyPartListBox | onRightMouseDownOutside | 1 | H | 0.00 | lua | ui |
| C | ISUIElement | onRightMouseUp | 1 | H | 0.00 | lua | ui |
| C | ISPanelJoypad | onRightMouseUp | 1 | H | 0.00 | lua | ui |
| C | ISCharacterScreen | onRightMouseUp | 1 | H | 0.00 | lua | ui |
| C | ISInventoryWindowContainerControls | onRightMouseUpOutside | 1 | H | 0.00 | lua | ui |
| C | ISButtonPrompt | onRightMouseUpOutside | 1 | H | 0.00 | lua | ui |
| C | ISLootWindowContainerControls | onRightMouseUpOutside | 1 | H | 0.00 | lua | ui |
| C | ISCharacterScreen | onRightMouseUpOutside | 1 | H | 0.00 | lua | ui |
| C | ISClothingInsPanel | onRightMouseUpOutside | 1 | H | 0.00 | lua | ui |
| C | ISWorldMapKey | onResize | 1 | H | 0.00 | lua | ui |
| C | ISCraftRecipePanel | onMouseMove | 1 | H | 0.00 | lua | ui |
| C | ISWidgetIngredientsOutputs | onMouseMove | 1 | H | 0.00 | lua | ui |
| C | ISVolumeIndicator | onResize | 1 | L | 0.00 | lua | ui |
| C | ISContextMenu | onResize | 1 | L | 0.00 | lua | ui |
| C | ISHotbar | onResize | 1 | L | 0.00 | lua | ui |
| C | ISInventoryWindowContainerControls | onResize | 1 | L | 0.00 | lua | ui |
| C | ISButtonPrompt | onResize | 1 | L | 0.00 | lua | ui |
| C | ISDesignationZonePanel | onResize | 1 | L | 0.00 | lua | ui |
| C | ISEquippedItem | onResize | 1 | L | 0.00 | lua | ui |
| C | ISMoveablesIconPopup | onResize | 1 | L | 0.00 | lua | ui |
| C | ISMoveablesIconToolTip | onResize | 1 | L | 0.00 | lua | ui |
| C | SurvivalGuide | onResize | 1 | L | 0.00 | lua | ui |
| C | ISWorldMapSymbols | onResize | 1 | H | 0.00 | lua | ui |
| C | ISWorldMapSymbolsTabPanel | onResize | 1 | H | 0.00 | lua | ui |
| C | ISWorldMapButtonPanel | onResize | 1 | H | 0.00 | lua | ui |
| C | ISWorldMap | onResize | 1 | H | 0.00 | lua | ui |
| C | ISScrollingListBox | onMouseMove | 1 | H | 0.00 | lua | ui |
| C | ISWidgetRecipeCategories | onMouseMove | 1 | H | 0.00 | lua | ui |

## world (401 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | getGameTime | 39 | HLMN | 2.59 | list | ui |
| M | zombie.GameTime | getMultiplier | 38 | HLMN | 2.30 | impl | other |
| G |  | getCell | 28 | HLN | 5.53 | list | other |
| M | zombie.iso.IsoObject | getName | 28 | HLN | 4.93 | list | ui |
| M | zombie.iso.IsoCell | getDrag | 28 | HLN | 4.15 | list | - |
| M | zombie.iso.sprite.IsoSprite | getProperties | 28 | HLN | 0.94 | list | other |
| M | zombie.iso.IsoObject | isFireInteractionObject | 28 | HLN | 0.51 | list | - |
| M | zombie.iso.IsoObject | getSprite | 28 | HLN | 0.34 | list | other |
| M | zombie.iso.IsoObject | isPropaneBBQ | 28 | HLN | 0.18 | list | - |
| M | zombie.iso.IsoObject | getSquare | 26 | HLN | 0.54 | list | ui |
| M | zombie.iso.IsoGridSquare | getX | 26 | HLN | 0.46 | impl | ui |
| M | zombie.iso.IsoGridSquare | getY | 26 | HLN | 0.46 | impl | ui |
| M | zombie.iso.IsoGridSquare | getZ | 26 | HLN | 0.46 | impl | other |
| M | zombie.globalObjects.CGlobalObjectSystem | getObjectAt | 25 | HL | 0.34 | list | - |
| M | zombie.iso.IsoCell | getGridSquare | 24 | HLN | 2.11 | impl | other |
| M | zombie.globalObjects.SGlobalObjectSystem | getObjectCount | 21 | HLN | 0.08 | list | - |
| M | zombie.iso.IsoGridSquare | canReachTo | 18 | HLN | 2.11 | list | other |
| M | zombie.iso.IsoGridSquare | getObjects | 18 | HLN | 1.07 | list | other |
| M | zombie.iso.IsoGridSquare | isOutside | 17 | HLN | 0.24 | impl | other |
| M | zombie.GameTime | getTrueMultiplier | 12 | H | 0.38 | list | ui |
| S | BodyPartType | FromIndex | 10 | HN | 51.84 | list | - |
| S | BodyPartType | ToIndex | 10 | HN | 1.00 | list | - |
| G |  | getWorld | 9 | HN | 400.67 | list | ui |
| M | zombie.worldMap.UIWorldMap | getYScroll | 7 | HN | 1.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | getBoolean | 6 | H | 2.00 | list | other |
| M | zombie.worldMap.UIWorldMap | getAbsoluteX | 6 | H | 0.67 | list | ui |
| M | zombie.worldMap.UIWorldMap | getAbsoluteY | 6 | H | 0.67 | list | ui |
| M | zombie.worldMap.UIWorldMap | getXScroll | 6 | H | 0.67 | list | ui |
| M | zombie.worldMap.streets.WorldMapStreetsV1 | canPickStreet | 6 | H | 0.67 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getStreetsAPI | 6 | H | 0.67 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getSymbolsAPIv2 | 6 | H | 0.67 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2 | initDefaultAnnotations | 6 | H | 0.67 | list | other |
| M | zombie.iso.IsoWorld | setDrawWorld | 6 | H | 0.67 | list | - |
| M | zombie.worldMap.streets.WorldMapStreetsV1 | pickStreet | 5 | H | 0.65 | list | other |
| M | zombie.iso.IsoObject | hasModData | 4 | HLN | 5.54 | list | other |
| M | zombie.globalObjects.SGlobalObject | getModData | 4 | HLN | 1.03 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | uiToWorldX | 4 | H | 0.33 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | uiToWorldY | 4 | H | 0.33 | list | other |
| M | zombie.iso.IsoObject | getModData | 4 | HLN | 0.31 | list | other |
| M | zombie.iso.sprite.IsoSprite | getName | 4 | HLN | 0.29 | list | ui |
| M | zombie.GameTime | getTimeOfDay | 4 | HLN | 0.03 | impl | other |
| M | zombie.worldMap.UIWorldMap | getWidth | 3 | HN | 4.00 | list | ui |
| M | zombie.iso.IsoWorld | getGameMode | 3 | N | 3.00 | list | ui |
| M | zombie.iso.IsoGridSquare | DistToProper | 3 | H | 0.10 | list | - |
| M | zombie.iso.IsoObject | getX | 3 | H | 0.10 | list | ui |
| M | zombie.iso.IsoObject | getY | 3 | H | 0.10 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | getObjectByIndex | 3 | HL | 0.04 | list | - |
| M | zombie.iso.IsoObject | getAttachedAnimSprite | 3 | HL | 0.02 | list | other |
| M | zombie.iso.IsoGridSquare | HasTree | 3 | HL | 0.01 | list | other |
| M | zombie.iso.IsoObject | transmitModData | 3 | HL | 0.01 | list | other |
| M | zombie.iso.IsoGridSquare | isSeen | 3 | H | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getZoomF | 3 | H | 0.01 | list | other |
| M | zombie.GameTime | getDay | 3 | HL | 0.00 | list | ui |
| S | BodyPartType | ToString | 2 | HN | 17.94 | list | - |
| S | BodyPartType | getDisplayName | 2 | HN | 16.95 | list | other |
| M | zombie.worldMap.UIWorldMap | getHeight | 2 | HN | 6.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | getY | 2 | HN | 4.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | getDataCount | 2 | N | 3.00 | list | other |
| M | zombie.worldMap.UIWorldMap | getScrollHeight | 2 | HN | 3.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | getX | 2 | HN | 3.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | getImagesCount | 2 | N | 2.00 | list | other |
| M | zombie.worldMap.UIWorldMap | setX | 2 | HN | 2.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setY | 2 | HN | 2.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | centerOn | 2 | HN | 1.00 | list | other |
| M | zombie.iso.IsoWorld | getMap | 2 | N | 1.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | resetView | 2 | HN | 1.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | setBoolean | 2 | HN | 1.00 | list | other |
| M | zombie.worldMap.UIWorldMap | setHeight | 2 | HN | 1.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setWidth | 2 | HN | 1.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setYScroll | 2 | HN | 1.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | setZoom | 2 | HN | 1.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV3 | transitionTo | 2 | HN | 1.00 | list | other |
| M | zombie.iso.IsoObject | getProperties | 2 | H | 0.61 | list | other |
| M | zombie.iso.IsoObject | getContainerCount | 2 | LN | 0.28 | list | other |
| M | zombie.iso.IsoGridSquare | getStaticMovingObjects | 2 | LN | 0.14 | list | other |
| M | zombie.iso.IsoGridSquare | getVehicleContainer | 2 | LN | 0.14 | list | - |
| M | zombie.iso.IsoGridSquare | getWorldObjects | 2 | LN | 0.14 | list | other |
| M | zombie.iso.IsoObject | getZ | 2 | H | 0.10 | list | other |
| M | zombie.worldMap.UIWorldMap | isVisible | 2 | H | 0.02 | list | ui |
| M | zombie.iso.IsoObject | getContainerByIndex | 2 | LN | 0.01 | list | other |
| M | zombie.iso.objects.IsoLightSwitch | getContainerCount | 2 | LN | 0.01 | list | other |
| M | zombie.iso.objects.IsoCurtain | getContainerCount | 2 | LN | 0.01 | list | other |
| M | zombie.iso.objects.IsoTelevision | getContainerCount | 2 | LN | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getCenterWorldX | 2 | H | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getCenterWorldY | 2 | H | 0.01 | list | other |
| M | zombie.iso.IsoObject | getSpriteConfig | 2 | H | 0.01 | list | - |
| M | zombie.iso.IsoObject | getContainer | 2 | H | 0.00 | list | other |
| M | zombie.iso.IsoWorld | registerVehiclesZone | 1 | N | 201.65 | list | other |
| M | zombie.iso.IsoWorld | registerRoomTone | 1 | N | 128.35 | list | other |
| M | zombie.radio.media.MediaData | addLine | 1 | N | 98.20 | list | ui |
| M | zombie.iso.IsoWorld | registerZone | 1 | N | 43.32 | list | other |
| M | zombie.iso.IsoWorld | registerWaterFlow | 1 | N | 14.00 | list | other |
| M | zombie.iso.IsoWorld | getMetaGrid | 1 | N | 9.30 | list | other |
| M | zombie.radio.media.RecordedMedia | register | 1 | N | 5.87 | list | ui |
| M | zombie.radio.media.MediaData | setAuthor | 1 | N | 5.87 | list | ui |
| M | zombie.radio.media.MediaData | setExtra | 1 | N | 5.87 | list | ui |
| M | zombie.radio.media.MediaData | setSubtitle | 1 | N | 5.87 | list | ui |
| M | zombie.radio.media.MediaData | setTitle | 1 | N | 5.87 | list | ui |
| S | MapObjects | OnNewWithSprite | 1 | N | 5.60 | list | other |
| M | zombie.vehicles.VehiclePart | getItemType | 1 | N | 5.34 | list | ui |
| M | zombie.iso.IsoMetaGrid | registerGeometryZone | 1 | N | 4.85 | list | other |
| M | zombie.iso.IsoMetaGrid | registerWorldGenZone | 1 | N | 4.43 | list | other |
| S | MapObjects | OnLoadWithSprite | 1 | N | 4.27 | list | other |
| M | zombie.iso.IsoWorld | registerMannequinZone | 1 | N | 2.38 | list | other |
| M | zombie.vehicles.VehiclePart | getContainerCapacity | 1 | N | 2.01 | list | ui |
| M | zombie.vehicles.BaseVehicle | getChoosenParts | 1 | N | 1.24 | list | ui |
| M | zombie.iso.objects.IsoTree | getName | 1 | N | 1.19 | list | ui |
| M | zombie.iso.objects.IsoTree | hasModData | 1 | N | 1.19 | list | other |
| M | zombie.worldMap.symbols.MapSymbolDefinitions$MapSymbolDefinition | getTab | 1 | H | 1.02 | list | - |
| M | zombie.worldMap.UIWorldMapV3 | addImagePyramid | 1 | N | 1.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | clearData | 1 | N | 1.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | clearImages | 1 | N | 1.00 | list | other |
| M | zombie.iso.worldgen.WorldGenUtils | generateSeed | 1 | N | 1.00 | list | - |
| M | zombie.worldMap.UIWorldMapV3 | getImagePyramidHeightInSquares | 1 | N | 1.00 | list | - |
| M | zombie.worldMap.UIWorldMapV3 | getImagePyramidWidthInSquares | 1 | N | 1.00 | list | - |
| M | zombie.worldMap.UIWorldMapV3 | setBoundsInSquares | 1 | N | 1.00 | list | ui |
| M | zombie.iso.IsoWorld | setGameMode | 1 | N | 1.00 | list | ui |
| M | zombie.iso.IsoWorld | setMap | 1 | N | 1.00 | list | ui |
| M | zombie.iso.IsoWorld | setPreset | 1 | N | 1.00 | list | other |
| M | zombie.iso.sprite.IsoSpriteManager | getSprite | 1 | N | 0.93 | list | other |
| M | zombie.vehicles.VehiclePart | setRandomCondition | 1 | N | 0.84 | list | ui |
| M | zombie.vehicles.VehiclePart | getVehicle | 1 | N | 0.83 | list | ui |
| M | zombie.iso.IsoWorld | registerWaterZone | 1 | N | 0.82 | list | other |
| M | zombie.worldMap.symbols.MapSymbolDefinitions | getSymbolById | 1 | H | 0.60 | list | - |
| M | zombie.iso.IsoWorld | getCell | 1 | N | 0.47 | impl | other |
| M | zombie.vehicles.VehiclePart | getId | 1 | N | 0.44 | list | ui |
| M | zombie.vehicles.VehiclePart | getDoor | 1 | N | 0.42 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | getObjectsAdjacentTo | 1 | N | 0.38 | list | - |
| M | zombie.iso.IsoGridSquare | AddSpecialObject | 1 | N | 0.28 | list | other |
| M | zombie.iso.objects.IsoFeedingTrough | getContainer | 1 | N | 0.27 | list | other |
| M | zombie.iso.IsoObject | getObjectIndex | 1 | N | 0.26 | list | - |
| M | zombie.iso.IsoGridSquare | transmitRemoveItemFromSquare | 1 | N | 0.26 | list | other |
| M | zombie.iso.objects.IsoThumpable | setBlockAllTheSquare | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setCanBarricade | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setCanBePlastered | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setCanPassThrough | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setCrossSpeed | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setHealth | 1 | N | 0.24 | list | ui |
| M | zombie.iso.objects.IsoThumpable | setIsContainer | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setIsDismantable | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setIsDoor | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setIsDoorFrame | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setIsHoppable | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setIsThumpable | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setMaxHealth | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setModData | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | setName | 1 | N | 0.24 | list | other |
| M | zombie.iso.objects.IsoThumpable | setSpecialTooltip | 1 | N | 0.24 | list | ui |
| M | zombie.iso.objects.IsoThumpable | setThumpDmg | 1 | N | 0.24 | list | - |
| M | zombie.iso.objects.IsoThumpable | transmitCompleteItemToClients | 1 | N | 0.24 | list | other |
| M | zombie.vehicles.BaseVehicle | isGoodCar | 1 | N | 0.22 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | finishedWithList | 1 | N | 0.21 | list | - |
| M | zombie.GameTime | getMonth | 1 | N | 0.21 | list | other |
| M | zombie.iso.TileOverlays | addOverlays | 1 | N | 0.20 | list | other |
| M | zombie.iso.IsoWorld | checkVehiclesZones | 1 | N | 0.18 | list | other |
| M | zombie.vehicles.VehiclePart | getTable | 1 | N | 0.18 | list | ui |
| M | zombie.iso.SearchMode$SearchModeFloat | setTargets | 1 | N | 0.17 | list | - |
| G |  | getClimateManager | 1 | N | 0.16 | list | other |
| M | zombie.globalObjects.SGlobalObjectSystem | getObjectAt | 1 | N | 0.16 | list | - |
| M | zombie.globalObjects.SGlobalObject | getX | 1 | N | 0.16 | list | ui |
| M | zombie.globalObjects.SGlobalObject | getY | 1 | N | 0.16 | list | ui |
| M | zombie.globalObjects.SGlobalObject | getZ | 1 | N | 0.16 | list | other |
| M | zombie.worldMap.symbols.MapSymbolDefinitions$MapSymbolDefinition | getId | 1 | H | 0.15 | list | ui |
| M | zombie.worldMap.symbols.MapSymbolDefinitions | getSymbolByIndex | 1 | H | 0.15 | list | other |
| M | zombie.vehicles.BaseVehicle | getScript | 1 | N | 0.14 | list | ui |
| M | zombie.iso.IsoObject | setSpriteFromName | 1 | N | 0.13 | list | - |
| M | zombie.vehicles.VehiclePart | setContainerContentAmount | 1 | N | 0.11 | list | ui |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setAnchor | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setApplyZoom | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setMatchPerspective | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setMaxZoom | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setMinZoom | 1 | H | 0.10 | list | ui |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setRGBA | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setRotation | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setScale | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2$WorldMapTextSymbolV2 | setUserDefined | 1 | H | 0.10 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2 | addUntranslatedText | 1 | H | 0.10 | list | other |
| M | zombie.vehicles.VehiclePart | createSpotLight | 1 | N | 0.09 | list | ui |
| M | zombie.vehicles.VehiclePart | getWheelIndex | 1 | N | 0.09 | list | ui |
| M | zombie.vehicles.VehicleDoor | setLockBroken | 1 | N | 0.09 | list | ui |
| M | zombie.vehicles.VehicleDoor | setLocked | 1 | N | 0.09 | list | ui |
| M | zombie.iso.IsoObject | setName | 1 | N | 0.09 | list | other |
| M | zombie.vehicles.VehicleDoor | setOpen | 1 | N | 0.09 | list | ui |
| M | zombie.vehicles.BaseVehicle | setTireRemoved | 1 | N | 0.09 | list | ui |
| M | zombie.globalObjects.CGlobalObjectSystem | getModData | 1 | N | 0.08 | list | other |
| M | zombie.globalObjects.SGlobalObjectSystem | getModData | 1 | N | 0.08 | list | other |
| M | zombie.globalObjects.CGlobalObjectSystem | getObjectCount | 1 | N | 0.08 | list | - |
| M | zombie.globalObjects.SGlobalObjectSystem | addGlobalObjectOnClient | 1 | N | 0.08 | list | - |
| M | zombie.globalObjects.SGlobalObjectSystem | newObject | 1 | N | 0.08 | list | - |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapPolygonStyleLayerV1 | addFill | 1 | H | 0.07 | list | ui |
| M | zombie.iso.weather.ClimateManager | getDayLightStrength | 1 | N | 0.07 | list | other |
| S | GameTime | getInstance | 1 | N | 0.07 | list | ui |
| M | zombie.iso.IsoGridSquare | getLightLevel | 1 | N | 0.07 | list | other |
| M | zombie.GameTime | getModData | 1 | N | 0.07 | list | other |
| M | zombie.vehicles.BaseVehicle | getPartById | 1 | N | 0.07 | list | ui |
| M | zombie.iso.objects.IsoFeedingTrough | getSquare | 1 | N | 0.07 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | loadedWorldVersion | 1 | N | 0.07 | list | - |
| M | zombie.vehicles.VehicleDoor | isLocked | 1 | N | 0.04 | list | ui |
| M | zombie.vehicles.VehicleDoor | isOpen | 1 | N | 0.04 | list | ui |
| M | zombie.iso.IsoObject | setSpecialTooltip | 1 | N | 0.04 | list | ui |
| M | zombie.iso.IsoObject | setSprite | 1 | N | 0.04 | list | - |
| M | zombie.worldMap.styles.WorldMapStyleV2$WorldMapTextStyleLayerV1 | addFill | 1 | H | 0.04 | list | ui |
| M | zombie.iso.objects.IsoFeedingTrough | getMaxWater | 1 | N | 0.04 | list | - |
| M | zombie.iso.IsoObject | transmitUpdatedSpriteToClients | 1 | N | 0.04 | list | other |
| M | zombie.iso.objects.IsoFeedingTrough | checkOverlayFull | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | getAllFeedingTypes | 1 | N | 0.03 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getBarnClutter | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode$PlayerSearchMode | getBlur | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode$PlayerSearchMode | getDarkness | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode$PlayerSearchMode | getDesat | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode$PlayerSearchMode | getGradientWidth | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | getLinkedX | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | getLinkedY | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | getMasterTrough | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | getMaxFeed | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode$PlayerSearchMode | getRadius | 1 | N | 0.03 | list | other |
| M | zombie.iso.objects.IsoFeedingTrough | getWater | 1 | N | 0.03 | list | - |
| M | zombie.iso.objects.IsoFeedingTrough | initWithDef | 1 | N | 0.03 | list | - |
| M | zombie.iso.SearchMode | setEnabled | 1 | N | 0.03 | list | ui |
| M | zombie.iso.objects.IsoFeedingTrough | setNorth | 1 | N | 0.03 | list | - |
| M | zombie.iso.IsoWorld | setWorld | 1 | N | 0.03 | list | ui |
| M | zombie.iso.objects.IsoFeedingTrough | transmitCompleteItemToClients | 1 | N | 0.03 | list | other |
| M | zombie.worldMap.UIWorldMap | getAPIv3 | 1 | H | 0.03 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV1 | newPolygonLayer | 1 | H | 0.03 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapPolygonStyleLayerV1 | setFilter | 1 | H | 0.03 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapPolygonStyleLayerV1 | setMinZoom | 1 | H | 0.03 | list | ui |
| M | zombie.worldMap.UIWorldMap | getAPIv1 | 1 | H | 0.02 | list | ui |
| M | zombie.vehicles.VehiclePart | createSignalDevice | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | generatePresets | 1 | N | 0.02 | list | ui |
| M | zombie.vehicles.VehicleType | getBaseVehicleQuality | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getBaseVolumeRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getDeviceName | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getIsHighTier | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getIsTelevision | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getIsTwoWay | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getMaxChannelRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getMediaType | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getMicRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getMinChannelRange | 1 | N | 0.02 | list | ui |
| M | zombie.vehicles.BaseVehicle | getSquare | 1 | N | 0.02 | list | ui |
| M | zombie.iso.IsoGridSquare | getSquareRegion | 1 | N | 0.02 | list | - |
| M | zombie.radio.devices.DeviceData | getTransmitRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | getUseDelta | 1 | N | 0.02 | list | ui |
| M | zombie.vehicles.BaseVehicle | getVehicleType | 1 | N | 0.02 | list | ui |
| M | zombie.GameTime | getWorldAgeHours | 1 | N | 0.02 | impl | other |
| M | zombie.vehicles.BaseVehicle | isCreated | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setBaseVolumeRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setDeviceName | 1 | N | 0.02 | list | ui |
| M | zombie.vehicles.BaseVehicle | setEngineFeature | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setIsBatteryPowered | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setIsHighTier | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setIsPortable | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setIsTelevision | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setIsTwoWay | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setMaxChannelRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setMediaType | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setMicRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setMinChannelRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setRandomChannel | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setTransmitRange | 1 | N | 0.02 | list | ui |
| M | zombie.radio.devices.DeviceData | setUseDelta | 1 | N | 0.02 | list | ui |
| M | zombie.worldMap.UIWorldMapV1 | addImages | 1 | H | 0.02 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | endDirectoryData | 1 | H | 0.02 | list | other |
| M | zombie.iso.BrokenFences | addBrokenTiles | 1 | N | 0.02 | list | - |
| M | zombie.iso.BrokenFences | addDebrisTiles | 1 | N | 0.02 | list | - |
| M | zombie.iso.BentFences | addFenceTiles | 1 | N | 0.02 | list | - |
| M | zombie.iso.ContainerOverlays | addOverlays | 1 | N | 0.02 | list | other |
| M | zombie.randomizedWorld.RandomizedWorldBase | getBBQClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getBathroomSinkClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getBeachPartyClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getBedClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getCafeClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getCarpentryToolClutter | 1 | N | 0.02 | list | - |
| G |  | getClimateMoon | 1 | N | 0.02 | list | other |
| M | zombie.iso.weather.ClimateManager | getColFog | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getColFogLegacy | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getColFogNew | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getColNightMoon | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getColNightNoMoon | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getDeadEndClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getDormClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getFarmStorageClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getFogTintStorm | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getFogTintTropical | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getFootballNightDrinks | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getFootballNightSnacks | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getGarageStorageClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getGigamartClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getGroceryClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHairSalonClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHallClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHenDoDrinks | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHenDoSnacks | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHoedownClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getHousePartyClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getJudgeClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getKidClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getKitchenCounterClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getKitchenSinkClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getKitchenStoveClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getLaundryRoomClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getLivingroomClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.IsoWorld | getLuaTraits | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoMetaGrid | getMaxX | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoMetaGrid | getMaxY | 1 | N | 0.02 | list | other |
| M | zombie.randomizedWorld.RandomizedWorldBase | getMedicalClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.IsoMetaGrid | getMinX | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoMetaGrid | getMinY | 1 | N | 0.02 | list | other |
| M | zombie.randomizedWorld.RandomizedWorldBase | getMurderSceneClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getNastyMattressClutter | 1 | N | 0.02 | list | - |
| M | zombie.globalObjects.SGlobalObjectSystem | getObjectsInChunk | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOfficeCarDealerClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOfficeOtherClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOfficePaperworkClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOfficePenClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOfficeTreatClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOldShelterClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getOvenFoodClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getPillowClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getPokerNightClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getPrecipitationIntensity | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoPuddles | getPuddlesSize | 1 | N | 0.02 | list | - |
| M | zombie.radio.ZomboidRadio | getRandomFrequency | 1 | N | 0.02 | list | ui |
| M | zombie.iso.IsoWorld | getRandomizedWorldBase | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getRichJerkClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getSadCampsiteClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.SearchMode | getSearchModeForPlayer | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getSeason | 1 | N | 0.02 | list | other |
| M | zombie.iso.worldgen.WorldGenParams | getSeedString | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getSidetableClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getSnowStrength | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getSurvivalistCampsiteClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getTwiggyClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getUtilityToolClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getVanCampClutter | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getWatchClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.ClimateManager | getWeatherPeriod | 1 | N | 0.02 | list | - |
| M | zombie.randomizedWorld.RandomizedWorldBase | getWoodcraftClutter | 1 | N | 0.02 | list | - |
| M | zombie.iso.IsoWorld | getWorld | 1 | N | 0.02 | list | ui |
| M | zombie.iso.IsoWorld | registerNavZones | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoWorld | removeZonesForLotDirectory | 1 | N | 0.02 | list | other |
| M | zombie.worldMap.WorldMapSettings | setBoolean | 1 | H | 0.02 | list | other |
| M | zombie.iso.IsoWorld | setLuaPlayerDesc | 1 | N | 0.02 | list | ui |
| M | zombie.iso.IsoWorld | setLuaPosX | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoWorld | setLuaPosY | 1 | N | 0.02 | list | other |
| M | zombie.iso.IsoWorld | setLuaPosZ | 1 | N | 0.02 | list | other |
| M | zombie.iso.worldgen.WorldGenParams | setSeedString | 1 | N | 0.02 | list | - |
| M | zombie.worldMap.styles.WorldMapStyleV2 | newTextLayer | 1 | H | 0.01 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV2$WorldMapTextStyleLayerV1 | setFont | 1 | H | 0.01 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV2$WorldMapTextStyleLayerV1 | setLineHeight | 1 | H | 0.01 | list | other |
| M | zombie.iso.IsoGridSquare | has | 1 | H | 0.01 | list | ui |
| M | zombie.globalObjects.CGlobalObject | getModData | 1 | L | 0.01 | list | other |
| M | zombie.globalObjects.CGlobalObject | getX | 1 | L | 0.01 | list | ui |
| M | zombie.globalObjects.CGlobalObject | getY | 1 | L | 0.01 | list | ui |
| M | zombie.globalObjects.CGlobalObject | getZ | 1 | L | 0.01 | list | other |
| M | zombie.globalObjects.CGlobalObjectSystem | newObject | 1 | L | 0.01 | list | - |
| M | zombie.vehicles.BaseVehicle | setAlarmed | 1 | N | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | zoomAt | 1 | H | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | getStyleAPI | 1 | H | 0.01 | list | other |
| M | zombie.iso.objects.IsoFeedingTrough | addWater | 1 | N | 0.01 | list | other |
| M | zombie.iso.IsoGridSquare | getAdjacentSquare | 1 | H | 0.01 | list | - |
| M | zombie.iso.weather.ClimateManager | getSeasonName | 1 | N | 0.01 | list | - |
| M | zombie.worldMap.WorldMapSettings | setDouble | 1 | H | 0.01 | list | other |
| M | zombie.worldMap.UIWorldMap | AddChild | 1 | H | 0.01 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV2$WorldMapPyramidStyleLayerV1 | addFill | 1 | H | 0.01 | list | ui |
| M | zombie.worldMap.UIWorldMap | bringToTop | 1 | H | 0.01 | list | ui |
| M | zombie.iso.IsoObjectPicker | PickDoor | 1 | H | 0.00 | list | - |
| M | zombie.iso.IsoObjectPicker | PickHoppable | 1 | H | 0.00 | list | - |
| M | zombie.iso.IsoObjectPicker | PickThumpable | 1 | H | 0.00 | list | - |
| M | zombie.iso.IsoObjectPicker | PickTree | 1 | H | 0.00 | list | - |
| M | zombie.iso.IsoObjectPicker | PickWindow | 1 | H | 0.00 | list | - |
| M | zombie.iso.IsoObjectPicker | PickWindowFrame | 1 | H | 0.00 | list | - |
| M | zombie.worldMap.UIWorldMapV1 | addData | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.symbols.WorldMapSymbolsV2 | addTranslatedText | 1 | H | 0.00 | list | other |
| M | zombie.iso.IsoGridSquare | canStand | 1 | H | 0.00 | list | - |
| M | zombie.worldMap.UIWorldMapV1 | getStyleAPI | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV2 | indexOfLayer | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | setBoolean | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.streets.WorldMapStreetsV1 | addStreetData | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV1 | clear | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV1 | clearData | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.streets.WorldMapStreetsV1 | clearStreetData | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | getMaxXInSquares | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | getMaxYInSquares | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | getMinXInSquares | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | getMinYInSquares | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.symbols.MapSymbolDefinitions | getSymbolCount | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV2 | moveLayer | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV2 | newPyramidLayer | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.WorldMapSettings | save | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setAnchorBottom | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setAnchorLeft | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setAnchorRight | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setAnchorTop | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMapV1 | setBackgroundRGBA | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | setBoundsFromWorld | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV3 | setMapItem | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.styles.WorldMapStyleV2$WorldMapPyramidStyleLayerV1 | setPyramidFileName | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | setUnvisitedGridRGBA | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMapV1 | setUnvisitedRGBA | 1 | H | 0.00 | list | other |
| M | zombie.worldMap.UIWorldMap | setVisible | 1 | H | 0.00 | list | ui |

## items and inventory (293 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| M | zombie.inventory.ItemContainer | getParent | 28 | HLN | 2.24 | list | ui |
| M | zombie.inventory.ItemContainer | isEmpty | 28 | HLN | 0.87 | list | ui |
| M | zombie.inventory.ItemContainer | getEffectiveCapacity | 28 | HLN | 0.36 | impl | other |
| M | zombie.inventory.ItemContainer | getContainingItem | 28 | HLN | 0.30 | list | - |
| M | zombie.inventory.ItemContainer | getOutermostContainer | 28 | HLN | 0.18 | list | - |
| M | zombie.inventory.ItemContainer | getVehiclePart | 28 | HLN | 0.18 | list | - |
| M | zombie.inventory.ItemContainer | isEmptyOrUnwanted | 28 | HLN | 0.18 | list | - |
| M | zombie.inventory.ItemContainer | getType | 28 | HLN | 0.14 | list | ui |
| M | zombie.inventory.ItemContainer | getCapacityWeight | 26 | HLN | 2.00 | impl | other |
| M | zombie.inventory.ItemContainer | isOccupiedVehicleSeat | 25 | HL | 1.00 | list | - |
| M | zombie.inventory.types.HandWeapon | getTex | 17 | H | 10.61 | list | - |
| M | zombie.inventory.types.HandWeapon | getA | 17 | H | 1.00 | list | ui |
| M | zombie.inventory.types.HandWeapon | getB | 17 | H | 1.00 | list | ui |
| M | zombie.inventory.types.HandWeapon | getG | 17 | H | 1.00 | list | ui |
| M | zombie.inventory.types.HandWeapon | getR | 17 | H | 1.00 | list | ui |
| M | zombie.scripting.objects.Item | getDisplayName | 16 | HN | 5.46 | list | other |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getParent | 15 | H | 1207.96 | list | ui |
| S | BaseCraftingLogic | getFavouriteModDataString | 15 | H | 599.88 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getTranslationName | 15 | H | 9.89 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getTooltip | 15 | H | 9.27 | list | other |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getCachedRecipeInfo | 15 | H | 9.20 | list | - |
| M | zombie.entity.components.crafting.BaseCraftingLogic$CachedRecipeInfo | isValid | 15 | H | 9.20 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getRequiredSkillCount | 15 | H | 9.04 | list | other |
| M | zombie.entity.components.crafting.BaseCraftingLogic$CachedRecipeInfo | isCanPerform | 15 | H | 8.32 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | canBeDoneInDark | 15 | H | 8.27 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | isCanWalk | 15 | H | 8.27 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | needToBeLearn | 15 | H | 8.27 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | isInHandCraftCraft | 15 | H | 8.27 | list | other |
| M | zombie.scripting.objects.Item | getFullName | 15 | H | 4.26 | list | other |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getRecipeData | 15 | H | 3.05 | list | - |
| M | zombie.scripting.objects.Item | getB | 15 | H | 3.04 | list | ui |
| M | zombie.scripting.objects.Item | getG | 15 | H | 3.04 | list | ui |
| M | zombie.scripting.objects.Item | getR | 15 | H | 3.04 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getRecipe | 15 | H | 2.75 | list | other |
| M | zombie.scripting.entity.components.crafting.OutputScript | getResourceType | 15 | H | 2.43 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | cachedCanPerformCurrentRecipe | 15 | H | 1.39 | list | - |
| M | zombie.scripting.entity.components.crafting.OutputScript | isVariableAmount | 15 | H | 1.22 | list | ui |
| M | zombie.entity.components.crafting.recipe.OutputMapper | getOutputItem | 15 | H | 1.21 | list | other |
| M | zombie.scripting.entity.components.crafting.OutputScript | getOutputMapper | 15 | H | 1.21 | list | other |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | isCraftActionInProgress | 15 | H | 1.06 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe$RequiredSkill | getLevel | 15 | H | 1.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getRequiredSkill | 15 | H | 1.01 | list | other |
| S | CraftRecipeManager | hasPlayerRequiredSkill | 15 | H | 1.01 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getTime | 15 | H | 0.91 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | requiresSpecificWorkstation | 15 | H | 0.48 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | couldBenefitFromRecipeAtHand | 15 | H | 0.48 | list | - |
| M | zombie.inventory.ItemContainer | containsTagRecurse | 6 | H | 3.98 | list | - |
| M | zombie.inventory.ItemContainer | containsTypeRecurse | 6 | H | 3.98 | list | - |
| M | zombie.inventory.types.InventoryContainer | getTex | 4 | HLN | 2.88 | list | - |
| M | zombie.inventory.types.Clothing | getDisplayCategory | 4 | HLN | 1.97 | list | other |
| M | zombie.inventory.types.InventoryContainer | getDisplayCategory | 4 | HLN | 1.94 | list | other |
| M | zombie.inventory.types.Literature | getDisplayCategory | 4 | HLN | 1.93 | list | other |
| M | zombie.inventory.types.Clothing | getName | 4 | HLN | 1.01 | list | ui |
| M | zombie.inventory.types.InventoryContainer | getName | 4 | HLN | 0.98 | list | ui |
| M | zombie.inventory.types.Literature | getName | 4 | HLN | 0.97 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getPossibleCraftCount | 4 | H | 0.01 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | checkValidRecipeSelected | 4 | H | 0.00 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | filterRecipeList | 4 | H | 0.00 | list | other |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getRecipe | 3 | H | 2.56 | list | other |
| M | zombie.inventory.types.Clothing | getFluidContainer | 3 | HN | 1.92 | list | - |
| M | zombie.inventory.ItemContainer | isLockedToCharacter | 3 | HN | 1.92 | list | - |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getType | 3 | H | 1.63 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getOnAddToMenu | 3 | H | 1.62 | list | other |
| M | zombie.scripting.ui.XuiLuaStyle$XuiBoolean | getType | 3 | H | 1.08 | list | ui |
| M | zombie.inventory.types.Literature | IsLiterature | 3 | HN | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | isFavorite | 3 | HN | 0.96 | list | - |
| M | zombie.scripting.ui.XuiLuaStyle$XuiDouble | getType | 3 | H | 0.90 | list | ui |
| M | zombie.inventory.ItemContainer | AddItem | 3 | HLN | 0.27 | impl | other |
| M | zombie.inventory.ItemContainer | getItems | 3 | HLN | 0.25 | impl | other |
| M | zombie.scripting.ui.XuiLuaStyle$XuiBoolean | getAutoApplyMode | 3 | H | 0.22 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiBoolean | isValueSet | 3 | H | 0.22 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiBoolean | value | 3 | H | 0.22 | list | ui |
| M | zombie.scripting.ui.XuiSkin | get | 3 | H | 0.20 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiDouble | getAutoApplyMode | 3 | H | 0.18 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiDouble | isValueSet | 3 | H | 0.18 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiDouble | value | 3 | H | 0.18 | list | ui |
| M | zombie.inventory.types.Clothing | IsFood | 3 | HLN | 0.09 | list | - |
| M | zombie.inventory.types.Clothing | getUnequippedWeight | 3 | HLN | 0.09 | list | other |
| M | zombie.inventory.types.Clothing | isHidden | 3 | HLN | 0.09 | list | other |
| M | zombie.scripting.ui.XuiLuaStyle | getVars | 3 | H | 0.09 | list | other |
| M | zombie.scripting.ui.XuiLuaStyle$XuiFontType | getType | 3 | H | 0.05 | list | ui |
| M | zombie.inventory.types.Literature | IsFood | 3 | HLN | 0.04 | list | - |
| M | zombie.inventory.types.Literature | getUnequippedWeight | 3 | HLN | 0.04 | list | other |
| M | zombie.inventory.types.Literature | isHidden | 3 | HLN | 0.04 | list | other |
| M | zombie.scripting.ui.XuiSkin | getDefault | 3 | H | 0.04 | list | other |
| M | zombie.inventory.types.InventoryContainer | hasTag | 3 | HLN | 0.03 | list | other |
| M | zombie.inventory.types.Literature | hasTag | 3 | HLN | 0.03 | list | other |
| M | zombie.inventory.types.InventoryContainer | isItemType | 3 | HLN | 0.03 | list | other |
| M | zombie.inventory.types.Literature | isItemType | 3 | HLN | 0.03 | list | other |
| M | zombie.inventory.ItemContainer | setDrawDirty | 3 | HLN | 0.03 | list | - |
| M | zombie.scripting.ui.XuiSkin | color | 3 | H | 0.03 | list | other |
| M | zombie.inventory.types.InventoryContainer | IsFood | 3 | HLN | 0.02 | list | - |
| M | zombie.inventory.types.InventoryContainer | getUnequippedWeight | 3 | HLN | 0.02 | list | other |
| M | zombie.inventory.types.InventoryContainer | isHidden | 3 | HLN | 0.02 | list | other |
| M | zombie.inventory.ItemContainer | contains | 3 | HLN | 0.02 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiFontType | getAutoApplyMode | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiFontType | isValueSet | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiFontType | value | 3 | H | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getCategoryList | 3 | H | 0.01 | list | - |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNodeCollection | getNodes | 3 | H | 0.01 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getRecipeList | 3 | H | 0.01 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | setRecipe | 3 | H | 0.01 | list | - |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getOutputs | 3 | H | 0.01 | list | other |
| M | zombie.scripting.entity.components.crafting.OutputScript | getCreateToItemScript | 3 | H | 0.00 | list | ui |
| M | zombie.scripting.entity.components.crafting.OutputScript | getIntAmount | 3 | H | 0.00 | list | ui |
| M | zombie.scripting.entity.components.crafting.OutputScript | getIntMaxAmount | 3 | H | 0.00 | list | ui |
| M | zombie.scripting.entity.components.crafting.OutputScript | getPossibleResultItems | 3 | H | 0.00 | list | other |
| M | zombie.scripting.entity.components.crafting.OutputScript | isAutomationOnly | 3 | H | 0.00 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | isAllowBatchCraft | 3 | H | 0.00 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | isAnySurfaceCraft | 3 | H | 0.00 | list | other |
| M | zombie.scripting.objects.Item | isItemType | 3 | H | 0.00 | list | other |
| M | zombie.scripting.ScriptManager | FindItem | 2 | N | 106.28 | list | other |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getExpandedState | 2 | H | 8.21 | list | - |
| M | zombie.inventory.types.HandWeapon | getDisplayCategory | 2 | H | 5.78 | list | other |
| M | zombie.inventory.types.HandWeapon | getFluidContainer | 2 | H | 5.75 | list | - |
| M | zombie.inventory.types.HandWeapon | getJobDelta | 2 | H | 5.75 | list | other |
| M | zombie.inventory.types.HandWeapon | getWorldItem | 2 | H | 5.75 | list | other |
| M | zombie.inventory.types.Clothing | updateAge | 2 | H | 5.43 | list | other |
| M | zombie.inventory.types.Clothing | updateWetness | 2 | H | 5.43 | list | other |
| M | zombie.inventory.types.Food | updateAge | 2 | H | 4.79 | impl | other |
| M | zombie.inventory.types.HandWeapon | getScriptItem | 2 | H | 3.65 | list | other |
| M | zombie.inventory.types.HandWeapon | getName | 2 | H | 2.90 | list | ui |
| M | zombie.inventory.types.HandWeapon | IsLiterature | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | getItemHeat | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.Food | getTex | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.Clothing | getTex | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.Literature | getTex | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | hasBeenHeard | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | hasBeenSeen | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | isBroken | 2 | H | 2.88 | list | other |
| M | zombie.inventory.types.HandWeapon | isFavorite | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | isNoRecipes | 2 | H | 2.88 | list | - |
| M | zombie.inventory.types.HandWeapon | isUnwanted | 2 | H | 2.88 | list | other |
| M | zombie.inventory.types.HandWeapon | updateAge | 2 | H | 2.88 | list | other |
| M | zombie.inventory.types.HandWeapon | getDisplayName | 2 | H | 2.43 | list | other |
| M | zombie.inventory.types.Food | getDisplayCategory | 2 | H | 1.93 | list | other |
| M | zombie.inventory.types.Food | getFluidContainer | 2 | H | 1.92 | list | - |
| M | zombie.inventory.types.InventoryContainer | getFluidContainer | 2 | H | 1.92 | list | - |
| M | zombie.inventory.types.Literature | getFluidContainer | 2 | H | 1.92 | list | - |
| M | zombie.inventory.types.Food | getJobDelta | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.InventoryContainer | getJobDelta | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Clothing | getJobDelta | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Literature | getJobDelta | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Food | getWorldItem | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.InventoryContainer | getWorldItem | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Clothing | getWorldItem | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Literature | getWorldItem | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.InventoryContainer | updateAge | 2 | H | 1.92 | list | other |
| M | zombie.inventory.types.Food | getName | 2 | H | 0.97 | list | ui |
| M | zombie.inventory.types.Food | IsLiterature | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | IsLiterature | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | IsLiterature | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | getHeat | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Food | getItemHeat | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | getItemHeat | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | getItemHeat | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | getItemHeat | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | getLearnedRecipes | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Literature | getNumberOfPages | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Literature | getSkillTrained | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Food | hasBeenHeard | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | hasBeenHeard | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | hasBeenHeard | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | hasBeenHeard | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | hasBeenSeen | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | hasBeenSeen | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | hasBeenSeen | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | hasBeenSeen | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | hasModData | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Food | isBroken | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.InventoryContainer | isBroken | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Clothing | isBroken | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Literature | isBroken | 2 | H | 0.96 | list | other |
| M | zombie.inventory.ItemContainer | isDrawDirty | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | isFavorite | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | isFavorite | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | isFavorite | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | isFrozen | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | isNoRecipes | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.InventoryContainer | isNoRecipes | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Clothing | isNoRecipes | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Literature | isNoRecipes | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | isTainted | 2 | H | 0.96 | list | - |
| M | zombie.inventory.types.Food | isUnwanted | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.InventoryContainer | isUnwanted | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Clothing | isUnwanted | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Literature | isUnwanted | 2 | H | 0.96 | list | other |
| M | zombie.inventory.types.Literature | updateAge | 2 | H | 0.96 | list | other |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getChildren | 2 | H | 0.91 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | isCharacterInRangeOfWorkbench | 2 | H | 0.32 | list | - |
| M | zombie.inventory.types.Clothing | getClothingItem | 2 | N | 0.24 | list | other |
| M | zombie.inventory.types.Clothing | getCategory | 2 | LN | 0.09 | list | ui |
| M | zombie.inventory.types.Clothing | hasTag | 2 | LN | 0.09 | list | other |
| M | zombie.inventory.types.Clothing | isItemType | 2 | LN | 0.09 | list | other |
| M | zombie.inventory.types.Clothing | getVisual | 2 | N | 0.08 | list | other |
| M | zombie.inventory.ItemContainer | getItemsFromCategory | 2 | LN | 0.06 | list | - |
| M | zombie.scripting.objects.CharacterProfession | getName | 2 | N | 0.05 | list | ui |
| M | zombie.inventory.types.InventoryContainer | getInventory | 2 | LN | 0.04 | impl | other |
| M | zombie.inventory.ItemContainer | getMaxWeight | 2 | LN | 0.03 | impl | other |
| M | zombie.inventory.types.HandWeapon | hasTag | 2 | H | 0.02 | list | other |
| M | zombie.inventory.types.ComboItem | IsFood | 2 | LN | 0.02 | list | - |
| M | zombie.inventory.ItemContainer | clear | 2 | LN | 0.02 | list | ui |
| M | zombie.inventory.types.InventoryContainer | getCategory | 2 | LN | 0.02 | list | ui |
| M | zombie.inventory.types.Literature | getCategory | 2 | LN | 0.02 | list | ui |
| M | zombie.inventory.types.ComboItem | getName | 2 | LN | 0.02 | list | ui |
| M | zombie.inventory.types.ComboItem | getUnequippedWeight | 2 | LN | 0.02 | list | other |
| M | zombie.inventory.types.InventoryContainer | getVisual | 2 | LN | 0.02 | list | other |
| M | zombie.inventory.types.ComboItem | isHidden | 2 | LN | 0.02 | list | other |
| M | zombie.inventory.ItemContainer | removeItemsFromProcessItems | 2 | LN | 0.02 | list | - |
| M | zombie.inventory.ItemContainer | getCustomName | 2 | LN | 0.01 | list | - |
| M | zombie.inventory.ItemContainer | isExplored | 2 | LN | 0.01 | list | - |
| M | zombie.inventory.types.ComboItem | getDisplayCategory | 2 | LN | 0.01 | list | other |
| M | zombie.scripting.objects.Item | getObsolete | 1 | N | 55.93 | list | other |
| M | zombie.scripting.objects.Item | getActualWeight | 1 | N | 27.97 | list | other |
| M | zombie.scripting.objects.Item | getIcon | 1 | N | 27.97 | list | other |
| M | zombie.scripting.ScriptManager | getItem | 1 | N | 27.97 | list | other |
| M | zombie.scripting.objects.Item | setCanBeForaged | 1 | N | 27.97 | list | other |
| M | zombie.scripting.objects.Item | addForageFocusCategory | 1 | N | 11.65 | list | other |
| M | zombie.vehicles.VehiclePart | getInventoryItem | 1 | N | 1.73 | list | ui |
| M | zombie.inventory.types.ComboItem | getConditionMax | 1 | N | 1.56 | list | other |
| S | ItemCodeOnCreate | onCreateRecipeMagazine | 1 | N | 0.92 | list | - |
| M | zombie.vehicles.VehiclePart | setInventoryItem | 1 | N | 0.82 | list | ui |
| M | zombie.inventory.types.ComboItem | getCondition | 1 | N | 0.78 | list | other |
| M | zombie.inventory.types.ComboItem | setConditionMax | 1 | N | 0.78 | list | other |
| M | zombie.inventory.types.Literature | IsMap | 1 | N | 0.50 | list | - |
| M | zombie.inventory.types.Radio | getDeviceData | 1 | N | 0.24 | list | - |
| M | zombie.inventory.types.Clothing | getDisplayName | 1 | N | 0.24 | list | other |
| M | zombie.scripting.ScriptManager | checkAutoLearn | 1 | N | 0.17 | list | - |
| G |  | getScriptManager | 1 | N | 0.17 | list | other |
| M | zombie.inventory.types.Clothing | getAttachmentsProvided | 1 | N | 0.14 | list | other |
| M | zombie.inventory.types.Clothing | getAttachedSlot | 1 | N | 0.09 | list | - |
| M | zombie.inventory.types.Clothing | getAttachmentReplacement | 1 | N | 0.09 | list | other |
| M | zombie.inventory.types.ComboItem | IsLiterature | 1 | N | 0.09 | list | - |
| M | zombie.inventory.types.ComboItem | IsMap | 1 | N | 0.09 | list | - |
| M | zombie.inventory.types.ComboItem | hasTag | 1 | N | 0.09 | list | other |
| M | zombie.inventory.types.HandWeapon | getModData | 1 | N | 0.07 | list | other |
| M | zombie.scripting.objects.VehicleScript | getName | 1 | N | 0.06 | list | ui |
| M | zombie.inventory.types.ComboItem | setMaxCapacity | 1 | N | 0.06 | list | - |
| M | zombie.inventory.types.DrainableComboItem | getConditionMax | 1 | N | 0.04 | list | other |
| M | zombie.inventory.types.Radio | getConditionMax | 1 | N | 0.04 | list | other |
| M | zombie.inventory.types.Clothing | IsClothing | 1 | N | 0.03 | list | - |
| M | zombie.inventory.types.Clothing | IsInventoryContainer | 1 | N | 0.03 | list | - |
| M | zombie.inventory.types.Clothing | copyPatchesTo | 1 | N | 0.03 | list | - |
| M | zombie.inventory.types.Clothing | getCondition | 1 | N | 0.03 | list | other |
| M | zombie.inventory.types.Clothing | getWetness | 1 | N | 0.03 | list | - |
| M | zombie.inventory.types.Clothing | hasModData | 1 | N | 0.03 | list | other |
| M | zombie.inventory.types.Clothing | setCondition | 1 | N | 0.03 | list | ui |
| M | zombie.inventory.types.Clothing | setFavorite | 1 | N | 0.03 | list | other |
| M | zombie.inventory.types.Clothing | setWetness | 1 | N | 0.03 | list | other |
| M | zombie.inventory.types.Clothing | synchWithVisual | 1 | N | 0.03 | list | - |
| M | zombie.inventory.ItemContainer | setExplored | 1 | N | 0.03 | list | - |
| M | zombie.inventory.types.HandWeapon | IsFood | 1 | H | 0.03 | list | - |
| M | zombie.inventory.types.HandWeapon | getUnequippedWeight | 1 | H | 0.03 | list | other |
| M | zombie.inventory.types.HandWeapon | isHidden | 1 | H | 0.03 | list | other |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTranslateString | getType | 1 | H | 0.02 | list | ui |
| M | zombie.inventory.types.DrainableComboItem | getCondition | 1 | N | 0.02 | list | other |
| M | zombie.inventory.types.Radio | getCondition | 1 | N | 0.02 | list | other |
| M | zombie.scripting.objects.VehicleScript | getEngineForce | 1 | N | 0.02 | list | other |
| M | zombie.scripting.objects.VehicleScript | getEngineLoudness | 1 | N | 0.02 | list | other |
| M | zombie.scripting.objects.VehicleScript | getEngineQuality | 1 | N | 0.02 | list | other |
| M | zombie.iso.objects.IsoFeedingTrough | getFluidContainer | 1 | N | 0.02 | list | - |
| M | zombie.scripting.objects.VehicleScript | getFullName | 1 | N | 0.02 | list | other |
| M | zombie.inventory.types.DrainableComboItem | setConditionMax | 1 | N | 0.02 | list | other |
| M | zombie.inventory.types.Radio | setConditionMax | 1 | N | 0.02 | list | other |
| M | zombie.inventory.types.DrainableComboItem | setUsedDelta | 1 | N | 0.02 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | addEventListener | 1 | H | 0.02 | list | ui |
| M | zombie.inventory.types.HandWeapon | isItemType | 1 | H | 0.02 | list | other |
| M | zombie.radio.scripting.RadioScriptManager | AddChannel | 1 | N | 0.02 | list | ui |
| M | zombie.inventory.types.InventoryContainer | getAttachedSlot | 1 | N | 0.02 | list | - |
| M | zombie.inventory.types.Literature | getAttachedSlot | 1 | N | 0.02 | list | - |
| M | zombie.inventory.ItemContainer | getFirstTagRecurse | 1 | N | 0.02 | list | other |
| M | zombie.inventory.ItemContainer | getFirstTypeRecurse | 1 | N | 0.02 | list | other |
| M | zombie.inventory.types.Literature | nameAfterDescriptor | 1 | N | 0.02 | list | other |
| S | ItemContainer | new | 1 | N | 0.02 | list | ui |
| M | zombie.radio.scripting.DynamicRadioChannel | setAirCounterMultiplier | 1 | N | 0.02 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | setContainers | 1 | H | 0.01 | list | - |
| M | zombie.inventory.types.Food | IsFood | 1 | H | 0.01 | list | - |
| M | zombie.inventory.types.Food | getHerbalistType | 1 | H | 0.01 | list | other |
| M | zombie.inventory.types.Food | getUnequippedWeight | 1 | H | 0.01 | list | other |
| M | zombie.inventory.types.Food | hasTag | 1 | H | 0.01 | list | other |
| M | zombie.inventory.types.Food | isHidden | 1 | H | 0.01 | list | other |
| M | zombie.inventory.types.Food | isItemType | 1 | H | 0.01 | list | other |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTranslateString | getAutoApplyMode | 1 | H | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getSelectedRecipeStyle | 1 | H | 0.01 | list | - |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getTitle | 1 | H | 0.01 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTranslateString | isValueSet | 1 | H | 0.01 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTranslateString | value | 1 | H | 0.01 | list | ui |
| M | zombie.inventory.ItemContainer | FindAndReturn | 1 | H | 0.00 | list | - |
| M | zombie.entity.components.spriteconfig.SpriteConfig | getMultiSquareMaster | 1 | H | 0.00 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getRecipeSortMode | 1 | H | 0.00 | list | - |
| S | CraftRecipeManager | queryRecipes | 1 | H | 0.00 | list | - |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | setRecipes | 1 | H | 0.00 | list | other |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | setSelectedRecipeStyle | 1 | H | 0.00 | list | - |

## ui elements (196 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| M | zombie.ui.UIElement | getYScroll | 43 | HLMN | 766.27 | list | ui |
| M | zombie.ui.UIElement | DrawTextureScaledColor | 43 | HLMN | 643.75 | list | ui |
| M | zombie.ui.UIElement | getHeight | 43 | HLMN | 441.07 | list | ui |
| M | zombie.ui.UIElement | getXScroll | 43 | HLMN | 256.00 | list | ui |
| M | zombie.ui.UIElement | getWidth | 43 | HLMN | 244.33 | list | ui |
| M | zombie.ui.UIElement | getScrollHeight | 43 | HLMN | 225.97 | list | ui |
| M | zombie.ui.UIElement | setX | 43 | HLMN | 214.57 | list | ui |
| M | zombie.ui.UIElement | setY | 43 | HLMN | 194.56 | list | ui |
| M | zombie.ui.UIElement | isMouseOver | 43 | HLMN | 192.69 | list | ui |
| M | zombie.ui.UIElement | DrawText | 43 | HLMN | 185.00 | list | ui |
| M | zombie.ui.UIElement | isVisible | 43 | HLMN | 121.56 | list | ui |
| M | zombie.ui.UIElement | getX | 43 | HLMN | 121.41 | list | ui |
| M | zombie.ui.UIElement | setWidth | 43 | HLMN | 116.35 | list | ui |
| M | zombie.ui.UIElement | setVisible | 43 | HLMN | 115.38 | list | ui |
| M | zombie.ui.UIElement | getY | 43 | HLMN | 110.98 | list | ui |
| M | zombie.ui.UIElement | setHeight | 43 | HLMN | 104.86 | list | ui |
| M | zombie.ui.UIElement | setYScroll | 43 | HLMN | 100.91 | list | ui |
| M | zombie.ui.UITransition | fraction | 43 | HLMN | 92.00 | list | ui |
| M | zombie.ui.UITransition | setFadeIn | 43 | HLMN | 92.00 | list | ui |
| M | zombie.ui.UITransition | update | 43 | HLMN | 92.00 | list | ui |
| M | zombie.ui.UIElement | getAbsoluteX | 41 | HLMN | 288.00 | list | ui |
| M | zombie.ui.UIElement | getAbsoluteY | 41 | HLMN | 282.00 | list | ui |
| M | zombie.ui.UIElement | clearStencilRect | 38 | HLMN | 22.00 | list | ui |
| M | zombie.ui.UIElement | setStencilRect | 38 | HLMN | 22.00 | list | ui |
| M | zombie.ui.UIElement | DrawTextCentre | 38 | HLMN | 10.95 | list | ui |
| M | zombie.ui.UIElement | DrawTextureColor | 35 | HLMN | 118.00 | list | ui |
| M | zombie.ui.UIElement | setScrollHeight | 34 | HLMN | 14.00 | list | ui |
| M | zombie.ui.UIElement | RemoveChild | 30 | HLMN | 0.72 | list | ui |
| M | zombie.ui.UIElement | AddChild | 29 | HLN | 15.13 | list | ui |
| M | zombie.ui.UIElement | isReallyVisible | 29 | HLN | 1.34 | list | ui |
| S | UIManager | getMoodleUI | 27 | HL | 0.17 | list | ui |
| M | zombie.ui.UIElement | DrawTextRight | 26 | HLN | 85.00 | list | ui |
| S | UIManager | RemoveElement | 26 | HLN | 1.00 | list | ui |
| M | zombie.ui.UIElement | DrawTextureScaledAspect | 25 | HL | 44.81 | list | ui |
| S | UIManager | setPlayerInventoryTooltip | 25 | HL | 0.34 | list | ui |
| M | zombie.ui.UIElement | clampToParentX | 23 | HMN | 42.00 | list | ui |
| M | zombie.ui.UIElement | clampToParentY | 23 | HMN | 42.00 | list | ui |
| M | zombie.ui.UITextBox2 | DrawTextureScaledColor | 18 | HN | 10.00 | list | ui |
| M | zombie.ui.UIElement | getScrollChildren | 18 | HN | 10.00 | list | ui |
| M | zombie.ui.UITextBox2 | getXScroll | 18 | HN | 10.00 | list | ui |
| M | zombie.ui.UITextBox2 | getYScroll | 18 | HN | 10.00 | list | ui |
| M | zombie.ui.UITextBox2 | isMouseOver | 18 | HN | 4.00 | list | ui |
| M | zombie.ui.UITextBox2 | setX | 18 | HN | 3.00 | list | ui |
| M | zombie.ui.UITextBox2 | isFocused | 18 | HN | 2.00 | list | ui |
| M | zombie.ui.UITextBox2 | getWidth | 17 | HN | 4.00 | list | ui |
| M | zombie.ui.UITextBox2 | getX | 17 | HN | 4.00 | list | ui |
| M | zombie.ui.UITextBox2 | isVisible | 17 | HN | 2.00 | list | ui |
| M | zombie.ui.UIElement | repaintStencilRect | 16 | H | 6.71 | list | ui |
| M | zombie.ui.UITextBox2 | setVisible | 16 | HN | 1.00 | list | ui |
| M | zombie.ui.UIElement | bringToTop | 16 | HLMN | 0.67 | list | ui |
| M | zombie.ui.NewHealthPanel | getWidth | 15 | HLN | 3.16 | list | ui |
| M | zombie.ui.NewHealthPanel | getX | 15 | HLN | 3.16 | list | ui |
| S | UIManager | getUI | 15 | HLMN | 1.00 | list | ui |
| M | zombie.ui.UI3DModel | setAnimate | 15 | HLN | 1.00 | list | ui |
| M | zombie.ui.UITextBox2 | setY | 15 | H | 0.35 | list | ui |
| M | zombie.ui.NewHealthPanel | getHeight | 15 | HLN | 0.18 | list | ui |
| M | zombie.ui.NewHealthPanel | getY | 15 | HLN | 0.17 | list | ui |
| S | UIManager | getSpeedControls | 14 | HL | 3.52 | list | ui |
| M | zombie.ui.SpeedControls | getCurrentGameSpeed | 14 | HL | 1.76 | list | ui |
| S | UIManager | getClock | 14 | HL | 1.00 | list | ui |
| M | zombie.ui.Clock | isDateVisible | 14 | HL | 1.00 | list | ui |
| M | zombie.ui.UIElement | setAnchorBottom | 11 | HLN | 14.89 | list | ui |
| M | zombie.ui.UIElement | setAnchorLeft | 11 | HLN | 14.89 | list | ui |
| M | zombie.ui.UIElement | setAnchorTop | 11 | HLN | 14.89 | list | ui |
| M | zombie.ui.UIElement | setAnchorRight | 11 | HLN | 14.88 | list | ui |
| S | UIElement | new | 11 | HLN | 14.61 | list | ui |
| M | zombie.ui.UIElement | setConsumeMouseEvents | 11 | HLN | 14.24 | list | ui |
| M | zombie.ui.UIElement | setForceCursorVisible | 11 | HLN | 14.21 | list | ui |
| M | zombie.ui.UIElement | setWantExtraMouseEvents | 11 | HLN | 14.21 | list | ui |
| M | zombie.ui.UIElement | setWantKeyEvents | 11 | HLN | 14.21 | list | ui |
| M | zombie.ui.UIElement | setCapture | 11 | HLM | 0.29 | list | ui |
| G |  | getISUIStackTrace | 10 | HLN | 13.71 | list | ui |
| M | zombie.ui.ActionProgressBar | isMouseOver | 10 | H | 1.34 | list | ui |
| M | zombie.ui.MoodlesUI | isMouseOver | 10 | H | 1.34 | list | ui |
| M | zombie.ui.ObjectTooltip | isMouseOver | 10 | H | 0.33 | list | ui |
| M | zombie.ui.Clock | isMouseOver | 10 | H | 0.33 | list | ui |
| M | zombie.ui.UIDebugConsole | isMouseOver | 10 | H | 0.33 | list | ui |
| M | zombie.ui.RadialMenu | isMouseOver | 10 | H | 0.33 | list | ui |
| M | zombie.ui.SpeedControls | isMouseOver | 10 | H | 0.33 | list | ui |
| S | UITransition | new | 9 | HLN | 4.74 | list | ui |
| M | zombie.ui.UIElement | DrawTexture | 9 | H | 1.99 | list | ui |
| M | zombie.ui.NewHealthPanel | getDamageStatusString | 9 | H | 1.00 | list | ui |
| M | zombie.ui.UIElement | setScrollChildren | 9 | HLMN | 0.17 | list | ui |
| M | zombie.ui.UI3DModel | getX | 9 | HLN | 0.08 | list | ui |
| M | zombie.ui.UI3DModel | getHeight | 9 | HLN | 0.07 | list | ui |
| M | zombie.ui.UI3DModel | getWidth | 9 | HLN | 0.07 | list | ui |
| M | zombie.ui.UI3DModel | getY | 9 | HLN | 0.07 | list | ui |
| M | zombie.ui.UI3DModel | getScrollHeight | 9 | HLN | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | getScrollHeight | 9 | HLN | 0.02 | list | ui |
| M | zombie.ui.UITextBox2 | setWidth | 8 | HN | 2.00 | list | ui |
| M | zombie.ui.NewHealthPanel | getYScroll | 8 | HL | 0.01 | list | ui |
| M | zombie.ui.NewHealthPanel | setYScroll | 8 | HL | 0.01 | list | ui |
| M | zombie.ui.UI3DModel | getYScroll | 8 | HL | 0.01 | list | ui |
| M | zombie.ui.UI3DModel | setYScroll | 8 | HL | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | getHeight | 7 | HN | 4.00 | list | ui |
| M | zombie.ui.UITextBox2 | getY | 7 | HN | 4.00 | list | ui |
| M | zombie.ui.UITextBox2 | getScrollHeight | 7 | HN | 2.00 | list | ui |
| S | UIManager | AddUI | 7 | HN | 0.23 | list | ui |
| M | zombie.ui.UIElement | isPointOver | 6 | H | 2.00 | list | ui |
| M | zombie.ui.UITextBox2 | SetText | 5 | HN | 1.00 | list | ui |
| M | zombie.ui.UITextBox2 | getInternalText | 5 | HN | 1.00 | list | ui |
| S | UIManager | getMillisSinceLastRender | 5 | H | 1.00 | list | ui |
| M | zombie.ui.UIElement | setAlwaysOnTop | 5 | HN | 0.02 | list | ui |
| M | zombie.ui.UITextBox2 | setYScroll | 5 | H | 0.01 | list | ui |
| M | zombie.ui.UIElement | setScrollWithParent | 4 | HN | 0.28 | list | ui |
| M | zombie.ui.UITextBox2 | setAnchorBottom | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setAnchorLeft | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setAnchorRight | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setAnchorTop | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setClearButton | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setEditable | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setHeight | 4 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setTable | 4 | H | 0.01 | list | ui |
| M | zombie.ui.MoodlesUI | isVisible | 3 | H | 0.17 | list | ui |
| M | zombie.ui.UITextBox2 | setOnlyNumbers | 3 | H | 0.00 | list | ui |
| M | zombie.ui.UIElement | DrawItemIcon | 2 | H | 6.71 | list | ui |
| M | zombie.ui.UIElement | setMaxDrawHeight | 2 | HN | 0.03 | list | ui |
| M | zombie.ui.UIElement | setUIName | 2 | HN | 0.03 | list | ui |
| M | zombie.ui.UI3DModel | setX | 2 | N | 0.03 | list | ui |
| M | zombie.ui.UI3DModel | setY | 2 | N | 0.03 | list | ui |
| M | zombie.ui.RadialMenu | isVisible | 2 | HN | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setHeight | 2 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setWidth | 2 | N | 0.02 | list | ui |
| S | UIManager | isDoubleClick | 2 | H | 0.01 | list | ui |
| M | zombie.ui.UIElement | setHeightOnly | 2 | H | 0.00 | list | ui |
| M | zombie.ui.UIElement | DrawLine | 1 | M | 231.00 | list | ui |
| M | zombie.ui.UIElement | DrawSubTextureRGBA | 1 | M | 19.00 | list | ui |
| M | zombie.ui.UI3DModel | setYOffset | 1 | N | 1.00 | list | ui |
| M | zombie.ui.UI3DModel | setZoom | 1 | N | 1.00 | list | ui |
| M | zombie.ui.UIElement | ClearChildren | 1 | N | 0.50 | list | ui |
| M | zombie.ui.UIElement | ignoreHeightChange | 1 | N | 0.20 | list | ui |
| M | zombie.ui.UIElement | ignoreWidthChange | 1 | N | 0.20 | list | ui |
| M | zombie.ui.VehicleGauge | setAnchorBottom | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setAnchorLeft | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setAnchorRight | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setAnchorTop | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setHeight | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setTable | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setWidth | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setX | 1 | N | 0.05 | list | ui |
| M | zombie.ui.VehicleGauge | setY | 1 | N | 0.05 | list | ui |
| M | zombie.ui.UIElement | onResize | 1 | N | 0.03 | list | ui |
| M | zombie.ui.UIElement | setEnabled | 1 | N | 0.03 | list | ui |
| M | zombie.ui.UIElement | toString | 1 | H | 0.02 | list | ui |
| S | UIManager | getSecondsSinceLastUpdate | 1 | H | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | isVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | isVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setAlwaysOnTop | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setAnchorBottom | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setAnchorBottom | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setAnchorBottom | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setAnchorLeft | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setAnchorLeft | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setAnchorLeft | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setAnchorRight | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setAnchorRight | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setAnchorRight | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setAnchorTop | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setAnchorTop | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setAnchorTop | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setDirection | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UIElement | setFollowGameWorld | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setForceCursorVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UIElement | setIgnoreLossControl | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setIsometric | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setMovable | 1 | N | 0.02 | list | ui |
| M | zombie.ui.VehicleGauge | setNeedleWidth | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setOutfitName | 1 | N | 0.02 | list | ui |
| S | UIManager | setPlayerInventory | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UIElement | setRenderThisPlayerOnly | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setState | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setSurvivorDesc | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setTable | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setTable | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.RadialMenu | setVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.UI3DModel | setVisible | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setX | 1 | N | 0.02 | list | ui |
| M | zombie.ui.NewHealthPanel | setY | 1 | N | 0.02 | list | ui |
| M | zombie.ui.ActionProgressBar | isVisible | 1 | H | 0.01 | list | ui |
| M | zombie.ui.UIElement | clearMaxDrawHeight | 1 | H | 0.01 | list | ui |
| M | zombie.ui.UITextBox2 | setMaxLines | 1 | H | 0.00 | list | ui |
| M | zombie.ui.UITextBox2 | setMultipleLine | 1 | H | 0.00 | list | ui |
| M | zombie.ui.ObjectTooltip | isVisible | 1 | H | 0.00 | list | ui |
| M | zombie.ui.Clock | isVisible | 1 | H | 0.00 | list | ui |
| M | zombie.ui.UIDebugConsole | isVisible | 1 | H | 0.00 | list | ui |
| M | zombie.ui.SpeedControls | isVisible | 1 | H | 0.00 | list | ui |
| M | zombie.ui.MoodlesUI | setVisible | 1 | H | 0.00 | list | ui |
| M | zombie.ui.SpeedControls | setVisible | 1 | H | 0.00 | list | ui |
| S | UIManager | setVisibleAllUI | 1 | H | 0.00 | list | ui |
| M | zombie.ui.MoodlesUI | toString | 1 | H | 0.00 | list | ui |
| M | zombie.ui.SpeedControls | toString | 1 | H | 0.00 | list | ui |
| M | zombie.ui.UITextBox2 | setCentreVertically | 1 | H | 0.00 | list | ui |
| M | zombie.ui.UI3DModel | setCharacter | 1 | L | 0.00 | list | ui |
| M | zombie.ui.UITextBox2 | setPlaceholderText | 1 | H | 0.00 | list | ui |
| M | zombie.ui.UIElement | setWidthOnly | 1 | H | 0.00 | list | ui |

## other (172 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | isTable | 43 | HLMN | 623.95 | list | ui |
| G |  | instanceof | 43 | HLMN | 279.31 | list | ui |
| G |  | isGamePaused | 28 | HLN | 1.24 | list | ui |
| M | zombie.core.properties.PropertyContainer | has | 28 | HLN | 0.14 | list | ui |
| G |  | isDebugEnabled | 27 | HLN | 10.93 | list | ui |
| G |  | round | 26 | HLN | 36.22 | list | ui |
| G |  | getCheatTypes | 25 | HL | 1.00 | list | ui |
| G |  | screenToIsoX | 25 | HL | 1.00 | list | ui |
| G |  | screenToIsoY | 25 | HL | 1.00 | list | ui |
| G |  | getDebug | 22 | HMN | 6.22 | list | ui |
| G |  | isDemo | 19 | HMN | 1.17 | list | ui |
| S | MainScreenState | getInstance | 19 | HMN | 1.15 | list | ui |
| M | zombie.core.fonts.AngelCodeFont | getLineHeight | 16 | HMN | 56.00 | list | ui |
| S | CharacterProfessionDefinition | getCharacterProfessionDefinition | 15 | HLN | 1.00 | list | ui |
| S | PZMath | clamp_01 | 15 | H | 0.91 | list | ui |
| G |  | getHairStylesInstance | 14 | HL | 2.67 | list | ui |
| G |  | getBeardStylesInstance | 14 | HL | 1.34 | list | other |
| S | PZMath | clampFloat | 10 | HN | 50.92 | list | ui |
| S | ResourceLocation | of | 8 | HN | 3.32 | list | ui |
| S | HaloTextHelper | addTextWithArrow | 8 | HL | 0.00 | list | ui |
| S | ItemTag | get | 6 | H | 3.32 | list | ui |
| S | PZMath | lerp | 6 | H | 0.67 | list | ui |
| G |  | getGameSpeed | 6 | H | 0.02 | list | ui |
| S | PZMath | clamp | 5 | HN | 0.03 | list | ui |
| M | zombie.debug.DebugType | trace | 4 | HMN | 3.55 | list | ui |
| S | PZMath | max | 4 | H | 0.04 | list | ui |
| S | PZMath | min | 4 | H | 0.02 | list | ui |
| S | UITextBox2 | new | 4 | H | 0.01 | list | ui |
| G |  | fileExists | 3 | HN | 12.00 | list | ui |
| S | Core | getInstance | 3 | N | 3.00 | list | ui |
| G |  | getVideo | 3 | N | 3.00 | list | ui |
| G |  | triggerEvent | 3 | LN | 1.00 | list | ui |
| G |  | isQuitCooldown | 3 | H | 0.99 | list | ui |
| G |  | colorToTable | 3 | H | 0.03 | list | ui |
| G |  | setGameSpeed | 3 | HN | 0.02 | list | ui |
| S | RainManager | isRaining | 3 | HL | 0.01 | list | ui |
| G |  | getOnlinePlayers | 3 | HL | 0.00 | list | ui |
| G |  | instanceItem | 2 | N | 28.79 | list | ui |
| G |  | mergeTable | 2 | N | 19.00 | list | ui |
| G |  | reloadLuaFile | 2 | N | 11.00 | list | ui |
| M | zombie.core.GameMode | toString | 2 | N | 4.00 | list | ui |
| G |  | ZombRand | 2 | N | 2.54 | list | ui |
| G |  | sanitizeWorldName | 2 | N | 1.03 | list | ui |
| G |  | createRegionFile | 2 | N | 1.00 | list | ui |
| G |  | getPerformance | 2 | HM | 1.00 | list | ui |
| G |  | isControllerConnected | 2 | MN | 0.80 | list | ui |
| S | Translator | getMoveableDisplayName | 2 | H | 0.61 | list | ui |
| G |  | log | 2 | HN | 0.43 | list | ui |
| G |  | getControllerCount | 2 | MN | 0.07 | list | ui |
| G |  | getLotDirectories | 2 | HN | 0.05 | list | ui |
| G |  | cacheFileExists | 2 | MN | 0.02 | list | ui |
| S | SystemDisabler | getUncappedFPS | 2 | MN | 0.02 | list | ui |
| G |  | isMultiplayer | 2 | HN | 0.02 | list | ui |
| S | WorldMapSettings | getInstance | 2 | H | 0.00 | list | ui |
| G |  | getMapInfo | 1 | N | 11.00 | list | ui |
| S | Basements | getAPIv1 | 1 | N | 7.60 | list | ui |
| M | zombie.basements.BasementsV1 | registerBasementSpawnLocation | 1 | N | 7.58 | list | ui |
| S | CharacterTrait | get | 1 | N | 2.20 | list | ui |
| M | zombie.core.properties.PropertyContainer | set | 1 | N | 2.08 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getSubCategory | 1 | N | 1.60 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getTitle | 1 | N | 1.60 | list | ui |
| M | zombie.core.SurvivalGuideEntry | toString | 1 | N | 1.60 | list | ui |
| G |  | typeof | 1 | N | 1.37 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getVideo | 1 | N | 1.35 | list | ui |
| G |  | checkSaveFolderExists | 1 | N | 1.00 | list | ui |
| M | zombie.MapGroups | createGroups | 1 | N | 1.00 | list | ui |
| M | zombie.MapGroups | getNumberOfGroups | 1 | N | 1.00 | list | ui |
| M | zombie.core.PerformanceSettings | getUIRenderFPS | 1 | H | 1.00 | list | ui |
| S | MapSymbolDefinitions | getInstance | 1 | H | 0.75 | list | ui |
| S | ItemCodeOnCreate | onCreateSubjectMagazine | 1 | N | 0.51 | list | ui |
| S | ItemCodeOnCreate | onCreatePhoto | 1 | N | 0.46 | list | ui |
| S | ItemCodeOnCreate | onCreateSubjectBook | 1 | N | 0.43 | list | ui |
| S | ItemBodyLocation | get | 1 | N | 0.39 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getCategoryImage | 1 | N | 0.25 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getDescription | 1 | N | 0.25 | list | ui |
| G |  | copyTable | 1 | N | 0.24 | list | ui |
| S | IsoThumpable | new | 1 | N | 0.24 | list | ui |
| S | ItemCodeOnCreate | onCreateOldNewspaper | 1 | N | 0.21 | list | ui |
| G |  | getTileOverlays | 1 | N | 0.20 | list | ui |
| M | zombie.core.properties.PropertyContainer | unset | 1 | N | 0.20 | list | ui |
| M | zombie.debug.DebugType | warn | 1 | N | 0.17 | list | ui |
| S | ItemCodeOnCreate | onCreateBrochure | 1 | N | 0.14 | list | ui |
| S | ItemCodeOnCreate | onCreateFlier | 1 | N | 0.14 | list | ui |
| S | ItemCodeOnCreate | onCreateTVMagazine | 1 | N | 0.13 | list | ui |
| S | ItemCodeOnCreate | onCreateComicBook | 1 | N | 0.12 | list | ui |
| S | ItemCodeOnCreate | onCreateRecentNewspaper | 1 | N | 0.11 | list | ui |
| S | ItemCodeOnCreate | onCreateGenericMail | 1 | N | 0.11 | list | ui |
| S | ItemCodeOnCreate | onCreatePaperwork | 1 | N | 0.11 | list | ui |
| S | ItemCodeOnCreate | onCreateIDCard | 1 | N | 0.09 | list | ui |
| M | zombie.debug.DebugType | debugln | 1 | N | 0.08 | list | ui |
| S | SGlobalObjects | getSystemCount | 1 | N | 0.08 | list | ui |
| S | CGlobalObjects | registerSystem | 1 | N | 0.08 | list | ui |
| S | SGlobalObjects | registerSystem | 1 | N | 0.08 | list | ui |
| S | ItemCodeOnCreate | onCreatePostcard | 1 | N | 0.07 | list | ui |
| S | ItemCodeOnCreate | onCreateLetterHandwritten | 1 | N | 0.07 | list | ui |
| S | ItemCodeOnCreate | onCreateLipstick | 1 | N | 0.07 | list | ui |
| M | zombie.debug.DebugType | printStackTrace | 1 | N | 0.07 | list | ui |
| S | ItemCodeOnCreate | onCreateComicBookRetail | 1 | N | 0.06 | list | ui |
| S | ItemCodeOnCreate | onCreateGasMask | 1 | N | 0.06 | list | ui |
| S | VehicleGauge | new | 1 | N | 0.05 | list | ui |
| S | ItemCodeOnCreate | onCreatePopBottle | 1 | N | 0.04 | list | ui |
| S | ItemCodeOnCreate | onCreateDoodle | 1 | N | 0.04 | list | ui |
| S | LuaEventManager | AddEvent | 1 | N | 0.03 | list | ui |
| G |  | copyClothingItem | 1 | N | 0.03 | list | ui |
| S | GameWindow | doRenderEvent | 1 | N | 0.03 | list | ui |
| S | BrokenFences | getInstance | 1 | N | 0.03 | list | ui |
| S | ModData | getOrCreate | 1 | N | 0.03 | list | ui |
| G |  | getSearchMode | 1 | N | 0.03 | list | ui |
| G |  | isSystemMacOS | 1 | N | 0.03 | list | ui |
| S | IsoFeedingTrough | new | 1 | N | 0.03 | list | ui |
| S | ItemCodeOnCreate | onCreateDoodleKids | 1 | N | 0.03 | list | ui |
| S | ItemCodeOnCreate | onCreateHottieZ | 1 | N | 0.03 | list | ui |
| S | ItemCodeOnCreate | onCreateStockCertificate | 1 | N | 0.03 | list | ui |
| G |  | ZombRandFloat | 1 | N | 0.02 | list | ui |
| S | VehicleType | getTypeFromName | 1 | N | 0.02 | list | ui |
| S | ItemCodeOnCreate | onCreateCatalogue | 1 | N | 0.02 | list | ui |
| S | ItemCodeOnCreate | onCreateFabricRoll | 1 | N | 0.02 | list | ui |
| S | ItemCodeOnCreate | onCreateHairDyeBottle | 1 | N | 0.02 | list | ui |
| M | zombie.basements.BasementsV1 | addAccessDefinitions | 1 | N | 0.02 | list | ui |
| M | zombie.basements.BasementsV1 | addBasementDefinitions | 1 | N | 0.02 | list | ui |
| M | zombie.basements.BasementsV1 | addSpawnLocations | 1 | N | 0.02 | list | ui |
| G |  | createWorld | 1 | N | 0.02 | list | ui |
| M | zombie.debug.DebugType | error | 1 | N | 0.02 | list | ui |
| G |  | forceChangeState | 1 | N | 0.02 | list | ui |
| S | SurvivalGuideEntry | getAll | 1 | N | 0.02 | list | ui |
| S | DesignationZoneAnimal | getAllZones | 1 | N | 0.02 | list | ui |
| M | zombie.erosion.ErosionMain | getConfig | 1 | N | 0.02 | list | ui |
| G |  | getContainerOverlays | 1 | N | 0.02 | list | ui |
| M | zombie.erosion.season.ErosionSeason | getDawn | 1 | N | 0.02 | list | ui |
| M | zombie.erosion.ErosionConfig | getDebug | 1 | N | 0.02 | list | ui |
| M | zombie.erosion.season.ErosionSeason | getDusk | 1 | N | 0.02 | list | ui |
| M | zombie.erosion.ErosionConfig$Debug | getEnabled | 1 | N | 0.02 | list | ui |
| S | ErosionMain | getInstance | 1 | N | 0.02 | list | ui |
| S | BentFences | getInstance | 1 | N | 0.02 | list | ui |
| G |  | getLatestSave | 1 | N | 0.02 | list | ui |
| G |  | getPuddlesManager | 1 | N | 0.02 | list | ui |
| G |  | getZomboidRadio | 1 | N | 0.02 | list | ui |
| S | ClimbDownState | instance | 1 | N | 0.02 | list | ui |
| S | ClimbOverFenceState | instance | 1 | N | 0.02 | list | ui |
| S | ClimbOverWallState | instance | 1 | N | 0.02 | list | ui |
| S | ClimbState | instance | 1 | N | 0.02 | list | ui |
| S | ClimbThroughWindowState | instance | 1 | N | 0.02 | list | ui |
| S | UI3DModel | new | 1 | N | 0.02 | list | ui |
| S | LoadingQueueState | new | 1 | N | 0.02 | list | ui |
| S | DynamicRadioChannel | new | 1 | N | 0.02 | list | ui |
| S | NewHealthPanel | new | 1 | N | 0.02 | list | ui |
| S | RadialMenu | new | 1 | N | 0.02 | list | ui |
| S | ItemCodeOnCreate | onCreateLocket | 1 | N | 0.02 | list | ui |
| S | ItemCodeOnCreate | onCreateSodaCan | 1 | N | 0.02 | list | ui |
| G |  | setSpawnRegion | 1 | N | 0.02 | list | ui |
| M | zombie.core.PerformanceSettings | getViewConeOpacity | 1 | M | 0.01 | list | ui |
| S | ItemPickerJava | fillContainer | 1 | N | 0.01 | list | ui |
| S | ItemCodeOnCreate | onCreateBusinessCard | 1 | N | 0.01 | list | ui |
| S | ItemCodeOnCreate | onCreateSewingPattern | 1 | N | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | getFogQuality | 1 | M | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | getFramerate | 1 | M | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | getLightingFPS | 1 | M | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | getPuddlesQuality | 1 | M | 0.01 | list | ui |
| S | CreditsRole | getTranslatorCreditsList | 1 | M | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | getWaterQuality | 1 | M | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | isFramerateUncapped | 1 | M | 0.01 | list | ui |
| S | HandcraftLogic | new | 1 | H | 0.01 | list | ui |
| M | zombie.core.PerformanceSettings | setViewConeOpacity | 1 | M | 0.01 | list | ui |
| S | ItemCodeOnCreate | onCreateIDCardFemale | 1 | N | 0.01 | list | ui |
| S | ItemCodeOnCreate | onCreateToyPlane | 1 | N | 0.01 | list | - |
| S | ItemCodeOnCreate | onCreateVeryOldPhoto | 1 | N | 0.01 | list | ui |
| G |  | setShowPausedMessage | 1 | H | 0.00 | list | ui |
| S | XuiManager | GetDefaultSkin | 1 | H | 0.00 | list | ui |
| M | zombie.core.properties.PropertyContainer | get | 1 | H | 0.00 | list | ui |
| S | MapItem | getSingleton | 1 | H | 0.00 | list | ui |
| S | UIWorldMap | new | 1 | H | 0.00 | list | ui |
| S | LuaTimedActionNew | new | 1 | H | 0.00 | list | ui |

## players and characters (157 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | getSpecificPlayer | 28 | HLN | 27.23 | list | other |
| M | zombie.characters.IsoPlayer | getVehicle | 28 | HLN | 1.36 | list | ui |
| M | zombie.characters.IsoPlayer | getCurrentSquare | 28 | HLN | 0.23 | list | other |
| M | zombie.characters.IsoPlayer | getDir | 28 | HLN | 0.18 | list | other |
| G |  | getPlayerScreenHeight | 28 | HLN | 0.17 | list | ui |
| G |  | getPlayerScreenLeft | 28 | HLN | 0.17 | list | ui |
| G |  | getPlayerScreenTop | 28 | HLN | 0.17 | list | ui |
| G |  | getPlayerScreenWidth | 28 | HLN | 0.17 | list | ui |
| M | zombie.characters.IsoPlayer | isDead | 27 | HLN | 2.19 | list | other |
| M | zombie.characters.IsoPlayer | getModData | 26 | HLN | 600.88 | list | other |
| M | zombie.characters.IsoPlayer | getPlayerNum | 26 | HLN | 4.92 | list | - |
| M | zombie.characters.IsoPlayer | getInventory | 26 | HLN | 3.32 | list | other |
| G |  | getNumActivePlayers | 26 | HLN | 2.82 | list | ui |
| M | zombie.characters.IsoPlayer | getZ | 26 | HLN | 2.27 | list | other |
| M | zombie.characters.IsoPlayer | getBodyDamage | 26 | HLN | 2.16 | list | other |
| M | zombie.characters.IsoPlayer | getPrimaryHandItem | 26 | HLN | 1.68 | list | other |
| M | zombie.characters.IsoPlayer | getSecondaryHandItem | 26 | HLN | 1.68 | list | other |
| M | zombie.characters.IsoPlayer | isLocalPlayer | 26 | HLN | 1.00 | list | other |
| M | zombie.characters.IsoPlayer | getX | 26 | HLN | 0.28 | list | ui |
| M | zombie.characters.IsoPlayer | isCheatSet | 25 | HL | 25.00 | list | - |
| G |  | getPlayer | 25 | HL | 5.00 | list | ui |
| M | zombie.characters.IsoPlayer | getIndex | 25 | HL | 2.00 | list | - |
| M | zombie.characters.IsoPlayer | isInvPageDirty | 25 | HL | 2.00 | list | - |
| M | zombie.characters.BodyDamage.BodyDamage | getHealth | 25 | HL | 1.99 | list | other |
| M | zombie.characters.IsoPlayer | getCharacterActions | 25 | HL | 1.00 | list | other |
| M | zombie.characters.IsoPlayer | getCurrentState | 25 | HL | 1.00 | list | - |
| M | zombie.characters.IsoPlayer | getMaxWeight | 25 | HL | 1.00 | list | other |
| M | zombie.characters.IsoPlayer | getSquare | 24 | HLN | 2.11 | list | ui |
| M | zombie.characters.IsoPlayer | getY | 24 | HLN | 0.26 | list | ui |
| M | zombie.characters.IsoPlayer | getMoodles | 17 | HL | 1.00 | list | other |
| M | zombie.characters.professions.CharacterProfessionDefinition | getUIName | 16 | HLN | 75.00 | list | ui |
| M | zombie.characters.skills.PerkFactory$Perk | getName | 16 | HN | 41.93 | list | ui |
| M | zombie.characters.SurvivorDesc | getCharacterProfession | 16 | HLN | 2.01 | list | other |
| M | zombie.characters.IsoPlayer | isPlayerMoving | 16 | HN | 0.19 | list | - |
| M | zombie.characters.IsoPlayer | isAsleep | 16 | HL | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | isBuildCheat | 15 | H | 17.47 | list | - |
| M | zombie.characters.IsoPlayer | getDescriptor | 15 | HLN | 5.01 | list | other |
| M | zombie.characters.IsoPlayer | isFemale | 15 | HLN | 5.00 | list | other |
| M | zombie.scripting.entity.components.crafting.CraftRecipe$RequiredSkill | getPerk | 15 | H | 1.01 | list | other |
| M | zombie.characters.IsoPlayer | getCharacterTraits | 15 | HLN | 1.00 | list | other |
| M | zombie.characters.traits.CharacterTraits | getKnownTraits | 15 | HLN | 1.00 | list | other |
| M | zombie.characters.IsoPlayer | canUseAsGenericCraftingSurface | 15 | H | 0.83 | list | - |
| M | zombie.characters.IsoPlayer | isRecipeKnown | 15 | H | 0.57 | list | - |
| M | zombie.characters.IsoPlayer | tooDarkToRead | 15 | H | 0.40 | list | other |
| M | zombie.characters.IsoPlayer | getHumanVisual | 14 | HL | 4.00 | list | other |
| M | zombie.characters.IsoPlayer | getNutrition | 14 | HL | 4.00 | list | other |
| M | zombie.characters.SurvivorDesc | getForename | 14 | HL | 1.00 | list | other |
| M | zombie.characters.SurvivorDesc | getSurname | 14 | HL | 1.00 | list | other |
| M | zombie.characters.BodyDamage.Nutrition | getWeight | 14 | HL | 1.00 | list | other |
| M | zombie.characters.IsoPlayer | getZombieKills | 14 | HL | 1.00 | list | other |
| M | zombie.characters.BodyDamage.Nutrition | isDecWeight | 14 | HL | 1.00 | list | - |
| M | zombie.characters.BodyDamage.Nutrition | isIncWeight | 14 | HL | 1.00 | list | - |
| M | zombie.characters.BodyDamage.Nutrition | isIncWeightLot | 14 | HL | 1.00 | list | - |
| M | zombie.characters.IsoPlayer | isAiming | 14 | HN | 0.38 | list | other |
| M | zombie.characters.IsoPlayer | isAttacking | 13 | HL | 0.56 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | HasInjury | 9 | H | 2.81 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | bandaged | 9 | H | 2.81 | list | other |
| M | zombie.characters.BodyDamage.BodyPart | getAdditionalPain | 9 | H | 2.81 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | getSplintFactor | 9 | H | 2.81 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | getStiffness | 9 | H | 2.81 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | stitched | 9 | H | 2.81 | list | other |
| M | zombie.characters.Moodles.Moodles | getMoodleLevel | 9 | H | 1.00 | impl | other |
| M | zombie.characters.IsoPlayer | getStats | 9 | HLN | 0.40 | list | other |
| M | zombie.characters.BodyDamage.BodyDamage | getBodyParts | 9 | H | 0.17 | list | - |
| M | zombie.characters.IsoPlayer | getXp | 8 | HL | 104.67 | list | other |
| M | zombie.characters.BodyDamage.Thermoregulator | getNodeForType | 8 | H | 16.92 | list | - |
| M | zombie.characters.BodyDamage.Thermoregulator$ThermalNode | getSkinCelciusUI | 8 | H | 16.92 | list | - |
| M | zombie.characters.BodyDamage.Thermoregulator | getHeatGenerationUI | 8 | H | 0.99 | list | - |
| M | zombie.characters.BodyDamage.BodyDamage | getThermoregulator | 8 | H | 0.99 | list | other |
| M | zombie.characters.Moodles.Moodles | Update | 8 | HL | 0.00 | list | other |
| M | zombie.characters.Stats | add | 8 | HL | 0.00 | list | ui |
| M | zombie.characters.IsoPlayer | getNearVehicle | 6 | H | 0.02 | list | other |
| M | zombie.characters.IsoPlayer | getUseableVehicle | 6 | H | 0.02 | list | other |
| M | zombie.characters.IsoPlayer | getPerkLevel | 4 | HLN | 34.95 | list | other |
| M | zombie.characters.IsoPlayer | isEquipped | 4 | HLN | 13.42 | list | other |
| M | zombie.characters.WornItems.WornItems | get | 3 | HLN | 0.28 | list | ui |
| M | zombie.characters.IsoPlayer | getWornItems | 3 | HLN | 0.16 | list | other |
| M | zombie.characters.WornItems.WornItem | getItem | 3 | HLN | 0.09 | list | other |
| M | zombie.characters.WornItems.WornItems | size | 3 | HLN | 0.07 | list | ui |
| G |  | getLoosingXpTick | 3 | HL | 0.01 | list | - |
| M | zombie.characters.IsoPlayer | isClimbingDownLadder | 3 | H | 0.01 | list | - |
| M | zombie.characters.IsoPlayer | isClimbingLadder | 3 | H | 0.01 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getType | 2 | HN | 145.60 | list | ui |
| M | zombie.characters.IsoPlayer | hasReadMap | 2 | H | 6.71 | list | - |
| M | zombie.characters.IsoPlayer | isKnownPoison | 2 | H | 6.71 | list | - |
| M | zombie.characters.IsoPlayer | hasTrait | 2 | HN | 2.22 | list | other |
| M | zombie.characters.BodyDamage.BodyDamage | getBodyPart | 2 | HN | 0.85 | impl | other |
| M | zombie.characters.IsoPlayer | isInventive | 2 | LN | 0.17 | list | - |
| M | zombie.characters.SurvivorDesc | getHumanVisual | 2 | N | 0.11 | list | other |
| M | zombie.characters.SurvivorDesc | isFemale | 2 | N | 0.10 | list | other |
| M | zombie.characters.IsoPlayer | isAlive | 2 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | setBlockMovement | 2 | H | 0.00 | list | other |
| M | zombie.characters.traits.CharacterTraitDefinition | getLabel | 1 | N | 243.00 | list | other |
| M | zombie.characters.traits.CharacterTraitDefinition | getCost | 1 | N | 113.00 | list | other |
| M | zombie.characters.traits.CharacterTraitDefinition | getRightLabel | 1 | N | 81.00 | list | other |
| M | zombie.characters.IsoGameCharacter$XP | getMultiplier | 1 | H | 34.95 | list | other |
| M | zombie.characters.IsoGameCharacter$XP | getPerkBoost | 1 | H | 34.95 | list | - |
| M | zombie.characters.IsoGameCharacter$XP | getXP | 1 | H | 34.78 | impl | other |
| M | zombie.characters.IsoPlayer | getBodyPartClothingDefense | 1 | H | 33.89 | list | other |
| M | zombie.characters.skills.PerkFactory$Perk | getXp1 | 1 | H | 1.99 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getXp2 | 1 | H | 1.99 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getXp3 | 1 | H | 1.99 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getXp4 | 1 | H | 1.99 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getXp5 | 1 | H | 1.99 | list | - |
| M | zombie.characters.skills.PerkFactory$Perk | getParent | 1 | N | 1.97 | list | ui |
| M | zombie.characters.traits.CharacterTraits | remove | 1 | N | 0.67 | list | ui |
| M | zombie.characters.skills.PerkFactory$Perk | isPassiv | 1 | N | 0.55 | list | - |
| S | Perks | FromString | 1 | N | 0.45 | list | ui |
| M | zombie.characters.Stats | get | 1 | N | 0.40 | impl | ui |
| M | zombie.characters.WornItems.WornItem | getLocation | 1 | N | 0.38 | list | other |
| M | zombie.characters.SurvivorDesc | setWornItem | 1 | N | 0.21 | list | other |
| M | zombie.characters.WornItems.WornItems | isEmpty | 1 | N | 0.19 | list | ui |
| M | zombie.characters.SurvivorDesc | getWornItem | 1 | N | 0.18 | list | other |
| M | zombie.characters.skills.PerkFactory$Perk | getXpForLevel | 1 | H | 0.17 | list | - |
| M | zombie.characters.traits.CharacterTraits | add | 1 | N | 0.13 | impl | ui |
| M | zombie.characters.CharacterTimedActions.LuaTimedActionNew | hasStalled | 1 | H | 0.10 | list | other |
| S | PerkFactory | getPerk | 1 | N | 0.10 | list | other |
| M | zombie.characters.WornItems.WornItems | getItemByIndex | 1 | N | 0.09 | list | - |
| M | zombie.characters.IsoPlayer | isHandItem | 1 | N | 0.09 | list | other |
| M | zombie.characters.IsoPlayer | getTorchStrength | 1 | N | 0.07 | list | - |
| M | zombie.characters.SurvivorDesc | isCharacterProfession | 1 | N | 0.07 | list | other |
| M | zombie.characters.IsoPlayer | isSneaking | 1 | N | 0.07 | list | other |
| M | zombie.characters.IsoPlayer | setSeeDesignationZone | 1 | N | 0.03 | list | - |
| M | zombie.characters.WornItems.WornItems | clear | 1 | N | 0.02 | list | ui |
| M | zombie.characters.IsoPlayer | getCell | 1 | N | 0.02 | list | other |
| M | zombie.characters.IsoPlayer | getFitness | 1 | N | 0.02 | list | other |
| M | zombie.characters.IsoPlayer | getSafety | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | getWornItems | 1 | N | 0.02 | list | other |
| M | zombie.characters.BodyDamage.Fitness | init | 1 | N | 0.02 | list | ui |
| M | zombie.characters.IsoPlayer | isOutside | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | setForename | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | setSurname | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | setVoicePitch | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | setVoicePrefix | 1 | N | 0.02 | list | other |
| M | zombie.characters.SurvivorDesc | setVoiceType | 1 | N | 0.02 | list | other |
| M | zombie.characters.IsoPlayer | nullifyAiming | 1 | H | 0.01 | list | - |
| M | zombie.characters.BodyDamage.BodyPart | getPain | 1 | H | 0.01 | list | - |
| M | zombie.characters.IsoPlayer | isLocal | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | setPrimaryHandItem | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | IsRunning | 1 | H | 0.00 | list | - |
| M | zombie.characters.IsoPlayer | getInventoryWeight | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | isDoingActionThatCanBeCancelled | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | isRandXp | 1 | H | 0.00 | list | - |
| M | zombie.characters.IsoPlayer | isSprinting | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | StartAction | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | StopAllActionQueue | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | getTimedActionTimeModifier | 1 | H | 0.00 | list | - |
| M | zombie.characters.IsoPlayer | isDraggingCorpse | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | isFarming | 1 | H | 0.00 | list | - |
| M | zombie.characters.IsoPlayer | isTimedActionInstant | 1 | H | 0.00 | list | other |
| M | zombie.characters.CharacterTimedActions.LuaTimedActionNew | setActionAnim | 1 | H | 0.00 | list | other |
| M | zombie.characters.CharacterTimedActions.LuaTimedActionNew | setAnimVariable | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | setIsFarming | 1 | H | 0.00 | list | - |
| M | zombie.characters.CharacterTimedActions.LuaTimedActionNew | setOverrideHandModelsString | 1 | H | 0.00 | list | - |
| M | zombie.characters.IsoPlayer | setTimedActionToRetrigger | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | DistToSquared | 1 | H | 0.00 | list | other |
| M | zombie.characters.IsoPlayer | isGrappling | 1 | H | 0.00 | list | other |

## options and core (145 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | getCore | 43 | HLMN | 132.83 | list | ui |
| M | zombie.core.Core | getScreenWidth | 43 | HLMN | 7.93 | list | ui |
| M | zombie.core.Core | getScreenHeight | 43 | HLMN | 6.93 | list | ui |
| G |  | getSandboxOptions | 41 | HLMN | 27.67 | list | ui |
| M | zombie.core.Core | isTutorial | 28 | HLN | 2.22 | list | ui |
| M | zombie.core.Core | getOptionSidebarSize | 27 | HLMN | 1.00 | list | ui |
| M | zombie.core.Core | setIsSelectingAll | 27 | HL | 0.34 | list | ui |
| M | java.io.BufferedReader | readLine | 26 | HLMN | 193.77 | list | ui |
| M | zombie.core.Core | getOptionFontSizeReal | 26 | HLN | 3.99 | list | ui |
| M | java.io.BufferedReader | close | 26 | HLMN | 1.05 | list | ui |
| M | zombie.core.Core | getOptionSingleContextMenu | 26 | HLM | 1.02 | list | ui |
| M | zombie.core.Core | getOptionTimedActionGameSpeedReset | 26 | HLM | 1.00 | list | ui |
| M | zombie.SandboxOptions | isUnstableScriptNameSpam | 26 | HLN | 1.00 | list | ui |
| M | zombie.SandboxOptions | getAllClothesUnlocked | 16 | MN | 4.81 | list | ui |
| M | zombie.core.Core | getOptionTooltipFont | 12 | HMN | 1.97 | list | ui |
| M | zombie.characters.BodyDamage.Thermoregulator | getCoreTemperatureUI | 8 | H | 0.99 | list | ui |
| M | zombie.core.Core | getOptionWorldMapBrightness | 6 | H | 0.67 | list | ui |
| M | zombie.core.Core | getOptionControllerButtonStyleString | 5 | HLMN | 0.05 | list | ui |
| M | zombie.core.Core | getOptionDoVideoEffects | 4 | MN | 3.00 | list | ui |
| M | zombie.SandboxOptions | getOptionByName | 3 | N | 22.82 | list | ui |
| M | zombie.core.Core | getOptionMapViewPause | 3 | HM | 0.01 | list | ui |
| M | zombie.SandboxOptions$EnumSandboxOption | getValue | 2 | N | 5.00 | list | ui |
| M | zombie.core.Core | isChallenge | 2 | N | 2.00 | list | ui |
| M | zombie.core.Core | isAzerty | 2 | MN | 1.38 | list | ui |
| G |  | getFileSeparator | 2 | N | 1.00 | list | ui |
| M | zombie.core.Language | text | 2 | MN | 0.60 | list | ui |
| S | Translator | getAvailableLanguage | 2 | MN | 0.50 | list | ui |
| M | zombie.core.Core | getDebug | 2 | HN | 0.27 | list | ui |
| M | zombie.core.Core | getOptionInventoryContainerSize | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | getOptionInventoryFont | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | getOptionSearchModeOverlayEffect | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | getOptionShowSurvivalGuide | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | isOptiondblTapJogToSprint | 2 | MN | 0.03 | list | ui |
| S | Translator | getLanguage | 2 | MN | 0.02 | list | ui |
| M | zombie.core.Core | getOptionUpdateSneakButton | 2 | MN | 0.02 | list | ui |
| M | zombie.core.Core | getOptionAutoWalkContainer | 2 | HM | 0.01 | list | ui |
| M | zombie.SandboxOptions$BooleanSandboxOption | getValue | 1 | N | 22.57 | list | ui |
| M | zombie.core.Core | getGameMode | 1 | N | 7.00 | list | ui |
| M | zombie.iso.worldgen.WorldGenUtils | getFile | 1 | N | 2.07 | list | ui |
| M | zombie.SandboxOptions$IntegerSandboxOption | getDefaultValue | 1 | N | 2.00 | list | ui |
| M | zombie.SandboxOptions$IntegerSandboxOption | getValue | 1 | N | 2.00 | list | ui |
| M | zombie.SandboxOptions | set | 1 | N | 2.00 | list | ui |
| M | zombie.SandboxOptions | toLua | 1 | N | 2.00 | list | ui |
| M | zombie.SandboxOptions | copyValuesFrom | 1 | N | 1.00 | list | ui |
| M | zombie.core.Core | getMicVolumeError | 1 | M | 1.00 | list | ui |
| M | zombie.core.Core | getMicVolumeIndicator | 1 | M | 1.00 | list | ui |
| M | zombie.core.Core | getServerVOIPEnable | 1 | M | 1.00 | list | ui |
| M | zombie.SandboxOptions | loadGameFile | 1 | N | 1.00 | list | ui |
| S | SandboxOptions | new | 1 | N | 1.00 | list | ui |
| M | zombie.SandboxOptions | randomElectricityShut | 1 | N | 1.00 | list | ui |
| M | zombie.SandboxOptions | randomWaterShut | 1 | N | 1.00 | list | ui |
| M | zombie.SandboxOptions | resetToDefault | 1 | N | 1.00 | list | ui |
| M | zombie.core.Core | setTestingMicrophone | 1 | M | 1.00 | list | ui |
| M | zombie.SandboxOptions$DoubleSandboxOption | getValue | 1 | N | 0.23 | list | ui |
| M | zombie.iso.worldgen.WorldGenUtils | getFiles | 1 | N | 0.07 | list | ui |
| M | zombie.iso.worldgen.WorldGenUtils | getFilesNum | 1 | N | 0.07 | list | ui |
| M | zombie.core.Core | getSelectedMap | 1 | N | 0.05 | list | ui |
| M | zombie.core.Core | getBulletVersion | 1 | N | 0.03 | list | ui |
| M | zombie.core.Core | getVersion | 1 | N | 0.03 | list | ui |
| M | zombie.core.Core | getAutoZoom | 1 | M | 0.03 | list | ui |
| M | zombie.SandboxOptions | getTimeSinceApo | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | getDefaultZoomLevels | 1 | N | 0.02 | list | ui |
| S | SystemDisabler | getEnableAdvancedSoundOptions | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | getScreenModes | 1 | N | 0.02 | list | ui |
| M | zombie.SandboxOptions$StringSandboxOption | getSplitCSVList | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | isDedicated | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | setOptionActiveController | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | setSelectedMap | 1 | N | 0.02 | list | ui |
| M | zombie.core.Core | getOptionContextMenuFont | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionJumpScareVolume | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMusicVolume | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionPrecipitationSpeedMultiplier | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionSoundVolume | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVehicleEngineVolume | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getContentTranslationsEnabled | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getIsoCursorVisibility | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getMaxActiveRagdolls | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionActionProgressBarSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionAutoDrink | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionAutoRevealPrintMediaMapLocations | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionBloodDecals | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionBorderlessWindow | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionClock24Hour | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionClockFormat | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionClockSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionControllerButtonStyle | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionCorpseShadows | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDisableLightningDuringStorms | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDisplayAsCelsius | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDoContainerOutline | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDoDoorSpriteEffects | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDoWindSpriteEffects | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionDropItemsOnSquareCenter | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionEnableDyslexicFont | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionEnableLeftJoystickRadialMenu | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionFontSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionHighResPlacedItems | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionLockCursorToWindow | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMaxCrosshairOffset | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMeleeOutline | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMoodleSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMusicActionStyle | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMusicLibrary | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionPanCameraWhileAiming | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionPanCameraWhileDriving | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionPauseOnFocusloss | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionReloadRadialInstant | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionRenderPrecipitation | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionReticleCameraZoom | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionReticleMode | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionScreenFilter | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShoulderButtonContainerSwitch | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowCraftingXP | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowCursorWhileAiming | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowItemModInfo | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionStreamerMode | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionTieredZombieUpdates | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionUIFBO | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionUIRenderFPS | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionUsePhysicsHitReaction | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVSync | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceAGCMode | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceEnable | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceMode | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceRecordDevice | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceVADMode | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceVolumeMic | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionVoiceVolumePlayers | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionZoom | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionZoomLevels2x | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getPerfPuddles | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getPerfReflections | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getPerfSkybox | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isFullScreen | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isOption3DGroundItem | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isOptionAutoProneAtk | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isPopulateServerListOnStart | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isShowYourUsername | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isToggleToAim | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isToggleToRun | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | isToggleToSprint | 1 | M | 0.01 | list | ui |
| M | zombie.core.Language | name | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | setOptionPrecipitationSpeedMultiplier | 1 | M | 0.01 | list | ui |
| M | zombie.worldMap.WorldMapSettings | getFileVersion | 1 | H | 0.00 | list | ui |
| M | zombie.core.Core | saveOptions | 1 | H | 0.00 | list | ui |

## textures and drawing (117 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| M | zombie.core.textures.Texture | getHeight | 43 | HLMN | 83.00 | list | ui |
| M | zombie.core.textures.Texture | getWidth | 43 | HLMN | 82.00 | list | ui |
| M | zombie.core.textures.Texture | getWidthOrig | 33 | HLMN | 51.20 | list | ui |
| M | zombie.core.textures.Texture | getHeightOrig | 26 | HLN | 28.62 | list | ui |
| M | zombie.core.textures.ColorInfo | getB | 24 | HMN | 94.00 | list | ui |
| M | zombie.core.textures.ColorInfo | getG | 24 | HMN | 94.00 | list | ui |
| M | zombie.core.textures.ColorInfo | getR | 24 | HMN | 94.00 | list | ui |
| M | zombie.core.Core | getGoodHighlitedColor | 24 | HMN | 84.00 | list | ui |
| M | zombie.core.Core | getBadHighlitedColor | 18 | HMN | 33.08 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | getHairModel | 16 | HLN | 2.67 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | getBeardModel | 16 | HLN | 1.34 | list | ui |
| M | zombie.core.textures.ColorInfo | getA | 15 | H | 16.54 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getIconTexture | 15 | H | 8.27 | list | ui |
| M | zombie.scripting.objects.Item | getNormalTexture | 15 | H | 6.69 | list | ui |
| M | zombie.core.skinnedmodel.population.HairStyles | FindMaleStyle | 14 | HL | 2.00 | list | ui |
| M | zombie.core.skinnedmodel.population.HairStyle | getName | 14 | HL | 2.00 | list | ui |
| M | zombie.core.skinnedmodel.population.BeardStyles | FindStyle | 14 | HL | 1.34 | list | other |
| M | zombie.core.skinnedmodel.population.HairStyle | getLevel | 14 | HL | 1.00 | list | ui |
| M | zombie.core.skinnedmodel.population.BeardStyle | getLevel | 14 | HL | 0.67 | list | ui |
| M | zombie.core.skinnedmodel.population.BeardStyle | getName | 14 | HL | 0.67 | list | ui |
| M | zombie.core.skinnedmodel.population.HairStyles | FindFemaleStyle | 14 | HL | 0.67 | list | ui |
| M | zombie.core.Color | getBlueFloat | 13 | HN | 50.84 | list | ui |
| M | zombie.core.Color | getGreenFloat | 13 | HN | 50.84 | list | ui |
| M | zombie.core.Color | getRedFloat | 13 | HN | 50.84 | list | ui |
| M | zombie.core.Color | interp | 10 | HN | 33.97 | list | ui |
| S | HaloTextHelper | getGoodColor | 8 | HL | 0.00 | list | ui |
| M | zombie.core.Core | getOptionColorblindPatterns | 7 | HM | 1.33 | list | ui |
| M | zombie.worldMap.UIWorldMap | DrawTextureScaledColor | 6 | H | 0.67 | list | ui |
| S | Texture | getWhite | 6 | H | 0.67 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getLuaTableKey | 3 | H | 0.37 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getA | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getAutoApplyMode | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getB | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getG | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getR | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | getType | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | isValueSet | 3 | H | 0.19 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiColor | value | 3 | H | 0.19 | list | ui |
| S | ColorInfo | new | 3 | HN | 0.05 | list | ui |
| M | zombie.core.Color | getAlphaFloat | 3 | H | 0.03 | list | ui |
| G |  | safeColorToTable | 3 | H | 0.03 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTexture | getLuaTableKey | 3 | H | 0.02 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTexture | getType | 3 | H | 0.02 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTexture | getAutoApplyMode | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTexture | isValueSet | 3 | H | 0.01 | list | ui |
| M | zombie.core.Color | set | 2 | HN | 9.80 | list | ui |
| S | Color | new | 2 | HN | 1.30 | list | ui |
| M | zombie.core.ImmutableColor | getBlueFloat | 2 | N | 0.07 | list | ui |
| M | zombie.core.ImmutableColor | getGreenFloat | 2 | N | 0.07 | list | ui |
| M | zombie.core.ImmutableColor | getRedFloat | 2 | N | 0.07 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | getTint | 2 | N | 0.06 | list | ui |
| M | zombie.core.Core | getObjectHighlitedColor | 2 | MN | 0.05 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | getBaseTexture | 2 | N | 0.03 | list | ui |
| M | zombie.core.Core | getMpTextColor | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | getNoTargetColor | 2 | MN | 0.03 | list | ui |
| M | zombie.core.Core | getTargetColor | 2 | MN | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | hasBodyVisualFromItemType | 2 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | getHairColor | 2 | N | 0.02 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | getSkinTextureIndex | 2 | N | 0.02 | list | ui |
| M | zombie.core.Core | getWorldItemHighlightColor | 2 | MN | 0.02 | list | ui |
| M | zombie.core.skinnedmodel.visual.HumanVisual | getBodyHairIndex | 2 | N | 0.01 | list | other |
| M | zombie.scripting.objects.Item | getIconsForTexture | 1 | N | 27.97 | list | ui |
| M | zombie.core.textures.Texture | getOffsetX | 1 | N | 1.70 | list | ui |
| M | zombie.core.textures.Texture | getOffsetY | 1 | N | 1.70 | list | ui |
| M | zombie.core.textures.VideoTexture | RenderFrame | 1 | N | 1.00 | list | ui |
| M | zombie.iso.weather.ClimateManager | setSeasonColorDusk | 1 | N | 0.40 | list | - |
| M | zombie.iso.weather.ClimateManager | setSeasonColorDawn | 1 | N | 0.27 | list | ui |
| M | zombie.iso.weather.ClimateManager | setSeasonColorDay | 1 | N | 0.27 | list | - |
| M | zombie.iso.weather.ClimateColorInfo | setExterior | 1 | N | 0.22 | list | ui |
| M | zombie.iso.weather.ClimateColorInfo | setInterior | 1 | N | 0.22 | list | ui |
| S | ItemCodeOnCreate | onCreateRandomColor | 1 | N | 0.19 | list | - |
| M | zombie.core.skinnedmodel.population.ClothingItem | hasModel | 1 | N | 0.12 | list | ui |
| M | zombie.core.skinnedmodel.population.ClothingItem | getAllowRandomTint | 1 | N | 0.09 | list | ui |
| M | zombie.vehicles.VehiclePart | createSpotLightColor | 1 | N | 0.09 | list | ui |
| M | zombie.core.skinnedmodel.population.ClothingItem | getBaseTextures | 1 | N | 0.08 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | copyBlood | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | copyDirt | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | copyHoles | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | copyPatches | 1 | N | 0.03 | list | ui |
| M | zombie.inventory.types.Clothing | getColor | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | getDecal | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.population.VoiceStyle | getPrefix | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.population.VoiceStyle | getVoiceType | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | setBaseTexture | 1 | N | 0.03 | list | ui |
| M | zombie.inventory.types.Clothing | setColor | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | setDecal | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | setTextureChoice | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | setTint | 1 | N | 0.03 | list | ui |
| G |  | useTextureFiltering | 1 | N | 0.03 | list | ui |
| M | zombie.core.Core | allowOptionTextureCompression | 1 | N | 0.02 | list | ui |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorBlizzard | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorBlueish | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorGreenish | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorPurplish | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorReddish | 1 | N | 0.02 | list | - |
| M | zombie.iso.weather.WeatherPeriod | getCloudColorTropical | 1 | N | 0.02 | list | - |
| M | zombie.core.textures.ColorInfo | equals | 1 | H | 0.01 | list | ui |
| M | zombie.core.Core | getOptionAimTextureIndex | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionCrosshairTextureIndex | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMaxTextureSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionMaxVehicleTextureSize | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionReticleTextureIndex | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowAimTexture | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowReticleTexture | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionShowValidTargetReticleTexture | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionSimpleClothingTextures | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionSimpleWeaponTextures | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionTextureCompression | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionValidTargetReticleTextureIndex | 1 | M | 0.01 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | addFill | 1 | H | 0.01 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | addTexture | 1 | H | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.CraftRecipeListNode | getIconTexture | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1 | newTextureLayer | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | setBoundsInSquares | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | setMinZoom | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | setTile | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.styles.WorldMapStyleV1$WorldMapTextureStyleLayerV1 | setUseWorldBounds | 1 | H | 0.00 | list | ui |

## input (106 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| M | zombie.input.JoypadButton | isDown | 43 | HLMN | 67.28 | list | ui |
| M | zombie.input.JoypadAxis2d | getValueX | 43 | HLMN | 28.83 | list | ui |
| M | zombie.input.JoypadAxis2d | getValueY | 43 | HLMN | 28.83 | list | ui |
| M | zombie.input.JoypadAxis1d | getValue | 43 | HLMN | 9.61 | list | ui |
| G |  | getMouseY | 40 | HLMN | 22.98 | list | ui |
| G |  | getMouseX | 39 | HLMN | 12.98 | list | ui |
| G |  | isCtrlKeyDown | 27 | HL | 0.68 | list | ui |
| S | Key | setHighlightDoors | 27 | HL | 0.17 | list | ui |
| M | zombie.core.Core | isKey | 17 | HLMN | 8.24 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | isManualSelectInputs | 15 | H | 4.87 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getResourceType | 15 | H | 3.65 | list | ui |
| M | zombie.entity.components.crafting.recipe.CraftRecipeData | getFirstManualInputFor | 15 | H | 1.83 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getSatisfiedInputItems | 15 | H | 1.83 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | allowDestroyedItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | allowFrozenItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | allowRottenItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | dontAllowFrozenItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getAmount | 15 | H | 1.82 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getInputCount | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getMaxAmount | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isCookedFoodItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isDamaged | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isEmpty | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isEmptyContainer | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isFull | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isHeadPart | 15 | H | 1.82 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | isInputSatisfied | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isNotDull | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isNotWorn | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isSharpenable | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isUncookedFoodItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isUndamaged | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isWholeFoodItem | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isWorn | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | mayDegrade | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | mayDegradeHeavy | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | mayDegradeLight | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | mayDegradeVeryLight | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | notEmpty | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | notFull | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | sharpnessCheck | 15 | H | 1.82 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getPossibleInputItems | 15 | H | 0.67 | list | other |
| M | zombie.scripting.entity.components.crafting.InputScript | isKeep | 15 | H | 0.62 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | areAllInputItemsSatisfied | 15 | H | 0.19 | list | - |
| M | zombie.characters.IsoPlayer | getJoypadBind | 11 | HLN | 1.00 | list | ui |
| G |  | isMouseButtonDown | 8 | H | 0.26 | list | ui |
| M | zombie.core.Core | getKey | 8 | HMN | 0.18 | list | ui |
| M | zombie.worldMap.streets.WorldMapStreetsV1 | setMouseOverStreet | 6 | H | 1.00 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | shouldShowManualSelectInputs | 5 | H | 0.03 | list | ui |
| G |  | getKeyName | 3 | MN | 1.55 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiBoolean | getLuaTableKey | 3 | H | 0.43 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiDouble | getLuaTableKey | 3 | H | 0.36 | list | ui |
| M | zombie.scripting.entity.components.crafting.CraftRecipe | getInputs | 3 | H | 0.02 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiFontType | getLuaTableKey | 3 | H | 0.02 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getCreateToItemScript | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isAutomationOnly | 3 | H | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.CraftRecipeData | getDataForInputScript | 3 | H | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | getManualSelectInputScriptFilter | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isTool | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getConsumeFromItemScript | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getIntAmount | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | getIntMaxAmount | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | hasFlag | 3 | H | 0.01 | list | ui |
| M | zombie.characters.IsoPlayer | isIgnoreContextKey | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isItemCount | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isUsesPartialItem | 3 | H | 0.01 | list | ui |
| M | zombie.scripting.entity.components.crafting.InputScript | isVariableAmount | 3 | H | 0.01 | list | ui |
| M | zombie.inventory.types.HandWeapon | isFavouriteRecipeInput | 2 | H | 2.88 | list | ui |
| M | zombie.core.Core | addKeyBinding | 2 | MN | 2.77 | list | ui |
| S | JoypadAxis1d | getAxes | 2 | MN | 1.00 | list | ui |
| S | JoypadAxis2d | getAxes | 2 | MN | 1.00 | list | ui |
| S | JoypadButton | getButtons | 2 | MN | 1.00 | list | ui |
| M | zombie.inventory.types.Food | isFavouriteRecipeInput | 2 | H | 0.96 | list | ui |
| M | zombie.inventory.types.InventoryContainer | isFavouriteRecipeInput | 2 | H | 0.96 | list | ui |
| M | zombie.inventory.types.Clothing | isFavouriteRecipeInput | 2 | H | 0.96 | list | ui |
| M | zombie.inventory.types.Literature | isFavouriteRecipeInput | 2 | H | 0.96 | list | ui |
| M | zombie.core.Core | reinitKeyMaps | 2 | MN | 0.02 | list | ui |
| G |  | isKeyDown | 2 | H | 0.01 | list | ui |
| M | zombie.input.KeybindId | getId | 1 | N | 1.38 | list | ui |
| M | zombie.characters.CharacterJoypadButtonBinding | getNameTranslationKey | 1 | N | 0.42 | list | ui |
| S | CharacterJoypadButtonBinding | findBindings | 1 | N | 0.38 | list | ui |
| M | zombie.input.JoypadButton | getNameTranslationKey | 1 | N | 0.25 | list | ui |
| M | zombie.input.JoypadAxis1d | getNameTranslationKey | 1 | N | 0.10 | list | ui |
| M | zombie.characters.CharacterJoypadButtonBinding | getAxisMinThreshold | 1 | N | 0.08 | list | ui |
| M | zombie.characters.CharacterJoypadButtonBinding | isAxisMaxThresholdInfinity | 1 | N | 0.08 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | setModDataKeys | 1 | N | 0.08 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | setObjectModDataKeys | 1 | N | 0.08 | list | ui |
| M | zombie.inventory.types.Key | getCategory | 1 | N | 0.06 | list | ui |
| S | CharacterJoypadAxis2dBinding | findBindings | 1 | N | 0.03 | list | ui |
| M | zombie.input.JoypadAxis2d | getNameTranslationKey | 1 | N | 0.03 | list | ui |
| M | zombie.characters.CharacterJoypadAxis2dBinding | getNameTranslationKey | 1 | N | 0.03 | list | ui |
| S | TemplateText | RegisterKey | 1 | N | 0.02 | list | ui |
| S | KeyNamer | clear | 1 | N | 0.02 | list | ui |
| M | zombie.characters.IsoPlayer | createKeyRing | 1 | N | 0.02 | list | ui |
| S | Keyboard | getKeyName | 1 | N | 0.02 | list | ui |
| M | zombie.globalObjects.SGlobalObjectSystem | setObjectSyncKeys | 1 | N | 0.02 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTranslateString | getLuaTableKey | 1 | H | 0.01 | list | ui |
| M | zombie.core.Core | getOptionCycleContainerKey | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionGamepadBindingPreset | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionLeaveKeyInIgnition | 1 | M | 0.01 | list | ui |
| M | zombie.core.Core | getOptionRadialMenuKeyToggle | 1 | M | 0.01 | list | ui |
| S | Keyboard | initKeyNames | 1 | M | 0.01 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | autoPopulateInputs | 1 | H | 0.00 | list | ui |
| M | zombie.characters.IsoPlayer | setJoypadIgnoreAimUntilCentered | 1 | H | 0.00 | list | ui |
| M | zombie.entity.components.crafting.recipe.HandcraftLogic | setManualSelectInputs | 1 | H | 0.00 | list | ui |
| M | zombie.worldMap.UIWorldMap | setWantKeyEvents | 1 | H | 0.00 | list | ui |

## fonts and text (33 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | getTextManager | 43 | HLMN | 361.00 | list | ui |
| M | zombie.ui.TextManager | MeasureStringX | 43 | HLMN | 208.00 | list | ui |
| M | zombie.ui.TextManager | MeasureStringY | 43 | HLMN | 180.00 | list | ui |
| G |  | getText | 40 | HLMN | 16.31 | list | ui |
| M | zombie.ui.TextManager | getFontHeight | 34 | HLMN | 22.00 | list | ui |
| M | zombie.ui.TextManager | MeasureFont | 33 | HMN | 94.00 | list | ui |
| G |  | getTexture | 31 | HLMN | 9.46 | list | ui |
| M | zombie.characters.professions.CharacterProfessionDefinition | getTexture | 16 | HLN | 74.00 | list | ui |
| M | zombie.ui.TextManager | getFontFromEnum | 16 | HMN | 56.00 | list | ui |
| M | zombie.ui.TextManager | WrapText | 15 | H | 11.77 | list | ui |
| M | zombie.ui.UITextBox2 | getText | 4 | HN | 3.00 | list | ui |
| M | zombie.scripting.ui.XuiLuaStyle$XuiTexture | getTexture | 3 | H | 0.01 | list | ui |
| G |  | getTextOrNull | 2 | LN | 0.39 | list | ui |
| M | zombie.core.skinnedmodel.visual.ItemVisual | getTextureChoice | 2 | N | 0.03 | list | ui |
| M | zombie.characters.traits.CharacterTraitDefinition | getTexture | 1 | N | 243.00 | list | ui |
| M | zombie.inventory.types.Clothing | getTexture | 1 | N | 8.65 | list | ui |
| M | zombie.inventory.types.ComboItem | getTexture | 1 | N | 5.95 | list | ui |
| M | zombie.inventory.types.Food | getTexture | 1 | N | 5.88 | list | ui |
| M | zombie.inventory.types.HandWeapon | getTexture | 1 | N | 2.77 | list | ui |
| M | zombie.inventory.types.Literature | getTexture | 1 | N | 2.35 | list | ui |
| M | zombie.core.SurvivalGuideEntry | getText | 1 | N | 1.35 | list | ui |
| M | zombie.inventory.types.DrainableComboItem | getTexture | 1 | N | 1.15 | list | ui |
| M | zombie.inventory.types.InventoryContainer | getTexture | 1 | N | 0.52 | list | ui |
| M | zombie.inventory.types.AlarmClockClothing | getTexture | 1 | N | 0.23 | list | ui |
| M | zombie.inventory.types.Radio | getTexture | 1 | N | 0.22 | list | ui |
| M | zombie.worldMap.symbols.MapSymbolDefinitions$MapSymbolDefinition | getTexturePath | 1 | H | 0.15 | list | ui |
| M | zombie.inventory.types.WeaponPart | getTexture | 1 | N | 0.10 | list | ui |
| M | zombie.inventory.types.MapItem | getTexture | 1 | N | 0.08 | list | ui |
| M | zombie.inventory.types.Moveable | getTexture | 1 | N | 0.03 | list | ui |
| M | zombie.inventory.types.AlarmClock | getTexture | 1 | N | 0.03 | list | ui |
| M | zombie.inventory.types.Key | getTexture | 1 | N | 0.03 | list | ui |
| M | zombie.core.skinnedmodel.population.ClothingItem | getTextureChoices | 1 | N | 0.02 | list | ui |
| M | zombie.ui.TextManager | isUsingNonEnglishFonts | 1 | H | 0.00 | list | ui |

## library (string, table, math, os) (29 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| L | math | max | 43 | HLMN | 103.24 | lua | ui |
| L | math | abs | 43 | HLMN | 48.62 | lua | ui |
| L | math | min | 43 | HLMN | 43.00 | lua | ui |
| L | table | insert | 33 | HLMN | 684.00 | lua | ui |
| L | math | floor | 29 | HLMN | 72.15 | lua | ui |
| L | table | wipe | 28 | HLN | 369.15 | lua | other |
| L | table | remove | 28 | HLN | 0.67 | lua | ui |
| L | string | find | 26 | HLMN | 1159.00 | lua | ui |
| L | math | ceil | 24 | HMN | 283.78 | lua | ui |
| L | string | len | 24 | HLMN | 8.86 | lua | ui |
| L | string | sub | 23 | HLMN | 491.00 | lua | ui |
| L | string | format | 23 | HLMN | 38.43 | lua | ui |
| L | string | gsub | 22 | HLMN | 9.00 | lua | ui |
| L | string | trim | 16 | HMN | 411.00 | lua | ui |
| L | string | contains | 16 | HMN | 361.00 | lua | ui |
| L | math | fmod | 16 | HN | 19.60 | lua | other |
| L | string | gmatch | 15 | HLM | 7.82 | lua | ui |
| L | string | split | 5 | HMN | 6.00 | lua | ui |
| L | string | match | 4 | HMN | 33.13 | lua | ui |
| L | string | sort | 3 | HLN | 57.16 | lua | ui |
| L | string | lower | 3 | MN | 0.97 | lua | ui |
| L | table | sort | 3 | HLN | 0.23 | lua | ui |
| L | string | upper | 3 | H | 0.04 | lua | ui |
| L | math | length2 | 1 | M | 320.00 | lua | other |
| L | math | length2sq | 1 | M | 320.00 | lua | other |
| L | math | sqrt | 1 | M | 320.00 | lua | other |
| L | math | sign | 1 | M | 36.00 | lua | ui |
| L | math | isBetweenInclusive | 1 | N | 1.67 | lua | other |
| L | math | rangesOverlap | 1 | N | 0.57 | lua | other |

## java utilities (26 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| M | java.util.ArrayList | size | 30 | HLMN | 5.39 | impl | ui |
| M | java.util.List | get | 27 | HLMN | 25.00 | list | ui |
| M | java.util.List | size | 27 | HLMN | 1.00 | list | ui |
| M | java.lang.String | find | 26 | HLMN | 1159.00 | list | ui |
| M | java.util.Stack | isEmpty | 25 | HL | 1.00 | list | ui |
| M | java.lang.String | len | 24 | HLMN | 8.86 | list | ui |
| M | java.lang.String | sub | 23 | HLMN | 491.00 | list | ui |
| M | java.lang.String | format | 23 | HLMN | 38.43 | list | ui |
| M | java.util.ArrayList | get | 23 | HLMN | 15.22 | impl | ui |
| M | java.lang.String | gsub | 22 | HLMN | 9.00 | list | ui |
| M | java.lang.String | trim | 16 | HMN | 411.00 | list | ui |
| M | java.lang.String | contains | 16 | HMN | 361.00 | list | ui |
| M | java.lang.String | gmatch | 15 | HLM | 7.82 | list | ui |
| M | java.lang.String | split | 5 | HMN | 6.00 | list | ui |
| M | java.lang.String | match | 4 | HMN | 33.13 | list | ui |
| M | java.lang.String | sort | 3 | HLN | 57.16 | list | ui |
| M | java.lang.String | lower | 3 | MN | 0.97 | list | ui |
| M | java.lang.String | upper | 3 | H | 0.04 | list | ui |
| M | java.util.ArrayList | add | 2 | HN | 46.82 | list | ui |
| S | ArrayList | new | 2 | HN | 0.02 | list | ui |
| M | java.util.HashSet | contains | 1 | N | 27.97 | list | ui |
| M | java.util.ArrayList | isEmpty | 1 | N | 2.07 | impl | ui |
| M | java.util.ArrayList | clear | 1 | N | 0.83 | list | ui |
| M | java.util.HashMap | get | 1 | N | 0.82 | list | ui |
| M | java.util.HashMap | put | 1 | N | 0.42 | list | ui |
| M | java.util.Stack | contains | 1 | H | 0.10 | list | ui |

## audio (12 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | getSoundManager | 10 | HMN | 1.00 | list | ui |
| M | zombie.DummySoundManager | playUISound | 10 | HMN | 1.00 | list | ui |
| M | zombie.audio.MusicIntensityConfig | checkHealthPanelVisible | 9 | H | 0.17 | list | ui |
| S | MusicIntensityConfig | getInstance | 9 | H | 0.17 | list | ui |
| M | zombie.DummySoundManager | stopUISound | 2 | M | 0.02 | list | ui |
| M | zombie.characters.IsoPlayer | playSoundLocal | 2 | H | 0.00 | list | ui |
| M | zombie.inventory.types.ComboItem | setConditionNoSound | 1 | N | 0.78 | list | ui |
| M | zombie.iso.objects.IsoThumpable | setBreakSound | 1 | N | 0.24 | list | ui |
| M | zombie.inventory.types.DrainableComboItem | setConditionNoSound | 1 | N | 0.02 | list | ui |
| M | zombie.inventory.types.Radio | setConditionNoSound | 1 | N | 0.02 | list | ui |
| M | zombie.characters.IsoPlayer | triggerMusicIntensityEvent | 1 | N | 0.01 | list | ui |
| S | GameSounds | fix3DListenerPosition | 1 | H | 0.00 | list | ui |

## network and mods (6 names)

| g | class | name | screens | where | max/frame | status | spec |
|---|---|---|---|---|---|---|---|
| G |  | isClient | 29 | HLN | 6.50 | list | ui |
| G |  | isServer | 26 | HLN | 28.16 | list | ui |
| G |  | isSteamRunningOnSteamDeck | 16 | MN | 4.81 | list | ui |
| S | ActiveMods | getById | 1 | N | 2.00 | list | ui |
| M | zombie.modding.ActiveMods | copyFrom | 1 | N | 1.00 | list | ui |
| G |  | getSteamModeActive | 1 | N | 0.02 | list | ui |

## Events

| event | screens | max/frame | kinds |
|---|---|---|---|
| EveryOneMinute | 20 | 0.01 |  |
| EveryTenMinutes | 3 | 0.00 |  |
| LevelPerk | 1 | 0.17 | u:IsoPlayer,u:PerkFactory$Perk,i,b |
| LoadChunk | 1 | 2.82 | u:IsoChunk |
| LoadGridsquare | 1 | 205.81 | u:IsoGridSquare |
| OnAIStateChange | 25 | 0.09 | u:IsoZombie,u:ZombieIdleState,nil |
| OnCGlobalObjectSystemInit | 1 | 0.02 |  |
| OnClimateManagerInit | 1 | 0.02 | u:ClimateManager |
| OnClimateTick | 21 | 0.02 | u:ClimateManager |
| OnContainerUpdate | 2 | 0.04 |  |
| OnContextKey | 1 | 0.00 | u:IsoPlayer,i |
| OnCreateLivingCharacter | 1 | 0.02 | u:IsoSurvivor,u:SurvivorDesc |
| OnCreatePlayer | 1 | 0.02 | i,u:IsoPlayer |
| OnCreateUI | 1 | 0.02 |  |
| OnCustomUIKey | 3 | 0.02 | i |
| OnCustomUIKeyPressed | 3 | 0.02 | i |
| OnCustomUIKeyReleased | 3 | 0.02 | i |
| OnDeadBodySpawn | 1 | 0.07 | u:IsoDeadBody |
| OnDeviceText | 25 | 0.04 | nil,s,i,i,i,s,u:IsoRadio ; nil,s,i,i,i,s,u:IsoTelevision |
| OnDistributionMerge | 1 | 0.02 |  |
| OnEquipPrimary | 1 | 0.00 | u:IsoPlayer,u:HandWeapon |
| OnFETick | 16 | 1.00 | i |
| OnFillContainer | 1 | 6.51 | s,s,u:ItemContainer |
| OnGameStart | 1 | 0.02 |  |
| OnGameTimeLoaded | 1 | 0.02 |  |
| OnInitGlobalModData | 1 | 0.02 | b |
| OnInitRecordedMedia | 1 | 0.02 | u:RecordedMedia |
| OnInitSeasons | 1 | 0.02 | u:ErosionSeason |
| OnInitWorld | 1 | 0.02 |  |
| OnKeyKeepPressed | 17 | 2.41 | i |
| OnKeyPressed | 6 | 0.02 | i |
| OnKeyStartPressed | 6 | 0.02 | i |
| OnLoad | 1 | 0.00 |  |
| OnLoadMapZones | 1 | 0.02 |  |
| OnLoadRadioScripts | 1 | 0.02 | u:RadioScriptManager,b |
| OnLoadedMapZones | 1 | 0.02 |  |
| OnLoadedTileDefinitions | 1 | 0.02 | u:IsoSpriteManager |
| OnMouseDown | 3 | 0.01 | i,i |
| OnMouseMove | 28 | 27.62 | i,i,i,i |
| OnMouseUp | 2 | 0.00 | i,i |
| OnMouseWheel | 1 | 0.01 | i |
| OnNewGame | 1 | 0.02 | u:IsoPlayer,u:IsoGridSquare |
| OnObjectAboutToBeRemoved | 1 | 6.09 | u:IsoTree |
| OnObjectCollide | 6 | 0.02 | u:IsoZombie,u:IsoWindow |
| OnObjectLeftMouseButtonDown | 3 | 0.01 | u:IsoObject,i,i |
| OnObjectLeftMouseButtonUp | 11 | 0.56 | u:IsoObject,i,i |
| OnObjectRightMouseButtonDown | 1 | 0.00 | u:IsoObject,i,i |
| OnObjectRightMouseButtonUp | 1 | 0.00 | u:IsoObject,i,i |
| OnPlayerMove | 1 | 0.00 | u:IsoPlayer |
| OnPlayerUpdate | 25 | 1.00 | u:IsoPlayer |
| OnPostDistributionMerge | 1 | 0.02 |  |
| OnPostMapLoad | 1 | 0.02 | u:IsoCell,i,i |
| OnPostRender | 27 | 1.00 |  |
| OnPostUIDraw | 43 | 1.15 |  |
| OnPreDistributionMerge | 1 | 0.02 |  |
| OnPreMapLoad | 1 | 0.02 |  |
| OnPreUIDraw | 43 | 1.15 |  |
| OnRefreshInventoryWindowContainers | 2 | 0.12 | t,s |
| OnRenderTick | 43 | 1.00 |  |
| OnRightMouseDown | 1 | 0.00 | i,i |
| OnRightMouseUp | 1 | 0.00 | i,i |
| OnSGlobalObjectSystemInit | 1 | 0.02 |  |
| OnSave | 1 | 0.02 |  |
| OnSpawnRegionsLoaded | 2 | 1.00 | t |
| OnSpawnVehicleEnd | 1 | 0.02 | u:BaseVehicle |
| OnSpawnVehicleStart | 1 | 0.02 | u:BaseVehicle |
| OnTemplateTextInit | 1 | 0.02 |  |
| OnTick | 25 | 1.00 | i |
| OnTickEvenPaused | 27 | 1.00 | i |
| OnTileRemoved | 1 | 6.09 | u:IsoTree |
| OnWeatherPeriodStart | 1 | 0.15 | u:WeatherPeriod |
| OnWeatherPeriodStop | 1 | 0.67 | u:WeatherPeriod |
| OnWorldSound | 25 | 0.01 | i,i,i,i,i,u:IsoRadio ; i,i,i,i,i,u:IsoTelevision |
| OnZombieCreate | 1 | 0.60 | u:IsoZombie |
| OnZombieUpdate | 25 | 32.00 | u:IsoZombie |
| RenderOpaqueObjectsInWorld | 27 | 1.00 | i,i,i,i,nil ; i,i,i,i,u:IsoGridSquare |
| onAddForageDefs | 1 | 0.02 | t |
| preAddCatDefs | 1 | 0.02 | t |
| preAddForageDefs | 1 | 0.02 | t |
| preAddItemDefs | 1 | 0.02 | t |
| preAddSkillDefs | 1 | 0.02 | t |
| preAddZoneDefs | 1 | 0.02 | t |
