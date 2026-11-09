# Translations as the interface uses them: language choice, text lookup in drawn text, glyph coverage, plurals

Ledger ids: ui.l10n.*
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/translations.md`

The text tables, their files, the merge order, `getText` and the formatting rules are already specified and measured (98,965 lookups in 7
languages, no differences) in [translations](../data/translations.md) (rules F1 to F5, L1 to L7, R1 to R6, K1 to K5, X1 to X5, M1 to M5, P1,
C1). This spec does not repeat them. It adds what the interface needs from the engine side of translation: how the language choice reaches the
fonts, what the text looks like when it reaches the draw calls, what happens to characters a font cannot show, what the engine does **not**
do (plurals, gender, right-to-left), and the probes that read the interface-facing facts in the stock client.

## Behaviour

Every visible word in the shipped interface comes from `getText(key, ...)` (or a named lookup) in the selected language, falling back to
English for missing or empty entries. The language also selects the font files (fonts-and-text F2, F4, F17). The text is a Java string (UTF-16)
that goes unchanged to the draw call; the draw call shows each code unit through the selected font.

## Inputs

The option `language` (`getCore():getOptionLanguageName()`), the language folders of `Translate`, active mods' translation files, the font option
`enableDyslexicFont`.

## Outputs

Strings; fonts; glyph pictures.

## Rules

L1. **Language to fonts.** Selecting the language `LANG` sets (a) the language stack for text tables ([translations](../data/translations.md) R1)
    and (b) the font lists read at the next font build: English first, then `media/fonts/<LANG>/fonts.txt` if present (fonts-and-text F4). The
    two are independent: `Translator.loadFiles()` changes the text but not the fonts; the fonts are rebuilt only with the restart of Lua that the
    options screen performs when the player applies a language or font-size change, and at start-up. A probe that switches the language with
    `setOptionLanguageName` and `Translator.loadFiles()` therefore sees the new text in the old fonts. Source: class E (source only);
    probe B_l10n_ui (reads `getFontHeight` before and after a text switch).
L2. **Drawn text is the stored text.** `getText` returns the formatted string (data translations X1 to X4: `<br>` and `<BR>` become line feeds,
    argument markers filled). Nothing else is applied before drawing: no capitalisation, no trimming. The two-character text backslash-`n` in some
    stored values stays as two characters; the Lua interface replaces them with line feeds before drawing where it needs to (that is Lua
    behaviour, not engine). Tags such as `<LINE>`, `<CENTRE>`, `<SIZE:medium>`, `<RGB:...>` in stored values are read by the Lua rich-text
    panel, **not by the engine**: given to a plain draw call they are drawn as literal characters. The engine's own tag system (square-bracket
    tags of the text object) is separate (fonts-and-text F22). Source: class E (source only); probe B_l10n_ui.
L3. **Glyph coverage for the stock text** (class A: computed from the install's text values and font files; crude extraction, not yet
    confirmed by an oracle). For the font used by each language at size level 1 for `Small`, the distinct characters of the language's text
    values that are not in the font: AR (Spanish, Argentina) 0 of 128, CA 3 of 133, CH 26 of 3,655, CN (`Chinese (Simplified)`) 874 of 3,509 (71,012 occurrences), CS 9 of 158, DA 0, DE 2 of
    129, EN 2 of 118, ES 2, ES_CL 0, ES_MX 2, FI 1, FR 2, HU 1, ID 1, IT 2, JP 2 of 2,328, KO 0 of 1,604, NL 3, NO 2, PL 0, PT 2, PTBR 3, RO 0, RU 0 of 176,
    STREW 2, TH 2, TR 2, UA 2 of 206 (108 occurrences). Two characters are missing in almost every language: the heart sign (U+2764) and
    the variation selector U+FE0F (they are in some radio and emoji strings). The Simplified Chinese (CN) text uses 874 distinct characters that
    the Traditional-Chinese font (Noto Sans TC) in the CN list does not contain; whether this is visible in the stock game depends on F10 (inside the
    font's code range a missing glyph is skipped, outside it shows `?`) and on whether CN is shipped as simplified text: **answered by the CN run** (see "Oracle confirmation, CN run": the characters are missing in the stock CN interface). Source: class A; probe B_font_missing_glyph measures the visible effect for a sample.
L4. **Characters without a glyph.** Fonts-and-text F10: skipped inside the font's code range, `?` beyond it; in either case the measured width
    ignores them (F7). There is no fallback to another font for a missing glyph: the engine never tries a second font for the same string.
    Source: class E (source only); probe B_font_missing_glyph.
L5. **No plural forms, no gender.** The text tables hold one string per key; the engine has no plural-category rule, no gender agreement, no
    ordinal rule, no number-grouping rule and no per-language number format in `getText`. Numbers are inserted as text with the Java conversion
    rules of data translations X2 (whole numbers without decimals; other numbers with their shortest decimal text, `E` notation outside
    10^-3 to 10^7). Plural or gender variants are separate keys chosen by Lua (for example keys ending in a count word) or are
    built by Lua code. The only per-language engine switch is the `azerty` flag of the language object (keyboard layout hints), see data
    translations L2. Source: class E (absence; source only); probe B_l10n_ui (formats numbers).
L6. **Right-to-left.** The engine has no right-to-left layout or shaping (fonts-and-text F18). The language folder `AR` is **Argentine Spanish** (its `language_name` is `Español (Argentina)`, measured with `Translator.getAvailableLanguage()`); the stock game ships no Arabic. Its 128 distinct characters
    are all inside the Latin font. A string in a right-to-left script would be drawn left to right in stored order. Source: class A, class E (source only).
L7. **Language list and names for the options screen.** `Translator.getAvailableLanguage()` returns the list of language objects; the screen
    shows each object's `text()` (the language's own name, e.g. `Français`) and picks by `name()` (data translations L1, L4). The default is `EN`.
    The change is stored in the option `language` and takes effect after the restart of Lua; `getCore():getOptionLanguageName()` returns the stored
    code (empty codes are replaced by the system language upper-cased on first read, data client-options C7). Source: class E and oracle (data
    translations).
L8. **Content translations.** `getCore():getContentTranslationsEnabled()` answers whether the content (items, recipes, map titles) is translated; the
    interface Lua reads it before choosing between the translated and the script-defined display name. Source: class E (source only);
    probe B_l10n_ui (reads the value).
L9. **Item and moveable names** are specified in data translations K3 and item-derived-properties N1 to N5; the item icon texture in textures X18.
    Source: see those specs.

## Quirks

None added here (see the quirks of data translations: Q049 to Q052).

## Ranges and edge cases

* A key with no text in the selected language and English is returned as the key text (data translations K2); its glyphs are in the Latin font.
* A language whose text includes characters beyond the Basic Multilingual Plane (emoji): two code units, each a missing code (F10, F18).
* Mixed-script strings are drawn with the single font of the label; no per-run font selection.

## Randomness

None.

## Lua-visible API

`getText(key, ...)`, `getTextOrNull(key, ...)`, `getItemText(name)`, `getRecipeDisplayName(name)`, `getItemNameFromFullType(fullType)`, `getTextMediaEN(key)`,
`getCore():getOptionLanguageName()`, `setOptionLanguageName(code)`, `getContentTranslationsEnabled()`, `Translator.getLanguage()`,
`Translator.getAvailableLanguage()`, `Translator.loadFiles()`, `Translator.getDefaultLanguage()`, `Translator.getAzertyMap()`, `Language:name()`, `text()`,
`isAzerty()`, `getTextManager():isUsingNonEnglishFonts()`, `getTextManager():MeasureStringX(font, text)`, `UIFont`.

## Harness

`ui_l10n` (none yet): `B_l10n_ui.lua` prints `getText` results for a fixed key list with arguments (numbers 5, 2.5, 1e10), the language object, the
option, `isUsingNonEnglishFonts`, the Small font line height; `B_font_missing_glyph.lua` for coverage. The text-table checks are the harness of data
translations (`data_translations`, none yet).

## Examined / not examined

Examined: the language and font hand-over, the stock text/font coverage (class A computation), the absence of plural and bidi code. Not examined:
the options screen's language restart sequence in Lua, mod-provided languages beyond data translations L3, the translator credits screen,
input method editor support for entering non-Latin text (text box input is not specified here), the debug file that lists missing texts, how a
mod's `Translate` files interact with fonts (they do not add fonts).

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77` (probe B_l10n_ui, EN), checker `tests/oracle/ui/check_B.py`.

Confirmed: L7 (29 languages from `Translator.getAvailableLanguage()` with `text()` values such as `English`, `Čeština`, `Japanese`, `Español (Argentina)` for AR, `Chinese (Simplified)` for CN, `Chinese (Traditional)` for CH, `Ukrainian` for UA,
`Português (Portugal)` for PT; EN first); L2 in part (a stored value with the two characters backslash and `n` is returned with both characters; `getText("IGUI_GamePaused")` is `- Game Paused -`, 84 pixels wide in Small); L8 (`getContentTranslationsEnabled()` is true);
L1 in part (`getOptionLanguageName()` is `EN`, `isUsingNonEnglishFonts()` false, `Small` line height 16).

Corrected by the run: L6 (AR is not Arabic). The glyph-coverage list L3 therefore counts Argentine Spanish for AR.

Not observed (source only): L1 (language switch and font rebuild: the run never changed language), L3 (coverage is a class A computation; the CN question stays open), L4 (confirmed for EN fonts by fonts-and-text F10 only), L5 (number formatting: the key used by the first
probe version does not exist, so `getText` returned nothing; the probe was rewritten with `IGUI_skills_Multiplier`, `UI_servers_serverNb` and `IGUI_Sleep_NHours`), L9.

## Oracle confirmation, second run

Run `s4-probes-20261108T044532Z-b38ed1` (probe B_l10n_ui with existing keys). L5 confirmed: `getText("IGUI_skills_Multiplier", n)` returns `Multiplier: ` followed by the number as text by the data rules X2: 5, 2.5, 10000000000, 100000.5, 1.0E-4 for 0.0001, 1.23456785E7 for 12345678.5, 0 for -0, and a text argument unchanged; a two-argument key `UI_servers_serverNb` gives `Servers: 5 / 7`; a missing argument (none, or one of two) gives the stored form `Servers: %1$s / %2$s` unformatted (data translations X4 (a)); `getTextOrNull("IGUI_Sleep_NHours", n)` formats the same way.

## Oracle confirmation, CN run (round 3)

Run `s4-langCN-20261108T045324Z-b23c00` (option `language` CN), checker `tests/oracle/ui/check_B.py`.

Confirmed: L1 (the option selects the language CN and the Chinese font list at start-up: `getOptionLanguageName()` CN, `Translator.getLanguage():text()` `Chinese (Simplified)`, `isUsingNonEnglishFonts()` true, Small line height 16 from the CN font file); L2 (texts such as `退出游戏` come back as plain strings: the engine draws them as measured); L5 (numbers are inserted as text in CN as in EN: `倍数: x 5`, `x 2.5`, `x 1.23456785E7`; a missing argument leaves `服务器: %1$s / %2$s`); **L3 answered** (see fonts-and-text: the oracle measures the characters 戏, 暂, 载, 负 of stock CN texts as zero width, because the CN font file has no glyph for them).

Not observed: L1's switching at run time (the run starts in CN), L4 beyond what fonts-and-text F10 shows, L9.

## Final counts (after series 6)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 8 rows, 3 verified by the oracle (`tests/oracle/ui/check_B.py`), 2 partly observed, 3 still source only. The rules that stay source only are those listed as "Not observed" in the Oracle confirmation sections above; the reason for each is a missing fixture (no world frame, one player, no save, no resize inside a run), a probe that has to be rerun, or a quantity that Lua cannot read or a picture cannot show.
