# Chat: channels, set-up, delivery, text rules, speech colour, admin and world messages

Ledger ids: net.packet.269.init-player-chat, net.packet.270.player-join-chat, net.packet.271.player-leave-chat, net.packet.272.chat-message-from-player, net.packet.273.chat-message-to-player, net.packet.274.player-start-private-chat, net.packet.275.add-chat-tab, net.packet.276.remove-chat-tab, net.packet.277.player-connected-to-chat, net.packet.278.player-not-found, net.packet.109.message-for-admin, net.packet.112.world-message, net.packet.213.change-text-color, net.packet.206.send-custom-color, mp.people.chat.001 to mp.people.chat.014
net.packet.273.chat_message_to_player, net.packet.274.player_start_private_chat, net.packet.275.add_chat_tab, net.packet.276.remove_chat_tab,
net.packet.277.player_connected_to_chat, net.packet.278.player_not_found, net.packet.109.message_for_admin, net.packet.112.world_message,
net.packet.213.change_text_color, net.packet.206.send_custom_color, mp.people.chat.*
Tier: exact (wire layouts and rules), structural (timing)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: spec/PROVENANCE.md, entry "spec/protocol/chat.md"
Run ids: `S-run` = the social run of `tools/oracle/mp_people_social.py` (id in its events); `C-run` = 20261108T040318Z-a7ba72 (default options plus a bad-word list); `V-run` = 20261108T041028Z-3726cc (the PvP run, which also set `ChatStreams=s,w,sh,f,a` and `BadWordPolicy=2`).

Evidence: bot runs on the stock dedicated server (checker tool `tools/oracle/mp_people_chat.py`, results in `.local/golden/multiplayer/people/chat-*.jsonl`, run id
in each rule as `C-run` = run id `20261108T040318Z-a7ba72`) and the older chat runs of [simulation-ownership](simulation-ownership.md) and [anti-cheat](anti-cheat.md) section C. Layouts are decoded and re-encoded by
`tools/protocol/packets_second.py` (269 to 278) and `tools/protocol/mp_codecs/people.py` (109, 112, 213). Rules marked **source only** were read from the decompiled game (class E) and
were not observed; the provenance entry says which question class E answered. Primitive types: [game-packet-envelope](game-packet-envelope.md) E2 to E4. Related: [admin-commands](admin-commands.md) (slash commands and server commands), [admin-tools](admin-tools.md) (roles and capabilities, tickets 255 to 260), [replication](replication.md) (relevance), [packets-second-set](packets-second-set.md) section H
(set-up layouts, superseded where this file differs: the radio tail, the chat ids and the two real tab titles), [anti-cheat](anti-cheat.md) section C (the forwarding checks).

## Behaviour

Chat is a set of channels ("chats"). The server owns the list of chats and who is a member of each. When a player enters the world the server sends the tab list and then one join
packet per chat the player may use. A player types a line in one chat; the client shows it at once, sends it to the server, and the server forwards it to the other members of that
chat (never back to the sender). Two channels are limited by distance (say, shout, plus radio when it has a range), the others reach every member. A line may carry formatting that
the receiving client interprets (colours, icons). The server filters bad words, can switch whole channels off by option, and answers slash commands in a separate "server" channel.
Speech bubbles over a player's head are drawn by each client from the same messages. There is no typing indicator on the wire in this build (C14).

## The chats and their types

Chat type numbers (the `chat type` field of 270 and 271): 0 general, 1 whisper (private), 2 say, 3 shout, 4 faction, 5 safehouse, 6 radio, 7 admin, 8 server. A type number the client does not
know is an error for that join. The title key of each type is its translation key: general `UI_chat_general_chat_title_id`, whisper `UI_chat_private_chat_title_id`, say and shout
`UI_chat_local_chat_title_id`, faction `UI_chat_faction_chat_title_id`, safehouse `UI_chat_safehouse_chat_title_id`, radio `UI_chat_radio_chat_title_id`, admin
`UI_chat_admin_chat_title_id`, server `UI_chat_server_chat_title_id`.

Chat ids are small integers handed out by the server. Six chats exist from server start, numbered in this order: general 0, say 1, shout 2, radio 3, admin 4, server 5 (**oracle**
`C-run`: the join packets of every bot; the ids 0, 1, 2, 3, 5 also in cap12 and the older runs, the admin chat 4 seen in the admin account's join). Chats made later (faction, safehouse,
whisper) take the next free number; the number of a closed chat is reused by the next new chat (**source only**: the free numbers are kept on a stack and the most recently freed is reused first).
A client must use the id from its own join packet and must not assume the numbers above.

### Per-type settings (the join packet carries them)

Every join packet observed has the "custom settings" flag set and carries the settings block of 270 (**oracle** `C-run`, `join_packets`). Colours are r g b a as f32 (the original builds named colours from 0..255 integers; the decoded floats are exact). Observed values (golden run; "ts" timestamp, "eq" equal line heights):

| Type | Colour | Range | Zombie range | Author / ts / title | Colours / fonts / bbcode / images / icons | eq | Unique |
|---|---|---|---|---|---|---|---|
| 3 shout | (1.0, 0.2, 0.2, 1) | 60.0 | -1.0 (flag 1) | 1 / 1 / 1 | 0 / 0 / 0 / 0 / 0 | 1 | 1 |
| 6 radio | (0.7, 0.7, 0.7, 1) light grey | -1.0 | = range (flag 0) | 0 / 1 / 1 | 1 / 0 / 1 / 0 / 1 | 0 | 1 |
| 0 general | (1.0, 0.647059, 0.0, 1) orange | -1.0 | flag 0 | 1 / 1 / 1 | 1 / 1 / 1 / 0 / 0 | 0 | 1 |
| 8 server | (0.0, 0.501961, 1.0, 1) blue | -1.0 | flag 0 | 0 / 0 / 1 | 1 / 0 / 0 / 0 / 0 | 0 | 1 |
| 2 say | (1, 1, 1, 1) white | 30.0 | 15.0 (flag 1) | 1 / 1 / 1 | 1 / 0 / 1 / 1 / 1 | 1 | 1 |
| 7 admin | white | -1.0 | flag 0 | 1 / 1 / 1 | 1 / 1 / 1 / 0 / 0 | 0 | 1 |
| 1 whisper | (0.333333, 0.101961, 0.545098, 1) purple | -1.0 | flag 0 | 1 / 1 / 1 | 1 / 1 / 1 / 0 / 0 | 0 | 1 |
| 4 faction | (0.086275, 0.443137, 0.078431, 1) dark green | -1.0 | flag 0 | 1 / 1 / 1 | 0 / 0 / 0 / 0 / 0 | 0 | 0 |
| 5 safehouse | light green | -1.0 | flag 0 | 1 / 1 / 1 | 0 / 0 / 0 / 0 / 0 | 0 | 1 |

All also: bold 1, font name `Dialogue`. The faction row was observed in the faction run (`S-run`, [factions-safehouses](factions-safehouses.md)); the safehouse row is **source only**; the faction chat colour is replaced by the faction's tag colour when the faction is loaded from a save. The zombie range field (flag 1 and an f32) is present
only when it differs from the range (say, shout); a normal chat sends flag 0 and no f32. A whisper join (270 type 1) appends the two member names (sender first; 63 bytes). `range = -1` means no distance limit for a normal chat; for a range chat (say, shout, radio) it means the chat cannot deliver anything (C2.6).

## Rules

### Set-up at join (C1)

- **C1.1 Order.** After the client sends "player connect" (6) the server sends, in this order, before the world state: init tabs (269), then for each chat the player may use a join (270) followed at once by an add-tab (275) for the chat's tab, and last "connected to chat" (277, empty). The join order is: shout (id 2), radio (3), general (0), server (5), say (1),
  then the admin chat (4, tab 1) when the role has the admin chat capability, then the faction chat and the safehouse chat when the player is in a faction or a safehouse. The order is the server's table order, not the id order. The server then marks the player fully connected and sends the weather (188), 7 (the player), 222, 75, 191, 192, 110 (meta data) and the rest of the world state
  (**oracle** `C-run`, `join_packets` and `first_packet_order_after_269`, three bots, identical order; cap12 shows the same start 269, 270, 275, 277, 188).
- **C1.2 Tabs.** 269 lists every tab the server has: tab id (u16) and title key. A fresh server has two, listed in this order: tab 1 `UI_chat_admin_tab_title_id`, then tab 0 `UI_chat_main_tab_title_id` (the 61-byte body; **oracle** `C-run`).
  Tab 0 holds general, say, shout, radio, server, faction, safehouse and whisper chats; tab 1 holds the admin chat. A client creates the tab pages only when an add-tab (275) names them: 275 for tab 0 comes with the first
  join (the client ignores a repeated add-tab for an enabled tab), 275 for tab 1 only when the admin chat is joined.
  The client focuses tab 0 as the default tab after 269.
- **C1.3 Remove tab (276)** (tab id, u16): sent when a player leaves the admin chat (the role loses the capability); the client removes the page (**oracle** `C-run`, `console_unsetaccess`).
- **C1.4 Leave chat (271)** (chat id i32, chat type i32): the client forgets the chat. A leave for general, say, shout, radio or server is ignored by the client; for faction, safehouse and whisper the chat is dropped; for admin the chat and the tab are dropped.
- **C1.5 Admin chat membership follows the role.** A player joins the admin chat at login when the role has the "admin chat" capability, and joins or leaves it at once when the role changes (console `setaccesslevel`):
  gaining the capability sends 270 (type 7, tab 1) and 275 (tab 1); losing it sends 271 (id 4, type 7) and 276 (tab 1) (**oracle** `C-run`, `console_setaccess`, `console_unsetaccess`).
- **C1.6 Faction and safehouse chats.** Creating a faction or a safehouse creates its chat (a new id, tab 0); members are added and removed whenever the faction or safehouse membership changes ([factions-safehouses](factions-safehouses.md) F and S),
  each addition sending 270 and 275, each removal 271. A player who is in a faction or safehouse when logging in is joined to the chat during C1.1. Disbanding or releasing closes the chat: every member gets 271 and the id is freed.
  Members are tracked by player, so a member who reconnects is joined again at login.
- **C1.7 Whisper chats** are made on request (C6) and closed when either member disconnects (the other gets 271 type 1).
- **C1.8 Welcome message.** The client shows the server option `ServerWelcomeMessage` (when not empty) in the server chat once, when its own player is added to the world (client behaviour; no chat packet).

### Message flow (C2)

- **C2.1 Client to server (272).** Chat id (i32), author name (string), text (string), then the per-type tail (C2.4). Reliable, channel 0.
- **C2.2 The sender's own line** is shown locally by the client before sending (so the server never echoes it to the sender): the sender receives no 273 for its own line in any chat (**oracle** `C-run`, ann's received types after each case).
- **C2.3 Server to client (273)** has the same layout (id, author, text, tail). The server sends one copy per recipient connection: a connection with two local players gets the line once.
- **C2.4 Per-type tail.** general: one bool, "from Discord" (0 from a client). server: two bools, "alert" and "author is the server" (a reply to a command: 0 and 1; `servermsg`: 1 and 1, **oracle** `C-run`, `command`, `console_servermsg`). radio: channel (i32), over-head speech (bool), show in chat (bool), should attract zombies (bool), 7 bytes (**source only**;
  a client-built radio line with this tail was accepted without a kick: **oracle** `C-run`, `chat` radio case). All other types: no tail. A reader must read the tail by the chat's type, not by length. A line whose chat id is not known to the receiver cannot be read (the client throws): the server never sends such lines.
- **C2.5 What the server checks** (each failure drops the line silently: no counter, no answer, no kick): the chat id exists; the sender's connection owns a player that is a member of the chat; the chat is not the server chat; the author name equals (case sensitive) the username of one of the sender's own players; the chat's stream is enabled by `ChatStreams`/`GlobalChat` (C8).
  **Oracle** `C-run`: unknown id 999 and -1, the server chat id 5, a forged author ("bob" sent by ann), the author "ANN" (other case), the empty author, the radio chat from a member (accepted, delivered to nobody), a non-member in a whisper chat: all dropped or undelivered with no kick; the streams: run `V-run`, `stream_option` ([anti-cheat](anti-cheat.md) C1).
- **C2.6 Who receives.** Normal chats (general, faction, safehouse, admin, whisper, server): every member's connection except the sender's connection. Range chats (say, shout): members whose player is closer than the chat's range to the speaker, measured as the flat distance
  (x and y only, height ignored, strict `<`) between the speaker's server position and the receiver's server position, again without the sender's connection (**oracle** `C-run` for say and shout: see C2.7).
  The radio chat has range -1 and delivers to nobody by this path (a radio line from a client is dropped with a log line); radios are carried by the radio packets (292 to 297, not specified here).
  General chat with Discord enabled also hands the line to the Discord bridge (**source only**, no token available).
- **C2.7 Ranges measured.** say: delivered at 29.5 and 29.9 tiles, not at 30.1; shout: delivered at 59.5 and 59.9, not at 60.1; general: delivered at every distance tried, 80 tiles included. Height difference does not matter (dz 4 tiles: delivered at flat distance 10).
  Run `C-run`, `range` and `range_z` events.
- **C2.8 Zombie-attracting range.** The join packet carries a zombie range (say 15, shout -1 meaning "as the range") and every range-chat line has a "should attract zombies" mark, but the server never makes a sound from a chat line in this build: no consumer of the mark or of the range was found
  in the server code (**source only**, searched for every use). The sound a shout makes comes from the player's shout action (the shout key), not from typed chat: it adds a world sound of radius 30 tiles (90 with a megaphone in the primary hand; 6 and 18 when sneaking) at the player's square
  (**source only**; sounds: [zombie sound spec when written]).
- **C2.9 Rate.** The server applies no per-player or per-chat rate limit to chat lines. A burst of 60 lines in a row was delivered whole (`C-run`, `burst`). The "slow mode" (`ChatMessageSlowModeTime`, 3 s by default, 1 to 30) and the length limit (`ChatMessageCharacterLimit`, 200 by default, 64 to 1024) are enforced by the
  client's text box only: the client refuses a new line before the timer ends unless the role has the "ignore chat slow mode" capability, and truncates input to the limit (the shipped chat window, `ISChat`). The server accepts a 5,000-character line (`C-run`, `text_rule`).
  The general packet rate limit is `MaxPacketsPerSecond` (300; [anti-cheat](anti-cheat.md)).

### Text rules (C3)

- **C3.1 The server does not edit the text** except for the bad-word filter (C7): no trimming, no length cut, no removal of control characters, newlines or markup, no case change. Observed received text equals sent text for: padding spaces, 200, 201, 1,024 and 5,000 characters, an embedded newline, a tab, `<RGB:1,0,0>`,
  bracket codes, `*music*`, emoji and CJK text, control characters, a leading `/` (`C-run`, `text_rule`). The empty string and a single space are forwarded too.
- **C3.2 What the client does before sending** (the shipped chat window and the engine functions it calls): newlines and carriage returns become spaces unless the role has the "empty lines in chat" capability; an empty line or a single space is not sent; the line is trimmed of white space at both ends by the send functions; a line that begins
  with a stream command is cut after the command; a line that begins with `/` and is not a stream command goes to the server as a slash command (C9). Stream commands: `/say ` and `/s `, `/yell ` and `/y `, `/whisper ` and `/w `, `/faction ` and `/f `, `/safehouse ` and `/sh `, `/all `, `/admin ` and `/a `.
  A command for a chat on another tab than the active one is refused with a local server-chat message (`UI_chat_wrong_tab`). A line without a command goes to the active tab's default stream (tab 0: say; tab 1: admin).
- **C3.3 What the receiving client does.** Angle brackets in the text are shown as `&lt;` and `&gt;` (so players cannot inject markup); the line is prefixed `[time][title][author]: ` according to the chat's flags (the receiving player's own options for timestamp, title and font size also apply); the speech bubble text is parsed for `*colour*` and `*icon*` markers
  (up to 10 icons; a colour is a known colour name or `r,g,b` with each value 0 to 255) and for `[br/]`; text in a character range the dialogue font lacks switches the bubble to a larger font; bubble lines are at most 75 characters wide, 1 to 10 lines. Whether bbcode or colours are applied depends on the chat's flags in the join packet.
- **C3.4 Bubble text for distant speakers** is "scrambled" by the receiving client (**source only**; client rendering, deterministic from distances): inside the same room the text is shown whole; in the same building but another room on about the same floor the range counts double; speaker and listener one inside and one outside halve the range and force scrambling;
  a floor difference of 1 or more reduces the range by a quarter per floor and forces scrambling; up to 60 % of the range the text is clear, beyond it a growing share of the words is replaced by `...` (at least 20 %), in grey.
- **C3.5 Author name shown.** The author is the username (the login name) for every chat. The name over a player's head is not chat: `DisplayUserName`, `ShowFirstAndLastName`, `MouseOverToSeeDisplayName`, `UsernameDisguises` and `HideDisguisedUserName` control that display (login option list); the whisper start accepts the display name as well as the username (C6.2).

### Bad words (C7) and moderation

- **C7.1 Filter.** The server loads `BadWordListFile` (and `GoodWordListFile`) at start: one word per line, trimmed and lower-cased; a path that cannot be opened is logged and the filter stays empty. Every accepted line (all chats) is searched case-insensitively and a match inside a longer word counts. A list word is a tree path; the characters ` . , ! @ $ # % & ~ *` are not match starts, and `* @ # $ % & !` can stand for up to 3 unknown characters inside a word.
  Observed with a list of `zork` and `blargh` (`C-run`, `badword`): `you zork person` becomes `you [HIDDEN] person`; `ZORK` becomes `[HIDDEN]`; `azorkb` becomes `[HIDDEN]` (the whole space-delimited token is replaced); `blarghzork` becomes `[HIDDEN]` (one replacement); `zork zork` becomes `[HIDDEN] [HIDDEN]`; `z.o.r.k` and `zo*rk` pass unchanged; `clean text` passes.
- **C7.2 Replacement.** The whole token (the run of non-space characters around the match) is replaced by `BadWordReplacement` (default `[HIDDEN]`); when the replacement is one character, every character of the token is replaced by that character (**source only** for the single-character case).
- **C7.3 Policy `BadWordPolicy`** (enum 1 to 3, default 3): 1 ban the sender, 2 kick the sender, 3 only log. Ban and kick act on the first match (no counter) and the line is still forwarded with the words hidden; log leaves a user-log entry and forwards the hidden text. A fourth value (mute) exists in the code but cannot be selected (the option accepts 1 to 3). The kick does not depend on debug mode.
  Observed: default policy (3) in `C-run`, `badword` events; policy 2 in `V-run` (`badword_policy_kick`): the sender received the kicked packet (115) and the other player received `you [HIDDEN] person`. The filter is also used by the access spec for new account names.
- **C7.4 Muting** a player's chat (the player's "all chat muted" flag) stops the world message (112) from that connection; the flag is saved with the player and sent in the player-profile and update packets ([packets-first-set](packets-first-set.md)). The chat-line path does not read it in this build: a muted player's chat lines are still forwarded (**source only**).
  The client-side "mute" of the chat window hides a user's lines locally (replaces them with `* * *`) and sends nothing.

### Options that change chat (C8)

| Option | Default | Effect |
|---|---|---|
| `ChatStreams` | `s,r,a,w,y,sh,f,all` | Comma list of enabled streams: `s` say, `r` radio, `a` admin, `w` whisper, `y` shout, `sh` safehouse, `f` faction, `all` general (and only if `GlobalChat`). The server chat is always enabled. Quote characters are ignored. A stream not listed: the server drops lines for it and the client refuses to send and shows `UI_chat_chat_disabled_msg`. The join packets are sent for every chat anyway. |
| `GlobalChat` | true | When false the general chat is disabled even if `all` is listed. |
| `ChatMessageCharacterLimit` | 200 (64 to 1024) | Client text box limit only (C2.9). |
| `ChatMessageSlowModeTime` | 3 (1 to 30) | Client send delay only (C2.9). |
| `BadWordListFile`, `GoodWordListFile`, `BadWordPolicy`, `BadWordReplacement` | empty, empty, 3, `[HIDDEN]` | C7. |
| `DiscordEnable`, `DiscordToken`, `DiscordChatChannel`, `DiscordLogChannel`, `DiscordCommandChannel` | false, empty | General chat is bridged to a Discord channel; **source only** (no token). Discord lines reach clients as general lines with the Discord flag set, in a blue-grey colour (114,137,218). |
| `ServerWelcomeMessage` | long default text | Shown in the server chat on entry (C1.8). |
| `AnnounceDeath`, `AnnounceAnimalDeath` | false | A death notice goes to the server chat ([pvp](pvp.md) P8). |
| `PVPLogToolChat` | true | Combat and safety log lines go to the admin chat ([pvp](pvp.md)). |

Effects of the stream list were observed in `V-run` with `ChatStreams=s,w,sh,f,a`: a say line was delivered; a shout line and a general line were dropped by the server with no kick and no answer (`stream_option`).

### Private (whisper) chats (C6)

- **C6.1 Start (274).** The client sends the sender's username and the other player's name (two strings). The server ignores the request when whisper is disabled, when the sender name is not one of the connection's own players (case sensitive),
  and otherwise looks the other name up; if no player is found it sends 278 (the name searched) to the sender and nothing else. If found, it creates a new whisper chat (a new id, tab 0), adds both players, and each gets a join (270 type 1, members: the two names in the order sender, other) and an add-tab (275).
  The client sends its first lines only after the join arrives (it queues them and gives up after 10 s).
- **C6.2 Name matching** accepts the username or the display name, case sensitive (a different case finds nobody: 278). Starting a second whisper chat with the same player makes a second chat with a new id. A whisper to oneself creates a chat with one member (the client refuses before sending).
  `C-run`, `whisper_*` events.
- **C6.3 Lines** in a whisper chat go to the other member only. A connection that is not a member (a third player) has its line dropped.
- **C6.4 Closing.** When a member disconnects the chat is closed: the remaining member gets 271 (type 1) and the id is reused.
- **C6.5 Display** of whisper lines: `[to <name>]` for the sender's own lines, `[<name>]` for the other's.

### Slash commands over the chat (C9)

- **C9.1 113** carries a typed line starting with `/` (client to server, reliable ordered). The server drops the first character without checking it is a slash: `!roll 6` runs `roll 6` (**oracle** `C-run`). The name is the first word, lower-cased; the arguments are the other words, a double-quoted piece counts as one word and the quotes are removed.
  The reply is a server-chat line (273, chat id 5, author `Server`, tail alert 0 and author-is-server 1) sent to the sender only, except `roll` and `card`, whose reply goes to every member of the server chat (everybody) when the typed name starts with lower-case `roll` or `card`; `/ROLL 6` is executed but answered to the sender only (**oracle**).
  Commands are looked up in the client set first (`card`, `roll`, `changepwd`, `dragons`, `dance`, `safehouse`), then in the server commands (admin and moderator commands; their rules are in [admin-commands](admin-commands.md)). An unknown command answers `Unknown command <typed line without its first character>` (`/nonsense` gives `Unknown command nonsense`, `/` gives `Unknown command ` with nothing after it, `//` gives `Unknown command /`).
  When a command is known but the arguments do not match its pattern the reply is the command's help text, before any permission test (`/servermsg hi there` unquoted, from a plain player and from the admin, both answered `Broadcast a message to all connected players. Use: /servermsg "My Message"`). A command whose capability the role lacks answers `Player "<name>" has not right to execute "<command>" command` and nothing else, no counter ([anti-cheat](anti-cheat.md) C3; `/players` by a plain player).
  `/help` lists all server commands with their help texts, for any player. An empty typed line (just `/`) is accepted; a zero-length line cannot be a command and would raise an error in the handler (**source only**).
- **C9.2 Client commands.** `/roll <n>`: the reply `<user> rolls a <n>-sided dice and obtains <k>` with k uniform in 0 to n-1 for n at least 1; for n = 0 or a negative n the reply is the same text with k = 0 (`rolls a 0-sided dice and obtains 0`, `rolls a -5-sided dice and obtains 0`); there is no upper limit (1,000,000 gave 233,153) although the help text says "up to 100". Any other argument shape (none, two, a non-integer) answers `If you have dice, you can roll a random number - up to 100. Use: /roll 6`.
  40 rolls of `/roll 6` gave the values 0 to 5 only (**oracle**). `/card`: `<user> drew <card>`, one of the 52 playing cards, each written with an article ("the Ace of Clubs", "a Two of Clubs", "an Eight of Hearts", "the King of Spades"; suits Clubs, Diamonds, Hearts, Spades; Ace, Two to Ten, Jack, Queen, King; observed `ann drew a Six of Diamonds`). Both play a world sound near the player (`ChatRollDice`, `ChatDrawCard`, radius 3, **source only**).
  `/changepwd` with other than two arguments answers `Changes your password. Use /changepwd "previouspassword" "newpassword"`; with two it changes the account password (access spec). `/dragons` answers `Sorry, you don't have the required materials.` and `/dance` answers `Stop kidding me...` (**oracle**). `/safehouse` with no `release` argument answers `Release a safehouse you own. Use /releasesafehouse`;
  `/safehouse release` answers `Safehouses are disabled on this server.` when neither `PlayerSafehouse` nor `AdminSafehouse` is on (**oracle**), otherwise `You don't have a safehouse.`, `Only owner can release safehouse`, `Only admin or moderator may release safehouses` or `Safehouse released` ([factions-safehouses](factions-safehouses.md) S10).
- **C9.3 Server messages.** The console and admin command `servermsg "<text>"` (capability "display server message"; the text must be quoted when it has spaces) sends one server-chat line to every connected player (273, chat 5, author `Server` for the console; the admin's own name when typed by an admin through 113), with the alert flag set: tail `01 01` from the console (**oracle** `C-run`, `console_servermsg`).
  The client shows alert lines in the alert box in addition to the chat (`OnAlertMessage`). The command's own reply is `Message sent.`.

### Speech colour (C10)

- **C10.1 213** (change text color). The client sends it when its player enters the world and when the player changes the colour in the options: the local player index (i16), r, g, b (f32 each). The server stores the colour as the player's speech colour and sends 213 to every other connection (online id i16, r g b), in range or not, fully connected or not:
  the relay is not limited by distance (**source only** for the "not fully connected" part; **oracle** `C-run`, `text_color` for the delivery to a near and an admin bot, and not to the sender).
  The receiving client uses it to colour the sender's speech bubble.

### Messages to staff and to everyone (C11)

- **C11.1 112 world message** (username string, message string). Needs the capability "work with the user log"; a player without it is treated as a capability violation ([anti-cheat](anti-cheat.md) K6: logged, limit 1, a kick on a normal server; **oracle** `C-run`, `world_message_plain_user`).
  From an allowed connection the server cuts the message to 256 characters, sends it to every fully connected client including the sender, writes it to the chat log and the Discord bridge, and drops it silently when the sender's connection is "all chat muted". The client shows it in the general chat as a line from `<username>` with `<` and `>` replaced by entities.
  The server also uses 112 itself when a staff member gives a warning point: the warned player gets `<staff name>` and ` gave you <n> warning point(s), reason: <reason> ` (**source only**).
- **C11.2 109 message for admin** (message string, x i32, y i32, z i32), server to client only. Sent to every connection whose role has the capability "see messages for admin" or "answer tickets" when a player files a new support ticket (255 with ticket id -1; [admin-tools](admin-tools.md)): text `user <author> added a ticket <LINE> <LINE> <message>`, coordinates -1, -1, -1.
  The client raises the `OnAdminMessage` Lua event with the same four values. `C-run`, `ticket_109` events.
- **C11.3 Server-chat announcements.** Besides replies and `servermsg`, the server writes into the server chat: death notices (`<name> is dead.` when `AnnounceDeath`, `"<killer>" killed "<victim>"` for a player kill), see [pvp](pvp.md).

### Object colour (206)

- **C12.1 206 send custom color** is not chat: it carries the custom colour of a world object (the paint colour of a tile object) to nearby clients. Server to client layout: x i32, y i32, z written as i32 (4 bytes), object index in the square's object list i32, r, g, b, a (f32 each).
  The matching client reader takes z as a single byte, so the fields after z are read 3 bytes early; the packet is therefore misread by a stock client (**source only**: not provoked; a question is open).
  A client sends the same layout to the server but the server does not accept it from a client in this build.

## Ranges and edge cases

- Chat ids are reused after a chat closes; a late 272 for a closed chat id is dropped (unknown id) or, if the id was reused, may reach the new chat if the sender is a member.
- A chat line for a chat the sender is a member of but whose stream is disabled by option is dropped and not counted.
- A line naming a different author than the sender's player is dropped, so impersonation is impossible; the author name check is case sensitive.
- Chat text is a string with a 16-bit byte length: a line over 32,767 bytes cannot be sent.
- The server chat accepts no client line; the admin chat accepts lines only from members.
- Range delivery uses the server's own idea of both positions, so a player who just teleported or whose position update is delayed is judged at the old position.

## Randomness

`/roll n` is uniform on 0..n-1 (C9.2): 40 rolls of a six-sided dice gave values in 0..5 only. `/card` is uniform over the 52 cards (source). Bubble scrambling is deterministic given distances (C3.4).

## Lua-visible API

The shipped chat window calls these engine functions (class D): `processSayMessage(text)`, `processShoutMessage(text)`, `processGeneralMessage(text)`, `processAdminChatMessage(text)`, `processSafehouseMessage(text)`, `proceedFactionMessage(text)`, `proceedPM(text)` (returns the target name; text is
`<name> <message>` or `"<name with spaces>" <message>`; on a parse failure it adds a general-chat error line and returns the empty string), `SendCommandToServer(text)` (113), `checkPlayerCanUseChat(command)` (stream enabled and, for faction, safehouse, radio and admin, membership or equipment: radio needs an equipped two-way portable radio that is turned on with its microphone not muted; admin needs access level "admin"),
`showWrongChatTabMessage(actualTab, rightTab, command)`, `focusOnTab(id)`, `updateChatSettings(fontSize, showTimestamp, showTitle)`, `sendPersonalColor(player)` (213), `getServerOptions():getInteger("ChatMessageCharacterLimit")` and `("ChatMessageSlowModeTime")`, `getServerOptions():getOption(name)`.
Events: `OnChatWindowInit`, `OnAddMessage(message, tabId)`, `OnAlertMessage`, `OnTabAdded(title, id)`, `OnTabRemoved(title, id)`, `OnSetDefaultTab(title)`, `SwitchChatStream`, `OnAdminMessage(message, x, y, z)`, `OnWorldMessage`.
A message object offers `getText()`, `getTextWithPrefix()`, `getAuthor()`, `isServerAlert()`, `setText()`. `IsoPlayer:Say(text)` and `IsoGameCharacter:Callout()`/`SayShout(text)` draw or send a bubble: `Say` is local only (no packet); `SayShout` sends the text through the shout chat as a normal line.

## Harness

`python3 tools/oracle/mp_people_chat.py` (run `C-run`; results in `.local/golden/multiplayer/people/chat-*.jsonl`). Codecs: `tools/protocol/mp_codecs/people.py`. Checker of the golden events: `python3 tests/oracle/multiplayer/people/check_people.py` (34 expectations over the three specs).
Captured chat set-up packets and lines re-encode byte for byte: `python3 tools/oracle/mp_people_scan.py .local/captures/<run> --types 269,270,275,277`.

## Not specified (open)

Voice chat (the voice server and the proximity voice options `VoiceEnable`, `VoiceMinDistance`, `VoiceMaxDistance`, `Voice3D`) is carried by a separate transport and is not specified. Radio broadcasts and the radio device packets (292 to 297) are in the radio spec (not written).
The Discord bridge (no token). The per-line client rendering (bubble layout, fade times) is client behaviour and only summarised in C3.
