# Roles, capabilities and the admin tool packets (220 to 241, 255 to 260)

Ledger ids: mp.admin.001 to mp.admin.040 (rules T1 to T14 below), net.packet.220 to 241 and 255 to 260
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: `tools/oracle/mp_access_run.py` scenarios `admin_packets`, `admin_extra`, `death`, `kick_ban` against the stock server
(results `.local/golden/multiplayer/access/<run id>.jsonl`, never committed; run ids `20261108T040615Z-61730f` and `20261108T042709Z-cdeeac`), the
role and capability tables captured from the server's own roles packet (235: 861 bytes, round trip equal) and the network-users packet
(228), the shipped Lua admin panels (`media/lua/client/ISUI/AdminPanel/`), and the shipped translations. Packet bodies decode and re-encode
with `tools/protocol/mp_codecs/access.py`. Companion files: [accounts-and-access](accounts-and-access.md) (refusals, kicks, bans, the databases),
[admin-commands](admin-commands.md) (the slash commands), [anti-cheat](anti-cheat.md) (what a refused packet costs).

## Behaviour

Everything an administrator can do from the game is a packet from the admin's client to the server, checked against the **role** of the sender.
A role is a named bundle of **capabilities**. The server stores roles in its user database, sends the whole set to every client at login (in
the connection details) and again whenever it changes (packet 235), and answers admin requests with refreshed data. The in-game admin panel
(Lua) is only a front end: it enables buttons from the sender's role, and the server re-checks every packet.

## Rules

### T1 Capability check on every packet

| T | Rule | Source |
|---|---|---|
| T1.1 | Each packet type has one required capability (table T11). The server runs the check before decoding the body. A sender that lacks it is treated by the anti-cheat "permission" check: with the default option `AntiCheatPermission` = 2 the sender gets packet 115 (description `UI_Policy_Kick`, reason `UI_ValidationFailed`), a Kicked user-log entry (issuer `AntiCheatPermission`), and is disconnected on the first offence. With the option at 3 only a log line is written; at 1 the user is banned. The roles with the can't-be-kicked-by-anti-cheat capability are only logged. The packet is dropped. | oracle `user_requests_roles`: a plain user sending 236 was kicked with those strings |
| T1.2 | A connection flagged as a co-op host passes every capability check. | source only |
| T1.3 | Several handlers re-check inside (network users, ban, stats, extra info); a packet may therefore be accepted by the dispatcher and silently do nothing (T4, T12). | oracle / source |
| T1.4 | In single-player debug mode every capability is granted to the local player; a dedicated server never does this (debug mode of the server does not change the role check except for the anti-cheat that only logs). | source |

### T2 Capabilities (98) and the shipped roles

The capability list is an ordered enumeration; roles carry capabilities as a list of positions (u8) in this order, so the order is part of the
wire format. Names are the Lua names (`Capability.<Name>` in the shipped Lua). "He" is the holder. Source of the order: the list in the server's
own roles packet (positions of observer and gm sets match the table below exactly).

| Pos | Capability | Allows |
|---|---|---|
| 0 | None | placeholder; a packet requiring "none" needs no role |
| 1 | LoginOnServer | may log in (a role without it is "banned") |
| 2 | PriorityLogin | uses the priority login queue |
| 3 | CantBeKickedIfTooLaggy | not kicked by the ping limit |
| 4 | ToggleGodModHimself | switch own god mode |
| 5 | ToggleInvisibleHimself | switch own invisibility (to zombies and, with 15, to other players) |
| 6 | ToggleInvincibleHimself | declared; not used by the 42.22 server (source only) |
| 7 | ToggleNoclipHimself | switch own no-clip |
| 8 | SeePlayersConnected | `players` command, mini scoreboard |
| 9 | TeleportToPlayer | `teleport <user>`, packet 234 |
| 10 | TeleportToCoordinates | `teleportto`, packet 223 |
| 11 | SeePublicServerOptions | `showoptions`, the server-options panel (read) |
| 12 | CanOpenLockedDoors | opens locked doors |
| 13 | CanGoInsideSafehouses | enters safehouses of others |
| 14 | CanAlwaysJoinServer | logs in when the server is full or closed to new accounts |
| 15 | SeesInvisiblePlayers | sees players that are invisible |
| 16 | CanSeeMessageForAdmin | receives tickets and admin messages |
| 17 | PVPLogTool | uses the PVP log tool |
| 18 | CanSeePlayersStats | opens the player stats panel; packet 227 |
| 19 | CantBeKickedByAnticheat | anti-cheat only logs him |
| 20 | CantBeKickedByUser | `kick` refuses him |
| 21 | CantBeBannedByAnticheat | anti-cheat does not ban him |
| 22 | CantBeBannedByUser | `banuser` refuses him |
| 23 | SeeWorldMap | the world map shows everything |
| 24 | CanMedicalCheat | heals/changes any player in the medical check UI |
| 25 | UIManagerProcessCommands | the in-game console command line |
| 26 | UseDebugContextMenu | debug context menu in the world |
| 27 | ToggleGodModEveryone | god mode of other players (`godmodplayer`, packet 222 for another player) |
| 28 | ToggleInvisibleEveryone | same for invisibility |
| 29 | ToggleNoclipEveryone | same for no-clip |
| 30 | TeleportPlayerToAnotherPlayer | `teleportplayer`, `teleport <u1> <u2>`, packet 233 |
| 31 | MakeEventsAlarmGunshot | `alarm`, `gunshot`, `chopper`, `lightning` |
| 32 | StartStopRain | `startrain`, `stoprain`, `thunder`, `startstorm`, `stopweather` |
| 33 | AddItem | `additem`, `addkey`, the item list panel |
| 34 | AddXP | `addxp` |
| 35 | SeeNetworkUsers | users list panel; packets 228 and 230 |
| 36 | UseLootZed | loot-zombie tool |
| 37 | UseLootLog | loot log tool |
| 38 | CreateHorde | `createhorde`, `createhorde2` |
| 39 | CreateStory | debug story tool |
| 40 | KickUser | `kick`, packet 232 Kick |
| 41 | DisplayServerMessage | `servermsg` |
| 42 | CanModifyPlayerStatsInThePlayerStatsUI | editing in the stats panel (client side only; see T10) |
| 43 | CanModifyBodyStats | body/health edit in the stats panel |
| 44 | AdminChat | member of the admin chat stream |
| 45 | HideFromSteamUserList | not counted in the player count and not listed in the Steam user list |
| 46 | ToggleWriteRoleNameAbove | shows the role name above his head (extra-info flag "show admin tag") |
| 47 | BanUnbanUser | `banuser`, `unbanuser`, `banip`, `banid`, `voiceban`, packets 232, 259, 260 |
| 48 | EditMapSymbols | `removemapsymbolsforuser` |
| 49 | ManipulateWhitelist | `removeuserfromwhitelist` (and the disabled whitelist commands) |
| 50 | ChangeAccessLevel | `setaccesslevel`, `grantadmin`, `removeadmin`, packet 231 SetRole |
| 51 | CanSetupSafehouses | safehouse admin: `addtosafehouse`, `kickfromsafehouse`, `releasesafehouse`, safehouse list, safe-zone editor |
| 52 | CanSetupNonPVPZone | non-PVP zone editor (packet "sync non pvp zone") |
| 53 | FactionCheat | faction admin list |
| 54 | AnswerTickets | tickets panel; packets 256, 258 |
| 55 | RolesRead | roles panel; packet 236 |
| 56 | ToggleUnlimitedEndurance | cheat flag (extra info) |
| 57 | ToggleKnowAllRecipes | cheat flag |
| 58 | ToggleUnlimitedAmmo | cheat flag |
| 59 | ToggleUnlimitedCarry | cheat flag |
| 60 | UseMovablesCheat | movables cheat flag |
| 61 | UseFastMoveCheat | fast-move cheat flag |
| 62 | UseBuildCheat | build cheat flag |
| 63 | UseFarmingCheat | farming cheat flag |
| 64 | UseFishingCheat | fishing cheat flag |
| 65 | UseHealthCheat | health cheat flag |
| 66 | UseMechanicsCheat | mechanics cheat flag |
| 67 | UseTimedActionInstantCheat | timed actions finish at once |
| 68 | UseZombieDontAttackCheat | zombies do not attack him |
| 69 | GeneralCheats | the cheat panel as a whole |
| 70 | ModifyNetworkUsers | `adduser`, `setpassword`, `addsteamid`, `removesteamid`, packet 231 |
| 71 | EditItem | `removeitem`, item editor |
| 72 | GetSteamScoreboard | Steam scoreboard request |
| 73 | GetStatistic | `stats`, statistics panel |
| 74 | SandboxOptions | sandbox options panel (read and send) |
| 75 | ReadUserLog | user log panel; packet 238 |
| 76 | AddUserlog | add a log line or warning point; packets 239, 241 |
| 77 | WorkWithUserlog | remove a log line; packet 240 |
| 78 | ClimateManager | climate panel, always-day cheat flag |
| 79 | InspectPlayerInventory | packets 221, 224, 225, 226 |
| 80 | AnimalCheats | animal cheat flags, `remove` |
| 81 | DebugConsole | `log` |
| 82 | PopmanManage | zombie population manager tool |
| 83 | ManipulateVehicle | `addvehicle` |
| 84 | ManipulateMods | `checkModsNeedUpdate` |
| 85 | ManipulateZombie | `removezombies` |
| 86 | CanSeeAll | sees everything (cheat flag) |
| 87 | CanHearAll | hears everything (cheat flag) |
| 88 | UseBrushToolManager | map brush tool |
| 89 | IgnoreChatSlowMode | not limited by `ChatMessageSlowModeTime` |
| 90 | EmptyLinesInChat | may send empty chat lines |
| 91 | SaveWorld | `save`, `worldgen` |
| 92 | QuitWorld | `quit` |
| 93 | ChangeAndReloadServerOptions | `changeoption`, `reloadoptions` |
| 94 | ReloadLuaFiles | `reloadlua`, `reloadalllua` |
| 95 | BypassLuaChecksum | skips the file checksum at login |
| 96 | RolesWrite | roles editing; packet 237 |
| 97 | ConnectWithDebug | `debugplayer`, `settimespeed`, joining a debug-mode client |

Shipped roles (ordered by `position`; all read-only; created in a new database; `position` also decides who may change whom):

| Role | Position | Capabilities | Colour (r g b) | Description (shipped) |
|---|---|---|---|---|
| banned | 1000 | none | 0.5 0.5 0.5 | Can't login on server. |
| user | 2000 | 1 | 0.9 0.9 0.9 | Have no capabilities. |
| priority | 3000 | 1, 2, 3 | 0.9 0.9 0.9 | Have login priority |
| observer | 4000 | 1 to 5, 7 to 19, 21, 23, 25, 26 (22 entries) | 0.0 0.6 1.0 | Can use teleport, god mode, go inside safehouse. But he can't add xp, items and make another change. |
| gm | 5000 | the observer set plus 27 to 30 (not 31..), 31 to 37, 39 (34 entries: observer set, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 39) | 1.0 0.6 0.0 | Can use teleport, god mode, add xp, items and make another change. |
| moderator | 6000 | all 98 except 60, 91, 92, 93, 94, 95, 96, 97 (90 entries) | 0.2 1.0 0.2 | Can make all except edit roles, reload lua files, change server options. |
| admin | 7000 | all 98 | 1.0 0.2 0.2 | Have all capabilities. |

Default-role slots (sent after the role list in packet 235, in this order): banned, new user, user, priority, observer, GM, overseer, moderator,
admin. Shipped values: `banned`, `user`, `user`, `priority`, `observer`, `gm`, `gm`, `moderator`, `admin`. There is no role called "overseer" or
"none": the setaccesslevel help text names "Admin, Moderator, Overseer, GM, Observer" but the table has no overseer, and `setaccesslevel <u> none` stores the empty name
(which no role has). Oracle: the 235 packet of the stock server, 7 roles, 248 capability entries in all (matching `capabilities` rows).

### T3 Roles packets (235 s2c, 236 c2s, 237 c2s)

| T | Rule | Source |
|---|---|---|
| T3.1 | Packet 235 (roles): role count u8; per role: name, description, colour r g b a (4 x f32), position i32, capability count u8, capability positions (u8 each), read-only bool; then the 9 default-role names (strings). The first role is the lowest position. 861 bytes for the shipped set. Sent to a client in the connection details (the role list there is the same layout), after any role edit to **all** clients, and in answer to 236. | oracle (decoded and re-encoded equal) |
| T3.2 | Packet 236 (request roles): no body; capability roles-read; answers 235 to the requester only. | oracle |
| T3.3 | Packet 237 (roles edit): command u8 then body. 0 AddRole: name. 1 DeleteRole: name. 2 SetupRole: name, description, colour r g b a, capability count i16, then the capability names as strings (the Lua enumeration names). 3 SetDefaultRole: default id string (`defaultForBanned`, `defaultForNewUser`, `defaultForUser`, `defaultForPriorityUser`, `defaultForObserver`, `defaultForGM`, `defaultForOverseer`, `defaultForModerator`), role name. 4 MoveRole: direction i8 (-1 up, otherwise down), role name. Capability roles-write. | source only (the layout was not exercised on the wire; the bot-built packet 236 and the server's 235 were) |
| T3.4 | Effects (server): AddRole creates a role with the log-in capability only at the top position if fewer than 255 roles exist and the name is new; names are cut at 64 characters and descriptions at 512; DeleteRole of a non-read-only role first changes every connected holder to the default user role, deletes the role (the accounts that held it fall back to the default user role when read), repairs default slots that pointed at it (banned -> "banned", new user and user -> "user", priority -> "priority", observer -> "observer", gm and overseer -> "gm", moderator -> "moderator"); SetupRole replaces colour, description and capabilities of a role that is not read-only; MoveRole swaps with the neighbour and renumbers the positions of editable roles from 255 up (read-only roles keep their positions). Each edit saves the role tables and sends 235 to everybody. Read-only roles can be neither edited nor deleted: capability add/remove calls on them do nothing. | source only |
| T3.5 | On receiving 235 a client replaces its role table, re-resolves its own role by name (an unknown name falls back to the default new-user role), fires `OnRolesReceived`. | source only |

### T4 Network users (228 s2c, 230 c2s, 231 c2s)

| T | Rule | Source |
|---|---|---|
| T4.1 | Packet 230 (request network users): no body, capability see-network-users; answered with 228. | oracle |
| T4.2 | Packet 228: the roles block of packet 235 (role list and 9 default names) then user count i32 and per user: world string, user name, last connection (text), role name, authentication type u8 (0 password, 1 google_auth, 2 two_factor), Steam id string, display name string, online bool, connection type u8 (0 disconnected, 1 raknet, 2 steam), warning points i32, suspicion points i32, kicks i32, in-whitelist bool, banned address string (empty when none), banned Steam id string, ping i16 (-1 when offline). The list holds every account row, plus a row (default user role, auth type 0, empty last connection and Steam id, in-whitelist false) for every name that has user-log entries but no account, and for every online player without an account row. Warning, suspicion and kick counts come from the user log: warnings = sum of the amounts of WarningPoint entries, kicks = sum of Kicked entries, suspicion = sum of SuspiciousActivity entries. The order of the users is not sorted (account table order mixed with the online-only rows). | oracle (decoded, re-encoded equal, 2,194 bytes for 15 users) |
| T4.3 | Packet 231 (network user action): action u8, user string, argument string; capability modify-network-users; after every action the server sends a fresh 228 to the sender if he has see-network-users (also when the action did nothing). Actions: 0 Add (user, argument = the **plain** password; the server hashes it as a client would; creates the account with the default new-user role), 1 Delete (account row, whole user log and the user's map-visited data; allowed only when the sender's role position is >= the target's role position), 2 ResetTOTPSecret (clears the key; same position rule), 3 ResetPassword (stores the empty password, so the next login sets a new one; same rule), 4 SetPassword (argument = the **already hashed** field, stored as sent: the Lua side hashes before sending; same rule), 5 SetRole (argument = role name; needs change-access-level or a co-op host; the rank check of the level change; unknown role: the change is refused with the list-of-levels text, nothing changes). | oracle: DB rows after each action (`add` made a bcrypt row; `set_password` stored the literal text; `reset_password` stored ''; `set_role` gm gave role id 5; `delete` removed the row; the bogus role changed nothing) |
| T4.4 | The panel hides delete/ban/set-role entries when the target's role position is above the sender's, and offers kick only for roles without can't-be-kicked; these checks are in the Lua and, for delete/reset/set-password, in the server too. The server does not re-check the kick/ban protections in packet 232 beyond T5. | source |

### T5 Kick, ban and unban (232 c2s)

Layout: action u8, user string, argument string (reason, or empty). Capability ban-unban-user for the dispatcher; Kick additionally needs kick-user.
Reliable ordered. After every action the sender with see-network-users gets 228.

| Action | Name | Effect | Source |
|---|---|---|---|
| 0 | Kick | needs kick-user; writes a Kicked user-log entry (text = reason, issuer = sender); the target (if connected) gets 115: `UI_Policy_Kick` with empty reason when the argument is empty, else `UI_Policy_KickReason` with the argument; then it is disconnected | oracle `kick_no_reason`, `kick_with_reason` |
| 1 | Ban | as `banuser <name>` (accounts-and-access A8.1), reason = argument; refused for roles with can't-be-banned-by-user | oracle |
| 2 | UnBan | as `unbanuser` | oracle (role back to 2) |
| 3 | BanIP | as `banuser <name> -ip`: needs the user connected, bans the address then the name | oracle (via the console form) |
| 4 | UnBanIP | removes the user's address ban and unbans the name | source |
| 5 | UnBanIPOnly | argument-free address removal; the user field carries the address | source |
| 6 | BanSteamID | the user field carries the Steam id; only on a Steam server | source only |
| 7 | UnBanSteamID | same | source only |

Messages: the issuer written into the user log and the admin log is the sender's account name. The admin panel passes the Steam id (not the
name) as the user field for 6 and 7.

### T6 Teleport tools (233 c2s, 234 c2s, 223 both ways)

| T | Rule | Source |
|---|---|---|
| T6.1 | Packet 233 (teleport user action): action u8 (0 Teleport), user, argument (unused). Capability teleport-player-to-another-player. Moves the **named user** to the **sender's** position: the named user gets packet 223 (player id i16, x f32, y f32, z f32). The sender gets a refreshed 228. | oracle `teleport_user_to_me` (223 to the target with the sender's x,y,z) |
| T6.2 | Packet 234 (teleport to him user action): action u8 (0 TeleportToHim), user, argument. Capability teleport-to-player. Moves the **sender** to the named user's position: the sender gets 223. | oracle `teleport_me_to_user` |
| T6.3 | Packet 223 from a client: player id i16, x, y, z. Capability teleport-to-coordinates. The server moves the **player with that id** (the sender is not required to be that player: an observer can move anybody) and sends 223 to that player. | oracle `teleport_coordinates_packet` (the sender's own 223 came back with the coordinates asked for); the "any player" part is source only |
| T6.4 | Server side of every teleport: the player's speed limiter and network state are reset (so the anti-cheat speed and no-clip checks do not fire), a sleeping player is woken up (and everybody is told), players who become relevant to the new position get the target's state and injuries and the target gets theirs. Client side of 223: the player leaves a vehicle (and `OnExitVehicle` fires), stops sitting on furniture, sets position and last position to the target, sends its player update and refreshes the weapon animation variable. A dead player ignores it. | source only (client part), oracle for the packet |
| T6.5 | The commands `teleport`, `teleportplayer`, `teleportto` use the same server move (admin-commands K6). | oracle |

### T7 User log and warning points (238, 239, 240, 241)

| T | Rule | Source |
|---|---|---|
| T7.1 | Packet 238 request: user string; capability read-user-log. Answer 238: user, entry count i32, entries (user, type, text, issued by, last update text, amount i32), counter count i32, counters (anti-cheat name string, count i32: the suspicious-activity counters of the user's current connection, empty when he is offline or has none). | oracle (round trip equal; entries `AdminLog` "note one" amount 1 and `WarningPoint` "spam" amount 2) |
| T7.2 | Packet 239 add user log: user, type, text; capability add-user-log. Types: AdminLog, Kicked, Banned, DupeItem, LuaChecksum, WarningPoint, UnauthorizedPacket, SuspiciousActivity (position 0 to 7; the packet carries the name). The row is written with the sender as issuer and amount 1. A type name that is not in the list makes the handler fail with an error and writes nothing. No answer packet. | oracle (`AdminLog` added; `Nonsense` wrote nothing) |
| T7.3 | Packet 240 remove user log: user, type, text; capability work-with-userlog; deletes the rows with that exact user, type and text. No answer. | oracle |
| T7.4 | Packet 241 add warning point: user, reason, amount i32; capability add-user-log. Writes a WarningPoint entry (amount as given) when the account exists; the target, if online, receives a world message (packet 112: author = sender, text ` gave you <n> warning point(s), reason: <reason> `). | oracle (message seen by the target) |
| T7.5 | Log rules: for types Kicked, Banned, SuspiciousActivity and UnauthorizedPacket an entry with equal user, type, text and issuer is not added again; its amount rises by 1 and its time is updated. For DupeItem and LuaChecksum there is one row per user and type; each new event updates its text and raises its amount. Times use the server's local clock, `yyyy-MM-dd HH:mm:ss`. | source / oracle (rows) |

### T8 Tickets (255, 256, 257, 258)

| T | Rule | Source |
|---|---|---|
| T8.1 | Packet 255 add ticket: author string, message string, ticket id i32. Capability log-in. With id -1: a new ticket by `author` (the server trusts the field). Every fully connected player with can-see-message-for-admin or answer-tickets is sent an admin message (packet 109, text `user <author> added a ticket <LINE> <LINE> <message>`), then the sender gets 257 with the tickets of `author`. With id >= 0: the message is stored as the **answer** to that ticket (answeredID = id) and the sender gets 257 with all open tickets. A plain user can post both kinds (the dispatcher only needs log-in). | oracle (`ticket_added_to_author`, `tickets_after_answer`) |
| T8.2 | Packet 257 view tickets: c2s author string (empty = all tickets; capability log-in, not checked further: any user can list another author's tickets or all of them); s2c count i32 and per ticket: author, message, ticket id i32, viewed bool, answered bool, and when answered: answer author, answer message, answer id i32, answer viewed bool. Only tickets that are not answers are listed. Ids are rows of one shared counter (the answer of ticket 1 had id 2). | oracle |
| T8.3 | Packet 256 viewed ticket: author, ticket id; capability answer-tickets; marks the ticket viewed; sender gets 257 (all). | oracle (`viewed` 1 afterwards) |
| T8.4 | Packet 258 remove ticket: ticket id i32; capability answer-tickets; deletes the ticket and its answer; sender gets 257 (all). | oracle (list empty afterwards) |
| T8.5 | The table is `tickets` (accounts-and-access A1.2). | oracle |

### T9 Banned address and Steam id lists (259, 260)

See accounts-and-access A8.5 and A14.12. Capability ban-unban-user. Empty lists answer a count of 0 (4 bytes).

### T10 Player stats (227 both ways)

| T | Rule | Source |
|---|---|---|
| T10.1 | Layout (both directions): player online id i16, admin user name string, display name, forename, surname, profession (resource name such as `base:unemployed`), has-tag bool [tag string], all-chat-muted bool, tag colour r g b (f32 each), show-tag bool, faction-PVP bool. | oracle (the relay to another bot decoded with these fields) |
| T10.2 | The dispatcher needs can-see-players-stats. The handler then applies **all** fields to the named player (forename, surname, profession, display name (also written to the account's display-name column), tag text and colour, chat mute, show tag, faction PVP) with no further capability check on the server. The client panel offers editing only with can-modify-player-stats-in-the-ui (or for one's own player). | oracle `observer_changes_stats`: a bot with the observer role (which has can-see-players-stats only) renamed another player and un-muted him |
| T10.3 | Relay: the server sends the same packet to every connection except the sender's; for the connection that owns the changed player it also updates that connection's chat-mute flag and role. The server writes admin log lines such as `<admin> Changed <name> forname in <x>`, `... surname ...`, `... profession to <name>`, `... Changed display name "<old>" to "<new>"`, `... Banned <name> from using /all chat`, `... Allowed <name> to use /all chat`. | oracle (relay); source (log lines) |
| T10.4 | An all-chat-muted player cannot use the all-chat stream (see the people-area chat spec). | source |

### T11 Required capability per packet

| Id | Packet | Capability | Direction handled | Source |
|---|---|---|---|---|
| 220 | add item in inventory | log-in | server -> client only | oracle (seen after `additem`) |
| 221 | player inventory | inspect-player-inventory | both | oracle |
| 222 | extra info | log-in, then per flag (T12) | both | oracle |
| 223 | teleport | teleport-to-coordinates | both | oracle |
| 224 | inv mng req item | inspect-player-inventory | client -> server | oracle |
| 225 | inv mng remove item | inspect-player-inventory | both | oracle |
| 226 | inv mng update item | inspect-player-inventory | client -> server | source only (not exercised) |
| 227 | change player stats | can-see-players-stats | both | oracle |
| 228 | network users | see-network-users | server -> client | oracle |
| 229 | pvp events | log-in (PVP log tool data; owned by the people area) | both | not covered here |
| 230 | request network users | see-network-users | client -> server | oracle |
| 231 | network user action | modify-network-users | client -> server | oracle |
| 232 | ban unban user action | ban-unban-user | client -> server | oracle |
| 233 | teleport user action | teleport-player-to-another-player | client -> server | oracle |
| 234 | teleport to him user action | teleport-to-player | client -> server | oracle |
| 235 | roles | log-in | server -> client | oracle |
| 236 | request roles | roles-read | client -> server | oracle |
| 237 | roles edit | roles-write | client -> server | source only |
| 238 | request user log | read-user-log | both | oracle |
| 239 | add userlog | add-user-log | client -> server | oracle |
| 240 | remove userlog | work-with-userlog | client -> server | oracle |
| 241 | add warning point | add-user-log | client -> server | oracle |
| 255 | add ticket | log-in | client -> server | oracle |
| 256 | viewed ticket | answer-tickets | client -> server | oracle |
| 257 | view tickets | log-in | both | oracle |
| 258 | remove ticket | answer-tickets | client -> server | oracle |
| 259 | view banned ips | ban-unban-user | both | oracle |
| 260 | view banned steam ids | ban-unban-user | both | oracle |

Reliability and ordering come from the packet table (`spec/protocol/packet-ids.tsv`): 232, 233, 234 reliable ordered (3), channel 0, priority 1; the
others reliable (2), channel 0, priority 1 or 2.

### T12 Mode flags: god mode, invisible, no-clip, ghost and the cheats (222)

| T | Rule | Source |
|---|---|---|
| T12.1 | The mode state of a player travels in packet 222 (extra info), body: player id i16, role (the role block of T3.1 for one role), then 27 bools in this order: forced, show admin tag, zombies don't attack, god mode, invisible, unlimited endurance, unlimited ammo, know all recipes, unlimited carry, build cheat, farming cheat, fishing cheat, health cheat, mechanics cheat, movables cheat, fast-move cheat, timed-action-instant cheat, no-clip, can see all, can hear all, brush tool, loot-zombie tool, loot-log tool, animal cheat, animal extra values, always-day cheat, debug context menu. Reliable, channel 0. | oracle (the server's packet decoded; round trip equal) |
| T12.2 | **From a client** (the admin toggles a mode in the panel or with a command): the packet carries the new state of **every** flag of that player. The server applies the flags in the order of the list, and **stops at the first flag that is set and that the sender may not set**: the flags before it are already applied, the flags after it are ignored, the packet is not relayed, and the sender is treated as unauthorised (T1.1). The test per flag: show admin tag needs toggle-write-role-name-above; zombies don't attack needs use-zombie-dont-attack-cheat; god mode needs toggle-god-mod-himself for the sender's own player, toggle-god-mod-everyone for another; invisible the same pair (himself/everyone); no-clip the same pair; unlimited endurance, unlimited ammo, know all recipes, unlimited carry need the capabilities of the same names; the cheats need the matching use-...-cheat capability (movables, fast-move, build, farming, fishing, health, mechanics, timed-action-instant); can see all, can hear all, brush tool, loot-zombie, loot-log need can-see-all, can-hear-all, use-brush-tool-manager, use-loot-zed, use-loot-log; animal cheat and animal extra values need animal-cheats; always-day needs climate-manager; debug context menu needs use-debug-context-menu. A flag set to false never needs a capability. | source. **Open (oracle disagrees with the source on the punishment):** a plain user (role "user") who sent a 222 for his own player with only the god-mode flag set was neither kicked nor relayed nor answered in `user_sets_god_mode` (no 115, no 222 within 2.5 s, god mode not visible to others); the refusal itself holds, the anti-cheat consequence of T1.1 was not seen for this packet. A clean-room server should drop the packet silently and log it (question mp.admin.006). |
| T12.3 | When all checks pass the server stores the flags on its player and sends 222 to **every** client (the sender included), with the forced flag as sent by the client. Other clients use the god-mode, invisible, no-clip and show-tag flags to draw and treat the player (invisible players are hidden from clients whose role lacks sees-invisible-players; god-mode players take no damage; no-clip players pass walls); the cheat flags matter only to the sender's own client and to the server's checks. | oracle `extra_info_relay_to_other`: the admin's packet with god mode, invisible and no-clip reached the second player as 222 with role "admin" and exactly those three flags (positions 3, 4 and 17) set, and the server state read back `true|true|true` |
| T12.4 | The server sends 222 for a player (a) to everybody when the player connects (forced flag true), (b) to everybody after a role change (T4.3 SetRole, `setaccesslevel`), (c) in answer to T12.2. A role change also switches modes: removing the "himself" capability turns the matching mode off, and **adding** it turns the mode **on** (god mode, invisible, no-clip), so an observer or gm starts invincible, invisible and in no-clip when promoted. | source only |
| T12.5 | The "ghost" mode of the Lua API is the same invisible flag; the commands `godmod`, `invisible`, `noclip` and the panels all end in T12.2. Invisibility, god mode and no-clip are also visible to the anti-cheat as bits in the player update's animation variables (the "power" check of [anti-cheat](anti-cheat.md)). | source |

### T13 Inventory tools (220, 221, 224, 225, 226)

| T | Rule | Source |
|---|---|---|
| T13.1 | Packet 221 request (c2s): target online id i16, target user name. Answer (s2c) echoes both and appends the inventory dump: item count i32, container weight f32, maximum weight f32, then per item: module string, type string, item id i64, parent item id i64 (-1 for the top level), equipped bool, value f32 (the condition, or the remaining uses for drainable items), count i32, category string (the translated "Drainable" category for drainables), container type string, in-inventory bool. Items inside bags follow their bag, with the bag's id as parent. The server uses the online player when the id is valid, else loads the offline character of the name from the player database. Capability inspect-player-inventory. | oracle (9 items dumped for a fresh character; round trip equal) |
| T13.2 | Packet 224 request item (c2s): by-type bool; the item type text (`Base.Pen`) when true, else the item id i32; caller online id i16; target online id i16. The server **moves** the item from the target to the caller: by id it takes that item (searching containers); by type it creates a new item of the type for the caller and removes one item of that type from the target if he has one. The caller's inventory update and the target's removal are sent as container-edit packets (125, 126). Worn or held items of the target are unequipped. | oracle (`take_item_224`: caller got the axe, target lost it; by type: caller got a pen) |
| T13.3 | Packet 225 remove item (c2s): item id i32, target online id i16: removes the item from the target's main inventory and tells his client with a container-remove. The s2c form (item id only) is defined but the stock server does not send it. | oracle (target's axe count fell) |
| T13.4 | Packet 226 update item (c2s): target online id i16, then one saved item with the same id as an existing item of the target: the old item is replaced by the new one and everyone is told with a replace-in-container packet. | source only |
| T13.5 | Packet 220 (s2c): player online id i16, item count i16, then the saved items (each: item id u16-style registry id, a flags byte, the item save); sent by the `additem` command to the target, whose client adds them to its inventory. | oracle (seen once after `additem`) |

### T14 The admin panels in the shipped Lua and the other tools

| Panel button (ISAdminPanelUI) | Enabled when the role has | Calls |
|---|---|---|
| Player stats | can-see-players-stats | `sendRequestInventory`, packet 227, the inventory manager (221, 224, 225, 226) |
| Admin powers | any of the "admin power" capabilities (god, invisible, no-clip, cheats, can-see-all ...) | packet 222 |
| Item list | add-item | `additem`-like item spawn through the commands |
| Server options (read) | see-public-server-options | options display; `changeoption` for admins |
| Non-PVP zones | can-setup-non-pvp-zone | non-PVP zone packets |
| Factions | faction-cheat | faction list |
| Roles | roles-read | `requestRoles`, `setupRole`, `addRole` (237) |
| Users | see-network-users | `requestUsers`, `networkUserAction`, `banUnbanUserAction`, `teleportUserAction`, `teleportToHimUserAction`, banned address and Steam id viewers (259, 260), user log (238) |
| Safehouses, safe zones | can-setup-safehouses | safehouse list; `addtosafehouse`, `kickfromsafehouse`, `releasesafehouse` |
| Tickets | answer-tickets | `getTickets`, `viewedTicket`, `removeTicket`, `addTicket` |
| Mini scoreboard | see-players-connected | scoreboard (packet 187) |
| Sandbox options | sandbox-options | sandbox options packet |
| Climate / weather | climate-manager | climate admin packets |
| Statistics | get-statistic | `stats` |
| PVP log tool | pvp-log-tool | PVP events (229) |
| Zone editor | can-setup-safehouses or can-setup-non-pvp-zone | zone packets |

The give-item, spawn, remove-item and safehouse admin tools of the game are the commands in [admin-commands](admin-commands.md) (the panels send the same
command lines through the chat command packet 113 for several buttons), and the packets of T13. A user-side ticket dialog (`ISTicketsUI`)
uses 255 and 257 with the player's own name. Messages for admins use packet 109.

## Ranges and edge cases

- Role names are case-sensitive; at most 255 roles; name at most 64 characters, description at most 512.
- A role with no log-in capability is a ban; the "banned" role is built in and cannot be edited.
- 231 SetPassword with a plain (unhashed) password stores it as given and the account can then never log in (the client's hash does not match).
- Ticket ids and user-log ids come from SQLite auto-increment counters and are never reused within a database file.

## Randomness

None.

## Lua-visible API

`requestUsers()`, `getUsers()`, `networkUserAction(action, username, argument)`, `banUnbanUserAction(action, username, argument)`,
`teleportUserAction(action, username, argument)`, `teleportToHimUserAction(action, username, argument)`, `requestRoles()`, `getRoles()`,
`getCapabilities()`, `addRole(name)`, `setupRole(role, description, color, capabilities)`, `getTickets(author)`, `addTicket(author, message,
id)`, `viewedTicket(author, id)`, `removeTicket(id)`, `sendRequestInventory(id, username)`, `getPlayer():getRole():hasCapability(Capability.X)`,
`getBannedIPs()`, `getBannedSteamIDs()`, `requestUserlog(username)`, `addUserlog`, `removeUserlog`, `addWarningPoint`; events `OnNetworkUsersReceived`,
`OnRolesReceived`, `OnReceiveUserlog(username, log, counters)`, `ViewTickets`, `MngInvReceiveItems`, `RefreshCheats`.

## Harness

`python3 tools/oracle/mp_access_run.py --only admin_packets,admin_extra` (needs a free research slot); `tests/oracle/multiplayer/access/check_access.py`
checks the role table (T2) and the refusal rows. The codec round trip is `python3 tools/protocol/mp_codecs/roundtrip_access.py` over the captured
bodies in `.local/captures/net-<run id>/`.

## Not specified (open)

Roles edit (237) on the wire; the item save format inside 220 and 226; the PVP events packet 229 (people area); the Steam-id ban actions (6 and 7);
the effect of each cheat flag on the client; whether `ToggleInvincibleHimself` is used.
