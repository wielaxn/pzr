-- c4 (client): run the shipped reading action on a skill book and read what it leaves in the engine's stores (pages read, experience multiplier entry),
-- for a normal reader, a Fast Reader and a Slow Reader. Black-box probe: the shipped functions are called, nothing of them is copied.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(90)
local function perk_state(perk)
  local xp = p:getXp()
  return { mult = xp:getMultiplier(perk), xp = xp:getXP(perk), level = p:getPerkLevel(perk) }
end
local function read_book(tag, bookType, traitName, perk, startLevel)
  p:setPerkLevelDebug(perk, startLevel)
  local traits = p:getCharacterTraits()
  for _, t in ipairs({ "FAST_READER", "SLOW_READER", "ILLITERATE" }) do traits:remove(CharacterTrait[t]) end
  if traitName then traits:add(CharacterTrait[traitName]) end
  local inv = p:getInventory()
  local book = instanceItem(bookType)
  inv:AddItem(book)
  Pz.log({ ev = "book_start", tag = tag, book = bookType, pages = book:getNumberOfPages(), first = book:getLvlSkillTrained(), levels = book:getNumLevelsTrained(), before = perk_state(perk) })
  local ok, err = pcall(function() ISInventoryPaneContextMenu.readItem(book, p:getPlayerNum()) end)
  Pz.log({ ev = "book_queued", tag = tag, ok = ok, err = tostring(err) })
  local n0 = Pz.n()
  local last = -1
  while Pz.n() - n0 < 60 * 150 do
    Pz.wait(60)
    local busy = ISTimedActionQueue.isPlayerDoingAction(p)
    local pages = p:getAlreadyReadPages(bookType)
    if pages ~= last or not busy then Pz.log({ ev = "book_progress", tag = tag, t = (Pz.n() - n0) / 60, busy = busy, pages = pages, state = perk_state(perk) }) last = pages end
    if not busy then break end
  end
  Pz.log({ ev = "book_end", tag = tag, seconds = (Pz.n() - n0) / 60, pages = p:getAlreadyReadPages(bookType), read = p:isLiteratureRead(bookType), after = perk_state(perk), map = tostring(p:getXp():getMultiplierMap()) })
  pcall(function() ISTimedActionQueue.clear(p) end)
  inv:Remove(book)
end
read_book("normal_carp1", "Base.BookCarpentry1", nil, Perks.Woodwork, 1)
read_book("fast_carp2", "Base.BookCarpentry2", "FAST_READER", Perks.Woodwork, 3)
read_book("slow_carp2", "Base.BookCarpentry2", "SLOW_READER", Perks.Woodwork, 3)
if not Pz.suite then Pz.done() end
