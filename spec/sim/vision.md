# Vision in the simulation: what the server computes, what only the client does, and the crate boundary

Ledger ids: sim.vision.server.001, sim.vision.crate.001 (see `spec/ledger/render.tsv` for the client rules)
Tier: the client rules are in `spec/render/vision.md` (measured). The server rules below were source only (class E read); since 2026-11-07 S2 and S3(a) are measured (scene S1 below, run `vis-g4`), S3(b), S3(c) and S4 stay `unconfirmed`.
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Owner decision 2026-11-04: ONE shared vision implementation in the sim layer (cone, circle, line of sight, seen memory); fog of war, the cut-away flags and later zombie senses read
its results, render only draws.

## Behaviour: who computes what

S1. **Client (and single player): the full set.** Per local player and level: could-see, can-see and seen per square, the cone value and its smoothing, the circle, the seen memory
    (`spec/render/vision.md` V10 to V22). Measured.
S2. **Dedicated server: could-see only, per player, no cone, no circle, no memory.** (class E read; measured 2026-11-07 for the first and last parts: the server's own flags for the connected player over the 29 by 29 box in three scenes have the could-see flag for 111, 344 and 672 squares
    (the client: 105, 308 and 673), and the can-see flag for only 1, 9 and 2 squares (the client: 31, 148, 384), so the server computes no cone; the 96 by 96 size and the recalculation rule are still source only.) For every connected player the server keeps a block of 96 by 96 squares
    centred on the player's square (48 to each side) and the levels round the player's level, with one flag per square: could the player see that square if he turned (the line rule only,
    V12 of the client spec without the cone). The block is recalculated on a separate thread, only when the player's square or level changed since the last time (a player who stands still is not
    recalculated, so objects that change state (a door opening) while he stands still change the block only at his next step), and only when the server's map is not being loaded. The flag is read for a
    thing standing on a square: the square is looked up in the block; a square outside the block is not seen. The server's can-see equals could-see for what it hides from the client (players
    behind a wall), `unconfirmed`: a player hidden by the option "hide players behind you" uses the client's can-see on the client side.
S3. Differences of the server's line rule from the client's (class E read; (a) measured 2026-11-07): (a) a diagonal step is tested from one side only on the server and from both sides on the client
    (so the server's block is slightly more permissive at corners). Measured on the server and client flags of `r_cut_a_1`, `r_cutout_s1`, `r_light_N` (`tests/oracle/vision/check_server_sight.py vis-g4`): the server sets 7, 40 and 2 could-see squares the client does not (rows of squares along
    diagonals through window and wall ends) and misses 1, 4 and 3; the reference model with the one-sided diagonal test (`DIAG_MODE b` of `model.py`) reproduces the server's flags exactly in the house scene (0 differences of 841) and in the open scene (1), and with 26 differences in the third scene, against 8, 17 and 3 for the client with the two-sided test and 0, 45 and 2 for the server flags against the two-sided test.
    So the server's rule is the client's reference rule with the diagonal test from one side only; (b) both start from the target square and walk towards the player's own square, as the client's reference rule V12 does; (c) the cone is
    not applied to the flag on the server (it is the line rule alone, on the client the line rule alone too: `could-see` has no cone on either side).
S4. Users of the server's flag (class E read): a moving thing (player, zombie, animal) is shown to a player when its square is could-see for that player or the thing is within the player's
    near circle radius and could-see; on the server the can-see used there equals could-see. Room exploration marks (client spec V20) are set on the server for non-ghost players.
S5. Zombie senses are outside this file (the rules of seeing and hearing live with the zombie spec); what they need from vision is a function `line_clear(from, to, level) -> Blocked | Clear | ClearThroughWindow |
    ClearThroughOpenDoor | ClearThroughClosedDoor`, the same as the Lua-visible `LosUtil.lineClear(cell, x0, y0, z0, x1, y1, z1, ignoreDoors)`; its result for the player's flags is
    given by V12 up to the boundary squares.

## Which parts are client only

- The cone value and the circle radius, their smoothing, the facing, and the can-see flag: client (no server equivalent).
- The seen memory: client (saved in single player only).
- The drawing: black, dim, the edge gradient: client (lighting).
- The polygon of the client (a continuous visibility region drawn on the screen from the player's exact position): client, and not visible in the oracle runs (`vision.md` V21).
- Server: could-see per player in a 96 by 96 block (S2), the room exploration marks, `LosUtil.lineClear` for any Lua caller.

## Crate boundary (proposal, for the implementer and for `docs/design/architecture.md`)

New crate `pz-vision`, in the simulation layer, depends on `pz-core` and on the `WorldView` trait of `pz-world` (read only), and has no dependency on render, light or zombies. Consumers: `pz-light`
(the edge gradient and the seen flag of a square), `pz-zombies` (`line_clear`), the server's player visibility, and the render crates (fog of war, cut-away flags). Check against
`xtask allowed.rs` before adding the edge `pz-light -> pz-vision`.

Inputs from the world view (all read only, per square on a level):
- existence of the square; flags of its objects: `collideN`, `collideW`, `transparentN`, `transparentW`, `doorN`, `doorW`, `solid`, `blocksight`, `trans`, `solidfloor`, `transparentFloor`,
  `noStart`, `exterior`, elevated floor (stairs);
- special objects on its edges: doors (north or west, open, glass `doorTrans`, garage), windows (always see-through), curtains (side, closed), barricades (side, strength), player-built doors and windows;
  trees whose square blocks sight;
- the room and building of the square (for the explored mark) and `isOutside`;
- the player (or any viewer): position (x, y exact, level), look direction (angle), stats (tiredness, intoxication, moodle levels for drunk and panic), traits (Eagle Eyed, Night Vision, Keen Hearing,
  Hard of Hearing, Deaf, Short Sighted), worn items' vision and hearing factors, in a vehicle (seated, driver, speed sign, headlights), aiming or looking, ghost mode, dead or reanimated view;
- the climate share of daylight and night, and the brightness of the square under the viewer and of the square in front (from `pz-light`: a cycle between the two crates, resolved by passing
  the brightness in as a parameter of `update`, not by a dependency);
- the seen memory per square and viewer (loaded from `pz-save` chunk files in single player).

Outputs (per viewer, per level, per frame or per change of the viewer's square, as the user of the data wants):
- `could_see(square) -> bool`, `can_see(square) -> bool`, `seen(square) -> bool` (bit sets over the loaded squares);
- `cone_degrees`, `circle_radius` (the smoothed values, V16 to V18), the look angle, so that render and light can draw from them;
- `line_clear(from, to, level) -> LineResult` for any pair (zombies, shooting tests, Lua `LosUtil.lineClear`);
- the changes of the seen memory per chunk for `pz-save` (save in single player, nothing on a server);
- the explored rooms (events for the loot and meta systems).

The server uses the same functions with the server rules S2 (could-see only, 96 by 96 block, recalculated when the player's square changes).

## Open questions and scenes to capture

- S-scene S1: done 2026-11-07 with the screenshot oracle's own scratch server instead of a protocol bot: the client mod asks the server half (command `sight`, scene key `server_sight`) for `isCouldSee` and `isCanSee` of the connected player's box, in the same frame as the client's own flags
  (scenes `r_vis_srv_a`, `_b`, `_c` = `r_cut_a_1`, `r_cutout_s1`, `r_light_N`). Open: a second player on the server (a bot) at a different place to see that the block is per player; the 96 squares reach (the box is 29); whether a player who stands still keeps stale flags after a door changes.
- Zombie sight: the zombies' own sight and hearing rules (zombie spec) are not measured here.
- Hearing circle uses sound sources, not vision: see the zombie spec.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:isCanSee(playerIndex)`, `isCouldSee(playerIndex)`, `getSeen(playerIndex)`, `IsoGridSquare:getVisionMatrix(dx, dy, dz)`, `LosUtil.lineClear(cell, x0, y0, z0, x1, y1, z1, ignoreDoors)`, `IsoPlayer:isSeeEveryone()`, `setCanSeeAll(bool)`.

## Harness

`tests/oracle/vision/check_vision.py` (client flags, 36 scenes plus the third-pass scenes) and `tests/oracle/render/check_cutaway.py RUN --sight corner_low` (the cut flags with this rule's could-see). The server harness is `tests/oracle/vision/check_server_sight.py RUN` (scene S1 above).
