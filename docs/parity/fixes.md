# Quirks and fixes: the one registry

One place for every behaviour of the original that looks like a defect or an oddity. Policy:
[parity policy](../design/parity-policy.md). Specs do not explain quirks at length: a spec rule states the behaviour in
its normal place and, if it is a quirk, cites the id below (`Q###`). This table is the single list; no other document
keeps a second copy.

## Architecture rule (owner, 2026-11-03)

The core is implemented correctly, so the original's accidents cannot happen in it. An emergent quirk (timing windows,
update-order effects, physics accidents) is a separate patch on top, behind its own `quirk-<slug>` switch (status
`introduced`), added only when the oracle shows we can reproduce it well. If we cannot reproduce it well, the row stays
`candidate` or `kept-gap` with the reason, and the faithful profile says so.

- **Profiles.** `faithful` turns on every `kept` and `introduced` patch; `clean` turns them all off. Any key overrides
  its profile. The parity harnesses and the 90 percent screenshot floor run `faithful`.
- **Stays in the core, not a patch:** format and rule quirks that data and mods depend on (script reading rules, merge
  rules, load errors), and crash guards. Splitting those would mean two parsers.
- **Widely used quirks get the closest approximation (owner, 2026-11-03).** If a quirk cannot be replicated exactly and
  most players rely on it, we still implement it as close to the original as we can, as a patch, and the row records
  the measured difference (what the oracle does, what ours does, how close). `kept-gap` is only for quirks that
  are rare or that nobody would notice; it is not a way out of a widely used behaviour. Close means measured: the
  harness case states the tolerance.
- **Profiles are namespace trees (owner, 2026-11-04, replaces the class-based profile text).** Every switch belongs to
  exactly one leaf namespace named by area and kind, for example `faithful.sim.combat` (quirk patches of combat),
  `faithful.render.sampling`, `faithful.net`, `faithful.data`, or `faithful.render.cosmetic` (the look-only fixes' "keep the
  original's look" setting). A namespace includes everything below it: `faithful` includes `faithful.sim`,
  `faithful.render`, `faithful.net`, `faithful.data` and so on, and `faithful.sim` includes `faithful.sim.combat`.
  "In `faithful.X`" means the switches of area X are set to reproduce the original (quirk patches on, fixes off, cosmetic
  fixes off). A **profile** is a list of includes and excludes of namespaces, most specific wins, with per-switch
  overrides on top. Profiles: `faithful` (include `faithful`: what every parity harness and heatmap forces),
  `faithful-cosmetic` (include `faithful`, exclude `faithful.render.cosmetic`: the player-facing default, so cosmetic fixes
  such as stray-pixel patches are on and everything else reproduces the original), and later `clean` (nothing included: quirks off, fixes on) and any other profile (for example
  `enhanced`, `competitive`) by the same mechanism. A switch row in the registry names its leaf namespace; the settings file
  records the profile, the includes and excludes, and every override ([engine settings](../design/engine-settings.md)). **No aliases:**
  every profile and every namespace has exactly one name; a rename is a rename, not a second spelling.
- **Cosmetic fixes default on (owner, 2026-11-04).** A fix that changes only how something looks and that nobody
  relies on (stray art pixels and similar) does not need to be faithful for players: it is on in the player-facing default
  settings, and every parity harness and heatmap check runs with the `faithful` profile forced, so a deliberate fix never
  shows up as a difference. Gameplay rules, anything mods or players may depend on, and anything visible that players may
  want as the original keep the faithful default. The row says "default on (cosmetic)".
- **Needs hook points.** The core exposes cheap, named hook points where patches attach (an attack's cancel window, a
  physics contact step). No per-call dynamic dispatch in hot loops: a branch on a setting, or a build feature.
- **Fix versus quirk.** A defect the clean core does not have is not a "fix" any more: it is an optional quirk patch,
  off in the owner's settings and on in `faithful` (for example Q026).

## Status values

| Status | Meaning | Default build |
|---|---|---|
| `kept` | The original does this and players or mods may rely on it, or fixing it has no value. We copy it. No switch | faithful |
| `fixed` | We fix it, behind its own switch. The row names the switch and the test of the fixed setting | faithful (fix off) unless the row says "default on" |
| `fix-planned` | Decided to fix, not built yet (use only where the core still has the defect, e.g. a crash guard) | faithful until built |
| `kept-gap` | The original does this, we cannot reproduce it well, and it is rare or unnoticeable; the faithful profile does not match here | documented gap |
| `deviation` | We cannot copy it (it never ends or corrupts memory); we guard it. Usually no switch | guarded |
| `introduced` | An emergent quirk of the original's structure that a clean implementation will not have on its own (players rely on it). We add it on purpose, behind a switch, with the timing or rule measured from the oracle | on (faithful) |
| `candidate` | Seen, not yet decided (needs the owner or a closer look) | faithful |

## Rules

- **One switch per fix.** A cargo feature in the owning crate named `fix-<slug>`, plus a settings key where it makes
  sense. Never one global switch.
- **Default is faithful**, so the parity harnesses and the 90 percent screenshot floor measure the original. The
  exceptions are crashes and memory problems, marked "default on".
- **Every row has a test.** `kept`: the harness case that shows the original's behaviour. `fixed`: that plus a test of
  the fixed setting.
- **Ids are permanent.** Never renumber; mark a row `dropped` instead of deleting it.
- **Add a row when you find one.** Spec writers and implementers add the row and cite the id in the spec rule; the
  owner changes status. Renderer defects get a screenshot pair (faithful, fixed) from the screenshot oracle and our
  offscreen mode. A change that adds new visuals rather than correcting a defect belongs to `pz-render-enhanced`, not
  here.
- **Spec rule ids** are exact (file and rule label). A rule that cites a row carries `(quirk Q###)` next to its label.

## Registry

| Id | Area | What the original does | Status | Switch | Spec rule | Test |
|---|---|---|---|---|---|---|
| Q001 | appearance | Outfit spawn guids always get the `game-` prefix, even in a mod's outfit, so a mod item cannot spawn another mod item | kept |  | clothing-outfits O9 | data_appearance |
| Q002 | appearance | A nameless mod hair style replaces `Bald` | kept |  | hair-voice H7 | data_appearance |
| Q003 | appearance | Voices merge by prefix; a mod voice with a game prefix replaces the first game voice | kept |  | hair-voice V3 | data_appearance |
| Q004 | appearance | A guid already written with the mod prefix is not found | kept |  | clothing-outfits G2 | data_appearance |
| Q005 | appearance | `x_include` of hair, beard, voice and decal group files is ignored | kept |  | clothing-outfits X8 | data_appearance |
| Q006 | appearance | An unreadable integer or boolean is 0 or false, not its default | kept |  | clothing-outfits X4, X5 | data_appearance |
| Q007 | appearance | Decal groups that name each other in a ring never finish expanding | deviation | none (crash guard, stops at depth 32) | clothing-outfits D2 | unit test |
| Q008 | mods | A `require` cycle between two mods crashes the game at start (stack overflow) | fix-planned | `fix-require-cycle` (error instead of crash; default on) | mods-layout E4 | none yet |
| Q009 | scripts | A repeated model resets its mesh, texture and name but keeps its attachments | kept |  | models M7 | data_scripts |
| Q010 | scripts | Timed actions drop a last entry with no trailing comma; evolved recipes and fixings keep it | kept |  | timed-actions T2, evolved-recipes E2, fixing F2 | data_scripts |
| Q011 | scripts | A fixing with no `Require` makes the fix list fail for every item | kept |  | fixing F4, F10 | data_scripts |
| Q012 | scripts | A sound defined twice is replaced whole, not merged | kept |  | sounds S7 | data_scripts |
| Q013 | scripts | An item entry naming a missing or disabled recipe stops the world from loading | kept |  | evolved-recipes L8 | data_scripts |
| Q014 | scripts | `Cookable = false` on an evolved recipe still makes it cookable | kept |  | evolved-recipes E3 (`Cookable` row) | data_scripts |
| Q015 | vehicles | A top-level vehicle entry with no value removes the whole vehicle | kept |  | vehicles G3 | data_scripts |
| Q016 | scripts | The block reader skips the character right after a nested closing brace (a comma there is lost; `}}` leaves the inner block open) | kept |  | script-kinds S10, vehicles G2 | data_scripts |
| Q017 | vehicles | Stock keys `brakingForce`, `frontEndHealth`, `rearEndHealth`, `seatNumber` are never read | kept |  | vehicles V8 | data_scripts |
| Q018 | entities | Script errors after loading (craft bench without recipes, bad sprite config, unknown skin import) stop the world; a bad skin definition removes the whole skin | kept |  | entity-components N6, xui-skins K3 | data_scripts |
| Q019 | lua | Some script-object getters raise argument errors that `pcall` cannot catch | kept |  | vehicles V31 | oracle dump skips them |
| Q020 | lua | The game's own error values and coroutine behaviour differ from stock Lua (about 13 probes) | kept |  | none yet (no Lua spec file; probes in [lua](../design/lua.md)) | probe battery |
| Q021 | render | Roofs and walls stay faded after the player moves away | candidate | `fix-<id>` (renderer) | render draw-order, visibility | screenshot pair |
| Q022 | render | Unseen squares stay black even with lighting off | candidate | `fix-<id>` | render lighting Li3, Li5 | screenshot pair |
| Q023 | render | Some sprites are one pixel off at an edge | candidate | `fix-<id>` | render projection | screenshot pair |
| Q024 | render | Sprites with no depth picture order badly | candidate | `fix-<id>` | render draw-order D1 | screenshot pair |
| Q025 | render | Unexplained window alpha targets (0.1, 0.308, 0.412) | candidate | `fix-<id>` | render draw-order A1 | screenshot pair |
| Q026 | vehicles, ragdolls | A corpse or ragdoll (zombie or player) pressed against a vehicle's tyre in a particular way launches the vehicle (and a player in it) into the air | introduced | `quirk-corpse-vehicle-launch` (run-time, server-wide; on in `faithful`, off in the owner's settings; the clean core does not have it; reproducible only if the physics allows, else `kept-gap`) | vehicles / ragdoll physics spec (not written) | needs an oracle scenario that reproduces it, then a faithful case and a fixed case |
| Q027 | animation, combat | Cancelling an attack animation at the right moment lets players swing faster than the normal rate (animation cancel) | introduced | `quirk-animation-cancel` (run-time setting, default on; off gives the clean timing). Owner will tune how it feels | combat and animation timing spec (not written) | oracle scenario measuring swing intervals with and without the cancel input, then a case for each setting |
| Q028 | scripts | Item, model, sound, trait, profession and ragdoll scripts drop a last entry with no trailing comma (timed actions: Q010) | kept |  | item-scripts 9, models M2, sounds S2, character-definitions C2, ragdolls G6 | data_items, data_scripts |
| Q029 | scripts | In item scripts `//` is not a comment: its text joins the next entry, usually making an unknown key and losing that entry | kept |  | item-scripts 3 | data_items (E1 A02) |
| Q030 | scripts, mods | A byte order mark at the start of a script file or a `mod.info` stays in the text, so the first block or first line is not recognised | kept |  | item-scripts 1, mods-layout I2 | data_items (E9), data_mods |
| Q031 | scripts | A block not closed before the end of a script file stops the reading of every later script file, in every mod | kept |  | item-scripts 12 | data_items (E4, E14) |
| Q032 | scripts | Key spelling is case-sensitive in evolved recipes, fixings and sounds, case-insensitive in items, timed actions and models, and exact lowercase in model attachments | kept |  | evolved-recipes E2, fixing F2, sounds S2, models M2 | data_scripts |
| Q033 | scripts | A later definition of an evolved recipe, timed action or sound that fails to read removes the whole script, earlier definitions included | kept |  | evolved-recipes E9, timed-actions T6, sounds S8 | none yet (source only) |
| Q034 | scripts | A craft recipe that fails to link, or that names a missing timed action, stops the world from loading | kept |  | craft-recipes V2, V6 | data_recipes (E17) |
| Q035 | scripts | A fluid with an unknown colour name, a poison with no effect, or a filter naming a missing fluid or category stops the world from loading | kept |  | fluids F4, F8, F9, item-derived-properties C5a | none yet (source only) |
| Q036 | scripts | The craft recipe keys `consumeOnFinish` and `requiresPlayer` are read and have no effect | kept |  | craft-recipes P2 | data_recipes |
| Q037 | scripts | In a craft recipe `SkillRequired` an entry of level 0 or less is left out; the other skill lists keep it | kept |  | craft-recipes P3 | data_recipes (E16 `ZzRecSkills`) |
| Q038 | appearance | The guid written inside a clothing item file is ignored; the guid table decides the identity | kept |  | clothing-outfits G3 | data_appearance (`ZzMismatch`) |
| Q039 | appearance | An outfit's top and pants texture lists are read but have no effect | kept |  | clothing-outfits O1 | data_appearance |
| Q040 | mods | A `mod.info` line is classified by the first key name found anywhere in it, so an earlier key hides a later one (`description=has name=inside` is a name line) | kept |  | mods-layout I1 | data_mods |
| Q041 | mods | `require=a, b` (a blank after the comma) counts as available but the mod is never enabled, because the blank-led id is not found (owner decision 2026-11-03: keep) | kept |  | mods-layout E2 | data_mods (`zzm_keys3`) |
| Q042 | mods | Two mod folders with one id, or two version folders with the same number, are resolved by the operating system's directory order (owner decision: the OS order cannot be reproduced; we use a defined order) | deviation | none (defined order: sorted by name, recorded) | mods-layout D3, V1 | none yet |
| Q043 | mods | In the active-mods file a `//` comment hides the rest of the file, because the lines are joined without breaks | kept |  | mods-layout E5 | none yet (source only) |
| Q044 | options | In the server sandbox file a Lua number 0 or 1 for a boolean option is rejected (all values are turned into text first, giving `0.0`) (owner decision: keep) | kept |  | sandbox-options F2 | data_options (E40a) |
| Q045 | options | The sandbox upgrade rule for files below version 6 (day length above 3 moves up one) has no effect (owner decision: keep) | kept |  | sandbox-options F5 | data_options (E40c, E40e) |
| Q046 | options | A mod sandbox option whose name has two dots is saved as invalid Lua, so the next server start fails (owner decision: fix, because keeping it corrupts a user's server) | fix-planned | `fix-sandbox-dotted-names` (write the saved file so it loads; run-time, server-side) | sandbox-options F8 | data_options (E43) |
| Q047 | options | A bad block in a mod's `sandbox-options.txt` ends the reading of that file; later options in it are lost | kept |  | sandbox-options M1 | data_options (E43x6 to E43x8) |
| Q048 | options | Reading the client options file turns `uncappedFPS=true` into false with frame rate 60, and forces two texture options false when the file version is below 8 | kept |  | client-options I3, I4 | data_options (E46) |
| Q049 | translations | A text lookup of a missing key that contains `%` raises an error instead of returning text | kept |  | translations X5 | data_translations (T3b) |
| Q050 | translations | In a stored text `%10` becomes argument 1 followed by the digit 0 (only the first digit is read) | kept |  | translations R4 | data_translations |
| Q051 | translations | A load error in one translation table leaves every later table empty, and Lua calling the loader under `pcall` sees success | kept |  | translations R5 | data_translations (T5) |
| Q052 | translations | Only the lookup that may return nothing removes `'` from a moveable's name; the other lookup keeps it (owner decision: keep the oracle behaviour; spec rule K3 corrected) | kept |  | translations K3 | data_translations (T3, T6) |
| Q053 | entities | The fourth sound parameter of a craft bench sound entry takes the text of the third | kept |  | entity-components C11 | data_scripts (E32) |
| Q054 | entities | Once a `single` face is read, later faces are ignored; a second definition of a sprite config keeps the first one's tile names | kept |  | entity-components C3 | data_scripts (E32 `ZzSpRepeat`) |
| Q055 | entities | A light source item value that contains `tags` anywhere is read as a tag list | kept |  | entity-components C3 | data_scripts (E32) |
| Q056 | scripts | A timed action's muscle strain part that names no body part is kept and still counts as a part | kept |  | timed-actions T3 | data_scripts (E26 `ZzTaOnlyUnknownPart`) |
| Q057 | maps | A building covered by a higher-priority folder's legacy cell is dropped, but its rooms stay in the cell's room count | kept |  | map-files W2 | map_files (E21) |
| Q058 | maps | The sandbox setting `Basement.SpawnFrequency` is shown but changes nothing | kept |  | map-extras B10 | none yet (source only) |
| Q059 | radio | The `Voices` element of radio data is read and ignored | kept |  | radio-data G3 | data_radio |
| Q060 | items | Creating the first runtime copy of a moveable item changes the weight of its script item | kept |  | item-derived-properties D22 | data_items (E12 W01 to W05) |
| Q061 | appearance | A hair or outfit chance list that cannot be read breaks the reading of the whole table | kept |  | hair-voice C2 | none yet (source only) |
| Q062 | protocol | The original client drops object mod data that arrives for an object whose tile is not loaded yet (owner decision: keep) | kept |  | packets-first-set P4.4 | none yet (capture cap12) |
| Q063 | render | The final screen pass blurs and shifts the whole picture by a sixth of a pixel (right and upper neighbours leak in with weight 1/6) because a smooth-filter routine is fed by a nearest-filtered texture; sprite edges gain a faint fringe and every seam is filled in | implemented (cargo feature only, no settings key yet) | `fix-final-pass-filter` (renderer; clean profile draws the colour curve without the filter) | render final-pass F2 | screenshot pair (faithful, fixed) from `r_sprites`; `check_final_pass.py` kernel fit; 2026-11-04: re-measured against the stock with `tools/sharpness.py` (the weight 1/6 stands, same-content regions at Laplacian ratio 0.98 to 1.00, `spec/render/final-pass.md` "Sharpness against the stock") |
| Q064 | erosion | The season day and season length (which set the grass and plant season split) are computed from a millisecond difference divided by a day with truncation in the machine's local time zone, so across the local spring-forward change a count is one day short; the dates of the season changes do not move. Same world, different host zone, other counts (Eastern 1993 spring 56, UTC 57). Decision 2026-11-03 (owner delegated): the clean core counts calendar days, equal to the original on a UTC host (33,238 of 33,238 dates); the host-zone effect is not reproduced | kept-gap (rare, nearly unnoticeable: only the few squares whose season split falls within a day's share of the day count differ; the default start 9 July is 86 of 142 in every zone) | none | erosion R44 | `check_calendar_days.py` on `cal_t3_UTC` (exact), `cal_t3` and the Europe and Sydney runs (gap measured: season length differs on 21, 15 and 18 percent of the dates of 1970 to 2060 in the Eastern, Berlin and Sydney zones, season day on 0.3 percent for Sydney only) |
| Q065 | erosion | The picture of a plant in spring or autumn is the next of the kind's eight pictures in a running cycle in placement order, not a function of the position: a placement asks the kind's list twice and shows the second answer, so successive placements of one kind show pictures 1, 3, 5, 7, 1, ... (9, 11, 13, 15 in autumn); the even pictures only appear after later changes. The same square can show another picture in another run or load order | implemented (introduced quirk; cheap: two counters per plant kind; the clean profile picks one of the pictures by position) | `quirk-erosion-plant-picture-cycle` (run-time switch `ErosionSwitches::plant_picture_cycle` in `pz-erosion`, implemented 2026-11-04, no settings key yet; on in `faithful`, off in `clean`: the picture is then chosen from the square's position alone) | erosion R38 | `check_plant_cycle.py` on the April and October dumps in dump visiting order (exact: 61 of 61 and 55 of 55 at clock 0, more at clock 100); the client survey differs from the dump by 38 and 28 plant squares because its load order differs; render world source (2026-11-04) runs the faithful profile, `render_scene` `[erosion_survey.apr]` and `.oct` count the 32 to 38 squares per survey that differ only in the plant picture number (limit 45) |
| Q066 | erosion | Single player draws every erosion choice from a per-world generator, one draw per choice in call order; a dedicated server, a client and any run with the static switch use a fixed 90 by 90 table instead. The original's solo layout therefore depends on the world seed. Decision 2026-11-03 (owner delegated): the engine uses the static table in every mode (deterministic, equal to the dedicated server and so to every golden); solo's generator is not reproduced | kept-gap (the distribution of plants, bushes and trees is the same; only which square gets which differs; reopen as `introduced` if a solo oracle run (R-erosion-solo) shows the draws can be reproduced) | none (the engine uses the table in every mode) | erosion R47 | source only; needs a solo oracle run (R-erosion-solo) |
| Q067 | spawn | A player's spawn point is drawn from the profession's point list without ever choosing the last point (a list of one or two points always gives the first) | introduced | `quirk-spawn-last-point` (run-time, server-side; on in `faithful`, off in `clean`; the clean core draws uniformly over all points) (owner delegated 2026-11-03) | map-extras S4 | E56 (602 draws, the last of 10 points never drawn); implemented 2026-11-04 in `pz-data` `maps/spawn_draw.rs` (`SpawnSwitches`), harness spawn_draw |
| Q068 | maps | A window placed on a square after a door stays after it: the cut flags that making a window adds to its sprite are not seen by the placement rule, which uses the flags of the tile definition | kept |  | map-files O6 | map_extras basement run E51 (chunks 851,653 and 850,655) |
| Q069 | tiles | A tileset name written twice in `seating.txt` (`location_restaurant_pileocrepe_01`) is found by the per-source lookup only in its first block; the merged lookup the game asks holds both | kept |  | tile-definitions C3 | E53 (companion probe, 8 tiles) |
| Q070 | render, assets | A single pixel of the wall behind shows through the top rail of the plastic chair (the upper right of the curved top rim, above the slats; owner's enlarged screenshot; visible in the original and in ours at the same place); **measured (2026-11-04, interior spec writer): the sprite's own pixel is opaque (171, 171, 158, alpha 255; sprite `furniture_seating_outdoor_01_16`, pixel (37, 8), screen (703, 308) in `r_doorway`); the hole is a pixel of alpha 0 in the chair's depth picture (`media/depthmaps/DEPTH_furniture_seating_outdoor_01.png`, cell of tile 16, pixel (63, 148)), which the game does not draw at all, so the wall behind shows (stock pixel (96, 73, 47))**; a content defect of the original's art, reproduced for free by reading the depth picture as `draw-order.md` D2 says (alpha 0 is not drawn). The fix must therefore look for depth-picture holes (a pixel opaque in the sprite with alpha 0 in the depth picture, surrounded by drawn depth pixels), not for sprite pixels Owner (2026-11-04): it is like that in the original, so this is a quality-of-life fix, and the fix should cover other stray-pixel defects like it, not only this chair. | fix-planned | `fix-sprite-strays` (client-local run-time setting; default on (cosmetic); off in `faithful`, which every parity harness and heatmap forces; patches stray opaque or transparent pixels of sprite art when the atlas is built, by a detection rule, not a stored pixel list) | render objects T5 | r_doorway chair crop (stock and ours show the same pixel) |
| Q071 | lua | After a failed overloaded call, a later failed single-signature call can leave stale failure state that makes the next calls with the same parameter count fail with the earlier message, though their arguments are valid; the number grows with each earlier failure | kept-gap |  | lua-java-bridge E8 | oracle b05 (rare; needs an argument error after an overload failure) |
| Q072 | lua | Static constants of int, long, float and similar types are Java values (userdata) in the class table, not Lua numbers: they print as numbers but fail `==` against a number, arithmetic and `tonumber`; only double, boolean and text constants are plain Lua values | kept |  | lua-java-bridge V12 | oracle b04, b07, b08 |
| Q073 | lua | An exception thrown inside a Java method called from Lua is logged and swallowed: the call returns no values and `pcall` reports success (argument errors do raise); constructors raise | kept |  | lua-java-bridge E3, E4 | oracle b01, b04, b06, b11 |
| Q074 | lua | A static function or constructor with no parameters ignores a single extra argument (`Vector2.new(5)`, `isServer(1)`), but two extra fail | kept |  | lua-java-bridge C5 | oracle b11 |
| Q075 | lua | Among overloads with the same parameter count (numeric widths), the one that runs is decided by the Java runtime's method listing order, not by the argument types (`Math.max(1,2.5)` is 2, `Math.abs(0.1)` is `0.10000000149011612`) | candidate |  | lua-java-bridge O6 | oracle b10 (game classes not measured) |
| Q076 | render | Closed west-edge doors drawn from a model are brighter than their flat sprite (+25 to +28 of 255 luma, additive, and not a shifted copy of the sprite), closed north-edge doors equal the sprite; the `r_doorway` door is 17 percent darker in our frame (206.9 stock, 171.8 ours over x 595 to 628, y 330 to 395); the cause of the extra brightness is not known (the model shader's ambient is full with the lighting off). Owner argues the darker door matches the brick beside it; the measurement is that the stock door exceeds its own sprite's colour while siding and brick agree within 1 | candidate | none yet (a clean version draws the sprite only: the darker door) | render objects D2, D3 | r_doorway door patch, closed west doors of the `r_int_*` scenes |
| Q077 | net | The server accepts any position a client reports (jumps of 400 tiles in one update, 5 times walking speed) and sends no correction | candidate |  | simulation-ownership P1 | oracle ownership phase player |
| Q078 | render | A fence or free-standing wall is cut along the whole length of its run inside its chunk when the player is 1 to 6 squares north (west) of it, whatever the x (y) of the player: a fence five squares away at the far end of a chunk row lowers too (cut-away walls C5) | candidate |  | cutaway C5 | `r_cut_a_3` fence row y = 9390 |
| Q079 | render | The cut-away flags are only worked out for chunks whose picture reaches the window (with about 32 pixels sideways and 320 above); walls of chunks just outside keep the older state, so a wall at the screen edge can pop when the camera scrolls | candidate |  | cutaway C4b | `r_cutout_s1r` against `r_cutout_w2` |
| Q080 | render | A door's picture and a window's picture on a cut wall are see-through at once but a window's alpha value fades by 0.07 m up and 0.02 m down per frame, and roof pieces drop from 1 to 0.05 slowly and come back in one frame; an object that is not drawn keeps its old alpha (the old golden's roof at 0.06) | candidate |  | cutaway C16 | `fade-g1` |
| Q081 | render | Edge and shadow handling: our renderer's alpha edges, shadows and sub-pixel sampling look cleaner than the original's (owner, 2026-11-04: much better, only noticeable side by side, flipping back and forth); the original's version has more aliasing at sprite edges and blends shadows differently. What exactly the original does is not yet characterised, so the parity renderer cannot reproduce it, and every heatmap shows the difference as noise | candidate | `fix-sampling-quality` (cosmetic, client-local, leaf namespace `faithful.render.sampling`: on in `faithful-cosmetic`, the player default; off in `faithful`, which every heatmap and parity harness forces) | render final-pass.md, draw-order.md (to extend after the characterisation) | render_scene on both settings: the faithful setting must match stock edges, the quality setting is checked only by a no-regression test |

## Known gaps in this table

Grep sweep of `spec/` done 2026-11-03 (data, protocol, render, oracle notes, QUESTIONS.md): Q028 to Q062 added, rule ids
filled for Q009 to Q020, and `(quirk Q###)` added next to the rules of Q001 to Q062 that have a spec. Still missing:
Q021 and Q023 have no exact rule id yet; Q020 has no Lua spec file; Q026 and Q027 have no spec yet; and everything from
the zombie, combat and body systems that does not exist yet. Later sweeps repeat the grep for new specs.
Count at 2026-11-03: 62 rows (51 kept, 2 deviation, 2 fix-planned, 2 introduced, 5 candidate), 0 patches built. 2026-11-04 spec pass (basements, spawn draw, companion files): Q064 to Q069 added (5 kept, 1 candidate).

## Community bug list (planned, owner)

The owner will collect bugs the community has found and add them here later. For each one the question is the same:
is it part of the faithful behaviour (then it is a `kept` quirk, and if our implementation does not reproduce it
naturally we add it on purpose), or is it only annoying and not faithful in any real sense (then it is a `fix` behind its
own switch)? Source for each row: where the community reported it (link or name), plus a scene or scenario that
reproduces it. Rows get ids `Q###` like any other; nothing here is decided until the owner sets the status.

Note on `introduced`: our implementation is clean room and built from specs, so it will not share the original's accidents
(timing windows left by its state machines, order-of-update effects). Players may depend on some of them. Each one found
is measured with the oracle, written as a rule in the spec, and added deliberately. Expect more of these in combat,
animation and movement, and treat a missing one as a parity bug.
