# Accounts, login refusals, idle and kick rules, reconnect, second factor, split-screen join, ping

Ledger ids: mp.accounts.001 to mp.accounts.030 (rules A1 to A16 below), net.packet.8, 9, 10, 11, 12, 102, 105, 108, 115, 116,
232, 259, 260 (the wire layouts in A14)
Tier: exact (strings and rules), statistical (timings)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: oracle runs of `tools/oracle/mp_access_run.py` against the stock dedicated server through `tools/oracle/mp_run.py`, results in
`.local/golden/multiplayer/access/<run id>.jsonl` (never committed): `20261108T040108Z-551e15` (first pass), `20261108T040615Z-61730f`
(main pass), and `20261108T042709Z-cdeeac` (follow-up: server full with MaxPlayers 1, ping limit reason, connection-attempt timeout 20.2 s, extra-info relay). Scratch server: no Steam, debug off, the account `admin`
with the password given on the command line, bots from `tools/protocol/bot.py` and raw login clients from `tools/protocol/login_probe.py`.
Packet bodies decode and re-encode byte for byte with `tools/protocol/mp_codecs/access.py` (checked on server output for 228, 235, 238, 221).
This file extends [login-handshake](login-handshake.md) (L1 to L12); where both speak, this file is newer. Roles, capabilities, admin packets:
[admin-tools](admin-tools.md). Commands: [admin-commands](admin-commands.md). Anti-cheat kicks: [anti-cheat](anti-cheat.md).

## Behaviour

A connection is a TCP-less RakNet session; the server decides on the login packet (id 1), keeps or ends the session, and later removes it on
a kick, a ban, a timeout or a disconnect. Accounts live in a small SQLite database next to the world: the account table is called
"whitelist" and holds every account, whether the server is open or closed. The server never sees plain passwords: it stores and compares the
client's 60-character bcrypt text (login-handshake L3).

## Rules

### A1 The server databases (observable layout)

| A | Rule | Source |
|---|---|---|
| A1.1 | User database: `<cachedir>/db/<servername>.db`, SQLite. Created at the first start; the account named by `-adminusername` (default `admin`) is created then with the role admin and the password given by `-adminpassword` (stored as bcrypt of the MD5 hex, like a client login). A later start with `-adminpassword` rewrites that account's password. | oracle (file present, row 1 = admin, role 7); server-options F3 |
| A1.2 | Tables of the user database, with columns in order. `whitelist`: id INTEGER PRIMARY KEY AUTOINCREMENT, world TEXT (the save name, = server name), username TEXT, password TEXT, lastConnection TEXT (`yyyy-MM-dd HH:mm:ss`, local time of the last login; empty for accounts never used), role INTEGER (a `role.id`), authType INTEGER (1 password, 2 second factor, 3 both), googleKey TEXT, steamid TEXT, ownerid TEXT, displayName TEXT; unique indexes on id and username. `bannedip`: ip TEXT, username TEXT, reason TEXT. `bannedid`: steamid TEXT, reason TEXT. `allowedsteamid`: steamid TEXT. `userlog`: id, username, type TEXT, text TEXT, issuedBy TEXT, amount INTEGER, lastUpdate TEXT. `tickets`: id, message TEXT, author TEXT, answeredID INTEGER, viewed BOOLEAN. `role`: id, name, description, colorR/G/B REAL, readonly BOOLEAN, position INTEGER. `capabilities`: name TEXT (the capability name), role INTEGER. `defaultRoles`: name TEXT (`defaultForBanned` ... `defaultForAdmin`), role INTEGER. A fresh database holds 7 roles, 248 capability rows and 9 default rows. | oracle (schema dump `after_first_logins.users`) |
| A1.3 | Player database: `<cachedir>/Saves/Multiplayer/<servername>/players.db`, SQLite, table `networkPlayers`: id, world, username, playerIndex (0 to 3: the split-screen slot), name, steamid, x, y, z (FLOAT), worldversion INTEGER (251 in this build), data BLOB (the saved character, about 3.5 KB for a new one), isDead BOOLEAN, splitUsername. Also an empty `localPlayers` table. One row per (user, slot). Written at character creation, on disconnect and on the world save. Format of `data`: the saved-player bytes (see [login-handshake](login-handshake.md) L10 and `spec/save/`). | oracle (schema dump `after_first_logins.players`) |
| A1.4 | Account rows are matched by exact user name for the account itself and by lower-cased name for the login check (A2.4). | oracle (refusal `case_variant_name`) |

### A2 Login decision order and refusal strings

The login packet (id 1, L2) is judged in this order. Every refusal is packet 102 with the string, then the server drops the connection
(L12). The strings are translation keys `UI_OnConnectFailed_<string>` on the client; the English texts are in the shipped `UI.json`.

| A | Step | Condition | String sent | Source |
|---|---|---|---|---|
| A2.1 | version | the text differs from the server's game version plus `.0` (`42.22.0`) after trimming | `ClientVersionMismatch##<client>##<server>` | oracle (`41.78.16`, `42.22` both refused) |
| A2.2 | steam | only on a Steam server: no validated Steam session | `AccessDenied` | source only |
| A2.3 | non-ASCII | the name cannot be written in plain ASCII and the option `AllowNonAsciiUsername` is false | `NonAsciiCharacters` | oracle (`Bär`) |
| A2.4 | name rules | the name is invalid (A3.2) | `InvalidUsername` | oracle (`q`, `bad;name`, `a.b`, `a@b`, `adminx`, 33 characters) |
| A2.5 | address ban | not on Steam, the client address is not `127.0.0.1` or `localhost`, and `bannedip` holds it | `BannedReason##<reason>` when the stored reason is non-empty, else `Banned`; the role used is "banned" | oracle (address 127.0.0.2: `BannedReason##wallhack`) |
| A2.6 | empty password | the field is empty, the server is open, and the authentication type is not 2 | `UserPasswordRequired` | oracle |
| A2.7 | closed Steam server | Steam, `Open` false, type not 2, name is not the admin account, and neither the Steam id nor the name is known | `UnknownUsername` | source only |
| A2.8 | account lookup | an account exists (names compared without letter case): banned role (no log-in capability) | `Banned` (the stored role is the default banned role, whose reason text is empty) | oracle (`relogin_banned`) |
| A2.9 | | the stored authentication type differs from the packet's | `WrongAuthenticationMethod` (the check does not stop the next one) | oracle (type 2 and 3 against a password account) |
| A2.10 | | stored type 1 or 3, stored password non-empty and different from the field | `DuplicateAccount` when the field is empty (unreachable after A2.6 except type 2), else `InvalidUsernamePassword` | oracle (`InvalidUsernamePassword`) |
| A2.11 | | stored password empty: the password comparison is skipped | (accepted; the field is stored as the new password, A3.5) | oracle (`wl2`: accepted with an empty field on a closed server); "any field" is source only (the second try hit `AlreadyConnected`) |
| A2.12 | no account | `Open` true: accepted (account created, A3). `Open` false: accepted only on a Steam server for a known Steam id; else | `UnknownUsername` | oracle |
| A2.13 | max accounts | Steam only: `MaxAccountsPerUser` reached for the Steam id | `MaxAccountsReached` | source only |
| A2.14 | duplicate | another connection already uses that exact user name in any split-screen slot | `AlreadyConnected` | oracle |
| A2.15 | full | the number of connected players is at or above `MaxPlayers` and the role lacks the can-always-join capability | `ServerFull` | oracle (`full1`) |
| A2.16 | case clash | no account has exactly this name but one exists with another letter case | `InvalidUsername` | oracle (`NEWA` against `newa`) |
| A2.17 | ping | `PingLimit` > 0, the connection's ping is above it, and the role lacks the can't-be-kicked-if-laggy capability | `Ping` (the anti-cheat log also gets a line) | oracle (limit 1 ms: three of three logins refused with `Ping`) |
| A2.18 | second factor | stored type 2 or 3 with a key: the login is held back, the server sends packet 12 and waits for packet 11 (A12) | | oracle |
| A2.19 | busy | Steam co-op slave only: the server is dropping packets and `DenyLoginOnOverloadedServer` is true | `Server is too busy.` | source only |
| A2.20 | no free slot | no free connection slot when the connection is registered | `ServerFull` | source only |

An accepted login continues with the connection details download (L4). `lastConnection` is set at that point. The order of A2.14 to A2.18 is the order of the source; the pairs A2.9/A2.10 and A2.14/A2.16 were seen on the wire.

### A3 Account creation, names and passwords

| A | Rule | Source |
|---|---|---|
| A3.1 | There is **no** `AutoCreateUserInWhiteList` option in this build (not in the 144-option table, not in the source). The only switch is `Open`: true (default) lets any valid new name log in and creates its account; false refuses unknown names with `UnknownUsername`. The older whitelist commands (`addusertowhitelist`, `addalltowhitelist`) are disabled; `adduser` and `removeuserfromwhitelist` are the live ones. | server-options table; oracle (`closed_unknown_name`) |
| A3.2 | A valid name: 2 to 32 characters (after trimming), not blank, none of `; @ $ , \ / . ' ?` or `"`, no NUL, does not start with `admin` (any case) unless it is exactly `admin`, and not matched by the bad-word filter. Spaces inside are allowed. A 32-character name was accepted; a 33-character name was refused. | oracle (`name_32_chars_new`, `name_with_space`, others refused); source for the list |
| A3.3 | A new account gets the default new-user role ("user"), authType from the packet (1), `world` = the server name, the received password field, no steam id. A first login with an empty field is refused on an open server (A2.6). | oracle (rows `newa`, `ann`) |
| A3.4 | `adduser <name> [<password>]` (console or chat) creates the same row with the password hashed by the client's function, or empty. A name already present in any letter case: `A user with this name already exists`. | oracle |
| A3.5 | After a successful login the received field is written to the account (the password write): for an account with a stored password this changes nothing (it matched); for an account with an empty stored password (made by `adduser` without password, or by an admin reset) the first login sets the password. | oracle (`wl2`, 231 reset password) |
| A3.6 | A banned name that never logged in can be created by `banuser <name>`: the row has role "banned" and a throw-away password, `lastConnection` empty. | oracle (`neverseen`) |
| A3.7 | `Open=false`: accounts made with `adduser` can log in (`wl1` with the right password accepted, wrong password `InvalidUsernamePassword`); an existing account keeps working; unknown names `UnknownUsername`. Switching `Open` back to true at run time takes effect for the next login (the option is read live). | oracle (`closed_*` cases) |
| A3.8 | Character creation (packet 5) on a closed server by a name without account, from a role without the can-always-join capability, kicks the connection with description `UI_Policy_Kick` and reason `UI_OnConnectFailed_AccessDenied`. | source only |

### A4 Duplicate login and "same account twice"

A second connection with an account that is already connected (same exact name, and the password matches) is refused with `AlreadyConnected`
(probe `same_account_twice`); the first connection is **not** disturbed and stays in the game. The check looks at all four split-screen name
slots of every connection. A connection that is being closed with a safe-quit delay (A9.3) still counts: logging in again during the delay is
refused with `AlreadyConnected` (oracle `relogin_during_delay`). A raw connection that was accepted and then abandoned without a disconnect
also keeps its name until the server drops it.

### A5 Server full, priority roles and the queue

| A | Rule | Source |
|---|---|---|
| A5.1 | "Connected players" counts every split-screen player of every connection whose role does not carry the hide-from-player-list capability. `MaxPlayers` is the larger limit (capped at 254). | oracle (`ping` answer shows MaxPlayers 32); source |
| A5.2 | A role with the can-always-join capability (observer, gm, moderator, admin) logs in when the server is full; user and priority do not. | oracle (`full1`); roles table |
| A5.3 | The login queue (login-handshake L9) is used when `LoginQueueEnabled` is true: a client that sends the queue request (id 2) is told "enter now" (kind 1) when nobody is queued, nobody is loading and the server is not full, or when it has priority and nobody with priority is ahead; otherwise it is queued (kind 2 with its place). Priority roles (the priority-login capability: priority, observer, gm, moderator, admin) have a separate queue served first. | source only |
| A5.4 | While queued, every queued client is sent its place again whenever anyone leaves the queue, and every 20 s with the server statistics. A queued client is not removed by the 5 s connection-attempt timeout. One client at a time is "loading": it must reach fully-connected within `LoginQueueConnectTimeout` seconds (default 60) or the next one is called. The queue is checked about every 3 s. A client that finishes loading sends queue-done (id 3) with its loading time; the server answers with 0 and calls the next. | source only |
| A5.5 | `LoginQueueEnabled` false (the default): every client is answered "enter now". | oracle (cap12) |

### A6 Idle, timeouts and the ping limit

| A | Rule | Source |
|---|---|---|
| A6.1 | A connection that has not logged in (no user name yet) is dropped by the server's housekeeping about 20 s after it connected (15 s grace plus 5 s), unless it is in the login queue or is waiting for a second-factor code (then 60 s). The housekeeping runs every 150 server cycles, so the real time is a little longer. | oracle: a raw client that connected and sent nothing was disconnected after 20.2 s (`no_login_dropped_after_s`); the 60 s case is source only |
| A6.2 | **Player-update timeout.** A fully connected player that sends no player update (packets 13/14) for 30 s is one anti-cheat violation of the type "player update"; the timer restarts after each violation. The anti-cheat option `AntiCheatPlayer` (default 2 = kick) turns the 4th violation into a kick: packet 115 with description `UI_Policy_Kick` and reason `UI_ValidationFailed`, user-log entry type Kicked. Measured: the 4 violations were logged 30.0 s apart and the kick came 120.3 s after the bot's login finished. The timer is reset by a received player update, by login, by a reload of options, while the player is dead or in a vehicle, and during a safe-quit delay. During the first 15 s after connecting no violation is counted. Roles with the can't-be-kicked-by-anti-cheat capability are only logged. | oracle `idle` (kick at 120.3 s, counters 1/4 to 4/4 in the server log) |
| A6.3 | Every other packet type counts as nothing here: a player that only sends pings, chunk requests or chat is still kicked. The bot's other keep-alive traffic (transport pings every 5 s) does not reset the timer. | oracle `idle` (bot kept transport pings running) |
| A6.4 | **Ping limit.** Once a second the server records each connection's ping. When at least 20 of the last 60 samples exceed `PingLimit` (milliseconds; 0 = off) and the player has been fully connected for 60 s, and the role lacks can't-be-kicked-if-laggy, the player is sent packet 115 (description `UI_Policy_Kick`, reason `UI_OnConnectFailed_Ping`) and disconnected, and the anti-cheat log gets a line. The check at login (A2.18) uses the average ping at that time. | source only for the 20/60/60 s numbers (not reproducible on loopback); oracle for the login check |
| A6.5 | The RakNet-level timeout (no datagram at all) is not specified here; see [raknet-transport](raknet-transport.md). | |

### A7 Kick

`kick <name> [-r "<reason>"]` (console, RCON, chat) and the admin-panel kick (packet 232 action Kick, A8) end the target's connection:

1. a user-log entry is written (type Kicked, the reason text or empty, issued by the kicker, amount 1; equal entries only raise the amount);
2. the target gets packet 115 (kicked): two strings, the description key and the reason text. Without a reason: `UI_Policy_Kick`, `` (empty). With a reason: `UI_Policy_KickReason`, the reason. The client shows `Translator(description)` followed by the reason (or the translation of the reason when it is a key);
3. the connection is closed at once; the player is removed as in A9.1.

A role with the can't-be-kicked-by-user capability answers `This user can't be kicked.` (console form) and nothing happens. The option `BanKickGlobalSound`
(default true) plays a global thunder sound for everybody when a player was found. Oracle: `kick` and `victim_packets` cases; Kicked rows in `userlog`.

### A8 Bans

| A | Rule | Source |
|---|---|---|
| A8.1 | **By user name** (`banuser`, 232 action Ban): the account role becomes the default banned role (an unknown name gets a new banned account), a Banned user-log entry is written (text = reason), the player is sent packet 115 with description `You were banned` (a literal text, not a key) and an empty reason, and disconnected. The next login: `Banned`. A role with can't-be-banned-by-user answers `This user can't be banned.`. `unbanuser` sets the role to the default user role. | oracle (`ban` cases, DB rows) |
| A8.2 | **By address** (`banuser <name> -ip`, 232 BanIP): requires the player to be connected. The address and the reason go into `bannedip` (ip, username, reason); then the user ban of A8.1 follows. Any login from that address (other names too) is refused: `BannedReason##<reason>` or `Banned` when the reason is empty. The address `127.0.0.1` / `localhost` is never checked, so loopback clients are not stopped by address bans. `banip <ip>` bans an address without a user (username empty); `unbanip <ip>` removes it; `UnBanIP` (232) removes the address and the name's rows. | oracle (client socket bound to 127.0.0.2) |
| A8.3 | **By Steam id** (`banid`, 232 BanSteamID): only on a Steam server (`Server is not in Steam mode` otherwise). Writes `bannedid` (steamid, reason), removes the id from `allowedsteamid`, and bans every account that carries the id. A banned Steam id is refused at the transport level of a Steam server before the login packet. | oracle for the not-Steam answer; source only for the rest |
| A8.4 | The anti-cheat can ban (policy 1): the same user ban plus the Steam ban on a Steam server, then packet 115 with description `UI_Policy_Ban` and reason `UI_ValidationFailed`. | source only (see anti-cheat) |
| A8.5 | The ban lists are read with packets 259 (banned addresses) and 260 (banned Steam ids), capability ban-unban-user: request has no body; the answer is a count i32 and per entry strings (259: user, ip, reason; 260: steam id, reason). | oracle (empty lists returned) |

### A9 Disconnect, reconnect and the safe-quit delay

| A | Rule | Source |
|---|---|---|
| A9.1 | When a connection ends the server saves each of its characters to the player database (position, inventory, state), releases the slot, tells every other client with packet 105 (player timeout: online id i16) and logs `disconnected player`. Observed delay from the client closing to the 105 reaching another bot: 0.6 s. | oracle `reconnect` |
| A9.2 | Logging in again restores the character as it was: same position (a bot walked 6 tiles, left, returned and was at the same square), same inventory (8 items before, 8 after, an axe added by Lua kept). The bot's profile request found the saved character, so it sent no character-creation packet and entered the world at the saved position. (The profile reply layout is login-handshake L8; after death it carries `dead`=1, A10.3.) | oracle `reconnect` |
| A9.3 | **Safe-quit delay.** When the safety system is on (`PVP` and `SafetySystem` true and `SafetyDisconnectDelay` > 0) and any of the connection's players has a safety cooldown or toggle running, the server does not remove the player at once: the character stays in the world as a disconnected player (no movement, no authority over zombies) for `2 x SafetyDisconnectDelay` seconds, then is removed as in A9.1 and 105 is sent. Measured with `SafetyDisconnectDelay=3`: the 105 arrived 6.28 s after the client closed. Logging in during the delay is refused with `AlreadyConnected` (A4). The delay ends early when the character dies (a hit by a player on a delayed player forces the removal). Server-side the timestamp can be pushed later (`addDelayToDelayedConnection`) by the hit code. | oracle `safequit` |
| A9.4 | A server shutdown (`quit` command, or the console closing) saves everything and sends packet 108 (server quit, no body) to every client, which then shows "Server shut down safely. Players and map data saved." and disconnects; a client that was cut off by a crash gets no 108. | oracle (`quit`: bot received `[108, 0 bytes]` then the close) |

### A10 Character creation, death and respawn

| A | Rule | Source |
|---|---|---|
| A10.1 | Spawn position of a created character (packet 5): (1) a region name `WithPlayer1` to `WithPlayer4` puts the character at the position of that split-screen slot of the same connection, only when `PlayerRespawnWithSelf` (the chosen slot is the creating slot) or `PlayerRespawnWithOther` (a different slot) is true and that slot has a character; (2) otherwise, when `SpawnPoint` is set to a value other than `0,0,0` and has three whole numbers, that point (else an error is logged and (3) is used); (3) otherwise a random point from the chosen region's list for the character's profession, falling back to the unemployed list; a point with cell coordinates is converted as cell x 300 plus the offset; (4) if the result is (0,0) a random point of the map's spawn list is used; (5) the option `SafehouseAllowRespawn` puts a player whose safehouse allows respawning into the middle of that safehouse. The character is placed at the point plus (0.5, 0.5), floor from the point, facing south-east. | source only (placement of the cap12 player: login-handshake L10) |
| A10.2 | The server writes the new character to the player database before it answers (packet 5 answer). A user can keep up to four characters (split-screen slots 0 to 3) per account; each slot is a separate row. | oracle (row per slot); source |
| A10.3 | **Death.** When the character's health reaches 0 the server sends the dying player packet 22 (player death, 876 bytes in the run), updates the row (`isDead` 1, kept position) and announces the death in server chat when `AnnounceDeath` is true. The character is not deleted. Logging in again returns profile reply `exists` 1 with `dead` 1 and the saved data; the client then offers character creation again, and creating a new character in the same slot replaces the row. | oracle `death` (22 received, profile `dead`=1) |
| A10.4 | `DropOffWhiteListAfterDeath` (default false): when true, a player's death deletes the account row (and that user's map-visited data) unless the role has can-always-join; the next login creates the account again on an open server (or is refused on a closed one). | source only |
| A10.5 | `PlayerRespawnWithSelf` / `PlayerRespawnWithOther` default false. | server-options |
| A10.6 | When an account has a dead character in a slot and a second character in another slot, only the slot asked for is replaced. | source only |

### A11 Split-screen join (ids 8 and 9)

A second to fourth local player on one connection is added with packet 8 (connect coop), answered by packet 9 (connected coop). Layout in A14.
Answers seen with a logged-in bot (oracle `coop`, 8 cases): granted for a free slot with a fresh name; `Coop player 1/4 already exists` for slot 0
(or any slot whose player is alive); `No username given`; `User "<name>" already connected` when another connection or slot has that name;
`Invalid coop player index` for index outside 0 to 3; `Coop players not allowed` when `AllowCoop` is false (checked first, for index above 0
only); `Server is full` when the player count is at `MaxPlayers`; `Coop player login wasn't received` for stage 2 without a stage 1. Stage 2
(player data) behaves as packet 6 for that slot. A granted slot gets online id `slot x 4 + index` (index 1 gives 5 for a connection whose first
id is 4); the position is the x, y the client gives.

### A12 Second factor (ids 10, 11, 12)

| A | Rule | Source |
|---|---|---|
| A12.1 | **Registering a key** (packet 10 from a client that is not logged in): user, password field, base-32 key text, client version, authentication type. The server compares the version with the version number **without** the trailing `.0` (`42.22`), checks the credentials like a login (A2) and stores the key in `googleKey` (creating the account when open and unknown). Answer: packet 10 with `QR key registered successfully` (source only: in the run the first registration was the version-mismatch case, which stored the key but showed only the refusal), then the connection is closed; `Registration failed. Google key already exists` when the account has a key; `The user <name> is not in whitelist` when the update found no row. A wrong version sends the refusal `ClientVersionMismatch##<client>##<server>` **and then still registers the key** (the check does not stop processing). Authentication type 2 or 3 in the packet becomes the account's type. | oracle `second_factor` (key present in `whitelist.googleKey`, authType 2; second try answered `Registration failed. Google key already exists`) |
| A12.2 | **Logging in with a key**: the login packet with authentication type 2 (or 3 with the password) for such an account passes the checks and the server answers with packet 12 (google auth request, no body) instead of the connection details. The client then sends packet 11 (user name, code). | oracle |
| A12.3 | The code is the standard time-based one-time password: HMAC-SHA1 over the 30-second counter with the base-32 key, 6 digits (RFC 6238). A correct code continues the login (the spawn regions and details follow); a wrong code answers packet 102 `InvalidGoogleAuthCode` and closes; a missing key answers `GoogleSecretKeyIsAbsent`. | oracle (right code: 117 followed; wrong: 102) |
| A12.4 | Packet 11 is not checked for a login state. A fully connected player that sends it gets `GoogleSecretKeyIsAbsent` (its account has no key) and is disconnected; for an account with a key a valid code re-runs the connection start. A clean-room server may answer packet 11 and packet 10 as above and must not crash on them. | oracle (`gkx`: 102 then closed) |
| A12.5 | `ResetTOTPSecret` (packet 231) clears the key. | source / oracle (action accepted) |
| A12.6 | Packets 10, 11 and 12 need no capability (they are valid before login). | source |

### A13 Server browser, ping packet and Steam fields (observable with `-nosteam`)

| A | Rule | Source |
|---|---|---|
| A13.1 | The ping packet (116) is sent by clients that browse servers: the body is one string (the client's address text). The server answers with the same string, then the number of connected sessions i32 (every connection, logged in or not) and `MaxPlayers` i32. The packet needs no login. Seen: text `10.1.2.3`, connections 3 or 4, max 32. | oracle `ping` |
| A13.2 | Without Steam the server announces itself to the public list only when `Public` is true (a web request outside this spec). With Steam the server publishes: server name = `PublicName`; keys `description`, `version` (= `42.22`), `open`, `public`, `pvp` as "1"/"0" or text, `mods` (the mod list cut at 128 characters at a mod boundary), `modCount`, `lastWipe`; tags `hidden` (when not public), `hosted` (co-op host), `vanilla` or `modded`, `closed`, `pvp`, and `VERSION:<version>`. A browser reads the player count and maximum from the Steam query. A clean-room server for non-Steam clients needs none of this. | source only |
| A13.3 | The connection details (L4.7) carry the Steam fields of the account: `host flag`, `relay flag`, and the player's role. A non-Steam server writes no Steam ids; the account columns steamid and ownerid stay NULL, and the user list shows an empty Steam id (`""`) and connection type 1 for raknet. | oracle (228 rows) |
| A13.4 | Lobby, voice and friend invites belong to Steam and the invite system; not observable here. | source only |

### A14 Wire layouts of this file (all lengths: i16 string length, big endian; enums one byte)

| A | Id | Direction | Fields |
|---|---|---|---|
| A14.1 | 8 connect coop | c2s | stage u8; slot u8; stage 1: name string, x f32, y f32; stage 2: slot u8, view range u8, flags u8 (the packet-6 fields). Reliable (2), channel 0, priority 1. Accepted by the stock server (bot-built). |
| A14.2 | 9 connected coop | s2c | granted bool; slot u8; reason string when not granted. Seen from the stock server (7 refusal texts and 1 grant). |
| A14.3 | 10 google auth key | c2s | user, password field, key, version, authentication type i32. s2c: message string. Seen from the stock server. |
| A14.4 | 11 google auth | c2s | user, code. |
| A14.5 | 12 google auth request | s2c | no body. Seen. |
| A14.6 | 102 access denied | s2c | reason string (login-handshake L12). Seen with 15 distinct strings. |
| A14.7 | 105 player timeout | s2c | online id i16. Seen. |
| A14.8 | 108 server quit | s2c | no body. Seen (0 bytes). |
| A14.9 | 115 kicked | s2c | description string, reason string. Seen: `UI_Policy_Kick` / ``, `UI_Policy_KickReason` / `<text>`, `You were banned` / ``, `UI_Policy_Kick` / `UI_ValidationFailed`. |
| A14.10 | 116 ping | c2s: string. s2c: string, connections i32, max players i32. Seen. |
| A14.11 | 232 ban / unban user action | c2s | action u8 (0 Kick, 1 Ban, 2 UnBan, 3 BanIP, 4 UnBanIP, 5 UnBanIPOnly, 6 BanSteamID, 7 UnBanSteamID), user (or Steam id or address) string, argument (reason) string. Reliable ordered. Accepted by the stock server; the answer is a refreshed user list (228) for roles with network-user capability. |
| A14.12 | 259, 260 ban lists | c2s empty; s2c as A8.5. |

### A15 Access levels

The access levels ("roles") are data in the user database (A1.2), edited by packet 237 and the Lua panel; the shipped set and the capabilities of
each are in [admin-tools](admin-tools.md) A2. The setaccesslevel help text lists "Admin, Moderator, Overseer, GM, Observer"; there is no
role named "overseer" in the table: the default-overseer slot points to "gm". The command accepts the exact lower-case role names only.

### A16 Remote administration

RCON (TCP) and the command syntax are in [admin-commands](admin-commands.md) K11. Authentication of the RCON port is its own password
(`RCONPassword`), unrelated to accounts.

## Ranges and edge cases

- A 60-character password field of arbitrary content is accepted for a new account; the server never validates the bcrypt form.
- An account with a banned role cannot be revived by a correct password; only the role change does.
- `Open` is read at each login; changing it with `changeoption` takes effect at once. `MaxPlayers` the same.
- A player who logs in with split-screen name slots uses the slot-0 name for `AlreadyConnected`; each extra slot checks its own name in packet 8.
- Capabilities of a role that no longer exists default to the user role when read.

## Randomness

Spawn point choice (A10.1 steps 3 and 4) is uniform over the list; not specified further.

## Lua-visible API

`serverConnect(...)` and events `OnConnectFailed(message)`, `OnConnectionStateChanged`, `OnGoogleAuthRequest`, `OnQRReceived(message)`,
`OnRolesReceived`, `OnNetworkUsersReceived`; `getUsers()`, `requestUsers()`; `sendGoogleAuthKey`-style calls are in the connect screen Lua
(`serverConnect` with `authType` 2).

## Harness

`python3 tools/oracle/mp_access_run.py [--only SCENARIO,...]` (needs a free research slot, about 12 minutes for everything).
`python3 tests/oracle/multiplayer/access/check_access.py` re-runs the refusal rows (A2) and compares with the golden refusal file.

## Not specified (open)

Steam login and the Steam server query, the Discord bridge, the exact real-time value of A6.1, the 20/60/60 s numbers of A6.4 (loopback ping
cannot exceed any useful limit), the bytes of the saved character (`spec/save/`), and the order of A2.16 against A2.17 for a name that is both
a case clash and at the player limit.
