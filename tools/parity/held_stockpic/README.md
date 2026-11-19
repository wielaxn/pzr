# Harness held_stockpic

A stock picture of a character with items in its hands, on its belt and back, or worn as a bag, against ours, by numbers (ledger rows `render.held.models.001`, `render.held.placement.001`,
`render.held.override.001`, `render.held.attached.001`, `render.held.bags.001`; queue task WPN-6, ANIM-HELD tasks B3 to B5). Tier `free`: the gate is the stock's own spread between two takes of a
state, **not parity** of the pixels. The method is that of `tools/parity/wear_stockpic` (its `compare.py` supplies the body mask and the measures).

```
stock:   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label held_pics \
           --script tests/oracle/player_motion/held_pics_suite.lua --seconds 5400      # about 40 minutes plus the client lock; result in .local/motion/held_pics-<id>/shots
ours:    python3 tools/parity/held_stockpic/capture_ours.py [--state NAME ...] [--repeat] [--out DIR] [--lock-wait S]   # the real window on a private Xvfb, `-nosound`, under the client lock
compare: python3 tools/parity/held_stockpic/compare.py [--stock RUN] [--ours DIR] [--report-only] [--json FILE]
check:   python3 tools/parity/held_stockpic/compare.py --self-test
runner:  python3 tools/parity.py run held_stockpic
```

## What both sides do

The same state through the same Lua calls (`tests/oracle/player_motion/held_items.lua` states on the stock; `tests/oracle/ui/held_game_driver.lua` has the same list for ours): the hands
cleared, then the items put in (`setPrimaryHandItem`, `setSecondaryHandItem`, `setAttachedItem`, `setWornItem`), zoom 0.5 (the body about 250 pixels tall), the player in the middle of the
1280 by 720 window, noon, no interface. The states with an `act_` name queue the shipped timed action (eat, drink, pills, read, equip) and take the picture 40 updates into it (ours pauses the game
there), so the hand models of the action's override are what is compared. The stock stands on the gravel road and ours in the kitchen of its new game: the two sides have different backgrounds, so
the body is only ever compared as the pixels that differ from the frame without the body (the stock's twin picture with the player hidden, ours `nobody.png` of a launch with the body's drawing
off) on a flat grey.

## What it measures (`compare.py`)

Per state and facing (SE, NW): the numbers of `wear_stockpic` (area, overlap `iou`, best shift, centroid, mean colour, RMSE, SSIM, changed share) on the body over the body box, and for what the hands
add the `extra` of the state: the body's pixels outside the bare character's mask grown by 6 pixels (the arm's pose change is left out): its area on both sides and its overlap. The stock's spread
is the same measures between the stock's two takes of each state of `[repeat]` (`_r2` files), the worst pair; a row is `within` when no measure is worse than that. `[limits.<state>]` of
`scenario.toml` may hold ceilings. Sheets (stock | ours | difference) go under `.local/renders/held` (never committed).

## Known limits

See the section "Held items" of `docs/parity/oracle.md` for the numbers of the first run, what differs and what was not measured.
