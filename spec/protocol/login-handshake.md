# Login and connection exchange (login to "fully connected")

Ledger ids: protocol.login.001, protocol.login.auth.001, protocol.login.details.001, protocol.login.checksum.001,
protocol.login.charcreate.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: capture `cap12` (stock client against the stock no-Steam server through the proxy, 103.8 s,
`.local/captures/cap12/`; copy `.local/protocol/session1/`), capture `probe-login` (the scripted client
`tools/protocol/login_probe.py` against the stock server, eight connections: five refused (two version mismatches, a wrong password, a duplicate user, an empty password) and three
accepted that went on; `.local/captures/probe-login/`), the server's own connection
log of cap12 (`.local/captures/cap12/server_Logs/*connections.txt`, event names and times that line up with the packets
below to within 5 ms). Every packet layout in this file was decoded and re-encoded byte for byte by
`tools/protocol/packets.py` (`python3 tools/protocol/roundtrip.py .local/captures/cap12`, 0 differences). Rules that
the captures could not reach are marked **source only** (class E read: server login code, authentication lookup,
connection-details writer, checksum protocol, queue packet; see the provenance entry). Envelope, ids and shared
formats: [game-packet-envelope](game-packet-envelope.md). Transport: [raknet-transport](raknet-transport.md).

## Behaviour

After the transport handshake the client sends a login packet. The server checks the client version and the account,
and either refuses (an access-denied packet, then a disconnect) or answers with the spawn-region tables and a large
"connection details" download (server settings, sandbox options, mods, map name, start position, game time, world
dictionary). The client then runs a short script of requests: its saved characters, a place in the login queue, a
Lua/script file checksum comparison, five data downloads, and the map chunks around the start position. The player
creates a character (or picks one); the client sends the character to the server and the server answers with the saved
player. The client announces its player, the server answers with the player's identity and the rest of the world
state, and the session is "fully connected": from then on the client sends player updates and the server streams
objects, zombies and chunks.

## Inputs

Client: user name, password, server address and port, client version string (the game version with `.0`
appended, "42.22.0" in the pinned build), authentication type (1 in every observed login). Server: `Open` option (true by
default: new accounts are created on first login), `MaxPlayers` (32 in cap12), the account table, the LoginQueue options.

## Outputs

See the sequences below.

## Rules

### L1 The exchange, in order (cap12, seconds from the first datagram; user-paced steps vary)

| L1 | t (s) | Dir | Id | What |
|---|---|---|---|---|
| L1.1 | 0.00 | | | transport handshake ([transport](raknet-transport.md) T2 to T4) |
| L1.2 | 0.02 | c2s | 1 | login (L2) |
| L1.3 | 0.06 | s2c | 117 x4 | one spawn-region table per region (L7), indices 1 to 4 |
| L1.4 | 0.06 | s2c | 43 x131 | connection details, data download part type 3, data set 0, 133,350 bytes (L4) |
| L1.5 | 0.095 | c2s | 43 | the client's answer when the download is complete: type 3, data set 0, no more bytes (L4.5) |
| L1.6 | 3.2 | c2s, s2c | 4 | the client asks for saved character 0; the server answers "none" (L8) |
| L1.7 | every 10 s | s2c | 106 | clock sync, first at 5.6 s |
| L1.8 | 22.9 | c2s, s2c | 2 | login queue request and answer "enter at once" (L9) |
| L1.9 | 23.5 | c2s, s2c | 0 | checksum report and the server's verdict (L5) |
| L1.10 | 24.4 | c2s | 194, 294, 218 | three body-less requests (iso-region full update, radio data, fishing data); the server answers 294 (436 bytes) and 218 (16 bytes) and, with the next steps, 193 region data |
| L1.11 | 23.2 to 25.2 | c2s | 43 | requests for data sets 1 to 5, one after the previous answer (L6) |
| L1.12 | 25.4 on | c2s, s2c | 41, 40 | chunk request lists and chunk data (packets-first-set P3); the global objects (144) and tile objects (197) near the start arrive in the same window |
| L1.13 | 28.6 | c2s, s2c | 5 | character creation (L10) |
| L1.14 | 29.1 | c2s, s2c | 3 | login queue done: the client reports its loading time; the server answers 0 |
| L1.15 | 30.4 | c2s | 6 | player connect: player slot, view range, flags (L11) |
| L1.16 | 30.4 | s2c | 7, 39, 187, 188, 222, 269, 270, 275, 277, 110, 75, 192 | the world state for the new player (L11) |
| L1.17 | 30.4 | c2s | 100, 187, 209, 210, 208, 216, 297 | time sync, scoreboard request, skill levels, equipped radio frequencies, mod data request, chunk object state request, radio sync |
| L1.18 | 30.6 on | | | steady state (E5.5 in the envelope doc) |

The server's own log of cap12 lists its steps with times: `login` 0.04 s, `client-connect` 0.05 s, `connection-details` sent
0.05 s, `login-queue-request` 22.9 s, `login-queue-done` 29.1 s, `player-connect` 30.4 s, `fully-connected` 30.4 s. The server
treats a chunk request (L1.12) or a data request (L1.11) as valid only after the login queue request (L1.8) was
received: **source only** says it kicks a client that asks earlier. The scripted client in `probe-login` asked for the
profile (L1.6) and the queue (L1.8) in that order and got normal answers.

### L2 Login (id 1, client to server)

| L2 | Field | Type | Meaning |
|---|---|---|---|
| L2.1 | user name | string | trimmed of white space by the server (source only) |
| L2.2 | password | string | **bcrypt hash**, 60 characters (L3), or the empty string when the user typed none |
| L2.3 | client version | string | "42.22.0" in cap12. The server compares it for exact equality with its own version string (also "42.22.0") after trimming white space |
| L2.4 | authentication type | i32 | 1 in cap12 and in every scripted login. 2 means second-factor or Steam style login that does not need a password, 3 means password and second factor (**source only**) |

Reliability: reliable ordered, channel 0 (one packet, 87 body bytes in cap12). Nothing else is sent before it; a
client may send it in the same millisecond as the last handshake message (probe: accepted).

### L3 Password field

The field is `bcrypt(cost 12, salt "$2a$12$O/BFHoDFPrfFaNPAACmWpu", lowercase hexadecimal MD5 of the password's bytes)`
written in the usual 60-character form: the 29-character prefix `$2a$12$O/BFHoDFPrfFaNPAACmWpu` is the fixed public salt, the
remaining 31 characters are the digest. The salt is a constant of the game (it is the same in every login, and in cap12
the field starts with exactly this prefix). Reproduced: for the plain password `pzrcapture1`,
MD5 `6d94302e73c0282a64b3682d64a5bbf9`, bcrypt gives the cap12 field `$2a$12$O/BFHoDFPrfFaNPAACmWpuXn.Bs29hZt9qag0g1hXngnCjomw/5kW`, checked with the
system bcrypt (`tools/protocol/login_probe.py` function `password_hash`). The hex string uses two lowercase digits per
byte; the bytes hashed are the password's bytes in the platform default encoding (ASCII only was verified). An empty password is sent as an empty string without hashing (source only; the probe's empty-password login got
`UserPasswordRequired`). The server stores the field **as received**: it never sees the plain password, and the
server's stored value for an account is this same string.

### L4 Connection details download (id 43)

Body of every download message: type u8, data set u8. Types: 1 request (client to server, no more fields), 2 full data
(the rest of the body is the data; used when the data is under 1,024 bytes), 3 part data, 4 part acknowledgement
(client to server, no more fields). Data sets: 0 connection details, 1 zombie outfit descriptors, 2 player-zombie
descriptors, 3 radio data, 4 world map data, 5 visited-area map data.

| L4 | Rule | Evidence |
|---|---|---|
| L4.1 | A part (type 3) carries total length i32, offset i32, part length i32, then that many data bytes. Parts are at most 1,024 bytes; part 0 starts at offset 0; parts arrive in order here | cap12: set 0 had 131 parts for 133,350 bytes; set 3 had 14 parts (13,380 bytes), set 1 had 4 (4,010), set 5 had 4 (3,922); no gaps |
| L4.2 | A set under 1,024 bytes is sent as one full data message (type 2) | cap12: set 2 (2 bytes: an empty list) and set 4 (5 bytes) |
| L4.3 | The server sends ahead without waiting; only after 204,800 bytes of one set does it wait for a part acknowledgement (type 4, set) from the client before it sends more | **source only** (no set reached that size) |
| L4.4 | The client asks for sets 1 to 5 in order, each after the previous one was complete. Set 1 request answered by parts, set 2 by full data, 3 by parts, 4 by full data, 5 by parts | cap12 23.2 to 25.2 s |
| L4.5 | When set 0 is complete the client sends one message with type 3 and data set 0 and nothing more (it sends back the type and data set of the message it just completed; the stock client does this for set 0 only). The server ignores it | cap12 (c2s 43, 2 body bytes `03 00`, once, 0.095 s); the server log shows no reaction |
| L4.6 | All sets use reliable, no ordering channel | cap12 |

**Connection details content (set 0).** Sections in this order, no padding between them:

| L4 | Section | Layout | Seen in cap12 |
|---|---|---|---|
| L4.7 | server details | host flag bool; max players i32; relay flag bool, and when true host id i64 + server name string (Steam only); player slot u8; the player's role (E4.4 in the envelope doc) | false; 32; false; 0; role "user" |
| L4.8 | game map | string, the map folder list as typed in the server ini | "Muldraugh, KY" |
| L4.9 | mods | count i32, then per mod three strings: mod id, workshop id, display name | 0 mods |
| L4.10 | start position | x i32, y i32, z i32 | (10745, 9412, 0) |
| L4.11 | server options | count i32, then count (key string, value string) pairs: the options a client may see | 137 pairs in alphabetical key order; names and values are the server ini's public options (`Open` true, `MaxPlayers` 32, `PVP` true, `Map` "Muldraugh, KY", `Mods` empty, `SpawnPoint` "0,0,0", `DoLuaChecksum` true, `LoginQueueEnabled` false, `AllowNonAsciiUsername` false, ...) |
| L4.12 | sandbox options | the sandbox option save (own format; includes the variable names seen in packet 43 as strings) | not decoded (starts at byte 4,082 of 133,350) |
| L4.13 | game time, erosion config, global objects (initial state), reset id (i32), the two poisonous plant names (strings), world dictionary (item and sprite id tables) | own formats, in this order | not decoded: the largest part by far |

L4.7 to L4.11: decoded and re-encoded to 4,082 bytes identical to the stream (`re_encode_equal` true). The game
version of a mod list entry and the Steam workshop list (a u16 count with u64 pairs between L4.8 and L4.9) exist only with Steam (**source only**).

### L5 Checksum exchange (id 0)

The client proves it has the same Lua, script and animation files as the server. All messages: kind u16, then:

| L5 | Dir | Kind | Body |
|---|---|---|---|
| L5.1 | c2s | 1 total | three strings: Lua digest, script digest, animation digest (32 hex characters each; the digests are properties of the install, so they match between client and server of one install) |
| L5.2 | s2c | 1 | three bools: Lua ok, script ok, animation ok |
| L5.3 | c2s | 2 group digests | first group u16, last group u16, then for each group in the range a u16 length and that many digest bytes (**source only**) |
| L5.4 | s2c | 2 | group u16, match bool (**source only**) |
| L5.5 | c2s | 3 file digests | group u16, file count u16, then per file path string, u8 length, digest bytes (**source only**) |
| L5.6 | s2c | 3 | group u16, path string, reason u8: 1 differs, 2 not on the server, 3 not on the client (**source only**) |
| L5.7 | both | 4 error | string (**source only**) |

Seen: kind 1 each way, once, all three ok. In `probe-login` a kind-1 message with wrong digests got all three bools false
(`lua_ok` 0, `script_ok` 0, `anim_ok` 0), after which the stock server (source only) gives the client a few seconds
before it removes it. The check is skipped on the server for roles that may bypass it or when the server option for
the Lua checksum is off (**source only**; the server option `DoLuaChecksum` was `true` in the cap12 connection details, and the stock client passed it).
The digests are computed over the server's media files; an implementation that wants to accept any client can answer
kind 1 with three true bools.

### L6 Order of the requests

The client sends the data requests (L4.4), the checksum (L5) and the chunk lists only after the login queue request (L1.8) and its answer. The server kicks a client that sends them before (**source only**); the cap12 order is the one in L1.

### L7 Spawn regions (id 117, server to client)

One message per region, sent straight after login: index i32 (1 based), then an E4.1 table: `name` (string), `file` (the
path of the region's spawn-point Lua file, string) and `points` (table: profession name to a list of tables with posX, posY,
posZ as f64). Four regions in cap12 (Muldraugh KY, West Point KY, Rosewood KY, Riverside KY; 16,775, 16,715, 16,711 and 16,775 body bytes, each
split into 12 transport pieces). Reliable, no channel.

### L8 Saved characters (id 4)

Client to server: the character slot, u8 (0 to 3). Server to client: exists bool, slot u8, and when exists: x f32, y f32, z f32, world version i32, dead
bool, user name string, character length i32 and that many bytes (the saved character, not specified). With
`exists` false the message is 2 bytes. The client asks for slot 0 first and, if the answer has `exists`, asks for slot
+1 until a "none" arrives (**source only**); cap12 and the probe saw only slot 0 and slot 7 (probe, out of range:
answered "none" with slot 7 echoed). Reliable ordered, channel 0.

### L9 Login queue (id 2)

Client to server: no body. Server to client: kind u8: 1 = enter now (no more bytes; the only value seen), 2 = place
in queue with place u8, max players i16, current players i16, zombie count i32, seven daily counters i32
(zombies killed by fire, zombies killed, players turned, players killed by fire, by zombie, by player, burned corpses),
server time (minutes u8, hour u8, day u8, month u8, year i16), six climate floats (temperature, humidity, rain, wind speed
in km/h, wind angle in degrees, fog) and season u8, moon phase u8 (**source only**). The server queues a client only when
the queue option (`LoginQueueEnabled`, `false` in cap12) is on and the server is full, or someone is already queued (**source only**). A queued client is told
its place again whenever it moves (**source only**).

Queue done (id 3): both directions carry one i64. Client to server: the time in milliseconds the client needed to load
the game (5,881 in cap12); the server frees the queue slot and answers 0 (cap12 and probe).

### L10 Character creation (id 5)

Client to server: slot u8, spawn region name string (the `name` of one L7 table, or `WithPlayer1`..`WithPlayer4` to spawn
next to a player of the same connection), then three saved structures (character description, worn clothing, human
visual: not specified here, bytes follow each other without length prefixes), then the trait count i16 and that many
trait names as strings. cap12: 704 body bytes; the region name decodes, the rest (687 bytes) is kept as a tail.
Server to client: slot u8, then the saved player (not specified here; 3,658 bytes).

The server places the player at a spawn point: in order, the `WithPlayer` rule, the server's `SpawnPoint` option when set to a
non-default value, a random point of the chosen region for the character's profession (falling back to the
unemployed list), and failing those a random spawn point of the map; the chosen point is shifted by half a tile
(0.5, 0.5) and z is that point's floor (cap12: point (10776, 9764, 0), player placed at (10776.5, 9764.5, 0)). A closed server
(`Open` false) refuses a user that has no account (kick). All rules **source only** except the placement of the cap12
player (the next PlayerUpdate shows x 10776.5, y 9764.5, z 0). The random draw of the spawn point is not specified.

### L11 Player connect (id 6) and the answer (id 7)

Client to server: slot u8, view range u8 (the client's chunk grid width: 13 in cap12; the server limits it to 12 to
20 and uses range/2 + 2 as the radius it keeps the client informed within; **source only** for the clamp), flags u8 (0).
Server to client, to the player itself (id 7): player id i16 = -1 (marks the own-player form), slot u8, online id i16, the game
time (own format), then the player's fields (position as three f32, name, role, ...; saved structures). cap12: the
form with id -1, 419 body bytes; the first 5 bytes decode, the rest is a tail. Other players receive the other form (id = the new player's online id); not in cap12.
The server then sends: map cells loaded (39), scoreboard (187), weather (188), extra info (222), chat set-up
(269, 270, 275, 277), meta data (110: safehouses, zones, factions), towing state (75), puddles (192), and objects. The
connection is "fully connected" for the server after this answer.

### L12 Refusals (id 102 access denied, then transport 0x15)

Server to client, reliable, no channel: one string `Code` or `Code##arg1##arg2##arg3`; the server then sends the
transport disconnect notification (0x15) in the same millisecond ([transport](raknet-transport.md) T4.6). The client
turns `Code` into a message with the translation key `UI_OnConnectFailed_<Code>` and the args. Reproduced against the stock
server in `probe-login`:

| L12 | Trigger | Reason string sent |
|---|---|---|
| L12.1 | client version string differs | `ClientVersionMismatch##<client version>##<server version>` (seen: `ClientVersionMismatch##41.78.16##42.22.0`) |
| L12.2 | account exists and the password field differs | `InvalidUsernamePassword` (seen) |
| L12.3 | the user is already connected (same name, any password that passes L12.2) | `AlreadyConnected` (seen) |
| L12.4 | password field empty on an open server with authentication type other than 2 | `UserPasswordRequired` (seen) |

The following reasons exist and were not triggered (**source only**): `NonAsciiCharacters` (unless the server allows
non-ASCII names), `InvalidUsername` (the name is not a valid user name, or it differs from an existing account only in
letter case), `Banned` or `BannedReason##<text>` (a banned account, or a banned address for non-loopback clients),
`UnknownUsername` (closed server, no account), `WrongAuthenticationMethod` (the account was made with another
authentication type), `DuplicateAccount` (the account has a stored password and an empty one arrives; reachable with
authentication type 2 only, because an empty password is otherwise `UserPasswordRequired` first),
`MaxAccountsReached` (Steam only), `ServerFull` (player count at the maximum and no "may always join" capability),
`Ping` (average ping above the server's limit), `Server is too busy.` (overloaded server with the deny option), and
`AccessDenied` as the generic text. The order of the checks is: version, then the account checks, then the duplicate
connection check, then server full, then ping (**source only**).

First login of a new name on an open server creates the account with the received password field (probe: `probe1`
to `probe4`, each accepted on first login; the second login of `probe2` with another hash was refused). The user's role
is the default "user" role (E4.4) unless the account table says otherwise.

## Ranges and edge cases

- Password field length: the server compares strings; any string is accepted for a new account on an open server (probe used a 60-character
  string with an arbitrary digest part). A stock client always sends a valid bcrypt form.
- User name: any string passes the transport; the server trims it (white space) before use (source only). Names with non-ASCII characters are
  refused unless the `AllowNonAsciiUsername` option is true (source only).
- The client version string must match exactly: "42.22" or "42.22.0 " fails or passes only through the trim rule above.
- Several local players (split screen) use slots 0 to 3 on one connection; cap12 used slot 0 only.
- A client may disconnect at any point; no explicit leave message exists in the first set (the server's timeout is not measured).

## Randomness

None at this layer (the spawn point choice in L10 is random over a region's list; not specified here).

## Lua-visible API

`serverConnect(user, password, ip, localIP, port, serverPassword, serverName, useSteamRelay, doHash, authType, secretKey)` starts a
connection (the capture driver's mod calls it through the connect screen with `doHash` true and `authType` 1).
Events: `OnConnectionStateChanged`, `OnConnected`, `OnConnectFailed(message)` (carries the L12 text),
`OnGameStart`. When `doHash` is false the password string is sent as given (**source only**).

## Harness

`python3 tools/protocol/roundtrip.py .local/captures/cap12` (every packet in L1 decodes and re-encodes; the details download
reassembles to 133,350 bytes and its sections L4.7 to L4.11 decode and re-encode). `python3 tools/protocol/login_probe.py --port <proxy port>
--case {version_mismatch,login_flow,bad_password,duplicate,empty_password}` against `python3 tools/protocol/capture.py --serve-only
--server-port <p> --proxy-port <q>` reproduces L12.1 to L12.4 and the L5, L8, L9 answers without a game client.

## Not specified (open)

Sandbox options, game time, erosion, global-objects initial state and the world dictionary inside the connection details
(L4.12, L4.13); the saved structures inside character creation and the connected-player answer (L10, L11); the digest
algorithms of L5.1; the second-factor login packets (ids 10 to 12); Steam login; the kick and ban packets.
