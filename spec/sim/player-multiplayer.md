# The player in multiplayer: who decides what, the player-against-player gate, safety, visibility, disconnects

Ledger ids: sim.player.multiplayer.*, net.own.player.001, net.check.speed.001 (existing), `spec/ledger/player.tsv`          Tier: exact for the gates, free for timing
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-multiplayer.md". This file is mostly a map of the rules that already exist plus what they left out: [simulation-ownership](../protocol/simulation-ownership.md) (P1, P2, H1, H2, D1 to D8, V1 to V3), [anti-cheat](../protocol/anti-cheat.md) (K1 to K8, S1 to S5, H1 to H8, T1 to T7, V1 to V3), [packets-first-set](../protocol/packets-first-set.md) and [packets-second-set](../protocol/packets-second-set.md) (the packet bodies), [login-handshake](../protocol/login-handshake.md), [player-combat](player-combat.md) PA19, [player-death](player-death.md) PE11, [player-stealth](player-stealth.md) PH12.

Written by a spec writer who read the decompiled source (class E) for the parts that the protocol specs left as source only, and the server option table (class A, `spec/data/server-options.tsv`). Status words as in the other player specs.

## Behaviour

In a multiplayer game each client simulates its own player: it moves it, runs its animations and its attacks, and reports the results; the server owns health, the body, hunger and the other statistics, the items and containers, and decides the outcomes of hits on players. The server checks the reports with a set of anti-cheat families (counters per connection, an action at the limit). A player can be hit by another player only if a chain of server options and zones allows it. A sneaking player is hidden from other players by a distance-and-cover chance when the server option asks for it. A dead player is disconnected only after its death has been processed.

## Inputs

The server options of `spec/data/server-options.tsv` (names below), the zones (non-PVP zones), the factions and safehouses, the roles of the connected users, the packets from the client.

## Outputs

The players that every client sees, their positions, states and animation variables, the hit outcomes, the safety flag, the player's death and respawn, kicks and bans.

## Rules: who owns what (a map; the numbers are in the cited rules)

| Thing | Owner | Where specified |
|---|---|---|
| position, facing, animation variables of the player | the player's client; the server applies it (speed check at most 20 tiles per second measured by the server over samples at least 1 s apart); players near each other get it relayed (packets 13/14 every 0.2 to 0.8 s) | simulation-ownership P1, P2; anti-cheat S1 to S3; movement-combat M1, M3 |
| body part health, wounds, infection, pain, fractures | the server, pushed to the client (packets 24, 167 to 171) | simulation-ownership H1; injury-medicine |
| hunger, thirst, fatigue, stress and the other statistics | the server pushes (packet 168 and 27); the client simulates between | simulation-ownership H1 |
| experience and skill levels | the server (packet 172, add xp multiplier 20) | skills-traits |
| a hit by a player on a zombie | the attacker's client rolls and reports (damage claim accepted 0 to 200); the server applies | simulation-ownership D1, D2, D3 |
| a hit on a player | the server decides (client damage and roll ignored); the hit must pass the gate PG1 | simulation-ownership D4; anti-cheat H1 to H7 |
| a zombie's bite on a player | the zombie's owner reports; the server decides the wound | simulation-ownership D5 |
| items, containers, world items | the server; transactions of packet 120 | simulation-ownership I1 to I3; anti-cheat T1 to T7 |
| vehicles | the server for an empty one, the driver's client with the engine on | simulation-ownership V2 |
| death | the server (kill on the server, body made by the server, death packet 22 to others) | player-death PE5, PE11 |
| safety flag | the server (toggle timer and cooldown); stored when entering a non-PVP zone | PG3 |
| the sneaking/aiming/running flags | the client; relayed as animation variables | player update |

## Rules: the gates and the sneaking test (source only unless cited)

- **PG1 The player-against-player gate.** A hit by player A on player B (or an animal) is allowed only when: the server option `PVP` is true; B is not in god mode; if the server option `SafetySystem` is true and both players' safety flags are enabled the hit is refused; neither is in a non-PVP zone; the two are not in the same faction (for a ranged hit always; for a melee hit unless either player has the "faction PVP" flag set, which allows melee between faction members); in a solo game the co-op PVP switch decides. A vehicle hit is credited to the vehicle's driver and uses the same gate. Damage numbers follow the combat configuration (received damage 0.4) and the server options `PVPMeleeDamageModifier` (30) and `PVPFirearmDamageModifier` (50) in percent ([simulation-ownership](../protocol/simulation-ownership.md) D4). A melee hit while the victim is in the hit-reaction state is allowed only if `PVPMeleeWhileHitReaction` is true.
- **PG2 Bumping other players (source only).** Two players do not push each other when `PlayerBumpPlayer` is false (default).
- **PG3 The safety system (source only; packet 23).** Every player has a safety flag, a toggle timer and a cooldown. The flag starts enabled. A player may toggle only when `PVP` is true, the player is outside every non-PVP zone, and (if `SafetySystem`) both the cooldown and the toggle timer are 0. A toggle starts the toggle timer at `SafetyToggleTimer` real seconds (default 2; 0 means 0.0001); when the player switches safety off, the flag changes at once and returns on the next toggle; the cooldown `SafetyCooldownTimer` (default 3 s) starts after the toggle completes. While the player stands in a non-PVP zone the timers do not run, and on entering the zone the server stores the flag and the cooldown and on leaving it restores them. The server sends changes to clients with packet 23.
- **PG4 Seeing other players (source only; the formula is PH12 of player-stealth).** Options `HidePlayersBehindYou` (true), `SneakModeHideFromOtherPlayers` (true), `MapRemotePlayerVisibility` (1 to 4: who is shown on the map), `DisplayUserName`, `ShowFirstAndLastName`, `UsernameDisguises`, `HideDisguisedUserName`, `MouseOverToSeeDisplayName`, `ShowCoordinates` and `HideAdminsInPlayerList` control what the other players learn; they are interface rules (shipped Lua reads them) and are not specified further.
- **PG5 Not-moving timers (source only).** The server marks a connected player as not moving when it has heard nothing for 1 s; after 2 s of silence it sends the player's last position to the others; a connection silent for 30 s counts a violation of the "Player" anti-cheat family (anti-cheat S4).
- **PG6 Death and disconnect (source only).** A dead player's connection is closed only after its death has run on the server (PE11). Reconnecting makes a new character through `CreatePlayer` (player-death PE11 for the spawn rule).
- **PG7 Player options that change the character (server options).** `SpawnItems` (items given at a new character), `SleepAllowed`, `SleepNeeded`, `PlayerSafehouse`, `AdminSafehouse`, the safehouse options (`SafehouseAllowTrepass`, `SafehouseAllowFire`, `SafehouseAllowLoot`, `SafehouseAllowRespawn`, `SafehouseDaySurvivedToClaim`, `SafeHouseRemovalTime`, `SafehouseAllowNonResidential`, `SafehouseDisableDisguises`, `DisableSafehouseWhenOwnerConnected`), the faction options (`Faction`, `FactionDaySurvivedToCreate`, `FactionPlayersRequiredForTag`), `AllowCoop`, `MaxPlayers`, `PingLimit`, `SpeedLimit`, `TrashDeleteAll`, `SledgehammerOnlyInSafehouse`, `PlayerRespawnWithSelf`, `PlayerRespawnWithOther`, `RemovePlayerCorpsesOnCorpseRemoval`, `AnnounceDeath` and `DropOffWhiteListAfterDeath`. Their server values and defaults are in `spec/data/server-options.tsv` and `server-options.md`; the rules each one switches are in the sections above, in the safehouse and doors specs, and for the spawn options in [player-creation](player-creation.md).
- **PG8 Anti-cheat and the player (measured in anti-cheat).** Position speed over 20 tiles per second is rejected and counted, and at the family's limit the configured action runs (anti-cheat K1 to K3, S1 to S3); a hit report is rejected for distance (76.8), weapon range (reach + 5), ammunition (no round), attack rate (400 ms for melee), a safety/PVP violation, and a target that is not the sender's own player (for zombie bites). A rejected hit report plays as a plain attack on the sender's client. The NoClip family is off by default (value 4). Roles with the capability "can always join" are exempt from the whitelist drop.
- **PG9 Cheats and admin flags (source only).** A role's capabilities decide who may set ghost mode, invisibility, god mode, noclip and teleport; setting them without the capability is turned off at the call (noclip falls back to false). A ghost-mode player is not tested by zombies (PH5), makes no footstep sound and is not visible to non-admin players (PH12). A god-mode player cannot be hit by other players (PG1) and is not a candidate in PA5 of player-combat.

## Corrections to earlier specs

None.

## Quirks

- Melee between members of one faction is allowed when either player has the faction-PVP flag set, ranged attacks never are (PG1): a rule, not a defect.

## Ranges and edge cases

A player with more than one local player slot (split screen) is several players on one connection: the checks use the sender's own players. Safety timers do not run in a non-PVP zone.

## Randomness

None in the gates; the visibility draw in PH12.

## Lua-visible API

`IsoPlayer:getSafety/setSafety/isGhostMode/setGhostMode/isGodMod/setGodMod/isInvisible/setInvisible/isNoClip/setNoClip/getRole/getUsername/getOnlineID/isLocalPlayer/getAccessLevel/setAccessLevel/getFaction`, `Safety:isEnabled/setEnabled/getCooldown/getToggle/toggleSafety/isToggleAllowed`, `getServerOptions():getBoolean/getInteger/getOption`, `isClient()`, `isServer()`, `getOnlinePlayers()`, `sendClientCommand`, `Faction`, `SafeHouse`, the events `OnPlayerDeath`, `OnNewGame`, `OnConnected`, `OnDisconnect`, `OnReceiveGlobalModData`.

## Harness

The protocol harnesses of [simulation-ownership](../protocol/simulation-ownership.md) and [anti-cheat](../protocol/anti-cheat.md) (`tests/oracle/ownership/*`, `net_run`). Not yet written: a two-bot run for the PVP gate with safety on and off, a non-PVP zone and a faction (needs the two-bot network runner).

## Coverage ledger

Examined: the ownership map (from the existing specs), the PVP gate, the safety system, the remote visibility, the silence timers, the options that change the player. Not examined: the player update packet body fields beyond packets-first-set P1.1, the extrapolation and smoothing of remote players on the client (cosmetic for parity of state), trading between players, the chat range rules (anti-cheat C), the faction and safehouse systems themselves (shipped Lua with engine data), voice chat, the world-map player markers.
