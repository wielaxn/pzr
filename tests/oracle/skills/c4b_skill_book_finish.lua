-- c4b (client): finish a skill book: the stored pages are set to two pages before the end, then the shipped reading action runs to its end; the multiplier
-- entry, the experience and the stores are read before and after. Black-box probe; the action is the game's own.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(90)
local function state(perk, bookType)
  local xp = p:getXp()
  return { mult = xp:getMultiplier(perk), xp = xp:getXP(perk), level = p:getPerkLevel(perk), pages = p:getAlreadyReadPages(bookType), read = p:isLiteratureRead(bookType), map = tostring(xp:getMultiplierMap()) }
end
local function read_end(tag, bookType, traitName, perk, level, leave)
  p:setPerkLevelDebug(perk, level)
  local traits = p:getCharacterTraits()
  for _, t in ipairs({ "FAST_READER", "SLOW_READER", "ILLITERATE" }) do traits:remove(CharacterTrait[t]) end
  if traitName then traits:add(CharacterTrait[traitName]) end
  p:getXp():addXpMultiplier(perk, 0, 0, 0)
  local inv = p:getInventory()
  local book = instanceItem(bookType)
  inv:AddItem(book)
  local pages = book:getNumberOfPages()
  p:setAlreadyReadPages(bookType, pages - leave)
  Pz.log({ ev = "end_start", tag = tag, book = bookType, pages = pages, level = level, trait = tostring(traitName), before = state(perk, bookType) })
  local ok, err = pcall(function() ISInventoryPaneContextMenu.readItem(book, p:getPlayerNum()) end)
  Pz.log({ ev = "end_queued", tag = tag, ok = ok, err = tostring(err) })
  local n0 = Pz.n()
  while Pz.n() - n0 < 60 * 90 do
    Pz.wait(30)
    if not ISTimedActionQueue.isPlayerDoingAction(p) and Pz.n() - n0 > 90 then break end
  end
  Pz.log({ ev = "end_done", tag = tag, seconds = (Pz.n() - n0) / 60, after = state(perk, bookType) })
  pcall(function() ISTimedActionQueue.clear(p) end)
  inv:Remove(book)
end
read_end("carp1_lvl1", "Base.BookCarpentry1", nil, Perks.Woodwork, 1, 2)
read_end("carp1_lvl0", "Base.BookCarpentry1", nil, Perks.Woodwork, 0, 2)
read_end("carp2_lvl3_fast", "Base.BookCarpentry2", "FAST_READER", Perks.Woodwork, 3, 2)
read_end("carp2_lvl3_slow", "Base.BookCarpentry2", "SLOW_READER", Perks.Woodwork, 3, 2)
read_end("carp2_lvl3_illiterate", "Base.BookCarpentry2", "ILLITERATE", Perks.Woodwork, 3, 2)
read_end("carp2_lvl6", "Base.BookCarpentry2", nil, Perks.Woodwork, 6, 2)
read_end("carp3_lvl5", "Base.BookCarpentry3", nil, Perks.Woodwork, 5, 2)
read_end("aim1_lvl1", "Base.BookAiming1", nil, Perks.Aiming, 1, 2)
read_end("cook1_lvl1", "Base.BookCooking1", nil, Perks.Cooking, 1, 2)
if not Pz.suite then Pz.done() end
