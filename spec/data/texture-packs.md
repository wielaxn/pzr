# Texture packs

Ledger ids: assets.texturepacks.format.001, assets.texturepacks.decode.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The game's images for tiles, UI, icons and weather effects are in `media/texturepacks/*.pack`. A pack holds pages;
each page is one PNG image and a list of named rectangles on it (sub-textures). A sprite or UI image is drawn from
the sub-texture of its name. This spec gives the container layout needed to list pages and sub-textures and to
decode their pixels. Provenance: `spec/PROVENANCE.md`, entry `spec/data/texture-packs.md`.

Texture packs are read by the game client only; the dedicated server does not load them (every sprite reports no
texture on the server: tile-definitions G6), and the server's Lua cannot report sub-texture sizes or pixels. No
client may be run here. The decode check is therefore a rule-based round trip: the container is read by these rules
and each page is decoded by an independent PNG decoder; the engine must give the same names, rectangles, offsets,
frame sizes and pixels (harness `data_texturepacks`).

## Inputs

The 15 stock packs (`ApComUI`, `B42ChunkCaching2x`, `B42ChunkCaching2x.floor`, `Clock2x`, `IconsMoveables`,
`JumboTrees2x`, `JumboTreesBigs2x`, `Mechanics`, `Overlays2x`, `RadioIcons`, `Tiles2x`, `Tiles2x.floor`, `UI`, `UI2`,
`WeatherFx`); packs of mods named by `pack=` lines in `mod.info` (source only).

## Container

C1. All numbers are 32-bit signed little-endian integers. A text is a number n followed by n bytes, one byte per
    character (Latin-1).
C2. A pack starts with the four bytes `PZPK` and a version number. Version 1 is the only one accepted after the
    magic (source only for the refusal). A file that does not start with `PZPK` is a version 0 pack and its first
    number is already the page count (source only; every stock pack has the magic and version 1).
C3. Then: the page count, then each page: its name (text), its sub-texture count, an alpha number (non-zero: the
    page has transparency; 1 on all 576 stock pages), the sub-textures, then the page image.
C4. A sub-texture is its name (text) and eight numbers in this order: x, y, width, height of its rectangle on the
    page (pixels, origin at the page's top left), offset x, offset y, frame width, frame height. The rectangle is the
    trimmed image; the offsets say where it sits inside the untrimmed frame of the given size (in every stock
    sub-texture, offset + size is within the frame and the rectangle within the page). 45502 of the 46221 stock
    sub-textures are trimmed (offset not 0 or size differs from the frame); none has zero width or height.
C5. Page image, version 1: a number n, then n bytes holding a complete PNG file. Version 0: the PNG bytes run up to
    the next four bytes `EF BE AD DE`, which are skipped (source only).
C6. The file ends after the last page (stock: no trailing bytes).
C7. Stock counts (pages, sub-textures): ApComUI 1, 51; B42ChunkCaching2x.floor 1, 41; B42ChunkCaching2x 2, 80;
    Clock2x 1, 8; IconsMoveables 1, 7; JumboTrees2x 12, 110; JumboTreesBigs2x 144, 367; Mechanics 2, 237;
    Overlays2x 9, 1347; RadioIcons 1, 39; Tiles2x.floor 11, 2372; Tiles2x 367, 35591; UI 8, 972; UI2 15, 4981;
    WeatherFx 1, 18. Total 576 pages, 46221 sub-textures. Source: `tools/oracle/pzpack.py survey`.
C8. Names: sub-texture names are unique within a pack; 143 names occur in more than one pack (for example ramp
    tiles in `Tiles2x` and `Tiles2x.floor`), and 12 page names repeat across packs. **Which entry a lookup by name returns (client oracle `tex-g1`, 2026-11-04): the pack that is loaded first wins** and
    the later entry is ignored. The load order is UI, UI2, IconsMoveables, RadioIcons, ApComUI, Mechanics, WeatherFx, then Tiles2x, Overlays2x,
    JumboTrees2x, JumboTreesBigs2x, Tiles2x.floor, B42ChunkCaching2x, B42ChunkCaching2x.floor, Clock2x (mod packs after them).
    Measured by calling the game's texture lookup from a client script for all 143 duplicated names and finding the entry whose place in its page
    (the page padded to a power of two: 453 x 447 is 512 x 512) equals the answer: Overlays2x against Tiles2x: Tiles2x (62 names); UI against UI2:
    UI (23); RadioIcons against UI2: UI2 (12); Tiles2x against UI2: UI2 (5); ApComUI, RadioIcons and UI2: UI2 (1); B42ChunkCaching2x against its
    `.floor` pack: B42ChunkCaching2x (16 by place; the other 24 have the same place in both packs, so the picture is the same). 119 of 143 decided,
    all as first-loaded-wins, none against. Source of the order: class E read (the pack list of the start-up code), consistent with every
    measured case. Checker: `tests/oracle/render/check_texture_lookup.py tex-g1`.

## Pixels

D1. Each page image is a standard PNG (public format: https://www.w3.org/TR/png/). Stock pages: 8 bits per sample,
    not interlaced; colour type 6 (RGBA) on 569 pages, 3 (palette, with a `tRNS` chunk) on 4, 4 (grey and alpha) on
    3; chunks `IHDR`, `PLTE`, `tRNS`, `IDAT`, `IEND` only. The IHDR size is the page size.
D2. Decoded pixels are 8-bit RGBA with straight (not premultiplied) alpha, as the file stores them: palette entries
    expanded with the `tRNS` alpha (255 for entries it does not cover), grey copied to red, green and blue. The colour
    of a fully transparent pixel is kept as stored.
D3. A sub-texture's pixels are the rows y to y+height-1, columns x to x+width-1 of the decoded page, top row first.
D4. What the client does with the pixels when it uploads them (compression, padding, mipmaps, alpha handling, the
    `.floor` packs' different upload settings) is drawing behaviour, outside this spec.

## Sprites and sub-textures

S1. A tile sprite's image is the sub-texture with the sprite's name. 39044 of the 60871 sprite names in the server's
    name table have a sub-texture of that name in the tile packs (`Tiles2x`, `Tiles2x.floor`, `Overlays2x`,
    `JumboTrees2x`, `JumboTreesBigs2x`, `B42ChunkCaching2x`, `B42ChunkCaching2x.floor`, `Clock2x`); 770 sub-textures
    of those packs name no sprite (for example fire animation frames). Source: golden `tiles_dump` and the packs;
    the use of the name for drawing is source only (client).

## Ranges and edge cases

- Negative or oversized counts or lengths, or an end of file inside a page, make the pack unreadable (source only).
- A page whose image is not a PNG: none in stock; not specified.

## Randomness

None.

## Lua-visible API

None on the server. (Client Lua reaches textures by name through `getTexture(name)` and `Texture.getSharedTexture`;
not specified here.)

## Harness

`tools/parity/data_texturepacks` (exact, rule-based round trip; no oracle run possible). Reference lines are made by
`tools/oracle/pzpack.py reference` (container read by C1 to C6, pages decoded by Pillow): 46221 lines, two runs
byte-identical (`.local/golden/texturepacks_ref/run1.jsonl`, `run2.jsonl`), 43645 distinct pixel hashes.
