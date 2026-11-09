"""Codecs of the access and admin area (multiplayer research, spec/protocol/accounts-and-access.md, admin-tools.md).

Covers the packet ids 8-12, 108, 116, 220, 221, 224-228, 230-241 and 255-260 (102, 105, 115, 222, 223 already have codecs in
packets.py / packets_second.py). Layouts come from the source read (class E) and are marked "accepted by the stock server" in
the specs when only a bot-built packet confirmed them; the s2c layouts are validated against what the stock server produced
(tests/oracle/multiplayer/access/*.py re-encodes every captured body). The saved items of 220 and 226 are kept as the framework's hex tail (`_tail`).
Primitive layouts: see packets.py. An enum is one byte (its position in the declared list).

    from packets import codec, Reader, Writer
"""
from packets import codec, Reader, Writer, read_role, write_role  # noqa: F401


def _utf_list(r, n_fn):
    return [r.utf() for _ in range(n_fn())]


# ------------------------------------------------------------------ split screen join and second factor (8 to 12)

@codec(8, "c2s")
class ConnectCoop:
    """stage u8 (1 = ask for a slot, 2 = player data), player index u8, then stage 1: name, x f32, y f32; stage 2: index u8, view range u8, flags u8."""
    @staticmethod
    def decode(r):
        d = {"stage": r.u8(), "index": r.u8()}
        if d["stage"] == 1:
            d["name"] = r.utf(); d["x"] = r.f32(); d["y"] = r.f32()
        elif d["stage"] == 2:
            d["index2"] = r.u8(); d["range"] = r.u8(); d["flags"] = r.u8()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["stage"]); w.u8(d["index"])
        if d["stage"] == 1:
            w.utf(d["name"]); w.f32(d["x"]); w.f32(d["y"])
        elif d["stage"] == 2:
            w.u8(d["index2"]); w.u8(d["range"]); w.u8(d["flags"])


@codec(9, "s2c")
class ConnectedCoop:
    """granted bool, player index u8, and the reason string when not granted."""
    @staticmethod
    def decode(r):
        d = {"granted": r.flag(), "index": r.u8()}
        if not d["granted"]:
            d["reason"] = r.utf()
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["granted"]); w.u8(d["index"])
        if not d["granted"]:
            w.utf(d["reason"])


@codec(10, "c2s")
class GoogleAuthKeyFromClient:
    @staticmethod
    def decode(r): return {"user": r.utf(), "password": r.utf(), "key": r.utf(), "version": r.utf(), "auth_type": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["user"]); w.utf(d["password"]); w.utf(d["key"]); w.utf(d["version"]); w.i32(d["auth_type"])


@codec(10, "s2c")
class GoogleAuthKeyFromServer:
    @staticmethod
    def decode(r): return {"message": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["message"])


@codec(11, "c2s")
class GoogleAuthCode:
    @staticmethod
    def decode(r): return {"user": r.utf(), "code": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["user"]); w.utf(d["code"])


class _EmptyBody:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


codec(12, "s2c")(_EmptyBody)           # google auth request: no body
codec(108, "s2c")(_EmptyBody)          # server quit: no body
codec(230, "c2s")(_EmptyBody)          # request network users
codec(236, "c2s")(_EmptyBody)          # request roles
codec(259, "c2s")(_EmptyBody)          # view banned ips (request)
codec(260, "c2s")(_EmptyBody)          # view banned steam ids (request)


@codec(116, "c2s")
class PingFromClient:
    """The client's address text echoed back; the server answers with the same text, the connection count and MaxPlayers."""
    @staticmethod
    def decode(r): return {"text": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["text"])


@codec(116, "s2c")
class PingFromServer:
    @staticmethod
    def decode(r): return {"text": r.utf(), "connections": r.i32(), "max_players": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["text"]); w.i32(d["connections"]); w.i32(d["max_players"])


# ------------------------------------------------------------------ inventory tools (220, 221, 224, 225, 226)

@codec(220, "s2c")
class AddItemInInventory:
    """player online id i16, item count i16, then the saved items (kept as a tail)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "count": r.i16()}      # the framework keeps the saved items as `_tail`
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i16(d["count"])


@codec(221, "c2s")
class PlayerInventoryRequest:
    """target online id i16, target user name (used when the id is not online)."""
    @staticmethod
    def decode(r): return {"id": r.i16(), "user": r.utf()}
    @staticmethod
    def encode(w, d): w.i16(d["id"]); w.utf(d["user"])


@codec(221, "s2c")
class PlayerInventoryAnswer:
    """id i16, user, then item count i32, container weight f32, max weight f32 and per item: module, type, item id i64,
    parent id i64 (-1 none), equipped bool, condition or uses f32, count i32, category, container type, in-inventory bool."""
    @staticmethod
    def decode(r):
        d = {"id": r.i16(), "user": r.utf(), "count": r.i32(), "weight": r.f32(), "max_weight": r.f32(), "items": []}
        for _ in range(d["count"]):
            d["items"].append({"module": r.utf(), "type": r.utf(), "item_id": r.i64(), "parent": r.i64(), "equipped": r.flag(),
                               "value": r.f32(), "n": r.i32(), "category": r.utf(), "container": r.utf(), "in_inv": r.flag()})
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["id"]); w.utf(d["user"]); w.i32(d["count"]); w.f32(d["weight"]); w.f32(d["max_weight"])
        for it in d["items"]:
            w.utf(it["module"]); w.utf(it["type"]); w.i64(it["item_id"]); w.i64(it["parent"]); w.flag(it["equipped"])
            w.f32(it["value"]); w.i32(it["n"]); w.utf(it["category"]); w.utf(it["container"]); w.flag(it["in_inv"])


@codec(224, "c2s")
class InvMngRequestItem:
    """by_type bool; the item type text when by_type, else the item id i32; the caller's online id i16; the target's online id i16."""
    @staticmethod
    def decode(r):
        d = {"by_type": r.flag()}
        if d["by_type"]:
            d["type"] = r.utf()
        else:
            d["item_id"] = r.i32()
        d["caller"] = r.i16(); d["target"] = r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["by_type"])
        if d["by_type"]:
            w.utf(d["type"])
        else:
            w.i32(d["item_id"])
        w.i16(d["caller"]); w.i16(d["target"])


@codec(225, "c2s")
class InvMngRemoveItemFromClient:
    @staticmethod
    def decode(r): return {"item_id": r.i32(), "target": r.i16()}
    @staticmethod
    def encode(w, d): w.i32(d["item_id"]); w.i16(d["target"])


@codec(225, "s2c")
class InvMngRemoveItemFromServer:
    @staticmethod
    def decode(r): return {"item_id": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["item_id"])


@codec(226, "c2s")
class InvMngUpdateItem:
    """target online id i16, then one saved item (tail)."""
    @staticmethod
    def decode(r): return {"target": r.i16()}                          # the saved item stays in `_tail`
    @staticmethod
    def encode(w, d): w.i16(d["target"])


# ------------------------------------------------------------------ player stats (227)

@codec(227)
class ChangePlayerStats:
    """player online id i16, admin user name, display name, forename, surname, profession (resource name), has-tag bool [tag],
    all-chat-muted bool, tag colour r g b f32, show-tag bool, faction-pvp bool."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "admin": r.utf(), "display": r.utf(), "forename": r.utf(), "surname": r.utf(), "profession": r.utf()}
        d["has_tag"] = r.flag()
        if d["has_tag"]:
            d["tag"] = r.utf()
        d["muted"] = r.flag(); d["color"] = [r.f32(), r.f32(), r.f32()]; d["show_tag"] = r.flag(); d["faction_pvp"] = r.flag()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.utf(d["admin"]); w.utf(d["display"]); w.utf(d["forename"]); w.utf(d["surname"]); w.utf(d["profession"])
        w.flag(d["has_tag"])
        if d["has_tag"]:
            w.utf(d["tag"])
        w.flag(d["muted"])
        for c in d["color"]:
            w.f32(c)
        w.flag(d["show_tag"]); w.flag(d["faction_pvp"])


# ------------------------------------------------------------------ roles and network users (228, 231 to 237)

def _read_roles_block(r):
    d = {"roles": [read_role(r) for _ in range(r.u8())]}
    d["defaults"] = [r.utf() for _ in range(9)]        # banned, new user, user, priority, observer, gm, overseer, moderator, admin
    return d


def _write_roles_block(w, d):
    w.u8(len(d["roles"]))
    for ro in d["roles"]:
        write_role(w, ro)
    for n in d["defaults"]:
        w.utf(n)


@codec(235, "s2c")
class Roles:
    @staticmethod
    def decode(r): return _read_roles_block(r)
    @staticmethod
    def encode(w, d): _write_roles_block(w, d)


@codec(228, "s2c")
class NetworkUsers:
    """The roles block (as 235) then user count i32 and per user: world, user name, last connection, role name, auth type u8
    (0 password, 1 google, 2 two factor), steam id, display name, online bool, connection type u8 (0 none, 1 raknet, 2 steam),
    warning points i32, suspicion points i32, kicks i32, in-whitelist bool, banned ip, banned steam id, ping i16."""
    @staticmethod
    def decode(r):
        d = _read_roles_block(r)
        d["users"] = []
        for _ in range(r.i32()):
            d["users"].append({"world": r.utf(), "user": r.utf(), "last": r.utf(), "role": r.utf(), "auth": r.u8(), "steam": r.utf(),
                               "display": r.utf(), "online": r.flag(), "conn": r.u8(), "warn": r.i32(), "susp": r.i32(),
                               "kicks": r.i32(), "listed": r.flag(), "ip_ban": r.utf(), "steam_ban": r.utf(), "ping": r.i16()})
        return d

    @staticmethod
    def encode(w, d):
        _write_roles_block(w, d)
        w.i32(len(d["users"]))
        for u in d["users"]:
            w.utf(u["world"]); w.utf(u["user"]); w.utf(u["last"]); w.utf(u["role"]); w.u8(u["auth"]); w.utf(u["steam"])
            w.utf(u["display"]); w.flag(u["online"]); w.u8(u["conn"]); w.i32(u["warn"]); w.i32(u["susp"]); w.i32(u["kicks"])
            w.flag(u["listed"]); w.utf(u["ip_ban"]); w.utf(u["steam_ban"]); w.i16(u["ping"])


class _EnumUserArg:
    """action enum u8, user name, argument (all three admin action packets 231, 232, 233, 234 share this shape)."""
    @staticmethod
    def decode(r): return {"action": r.u8(), "user": r.utf(), "argument": r.utf()}
    @staticmethod
    def encode(w, d): w.u8(d["action"]); w.utf(d["user"]); w.utf(d["argument"])


for _id in (231, 232, 233, 234):
    codec(_id, "c2s")(_EnumUserArg)


@codec(237, "c2s")
class RolesEdit:
    """command u8 (0 add, 1 delete, 2 setup, 3 set default, 4 move) then: 0/1 name; 2 name, description, colour r g b a f32,
    capability count i16, capability names; 3 default id text, role name; 4 direction i8, role name."""
    @staticmethod
    def decode(r):
        d = {"command": r.u8()}
        c = d["command"]
        if c in (0, 1):
            d["name"] = r.utf()
        elif c == 2:
            d["name"] = r.utf(); d["description"] = r.utf(); d["color"] = [r.f32() for _ in range(4)]
            d["capabilities"] = [r.utf() for _ in range(r.i16())]
        elif c == 3:
            d["default_id"] = r.utf(); d["name"] = r.utf()
        elif c == 4:
            d["direction"] = r.i8(); d["name"] = r.utf()
        return d

    @staticmethod
    def encode(w, d):
        c = d["command"]
        w.u8(c)
        if c in (0, 1):
            w.utf(d["name"])
        elif c == 2:
            w.utf(d["name"]); w.utf(d["description"])
            for x in d["color"]:
                w.f32(x)
            w.i16(len(d["capabilities"]))
            for n in d["capabilities"]:
                w.utf(n)
        elif c == 3:
            w.utf(d["default_id"]); w.utf(d["name"])
        elif c == 4:
            w.i8(d["direction"]); w.utf(d["name"])


# ------------------------------------------------------------------ user log, warnings, tickets, ban lists (238 to 241, 255 to 260)

@codec(238, "c2s")
class RequestUserLog:
    @staticmethod
    def decode(r): return {"user": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["user"])


@codec(238, "s2c")
class UserLog:
    """user name, entry count i32 and per entry: user, type, text, issued by, last update, amount i32; then counter count i32 and
    per counter: anti-cheat name, count i32."""
    @staticmethod
    def decode(r):
        d = {"user": r.utf(), "entries": [], "counters": []}
        for _ in range(r.i32()):
            d["entries"].append({"user": r.utf(), "type": r.utf(), "text": r.utf(), "by": r.utf(), "when": r.utf(), "amount": r.i32()})
        for _ in range(r.i32()):
            d["counters"].append([r.utf(), r.i32()])
        return d

    @staticmethod
    def encode(w, d):
        w.utf(d["user"]); w.i32(len(d["entries"]))
        for e in d["entries"]:
            w.utf(e["user"]); w.utf(e["type"]); w.utf(e["text"]); w.utf(e["by"]); w.utf(e["when"]); w.i32(e["amount"])
        w.i32(len(d["counters"]))
        for n, c in d["counters"]:
            w.utf(n); w.i32(c)


@codec(239, "c2s")
@codec(240, "c2s")
class UserLogEdit:
    @staticmethod
    def decode(r): return {"user": r.utf(), "type": r.utf(), "text": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["user"]); w.utf(d["type"]); w.utf(d["text"])


@codec(241, "c2s")
class AddWarningPoint:
    @staticmethod
    def decode(r): return {"user": r.utf(), "reason": r.utf(), "amount": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["user"]); w.utf(d["reason"]); w.i32(d["amount"])


@codec(255, "c2s")
class AddTicket:
    @staticmethod
    def decode(r): return {"author": r.utf(), "message": r.utf(), "ticket": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["author"]); w.utf(d["message"]); w.i32(d["ticket"])


@codec(256, "c2s")
class ViewedTicket:
    @staticmethod
    def decode(r): return {"author": r.utf(), "ticket": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["author"]); w.i32(d["ticket"])


@codec(257, "c2s")
class ViewTicketsRequest:
    @staticmethod
    def decode(r): return {"author": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["author"])


@codec(257, "s2c")
class ViewTickets:
    """count i32 and per ticket: author, message, ticket id i32, viewed bool, has-answer bool [answer: author, message, id i32, viewed bool]."""
    @staticmethod
    def decode(r):
        out = []
        for _ in range(r.i32()):
            t = {"author": r.utf(), "message": r.utf(), "id": r.i32(), "viewed": r.flag(), "answered": r.flag()}
            if t["answered"]:
                t["answer"] = {"author": r.utf(), "message": r.utf(), "id": r.i32(), "viewed": r.flag()}
            out.append(t)
        return {"tickets": out}

    @staticmethod
    def encode(w, d):
        w.i32(len(d["tickets"]))
        for t in d["tickets"]:
            w.utf(t["author"]); w.utf(t["message"]); w.i32(t["id"]); w.flag(t["viewed"]); w.flag(t["answered"])
            if t["answered"]:
                a = t["answer"]
                w.utf(a["author"]); w.utf(a["message"]); w.i32(a["id"]); w.flag(a["viewed"])


@codec(258, "c2s")
class RemoveTicket:
    @staticmethod
    def decode(r): return {"ticket": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["ticket"])


@codec(259, "s2c")
class BannedIps:
    """count i32, then per entry: user name, ip, reason."""
    @staticmethod
    def decode(r): return {"entries": [[r.utf(), r.utf(), r.utf()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["entries"]))
        for e in d["entries"]:
            for s in e:
                w.utf(s)


@codec(260, "s2c")
class BannedSteamIds:
    """count i32, then per entry: steam id, reason."""
    @staticmethod
    def decode(r): return {"entries": [[r.utf(), r.utf()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["entries"]))
        for e in d["entries"]:
            for s in e:
                w.utf(s)


# the extra-info packet (222) has the same body in both directions (the client sends its own player's toggles)
from packets import CODECS  # noqa: E402
if ("s2c", 222) in CODECS:
    CODECS[("c2s", 222)] = CODECS[("s2c", 222)]
