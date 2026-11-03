# Miscellaneous engine-read formats

Ledger id: data.misc.formats.001        Tier: exact for the readers that Lua can observe (profanity word check, workshop tags);
exact by data-file survey for the rest; the client-only formats (fonts, shaders, gamepad database, tracer effects, sprite
padding) are specified as file formats with rules that are **source only** (no oracle can see them on the dedicated server)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the readers of these files, then measured everything
that the dedicated server can show to Lua: the profanity word check (3,748 inputs, 0 differences against the rules below)
and its file replacement by a mod, the workshop tag list and the `workshop.txt` reader. The checker
`tests/oracle/misc/check_misc.py` reads every stock file named here as data and tests the file rules (22 checks, 0
failures). A rule marked **source only** rests on the decompiled source alone: the game's client draws, plays or reads it
and no Lua function reaches the value. Provenance entry: `spec/PROVENANCE.md` (`spec/data/misc-formats.md`). Mods that
replace these files: [mods-layout](mods-layout.md). Related formats: [item-scripts](item-scripts.md) (script grammar),
[sounds](sounds.md), [models](models.md), [anim-sets](anim-sets.md), [texture-packs](texture-packs.md),
[tile-definitions](tile-definitions.md).

## 0. Inventory: who reads what (install `media/`)

I1. Read by the engine at load or on demand, specified here: `effects/bullet_tracer_effect_*.txt` (8 files, section 1),
    `SpritePaddingSettings.xml` (section 2), `profanity/locales/*.txt` (9 files, 3), `WorkshopTags.txt` (4),
    `gamecontrollerdb.txt` (6), `models/*.txt` (46 files, only one reachable, 8), `fonts/<LANG>/fonts.txt`,
    `fontsDyslexic.txt` and every `.fnt` description reachable from them (10), `shaders/*.vert|*.frag|*.h` (11), the FMOD
    banks in `sound/banks/` and the video files (12, inventory only).
I2. **Not read by the game at all** (no reference in the engine or in the shipped Lua; the install carries them as left-overs
    or for outside tools): `items/items.xml` (14 weapon model records), `profanity/Dictionary.txt` (60,387 lowercase
    words), `profanity/replacements.txt` (80 look-alike character lines), `launcher/` (12 web page and image files for the
    native launcher), `animscript/combat.xml`, `animstates/*` (3 files), `animsold/*.txt` (400 old animation dumps),
    `Bob_Sprint.txt`, `font/` (singular: 6 `.fnt` and `.fnt.b` pairs with `.tga` pages), `fonts/*.bmfc` (font generator
    projects) and the licence texts in `fonts/`, `lua/shared/SoundBanks/SoundBanks.lua` (defines Lua globals that nothing
    reads), `music/**/*.ogg` (39 files; nothing names them, so they are only reachable if an FMOD event does), `sound/*.sfk`,
    `sound/oldSounds/`, `binary.dat` (a bundle of 30 Ogg Vorbis streams: section 9), `radio.bank` (section 12), five shader
    programs (section 11). Source: class E and the shipped Lua
    searched for each file name and each folder name (no reference); Lua checked for the same names. These files need no
    engine support. A mod can still supply a file at one of these paths; nothing reads it either.
I3. Files in `media/` that other specs cover: `scripts` ([item-scripts](item-scripts.md) and its siblings), `lua`,
    `maps`, `AnimSets` and `actiongroups` ([anim-sets](anim-sets.md)), `anims_X`, `models_X` ([models](models.md)),
    `texturepacks` ([texture-packs](texture-packs.md)), `tile_definitions` ([tile-definitions](tile-definitions.md)),
    `radio`, `clothing`, `hairStyles`, `voiceStyles`, `fileGuidTable.xml`, `spriteModels.txt`, `seams.txt`,
    `seating.txt`, `tileGeometry.txt`, `tileDepthTextureAssignments.txt`. They were not examined for this spec.
    `sound/*.ogg|wav` are named by sound scripts ([sounds](sounds.md)).

## 1. Options-file format and the bullet tracer effects (`effects/`)

Behaviour. When a firearm's ammunition type has a tracer file, the client draws a bullet's glowing head, a trail behind it
and a faint path line from the muzzle to the impact point, using the colours, lengths, thicknesses and speed of that file.
The server reads the same files (while resolving item scripts) but nothing on the server uses them.

O1. **Options-file format** (shared with other game files; here for tracers): text lines; a line is trimmed first; an empty
    line or a line whose first character is `#` is skipped; a line with no `=` is an error that is logged and skipped;
    otherwise the line is cut at the **first** `=` into a name and a value (neither trimmed further, a missing value is
    empty). The name `Version` (exact case) sets the file version: an integer; a value that is not an integer logs an
    error and the file goes on. The version number is not compared with anything. Every other line is a pair
    (name, value text). A file that does not exist is not an error: the defaults stay. Source: class E read; stock files
    (`check_misc.py`: Version=1 first line in all 8).
T1. Files: `media/effects/bullet_tracer_effect_<ammo>.txt` where `<ammo>` is the ammunition type's registry name with every
    `.` and `:` replaced by `_`: `base:bullets_9mm` gives `base_bullets_9mm`. The path is under the install's `media`
    folder directly, not through the mod file overlay, so a mod cannot replace these files (source only). Stock: 8 files
    (`base_bullets_223`, `_308`, `_38`, `_44`, `_45`, `_556`, `_9mm`, `base_shotgun_shells`). The built-in ammunition
    types are `bullets_3030`, `bullets_308`, `bullets_357`, `bullets_38`, `bullets_44`, `bullets_45`, `bullets_556`,
    `bullets_9mm`, `cap_gun_cap` and `shotgun_shells` (namespace `base`): 3030, 357 and cap gun caps have **no** file
    and use the defaults (T3); the `223` file belongs to no built-in ammunition type and is not read unless a mod registers such a type. Source: class E
    read (the ammo list); data (the file names).
T2. The file is read once per ammunition type, when a weapon script that names that type (and is not a fake weapon) is
    resolved. Each (name, value) pair whose name is one of the 24 names of T3 (exact case) is applied; unknown names are
    ignored. Source: class E read.
T3. The 24 numbers, in the order the stock files write them, with the accepted range (inclusive) and the default used when
    the file is missing or lacks the key. The defaults are **source only**; the stock files agree with them for the keys
    they leave unchanged (`check_misc.py` confirms the order, the ranges and that every stock value is in range).

    | Key | Min | Max | Default |
    |---|---|---|---|
    | `ProjectileRed`, `Green`, `Blue`, `Alpha` | 0 | 1 | 1.0, 0.84, 0.53, 0.81 |
    | `ProjectileLength` | 0.01 | 1 | 0.2475 |
    | `ProjectileStartThickness`, `ProjectileEndThickness` | 0.01 | 5 | 0.8982, 0.9481 |
    | `ProjectileFadeRate` | 0 | 1 | 0.06 |
    | `ProjectileTrailRed`, `Green`, `Blue`, `Alpha` | 0 | 1 | 1.0, 0.84, 0.61, 0.36 |
    | `ProjectileTrailLength` | 0.01 | 5 | 0.8982 |
    | `ProjectileTrailStartThickness`, `ProjectileTrailEndThickness` | 0.01 | 5 | 0.0499, 1.1477 |
    | `ProjectilePathRed`, `Green`, `Blue`, `Alpha` | 0 | 1 | 1.0, 1.0, 1.0, 0.44 |
    | `ProjectilePathStartThickness`, `ProjectilePathEndThickness` | 0.01 | 5 | 0.01, 0.55 |
    | `ProjectilePathFadeRate` | 0 | 2 | 0.86 |
    | `ProjectilePathTime` | 0 | 10 | 5.0 |
    | `ProjectileSpeed` | 1 | 4000 | 1679.58 |

    The stock value texts are the 32-bit number widened to 64 bits (`0.8399999737739563` for 0.84), preceded by a
    comment line `# <same text>` for each pair; a reader may ignore the comments.
T4. A value is read as a 64-bit decimal number (forms such as `1`, `1.0`, `1e-1` and `NaN` are all numbers); text that is
    not a number logs an error and keeps the current value; a number below the minimum or above the maximum logs an error
    and keeps the current value. `NaN` passes both range tests and is stored (source only). Source: class E read.
T5. Drawing, per bullet and frame (source only, client): the head is a line segment `ProjectileLength` long starting at
    the current position, drawn with `Projectile*` colour, thickness fading from start to end thickness; its alpha
    falls by `ProjectileAlpha * ProjectileFadeRate` per frame once the head is within `ProjectileLength / FadeRate`
    of the end. The trail is a segment `ProjectileTrailLength` long ending at the head, alpha
    `TrailAlpha * (1 - travelled / range)`. The path line runs from the start to the head (or to the end point once the
    head passed it), alpha `PathAlpha * (1 - PathFadeRate * travelled / range)`. The head moves at
    `ProjectileSpeed / 200` world units per timer unit and the timer advances by `game multiplier / 1.6` per frame; the
    effect is removed when the head has come within `ProjectileLength` of the end. When the bullet reaches a square the
    hit is applied to that square, else the impact sound is played. `ProjectilePathTime` is read and never used.
    Source: class E read; no oracle (client only).

## 2. Sprite padding settings (`SpritePaddingSettings.xml`)

Behaviour. Tile floor sprites are drawn a little larger than their texture, with the texture coordinates extended by a
fraction of that margin, so seams between neighbouring tiles do not show. The margins depend on the zoom.

S1. The file is `media/SpritePaddingSettings.xml`. Root `FloorShaperDeDiamondSettings` with the children
    `MaxZoomedInLevel` (a number, read by nothing), `IsoPadding` (per zoom `borderThickness`, `uvFraction`),
    `FloorDeDiamond` and `AttachedSprites` (per zoom `borderThicknessUp`, `borderThicknessDown`, `borderThicknessLR`,
    `uvFraction`). Each group has three children `ZoomedIn`, `NotZoomed`, `ZoomedOut` holding those numbers. Stock file:
    all of this, every number parses (`check_misc.py`). Stock values: IsoPadding 0.15/0.0, 0.2/0.0, 0.5/0.0;
    FloorDeDiamond up 2.0, down 1.0, left-right 2.0, uv 0.01 for the first two zooms and 2.0, 0.0, 2.5, 0.0 zoomed out;
    AttachedSprites 0.75, 0.25, 0.65, 0.0 zoomed in and all zero otherwise.
S2. The zoom group used is chosen by the current player zoom: below 1.0 `ZoomedIn`, exactly 1.0 `NotZoomed`, above
    1.0 `ZoomedOut`. Source: class E read.
S3. Reading: the file is read the first time a setting is needed; when it is missing, built-in defaults are used and the
    game writes a default file at that path; when it cannot be parsed a warning is logged and the defaults are used. The
    file is watched and re-read when it changes (debug builds). Built-in defaults (**source only**, they differ from the
    stock file): IsoPadding 1.0/0.99, 1.0/0.99, 2.0/0.01; FloorDeDiamond up 2.0, down 1.0, left-right 2.0, uv 0.01 (zoomed
    in and normal), 2.0, 0.0, 2.5, 0.0 (zoomed out); AttachedSprites 2.0, 1.0, 3.0, 0.01 for the first two and 2.0, 0.0,
    2.5, 0.0 zoomed out.
S4. **The settings are used only by the older floor renderer.** The default renderer (chunk caching on, the default in this
    build; a debug key switches it) ignores the file entirely. Whether the capitalised `IsoPadding` zoom elements of the
    stock file match the names the reader expects is not known (the other two groups name their elements explicitly, this
    one does not); it has no effect in the default renderer. Source: class E read; open question in `spec/QUESTIONS.md`.

## 3. Profanity word check (`profanity/`)

Behaviour. The game refuses server names, and account names typed in the multiplayer account editor, that contain a
forbidden word, recognising common disguises (look-alike digits, doubled letters, dropped vowels, letter spellings that
sound alike). Lua asks through two global functions. The same check can mask words in a character's speech
(rule PF8).

Evidence: golden `explore` runs `20261103T201829Z-ff6da8` (3,748 inputs: every listed word, spelling variants, the 8
whitelist words, 2,500 dictionary words, 300 sentences, edge strings) and `20261103T202900Z-1e393a` (file replacement by a
mod). Checker and reference reader: `tests/oracle/misc/profanity_ref.py` (the reader below written in Python; **3,748 of
3,748 inputs equal, flagged and message, 0 differences**).

PF1. Files: `media/profanity/locales/blacklist_<ID>.txt`, `blacklist_contains_<ID>.txt` and `whitelist_<ID>.txt` for the
     locale ids `EN`, `GER` and `CHIN`. All three locales are read at first use. Only English (`EN`) is ever active: no
     function selects another locale (source only), and the German and Chinese lists are empty (one newline each). Stock
     English files: 347 black words, 34 "contains" words, 8 white words. The read happens the first time the check is
     called, **after** mods are loaded, through the file overlay ([mods-layout](mods-layout.md) rule F1): a mod file
     `media/profanity/locales/blacklist_EN.txt` (any letter case in the path) **replaces** the black list: with a mod list of
     `zzmbadword` and `frobnicate`, those two were flagged and `bitch` no longer was, while `fuck` and `shit` still were
     (they are in the contains list) and `ass` still was (PF4). Source: `20261103T202900Z-1e393a` (8 inputs; the mod file was
     written as `Profanity/Locales/blacklist_en.txt`).
PF2. List reading. Black list: every line, in order; the line is normalised (PF3) and kept when the normalised form has
     **more than 2 characters** (shorter ones are dropped silently). Contains list: lines starting with `//` and empty lines
     are skipped; every other line is upper-cased (not trimmed) and kept once. White list: every line is upper-cased and
     trimmed (an empty line adds the empty word) and kept once. The black list's normalised forms form a set; the original
     words are not needed for matching. Source: class E read; reproduced by the reference reader over the stock lists.
PF3. **Normalising a word to its key** (used for list words and for the word being checked): (1) upper-case it and trim
     white space; if the result is in the white list it is its own key and the steps stop. (2) Replace each run of one
     repeated look-alike character by one letter: `$` becomes S, `4` and `@` become A, `3` E, `7` T, `0` O, `1` I (runs of
     the same character collapse to one letter; `4@` gives two As). Delete every run of characters that are not A to Z,
     white space or one of those look-alikes (so digits 2 5 6 8 9, punctuation, hyphen, apostrophe, underscore and all
     non-ASCII characters vanish). (3) Collapse every run of the same letter A to Z to one letter. (4) Keep the first **3**
     vowels (A E I O U) and delete the others. (5) Apply the sound rules in a single pass from left to right over the
     result (each place is rewritten at most once, no rule sees another's output): a start of KN, GN, PN, AE or WR loses its
     first letter; a final B that follows M is deleted; Z becomes S; CK becomes K; Q becomes K; V becomes F; an initial X
     becomes S; an X after any other word character becomes KS; PH becomes F; a C that is followed by A, U, O, I or E
     becomes K. Y is not a vowel; no other letters change. Examples (invented spellings; keys computed by the reference reader and
     confirmed by the game flagging them): `fuck`, `phuk`, `fuk` and `phuck` all have the key FUK; `sh1t`, `$hit` and `shiiit`
     have the key SHIT; `b1tch` has BITCH; `city` has KITY (C before I); `boxer` has BOKSER (X after a letter); `fvvck`
     has FFK and is not flagged. Source: reference reader equals the game on 3,748
     inputs, which include every listed word and a spelling variant of each.
PF4. **Checking one word** `w` (a token, PF5), in this order: if `w` upper-cased and trimmed is in the white list the word
     is fine. Else if the key of `w` is in the black key set the word is flagged and reported as written. Else if `w` equals
     `ass` ignoring case, the word is flagged (a built-in whole-word rule that exists in every locale). Else, **only for
     words from the word pattern** and not for spaced letters (PF5), the first contains-list entry (list order) that occurs
     anywhere in `w`, ignoring case, flags it, and the entry (lower case) is the reported text. Otherwise the word is fine.
     Whole stock white list: eight common words such as `good`, `but`, `heel`; a white word is not even checked against the
     contains list (`seeks`, `tees`, `pop` pass).
PF5. **Tokens of a text**: scan left to right. At each position first try *spaced letters*: from 2 up to 20 repeats of
     [one white space or non-word character, then one letter, digit, `_`, `$` or `@`, which must itself be followed by a white
     space or non-word character]; if that matches, the matched text with all white space removed is checked as a word
     without the contains test. If it does not match, try a *word*: a maximal run of letters, digits, `_`, `'`, `-`, `$`
     and `@`; it is checked with the contains test. Characters that start neither are skipped. "Letter", "digit",
     "word character" and "white space" are the ASCII sets (a character above 127 is a non-word character). The spaced
     letters need a separator in front and behind: `f u c k` at the very start of a text, or ending the text, loses its
     first and last letter to ordinary words (measured: `f u c k` and `x f u c k y` are not the same).
PF6. **Result**: the words flagged, in order, joined by `, ` (the original text of a flagged word; the entry for a contains
     match). `profanityFilterCheck(text)` returns true when that result is not empty. `checkServerName(name)` returns nil
     when nothing is flagged, else the text `The word, letters or phrase <result> cannot be used during server creation.
     Please try again.` (translation key `UI_BadWordCheck`; the English text was measured, other languages use their
     own translation). An empty string flags nothing. Source: the two functions on all 3,748 inputs. A nil `text` gives
     a failure message in the reader and so a true result; not measured (source only), as is the same message for a
     disabled check.
PF7. Letter case of the input never matters; flagged examples measured: every black word, the same words upper-cased
     or capitalised, `x<word>y` (contains words and spaced), `<word>ing`. Words that merely contain a black word are
     flagged only when the black word is a contains-list entry (measured: `Dickens`, `Scunthorpe`, `cockpit` and `Cockburn`
     are flagged because of `dick`, `cunt` and `cock`, reported as that entry; `bass`, `glass`, `classic`, `Essex` and
     `knight` are fine because `ass` is a whole-word rule). Of the 2,500 random dictionary words 11 are flagged (a stock-data
     fact; `assess` among those seen is flagged because its key equals that of the listed `asses`).
PF8. Masking (source only, no Lua path): the same tokens (PF5) are replaced by one `*` per character when a word's key is
     black, when it equals `ass`, or (word tokens only) when a contains entry occurs in it (each occurrence is replaced
     by asterisks of the entry's length); spaced letters are replaced by a space plus asterisks for the letters without
     the white space. It is applied to a character's spoken line when the tutorial's profanity flag is on, and the check
     is skipped when the filter is switched off.
PF9. `Dictionary.txt` and `replacements.txt` are not read (I2). Stock facts: 60,387 words; 80 lines `<char>=<letters>` (for
     example `4=a`, `|=i,l`).

## 4. Workshop tags and items (`WorkshopTags.txt`)

K1. `media/WorkshopTags.txt`: the list of tags a mod author may choose when publishing: each line is trimmed, empty lines
    are dropped, the rest kept in file order. Stock: 31 tags (`Build 40`, `Build 41`, `Build 42`, `Animals`, `Audio`,
    `Balance`, `Building`, `Clothing/Armor`, `Farming`, `Food`, `Framework`, `Hardmode`, `Interface`, `Items`,
    `Language/Translation`, `Literature`, `Map`, `Military`, `Misc`, `Models`, `Multiplayer`, `Pop Culture`, `Realistic`,
    `Silly/Fun`, `Skills`, `Textures`, `Traits`, `Vehicles`, `QoL`, `WIP`, `Weapons`). Lua: `SteamWorkshopItem.getAllowedTags()`
    returns this list as a list object (measured, run `20261103T203731Z-f36afc`: 31 entries in file order, equal to the
    file). Not replaceable by a mod (read from the install path directly, source only). A read error logs and returns
    what was read so far.
K2. `workshop.txt` (the item a mod author publishes) is specified with the mod layout:
    [mods-layout](mods-layout.md) section 8.

## 5. `items/items.xml` (not read)

X1. `media/items/items.xml`: root `itemManager` with 14 `m_Items` children, each with `m_Model` (`x:static/items/...`),
    `m_Texture`, `m_TwoHanded` (`true`/`false`) and `m_WeaponType` (`chainsaw`, `1handedmelee`, `2handed`, ...). The
    record layout is an old per-item model list; the game does not read it (I2), and weapon models come from the model
    and item scripts. Nothing to implement. Source: data survey, class E searched.

## 6. Game controller database (`gamecontrollerdb.txt`)

Behaviour. Client only. The file maps gamepads to the standard button layout so a pad works under the name the game's
controller code expects.

G1. Format: the public SDL game controller database format (https://github.com/mdqinc/SDL_GameControllerDB, "SDL 2.0.16
    format"; mapping strings are described in the GLFW input guide, https://www.glfw.org/docs/latest/input_guide.html#gamepad_mapping):
    one mapping per line `<guid>,<name>,<key>:<value>,...,platform:<name>,`; lines starting with `#` are comments.
    Stock: 2,208 mapping lines (Windows 850, Mac OS X 312, Linux 708, Android 296, iOS 42), 2 with the guid `xinput`
    (`check_misc.py`: all lines fit `guid,name,key:value,...`).
G2. Loading: first `media/gamecontrollerdb.txt`, then, if it exists, `<user data folder>/joypads/gamecontrollerdb.txt`.
    From each file every line not starting with `#` is kept (comment lines are dropped by the game before the text is
    passed on), joined with line breaks, and passed to the windowing library's gamepad-mapping update, which replaces
    an earlier mapping with the same guid; a mapping the library rejects is ignored silently. The user file therefore
    overrides the install's. Source: class E read; the semantics of the update call are the library's. A mod cannot
    supply the file.
G3. The game supports 16 controllers and, from the library's gamepad state, 15 buttons and 6 axes each. Source: class E read.

## 7. Launcher files (`launcher/`) and top-level files that are not game data

L1. `media/launcher/` (12 files: `page.html`, `style.css`, `imageBanner.jpg`, `logoProjectZomboid.png`,
    `logoIndieStone.png`, social icons and tile backgrounds) is the web page of the native launcher, not read by the game
    (I2); the install root `launcher/` folder holds the launcher's own copies. The install's `ProjectZomboid64.json`
    names the program start (main class, class path, memory and JVM options) and is outside the game's data. Nothing to
    implement.

## 8. Legacy text meshes, old animations, old state files

Behaviour. Before the engine used `.fbx`/`.glb`/`.X` model files, meshes and animations were text files written by an
exporter. The loader still exists as the last choice when a model script's mesh has no other file.

M1. **Resolution of a model script's mesh** (source only): a name that ends in `.txt` is the text format at once. A name
    that starts `x:` (the prefix is not needed and logs a note) is looked up as `.fbx`, `.glb`, `.x` only. A name that contains
    `media/` or a `.` is first tried as a path (`media/models_X/<name>` unless it contains `media/`), and used when that file
    exists (`.fbx`, `.glb` or otherwise the `.x` reader). Then, in the lower-cased name, `media/models_X/<name>.fbx`, `.glb`,
    `.x` in that order, and last (unless the name ends in `.x`) `media/models/<name>.txt`; every lookup goes through the mod
    file overlay and is case-insensitive. So a text mesh is used only for a mesh name without another file. Stock: `media/models/` holds 46 text meshes (45
    `Vehicles_*`/`Vehicle_*` names and `kate`); model scripts name them with a folder part (`vehicles/Vehicles_Van`), which
    the text-file path does not match; the only stock model script whose mesh resolves to one is `Vehicles_Wheel`
    (`generated/vehicles/models_vehicles.txt`, mesh `Vehicles_Wheel`; no `models_X` file of that name). The other 45 are never loaded. Source:
    data survey (`mesh =` values of all scripts against the file names) and class E read.
M2. **Text mesh grammar.** A line whose first character is `#` is a comment and is skipped (the stock files put a heading
    comment before every record); every other line is read in order; there are no blank lines. Records:
    1. a version number (`1.00000000`, ignored) and the model name (ignored);
    2. the vertex element count (ignored), then a layout block of exactly `1 + 2 * count` lines: a stride size and, per
       element, an offset and a type name (`VertexArray`, `NormalArray`, `TangentArray`, `TextureCoordArray`,
       `BlendWeightArray`, `BlendIndexArray`). **The reader does not use these lines**: it skips a fixed number of lines
       (static mesh 7, skinned mesh 13, plus 2 when the layout names a tangent array in a static mesh), so a file must
       have 3 or 4 elements when loaded static and 6 when loaded skinned. A tangent line is present in each vertex
       record only if some line of the file contains the text `Tangent`;
    3. the vertex count and per vertex, comma separated numbers with optional spaces, one line each: position (3), normal
       (3), tangent (3, only if the file has a tangent array), texture coordinate (2), and for a skinned mesh blend
       weights (4 floats, `-1` for an unused slot) and blend bone indices (4 integers, `0` for an unused slot);
    4. the face count and one line per triangle with three vertex indices (a reverse flag can swap the winding);
    5. skinned meshes only: the bone count; per bone three lines: index, parent index (`-1` for the root) and bone name;
       then three matrix blocks (bind pose, inverse bind pose, skin offset), each with per bone an index line followed by 4
       lines of 4 comma separated numbers; then the animation count (read, not used) and per animation: a name line, the
       duration in seconds, the frame count, and per frame a bone index line, a bone name line, a time in seconds, the
       translation (3 numbers) and the rotation quaternion (x, y, z, w).
    Any line that fails to read as the number it should be aborts the load of that file (the mesh is missing). A
    skinned mesh given a shared skeleton has its bone indices remapped by bone name (bones the skeleton lacks are
    appended after its own). Source: class E read; **all 46 `models/*.txt`, `Bob_Sprint.txt` and the 400 `animsold/*.txt`
    parse under this grammar** (`check_misc.py`: 46 and 401 files, 0 failures; static files are the ones headed
    `# Project Zomboid Mesh`, skinned `# Project Zomboid Animated Mesh`).
M3. Animations as text: an animation file is the same skinned mesh grammar read for its animation records. The engine looks
    for animations in `media/anims` and `media/anims_X` ([anim-sets](anim-sets.md)); `media/anims` does not exist in
    this install, and `Bob_Sprint.txt` and `animsold/` are outside both, so they are never read (I2).
M4. `animscript/combat.xml` (root `AnimStates`, 8 state elements with `AllowChangeAngle`, `MoveCancel`, `Commands`
    (`PlayAnim`: `Anim`, `Repeat`) and `Out`), `animstates/test.animstates`, `animstates/testanimstates.xml` and
    `testanimstates2.xml` (root `AnimData` with `AnimStates` and `Blends`) are an older animation state description. Not
    read (I2). Nothing to implement; the live state machine is [anim-sets](anim-sets.md).

## 9. `binary.dat`

B1. `media/binary.dat` (130,904,767 bytes) is a bundle: a 32-bit little-endian count (30), then 30 64-bit little-endian
    absolute offsets in increasing order (the first is 244, the end of the table), each pointing at the start of an Ogg
    Vorbis stream (`OggS`); an entry runs to the next offset (the last to the end of the file). `check_misc.py` confirms
    the table and the 30 signatures. The name is not found in the engine or in the shipped Lua; the audio is not named
    anywhere readable (I2). It is presumably referenced by an FMOD bank (not examined; source unknown).

## 10. Fonts (`fonts/`, root `*.fnt`)

Behaviour. Client only. The user interface and the world text use bitmap fonts described by `.fnt` text files and drawn
from page images; `UIFont` values name them.

N1. **Font lists** `media/fonts/<LANG>/fonts.txt` (and `fontsDyslexic.txt`): the script block syntax of
    [item-scripts](item-scripts.md) (comments, `key = value,` entries). The first entry is `VERSION = 1,` (anything else
    fails the file); then `font <Id> { fnt = <file>, img = <file>, type = <word>, }` blocks. A block of another kind raises
    an error and the file stops being read; a block with no id is skipped with a warning; a block with a missing or empty
    `fnt` is skipped with a warning. `fnt` and `img` are trimmed; `img` may be absent (the page names inside the `.fnt`
    are used); `type` is `sdf` (any case) for distance-field fonts, anything else (or absent) is a normal font. A repeated
    `Id` replaces the earlier block. Stock: 8 language folders (`CH`, `CN`, `EN`, `JP`, `KO`, `PL`, `RU`, `TH`), 9 files
    (`fonts.txt` in each and `EN/fontsDyslexic.txt`), all `VERSION = 1`, the ids being values of the Lua-visible
    `UIFont` enumeration (`check_misc.py`: 0 failures; the 34 values are `Small`, `Medium`, `Large`, `Massive`, `MainMenu1`,
    `MainMenu2`, `Cred1`, `Cred2`, `NewSmall`, `NewMedium`, `NewLarge`, `Code`, `CodeSmall`, `CodeMedium`, `CodeLarge`,
    `MediumNew`, `AutoNormSmall`, `AutoNormMedium`, `AutoNormLarge`, `Dialogue`, `Intro`, `Handwritten`, `DebugConsole`,
    `Title`, `SdfRegular`, `SdfBold`, `SdfItalic`, `SdfBoldItalic`, `SdfOldRegular`, `SdfOldBold`, `SdfOldItalic`,
    `SdfOldBoldItalic`, `SdfRobertoSans`, `SdfCaveat`). `EN/fonts.txt` defines 29 of them; `MediumNew` and the three
    `AutoNorm*` are never given a font (they are cleared after loading) and `DebugConsole` takes the `Small` font when not
    defined. Lua: `UIFont.FromString(name)` returns the value or nil. Source: class E read + data.
N2. **Which lists are read** (when the font system starts or the language/size options change): with the dyslexic-font option
    on, `fonts/<LANG>/fontsDyslexic.txt` alone if it exists and defines anything; otherwise `fonts/EN/fonts.txt` first and,
    when the language is not English, `fonts/<LANG>/fonts.txt` after it (its fonts replace the English ones by id). The
    language is the current game language code (`EN` and every language without a font folder use only the English
    list). Source: class E read.
N3. **Size folders.** The font-size option (1 to 6; 6 = automatic from the screen height: step = floor((height - 1080) / 132)
    + 1 limited to 0 to 10, then step 0 gives size 1, 1 gives 2, 2 and 3 give 3, 4 to 6 give 4, 7 to 10 give 5) selects a
    sub-folder: 2 gives `1x`, 3
    `2x`, 4 `3x`, 5 `4x`; 1 uses none. Source: class E read.
N4. **File search.** For each font the `fnt` and `img` names are searched in this order, through the mod file overlay; the
    first existing one wins: `media/fonts/<LANG>/<size folder>/<name>`, `media/fonts/<LANG>/<name>`, then for a non-English
    language `media/fonts/EN/<size folder>/<name>` and `media/fonts/EN/<name>`, then `media/fonts/<name>`, then
    `media/<name>` (the last is used without checking that it exists). A font whose `fnt` and `img` names resolve to the
    same two files is loaded once and shared. Verified against the stock install for every language and all five size
    settings: every `fnt` name resolves, 0 failures. The three images that are named but found nowhere are
    `mainfont_0.png` and `mainfont2_0.png` (the `MainMenu1`/`MainMenu2` fonts, whose root `.fnt` files name `test_N.tga`
    pages that do not exist either) and `handwritten_cyrillic.png`; the game logs a failure to load them (source only,
    behaviour of the missing page: none observed).
N5. Besides the lists, 14 "normal" fonts are loaded from `media/fonts/zomboidNormal11.fnt` to `zomboidNormal24.fnt`
    (each with page `zomboidNormalN_0`) for text sizes 11 to 24 points. Source: class E read.
N6. **The `.fnt` file** is the AngelCode BMFont text format (https://www.angelcode.com/products/bmfont/doc/file_format.html),
    read as follows. The first two lines (`info`, `common`) are read and **ignored**. Then each line, by its beginning:
    `page id=<n> file="<name>"` loads the page image `<name>` from the folder of the `.fnt` file; `char ...` defines a
    character; `kerning ...` defines a kerning pair; `chars c...` and `kernings c...` count lines and lines of any other
    kind are ignored. A `char` line is read **by position**, not by key name: after splitting at blanks and `=` the values
    are, in order, id, x, y, width, height, xoffset, yoffset, xadvance, page (the trailing `chnl` is not read); ids below 0
    are dropped; values are 16-bit integers (id 32-bit); a bad number fails the font. A `kerning` line gives first
    (16-bit), second, amount in that order. Source: class E read; stock: all 198 `.fnt` files under `fonts/`
    (895,981 characters) follow it with the keys in that order (`check_misc.py`).
N7. **Metrics.** The character table is indexed by id up to the largest id in the file; an unknown id draws nothing
    (an id above the table draws `?`, id 63). The **line height is not the `common` value**: it is the largest
    `height + yoffset` over all characters except space (id 32). Text width: the sum of `xadvance` over the characters of
    the longest line (line break = id 10), plus the kerning amount between each pair, with the last character
    contributing its `width` instead of its `xadvance` unless the caller asks for the advance; characters not in the table
    contribute nothing. Text height: lines times the line height. Real glyph height (when asked): the largest
    `height + yoffset` minus the smallest `yoffset` over the non-space characters. Source: class E read; no oracle: the
    dedicated server answers `getTextManager():MeasureStringX(font, text)` with 0 and gives no height (measured, run
    `20261103T204258Z-428b6e`), `isUsingNonEnglishFonts()` with false.
N8. Distance-field fonts (`type = sdf`) use the same `.fnt` text with their own shader (`sdf`, section 11). Source only.

## 11. Shaders (`shaders/`)

Behaviour. Client only. Each GL program is built from a vertex file and a fragment file with `#include` support.

H1. **File names.** A program named `<n>` uses `media/shaders/<n>[_static][_instanced].vert` and
    `media/shaders/<n>[_instanced].frag`: `_static` is added for programs drawing non-skinned meshes, `_instanced` for the
    instanced variants (the fragment name never has `_static`). Several vertex or fragment units may be attached to one
    program. Names are asked for by the engine (69 of the 83 stock program names appear as text in the engine) and by model scripts
    (`shader =` values in stock scripts: `vehicle_multiuv` 77, `animalEffect` 73, `door` 44, `vehicle` 38,
    `vehicle_norandom_multiuv` 22, `vehiclewheel` 1; an engine rule appends `_noreflect` to the vehicle shader names when
    reflections are off, giving `vehicle_noreflect`, `vehicle_multiuv_noreflect`, `vehicle_norandom_multiuv_noreflect`).
    Stock: 93 `.vert`, 80 `.frag` (83 program names once the `_static` and `_instanced` suffixes are removed). Five
    programs are named nowhere in the engine, scripts or Lua and are never built: `clothingEnvMap`, `tallFence`,
    `worldshader`, `vbo_lines`, `vbo_lines_uv`. The other names not found as text are the helper files (`*_common.*`,
    `util/`, `README-Shaders.txt`). Source: class E read + data survey (`check_misc.py` counts the files).
H2. **Source text.** The file is read as UTF-8 text, lines trimmed at both ends, and joined with line breaks. A line that
    begins `#include "<path>"` (a quoted path, the space after `#include` required) is replaced by the text of the
    included file. The path: back slashes become `/`, the text is trimmed and **lower-cased**, must not contain `:` or start
    with `/`, is joined to the folder of the including file, `.` and empty parts are dropped and `..` removes the previous
    part (going above the shader folder is an error); `.h` is appended. The included text is wrapped in the comment lines
    `// Include begin <line>` and `// Include end   <line>`; an include already made in this program (same cleaned path) is
    replaced by the comment `// Duplicate Include, skipped. <line>`. Includes nest. An include with a bad form logs an
    error and the line is dropped (the file otherwise goes on). A file that cannot be read fails the program. Because the
    lookup is case-insensitive the stock includes `util/SphereMap`, `util/bodyMask`, `util/hueShift` find the files
    `util/sphereMap.h`, `util/bodyMask.h`, `util/hueShift.h` (`check_misc.py`: 54 include lines in the stock files, each
    resolving to exactly one `.h` ignoring case). Anything before the first `#version` text is cut. Source: class E read.
H3. **Old-GL rewriting** (when the 2.1 profile is in use): `#version 330/110/130/140/430` lines become `#version 120`;
    a line `out vec4 colour` is dropped and a statement starting `colour` becomes an assignment to `gl_FragColor`;
    `texture2DLod` becomes `texture2D`; in a vertex unit a line `layout(location = N) in <type> <name>;` becomes
    `attribute <type> <name>;` and the pair (N, name) is bound as an attribute location; `out <type> <name>;` becomes
    `varying <type> <name>;` in vertex units and `in ...` becomes `varying ...` in fragment units. The stock
    `README-Shaders.txt` describes the same list. Stock `#version` lines: 330 in 104 files, 120 in 26, 110 in 19, 430 in 5, 140 in 1,
    none in 18 (include fragments). Source: class E read + data.
H4. A shader file change makes the program rebuild (debug file watcher). A mod can supply shader files by path
    (the overlay applies) (source only).

## 12. Audio and video files (inventory)

A1. FMOD banks are loaded in this order from `./media/sound/banks/`: `ZomboidSound.strings`, `ZomboidMusic`, `ZomboidSound`,
    `ZomboidSoundMP` (`.bank` appended). `radio.bank` (9.2 MB) is not loaded by the engine (not named in the engine or
    Lua; source: class E searched). The three big banks (669 MB, 735 MB, 40 MB) hold all event audio. Sound events named in
    sound scripts ([sounds](sounds.md)) refer to events inside these banks; a sound script `file =` entry or an event-less
    sound name is looked up as `media/sound/<name>.ogg` then `.wav` through the overlay. Stock `media/sound` has 221 `.ogg`,
    455 `.wav`, 3 `.sfk` (peak caches, unread). Source: class E read + data.
A2. `lua/shared/SoundBanks/SoundBanks.lua` defines the Lua globals `voiceTable`, `footStepTable`, `baseSoundTable`,
    `ambientSoundTable`, `globalSoundTable` and a dozen default volume and range numbers. No engine or Lua code reads them
    (I2); the file is run as ordinary shared Lua.
A3. Videos: `media/videos/<file>` is opened by the video texture the interface requests; the names come from the game mode
    id (`<id>.bik`) and the survival guide (`survival_guide/sg_<id>.bik`) and from Lua. A mod may supply videos in its
    own `media/videos`: per mod the version folder is tried before `common/`, and the last mod that has the file wins over the
    install's. Stock: 105 `.bik`, 1 `.bk2`, `.png` previews. The
    server never opens them. Source: class E read.

## Ranges and edge cases (summary)

- Missing files: tracer, padding and gamepad files fall back to defaults or nothing; the profanity lists, the font lists and
  a shader file that cannot be read are errors (the profanity check then flags nothing, the program fails).
- A mod file at an overlay path is the one read for profanity lists, font files, shaders and videos; the tracer files, the
  workshop tags and `gamecontrollerdb.txt` are read from fixed paths and cannot be replaced.

## Randomness

None.

## Lua-visible API

`profanityFilterCheck(text)` (boolean), `checkServerName(name)` (nil or message), `SteamWorkshopItem.getAllowedTags()`
(list), `UIFont` (enumeration values, `UIFont.FromString(name)`), `getTextManager()` with `MeasureStringX(font, text)`,
`MeasureStringY`, `getFontHeight(font)`, `isUsingNonEnglishFonts()`, `getAllFonts(list)` (on the server these return 0 or
nothing, section 10 N7).

## Harness

`data_misc_formats` (to build): (1) `check_misc.py` over the stock files (22 file checks) for the engine's own parsers once
they exist, comparing parse results (tracer value tables, tag list, font tables with resolved paths, shader include
expansion text, mesh vertex and animation counts, `binary.dat` table); (2) `profanity_ref.py gen` + an explore run + `check`
(3,748 profanity cases; the engine's `profanityFilterCheck` and `checkServerName` must give the same answers and message);
(3) the workshop tag list (`probes_workshop.lua`). The client-only rules (tracer drawing, padding, gamepad mapping, font
metrics, shader rewriting) can be compared only by a client oracle run or by a render comparison; until then the engine
tests are written from this text and the data files.
