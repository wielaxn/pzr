# Player versus player: safety, hit acceptance, damage, logs, death, medical packets and the small combat packets

Ledger ids: net.packet.022.player-death, net.packet.023.change-safety, net.packet.024, net.packet.025, net.packet.052, net.packet.053.zombie-death, net.packet.054, net.packet.056, net.packet.057, net.packet.089, net.packet.152 to net.packet.166, net.packet.173 to net.packet.176, net.packet.195.sync-non-pvp-zone, net.packet.229.pvp-events, net.packet.298.body-part-sync, mp.people.pvp.001 to mp.people.pvp.011
Tier: exact (rules and layouts), statistical (damage)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/pvp.md"
Run ids: `V-run` = 20261108T041028Z-3726cc (safety, hits, zones, log, body-part sync); `D-run` = 20261108T042547Z-c3fcb6 (the death run of `tools/oracle/mp_people_death.py`).

Evidence: bot runs on the stock dedicated server (tool `tools/oracle/mp_people_pvp.py`, results `.local/golden/multiplayer/people/pvp-*.jsonl`, run id `V-run`; the tool runs a debug server so rejected hits are logged and dropped without a kick), the older combat runs listed in
[simulation-ownership](simulation-ownership.md) "Runs" and the captures in `.local/captures/net-*` (death and attachment packets: `python3 tools/oracle/mp_people_scan.py`). Codecs: `tools/protocol/mp_codecs/people.py`. Wire layouts of 152 and 159 and the anti-cheat limits are in
[packets-second-set](packets-second-set.md) C1 to C4 and [anti-cheat](anti-cheat.md) H1 to H8, not repeated. Rules marked **source only** were read from the decompiled game (class E) and not observed. Primitive types: [game-packet-envelope](game-packet-envelope.md) E2 to E4. Faction data: [factions-safehouses](factions-safehouses.md). Player state pushes 167 to 172: [sync-player](sync-player.md). Roles and capabilities: [admin-tools](admin-tools.md).

## Behaviour

Player-versus-player combat is switched by the server option `PVP`. Between players there is a "safety" switch per player: with it on a player cannot hurt, and (when the other side also has safety on) cannot be hurt by, other players. Switching safety has delays (a toggle timer, a cooldown after attacking).
Areas can be marked "non-PvP". An attacker's client plays the attack and reports it (152). The server decides: it checks the report, rolls the hit itself, computes the damage with its own formula, applies it to the victim's body, relays the report (with the server's numbers) to nearby clients, and pushes the victim's health back to the victim. Zombie and animal attacks on players are reported by the owner of the attacker (159, 160, 161) and applied the same way.
Staff can watch recent player-to-player hits and kills in a log. When a player dies the server tells nearby clients (22); the dead player starts again with a new character.

## Rules

### Options

| Option | Default | Effect |
|---|---|---|
| `PVP` | true | Master switch. Off: all hits between players are refused, every safety is forced on, and nobody can toggle it. |
| `SafetySystem` | true | On: the safety switch exists, with timers. Off: every safety is forced off, toggling does nothing; player-versus-player hits are allowed (subject to the rest). |
| `ShowSafety` | true | Client display of the safety state of others (client behaviour). |
| `SafetyToggleTimer` | 2 (0 to 1000) | Seconds a toggle takes. 0 is treated as one tenth of a millisecond. |
| `SafetyCooldownTimer` | 3 (0 to 1000) | Seconds added to an attacker's cooldown per player-versus-player hit, and seconds added to a disconnecting attacker's delay. |
| `SafetyDisconnectDelay` | 60 (0 to 60) | A player who disconnects while his safety toggle or cooldown is running stays in the world for this many x 2 seconds (default 120 s); 0 disables the delay. |
| `PVPMeleeDamageModifier` | 30 (0 to 500) | Multiplier for melee damage to players. |
| `PVPFirearmDamageModifier` | 50 (0 to 500) | Multiplier for ranged damage to players. |
| `PVPMeleeWhileHitReaction` | false | Whether a player who is in a hit reaction can be hit again by melee. |
| `PVPLogToolChat`, `PVPLogToolFile` | true, true | Where the PvP log lines go (P8). |
| `AnnounceDeath`, `AnnounceAnimalDeath` | false | Death announcements in the server chat (P8). |
| `AntiCheatSafety`, `AntiCheatHit` | 2, 2 | Action for a refused PvP hit report (kick at the first safety violation, at the second hit-range violation; [anti-cheat](anti-cheat.md) K). |
| `DropOffWhiteListAfterDeath` | false | A dead player is removed from the white list. |
| `KnockedDownAllowed`, `PlayerBumpPlayer`, `SneakModeHideFromOtherPlayers`, `HidePlayersBehindYou` | false, false, true, true | Related behaviour switches; see the character spec. |

Several of these can be changed on a running server with the console command `changeoption <name> <value>`; the safety options take effect at once (P1.5).

### Safety switch (P1; packet 23)

Layout 23 (both directions, reliable, priority high, channel 0): player (i16: local index from a client, online id from the server), enabled (bool), last (bool), cooldown (f32 seconds), toggle (f32 seconds). 12 bytes. **Oracle**: 28 genuine server packets decode and re-encode in the capture `net-20261105T002310Z-50b029`; the join packets of `V-run`.

- **P1.1 State.** A new character has safety enabled, "last" true, cooldown 0, toggle 0 (**oracle** `V-run`, `state0`). The server holds the state; the client's own copy is overwritten by every 23 it gets for its own player. The server sends **no** 23 when a player joins: the join packet burst of four bots contained none (**oracle** `V-run`, `safety_at_join`), so a client starts from its own default (enabled)
  and learns changes only from later 23 packets. A reconnecting player gets his stored enabled flag and cooldown back inside the server (stored when he left or entered a zone), but the client is not told by a 23 at login.
- **P1.2 Toggle request.** The client sends 23 for its own player (the values it carries are ignored; only the player field counts). The server acts only when toggling is allowed: `PVP` is on, the player's square is in no non-PvP zone, and, when `SafetySystem` is on, both the cooldown and the toggle timer are 0. Otherwise it is ignored with no answer.
  A refused request is also silent when the player field names a player that is not the sender's own.
- **P1.3 Effect of a toggle.** The toggle timer starts at `SafetyToggleTimer` seconds; "last" takes the old enabled value. If safety was on it turns off **at once** (enabled false); if it was off it stays off until the timer ends, then turns on (the server flips it when the timer reaches 0, and sends no packet at that moment; clients run the same timer).
  The server sends the new state (23) to **every connected client** (not only near ones), the sender included, immediately (**oracle** `V-run`: one 23 with enabled 0, last 1, cooldown 0.0, toggle 2.0 to ann, bob, cat and admin). So switching safety off is instant and switching on takes `SafetyToggleTimer` seconds (**oracle**: 0.3 s after the toggle the server state was enabled false, toggle 1.60;
  a second toggle sent after the first timer had ended gave `enabled 0, last 0, toggle 2.0`, and 2.2 s later the server state was enabled true). While the toggle timer runs no new toggle is accepted. **Oracle** `V-run`, `toggle_*` events.
- **P1.4 Cooldown.** When a player with safety off hits another player (a player-hit report that targets a player, not a zombie), the server adds `SafetyCooldownTimer` seconds to the attacker's cooldown (it adds to the remaining value, so quick repeated hits accumulate: 3 hits give 9 s) and sends 23 to everyone. The cooldown counts down in real seconds (only outside non-PvP zones; while the toggle timer is running the cooldown does not run).
  While the cooldown is above 0 the attacker cannot toggle safety. **Oracle** `V-run` (`after_hit_state`, `toggle_during_cooldown`, `cooldown_accumulates`).
- **P1.5 Option changes.** The console command `changeoption <name> <value>` changes an option in memory and has **no** side effect on the safeties: after `changeoption PVP false` no 23 was sent and the players' safety values stayed (**oracle** `V-run`, `option_pvp_false`, `option_safetysystem_false`: states unchanged, 0 packets of type 23); hits then follow the new option (P3 b: `server pvp is disabled`; with `SafetySystem` false a hit between players with
  both safeties off is accepted, loss 30.0). The forcing happens when the options are **reloaded** (console `reloadoptions`, or the reload-options packet from a staff client): if `PVP` is off every online player's safety is forced to enabled true, last false, timers 0, and 23 is sent for each player to everybody; if `PVP` is on and `SafetySystem` is off every safety is forced to enabled false, last false, timers 0 and 23 is sent
  for each player to everybody (**source only**: the reload was not run). Nothing is restored when the option is switched back.
  With `SafetySystem` off a toggle request is still accepted at any time: the server answered with enabled 0, last 0, cooldown unchanged, toggle 2.0 (**oracle** `toggle_with_safetysystem_false`).
- **P1.6 Non-PvP zones.** When a player's square enters a non-PvP zone the server stores the player's safety (enabled and cooldown), sets nothing else and sends the state (23) to everyone; when he leaves the zone it restores the stored enabled flag and cooldown and sends 23 again. Inside a zone the safety timers do not count down. Hits are refused as in P3.
- **P1.7 Delayed disconnect.** A player who disconnects while cooldown + toggle > 0 (so shortly after attacking or toggling) stays in the world, frozen and not moving, for `SafetyDisconnectDelay` x 2 seconds; each player-versus-player hit on him in that time adds `SafetyCooldownTimer` seconds to the wait; if he is killed in that time the server finishes the disconnect at once. (**source only**: the connection is closed from the client side but the player object stays until the delay ends.)
- **P1.8 Log.** Each toggle, store, restore and clear is written to the PvP log (P8) as `Safety: "<name>" <set|store|restore|clear> <enabled>`.

### Which hits on a player are accepted (P3; packet 152 target type 157, 164 and 165)

For a hit report whose target is a player the server runs these checks in this order. The first that fails drops that report (the other reports of the same packet continue); an empty report list is relayed to near clients for rejected hits ([packets-second-set](packets-second-set.md) C3). The rejected report counts as a violation of the family named, except where marked "skip".

1. consistency: the attacker is the sender's own player and the weapon is in his inventory or is his bare hands; the target is an online player and is alive (no counter; [anti-cheat](anti-cheat.md) K7).
2. long distance (family hit, limit 2), weapon (hit, limit 2) ([anti-cheat](anti-cheat.md) H1, H2, H3).
3. **Safety family (limit 1)**, in this order:
   a. the target is in god mode: refused ("target is in god-mode");
   b. `PVP` is off: refused ("server pvp is disabled");
   c. attacker and target are in the same faction: a non-melee weapon is refused ("only melee pvp is allowed for faction members"); a melee weapon is refused unless the attacker or the target has switched "faction PvP" on ([factions-safehouses](factions-safehouses.md) F9);
   d. `SafetySystem` is on and **both** attacker and target have safety enabled: refused ("pvp is disabled by players"). If only one side has safety on, the hit is accepted. **Oracle** `V-run`: attacker on / target on refused (server log `Anti-cheat="Safety" ... reason="pvp is disabled by players" counter=1/1 action="Kick"`, victim health unchanged); attacker on / target off accepted (loss 10.0);
   attacker off / target on accepted (loss 20.0 twice); both off accepted (loss 20.0).
   e. the attacker stands in a non-PvP zone: if his safety change is "delayed" (within 1.5 s of entering or leaving a zone) the hit is refused with a violation ("wielder is in non-pvp zone"); otherwise it is refused silently (skip, no counter);
   f. the target stands in a non-PvP zone: the same two cases ("target is in non-pvp zone" / skip).
   **Oracle** `V-run`, `hit` events (health change per case); the reason strings are the ones in the server's anti-cheat log lines.
4. The hit is rolled and applied (P4). A vehicle hit on a player (165) goes through the short-distance family (10 tiles), the safety family above and the vehicle family (the vehicle must have a driver who is the attacker; **source only**).
- **P3.0 Refused hits are announced to staff.** Every anti-cheat log line (also those of debug mode) is written to the server log and posted to the admin chat (273, chat 4) for the members of the admin chat (**oracle** `V-run`: the admin bot received a 273 for each refused or logged hit event).
- **P3.1 On a normal server a safety-family violation kicks the sender** (limit 1, action `AntiCheatSafety` = 2). A stock client never sends such a hit: it plays the attack against a protected player as a miss, and attacks with firearms are aimed only when allowed by the client's own copy of the same rules (client behaviour).
- **P3.2 Friendly fire** is therefore: members of one faction can hit each other with melee weapons only if one of them has opted in, never with ranged weapons; players of the same safehouse have no special rule; a zombie's or animal's hit never touches the safety.
- **P3.3 Zombies and the safety:** zombies attack regardless of safety.

### Damage to a player (P4)

- **P4.1 The server rolls and computes.** For a hit on a player the client's `damage` field and its hit roll are ignored; the server rolls whether the hit lands, which body region, and the damage ([simulation-ownership](simulation-ownership.md) D4). A hit lands for melee at melee range in 14 of 14 reports of the older run; the victim's overall health fell by 28.2 on average (10.0 to 40.0) with the default modifier and a baseball bat. In `V-run` (claimed damage 10.0 every time) the losses were 20.0, 20.0, 20.0 and 10.0 (4 hits, default modifier);
  the overall-health loss comes in steps of about 5 or 10 points because the damage lands on one body part whose share of the overall health is fixed.
- **P4.2 Formula (source only for the pieces, oracle for the scaling).** The damage applied to the chosen body part is a random draw between the weapon's minimum and maximum damage times 15; times 4 for a head or neck hit; times 2 for the upper torso; then times `PVPFirearmDamageModifier` for ranged weapons or `PVPMeleeDamageModifier` for the others (the server only); then the body-part rules (armour, wound type, pain) of the character spec.
  Changing `PVPMeleeDamageModifier` at run time (console `changeoption`) takes effect at once. Mean overall-health loss of 6 hits per setting with a baseball bat (`V-run`, `damage_modifier`): modifier 0: 0.04 (every loss at most 0.12, i.e. none); 15: 29.2 (20.0 to 40.0); 30: 23.3 (10.0 to 30.0); 60: 43.3 (20.0 to 70.0).
  The loss grows with the modifier but is not proportional (the part damage is capped by the part's remaining health and the region draw is random), so the check must be statistical: modifier 0 gives no loss; modifier 60 gives clearly more than modifier 15.
- **P4.3 Knockdown and reaction.** The relay tells the victim's client to play the hit reaction (the "hit reaction" strings of the report) and the fall position/direction (the server puts the victim's own real position into the fall). A second melee hit while the victim is still in the hit reaction is ignored unless `PVPMeleeWhileHitReaction`.
- **P4.4 Experience** for the hit is awarded on the server (`OnWeaponHitXp`) for non-ignored hits.
- **P4.5 What the attacker gets back.** For ranged weapons the server counts per packet: bullets that rolled to hit, bullets that missed, damage ignored; after the packet it sends the sender 176 (three f32: chance-hit, chance-missed, damage-ignored, summed over the packet; sent only when the counts are not all zero; the client adds each positive value to its combat statistics).
- **P4.6 Empty shot (174).** When an aimed firearm is fired with no round, the client sends 174 (player local index, i16); the server sends 174 (player online id) to nearby clients except the sender, whose clients play the dry-fire click. Unreliable, channel 5.
- **P4.7 Attack collision check (173).** After each attack swing the client sends 173: player (local, i16), weapon item id (i32), number of targets hit (i32), flags (i16: 1 aim at floor, 2 shove). The server sets the player's aim-at-floor and shove flags, wears the weapon (endurance) and adds muscle strain for the number of hits. No answer. (**source only**.)

### What the victim and a bystander receive (P5)

- **P5.1 Attacker's client:** receives no 152 for its own report. After an accepted player-versus-player hit it receives the new safety state 23 (cooldown raised, P1.4) and, within a second, its own periodic health pushes. For ranged weapons it also receives 176 (P4.5).
- **P5.2 Everyone near the attacker except the attacker** gets the (modified) 152 ([packets-second-set](packets-second-set.md) C3), the victim included; a refused report is relayed too, as the empty report (**oracle** `V-run`: bob at 1.2 tiles and cat at 5 tiles received 152 for every accepted and every refused report). "Near" is the connection's relevance range around the attacker's position ([replication spec](replication.md)).
  Counted over the 1.4 s after an accepted hit (`V-run`, `hit` events), **bob (the victim)** received 152 x1, 23 x1, 167 x2, 170 x2, 168, 169, 171; **cat (a bystander, 5 tiles away)** received 152 x1, 23 x1, 167 x1, 170 x1, 168, 169, 171; so the victim gets one extra player-damage (167) and one extra injuries (170) push for himself, while the periodic state packets (168 to 171) go to everyone near.
- **P5.3 Everybody** (all fully connected clients, near or not) gets the new safety state (23) of the attacker after a hit (P1.4) and the zone-entry/exit safety states (P1.6). Staff with the PvP-log capability also get 229 and a 273 line in the admin chat for each accepted hit (P8).
- **P5.4 Bite and scratch reports from zombies (159)** are relayed unchanged to near clients ([packets-second-set](packets-second-set.md) C4) and applied by the server.

### Zones where PvP is off (P6; packet 195)

Layout 195 (both directions, reliable, priority high): zone x, y, x2, y2 (i32 each, tile coordinates; x2 and y2 exclusive), size (i32; the sender computes `|x - x2 + y - y2|`, an odd formula that is not a count of tiles), title (string), remove (bool). The same bytes as a zone save inside 110.

- **P6.1 Create or remove.** Only a connection whose role has the capability "set up non-PvP zones" may send 195 (others: capability violation). The title must not be empty (dropped otherwise). The server adds the zone to its list (a zone with a title that already exists is not added twice; remove deletes all zones with that title) and relays 195 to all other fully connected clients.
  Coordinates are used as sent (the creating client orders them so that x <= x2 and y <= y2). **Oracle** `V-run`, `zone_*` events.
- **P6.2 A square is in a zone** when `x <= tile x < x2` and `y <= tile y < y2` for any zone, on every floor. The first zone in the list that contains the square counts.
- **P6.3 Effects.** Hits involving a player in a zone are refused (P3 e and f); the safety switch cannot be toggled there and does not count down (P1.2, P1.6); the client draws the zone for staff.
- **P6.4 Late joiners** get the zone list in 110 ([factions-safehouses](factions-safehouses.md) S0.4). Zones are saved with the world.

### The PvP log (P8; packet 229)

- **P8.1 What is logged.** Each accepted player-versus-player melee/ranged hit: line `Combat: "<attacker>" hit "<target>" "<weapon display name>" <damage as a decimal with 6 digits>` (observed: `Combat: "ann" hit "bob" "Baseball Bat" 0.066045`) (to the admin chat as a server-style line when `PVPLogToolChat`, to the `pvp` log file with coordinates when `PVPLogToolFile`); each kill: `Kill: "<killer>" killed "<victim>"` (admin chat / file; and, when `AnnounceDeath`, to the server chat for everybody; for animals when `AnnounceAnimalDeath`);
  each safety event (P1.8). Vehicle hits on players are logged with the weapon name `vehicle`. A death without a player attacker writes `user <name> died at <coords> (non pvp)` to the user log and, when `AnnounceDeath`, the line `<name> is dead.` to the server chat.
- **P8.2 Event list.** The server keeps the last 10 combat events, newest first (timestamp text `dd-MM-yy HH:mm:ss.SSS` in the server's local time, attacker, target, attacker's position). Packet 229 requires the capability "PvP log tool". Client request: clear flag (bool); the client appends a count and its own list, which the server ignores. The server answers with 229 whose clear flag is always 0, then the count (i32, always 10), then per event timestamp, attacker, target (strings), x, y, z (f32).
  A request with clear 1 first blanks all ten events (timestamp, attacker and target become empty strings, position 0 0 0) and then answers with the blanked list (**oracle** `V-run`, `pvp_events_clear`); the first request after a few hits returned the ten latest hits with the attacker's position (`pvp_events_request`). After every logged combat hit the server pushes 229 to every fully connected connection with the capability (**oracle**: the admin bot received a 229 together with the combat 273 for each accepted hit).
  A connection without the capability that sends 229 is a capability violation (`Anti-cheat="Capability" ... reason="PVPEvents: no capability" counter=1/1`, **oracle**).
### Death and respawn (P9; packets 22 and 53)

Layout 22 (player death) and 53 (zombie death), server to client, reliable ordered, channel 0 (**oracle**: 6 + 704 genuine packets in captures `net-20261106T044810Z-ae218e`, `net-20261106T051533Z-79d4c0`, `net-20261105T042713Z-273574` decode and re-encode): position (x, y, z f32); the dead body's object id (i16 id, u8 type = 4); the dead character (i16 id, u8 kind 1 player / 2 zombie / 3 animal);
the killer (i16 id, u8 kind; -1 and 0 when none); angle (f32 radians); fell on front (bool); reanimate time (f32; -1 when none); index of the body on its square (i16); then the dead character's inventory as the container save (starts with the container type string; not specified here). An animal death has its own packet (not in this spec).

- **P9.1 Who sends.** Only the server: when a character dies (health depletes through hits, bites, bleeding, infection or a lethal fall) the server creates the body and sends 22 (player) or 53 (zombie) to every client near the body's position. The dying player's own client gets it too and finishes dying from it. A client never reports a death. **Oracle** `D-run`: with `PVPMeleeDamageModifier` 500 and head hits the victim's overall health went 100, 80, 50, 19.99, then to 0 on the seventh hit; at that hit the killer (ann), the victim (bob) and a bystander 5 tiles away (cat) received one 22 (922 bytes: 32 bytes head + inventory; killer id 0 kind 1, character id 4 kind 1, body id 3, angle 0.785, reanimate time -1.0); the bot 120 tiles away received none. The administrator bot, 5.8 tiles from the body, received none either (open question mp.people.015).
- **P9.2 What the client does.** It moves the character to the body's position if needed, sets the facing and the fall side, plays the death, creates the body with the given object id, killer and reanimate time, and fills the body's container from the packet's inventory.
- **P9.2a Announcements.** The kill is written as `Kill: "ann" killed "bob"` into the admin chat (273 chat 4, no tail) and, with `AnnounceDeath` on, into the server chat (273 chat 5, author `Server`, tail alert 0 and author-is-server 1) of **every** online player, near or far (**oracle** `D-run`: all five bots, the one 120 tiles away included).
- **P9.3 Trades** of the dead player are cancelled (266 with state 0 to both). The dead player's safety record is dropped on disconnect; a new character starts with safety on.
- **P9.4 Becoming a zombie.** If the dead character will reanimate (infection), the reanimate time field holds the delay and the server schedules the zombie (the zombie spec).
- **P9.5 Respawn.** A dead player's connection stays open. The client shows the death screen and, if the player chooses to play again, sends a new character-creation request (packet 5, [login-handshake](login-handshake.md) L10) and 6 "player connect" again; the server picks the spawn point in the order: (1) "with a player" spawn regions when `PlayerRespawnWithSelf` (the dead character's slot) or `PlayerRespawnWithOther` (another of the connection's players) allow it, at that player's position; (2) a fixed `SpawnPoint` when set to something other than `0,0,0`;
  (3) the chosen spawn region's points for the profession (falling back to the unemployed points), one picked uniformly at random; (4) a random world spawn point; then (5) `SafehouseAllowRespawn` with the player's respawn flag overrides all of them with the safehouse ([factions-safehouses](factions-safehouses.md) S11). The new character's position is the point plus 0.5 in x and y. If `Open` is false and the account is not on the white list and has no "can always join" capability, the server kicks the new character request (`UI_Policy_Kick`, `UI_OnConnectFailed_AccessDenied`).
  A dead player can also be removed from the white list (`DropOffWhiteListAfterDeath`). (**source only**; the bots cannot create a second character.)

### Medical packets and body-part sync (P10; packets 24, 35 to 37, 298)

- **P10.1 Medical check (35, 36, 37):** layouts and rules in [factions-safehouses](factions-safehouses.md) (M1); the Lua events are `RequestMedicalCheck(target, requester)` and `AcceptedMedicalCheck(target, requester)`.
- **P10.2 Body damage stream (24):** [factions-safehouses](factions-safehouses.md) M2. Body-part field ids used inside the stream (the same ids as the 298 mask positions plus one): 1 health f32, 2 bandaged, 3 bitten, 4 bleeding, 5 bleeding stemmed, 6 cauterized, 7 scratched, 8 stitched, 9 deep wounded, 10 infected, 11 fake infected (bool each), 12 bandage life f32, 13 scratch time f32, 14 bite time f32, 15 alcoholic bandage bool,
  16 wound infection level f32, 17 infected wound bool, 18 bleeding time f32, 19 deep wound time f32, 20 has glass bool, 21 stitch time f32, 22 alcohol level f32, 23 additional pain f32, 24 bandage type string, 25 bandage xp bool, 26 stitch xp bool, 27 splint xp bool, 28 fracture time f32, 29 splint bool, 30 splint factor f32, 31 has bullet bool, 32 burn time f32, 33 needs burn wash bool, 34 last burn wash time f32,
  35 splint item string, 36 plantain factor f32, 37 comfrey factor f32, 38 garlic factor f32, 39 cut bool, 40 cut time f32, 41 stiffness f32. A float field is sent when its whole-number part changed or its sign changed.
- **P10.3 Body-part sync (298)**, server to client only (reliable, priority high, channel 0): player (i16 online id of the owner, the packet is sent to that player only), body part index (u8), field mask (i64: bit i, counting from 0, set means field i+1 follows), then the values of the set fields in ascending field order, using the field ids and types above. A mask bit with no field (42) carries no data.
  The server sends it when Lua asks (`syncBodyPart(bodyPart, mask)`), for example after medical actions. **Oracle** `V-run`, `body_part_sync`.

### Typed hit variants inside 152 (P12)

A 152 carries one report per target; the report type (i32) is the packet id 153 to 158 ([packets-second-set](packets-second-set.md) C1, C2: the byte layouts of all six). The report types are not sent as separate packets by clients. For every report the server runs the family checks listed here (a failed check drops that report only), applies the effect, then relays the whole 152 once to the clients near the attacker except the attacker, after setting the attack-from-behind and critical-hit bits itself (C3) and, for ranged weapons, sending 176 (P4.5).

| Type | Target | Checks (after consistency: sender owns the attacker, the weapon is in his inventory, the target exists) | Effect on the server |
|---|---|---|---|
| 153 | a square (3 x f32) | long distance | the attacker's attack-target square is set (no damage); used when swinging at an empty tile |
| 154 | a tile object by index | long distance, weapon range and ammunition | weapon wear check per hit; the object receives one weapon hit per report hit (doors, windows, barricades take damage; an object that disappears is written to the map log as `<user> destroyed <object> with <weapon> at x,y,z`) |
| 155 | a vehicle (i16 id) | long distance | per hit the server rolls the hit and the damage and damages the vehicle; weapon wear check unless the weapon is thrown |
| 156 | a zombie | long distance, weapon | the owner's roll is trusted: damage within 0 to 200 is used as claimed, otherwise the server rolls ([simulation-ownership](simulation-ownership.md) D1, D2); the zombie dies or staggers; kills are announced to near clients with 53 |
| 157 | a player | long distance, weapon, safety family (P3) | P3 and P4 |
| 158 | an animal | long distance, weapon | the server rolls the damage (animal health is the server's) |

The reliability is 3 (reliable ordered), channel 0 for 152 and for the standalone variants. A report type outside 153 to 158, or a type the server cannot construct, ends the parse of that packet at that point (reports before it are kept).

### Small combat packets (P11)

| Id | Name | Dir | Layout and rule |
|---|---|---|---|
| 52 | zombie stagger | c2s, s2c | zombie (i16 id, u8 kind), fall (x f32, y f32, z i8, direction f32). A client (the zombie's owner) reports where a staggered zombie ends; the server applies the fall to its zombie and relays to near clients except the sender. Reliable ordered, priority immediate. |
| 54 | slow factor | s2c | player (i16 online id), slow timer (f32), slow factor (f32). The server sends it to a player who was hit by a zombie attack that slows him; the client sets the values unless the player is dead. |
| 56 | thump | c2s, s2c | zombie id (i16), thump type (u8: 0 none, 1 door, 2 door claw, 3 door bang), target object reference (kind u8, and for kind 1 or 7: index i16, x i32, y i32, z i8). The owning client reports a zombie hitting a door or window; the server relays it to every client near the zombie (the sender included). |
| 57 | zombie fall | c2s, s2c | zombie id (i16), fell on front (bool). Sent when a zombie's body side changes after death; the server finds the body by the zombie id, sets the side and relays to clients near the body (sender included). |
| 89 | smash window | c2s, s2c | window reference (kind u8: 1; index i16, x i32, y i32, z i8), action (u8: 0 smash, 1 remove broken glass). A client reports its player smashing or clearing a window; the server applies it and relays to every client near the window (sender included); the server also sends it itself when the world breaks a window. |
| 25 | attached item | c2s, s2c | character reference (kind u8, id i16, tile for kinds 1, 6, 7), location name string (the attach slot, e.g. `Stomach`); client to server: container reference + item id (i32); server to client: a bool and, when 1, the saved item with its size. The server sets the attachment and relays to the other clients. **Oracle**: 4 captured server packets (kind 3 = zombie with a knife attached to the stomach). |
| 160 | animal hit player | s2c | animal id (i16), the hurt player as a full attacker body ([packets-second-set](packets-second-set.md) C2), ignore damage (bool), damage (f32, at most 100). |
| 161 | animal hit animal | s2c | animal id (i16), target animal id (i16), ignore (bool), damage (f32). |
| 162 | animal hit thumpable | s2c | animal id (i16), square (3 x f32), object index (i32). |
| 163 | zombie hit thumpable | c2s, s2c | count (i16), then per hit zombie id (i16), square (3 x f32), object index (i32). The zombie owner reports hits on doors and barricades; accepted only for zombies the sender owns and within 10 tiles ([anti-cheat](anti-cheat.md) H5); relayed to clients near the objects. |
| 164 | vehicle hit zombie | c2s, s2c | the driver as an attacker body, vehicle id (i16), the zombie part (character reference, flags, three reaction strings, zombie flags, outcome, position), the vehicle damage (force, direction x and y f32, head u8, legs, ignore, remove-knife bools, damage f32, then three bools: hit from behind, stagger back, knocked down), the fall (x f32, y f32, z i8, direction f32). |
| 165 | vehicle hit player | c2s, s2c | as 164 with an attacker body for the player. |
| 166 | vehicle hit animal | c2s | the driver body, vehicle id, animal id (i16), vehicle damage (no fall). |
| 173 to 176 | | | P4.5 to P4.7 above. |

- **P11.1 Vehicle hits** are reported by the driver's client; the server checks the vehicle and distance families, applies the vehicle damage to the target using the vehicle's impact speed (a vehicle always kills an animal; zombies and players take damage from the impact speed) and, for a player target, writes `Combat: ... "vehicle"` to the PvP log. They are processed after the vehicle's physics update (the server waits for the vehicle sync before applying; **source only**).
- **P11.2 Stepped on glass (175).** Client to server: player (local index, i16). The server wounds a random foot with a deep shard wound when the player is not invulnerable, not seated in a vehicle and wears no shoes or only shoes with condition 0 (then sends the player's damage packet 167); a foot that already has a deep glass wound is left alone. Unreliable-free reliable, priority medium.

## Ranges and edge cases

- Damage fields claimed by clients are clamped to 0 to 200 by the consistency test; the server never takes them for players ([simulation-ownership](simulation-ownership.md) D2, D4).
- A report that lists up to 100 hits and 100 tracers is accepted; the writer cuts longer lists to 100.
- A hit on a dead or logged-out player is dropped as inconsistent.
- Safety state is per player (character), not per connection; two local players on one connection have separate safeties.
- The safety timers run in real seconds, not game time.

## Randomness

Hit location and wound type are random on the server (character spec). The tag colour or body-region choice is not specified here. Damage per hit is `uniform(min, max) x 15 x region factor x modifier`; the observed loss with the default modifier and a bat was 28.2 on average, range 10 to 40 (older runs); `V-run` repeats it per modifier.

## Lua-visible API

`getServerOptions():getBoolean("PVP")`, `getServerOptions():getInteger("SafetyToggleTimer")`; `IsoPlayer:getSafety()` with `isEnabled()`, `setEnabled`, `isLast()`, `getCooldown()`, `getToggle()`, `isToggleAllowed()`, `toggleSafety()`; `NonPvpZone.getAllZones()`, `NonPvpZone.addNonPvpZone(title, x, y, x2, y2)`, `NonPvpZone.removeNonPvpZone(title)`, `NonPvpZone.getZoneByTitle(title)`, `NonPvpZone.getNonPvpZone(x, y)`, `PVPLogTool.getEvents()`, `PVPLogTool.logKill(killer, victim)`,
`requestPVPEvents()`, `clearPVPEvents()`, `requestMedicalCheck`, `acceptMedicalCheck`, `rejectMedicalCheck`, `syncBodyPart(bodyPart, mask)` (server Lua). Events: `OnWeaponHitXp`, `OnWeaponSwingHitPoint`, `OnPlayerDeath`, `OnCharacterDeath`, `RequestMedicalCheck`, `AcceptedMedicalCheck`.

## Harness

`python3 tools/oracle/mp_people_pvp.py` (run `V-run`). Checker of the golden events: `python3 tests/oracle/multiplayer/people/check_people.py` (34 expectations over the three specs). Scan of captures for death/attachment packets: `python3 tools/oracle/mp_people_scan.py .local/captures/<run>... --types 22,25,53`. Codecs: `tools/protocol/mp_codecs/people.py`.

## Not specified (open)

Body-region and wound tables, armour and clothing protection: the character/body-damage spec. Reanimated player bodies. Vehicle physics. The animal death packet. Exact melee hit chance formula (the server rolls it; a stock client's roll is ignored for players). The client-side prediction of the hit reaction.
