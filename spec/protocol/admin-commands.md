# Server console, RCON and chat slash commands

Ledger ids: mp.commands.001 to mp.commands.010 (rules K1 to K11) and mp.commands.cmd.<name> (one row per command class; see
`.local/mp/frag/commands/ledger.tsv`)
Tier: exact (answers are text; the effects are specified per command and checked where the harness could observe them)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Evidence: golden file `.local/golden/multiplayer/commands/golden.jsonl` (597 rows in 19 groups, never committed), made by
`tests/oracle/multiplayer/commands/commands_run.py --record` against the stock dedicated server through `tools/oracle/mp_run.py`
(run ids in the `.local/mp/` fragment `inventory.md`). The runner types every case on the server console (channel C), as the admin account
in chat (A), as a plain user in chat (U), through RCON (R), and runs the permission matrix. `tests/oracle/multiplayer/commands/commands_run.py
--check` re-runs the read-only groups and compares. Machine-readable list of the 67 command classes and their 76 names, aliases and the
capability each needs: [admin-commands.tsv](admin-commands.tsv). Roles and capabilities: [admin-tools](admin-tools.md). Chat transport
(packets 113, 272, 273): [packets-second-set](packets-second-set.md) H2 and the chat spec of the people area.

## Behaviour

The server accepts command lines from three places and runs them one at a time on its main loop:

1. its console (a line typed on standard input; the server first prints `command entered via server console (System.in): "<line>"`),
2. the RCON TCP port (K11), and
3. a chat line that starts with a slash, which the client sends as packet 113 (receive command) with the whole line including the slash.

A line is first offered to the client-side chat commands (K3, chat only), then to the server commands. The command is looked up by name,
its arguments are parsed against the command's argument forms, the sender's role is checked against the capability that form needs, and the
command runs and answers with one text. In chat the answer is sent back as a server-chat message (packet 273) to the sender only; on the
console it is printed; through RCON it is the body of the response.

## Rules

### K1 Lookup

| K | Rule | Source |
|---|---|---|
| K1.1 | The command name is the first token of the line, matched case-insensitively against the start of the line followed by a word boundary. `HELP kick` works; `kickx ann` does not match `kick`. | oracle help08, unknown05 |
| K1.2 | Names are tried in the fixed order of the table in [admin-commands.tsv](admin-commands.tsv) (row order); the first match wins. Disabled commands (`connections`, `addalltowhitelist`, `addusertowhitelist`) are skipped, so their names answer as unknown, and `list` belongs to the animal listing (K7). 67 command classes carry 76 names (72 enabled). | oracle unknown02 to unknown04; source for the order |
| K1.3 | An unknown name answers `Unknown command <line>` where `<line>` is the text after the slash (chat) or the whole line (console, RCON). A lone `/` answers `Unknown command ` and `/ help` answers `Unknown command  help`. | oracle unknown01, chat_admin42 to 44, rcon03 |
| K1.4 | Console and RCON lines run as the account `admin` with the admin role (every capability), with no connection. Commands that need a player of their own (`additem`, `addkey`, `addvehicle` without a target, `alarm`, `thunder`, `lightning`, `createhorde`) answer a "pass a name" text in that case (K6). | oracle players04, players10, world16, horde02, horde15 |
| K1.5 | A chat line runs as the sender with the sender's current role. Client-side commands (K3) are tried first. | oracle chat_user13 to 20 |

### K2 Argument parsing and permission order

| K | Rule | Source |
|---|---|---|
| K2.1 | The line is split on white space; a double-quoted piece is one argument and the quotes are removed. The first piece is the command name. Single quotes do nothing. A message with spaces must be quoted: `servermsg Hello world` is **not** accepted (it answers the help text), `servermsg "Hello world"` is. | oracle world20, world21 (and the quoting group) |
| K2.2 | Each command has one or more argument forms: required arguments (each a pattern: any text, a word, whole number, `-true`/`-false`, an IPv4 address, `x,y,z`), then at most one optional argument. A form matches when every required argument matches in order and either no argument is left, or the optional argument matches. | oracle; source for the patterns |
| K2.3 | **Quirk:** once a form has an optional argument, further arguments after it are not checked: `help 1 2` is treated as `help 1`. Without an optional argument, an extra argument makes the form fail (`players extra` answers the help text of `players`, `quit extra` the help of `quit`). | oracle help05, unknown06, chat_admin37 |
| K2.4 | When no form matches the answer is the command's help text (K4), or `Can't parse arguments of command "<line>"` for the three commands that have no help text (`clear`, `debugplayer`, `grantadmin`, `removeadmin`; of those only `debugplayer` was seen to reach this). | oracle players42, chat_user23 |
| K2.5 | The permission check comes after parsing: a sender without the capability of the matched form gets `Player "<name>" has not right to execute "<line>" command` (the line as typed, without the slash). A sender whose line does not parse gets the help text instead, even without the capability. | oracle chat_user02 to 12, chat_user23 |
| K2.6 | The required capability is that of the form that matched when a command has several (`teleport <user>` needs teleport-to-player, `teleport <user> <user>` needs teleport-player-to-player). The console is never refused. | oracle matrix; source |
| K2.7 | Multi-line answers use `\n` on the console and RCON and the text ` <LINE> ` (space, the marker, space) in chat, where the client turns it into a line break. | oracle info13 / chat_admin34, rcon01 |

### K3 Client-side chat commands (chat only, tried before the server commands)

| K | Command | Answer | Source |
|---|---|---|---|
| K3.1 | `card` | `<user> drew <a card name>` (a random card; also a sound near the sender); sent to every chat member | oracle chat_admin40, chat_user14 |
| K3.2 | `roll <n>` | `<user> rolls a <n>-sided dice and obtains <r>` with r drawn from 0 to n-1 (random); with no argument or a non-number: `If you have dice, you can roll a random number - up to 100. Use: /roll 6` | oracle chat_admin38, 39, chat_user13, 15 |
| K3.3 | `changepwd <old> <new>` | changes the sender's stored password field when `<old>` equals the stored field exactly (the stored field is the client's bcrypt text, so a typed plain word never matches); answers `Your new password is <new>` or `Wrong password for user <name>`; wrong argument count: the option text for changepwd | oracle chat_admin41, chat_user16, 17 |
| K3.4 | `safehouse release` | needs the safehouse options (`PlayerSafehouse` or `AdminSafehouse`); answers `Safehouses are disabled on this server.`, `You don't have a safehouse.`, `Only owner can release safehouse`, `Only admin or moderator may release safehouses`, or `Safehouse released`. Any other argument: `Release a safehouse you own. Use /releasesafehouse` | oracle chat_user19; source for the rest |
| K3.5 | `dragons`, `dance` | `Sorry, you don't have the required materials.`, `Stop kidding me...` | source only (not run) |

### K4 The help command

| K | Rule | Source |
|---|---|---|
| K4.1 | `help <name>` answers the help text of that command (translation key `UI_ServerOptionDesc_<X>` of the shipped English file; the exact texts are the third column of the tables below). Unknown name: `Unknown command /<name>`. | oracle help02 to help08 |
| K4.2 | `help` alone answers `List of server commands : ` followed by one entry per command that has a help text, sorted by name in plain character order (upper-case letters sort before lower-case: `checkModsNeedUpdate` comes before `clear`-less lower-case names and `settimespeed` before `setaccesslevel`), each entry `* <name> : <help text>` after the separator of K2.7. 61 entries. The commands without a help text (`clear`, `debugplayer`, `grantadmin`, `removeadmin`) are not listed. | oracle chat_admin01 (60 separators), help01 |
| K4.3 | The `log` help text contains two placeholders. Console only: the server prints a missing-argument translation warning line before the answer (`Translator.reportMissingArgumentsFromPastAbuse> ...`). The help list shows the placeholders raw (`Use /log %1$s %2$s`). | oracle help01, info08 |

### K5 Permission matrix (oracle)

Probe lines typed in chat by a bot whose role was set with `setaccesslevel` (A = ran, D = the "has not right" answer). Matrix rows from
`.local/golden/multiplayer/commands/golden.jsonl` group `matrix` (6 roles x 48 probes = 288 rows; 20 rows keep only the start of a long answer; 0 differences from the capability table of
[admin-tools](admin-tools.md) T2).

| Probe | user, priority | observer | gm | moderator | admin |
|---|---|---|---|---|---|
| `players`, `showoptions`, `godmod -false`, `invisible -false`, `noclip -false`, `teleportto x,y,z`, `teleport <user>` | D | A | A | A | A |
| `teleportplayer`, `additem`, `addxp`, `alarm`, `chopper stop`, `gunshot`, `startrain`, `stoprain`, `thunder`, `lightning`, `stopweather`, `startstorm`, `addkey` | D | D | A | A | A |
| `removeitem`, `createhorde`, `kick`, `banuser`, `unbanuser`, `servermsg` | D | D | D | A | A |
| `setaccesslevel`, `adduser`, `addsteamid`, `addvehicle`, `stats`, `log`, `voiceban`, `addtosafehouse`, `removezombies`, `remove`, `checkModsNeedUpdate`, `removemapsymbolsforuser` | D | D | D | A | A |
| `save`, `changeoption`, `reloadoptions`, `settimespeed`, `worldgen`, `debugplayer` | D | D | D | D | A |
| `help`, `list`, `clear`, `roll` | A | A | A | A | A |

`priority` has exactly the capabilities of `user` for commands. The moderator role lacks the capabilities save-world, quit-world,
change-and-reload-options, reload-Lua, bypass-checksum, roles-write and connect-with-debug (so `save`, `quit`, `changeoption`, `reloadoptions`,
`reloadlua`, `reloadalllua`, `settimespeed`, `worldgen` (save-world), `debugplayer` are admin-only), and the movables cheat.

### K6 Commands, by group

Answer texts are exact (`<x>` is the typed value). "Help" means the help text of the command from the tables in K10. A row's last column
gives the oracle case id in the golden file.

**Users and accounts** (capability: network-users for add/set password/steam id; access level for grant/set level)

| Command (aliases) | Forms | Answers | Case |
|---|---|---|---|
| `adduser` | `<name> [<password>]` | creates the account with role "user" (the default new-user role); `User <name> created with password` or `User <name> created without password`; the stored field is the bcrypt form of the MD5 hex of the password (the same function the client applies), an empty password stores the empty text; a name used before (any letter case): `A user with this name already exists`; invalid name (K9.2): `Invalid username "<name>"`; no arguments: help | users01 to users09 |
| `setpassword` | `<name> <password>` | writes the bcrypt form for the name and switches the account to password authentication; answers `Your new password is <stored field>` (it prints the stored hash); also for a name without an account (nothing is stored); missing argument: help | users10 to users12 |
| `setaccesslevel` | `<name> <level>` | sets the role named `<level>` (exact, lower case: banned, user, priority, observer, gm, moderator, admin); `User <name> is now <level>`; creates the account when the name has none (empty password); unknown level: `Access Level '<x>' unknown, list of access level: banned, user, priority, observer, gm, moderator, admin`; a rank check (K6.1) | users13 to users18 |
| `grantadmin` | `<name>` | same as `setaccesslevel <name> admin`; `User <name> is now admin` | users19 |
| `removeadmin` | `<name>` | **quirk:** calls the level change with the empty level, so it always answers `Access Level '' unknown, list of access level: banned, user, priority, observer, gm, moderator, admin` and changes nothing | users20 |
| `removeuserfromwhitelist` | `<name>` | `User <name> removed from white list` (also for a name that does not exist); deletes the account row only (the user log stays); capability manipulate-whitelist | users21, users22 |
| `addsteamid` / `removesteamid` | `<steamid>` | `SteamID <id> added to allowed SteamIDs`, `SteamID <id> already exists in allowed SteamIDs`, `SteamID <id> removed from allowed SteamIDs`, `SteamID <id> doesn't exists in allowed SteamIDs`; the id must pass the user-name check, else `Invalid steamID "<id>"` | users23 to users27 |

K6.1 `setaccesslevel` and the access-level change itself (the same function serves packet 231 SetRole): the change runs when the issuer's role
position is at least the position of the target's current role **and** at least the position of the new role; otherwise it answers `You do not
have sufficient rights to set this access level.`. The console and a co-op host skip the check. Effects on a connected target: its role
changes at once and is sent to everyone in an extra-info packet (222); the target joins or leaves the admin chat when the new role gains or
loses the admin-chat capability; god mode, invisibility and no-clip are switched off when the new role loses the matching "himself"
capability and switched **on** when the new role gains it. | oracle users13 to users20 (rank check: access run); source for the effects

**Bans and kicks**

| Command | Forms | Answers | Case |
|---|---|---|---|
| `banuser` | `<name>`, `<name> -ip`, `<name> -r "<reason>"`, `<name> -ip -r "<reason>"` | `<issuer> banned user <name>` (issuer `System` on the console in the answers seen; the logged-in admin's name in chat); sets the account role to "banned" (creates a banned account for an unknown name, with a throw-away password), writes a user-log entry of type Banned (K9.6), kicks the player if connected (K9.5), plays a sound to everyone when the option BanKickGlobalSound is true and the player was found; a role with the can't-be-banned capability: `This user can't be banned.`; with `-ip`: the player must be connected (else the log line `Player not found` and an empty answer) and its address is banned too | bans01 to bans06, chat_admin30 |
| `unbanuser` | `<name>` | `<issuer> unbanned user <name>` (the line can be printed twice on the console); sets the role back to the default user role and removes the bans of that name | bans07, bans08 |
| `banip` / `unbanip` | `<a.b.c.d>` | `<issuer> banned IP <ip>` / `<issuer> unbanned IP <ip>` (a non-address answers the help text); `banip` of an address that is already banned adds a second row | bans09 to bans13 |
| `banid` / `unbanid` | `<steamid>` | `Server is not in Steam mode` on a server started without Steam | bans14, bans15 |
| `kick` (`kickuser`) | `<name>`, `<name> -r "<reason>"` | `User <name> kicked.` (seen) or `User <name> doesn't exist.` (seen, also for a name with a space inside quotes); always writes a Kicked user-log entry for the name; sends the kick packet (115) with description `UI_Policy_Kick` (no reason) or `UI_Policy_KickReason` and the reason text, then closes the connection; the can't-be-kicked capability: `This user can't be kicked.`; sound when BanKickGlobalSound is true | chat_admin29; access run |
| `voiceban` | `[<name>] [-true\|-false]` | `User <name> voice is banned.`, `User <name> voice is unbanned.`, `User <name> not found.`; with no name it applies to the issuer (`User admin voice is banned.`); the default value is true | bans16 to bans20 |

**Players**

| Command | Forms | Answers | Case |
|---|---|---|---|
| `players` | none | `Players connected (<n>): ` then one `-<name>` per connected user name (split-screen users count separately) | info01, chat_admin02 |
| `list` | `<subsystem>` | `animals`: `Server animals list:` then `* <id> <type> <breed> world\|hutch` per animal; unknown: `Subsystem error: <x>`; no argument: the raw key `UI_ServerOptionDesc_List` (the shipped file has no text for it) | info02 to info04 |
| `additem` | `[<user>] <module.item> [<count>]` | `Item <item> Added in <user>'s inventory.`; count above 100 is cut to 100 and the console prints `Cannot spawn over 100 items at a time`; unknown item: `Item <x> doesn't exist.`; unknown user: `No such user`; from the console without a user: `Pass username`; user not online or dead: `User <name> not found.`; sends the items to the target in packet 220 | players01 to players07 |
| `addkey` | `[<user>] <keyId> [<name>]` | `Key <description> Added in <user>'s inventory.` (description text includes an object identity and is not stable), key id a whole number, optional item name; `No such user`, `Pass username` as above | players08 to players11 |
| `addxp` | `<user> <perk>=<xp> [-true]` | `Added <xp> <perk> xp's to <user>` (xp printed as a decimal, `100.0`); `-true` applies the XP multipliers; unknown perk: `List of available perks :` and the perk names; bad number or no `=`: help; unknown user: `No such user` | players12 to players18 |
| `removeitem` | `<module.item> <count>` | removes from the issuer: `<issuer> removed <n> items <item> from inventory`; count 0 removes all of the type; **console quirk:** with count above 0 it throws an error and prints a stack trace instead of an answer | players19 to players21, chat_admin08 |
| `godmod` / `godmode` | `[-true\|-false]` | issuer: `User <name> is now invincible.` / `User <name> is no longer invincible.`; with no value it toggles | players22, players23, chat_admin10 |
| `godmodplayer` / `godmodeplayer` | `<user> [-true\|-false]` | same texts for the named user; `User <x> not found.`; no value: sets true (toggle seen: second call gave true again) | players24 to players29 |
| `invisible`, `invisibleplayer` | as god mode | `User <name> is now invisible.`, `User <name> is no longer invisible.`, `User <x> not found.` | players30 to players34, chat_admin12 |
| `noclip` | `[<user>] [-true\|-false]` | `User <name> won't collide.` (on), `User <name> will collide.` (off), `User <x> not found.`; with a name needs the same capability as for oneself, `Not enough rights` when the role lacks it | players35 to players39, chat_admin14 to 17 |
| `debugplayer` | `<user>` | `debug on` / `debug off` (toggles the debug-connection flag of the user), `no such user`, `no connection for user`; capability connect-with-debug | players40 to players42 |
| `removemapsymbolsforuser` | `<user>` | `removed <n> symbols` | players43, players44 |

**Teleport**

| Command | Forms | Answers | Case |
|---|---|---|---|
| `teleportplayer` (`tpp`) | `<user1> <user2>` | `teleported <user1> to <user2>`; `Can't find player <x>`; `No connection for player <x>`; `An Observer can only teleport himself` | teleport01 to teleport04 |
| `teleport` (`tp`) | `<user>` or `<user1> <user2>` | one name: moves the issuer: `teleported to <user> please wait two seconds to show the map around you.`; two names: as `teleportplayer`; from the console with one name: `Need player to teleport to, ex /teleport user1 user2`; `Can't find player <x>` | teleport05 to teleport07, teleport12, chat_admin18 |
| `teleportto` (`tpto`) | `x,y,z` or `<user> x,y,z` | `teleported to x,y,z please wait two seconds to show the map around you.` (self, chat) or `<user> teleported to x,y,z please wait two seconds to show the map around you.`; from the console without a user: `Error`; bad text: help; `Can't find player <x>` | teleport08 to teleport11, chat_admin19 |

**World, weather and events**

| Command | Answers | Case |
|---|---|---|
| `save` | `World saved`; the console also prints the save progress lines | world01 |
| `alarm` | issuer in a building: `Alarm sounded`; else `Not in a room` (always, from the console) | world02 |
| `chopper [start\|stop]` | no argument: `Chopper launched`; `start`: `Chopper activated`; `stop`: `Chopper deactivated`; other: help | world03 to world06 |
| `gunshot` | `Gunshot fired` | world07 |
| `startrain [<1..100>]` | `Rain started`; non-number: help | world08 to world10 |
| `stoprain` | `Rain stopped` | world11 |
| `startstorm [<hours>]` | the console prints the weather-period log; non-number: help | world12, world13 |
| `stopweather` | `Weather stopped` | world14 |
| `thunder [<user>]`, `lightning [<user>]` | `Thunder triggered` / `Lightning triggered`; no user from the console: `Pass a username`; `User "<x>" not found` | world15 to world19 |
| `servermsg "<text>"` | `Message sent.`; broadcasts to everyone as a server alert (in chat the sender also receives the text as its own server-chat line before `Message sent.`); unquoted multi-word text: help | world20, world21, quoting01, quoting08 |
| `settimespeed <n>` (`sts`) | `Multiplier was set on the following value: <n>.0`; non-number: help; capability connect-with-debug (the name is also accepted as `sts`) | world22 to world24 |
| `worldgen status` | `Generating map: 0/0 using <threads> threads`; `start`, `recheck`, `stop`; other: help | world25 to world27 |
| `createhorde <n> [<user>]` | `Horde spawned.`; console without user: `Specify a player to create the horde near to.`; `User "<x>" not found`; non-number: help; n is capped (500 per command) | horde01 to horde05 |
| `createhorde2 <options>` | pairs `-count -radius -x -y -z -outfit -crawler -isFallOnFront -isFakeDead -knockedDown -isInvulnerable -isSitting -health -isRecordingAnims -heightOffset -isRagdolling -onFire -isUseless`; `Horde spawned.`; no position: `invalid location`; unknown outfit: `invalid outfit <name>`; unknown option: help | horde06, horde07 |
| `removezombies <options>` | pairs `-x -y -z -radius -reanimated -remove`; `Zombies removed.`; `invalid z`; `-remove true` removes the zombies the issuer's connection owns | horde08, horde09 |
| `remove <subsystem>` | `animals`: `Animals removed`; `zombies`: `Zombies removed`; `corpses`: `Corpses removed`; `vehicles`: `Vehicles removed`; other: `Subsystem error: <x>` | horde10, horde11 |
| `addvehicle <script> [<user>\|x,y,z]` | `Vehicle spawned`; `Unknown vehicle script "<x>"`; `User "<x>" not found`; `Pass a username or coordinate`; `Z coordinate must be 0 for now`; `Invalid location x,y,z`; `ERROR: I can not spawn the vehicle. Invalid position. Try to change position.` | horde12 to horde16 |
| `checkModsNeedUpdate` | `Checking started. The answer will be written in the log file and in the chat` (console also prints `CheckModsNeedUpdate: Checking...`) | info14 |
| `stats <name> <counter>`, `stats list`, `stats version` | `list`: `game, performance, pool, connection, network, ` (the statistic names, each followed by a comma and a space); `version`: `42.22.0 e013dbb529` (game version, space, build revision); `stats <name> list\|all\|<counter>`; anything else, including `stats help` and an unknown name: help | info05 to info07, extra01 to extra03 |
| `log <type> <severity>` | `Debug type "<type>" log level is set to "<severity>"`; `All debug type log levels are set to "<severity>"`; `log packet all\|none\|<packet name>` toggles packet logging; `log save all`; otherwise the help with the two words replaced | info08 to info11 |
| `clear` | prints blank lines then `Console cleared` | info12 |

**Options, Lua, safehouses, shutdown**

| Command | Forms | Answers | Case |
|---|---|---|---|
| `showoptions` | none | `List of Server Options:` then `* <Name>=<value>` for each of the 137 public options in name order, the welcome message last (no password options) | info13 |
| `changeoption` | `<Name> <value>` | `Option : <Name> is now : <value>`; an enumerated option adds `(<meaning>)`: `Option : BadWordPolicy is now : 2(kick)`; a value that does not parse prints an error line and keeps the old value (`Option : PVP is now : false` after `maybe`); unknown name: `Option <x> doesn't exist.`; missing value: help; the value `Password` also changes the server password hash, `ClientCommandFilter` reloads the filter; an out-of-range enumerated value throws an error (stack trace on the console, no answer) | options01 to options10 |
| `reloadoptions` | none | `Options reloaded` (after re-reading the ini file and sending the options to all clients in packet ReloadOptions) | options11 |
| `reloadlua <file>` / `reloadalllua` | | `Lua file reloaded` (seen for a server mod file named by its base name), `Unknown Lua file`, `Lua files reloaded` (source only) | options12, options13, extra06 |
| `addtosafehouse <title> <user>` | the safehouse is found by its title | `Safehouse <title> not found`, `Player <u> is already a member of safehouse`, `Cannot find player with username <u>`, `Cannot find connection for player <u>`, `Player <u> invited to safehouse <title>` (invites are stored; adding the same user twice answers the same) | safehouse02 to safehouse06 |
| `kickfromsafehouse <title> <user>` | | `Safehouse <title> not found`, `Player <u> not a member of safehouse <title>` (an invited player is not yet a member), `Player <u> kicked from a safehouse <title>` | safehouse07, safehouse08 |
| `releasesafehouse <title>` | | `Safehouse <title> released` (the second call: `Safehouse <title> not found`); no argument: help | safehouse09 to safehouse11 |
| `quit` | none | `Quit`; saves the world and stops the server; connected clients get the server-quit packet (108) | source; see mp.commands.quit |

### K9 Account rules used by the commands

| K | Rule | Source |
|---|---|---|
| K9.1 | `adduser` and the login path create accounts in the same table (see [accounts-and-access](accounts-and-access.md) A3). | oracle |
| K9.2 | A valid user name: 2 to 32 characters, none of `; @ $ , \ / . ' ? "` or the NUL character, not blank, not starting with `admin` unless it is exactly `admin`, and not hit by the bad-word filter. | oracle users05 to users07; source for the character list and length |
| K9.5 | Kicking or banning a connected player sends it the kick packet and closes its connection; the player's character is saved on disconnect as for any disconnect. | oracle (access run) |
| K9.6 | User-log entries: type, text, issuer, count and last-update time; for Kicked, Banned, SuspiciousActivity and UnauthorizedPacket entries with equal user, type, text and issuer the count is raised instead of adding a row. | source only |

### K11 RCON

| K | Rule | Source |
|---|---|---|
| K11.1 | The RCON listener starts only when the options `RCONPort` (non-zero) and `RCONPassword` (non-empty) are set; it binds all addresses (127.0.0.1 only when the Java property `rconlo` is set). At most 5 clients at once; a sixth connection is closed at once. | oracle (connected on port+2); source for the limit |
| K11.2 | Framing is the Source RCON format, little endian: size i32 (the length of the rest: id, type, body, two zero bytes; between 10 and 4096), id i32, type i32, body, 0, 0. Types: 3 authenticate, 2 run a command, 0 response; the server also answers type 0 with an empty reply sent twice (a keep-alive probe) and ignores type 1. | oracle (rcon_auth); source |
| K11.3 | Authentication: type 3 with the password as body. The server answers two packets: an empty type-0 response with the request id, then a type-2 packet whose id is the request id on success or -1 on failure; after a failure it closes the connection. Any other packet before authentication gets a type-2 packet with id -1 and the connection is closed. | oracle: `[7, 0, ''], [7, 2, '']` |
| K11.4 | A command (type 2) runs on the server's main loop as the console would (K1.4); the answer comes back as one or more type-0 packets with the request id, cut into pieces of at most 4,086 bytes. Multi-line answers use `\n`. A command with no output returns no packet. The `players` line is not logged. | oracle rcon01 to rcon09 |
| K11.5 | Lines such as `servermsg via rcon` without quotes behave as in K2.1 (the help text is returned). | oracle rcon06 |
| K11.6 | A Discord bridge (options `Discord*`) forwards channel messages to the same entry point; **source only** (not run: needs the network). | source only |

## Ranges and edge cases

- Command names are case-insensitive, arguments are not: `setaccesslevel u1 Observer` answers the unknown-level text (users17).
- Console and RCON lines are not limited by the capability system; a chat sender is, and the kick/ban/level protections also apply to the console (`This user can't be banned.` for an admin).
- A command that changes a player (`godmod`, `noclip`, `teleport`) needs the player to be connected; offline names answer the "not found" text.

## Randomness

`roll` (uniform over the sides) and `card` (a random card from a 52-card list); `createhorde` placement. Not specified.

## Lua-visible API

Server-side Lua cannot call the commands directly. A mod can read `getServerOptions()` values changed by
`changeoption` (see [server-options](../data/server-options.md)).

## Harness

`python3 tests/oracle/multiplayer/commands/commands_run.py --record` (full battery, about 25 minutes of server time) and `--check` (groups
`help`, `unknown`, `info`, `rcon` on a fresh server); `tests/oracle/multiplayer/commands/show.py` prints a golden file compactly.

## Not specified (open)

Success texts of `alarm` inside a room, `quit`, `reloadalllua`, `debugplayer` off, `chopper` on an empty server and the Discord bridge were
not reached (source only); `addxp` `-true` multiplier values; the exact text of `stats <name> all`.
