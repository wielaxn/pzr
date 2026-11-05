# Radio data: the XML files that define radio and television channels, scripts, broadcasts and lines

Ledger id: data.radio.data.001        Tier: exact (file reading, acceptance rules, channel table); statistical (the random
adverts and loop counts); the airing of the lines is not specified here
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the radio data reader, the channel, script,
broadcast and line holders, and the radio set-up that registers channels, then measured what Lua can see on the dedicated
server. Lua can read the whole result: the channel table, every channel's scripts, broadcasts and lines
(`getZomboidRadio():getScriptManager()`), and it can ask the game to read all radio files again
(`RadioData.fetchAllRadioData()`). Evidence is in `tests/oracle/radio/` (README lists the commands):

| Id | What | Probe / mod | Run |
|---|---|---|---|
| D1 | stock dump: 18 file channels, 34 scripts, 1,050 broadcasts, 12,518 lines, adverts | `probes/r1_dump_body.lua` via `gen_dump_probe.py` | `20261103T203656Z-f58ff8` |
| D2 | mod `RaA`: 17 files by relative path (18 with the `common` copy of one), 226 file channels in all, replacement, duplicates, bad files, loop counts, acceptance rules | same probe, mod `mods/RaA` | `20261103T204021Z-0a3b70` (an earlier run with an incomplete name list, `20261103T203935Z-e8970c`, is not used) |
| D3 | mods `RaX1` (bad category) and `RaX2` (missing attribute): the whole radio set-up fails | stock probe, `mods/RaX1`, `mods/RaX2` | `20261103T204118Z-85afa1`, `20261103T204139Z-b6ba5d` |
| D4 | mod `RaT`: custom air time token, translated line text | `probes/r2_refetch.lua`, `mods/RaT` | `20261103T204242Z-efb262` |

`check_radio.py` (with the reference reader `radio_ref.py`, written from this spec) compares a dump with the files: D1 stock
**12,518 lines of 18 channels, 0 differences** (text, colour, effects string, order, counts); D2 **226 channels, 11,777
lines, 0 differences** (stock plus the mod fixtures, including the replacement and rejection rules). Provenance entry:
`spec/PROVENANCE.md` (`spec/data/radio-data.md`). Line text comes from the translation table `RadioData`
([translations](translations.md) rules K1, X1, X3, M3).

## What the player and Lua see

The game has radio and television channels. Each has a frequency, a category, a name and a set of scripts. A script is a
list of timed broadcasts, and a broadcast is a list of coloured lines of text. The files define all of this. When a world
starts the game reads the files, builds the channels and registers them under their frequencies. The shipped Lua then adds
its own channel for the emergency broadcast system (a random frequency, category `Emergency`, id `EMRG-711984`, no
scripts: D1 had it at 102200, D2 at 92200); that channel is not in the files.

## Files (data.radio.data.001)

F1. Stock: one file, `media/radio/RadioData.xml` (15,455 lines): a `RootInfo` block, 10 `Voices`, an `Adverts` block with
    2 scripts (`Tv` with 37 broadcasts, `Radio` with 36), and a `Channels` block with **18 channels** (frequencies
    93200, 98000, 101200, 89400, 200, 201, 203, 204, 205, 91200, 107600, 95000, 206 to 210, 94200 in file order; by
    category 5 `Radio`, 10 `Television` (frequencies 200, 201 and 203 to 210), 2 `Amateur`, 1 `Military`),
    34 channel scripts (names `main`, `init_infection`, `Jonas`,
    `emergency`, `static`, `pastor`, `kanibals`, `numbers`, `frank`), 1,050 broadcasts and 12,518 line entries
    (adverts: 73 broadcasts and 648 lines). 13,166 line entries in all, 13,165 distinct ids (one id is used twice);
    every line id has a `RD_<id>` key in `RadioData.json` of every language (the English file has one more key, an
    unused one). Every `ExitOptions` element is empty (34 of them); there is no `ExitOption` in stock. Source: `survey_xml.py`,
    `survey2.py`, D1.
F2. **Which files are read.** Every file at any depth below `media/radio` of the game, and below `media/radio` of each
    active mod's `common` and version folder (`42`), whose **full path, lowercased, contains the text `xml`**. This is a
    "contains" test on the whole path, not an extension test: `ZzUpper.XML`, `ZzOdd.xml.bak` and a file named
    `ZzNotXml.dat` were all read (D2), a file whose path has no `xml` (`notes.dat`) is not. (A mod folder whose own path
    contains `xml` therefore makes every file under its `media/radio` count, whatever its extension: source only.)
    Source: D2.
F3. **Order.** The game's files come first, then each active mod in mod order (the server's `Mods=` list). Within one mod
    the files of `common` and of the version folder are merged by **lowercased relative path** (`media/radio/zzsame.xml`);
    a path present in both is read once, **from `common`** (D2: `ZzSame.xml` gave the `common` channel; this is the opposite of
    the script files' rule in [item-scripts](item-scripts.md)). The merged mod list is in **hash order of the lowercased
    relative paths**, rule O1 of [craft-recipes](craft-recipes.md) (Java string hash, table size 32 for up to 24 names,
    first-met order inside a bucket, `common` files met before version files). D2 reproduced the order of the channels
    of the mod's loadable files exactly (the loops file first, then `ZzMain`, `sub/ZzSub`, `ZzCommonOnly`, ...). Directory listing order matters only inside one bucket. A mod file at the
    same relative path as `RadioData.xml` does not replace the stock file: both are read (source only).
F4. Radio translation files `media/radio/*.txt` (any file whose path contains `txt`) are still scanned: a file with a
    header of `guid`, `language`, `version` and `translator` lines and a `[Translations]` block of `id = text` lines. **Nothing
    uses their texts**: line text always comes from the translation tables. There is no such file in stock. Source
    only; an implementer may ignore these files.

## File format

The files are XML (UTF-8). Element and attribute names are case-sensitive. Values of attributes are trimmed.

G1. **The document.** The first element called `RadioData` anywhere in the document is the root that is read (a wrapper
    element around it is fine: D2 `ZzWrapped.xml`). A file that is not well-formed XML, or has no `RadioData` element, is
    skipped with a logged failure. All other files still load.
G2. **`RootInfo`.** Under the root, in every `RootInfo` element, the child elements (name trimmed) `FileGUID` (the text,
    not trimmed) and `Version` (an integer; a text that is not an integer makes the file invalid) are read. A file is valid
    when it has a `FileGUID` and `Version` is not negative; a missing `Version` counts as 0. Measured: no `FileGUID`,
    `Version` -1 and `Version` `abc` skipped the file; no `Version` loaded it (D2). `SourceFile` is ignored. The GUID is
    used only to match the legacy translation files (F4).
G3. (quirk Q059) **`Voices`** (`VoiceEntry` with an `ID` and a `FinalColor` of `r g b`) is **ignored**; the colour of a line is on the
    line (G9).
G4. **Containers.** Under the root: every `Adverts` element (scripts that supply advert segments, G5) and every `Channels`
    element. A file with no `Channels` element is dropped after reading ("failed to load radio scripts"), even if it has adverts
    (D2 `ZzNoChannels.xml`); an empty `<Channels/>` is valid and adds nothing (D2 `ZzEmptyChannels.xml`). Elements
    that are not named here are ignored at every level (so are the attributes `startdelay`, `timestampmode`, `type`, `day`).
G5. **`Adverts`.** Its `ScriptEntry` children are read like channel scripts (G7) except that `ExitOptions` is ignored. Each
    is remembered under its **`ID`** (the first script with an `ID` wins) for the `advertCat` link of G8. Adverts are per
    file: a broadcast can only link to an advert script of its own file.
G6. **`ChannelEntry`** (child of `Channels`). Required attributes: `ID` (text; the channel's GUID, any text), `name`, `cat`,
    `freq`, `startscript`. `cat` must be exactly one of `Undefined`, `Radio`, `Television`, `Military`, `Amateur`, `Bandit`,
    `Emergency`, `Other` (case-sensitive; `radio` is an error, D3). `freq` is a 32-bit integer in text, negative allowed
    (D2: `-5`, ` 150000 ` with spaces). A channel is a television channel exactly when `cat` is `Television`. After its
    scripts are read the channel's active script is set to the script named `startscript` with day 0; when no script has
    that name there is no active script (D2 `ZzNoStart`, `ZzNoScripts`).
G7. **`ScriptEntry`** (child of a `ChannelEntry`, or of `Adverts`). Required attributes: `ID`, `name`, `loopmin`, `loopmax`
    (integers). Children: `BroadcastEntry` (G8) and, in channel scripts only, `ExitOptions` containing `ExitOption`
    elements (G10). Scripts of a channel are keyed by `name`: a second script with the same name is dropped with a log line
    (D2 `dup`: the first stayed with 1 line).
G8. **`BroadcastEntry`** (child of a script). Required attributes: `ID` (text), `timestamp` and `endstamp` (integers: minutes
    from the start of the script's first day), `isSegment` and `advertCat` (text). `isSegment` is true when it equals `true`
    ignoring case (`TRUE` yes, `yes` no). `advertCat` is `none` (any case) or the `ID` of an advert script of the same file.
    Children `LineEntry` (G9) in order. **Acceptance** (a rejected broadcast is dropped with a log line, the script goes on):
    * a segment (`isSegment` true) is always kept, whatever its stamps;
    * any other broadcast is kept only when `timestamp >= 0`, `endstamp > timestamp` and the script has no broadcast yet or
      the **last kept broadcast** (a kept segment counts) has `endstamp <= timestamp`.
    Measured on one script (D2 `ZzMain`): stamps 0-60 kept, 60-120 kept, 100-200 rejected (overlap), 120-120 rejected, -5-10
    rejected, 200-300 kept, a segment 5-1 kept, `TRUE` segment 0-0 kept, `yes` 0-0 rejected, 300-400 kept (after the
    segments, whose end was 0), and a broadcast with no lines is kept. Source: D2 (0 differences).
G9. **`LineEntry`** (child of a broadcast). Required `ID`, `r`, `g`, `b`; optional `codes`. Result: the line text is the
    text `getText("RD_" .. ID)` (so a missing key gives the text `RD_<ID>`, and `%` forms, `<br>` and the failure rules of
    translations X1 to X5 apply: stock texts with a `%1` and no arguments come out in their unformatted `%1$s` form, and a
    text with `%%` and no marker comes out with a single `%`). The colour is `r/255`, `g/255`, `b/255` as 32-bit decimals:
    `r` is read as a decimal number (`127.5` accepted; no limit, `300` gives 1.176...). The effects string is `codes` as
    written (trimmed; the empty text when the attribute is absent or empty). **The loader does not interpret
    the codes**; the stock values are lists separated by commas of a three-letter code with a signed integer (`BOR-1`,
    `PAN+1,FEA+1`), or `RCP=<recipe name>`: BOR 4,175 uses, UHP 1,626, STS 1,268, COO 61, CRP 53, FEA 29, PAN 28, FIS 17,
    FOR 12, TRA 8, FRM 6, RCP 6 (5,838 lines have codes). The meaning is given by the shipped Lua radio interaction code
    (`media/lua/shared/RadioCom/ISRadioInteractions.lua`) that the game calls with the effects string; not specified here.
    **Custom air time:** when the *trimmed* text starts (case-insensitively) with `${t:`, the text is edited: the first
    `${t:<number>}` (lowercase `t` only; the number in Java float syntax, trimmed, any case) is removed wherever it is; the
    line's air time becomes the number; the text is trimmed; and when the number is >= 0 the text gets the prefix `[cdt=<number>]`
    (Java float text, `3.5`, `4.0`, `1.0E-4`). The line has a custom air time only when the number is > 0. A number that
    does not parse removes the token, sets nothing and logs an error. Measured (D4): `${t:3.5} Hello` gives `[cdt=3.5]Hello`
    (air time 3.5); `${T:2}  upper` gives `${T:2}  upper` trimmed with no air time; `${t:abc} bad number` gives `bad number`;
    `${t:-1} negative` gives `negative`; `${t:0} zero` gives `[cdt=0.0]zero` with no custom air time; `x ${t:4} mid`
    unchanged (does not start with the token); `${t:4}${t:5} two` gives `[cdt=4.0]${t:5} two` (air time 4); `${t: 6 }` gives
    `[cdt=6.0]`; `${t:3` unchanged. A text not starting with the token is not trimmed (`plain text  ` keeps its spaces).
    No stock text uses the token.
G10. **`ExitOption`** (child of `ExitOptions`): required `script` (text), `chance` and `delay` (integers). Options are
    kept in order; an option is dropped (log line) when the sum of the chances of the options already kept plus its own
    would exceed 100. Measured (D2 `second`): chances 60, 50, 40, 0, 1 kept 60, 40 and 0 (the 50 would make 110, the 1 would
    make 101). What a script with no kept option does when its loops are over is airing behaviour, not specified here.
G11. **Errors while building.** A missing required attribute, an integer that does not parse, an unknown `cat`, or a number
    in `r g b` that does not parse **stops the whole radio set-up**, not just the file: no channel is registered (not even
    the stock ones) and the shipped Lua's `OnLoadRadioScripts` event does not fire (so no emergency channel). The error is
    logged. Measured with a bad `cat` (D3 `RaX1`) and a missing attribute (D3 `RaX2`): `getChannelsList()` was empty.
    (A bad integer in `freq` and in the other integer attributes follows the same path: source only.) Files are
    built last to first (the last mod file first), so one bad mod file removes everything. Invalid-file cases of G1, G2, G4 are
    different: they skip only the file.

## Channels in the world (registration)

H1. After all files are read, the channels of the files are registered in file order (the game's file, then the mod files in the order of F3), each under its frequency. A channel whose frequency is already taken is **dropped** unless the channel that holds it
    comes from the game's file and the new one from a mod file, in which case the new one **replaces** it (it keeps the old
    one's position in the channel list). So the first channel wins among mods, and in one file the first wins. Measured
    (D2): `ZzReplacesVanilla` took 93200 from `LBMW - Kentucky Radio` and stayed first in the list; a second channel with
    150000 in the same file and one in another mod file were dropped; the stock channels kept their order.
H2. A registered channel is also entered in the name tables: `getZomboidRadio():getChannelName(freq)` gives its name and
    `getZomboidRadio():GetChannelList(category)` / `RadioAPI.getInstance():getChannels(category)` list `frequency -> name` per
    category name. Measured: `getChannelName(freq)` equalled the channel's name for all 227 channels (the 226 file channels and the Lua one).
H3. A channel's current loop is 1 and its maximum loop count is drawn when its start script is activated: if `loopmin < loopmax`
    a whole number uniformly from `loopmin` to `loopmax - 1` (the upper bound is excluded), else `loopmin` (so `loopmin = loopmax`
    gives that value and `loopmin > loopmax` gives `loopmin`). Measured in two runs of D2 (80 channels with (1,4), 40 with (-2,2)
    and 40 with (0,2) per run, pooled): (1,4) gave 1/2/3 in 58/53/49 draws; (-2,2) gave -2/-1/0/1 in 20/20/25/15; (0,2) gave
    0/1 in 42/38; (1,1), (1,2) and (2,2) gave their only possible value, (5,3) always 5 and (3,3) always 3. Tier: statistical. Channels whose start script is missing keep loop values 1 and 1.
H4. Saved games keep, per frequency, the loop, the script, the broadcast and the line position (not specified here).
    Six stock frequencies are marked "obfuscated near Louisville" (200, 201, 204, 93200, 98000, 101200, vanilla channels only):
    source only, used when airing.

## Randomness

R1. **Advert segments.** For each broadcast that is not a segment, whose `advertCat` is not `none` and names an advert script of
    its file, one draw at load decides whether it gets a segment: about **74%** (75 of 101 equally likely values) it does; then
    it is a segment placed *before* the broadcast's own lines with probability about 49.5% (50 of 101), else *after*
    them; the segment is chosen from the advert script's broadcasts (uniform: source only). Measured on stock, 614 eligible
    broadcasts each time: run D1: 455 (74.1%) got a segment, 224 before, 231 after; a second full dump (D2): 457 of 620 (73.7%),
    207 before, 250 after; the mod's 40 eligible broadcasts: 27 (13 after, 14 before). Playing the lines through
    `broadcast:getNextLine()` gives: with a segment *before*, the segment's lines, one pause line (text `~`, grey), then the
    own lines; with *after*, the own lines, a pause line, the segment's lines; `getLines()` shows only the own lines. Verified
    with the mod advert (2 own lines + 1 pause + 2 segment lines = 5 returned lines in all 27 cases).
R2. Loop counts: H3.

## Ranges and edge cases

* Frequencies are integers in hertz-hundreds as the stock uses (89400 means 89.4 MHz); television channels are 200 to
  210 in stock. Nothing limits a mod's value (-5, 150000 worked).
* Broadcast stamps are minutes since midnight of the script's start day; stock stamps run from 0 to 1,440 within a script.
  The game compares them with the world clock when airing (not specified).
* A channel with no scripts, or whose start script is absent, is registered and has no current script (D2).
* Line ids do not have to be unique (stock has one repeat); they only pick the text.
* Text of a line is the text at read time: it follows the language that was selected when the radio set-up ran.

## Lua-visible API

`getZomboidRadio()` with `getScriptManager()`, `getChannelName(freq)`, `GetChannelList(category)`, `getFullChannelList()`,
`getRandomFrequency()`; the script manager: `getChannelsList()`, `getChannels()`, `getRadioChannel(guid)`, `getCurrentTimeStamp()`,
`AddChannel(channel, overwrite)`, `RemoveChannel(freq)`; `RadioChannel`: `GetFrequency()`, `GetName()`, `IsTv()`, `GetCategory()`,
`getGUID()`, `getCurrentScript()`, `getCurrentScriptLoop()`, `getCurrentScriptMaxLoops()`, `getRadioScript(name)`, `isVanilla()`,
`getRadioData()`, `setActiveScript(name, day)`; `RadioScript`: `GetName()`, `GetGUID()`, `getLoopMin()`, `getLoopMax()`,
`getBroadcastList()`, `getExitOptions()` (each with `getScriptname()`, `getChance()`, `getStartDelay()`), `getStartDay()`;
`RadioBroadCast`: `getID()`, `getStartStamp()`, `getEndStamp()`, `getLines()`, `getNextLine()`, `resetLineCounter()`,
`getCurrentLineNumber()`, `PeekNextLineText()`; `RadioLine`: `getText()`, `getR()`, `getG()`, `getB()`, `getEffectsString()`,
`isCustomAirTime()`, `getAirTime()`; `RadioData.fetchAllRadioData()` (a list of file objects with `getRadioChannels()`,
`isVanilla()`; it reads the files again and redraws the adverts); `RadioAPI.getInstance():getChannels(category)`; the event
`OnLoadRadioScripts(scriptManager, isNewGame)`; the enum `ChannelCategory` with the eight names of G6.

## Harness

`data_radio` (none yet). Oracle side: `tests/oracle/radio/gen_dump_probe.py` writes the dump probe for any set of XML files
(it reads the script names from the files); `check_radio.py` and `radio_ref.py` are the reference and print the differences
and the advert statistics. A harness compares the engine's channel table, scripts, broadcasts (ids, stamps, line counts), lines
(text, colour, effects, air time) and the registration rules (replacement, duplicates, rejected files) with the stock dump
and the `RaA` dump exactly, and the advert and loop draws by distribution. The G11 cases (`RaX1`, `RaX2`) must give an empty
channel list.
