# Credits screen of the main menu

Ledger ids: ui.credits.lists.001, ui.credits.text.001, ui.credits.scroll.001, ui.credits.controls.001, ui.credits.translators.001
Tier: exact (every number below is measured on the stock, frame by frame, or read from the lists the stock's Lua calls return)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/ui/credits.md". Sibling specs: [element-tree](element-tree.md) (T6 scroll offsets, T8 resize pass: the credits panel needs the resize pass to paginate its text, so a clean tree
that never runs `onResize` after creation shows the first page and never moves), [boot-and-flow](boot-and-flow.md) (the menu the screen is opened from), [translations](../data/translations.md) C1 (the translator lists),
[fonts-and-text](fonts-and-text.md) (the rich text the screen's panel shows).

The screen is the shipped Lua's (a full-window panel with a rich text panel, a pause button and a speed button); the engine's part is the credits lists the Lua asks for, the translator lists, the rich text panel and its scroll,
and the tree rules above. This spec says what the stock does so that the shipped Lua, run unmodified, shows the same screen.

## Behaviour

Pressing CREDITS on the main menu opens a black full-window screen. The heading "PROJECT ZOMBOID IS PROUDLY MADE BY", the studio's logo and the credits text fade in together, then the text climbs the window one pixel every frame
until its end is reached; there it stays. Two buttons at the bottom right stop the scroll and change its speed. Escape closes the screen and the menu is back.

## Inputs

The credits lists (CR1 to CR4), the translator lists (CR5), the translation texts of the group and role titles (`credits_role_group.*`, `credits_role.*` in the `Credits` table, [translations](../data/translations.md) C2),
the window size (1280 by 720 measured), the frame count.

## Rules

CR1. **The groups.** `CreditsRoleGroup.getAll()` is a list of **18 groups**, in this order (the member's constant name, its roles, its names in all its roles, its logo):
`EXECUTIVES_AND_LEADERSHIP` (6 roles, 9 names, none), `MUSIC_BY` (1, 1, none), `PROGRAMMING_TEAM` (4, 23, none), `CREATIVE_TEAM` (7, 20, none), `RESEARCH_AND_DEVELOPMENT` (1, 2, none), `PRODUCTION` (2, 2, none),
`QUALITY_ASSURANCE` (3, 5, none), `ADMINISTRATION` (11, 15, none), `VERTEX_BREAK` (4, 10, `media/ui/Logos/VertexBreak_credits.png`), `SOUND_ARRIVAL` (8, 14, `media/ui/Logos/Arrival_credits.png`),
`GENERAL_ARCADE` (1, 2, `media/ui/Logos/GeneralArcade_credits.png`), `TEA` (6, 8, `media/ui/Logos/TEA_credits.png`), `USS` (6, 12, none), `CONTRIBUTORS` (5, 116, none), `LOCALIZATION` (1, 0, none),
`TMG` (13, 36, none), `TOOLS` (0, 0, none), `IN_LOVING_MEMORY_OF` (1, 2, none). Totals: **18 groups, 80 roles, 277 names** (the same name may stand under more than one role). `getTitle()` of a group is
its translation key (`credits_role_group.<constant name in lower case>`), `getLogo()` its logo path or nil, `getRoles()` its list of roles.
CR2. **The roles.** A role has `getTitle()` (its translation key, `credits_role.<constant name in lower case>`) and `getNames()` (a list of name objects, `getName()` the person's name, in the credits' own order, which is not alphabetical
across roles). The one role with no names is the `LOCALIZATION` group's single role: the screen fills it from the translator lists (CR5). The names are data of the credits, not of the install; the implementer reads them from the
credits file the tool `tools/gen_credits/gen_credits.py` writes from a stock run (`.local/credits/credits.tsv`, never committed; registry row D216); this spec lists counts only.
CR3. **The enum members.** Groups and roles behave as members of an enumeration: `tostring(member)` and `member:name()` are the constant name (`HEAD_RACCOON`, `FOUNDERS`, `TMG`), `member:ordinal()` the declaration index
(groups: 0 to 17 in the order of CR1; roles: 0 to 79, each number once, **not** in the order the groups list them: `HEAD_RACCOON` 0, `FOUNDERS` 1, `ART_DIRECTOR` 2, `TECHNICAL_DIRECTOR` 3, `PRODUCTION_DIRECTOR` 4, `DESIGN_DIRECTOR` 5,
`MUSIC_ORIGINALLY_COMPOSED_BY` 6, `LEAD_GAMEPLAY_PROGRAMMER` 7, `LEAD_TECHNICAL_PROGRAMMER` 8, `ENGINEERS` 9, `ADDITIONAL_CODE` 10, ...), and the member is **the same object** as the table field of that name
(`CreditsRole.FOUNDERS == role` is true for the role the walk hands out, likewise `CreditsRoleGroup.TMG`): the screen compares roles with the table's constants, so a copy that is merely equal would make the comparison false.
Measured: 80 of 80 roles and 18 of 18 groups.
CR4. **The text.** The shipped Lua builds one rich text from the lists, a heading style for each group's title (`<SIZE:credits2>`), a role style (`<SIZE:credits1>`) and the names, one per line, between blocks of empty lines, with the
group logos as centred images, the Tools block (the audio engine's and the video library's notices and logos) and "IN LOVING MEMORY OF"; the text of the stock run is **1,059 lines, 18,644 characters, 8 images and one video**
(the title video), and its height as the panel measures it after the first layout is **20,573 pixels**. The panel is 1280 by 720. The layout needs the resize pass of the tree ([element-tree](element-tree.md) T8): the panel marks its text
dirty when it is resized and builds the lines and its scroll height at the next draw; an element that was never resized keeps scroll height 0 and cannot scroll.
CR5. **Translator lists.** `CreditsRole.getTranslatorCredits()` returns a Lua table with **28 entries**, key the language's display name (text), value a list of that language's translators (userdata with `size()`, `get(i)`
counting from 0; the `#` operator is not defined on it, `[1]` is nil); `CreditsRole.getTranslatorCreditsList(language)` takes a language object (`Translator.getLanguage()`), never a string (a text or a name raises an error
"expected argument of type Language, got String"), and returns the same kind of list; for English it has one element, a space. Sizes measured: `Bahasa Indonesia` 1, `Català` 2, `Chinese (Simplified)` 4, `Chinese (Traditional)` 4, `Dansk` 4,
`Deutsch` 4, `Español (Argentina)` 9, `Español (Chile)` 2, `Español (España)` 4, `Español (México)` 3, `Français` 1, `Italiano` 4, `Japanese` 2, `Korean` 19, `Magyar` 6, `Nederlands` 2, `Norsk` 8, `Polski` 27,
`Português (Brasil)` 16, `Português (Portugal)` 2, `Română` 2, `Russian` 7, `Strewberrie` 2, `Suomi` 2, `Thai` 3, `Türkçe` 4, `Ukrainian` 1, `Čeština` 1. The lists come from the install's translation files ([translations](../data/translations.md) C1).
The screen shows them as the text of the `LOCALIZATION` group, the language's name as the role heading and its translators as the names, the languages in the order the table is walked (CR5a).
CR5a. **The order of the languages (measured: 28 of 28 positions in each of two stock runs; the mechanism read from the source).** The order is the order in which the operating system lists the sub-folders of the install's
`media/lua/shared/Translate`, with no sorting anywhere between the listing and the screen. For any set of folders: (1) take the folders in the order of the directory listing as the file system returns it (`readdir` on Linux,
unsorted); (2) for each folder that is a directory, find the language whose code equals the folder name ignoring letter case; skip the folder when there is none (a folder without a usable `language.json` is not a language,
[translations](../data/translations.md) L1) and when it is the default language (`EN`); (3) read the folder's `Credits_Translator.json`: the text of its `Translator` field cut at the line feeds is the list; skip the language when
the file is missing or the text is empty; (4) store the list under the language's display name (`language_name`, the table key); a second folder whose language has the same display name does **not** move the key: the key keeps the
place of its first store and holds the later list. The Lua table keeps its keys in the order they were first stored, and the screen's loop walks it with `pairs`, so the screen lists the entries in the order of the stores.
Only the install's own `Translate` folder is listed (mod folders are not), but the display name is that of the language the language list holds for the code (a mod's language with the same code as an install folder replaces the display
name). No rule of the key text takes part (not its hash, not its spelling): the same names in another folder order come out in that order.
CR5b. **Why it looks arbitrary, and what it is not.** The listing order of a directory belongs to the file system that holds the install: the same on every start from the same folder (the two stock runs agree), and different on
another file system or after the folders are copied or created in another order (a copy of the same 29 folder names made in the system's temporary folder lists them in another order: `check_credits_translator_order.py`, line `info`).
On the stock install of this machine the listing is CS, JP, AR, EN, FR, NL, CN, STREW, ES, PL, HU, NO, CA, RO, IT, ES_MX, TR, DA, CH, DE, UA, TH, FI, PT, KO, ID, ES_CL, RU, PTBR, which is the order of the stock's 28 headings (EN dropped); the list of languages
of L1 follows the same listing. It is not a hash of the display names and not the order of the codes: our list sorted by code (Español (Argentina), Català, Chinese (Traditional), Chinese (Simplified), Čeština, ...) differs from the stock's.
CR5c. **What the engine does, and what the Lua VM does not need to do.** Our Lua VM already walks every table in the order its keys were first stored ([table-keys](../lua-vm/table-keys.md) K7, the stock's own table walk), so
nothing is asked of `pairs`: the engine's `CreditsRole.getTranslatorCredits()` must **store the keys in the order of the unsorted directory listing** (CR5a) and the screen's `pairs` loop then gives the stock's order. It must not sort
the languages (by code, by name or any other key), and the sorted list of languages that the option screen may use must not be the source of this table. The order is then the stock's on the same install and file system; on another
machine both clients list the folders in that machine's order. Confirmation: measured (the two stock runs, 28 of 28) + source (the table keeps insertion order; the walk is the plain directory listing).
Checker: `python3 tests/oracle/ui/check_credits_translator_order.py` (self-tests of the rule on synthetic folders, then the rule on the install's folder against the headings of the stock runs).

CR6. **Opening.** Clicking CREDITS (the menu entry at (200, 607) in a 1280 by 720 window) makes the screen visible and starts the fade. The fade is a transparency that goes from 0.05 in steps of **0.01 a frame** to 1 (**95 frames**);
while it runs the text panel's content transparency equals it (0.06 at the first frame sampled). The scroll position is 0 during the fade and the text starts to move when the fade ends (the 241st frame sampled read -147, i.e. the text had moved for about 147 frames).
CR7. **The scroll.** After the fade the text scrolls **1 pixel a frame**, upward (the panel's vertical scroll value goes 0, -1, -2, ...). It is per frame, not per second: 1 pixel a frame at 30, 60 and 120 frames a second
(60 pixels a second at 60 frames a second). The scroll value is stored unclamped by the engine ([element-tree](element-tree.md) T6); the Lua clamps it.
CR8. **The end.** The scroll stops at **-(text height - 720)**, which is **-19,853**, and stays there; the text does not loop and nothing happens at the end (the screen stays, the buttons still work). From the end of the fade it takes
19,853 frames, 5 minutes 31 seconds at 60 frames a second (332.5 seconds from the click).
CR9. **Pause.** The pause button (100 by 25 at (1145, 690), anchored right and bottom, title "Pause") stops the scroll at once and its title becomes "Resume"; a second click resumes at the same position (-462 before and after a pause in the measured
run, unchanged over four samples a pause apart).
CR10. **Speed.** The speed button (25 by 25 at (1250, 690), anchored right and bottom) goes round three states, one click each: `>` (1 pixel a frame up the text, the state at the start), `>>` (5 pixels a frame up the text:
-500, -525, -550, -575 at samples 5 frames apart), `<` (1 pixel a frame back down the text: -664, -659, -654, -649) and then `>` again. The button's title shows the state the screen is in.
CR11. **What does nothing.** The mouse wheel (up or down), the keys space, P, Return, Left, Right and Tab, and a click outside the buttons change neither the scroll nor the speed nor the screen (each tested for 20 frames after
the input: the position went on at the current speed). The text panel and the screen consume mouse events and ask for no key events.
CR12. **Leaving.** Escape hides the screen (of the keys tried, the only one it reacts to); the fade goes to 0 and the main menu is back and visible.
The label "Press ESCAPE to quit." (120 by 18 at (1165, 669), anchored right and bottom) is drawn above the buttons.
CR13. **Sound.** The credits start and stop no sound event of their own; the menu music plays on, and the CREDITS click and its hover are the UI events `event:/UI/Click` and `event:/UI/Highlight`
([audio/ui](../audio/ui.md)). The clicks on the pause and speed buttons were not traced (open for the audio pass).
CR14. **Differences we accept.** A client whose frames are faster than 60 a second scrolls faster, because the scroll is per frame; the stock caps its frames at 60 in the menu, so the pacing of the window is what sets the visible
speed ([window-pacing](../render/window-pacing.md)). The frame count to the end is the same.
CR15. **Names in other scripts are drawn as question marks (English).** The translator entries are drawn in the names' font (the Medium font of the language selected: for English `UIFont.Medium`, whose highest glyph code is 8,527, [fonts-and-text](fonts-and-text.md) F10), so every character above that code is drawn as the glyph of `?` (one `?` per UTF-16 code unit) and **measures zero**; there is no fallback font. Measured on the stock at 1280 by 720, English, each entry scrolled so that its language heading is at y 40:
the Japanese entry shows `mathildachan` and below it `???????????` (11 marks for the 11 characters of `日本プレイヤーの皆さん`); the Simplified Chinese entry shows `(???????????????????)` (the parenthesis, 19 marks, the parenthesis) and the Traditional one `(???? ???????????????)` (19 marks and the space of the name); each name's measured width is the width of its Latin parts only (Japanese line: 0, Simplified Chinese line: 10 = the two parentheses, Traditional: 14 = the two parentheses and the space, in Medium), while the drawn line is wider (the line is centred by the measured width, and the marks then run to the right of the centre line; the offset is the same in the pictures of both clients). The Korean (19), Thai (3), Russian (7) and Ukrainian (1) lists hold Latin names only in this build, so they show no marks; the accented Latin letters of the Polish, Spanish, French, Turkish, Romanian, Czech names
are inside the range and are drawn as themselves (`Chęciński`, `Martín`, `Français`). The pictures of the stock and of ours are equal at every pixel above the antialiasing floor (largest colour difference 7 of 255) for the Japanese, both Chinese, Korean, Polish, Thai and Ukrainian entries, so ours draws what the stock draws. Harness: probe `D_credits_glyphs.lua`.
A fix that would draw these characters is a candidate with a switch, off in the stock-faithful profile (registry row Q333).

## Edge cases

- The `TOOLS` group has no roles and shows only its fixed notice text; the `LOCALIZATION` role has no names of its own and the translators fill it.
- A name with an accent or a quotation mark in it must reach the text whole (the lists hold such names); a wrapping loop that counts bytes where the unit is 128 or more cuts words and tags in two.
- English shows one translator entry (a space) for the current language and the 28 entries of the table for the screen.

## Randomness

None.

## Lua-visible API

`CreditsRoleGroup.getAll()`, `group:getTitle()`, `group:getLogo()`, `group:getRoles()`, `CreditsRole.getTranslatorCredits()`, `CreditsRole.getTranslatorCreditsList(language)`, `role:getTitle()`, `role:getNames()`,
`name:getName()`, `member:name()`, `member:ordinal()`, `tostring(member)`, and the enum constants as fields of `CreditsRole` and `CreditsRoleGroup` (CR3). Signatures and counts in
[core-and-misc-api](core-and-misc-api.md).

## Harness

`tools/parity/ui_credits` (`python3 tools/parity.py run ui_credits`): lists, translator call shapes, the screen when it opens, the scroll frame by frame aligned on the end of the fade, each control's effect on the scroll step,
the last positions at the end of the text, the way out. Probes `tests/oracle/ui/probes/D_credits_scroll.lua`, `D_credits_translators.lua`, `D_credits_paginate.lua`, `D_resize_after_creation.lua`, `A_tree_resize_marks.lua`.
Stock runs: `credits-20261111T203809Z-cc69e7` (the scroll, the controls, the lists), `credits_text-20261111T202943Z-7d382c` (the text), `credits_tr-20261111T210343Z-087258` (the translator calls),
`credits_rate-20261111T211335Z-c04c0f` (the rate at other frame rates).

Translator order (CR5a to CR5c): `python3 tests/oracle/ui/check_credits_translator_order.py` (rule self-tests; the rule against the install's folder and the headings read in `credits_glyphs-20261112T091139Z-55d93a` and `credits_glyphs-20261112T091738Z-30a6ac`: 28 of 28 positions in both).

Stock runs (CR15): `credits_glyphs-20261112T091139Z-55d93a` and `credits_glyphs-20261112T091738Z-30a6ac` (pictures `shots/tr_*.png` under `.local/ui/<run>/`; Japanese `tr_Japanese.png`, Chinese `tr_Chinese__Simplified_.png`, `tr_Chinese__Traditional_.png`). Ours: `.local/engine/credits_glyphs2/` (menu input script `script.jsonl` and `tr_*.png`; example `menu_input_probe`).

## Not measured

The translator order on a second machine or file system (CR5a is measured on one file system and read from the source for the rest: another file system lists the folders in another order, expected, not measured; ours then agrees only if it reads the folder unsorted); the sounds of the pause and speed buttons (CR13); whether the screen's text is rebuilt on each opening (CR12); the screen at another window size (the panel anchors to the window; layout numbers above are at 1280 by 720); the
screen in a language other than English (the group and role titles are translated, the names are not).
