# Fonts and text: the font set, measuring, drawing rules, wrapping, rich text objects, the text entry box

Ledger ids: ui.font.*, ui.text.*
Tier: exact (font files, line heights, widths, glyph placement, wrapping)
Oracle status: run `s1-probes-20261108T041734Z-fdcc77` (checker `tests/oracle/ui/check_B.py`) reproduced F1, F3 (size level 1), F7 to F10, F15, F16 (one height), F19, F20, F22 to F25 and the text-box layout (shots); rules not listed under "Oracle confirmation" are still source only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/fonts-and-text.md`
Related: [drawing](drawing.md) D25 to D29 (where text is placed), [translations](translations.md) (which text), [scaling](scaling.md)
(the font size option).

## Behaviour

Text in the interface is drawn glyph by glyph from bitmap fonts: a font is a description file (`.fnt`, the text form of the
public AngelCode "BMFont" format) and one or more page images with the glyphs. Lua names a font by a value of the enumeration
`UIFont` (`UIFont.Small`, `UIFont.Medium`, ...). Which file stands behind each name depends on the language and on the font size
option; the files are loaded when the game starts and again when Lua is restarted (language or font-size change). Measuring a
string (`getTextManager():MeasureStringX(font, text)`) and drawing it use the same font data and, with one exception (F10), the same
rules, so layout code that measures first lays out the drawn glyphs exactly.

## Inputs

The font name; the string; the language (option `language`); the font size option `fontSize` (1 to 6) and the screen height (for the
automatic size); the option `enableDyslexicFont`; the font files of the install and of active mods (mods cannot add fonts).

## Outputs

Numbers (widths, heights) and quads (drawing D25 to D29).

## Rules

### The set of fonts

F1. **`UIFont` values.** The enumeration has 34 values: `Small`, `Medium`, `Large`, `Massive`, `MainMenu1`, `MainMenu2`, `Cred1`, `Cred2`,
    `NewSmall`, `NewMedium`, `NewLarge`, `Code`, `CodeSmall`, `CodeMedium`, `CodeLarge`, `MediumNew`, `AutoNormSmall`,
    `AutoNormMedium`, `AutoNormLarge`, `Dialogue`, `Intro`, `Handwritten`, `DebugConsole`, `Title`, `SdfRegular`, `SdfBold`,
    `SdfItalic`, `SdfBoldItalic`, `SdfOldRegular`, `SdfOldBold`, `SdfOldItalic`, `SdfOldBoldItalic`, `SdfRobertoSans`, `SdfCaveat`.
    `UIFont.FromString(name)` returns the value or nil (exact case). Fonts exist for 30 of them: the 29 listed in the English font
    list (F4), plus `DebugConsole` which is the `Small` font; `MediumNew` and the three `AutoNorm*` names have no font and
    **resolve to the default font, `Small`**, wherever a font is looked up (measuring and drawing). A nil font argument also means
    `Small`. The list order given by `getTextManager():getAllFonts(list)` is the names sorted case-insensitively. Source: class A
    (the English font list) and class E (source only); probe B_font_metrics.
F2. **Which file.** For each `UIFont` listed in the language's font list the description file name `F` and the optional image name are
    looked for in this order, taking the first file that exists in the game's or an active mod's `media` files (matched
    case-insensitively): `media/fonts/<LANG>/<size folder>/F`, `media/fonts/<LANG>/F`, then for a language other than `EN`
    `media/fonts/EN/<size folder>/F` and `media/fonts/EN/F`, then `media/fonts/F`, then `media/F`. The size folder is none for font
    size 1, `1x` for 2, `2x` for 3, `3x` for 4, `4x` for 5 (F16). `LANG` is the language's folder code (`EN`, `FR`, `CN`, ...). The
    page image comes from the `img` entry when present, found by the same search; when absent, from the page lines of the `.fnt`
    file, relative to the `.fnt` file's folder. Source: class E (source only for the order); class A (which folders exist).
F3. **Line heights of the English fonts** (class A: computed from the files by rule F8; 1 to 5 are the font size values after F16).
    The "line height" is what `getTextManager():getFontHeight(font)` returns:

    | Font | 1 | 2 | 3 | 4 | 5 | file |
    |---|---|---|---|---|---|---|
    | Small, NewSmall, DebugConsole | 16 | 19 | 26 | 33 | 38 | zomboidSmall |
    | Medium, NewMedium | 23 | 29 | 33 | 40 | 45 | zomboidMedium |
    | Large, NewLarge | 26 | 33 | 40 | 45 | 50 | zomboidLarge |
    | Massive | 45 | 45 | 45 | 45 | 45 | zombiefont5 (in `media`) |
    | MainMenu1 | 45 (all) | | | | | mainfont (in `media`) |
    | MainMenu2 | 23 (all) | | | | | mainfont2 (in `media`) |
    | Cred1 | 24 (all) | | | | | zombiefontcredits1 |
    | Cred2, Title | 32 (all) | | | | | zombiefontcredits2 |
    | Code | 16 (all) | | | | | zomboidCode |
    | CodeSmall | 15 | 18 | 24 | 30 | 35 | codeSmall |
    | CodeMedium | 21 | 27 | 30 | 37 | 41 | codeMedium |
    | CodeLarge | 24 | 30 | 37 | 41 | 46 | codeLarge |
    | Dialogue | 20 (all) | | | | | zomboidDialogue |
    | Intro | 37 (all) | | | | | zomboidIntro |
    | Handwritten | 40 (all) | | | | | handwritten |
    | SdfRegular, SdfBold, SdfItalic, SdfBoldItalic | 48 (all) | | | | | sdf* |
    | SdfOldRegular | 38; SdfOldBold, SdfOldItalic, SdfOldBoldItalic 39 | | | | | SdfOld* |
    | SdfRobertoSans | 76 (all) | | | | | sdfRobertoSans |
    | SdfCaveat | 45 (all) | | | | | sdfCaveat |

    The description files' own header line height equals these for the Small, Medium and Large families, and differs for others
    (CodeSmall 16 against 15; SdfRegular 45 against 48; Massive 47 against 45, MainMenu1 48 against 45). Only the rule F8 value
    counts. Other languages: F17. Source: class A and rule F8; probe B_font_metrics reads `getFontHeight` for every font at the
    run's size.
F4. **Font lists.** `media/fonts/EN/fonts.txt` is a script-format file (`VERSION = 1,` then blocks `font <UIFont name> { fnt = <file>,
    img = <file>, type = sdf, }`; `img` and `type` are optional; `type = sdf` marks a signed-distance-field font; an unknown block
    kind or a missing/other version is an error; a block with no `fnt` is skipped with a warning). The English list is always
    read first; for a language other than English `media/fonts/<LANG>/fonts.txt` is read after it and **replaces only the fonts it
    lists** (stock: CN and CH 16 blocks, JP 16, KO 16, PL 16, RU 16, TH 16; the languages AR, CA, CS, DA, DE, ES, ES_CL, ES_MX, FI,
    FR, HU, ID, IT, NL, NO, PT, PTBR, RO, STREW, TR, UA have no list and use the English fonts). With the option
    `enableDyslexicFont` on **and** a file `media/fonts/<LANG>/fontsDyslexic.txt` present (stock: only for `EN`), that file is read
    instead of both lists above (it lists the same fonts but the Small, Medium, Large, NewSmall, NewMedium and NewLarge entries
    point to the `...Dyslexic` files). If the dyslexic file is missing or empty the ordinary lists are used. Source: class A
    (the lists), class E (source only for the rules); probe B_font_metrics (cannot read files; compares line heights instead).
F5. **Shared fonts.** Two names whose resolved file and image are the same use one font object (`Small` and `NewSmall`). Fonts load
    their pages through the texture cache ([textures](textures.md) X1), so a font page image in a mod folder cannot be substituted.
    Source: class E (source only).
F6. **Reloading.** The fonts are rebuilt whenever Lua is restarted (changing language or font size in the options screen restarts
    it, as does leaving a game) and at start-up; the engine does not rebuild them at other times. After a rebuild, `getFontHeight`
    and widths follow the new files. Source: class E (source only); probe B_font_metrics (initial state only).

### Measuring

F7. **Width** `getTextManager():MeasureStringX(font, text)`: 0 for nil text. The text is taken one UTF-16 code unit at a time. A line feed
    (code 10) sets the running line width back to 0 (the widest width so far is kept). Any other code that has a glyph in the
    font adds the glyph's x-advance to the running width, preceded by the kerning amount of the pair (previous glyph that had a
    glyph, this glyph) when there was a previous glyph; the kerning pairs exist only for the families that carry them (Dialogue,
    Handwritten, the CJK fonts; none in Small, Medium and Large). **Exception: when the code is the very last code unit of the
    string, the glyph's drawn width is added instead of its advance.** A code with no glyph in the font, and a code beyond the highest
    glyph code of the font, add nothing (F10 for drawing). The result is the largest running width reached. The "previous glyph"
    used for kerning is not reset by a line feed. An empty string gives 0. On a dedicated server (no window) every width is 0.
    Source: class E (source only); probe B_font_metrics, B_font_missing_glyph.
F8. **Height / line height.** The font's line height is the largest value of `glyph drawn height + glyph y-offset` over all glyphs of
    the font except the space (code 32) (the description file's header "line height" is **not** used). `getFontHeight(font)` and
    `MeasureStringY` for a text without line feeds is this number; each line feed adds one line height: `MeasureStringY(font, text)`
    is `(number of line feeds + 1) * line height` for any text, including the empty string (one line); nil font or nil text: 0. The
    variants: `MeasureStringYReal(font, text)` is `max over drawn glyphs of (height + y-offset)` minus `min over drawn glyphs of
    y-offset`, over the glyphs of the whole text except spaces (line feeds restart the maximum, not the minimum), 0-ish for an
    empty text (it returns a large negative number, 0 minus 1000000, for a text with no drawable glyph); `MeasureStringYOffset(font,
    text)` is the minimum y-offset over those glyphs (1,000,000 for a text with none); `CentreStringYOffset(font, text)` is
    `YOffset - (Y - YReal) / 2` with the three values above (integer arithmetic). Source: class E (source only); probe
    B_font_metrics.
F9. **Fixed heights** `getTextManager():MeasureFont(font)`: `Small` 10, `Dialogue` 20, `Medium` 20, `Large` 24, `Massive` 30, `MainMenu1` 30,
    `MainMenu2` 30; every other font returns its line height (F8). These fixed numbers do **not** follow the font size option. Source:
    class E (source only); probe B_font_metrics.

### Drawing glyphs

F10. **Which glyph is drawn.** In drawing, a line feed starts a new line (x back to the text's left end, y down by one line height).
     A character code beyond the highest glyph code of the font is drawn as the glyph of `?` (code 63) (in measuring it counts as
     nothing, F7: so the drawn text is wider than measured). A code inside the range with no glyph (stock Small, Medium and Large:
     codes 9 (tab), 10, 127 to 159 and others) draws nothing and advances nothing; the tab character has no glyph in the stock
     fonts, so it is invisible and has no width. Code 13 (carriage return) has a glyph with an advance: 3 pixels in Small, 4 in
     Medium and Large (measured as the width of `a\rb` minus `a\tb`). The highest glyph codes (class A): the English Small, Medium, Large and the Cyrillic, Polish and
     dyslexic fonts reach 8,527 (the Latin, Greek, Cyrillic blocks and punctuation); Dialogue 956; Handwritten 8,482; Code fonts and
     MainMenu 255; Massive 173; the Japanese list 65,518; Chinese, Korean and Thai: see F17. A string with characters outside
     the font therefore shows `?` for those and measures them as zero width. Source: class A (the maximum codes), class E (source
     only for the rules); probe B_font_missing_glyph (measure and shot). **Confirmation level: measured**, in the stock's own English
     credits screen as well: the Japanese translator's line (11 characters of kana and kanji, all above 8,527) is drawn as 11 `?` and measures 0; the Simplified and
     Traditional Chinese lines draw 19 `?` each between their parentheses; no fallback font is chosen for the text ([credits](credits.md) CR15; stock run
     `credits_glyphs-20261112T091139Z-55d93a`, pictures `.local/ui/credits_glyphs-20261112T091139Z-55d93a/shots/tr_Japanese.png`, `tr_Chinese__Simplified_.png`,
     `tr_Chinese__Traditional_.png`; ours equal to the pictures within 7 of 255 per pixel). A fix that draws such text with a font of the install that has the glyphs is
     the candidate Q333 (drawing only: the measured width stays 0).
F11. **Placement.** The drawing origin `(x, y)` is cut to whole pixels (toward zero). A glyph is placed at origin + pen position +
     the glyph's x-offset and y-offset, as whole pixels; the pen starts at the left end (0) of the line, advances by the glyph's
     x-advance after each glyph and by the kerning of the pair (previous glyph, this glyph) before it; there is no extra letter
     spacing. The glyph quad is the glyph's rectangle (width by height) from the page image at 1:1. The glyphs of one string are
     separate quads in order; a later glyph overlaps an earlier one where their rectangles overlap. Source: class E (source only);
     probe B_text_draw.
F12. **Scaled text** (`DrawText(font, text, x, y, zoom, ...)` with zoom above 0): the origin is not cut; each glyph is placed at
     origin + pen position + offsets times the zoom (floats), at the glyph size times the zoom; advance and kerning are multiplied
     by the zoom. With zoom 0 or below the unscaled rule F11 applies. The scaled picture is the page image resampled
     (linear). Source: class E (source only); probe B_text_draw.
F13. **Colour.** One colour (r, g, b, a) for the whole string, multiplied with the glyph image (which is white with alpha). There is no
     per-character colour, no shadow, no outline and no underline in the font code. Source: class E (source only).
F14. **Cache.** The engine caches the measured width, height and offset per string when the font has caching on (it is off in
     the stock configuration); no visible effect. Source: class E (source only).

### Wrapping

F15. **`getTextManager():WrapText(font, text, maxWidth [, maxLines, suffix])`** returns the text with line feeds inserted:
     1. The text is split at line breaks (a line feed, optionally preceded by a carriage return). **Trailing empty lines are dropped**
        (so `"a\n\n"` gives one line), an empty string gives one empty line.
     2. A line whose width (F7) is at most `maxWidth` is kept.
     3. Otherwise it is split at single space characters (consecutive spaces give empty words) and filled greedily: a word is
        added to the current line when the line's length so far plus the word's width is at most `maxWidth`; after adding a word the
        line length grows by the word's width plus the width of a space. When the word does not fit and the current line is not
        empty, the line is closed and the word starts the next one.
     4. When the word does not fit and the current line is **empty** (the word is wider than the whole width), the word is cut into
        pieces of `floor(maxWidth / word width * number of characters) - 1` characters (at least 5), each piece except the last gets a `-`
        appended and becomes a line; the last piece starts the next line and following words continue after it.
     5. The lines are joined with line feeds.
     6. With `maxLines` above 0 and more lines produced: only the first `maxLines` lines are kept; the suffix is appended to the last kept
        line if the space left (`maxWidth` minus its width) is at least the suffix width, otherwise the last characters of that line
        (as many as the suffix has) are replaced by the suffix.
     The wrapper measures with the same F7 rule (so the last glyph's drawn width counts). Source: class E (source only); probe
     B_wrap_text.
F16. **Font size option.** `getCore():getOptionFontSize()` is an integer 1 to 6 (default 6). 1 to 5 are the five size levels F2 uses
     directly. 6 means **automatic** and `getCore():getOptionFontSizeReal()` turns it into a level from the screen height `H`:
     let `n = floor((H - 1080) / 132) + 1` clamped to 0..10; level 1 for `n = 0` (H below 1080), 2 for `n = 1` (1080 up to 1211),
     3 for `n` 2 or 3 (1212 up to 1475), 4 for `n` 4 to 6 (1476 up to 1871), 5 for `n` 7 to 10 (1872 and above). For options 1 to 5
     the real value is the option. The level is read when the fonts are built (F6) and by many Lua layouts; resizing the window does
     not rebuild the fonts. There is no other UI scale option. Source: class E (source only for the thresholds); probe B_font_metrics
     (reads option and real values at the run's resolution).
F17. **Other languages.** The Chinese (CN, CH), Japanese (JP), Korean (KO), Thai (TH), Russian (RU) and Polish (PL) language folders
     list their own fonts (F4). Glyph counts and line heights (class A) per size level for the Small/Medium/Large families:
     Chinese 15,862 glyphs (description file header heights: Small 16 19 26 33 38, Medium 23 29 33 40 45, Large 26 33 40 45 50 in the level
     order; the F8 values are not tabulated); Japanese 13,582 glyphs; Korean
     11,821; Thai 403 (its levels 3 and 4 are different files from the English ones); Cyrillic 688; Polish 1,136 (the English
     Latin set with its own Dialogue and Handwritten). The languages without a font list use the Latin set of 1,136 glyphs, so
     Arabic text in `AR` shows `?` for every code above the font's range (8,527) and nothing for codes in range without a glyph.
     `getTextManager():isUsingNonEnglishFonts()` is true when the selected language is not English and has a `fonts.txt`
     (CN, CH, JP, KO, PL, RU, TH). Source: class A (glyph counts, heights), class E (source only); probe B_font_metrics.
F18. **No shaping, no right-to-left.** Glyphs are placed in the order of the string's UTF-16 code units, left to right, one glyph per
     code unit, with no ligature, combining-mark, joining or bidirectional handling. Arabic or Hebrew text in a language file is drawn
     left to right in its stored order with isolated forms or `?`; characters outside the basic plane are two code units and each
     is a missing code (F10). Source: class E (absence of any such routine; source only); probe B_font_missing_glyph.
F19. **SDF fonts.** The ten `Sdf*` fonts are distance-field fonts that look right only with the engine's distance-field shader. Drawing
     them with the plain text methods of drawing D25 gives the raw distance field (soft, wrong-looking glyphs). The shader is used
     only by the newer retained 2D interface (not examined) and by the world map. `getTextManager():isSdf(font)` is true for them.
     Source: class E (source only); probe B_font_metrics (flag only).
F20. **The 14 "normal" fonts.** `getTextManager():getNormalFromFontSize(points)` for points 11 to 24 returns the font object built
     from `media/fonts/zomboidNormal<points>.fnt` (the Corbel set; line heights 14, 15, 16, 18, 19, 20, 21, 22, 23, 25, 26, 27, 28, 30 from
     the headers). They are not `UIFont` values. Source: class A (headers), class E (source only); probe B_font_metrics.
F21. **Per-use fonts in Lua.** The options `contextMenuFont`, `inventoryFont`, `tooltipFont`, `codeFontSize` (values `Small`, `Medium`,
     `Large`) and `chatFontSize` are read by Lua to choose a `UIFont`; the engine only stores them
     ([client-options](../data/client-options.md) C3).

### Rich text object

F22. **`TextDrawObject`** (created in Lua with `TextDrawObject.new(r, g, b, allowBBcode, allowImages, allowChatIcons, allowColors,
     allowFonts, equalizeLineHeights)`): holds a parsed string with a default colour (r, g, b in 0 to 255), a default font (`Dialogue`
     until changed), a default horizontal alignment (centre), an optional per-line character limit and optional outline.
     `ReadString(text [, maxCharsPerLine])` parses. Square-bracket tags (only when BBcode is allowed), matched case-insensitively
     on the three letters before `=`: `[col=r,g,b]` (three whole numbers 0 to 255, three characters at most each; colour of
     the following text up to `[/]`), `[fnt=<name>]` (one of the allowed font names, default `Small`, `Dialogue`, `Medium`, `Code`, `Large`,
     `Massive`), `[img=<name>[,r,g,b]]` (an image, F25), `[cdt=<number>]` (a countdown in minutes, stored times 60), and `[br/]` (line
     break, if line breaks are allowed). A tag closes with `[/]`. Only one `col`/`fnt` tag can be open at a time (a second opener inside
     the first is taken as text). Text that does not form a valid tag is kept as text. Words are split at whitespace; with a
     per-line limit a word that would pass the limit goes to a new line and a word longer than the limit is cut into pieces of the
     limit. Source: class E (source only); probe B_textdraw_object.
F23. **Size.** Width = the widest line, where a line is the sum of its parts (each part's width by F7 in its font, or the image width);
     height = the sum of the line heights (each line's height is the tallest of its parts; with "equalize line heights" every line has the
     tallest line's height). An image in a text part counts 0.75 of its own width and height (cut) unless it is a chat icon
     (full size). Source: class E (source only); probe B_textdraw_object.
F24. **Drawing** (`Draw(x, y)`, `AddBatchedDraw`, `DrawRaw`): the object is aligned by its horizontal mode against `x` (centre: left end
     is `x - width / 2`, right: `x - width`; each line is aligned separately by its own width); the object is not drawn if it is
     more than 20 pixels outside the screen on any side. Each part is drawn at its line's left end plus the widths of earlier parts, its
     vertical position is `line height / 2 - part height / 2` (integer) below the line top. With outlines on, each text part is first
     drawn four times in the outline colour at offsets `(-1, -1)`, `(+1, +1)`, `(-1, +1)`, `(+1, -1)` and then in its colour. A coloured
     part uses its tag colour with the draw's alpha; otherwise the draw's colour. An optional backdrop (alpha 0.4 black) can
     be drawn behind. `AddBatchedDraw` queues the draw for the floating-text stage of the current player (render-stage G3); `Draw` draws at
     once in the current frame. Source: class E (source only); probe B_textdraw_object.
F25. **Image tags.** In `[img=name]` the image is resolved as follows: if chat icons are allowed and the name (with `music` replaced by
     `Icon_music_notes`) is in the valid image list (default `Icon_music_notes`, `media/ui/CarKey.png`, `media/ui/ArrowUp.png`,
     `media/ui/ArrowDown.png`), that texture; else if images are allowed, the texture `Item_<name>`, then `media/ui/Container_<name>`;
     else if any image is allowed, the name itself. An optional colour (three numbers) tints the image. Not found: the part is
     empty. Source: class E (source only).

### Text entry box (`UITextBox2`)

F26. **Layout.** A text box has a font, a width and a height (grown at each update so that it is at least one line height plus twice the
     inset), an inset of 5 pixels with a frame (the nine-slice of drawing D35) and 2 without, and shows `floor((height - 2 * inset) /
     line height)` lines (one more if a part of a line fits). A single-line box draws its one line scrolled horizontally to keep the
     cursor visible (the scroll is zero while the whole text fits). A multi-line box breaks the text at line feeds and wraps long
     lines at spaces when line wrapping is on (default; `setWrapLines`): a line is broken before the word that would make the measured width reach
     `box width - 2 * inset - 17` (the 17 reserves the scroll bar). A masked box (password) draws one `*` per character. Source:
     class E (source only); probe B_textbox.
F27. **Drawing.** Frame first (its alpha is `getFrameAlpha`), then, inside a clip rectangle inset from the box (drawing D30; clamped to the
     parent chain), for each visible line: an optional highlight rectangle for lines set with the highlight call (colours: 1
     blue-ish `0,0,255` alpha 33/255, 2 `127,0,255` alpha 33, 3 red `255,0,0` alpha 33, 4 green `0,255,33`), the line's text in the
     box's text colour with alpha 1 at the cut position `(box x - horizontal scroll + inset, box y + inset + line index * line
     height)`. The placeholder text is drawn in grey 0.5 at alpha 1 when the box is empty and not focused. A clear button (a small
     close icon on the right with side `line height - 4`, alpha 0.5 and 1 under the mouse, fading) can be enabled. Source: class E
     (source only); probe B_textbox.
F28. **Cursor and selection.** While the box has input focus a vertical bar 1 pixel wide and one line high in colour `170,170,220` alpha
     `240/255` is drawn at the pen position of the cursor index, blinking: on for 12 and off for 8 time units where a unit is
     one thirtieth of a second of real time; the blink restarts when the text changes. A selection is a rectangle per line, colour
     `100,100,220` alpha `160/255`, from the pen position of the selection start to the end (inclusive of the last character's
     advance, using advances for the last glyph rather than drawn width). The frame colour while editing is `50,50,127` alpha
     212/255, else `50,50,50` alpha 212/255. Source: class E (source only for all colours); probe B_textbox (shots).
F29. **Input limits.** `setMaxTextLength(n)` cuts the stored text to `n` characters at the next update (-1: unlimited; box default
     2000 for typed input); `setForceUpperCase(true)` upper-cases the stored text at the next update; `setOnlyNumbers`, `setOnlyText`
     restrict typed characters; `setMaxLines` restricts line count for multi-line entry. Key handling is in the input spec, not here.
     Source: class E (source only).

## Quirks

Q-measure-vs-draw (a character beyond the font's last code draws as `?` and measures as zero, F10); Q-lastglyph (the last glyph of a string
counts its drawn width instead of its advance, F7); Q-linefeedkern (kerning carries across a line feed, F7); Q-fixedheights (`MeasureFont`
ignores the size option, F9); Q-header (the line height is not the header's, F8). Registry rows at merge.

## Ranges and edge cases

* Very long strings: the width is a 32-bit integer; the number of glyphs is unbounded. The skip rule of drawing D25 applies per call
  to the first line's top only, not per line.
* Characters 0 to 31 other than 10 and 13: no glyph in the stock fonts (invisible, zero width).
* `MeasureStringX(font, "")` is 0; `MeasureStringY(font, "")` is the line height.
* Numbers of the font files are for the pinned build; a mod cannot change them except by providing a file with the same
  relative path under `media/fonts` (F2 matches mod files first).

## Randomness

None (a `TextDrawObject` "scramble" mode that replaces words by dots at random is for radio text and is not specified).

## Lua-visible API

`getTextManager()` returning `TextManager` with `MeasureStringX(font, text)`, `MeasureStringY(font, text)`, `MeasureStringYReal`,
`MeasureStringYOffset`, `CentreStringYOffset`, `MeasureFont(font)`, `getFontHeight(font)`, `getFontFromEnum(font)`, `getNormalFromFontSize(points)`,
`WrapText(font, text, maxWidth [, maxLines, suffix])`, `getAllFonts(list)`, `isSdf(font)`, `isUsingNonEnglishFonts()`, `isAnyFontLoading()`,
`DrawString`, `DrawStringCentre`, `DrawStringRight`, `DrawStringUntrimmed`, `DrawStringCentreDefered`, `GetDrawTextObject`; `UIFont.<name>` and
`UIFont.FromString(name)`; the font object `AngelCodeFont` with `getHeight(text)`, `getLineHeight()`, `getWidth(text)`, `isSdf()`;
`getCore():getOptionFontSize()`, `getOptionFontSizeReal()`, `setOptionFontSize(n)`, `getOptionEnableDyslexicFont()`, `getOptionContextMenuFont()`,
`getOptionInventoryFont()`, `getOptionTooltipFont()`, `getOptionCodeFontSize()`, `getOptionChatFontSize()`; `TextDrawObject` (`new`, `ReadString`, `Draw`,
`AddBatchedDraw`, `getWidth`, `getHeight`, `setDefaultFont`, `setDefaultColors`, `setHorizontalAlign`, `setOutlineColors`, `setMaxCharsPerLine`, `setSettings`,
`setEnabled`, `setCustomTag`, `Clear`, `getOriginal`, `getUnformatted`); `UITextBox2` (`SetText`, `getText`, `getInternalText`, `setMasked`, `setMultipleLine`,
`setMaxTextLength`, `setForceUpperCase`, `setOnlyNumbers`, `setPlaceholderText`, `setEditable`, `focus`, `unfocus`, `setTextRGBA`, `setClearButton`,
`setWrapLines`, `setCentreVertically`, `getCursorPos`, `setCursorPos`, `selectAll`).

## Harness

`ui_text` (none yet): the probes `B_font_metrics.lua` (line heights, fixed heights, widths of a list of strings in every font at the run's
size, option values), `B_font_missing_glyph.lua`, `B_wrap_text.lua`, `B_text_draw.lua` (shot: glyph placement, centre, right, multi-line), `B_textdraw_object.lua`,
`B_textbox.lua` (shot). The harness runs the same strings through the engine and compares integers exactly and pictures pixel for pixel.

## Examined / not examined

Examined: the text manager (fonts, measuring, wrapping, fixed heights), the bitmap font reader and drawer, the font list reader, the
font-size option, the rich text object, the text entry box layout and drawing. Not examined: the retained 2D interface (`AtomUI*`) and
its SDF text shader; key handling, clipboard and selection by mouse in the text box; the radio/subtitle text; chat rendering beyond the text
object; the Lua rich text panel (a Lua widget, not engine); text caching; fonts of the world map; the dyslexic font set beyond the files
named; line heights of languages other than English for every font (only the families in F17 were tabulated); right-to-left behaviour
beyond the absence of any routine; justified text.

## Oracle confirmation

Run `s1-probes-20261108T041734Z-fdcc77` (EN, 1280 by 720, font size option 6 giving level 1), checker `tests/oracle/ui/check_B.py`.

Confirmed: F1 (34 `UIFont` values; `getAllFonts` gives the 34 names sorted case-insensitively; `NewSmall`, `MediumNew`, `AutoNormSmall` are the `Small` font object; a nil font measures as `Small` (27 for "Hello"); nil text 0);
F3 at level 1 for all 34 fonts: 16 Small, 23 Medium, 26 Large, 45 Massive and MainMenu1, 23 MainMenu2, 24 Cred1, 32 Cred2 and Title, 16 Code, 15 CodeSmall, 21 CodeMedium, 24 CodeLarge, 20 Dialogue,
37 Intro, 40 Handwritten, 48 SdfRegular/SdfBold/SdfItalic/SdfBoldItalic, 38 SdfOldRegular, 39 the other three SdfOld, 76 SdfRobertoSans, 45 SdfCaveat (the header line height is not used: CodeSmall 15 against 16, SdfRegular 48
against 45); F7 and F8 (680 (font, string) pairs, 34 fonts, 20 strings: width, `MeasureStringY`, `MeasureStringYReal`, `MeasureStringYOffset` and `CentreStringYOffset` including the sentinel values -1000000 and 1000000
and results such as 499992 for the empty string, all equal to a model written from rules F7 and F8 over the install's font files; 0 differences); F9 (fixed heights 10, 20, 20, 24, 30, 30, 30; other fonts equal their line height);
F10 (126 strings in 7 fonts measured as predicted; in the picture a character above the font's last code (U+4E2D, U+2764, the two halves of U+1F600) is drawn as `?` (7 pixels wider than measured; 12 for the pair), a code inside the range
without glyph (U+20AC, U+0627) draws nothing, tab and DEL draw nothing; a string `A` + U+4E2D + `B` shows `A?B` and measures 14); F12 (zoomed text shows 175 grey levels: resampled);
F11 (origin cut: x = 10.7 starts at column 9 = 10 plus glyph offset -1; x = -0.6 starts at 0); F15 (13 `WrapText` cases and 9 `maxLines`/suffix cases equal the model, including pieces with `-`, trailing empty lines dropped, CRLF);
F16 (height 720 gives level 1: `getOptionFontSizeReal` is 1; the other thresholds were not observed); F19 (`isSdf` true for exactly the ten Sdf fonts); F20 (14 normal fonts: heights 14, 15, 16, 18, 19, 20, 21, 22, 23, 25, 26, 27, 28, 30);
F22 to F25 (32 text objects: valid `[col=...]` tags removed from the text, colour 300 and `[fnt=Bogus]` kept as text, tag names case-insensitive, nested opener taken as text, `[br/]` makes two lines and is removed from the unformatted text, `[cdt=2]` removed,
`[img=Axe]` counts 23 pixels high = cut(31 * 0.75), widths equal the font widths of the parts; per-line limit 12: the 54-character word is cut into 6 lines, height 96, width 72); F26 and F27 in the picture (box frame, left-aligned
text, wrap of the 160-wide box at three lines, a masked box shows 6 asterisks for "secret", placeholder grey, scroll to the end for an over-long single line).

Credits screen (2026-11-12, English, 1280 by 720, run `credits_glyphs-20261112T091139Z-55d93a`, probe `D_credits_glyphs.lua`): F10 and F7 on the stock's own text. The Japanese name `日本プレイヤーの皆さん` measures 0 in Medium and Small and is drawn as 11 `?`; the Chinese names measure 10 and 14 (their parentheses and one space) and draw 19 `?` each; accented Latin letters in range (`ł`, `ń`, `í`, `ç`) are drawn as themselves. Ours draws the same pictures.

Corrected by the run: F10 (the carriage return glyph advance is 3 pixels in Small but 4 in Medium and Large).

Not observed (source only): F3 for size levels 2 to 5 and for languages other than English (the run is at level 1 and EN); F2 (the search order: only the resolved result at level 1 observed: files from `media/fonts` and `media`);
F4 (dyslexic list; other languages); F5 (only the shared-object part); F6 (rebuild timing); F13, F14; F17 (per-language glyph counts and `isUsingNonEnglishFonts` true cases); F18 (no shaping: only the Latin/EN case);
F21; F24 outlines and alignment (shot taken, not analysed); F26 line wrapping width formula and F28 cursor colours, blink and selection (shots `textbox_focused_blink_a/b`, `textbox_select_all` were taken but not
measured by the checker); F29. The cursor bar is visible in `textbox_focused_blink_a` after the text "single", confirming a 1-pixel bar at the cursor index.

## Rules added by the call census (round 3)

F30. **Overhead feedback text (halo text) markup.** `HaloTextHelper` (a class Lua can call) assembles text for the player's overhead note in the text-object markup of F22; the object that draws it is the text object, so these strings are measured and drawn by F22 to F25. Rules (class E, source only; probe B_names_census reads the colours):
     * `HaloTextHelper.getColorWhite()`, `getColorGreen()`, `getColorRed()` are fixed colour records (**opaque to Lua**: the record's r, g, b read nil from Lua; Lua can only pass the record on) `(255,255,255)`, `(137,232,148)` and `(255,105,97)` with alpha 255.
     * `getGoodColor()` and `getBadColor()` build a colour record from the option colours `goodHighlightColor` and `badHighlightColor` (floats 0 to 1) as `cut(channel) * 255`: **the cut is taken before the multiplication**, so a channel that is not exactly 1.0 becomes 0 and 1.0 becomes 255; the stock option values (0,1,0) and (1,0,0) therefore give (0,255,0) and (255,0,0), and a player-chosen channel such as 0.5 gives 0 (quirk).
     * `addText(player, text, separator)` queues `text` for the player: ignored when the same text is already shown (the current overhead note contains it); appended to the player's queue after `separator` (default `[col=175,175,175], [/]`) unless the queue already contains it. `addText(player, text, separator, r, g, b)` wraps the text as `[col=r,g,b]text[/]`. `addTextWithArrow(player, text, [separator,] arrowIsUp, colour [, arrow colour])` queues `[col=r,g,b]text[/] [img=media/ui/ArrowUp.png,aR,aG,aB]` (`ArrowDown.png` when the arrow is down), the arrow in the text colour unless an arrow colour is given. `addGoodText` and `addBadText` use `getGoodColor` and `getBadColor`. `forceNextAddText()` makes the next `addText` skip the "already shown" check once.
     * Each update tick, for each present player: the shown note is cleared when the player's halo timer is at most `0.2 * game speed multiplier`; a queued line is then moved into the player's overhead note (so at most one queued string per player is shown at a time, joined with the separators). On the server the text is also sent to the client. Players that no longer exist lose their queue.
     The arrow images are in the valid chat image list of F25. 

### Names found by the call census (fonts and text)

| Name | Disposition |
|---|---|
| `HaloTextHelper.getGoodColor`, `HaloTextHelper.addTextWithArrow` | F30 |
| `ItemVisual:getTextureChoice`, `ClothingItem:getTextureChoices` | sim API getter: clothing texture choices, behaviour in [clothing-outfits](../data/clothing-outfits.md) (named elsewhere) |
| `MapSymbolDefinition:getTexturePath` | textures X23 |
| `Translator.getMoveableDisplayName` | [translations data](../data/translations.md) K3 (named elsewhere) |
| `CreditsRole.getTranslatorCreditsList` | [translations data](../data/translations.md) C1 (named elsewhere) |
| `SurvivalGuideEntry:getCategoryImage/getTitle/getDescription/getSubCategory` | textures X23 for the image name; the entry texts are `getText` keys (data translations K1) |

## Oracle confirmation, sized and CN runs (round 3)

Runs `s4-size1024x768-20261108T045213Z-2d66eb, s4-size1920x1080-20261108T045100Z-07aa12`, `s4-langCN-20261108T045324Z-b23c00` (language CN at 1280 by 720), checker `tests/oracle/ui/check_B.py`.

Confirmed: F6 and F16 (see scaling: the fonts are not rebuilt when the window is resized; level 2 is reported at height 1080 and 1 at 768 and 720); F3/F2/F17 for **CN**: the 34 fonts' line heights equal the line heights computed from the font files chosen by the search order for language CN at level 1 (Small 16, Medium 23, Large 26: `zomboidSmallChinese.fnt`, `zomboidMediumChinese.fnt`, `zomboidLargeChinese.fnt` found in `media/fonts`; Dialogue 23 through the CN list's `zomboidMediumChinese.fnt`); F7 and F8 (680 pairs, 0 differences, in the CN fonts as well); `isUsingNonEnglishFonts()` true for CN; F10 in CN: the Chinese character U+4E2D measures 11 pixels in Small (14 in Medium) and is drawn as itself; the Latin extended-A letter, the ellipsis, the euro sign, the Cyrillic letter, the heart and the emoji measure 0 (the CN font has no glyph for them, in range: nothing drawn); the carriage return, the zero-width space measure 0 in CN; `WrapText` (22 cases) equal the model in CN fonts; D25 to D29 positions equal the model in CN fonts (box of `drawTextWithBackground` 103 by 24).

CN coverage (answers the open question): the stock Simplified Chinese texts contain characters that the CN font file lacks, and the oracle measures them as zero width: `UI_mainscreen_exit` `退出游戏` measures 33 (the character 戏 U+620F is missing), `IGUI_GamePaused` `- 游戏暂停 -` 34 (戏 and 暂 missing), `UI_Loading_Lua` `载入 Lua 脚本中` (载 missing), `Tooltip_item_Weight` `负重` 11 (负 missing); every one equals the model width from the font file. Missing glyphs inside the font's code range draw nothing, so these characters are **invisible in the stock CN interface of this build** (rule F10).

Not observed: F3 for levels 2 to 5 (the fonts never left level 1), F17 for JP, KO, TH, RU, PL; the picture of the CN sample (`B_cn_glyphs.lua` was written after the run).

## Oracle confirmation, series 5 (round 4)

CN run `s5-langCN-20261108T051301Z-f0dd1b` with the probe `B_cn_glyphs`: of the 24 most frequent characters of the stock Simplified Chinese text that the font file lacks, all 24 measure 0 in `UIFont.Small` (language CN, Small line height 16), and the picture shows only the two bars of `|c|` (6 lit columns per cell) while 8 characters the font has measure 11, 11, 11, 11, 11, 11, 10, 11 and draw 20 to 22 lit columns. So the missing glyphs of the CN interface draw nothing and take no width (rule F10, answer to the open CN question). Sized runs (series 5) repeat the series-4 results.

## Oracle confirmation, series 6 (round 5)

Run `s6-probes-20261108T051831Z-a65a3e`: F30's colour records cannot be read from Lua (`r`, `g`, `b` read nil), so the fixed colours and the cut-before-multiplication quirk of `getGoodColor` could not be observed; the option colours it reads are readable (`goodHighlightColor` 0,1,0). F30 stays source only.

## Final counts (after series 6)

Ledger rows of this spec (`.local/ui-work/ledger-B.tsv`): 26 rows, 15 verified by the oracle (`tests/oracle/ui/check_B.py`), 2 partly observed, 9 still source only. The rules that stay source only are those listed as "Not observed" in the Oracle confirmation sections above; the reason for each is a missing fixture (no world frame, one player, no save, no resize inside a run), a probe that has to be rerun, or a quantity that Lua cannot read or a picture cannot show.
